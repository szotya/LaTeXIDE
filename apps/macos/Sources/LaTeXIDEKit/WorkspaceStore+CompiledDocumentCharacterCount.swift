import Foundation

struct CompiledDocumentLoad: Sendable {
    let generation: UUID
    let request: CompiledDocumentRequest
}

extension WorkspaceStore {
    var compiledDocumentCountPresentation: CompiledDocumentCountPresentation {
        var state = compiledDocumentCountState
        if state == .ready && pdfIsOld { state = .stale }
        let matches = compiledDocumentArtifact?.identity.request.workspace == compiledDocumentWorkspace &&
            compiledDocumentArtifact?.identity.request.operation == operation
        return CompiledDocumentCountPresentation(state: state,
            count: state == .ready && matches ? compiledDocumentArtifact?.count?.excludingWhitespace : nil)
    }

    func resetCompiledDocument() {
        cancelCompiledDocumentLoad()
        compiledDocumentWorkspace = UUID(); compiledDocumentRequest = nil
        compiledDocumentFailedRequest = nil; compiledDocumentRetryCount = 0
        compiledDocumentRequestIsStale = false; compiledDocumentLocallyStaleOperation = nil
        compiledDocumentArtifact = nil; compiledDocumentCountState = .noPDF
        pdf = nil; pdfIsOld = false
    }

    func beginCompiledDocumentBuild() {
        cancelCompiledDocumentLoad()
        compiledDocumentRequest = nil; compiledDocumentRequestIsStale = false
        compiledDocumentFailedRequest = nil; compiledDocumentRetryCount = 0
        compiledDocumentLocallyStaleOperation = nil; compiledDocumentCountState = .building
        pdfIsOld = pdf != nil
    }

    func compiledDocumentObservationFailed() {
        lastPollKey = "" // Let the next successful unchanged poll recover.
        cancelCompiledDocumentLoad(); compiledDocumentRequest = nil
        compiledDocumentCountState = .unavailable(.observation); pdfIsOld = pdf != nil
    }

    /// Also used by the headless arrival controls. The Runtime is still the
    /// authority for operation/state/stale. No document-open/close hook is needed.
    func receiveCompiledDocumentBuildStatus(_ status: [String: Any]) {
        guard let operation, status["id"] as? String == operation else {
            compiledDocumentObservationFailed(); return
        }
        let state = status["state"] as? String ?? ""
        let terminal: CompiledDocumentCountState
        switch state {
        case "queued", "running": terminal = .building
        case "failed": terminal = .failed
        case "cancelled": terminal = .cancelled
        case "timed_out": terminal = .timedOut
        case "succeeded": terminal = .ready
        default: compiledDocumentObservationFailed(); return
        }
        guard terminal == .ready else {
            cancelCompiledDocumentLoad(); compiledDocumentRequest = nil
            compiledDocumentCountState = terminal; pdfIsOld = pdf != nil; return
        }
        guard let root, (try? RuntimeReply.uint64(status["exit_code"])) == 0,
              let stale = try? RuntimeReply.boolean(status["stale"]),
              let path = status["pdf_path"] as? String else {
            compiledDocumentCountState = .noPDF; pdfIsOld = pdf != nil
            cancelCompiledDocumentLoad(); compiledDocumentRequest = nil; return
        }
        let invalidated = stale || compiledDocumentLocallyStaleOperation == operation
        if let artifact = compiledDocumentArtifact,
           artifact.identity.request.workspace == compiledDocumentWorkspace,
           artifact.identity.request.operation == operation, artifact.identity.request.admittedPath == path {
            compiledDocumentCountState = artifact.countFailure.map { .unavailable($0) } ?? (invalidated ? .stale : .ready)
            pdfIsOld = invalidated
            return // Count and preview reuse the SAME admitted bytes, not a replaced pathname.
        }
        if let pending = compiledDocumentRequest, pending.workspace == compiledDocumentWorkspace,
           pending.operation == operation, pending.admittedPath == path {
            compiledDocumentRequestIsStale = compiledDocumentRequestIsStale || invalidated
            if compiledDocumentRequestIsStale && compiledDocumentTask != nil { compiledDocumentCountState = .stale }
            pdfIsOld = compiledDocumentRequestIsStale || pdf != nil
            return
        }
        let retrying = compiledDocumentFailedRequest.map {
            $0.workspace == compiledDocumentWorkspace && $0.operation == operation && $0.admittedPath == path
        } ?? false
        // One new loader after a load failure. Unavailable path validation
        // launches no work and does not spend that one admission opportunity.
        if retrying && compiledDocumentRetryCount >= 1 { return }
        let request: CompiledDocumentRequest
        do { request = try CompiledDocumentRequest(workspace: compiledDocumentWorkspace, root: root, operation: operation, path: path) }
        catch {
            cancelCompiledDocumentLoad(); compiledDocumentRequest = nil
            compiledDocumentCountState = .unavailable(.invalidArtifact); pdfIsOld = pdf != nil; return
        }
        if retrying { compiledDocumentRetryCount += 1 }
        else { compiledDocumentFailedRequest = nil; compiledDocumentRetryCount = 0 }
        cancelCompiledDocumentLoad()
        compiledDocumentRequest = request; compiledDocumentRequestIsStale = invalidated; compiledDocumentCountState = .loading
        pdfIsOld = invalidated || pdf != nil
        compiledDocumentPendingLoad = CompiledDocumentLoad(generation: compiledDocumentLoadGeneration, request: request)
        startCompiledDocumentLoaderIfNeeded()
    }

