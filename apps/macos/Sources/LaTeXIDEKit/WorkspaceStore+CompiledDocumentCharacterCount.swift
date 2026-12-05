import Foundation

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
        compiledDocumentTask?.cancel(); compiledDocumentTask = nil
        compiledDocumentWorkspace = UUID(); compiledDocumentRequest = nil
        compiledDocumentRequestIsStale = false; compiledDocumentLocallyStaleOperation = nil
        compiledDocumentArtifact = nil; compiledDocumentCountState = .noPDF
        pdf = nil; pdfIsOld = false
    }

    func beginCompiledDocumentBuild() {
        compiledDocumentTask?.cancel(); compiledDocumentTask = nil
        compiledDocumentRequest = nil; compiledDocumentRequestIsStale = false
        compiledDocumentLocallyStaleOperation = nil; compiledDocumentCountState = .building
        pdfIsOld = pdf != nil
    }

    func compiledDocumentObservationFailed() {
        lastPollKey = "" // Let the next successful unchanged poll recover.
        compiledDocumentTask?.cancel(); compiledDocumentTask = nil; compiledDocumentRequest = nil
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
            compiledDocumentTask?.cancel(); compiledDocumentTask = nil; compiledDocumentRequest = nil
            compiledDocumentCountState = terminal; pdfIsOld = pdf != nil; return
        }
        guard let root, (try? RuntimeReply.uint64(status["exit_code"])) == 0,
              let stale = try? RuntimeReply.boolean(status["stale"]),
              let path = status["pdf_path"] as? String else {
            compiledDocumentCountState = .noPDF; pdfIsOld = pdf != nil
            compiledDocumentTask?.cancel(); compiledDocumentTask = nil; compiledDocumentRequest = nil; return
        }
        let request: CompiledDocumentRequest
        do { request = try CompiledDocumentRequest(workspace: compiledDocumentWorkspace, root: root, operation: operation, path: path) }
        catch {
            compiledDocumentTask?.cancel(); compiledDocumentTask = nil; compiledDocumentRequest = nil
            compiledDocumentCountState = .unavailable(.invalidArtifact); pdfIsOld = pdf != nil; return
        }
        let invalidated = stale || compiledDocumentLocallyStaleOperation == operation
        if compiledDocumentArtifact?.identity.request == request {
            compiledDocumentCountState = compiledDocumentArtifact?.countFailure.map { .unavailable($0) } ?? (invalidated ? .stale : .ready)
            pdfIsOld = invalidated
            return // Same validated digest/bytes, irrespective of active tab/revision.
        }
        if compiledDocumentRequest == request {
            compiledDocumentRequestIsStale = compiledDocumentRequestIsStale || invalidated
            if compiledDocumentRequestIsStale && compiledDocumentTask != nil { compiledDocumentCountState = .stale }
            pdfIsOld = compiledDocumentRequestIsStale || pdf != nil
            return // In-flight or failed measurement; never rescan on tab changes.
        }
        compiledDocumentTask?.cancel()
        compiledDocumentRequest = request; compiledDocumentRequestIsStale = invalidated; compiledDocumentCountState = .loading
        pdfIsOld = invalidated || pdf != nil
        compiledDocumentTask = Task { [weak self] in
            let result = await Task.detached(priority: .utility) { () -> Result<CompiledDocumentArtifact, CompiledDocumentCountFailure> in
                do { return .success(try CompiledDocumentArtifact.load(request)) }
                catch { return .failure(error as? CompiledDocumentCountFailure ?? .invalidArtifact) }
            }.value
            guard !Task.isCancelled, let self,
                  self.compiledDocumentWorkspace == request.workspace,
                  self.compiledDocumentRequest == request, self.operation == request.operation else { return }
            switch result {
            case .success(let artifact):
                self.compiledDocumentArtifact = artifact; self.pdf = request.url
                // A source edit or a later stale observation during extraction
                // must not be overwritten by the earlier successful completion.
                let old = self.compiledDocumentRequestIsStale
                self.pdfIsOld = old
                self.compiledDocumentCountState = artifact.countFailure.map { .unavailable($0) } ?? (old ? .stale : .ready)
            case .failure(let reason):
                self.compiledDocumentCountState = .unavailable(reason); self.pdfIsOld = self.pdf != nil
            }
            self.compiledDocumentTask = nil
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