    /// Cancel the actual detached work. Keep its one waiter until it finishes:
    /// a blocking read/PDFKit call cannot be preempted, so replacements must wait.
    func cancelCompiledDocumentLoad() {
        compiledDocumentLoadGeneration = UUID()
        compiledDocumentPendingLoad = nil
        compiledDocumentLoader?.cancel()
    }

    private func takeCompiledDocumentLoad() -> CompiledDocumentLoad? {
        defer { compiledDocumentPendingLoad = nil }
        return compiledDocumentPendingLoad
    }

    private func startCompiledDocumentLoaderIfNeeded() {
        guard compiledDocumentTask == nil else { return }
        compiledDocumentTask = Task { [weak self] in
            // One active loader and one replaceable latest request. No chains
            // of waiting tasks, and no strong Store/Runtime across the await.
            while !Task.isCancelled, let work = self?.takeCompiledDocumentLoad() {
                let load = self?.compiledDocumentLoadArtifact ?? { try CompiledDocumentArtifact.load($0) }
                let loader = Task.detached(priority: .utility) { () -> Result<CompiledDocumentArtifact, CompiledDocumentCountFailure> in
                    do {
                        try Task.checkCancellation()
                        let artifact = try load(work.request)
                        try Task.checkCancellation()
                        return .success(artifact)
                    } catch { return .failure(error as? CompiledDocumentCountFailure ?? .invalidArtifact) }
                }
                self?.compiledDocumentLoader = loader
                let result = await withTaskCancellationHandler(operation: { await loader.value }, onCancel: { loader.cancel() })
                self?.finishCompiledDocumentLoad(work, result: result, cancelled: loader.isCancelled)
            }
            self?.compiledDocumentTask = nil
        }
    }

    private func finishCompiledDocumentLoad(_ work: CompiledDocumentLoad,
        result: Result<CompiledDocumentArtifact, CompiledDocumentCountFailure>, cancelled: Bool) {
        compiledDocumentLoader = nil
        let request = work.request
        guard !cancelled, work.generation == compiledDocumentLoadGeneration,
              compiledDocumentWorkspace == request.workspace,
              compiledDocumentRequest == request, operation == request.operation else { return }
        switch result {
        case .success(let artifact):
            compiledDocumentFailedRequest = nil; compiledDocumentRetryCount = 0
            compiledDocumentArtifact = artifact; pdf = request.url
            // Preserve a newer source/history invalidation during extraction.
            let old = compiledDocumentRequestIsStale
            pdfIsOld = old
            compiledDocumentCountState = artifact.countFailure.map { .unavailable($0) } ?? (old ? .stale : .ready)
        case .failure(let reason):
            compiledDocumentFailedRequest = request; compiledDocumentRequest = nil
            compiledDocumentCountState = .unavailable(reason); pdfIsOld = pdf != nil
        }
    }

    /// History changes invalidate presentation immediately. Do not create the
    /// edit latch here: only the next authoritative Runtime observation may
    /// decide whether its operation still matches the resulting revision.
    func compiledDocumentHistoryChanged() {
        pdfIsOld = pdf != nil
        compiledDocumentRequestIsStale = true
        if compiledDocumentCountState == .ready || compiledDocumentCountState == .loading {
            compiledDocumentCountState = .stale
        }
    }

    func markCompiledDocumentStale() {
        compiledDocumentLocallyStaleOperation = operation
        pdfIsOld = pdf != nil
        compiledDocumentRequestIsStale = true
        if compiledDocumentCountState == .ready || compiledDocumentCountState == .loading {
            compiledDocumentCountState = .stale
        }
    }
}
