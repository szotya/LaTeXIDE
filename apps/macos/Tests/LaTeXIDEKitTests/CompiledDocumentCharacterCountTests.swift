import CoreGraphics
import CoreText
import CryptoKit
import Foundation
import PDFKit
@testable import LaTeXIDEKit
#if !BUG273_CLI
import XCTest
#endif

/// Same throwing controls in XCTest and the bounded private CLI carrier.
/// Build-status arrival is an adapter fixture; source switching/editing enters
/// the genuine Store/Runtime. No app, window, NSApp.run or model is started.
enum CompiledDocumentCountControls {
    struct Failure: Error, CustomStringConvertible, LocalizedError {
        let description: String
        var errorDescription: String? { description }
    }
    static func require(_ value: @autoclosure () throws -> Bool, _ message: String) throws {
        guard try value() else { throw Failure(description: message) }
    }
    static let main = "\\documentclass{article}\n\\pagestyle{empty}\n\\begin{document}\nABC \\input{chapter}\n$\\frac{1}{2}$ % SECRET COMMENT MUST NOT COUNT\n\\end{document}\n"
    static let chapter = "DE \\input{nested}\n"
    // Produced offline from main/chapter/nested=FG by XeLaTeX + xdvipdfmx.
    // Article has no page number. Literal oracle: ABC + DE + FG + 1 + 2 = 9.
    static let fixtureSHA256 = "328c016051fffea91fbdbc83ed882ed2a66a0cd6fbff9dc74d10cb2d12fb6473"
    static let fixturePDF = Data(base64Encoded: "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yeTezj3M2L8Bv1xA8wplbmRzdHJlYW0KZW5kb2JqCjE4IDAgb2JqCjw8L0ZpbHRlci9GbGF0ZURlY29kZS9MZW5ndGggMTY+PgpzdHJlYW0KeNprYGAQUFByUgAABeIBNQplbmRzdHJlYW0KZW5kb2JqCjkgMCBvYmoKPDwvVHlwZS9PYmpTdG0vTiAxMi9GaXJzdCA3NS9GaWx0ZXIvRmxhdGVEZWNvZGUvTGVuZ3RoIDcxOD4+CnN0cmVhbQp42o1U2W7iMBR971fctwFV4C3OUlVILMM0M22nArpIaR5S4qaRIEaJ6cDfz3UCBTRrpMTb8fW95xzHBwoCPA6MAhMCsBN4wEAw7AkQjgDmgZACJDhUApMgvQAc8LkDLgTSxw242Xfh8pKMdWFswxBAYULGHDHY6fXIXannU2Uicjcak5naGBIuk0wNm2bQNGHc651hgImq9Lqcqwr8Os5su1LkDgH4KVVhbLZ2fojn4bCKPDvcbf4AV7i+tmDyLU+rSNQYcqPSPBnoTWRDyEB2uQ++w7p+sNs/LFVidNmCJzVTT6DXZrU2wCl3u4x3qbjgjMm2LShdz1XZ2qTv+Sp9XW7guWVRVDDvud1u4uS6GCVGtUYXdolxKuxuJs8p+0Tpp3ZzZJ3tvqg6/2FikoXOcDmSbgD4xmcR9yJP0lg4kUf92OGRx3nsuJHnOrETRK7PYulErhSx9CPPl3H8wYdVhkzXL6YOHo7s2C5QMkgqVa9+vR4Mpl/Or28mepkUjHYmKlsvktLCp9vKqGVYvOpanSyvTLlt9VP9otrke5mqMi+yVpiiGLnZtvGk1WqhllYqiuLb+CNVzct8hcxaE9lCR4/AfUoercNqk5xke8CTfjW3kXzqEjtr+x0WOGSKOT2AGyBbqyuVZ28Npv+ePeapeQPpBHWogZW74wgKHR6gzx08kDHuxSRElvN5v8gWCigZL5KsAhfjbheqlqXQlbqk+0fSk6e3q+w2Wao/s2cR43yh8CK5jWmRToWu9H9T9IdE/6lNZ09554p8LuY6RRnI0VxDV5pgCtreE9ncgZm+L3JEK6ThX1mwYzSvK6jZrez/ob7keVmZ4VtSAtJ9nez68ij7MLx96N+fD28m3i9WCP4u/UFZ1xd7I7io/YkRTmVsbOEFH3oePMA9tICkVn0O9i4dy9P8s2z2qE+L6EIR80O3Dxof1YEZ/wTVO4weCmVuZHN0cmVhbQplbmRvYmoKMjAgMCBvYmoKPDwvVHlwZS9YUmVmL0lEWzxhYzYzMGE5YTMxZGE5Njk1MDVjZjgyMDA4NTQwNDhjNT48YWM2MzBhOWEzMWRhOTY5NTA1Y2Y4MjAwODU0MDQ4YzU+XS9Sb290CjEgMCBSL0luZm8gMiAwIFIvU2l6ZSAyMS9XWzEgMiAyXS9GaWx0ZXIvRmxhdGVEZWNvZGUvTGVuZ3RoIDcwPj4Kc3RyZWFtCnjaJcfBDYAwDMVQ/5YCDRIMwjydiVkQOxKIcrGeAfdCZ4rUiCI9skRMHBBC5qki3n/LyG2qV2pVu1Oz7Elt2k/4AKHmB2AKZW5kc3RyZWFtCmVuZG9iagpzdGFydHhyZWYKMzYyNwolJUVPRgo=")!

    static func testActualTeXWholeDocument() throws {
        try require(digest(fixturePDF) == fixtureSHA256, "TeX fixture digest changed")
        if let path = ProcessInfo.processInfo.environment["BUG273_REAL_PDF"] {
            try require(try Data(contentsOf: URL(fileURLWithPath: path)) == fixturePDF, "Actual own TeX artifact differs from maintained fixture")
        }
        let document = PDFDocument(data: fixturePDF)!
        let text = document.string!
        try require(text.filter { !$0.isWhitespace } == "ABCDEFG12", "Actual TeX PDF does not contain the literal full/nested/fraction oracle")
        let count = try CompiledDocumentCharacterCount(pdfData: fixturePDF)
        try require(count.excludingWhitespace == 9 && count.pages == 1, "Full TeX document count wrong")
        try require(!text.contains("frac") && !text.contains("input") && !text.contains("SECRET") && !text.contains("{"), "TeX syntax/comment leaked into PDF count")
        observe("actual_tex", ["text": text, "count": count.excludingWhitespace, "pdf_sha256": digest(fixturePDF)])
    }

    @MainActor static func testFocusAndRetainedArtifact() async throws {
        try await withStore { store, root in
            try await arrive(store, root, "first", fixturePDF)
            let identity = try measuredArtifact(store).identity
            var raw: [Int] = []
            for file in ["main.tex", "chapter.tex", "nested.tex", "main.tex"] {
                store.select(file)
                try require(store.failure == nil && store.selection == file, "Actual Runtime focus switch failed")
                let accepted = Data(store.text.utf8), revision = store.revision
                store.receiveCompiledDocumentBuildStatus(status(store, root, "first"))
                try require(store.compiledDocumentCountPresentation.count == 9, "Same PDF changed count on focus")
                try require(store.compiledDocumentArtifact?.identity == identity && store.compiledDocumentTask == nil, "Focus reloaded/recounted the artifact")
                try require(Data(store.text.utf8) == accepted && store.revision == revision && !store.dirty, "Count observation changed source")
                raw.append(SourceCharacterCount(store.text).excludingWhitespace)
            }
            try require(raw == [127, 16, 2, 127], "Raw-source mode no longer follows the active Runtime document")
            // Proves a repeat arrival consumes the held bytes, even if a pathname
            // is later replaced. The preview also reads this held Data.
            try Data("changed pathname".utf8).write(to: store.pdf!)
            store.receiveCompiledDocumentBuildStatus(status(store, root, "first"))
            try require(store.compiledDocumentArtifact?.data == fixturePDF && store.compiledDocumentCountPresentation.count == 9, "Retained snapshot was reopened")
            try require(PDFDocument(data: store.compiledDocumentArtifact!.data)?.string?.filter { !$0.isWhitespace } == "ABCDEFG12", "Preview bytes differ from counted bytes")
            let replaced = store.pdf!
            try FileManager.default.removeItem(at: replaced)
            let other = root.appendingPathComponent("replacement.pdf"); try pdf(["XYZ"]).write(to: other)
            try FileManager.default.createSymbolicLink(at: replaced, withDestinationURL: other)
            store.receiveCompiledDocumentBuildStatus(status(store, root, "first"))
            try require(store.compiledDocumentArtifact?.identity == identity && store.compiledDocumentArtifact?.data == fixturePDF && store.compiledDocumentCountPresentation.count == 9, "Pathname symlink invalidated only the retained count or admitted replacement bytes")
            // A new association still receives full validation and cannot use
            // that cached identity to admit a symlink or another generation.
            try prepare(store, root, "unadmitted", fixturePDF)
            let unadmitted = root.appendingPathComponent(".latexide/builds/unadmitted/main.pdf")
            try FileManager.default.removeItem(at: unadmitted)
            try FileManager.default.createSymbolicLink(at: unadmitted, withDestinationURL: other)
            store.receiveCompiledDocumentBuildStatus(status(store, root, "unadmitted"))
            try require(store.compiledDocumentCountPresentation.count == nil && store.compiledDocumentCountState == .unavailable(.invalidArtifact), "New symlink association bypassed admission")
            observeStore("focus_independence", store, root, ["raw_focus_counts": raw, "builds_during_switch": 0])
        }
    }

    static func testUnicodeWhitespaceAndAllPages() throws {
        try require(CompiledDocumentCharacterCount.countExtractedText(" A\té e\u{301}\r\n👩‍💻\u{a0}🇭🇺\u{2028} ") == 5, "Unicode grapheme/whitespace rule wrong")
        let data = pdf(["AB", "é Ω"])
        let count = try CompiledDocumentCharacterCount(pdfData: data)
        try require(count.pages == 2 && count.excludingWhitespace == 4, "All PDF pages / Unicode text not counted")
        observe("unicode_pages", ["pdf_sha256": digest(data), "text": PDFDocument(data: data)!.string!, "pages": count.pages, "count": count.excludingWhitespace])
    }

    @MainActor static func testArtifactReplacement() async throws {
        try await withStore { store, root in
            try await arrive(store, root, "first", fixturePDF)
            let first = try measuredArtifact(store).identity
            try await arrive(store, root, "second", pdf(["XYZ"]))
            let second = try measuredArtifact(store).identity
            try require(first != second && first.sha256 != second.sha256, "New artifact reused old digest")
            try require(store.compiledDocumentCountPresentation.count == 3 && store.pdf?.deletingLastPathComponent().lastPathComponent == "second", "Preview/operation/count did not change together")
            observeStore("artifact_replacement", store, root, ["old_sha256": first.sha256])
        }
    }

    @MainActor static func testBuildStatesAndUnavailablePDF() async throws {
        try await withStore { store, root in
            try require(store.compiledDocumentCountPresentation.state == .noPDF && store.compiledDocumentCountPresentation.count == nil, "No-build state fabricated zero")
            try await arrive(store, root, "first", fixturePDF)
            let identity = try measuredArtifact(store).identity
            store.lastPollKey = "first|succeeded|retained" // Cache-hint fixture, not Runtime authority.
            store.compiledDocumentObservationFailed() // Same hook called by the real poll catch.
            try require(store.lastPollKey.isEmpty && store.compiledDocumentCountPresentation.state == .unavailable(.observation), "Observation failure kept the poll cache key")
            store.receiveCompiledDocumentBuildStatus(status(store, root, "first"))
            try require(store.compiledDocumentArtifact?.identity == identity && store.compiledDocumentCountPresentation.count == 9, "Unchanged successful observation could not recover the retained count")
            for (wire, expected) in [("queued", CompiledDocumentCountState.building), ("running", .building), ("failed", .failed), ("cancelled", .cancelled), ("timed_out", .timedOut)] {
                var row = status(store, root, "first"); row["state"] = wire
                store.receiveCompiledDocumentBuildStatus(row)
                try require(store.compiledDocumentCountPresentation.state == expected && store.compiledDocumentCountPresentation.count == nil, "\(wire) exposed an active-file or old numeric count")
                try require(store.compiledDocumentArtifact?.identity == identity && store.pdfIsOld, "Failure lost/relabeled old preview")
            }
            var stale = status(store, root, "first"); stale["stale"] = true
            store.receiveCompiledDocumentBuildStatus(stale)
            try require(store.compiledDocumentCountPresentation.state == .stale && store.compiledDocumentCountPresentation.count == nil, "Stale build exposed current count")
            var noPDF = status(store, root, "first"); noPDF.removeValue(forKey: "pdf_path")
            store.receiveCompiledDocumentBuildStatus(noPDF)
            try require(store.compiledDocumentCountPresentation.state == .noPDF && store.compiledDocumentCountPresentation.count == nil, "No-PDF succeeded build fabricated zero/fallback")
            store.compiledDocumentObservationFailed()
            try require(store.compiledDocumentCountPresentation.state == .unavailable(.observation), "Observation failure concealed")
            observeStore("failed_stale_no_pdf", store, root)
        }
    }

    @MainActor static func testLateCompletionAndWorkspaceReset() async throws {
        try await withStore { store, root in
            // Genuine Core composition acknowledgement while the arrival
            // fixture models a running build; no OS IME or compiler is faked.
            store.operation = "noop"
            store.beginCompiledDocumentBuild()
            let beforeNoOp = store.text, beforeRevision = store.revision
            try require(store.beginComposition(), "Genuine no-op composition did not begin")
            try store.edit(range: NSRange(location: 0, length: 0), replacement: "", composition: true)
            try require(!store.isComposing && store.revision == beforeRevision && store.text == beforeNoOp && !store.dirty, "No-op composition changed source/revision or failed to close")
            try require(store.compiledDocumentLocallyStaleOperation == nil && !store.compiledDocumentRequestIsStale && store.compiledDocumentCountState == .building, "No-op composition installed a stale build latch")
            try await arrive(store, root, "noop", fixturePDF)
            try require(store.compiledDocumentCountPresentation.count == 9 && !store.pdfIsOld, "Later successful no-op build arrival could not become current")
            try prepare(store, root, "first", fixturePDF)
            store.receiveCompiledDocumentBuildStatus(status(store, root, "first"))
            store.markCompiledDocumentStale() // Actual local edit uses this same hook.
            store.receiveCompiledDocumentBuildStatus(status(store, root, "first")) // Older in-flight stale=false.
            await store.compiledDocumentTask?.value
            try require(store.compiledDocumentCountPresentation.state == .stale && store.compiledDocumentCountPresentation.count == nil, "Late count overwrote a newer stale state")
            try prepare(store, root, "second", fixturePDF)
            store.receiveCompiledDocumentBuildStatus(status(store, root, "second"))
            let pending = store.compiledDocumentTask
            let oldWorkspace = store.compiledDocumentWorkspace
            store.resetCompiledDocument()
            await pending?.value
            try require(store.compiledDocumentWorkspace != oldWorkspace && store.compiledDocumentArtifact == nil && store.pdf == nil && store.compiledDocumentCountState == .noPDF, "Prior workspace completion crossed reset")
            try await arrive(store, root, "second", fixturePDF)
            try require(store.compiledDocumentArtifact?.identity.request.workspace == store.compiledDocumentWorkspace && store.compiledDocumentCountPresentation.count == 9, "New workspace generation could not measure same operation bytes")
            try store.edit(range: NSRange(location: store.text.utf16.count, length: 0), replacement: "!")
            try require(store.dirty && store.compiledDocumentCountPresentation.count == nil && store.compiledDocumentCountPresentation.state == .stale, "Actual Runtime edit retained a current PDF count")
            store.save() // Saving cannot make a PDF built before this edit current.
            try require(store.failure == nil && !store.dirty, "Explicit Save of the actual edit failed")
            store.receiveCompiledDocumentBuildStatus(status(store, root, "second"))
            try require(store.pdfIsOld && store.compiledDocumentCountPresentation.count == nil && store.compiledDocumentCountPresentation.state == .stale, "Cached stale=false revived a locally invalidated PDF after Save")
            store.undo()
            try require(store.failure == nil && store.dirty && store.canRedo, "Shared Undo after Save failed")
            store.receiveCompiledDocumentBuildStatus(status(store, root, "second"))
            try require(store.compiledDocumentCountPresentation.count == nil && store.compiledDocumentCountPresentation.state == .stale, "Undo cleared the operation's local invalidation")
            store.beginCompiledDocumentBuild()
            try await arrive(store, root, "third", fixturePDF)
            try require(store.compiledDocumentCountPresentation.count == 9 && !store.pdfIsOld, "New build did not clear the old operation's invalidation")
            // The new fixture build clears the old edit latch. Shared history
            // must hide the number synchronously, without adding a permanent
            // local latch that could overrule a later authoritative result.
            store.redo()
            try require(store.failure == nil && !store.dirty, "Shared Redo to saved text failed")
            try require(store.compiledDocumentCountPresentation.state == .stale && store.compiledDocumentCountPresentation.count == nil, "Redo kept the old number current until a timer poll")
            try require(store.compiledDocumentLocallyStaleOperation == nil, "History installed a permanent local edit latch")
            // Explicit injected status is the authority only for this arrival
            // fixture; it is not a real Runtime content/revision assertion.
            store.receiveCompiledDocumentBuildStatus(status(store, root, "third"))
            try require(store.compiledDocumentCountPresentation.count == 9 && !store.pdfIsOld, "Authoritative matching history result could not recover")
            store.undo()
            try require(store.failure == nil && store.dirty && store.compiledDocumentCountPresentation.state == .stale && store.compiledDocumentCountPresentation.count == nil, "Undo kept the old number current until a timer poll")
            observeStore("late_completion_reset_edit", store, root)
        }
    }

    final class LoaderProbe: @unchecked Sendable {
        let release = DispatchSemaphore(value: 0)
        private let lock = NSLock()
        private var starts: [String] = [], active = 0, maximum = 0, cancelledFirst = false
        var snapshot: ([String], Int, Bool) {
            lock.lock(); defer { lock.unlock() }; return (starts, maximum, cancelledFirst)
        }
        func load(_ request: CompiledDocumentRequest) throws -> CompiledDocumentArtifact {
            lock.lock(); starts.append(request.operation); active += 1; maximum = max(maximum, active)
            let first = starts.count == 1; lock.unlock()
            defer { lock.lock(); active -= 1; lock.unlock() }
            if first {
                guard release.wait(timeout: .now() + 2) == .success else { throw Failure(description: "Owned loader gate timed out") }
                lock.lock(); cancelledFirst = Task.isCancelled; lock.unlock()
            }
            try Task.checkCancellation()
            return try CompiledDocumentArtifact.load(request)
        }
    }

    @MainActor static func testLoaderCancellationBoundsReplacementWork() async throws {
        try await withStore { store, root in
            let probe = LoaderProbe()
            defer { probe.release.signal() }
            store.compiledDocumentLoadArtifact = { try probe.load($0) }
            try prepare(store, root, "abandoned", fixturePDF)
            store.receiveCompiledDocumentBuildStatus(status(store, root, "abandoned"))
            let deadline = Date().addingTimeInterval(1)
            while probe.snapshot.0.isEmpty && Date() < deadline { try await Task.sleep(nanoseconds: 1_000_000) }
            try require(probe.snapshot.0 == ["abandoned"], "First retained loader did not start")
            // Recovery of the same DTO is a new generation too. Supersede it
            // and another project generation while old synchronous work waits.
            store.compiledDocumentObservationFailed()
            store.receiveCompiledDocumentBuildStatus(status(store, root, "abandoned"))
            store.resetCompiledDocument()
            try prepare(store, root, "superseded", fixturePDF)
            store.receiveCompiledDocumentBuildStatus(status(store, root, "superseded"))
            try prepare(store, root, "latest", pdf(["XYZ"]))
            store.receiveCompiledDocumentBuildStatus(status(store, root, "latest"))
            try require(probe.snapshot.0 == ["abandoned"] && store.compiledDocumentPendingLoad?.request.operation == "latest", "Replacement extraction overlapped or latest request was lost")
            probe.release.signal()
            await store.compiledDocumentTask?.value
            let observed = probe.snapshot
            try require(observed.0 == ["abandoned", "latest"] && observed.1 == 1 && observed.2, "Actual loader was not cancelled or replacements grew without a bound")
            try require(store.compiledDocumentCountPresentation.count == 3 && store.compiledDocumentArtifact?.identity.request.operation == "latest", "Abandoned loader published into the current generation")
            let request = try CompiledDocumentRequest(workspace: store.compiledDocumentWorkspace, root: root, operation: "latest", path: store.pdf!.path)
            let refused = await Task.detached {
                withUnsafeCurrentTask { $0?.cancel() }
                do { _ = try CompiledDocumentArtifact.load(request); return false }
                catch is CancellationError { return true }
                catch { return false }
            }.value
            try require(refused, "Cancelled retained-byte loader ignored cancellation at entry")
            observeStore("bounded_cancelled_loader", store, root, ["started": observed.0, "maximum_active": observed.1, "cancelled_abandoned": observed.2])
        }
    }

    final class RetryProbe: @unchecked Sendable {
        private let lock = NSLock()
        private var starts = 0
        let alwaysFail: Bool
        init(alwaysFail: Bool = false) { self.alwaysFail = alwaysFail }
        var count: Int { lock.lock(); defer { lock.unlock() }; return starts }
        func load(_ request: CompiledDocumentRequest) throws -> CompiledDocumentArtifact {
            lock.lock(); starts += 1; let first = starts == 1; lock.unlock()
            if alwaysFail { throw CompiledDocumentCountFailure.invalidArtifact }
            if first {
                // This own file disappears after admission but before open.
                let path = URL(fileURLWithPath: request.physicalPath)
                try FileManager.default.moveItem(at: path, to: path.appendingPathExtension("own-retry-backup"))
            }
            return try CompiledDocumentArtifact.load(request)
        }
    }
    @MainActor static func testArtifactLoadRetriesOnceWithFreshAdmission() async throws {
        try await withStore { store, root in
            let probe = RetryProbe(); store.compiledDocumentLoadArtifact = { try probe.load($0) }
            try await arrive(store, root, "retry", fixturePDF)
            try require(probe.count == 1 && store.compiledDocumentCountPresentation.count == nil && store.compiledDocumentRequest == nil, "Failed load stayed marked pending")
            store.receiveCompiledDocumentBuildStatus(status(store, root, "retry"))
            try require(probe.count == 1 && store.compiledDocumentRetryCount == 0, "Unavailable full admission launched or spent a loader retry")
            let path = root.appendingPathComponent(".latexide/builds/retry/main.pdf")
            try FileManager.default.moveItem(at: path.appendingPathExtension("own-retry-backup"), to: path)
            store.receiveCompiledDocumentBuildStatus(status(store, root, "retry")); await store.compiledDocumentTask?.value
            try require(probe.count == 2 && store.compiledDocumentCountPresentation.count == 9, "Available artifact did not pass fresh admission and one retry")
            store.receiveCompiledDocumentBuildStatus(status(store, root, "retry"))
            try require(probe.count == 2, "Successful retained snapshot was reloaded")
            let failures = RetryProbe(alwaysFail: true); store.compiledDocumentLoadArtifact = { try failures.load($0) }
            try await arrive(store, root, "bounded-retry", fixturePDF)
            store.receiveCompiledDocumentBuildStatus(status(store, root, "bounded-retry")); await store.compiledDocumentTask?.value
            for _ in 0..<4 { store.receiveCompiledDocumentBuildStatus(status(store, root, "bounded-retry")); await store.compiledDocumentTask?.value }
            try require(failures.count == 2 && store.compiledDocumentCountPresentation.count == nil, "Repeated failure allocated unbounded retries")
            observeStore("bounded_fresh_artifact_retry", store, root, ["recovery_loads": probe.count, "bounded_failures": failures.count])
        }
    }

    static func testInvalidGenerationPath() throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("bug273-path-" + UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let expected = root.appendingPathComponent(".latexide/builds/generation/main.pdf")
        try FileManager.default.createDirectory(at: expected.deletingLastPathComponent(), withIntermediateDirectories: true)
        try fixturePDF.write(to: expected)
        let good = try CompiledDocumentRequest(workspace: UUID(), root: root, operation: "generation", path: expected.path)
        try require(try CompiledDocumentArtifact.load(good).identity.sha256 == fixtureSHA256, "Positive authorized generation rejected")
        let alias = root.deletingLastPathComponent().appendingPathComponent(root.lastPathComponent + "-alias")
        try FileManager.default.createSymbolicLink(at: alias, withDestinationURL: root)
        defer { try? FileManager.default.removeItem(at: alias) }
        for spelling in [alias.appendingPathComponent(".latexide/builds/generation/main.pdf").path,
                         expected.resolvingSymlinksInPath().path] {
            let request = try CompiledDocumentRequest(workspace: good.workspace, root: alias, operation: "generation", path: spelling)
            let artifact = try CompiledDocumentArtifact.load(request)
            try require(request.url == good.url && artifact.identity.sha256 == fixtureSHA256 && artifact.data == fixturePDF && artifact.count?.excludingWhitespace == 9, "Own project alias changed PDF/count identity")
        }
        // An explicitly configured output-root alias is a different role
        // from a redirected generation or PDF leaf below that root.
        let builds = root.appendingPathComponent(".latexide/builds")
        let output = root.deletingLastPathComponent().appendingPathComponent(root.lastPathComponent + "-output")
        try FileManager.default.moveItem(at: builds, to: output)
        defer { try? FileManager.default.removeItem(at: output) }
        try FileManager.default.createSymbolicLink(at: builds, withDestinationURL: output)
        for spelling in [expected.path, output.appendingPathComponent("generation/main.pdf").path] {
            let request = try CompiledDocumentRequest(workspace: good.workspace, root: root, operation: "generation", path: spelling)
            let artifact = try CompiledDocumentArtifact.load(request)
            try require(artifact.identity.sha256 == fixtureSHA256 && artifact.data == fixturePDF && artifact.count?.excludingWhitespace == 9, "Configured output alias rejected the genuine PDF/count")
        }
        let aliasedGeneration = output.appendingPathComponent("generation")
        let retainedGeneration = output.appendingPathComponent("retained")
        try FileManager.default.moveItem(at: aliasedGeneration, to: retainedGeneration)
        try FileManager.default.createSymbolicLink(at: aliasedGeneration, withDestinationURL: retainedGeneration)
        do { _ = try CompiledDocumentRequest(workspace: good.workspace, root: root, operation: "generation", path: expected.path); throw Failure(description: "Output alias admitted a redirected generation") }
        catch is CompiledDocumentCountFailure { }
        try FileManager.default.removeItem(at: aliasedGeneration)
        try FileManager.default.moveItem(at: retainedGeneration, to: aliasedGeneration)
        let outputPDF = aliasedGeneration.appendingPathComponent("main.pdf")
        let retainedPDF = aliasedGeneration.appendingPathComponent("retained.pdf")
        try FileManager.default.moveItem(at: outputPDF, to: retainedPDF)
        try FileManager.default.createSymbolicLink(at: outputPDF, withDestinationURL: retainedPDF)
        do { _ = try CompiledDocumentRequest(workspace: good.workspace, root: root, operation: "generation", path: expected.path); throw Failure(description: "Output alias admitted a PDF-leaf symlink") }
        catch is CompiledDocumentCountFailure { }
        try FileManager.default.removeItem(at: outputPDF)
        try FileManager.default.moveItem(at: retainedPDF, to: outputPDF)
        try FileManager.default.removeItem(at: builds)
        try FileManager.default.moveItem(at: output, to: builds)
        for path in [root.appendingPathComponent("main.pdf").path, root.appendingPathComponent(".latexide/builds/other/main.pdf").path, "main.pdf", expected.path + "\0ignored"] {
            do { _ = try CompiledDocumentRequest(workspace: UUID(), root: root, operation: "generation", path: path); throw Failure(description: "Arbitrary/stale generation PDF admitted") }
            catch is CompiledDocumentCountFailure { }
        }
        // Change only an intermediate component after the request was admitted.
        // A leaf-only O_NOFOLLOW open would still accept this regular PDF.
        let parent = expected.deletingLastPathComponent()
        let retained = parent.appendingPathExtension("retained")
        try FileManager.default.moveItem(at: parent, to: retained)
        try FileManager.default.createSymbolicLink(at: parent, withDestinationURL: retained)
        do { _ = try CompiledDocumentArtifact.load(good); throw Failure(description: "Redirected generation parent admitted") }
        catch is CompiledDocumentCountFailure { }
        try FileManager.default.removeItem(at: parent)
        try FileManager.default.moveItem(at: retained, to: parent)
        try FileManager.default.removeItem(at: expected)
        try FileManager.default.createSymbolicLink(at: expected, withDestinationURL: root.appendingPathComponent("outside.pdf"))
        do { _ = try CompiledDocumentArtifact.load(good); throw Failure(description: "Symlink PDF admitted") }
        catch is CompiledDocumentCountFailure { }
        observe("generation_path_refusals", ["positive_sha256": fixtureSHA256, "refused_paths": 4, "symlink_refused": true, "redirected_parent_refused": true])
    }

    @MainActor static func testSourceModesAndPreferences() throws {
        final class Memory: EditorPreferenceStorage {
            var values: [String: Any] = [:]
            func object(forKey key: String) -> Any? { values[key] }
            func string(forKey key: String) -> String? { values[key] as? String }
            func double(forKey key: String) -> Double { (values[key] as? NSNumber)?.doubleValue ?? 0 }
            func bool(forKey key: String) -> Bool { (values[key] as? NSNumber)?.boolValue ?? false }
            func set(_ value: Any?, forKey key: String) { values[key] = value }
        }
        let memory = Memory(), preferences: EditorPreferences
        preferences = EditorPreferences(storage: memory)
        try require(preferences.characterCountMode == .compiledDocument && preferences.showSourceCharacterCount, "Compiled default/visibility wrong")
        let raw = SourceCharacterCountPresentation(preferences: preferences)
        try require(raw.count(in: main)?.excludingWhitespace == 127, "UI56 raw source changed")
        for mode in [EditorCharacterCountMode.source, .latexBody, .compiledDocument] {
            preferences.characterCountMode = mode
            try require(EditorPreferences(storage: memory).characterCountMode == mode, "Stored count mode lost")
        }
        try require(LatexBodyCharacterCount("alma fa").characterCount == 6, "Legacy lexical mode changed")
        try require(LatexBodyCharacterCount(main).characterCount == nil, "Lexical input masqueraded as compiled text")
        preferences.showSourceCharacterCount = false
        try require(raw.count(in: main) == nil && !EditorPreferences(storage: memory).showSourceCharacterCount, "Visibility preference lost")
        observe("source_preferences", ["default": "compiledDocument", "raw": 127, "lexical_plain": 6, "stored_modes": 3])
    }

    private final class ExtractedPageFixture: PDFPage {
        private let extracted: String
        init(_ text: String) { extracted = text; super.init() }
        override var string: String? { extracted }
    }

    @MainActor static func testUnreadableTextAndInvalidPDF() async throws {
        // A controlled PDFKit extraction boundary, not a rendered/scanned-PDF
        // claim. Retain the supplied whitespace string before checking policy.
        for whitespace in [" \n", "\t\r\n\u{a0}\u{2028}"] {
            let document = PDFDocument()
            document.insert(ExtractedPageFixture("VISIBLE"), at: 0)
            document.insert(ExtractedPageFixture(whitespace), at: 1)
            try require(document.pageCount == 2 && document.page(at: 1)?.string == whitespace,
                        "PDFKit extraction-boundary fixture did not retain whitespace")
            do {
                _ = try CompiledDocumentCharacterCount(document: document)
                throw Failure(description: "Whitespace-only page contributed to a precise mixed-document count")
            } catch CompiledDocumentCountFailure.noText {}
        }
        let visible = PDFDocument(); visible.insert(ExtractedPageFixture(" A \n B \t"), at: 0)
        try require(try CompiledDocumentCharacterCount(document: visible).excludingWhitespace == 2,
                    "Visible text with surrounding whitespace must remain countable")
        try await withStore { store, root in
            let textless = pdf([""])
            try await arrive(store, root, "image", textless)
            try require(store.compiledDocumentArtifact?.data == textless && store.pdf != nil, "Textless valid PDF did not reach preview")
            try require(store.compiledDocumentCountPresentation.count == nil && store.compiledDocumentCountPresentation.state == .unavailable(.noText), "Textless PDF fabricated zero")
            let mixed = pdf(["VISIBLE", ""])
            try require(PDFDocument(data: mixed)?.pageCount == 2 && !(PDFDocument(data: mixed)?.page(at: 0)?.string?.isEmpty ?? true), "Mixed PDF fixture lost its text-bearing page")
            try await arrive(store, root, "mixed", mixed)
            try require(store.compiledDocumentArtifact?.data == mixed && store.pdf != nil, "Mixed PDF snapshot did not reach preview")
            try require(store.compiledDocumentCountPresentation.count == nil && store.compiledDocumentCountPresentation.state == .unavailable(.noText), "Mixed PDF silently omitted a textless page")
            try await arrive(store, root, "broken", Data("not a PDF".utf8))
            try require(store.compiledDocumentCountPresentation.count == nil && store.compiledDocumentCountPresentation.state == .unavailable(.invalidPDF) && store.pdfIsOld, "Invalid PDF accepted/count fell back")
            observeStore("unextractable_invalid_pdf", store, root)
        }
    }

    /// Genuine Store + the same normal Runtime/Session, with an owned controlled
    /// compiler copying retained fixture bytes. This is not fresh TeX or GUI proof.
    @MainActor static func testUnopenedInputChangeReachesTerminalPoll() async throws {
        try await withStore { store, root in
            guard let runtime = store.runtime else { throw Failure(description: "Missing genuine Store Runtime") }
            let privateRoot = root.appendingPathComponent(".latexide")
            try FileManager.default.createDirectory(at: privateRoot, withIntermediateDirectories: true)
            try fixturePDF.write(to: privateRoot.appendingPathComponent("count-fixture.pdf"))
            let compiler = privateRoot.appendingPathComponent("controlled-count-compiler")
            let script = """
            #!/bin/sh
            out=''
            while [ "$#" -gt 0 ]; do
              if [ "$1" = '--outdir' ]; then shift; out="$1"; fi
              shift
            done
            /bin/cp .latexide/count-fixture.pdf "$out/main.pdf"
            """
            try script.write(to: compiler, atomically: false, encoding: .utf8)
            try FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: compiler.path)
            _ = try runtime.call("configure_compiler", ["compiler_path": compiler.path,
                "cache_directory": privateRoot.appendingPathComponent("cache").path,
                "output_directory": privateRoot.appendingPathComponent("builds").path,
                "backend": "tectonic", "engine": "xelatex", "timeout_seconds": 30])
            store.build()
            let deadline = Date().addingTimeInterval(5)
            while store.compiledDocumentCountPresentation.state != .ready {
                store.poll(); await store.compiledDocumentTask?.value
                try require(store.failure == nil && Date() < deadline, "Genuine controlled build did not reach ready")
                try await Task.sleep(nanoseconds: 5_000_000)
            }
            try require(store.compiledDocumentCountPresentation.count == 9, "Controlled retained-PDF count wrong")
            store.poll()
            let key = store.lastPollKey, docs = store.retainedDocuments, identity = try measuredArtifact(store).identity
            try require(!docs.contains(where: { $0.id == "chapter.tex" }), "Chapter was already open")
            try "Changed unopened chapter\n".write(to: root.appendingPathComponent("chapter.tex"), atomically: false, encoding: .utf8)
            let staleDeadline = Date().addingTimeInterval(3)
            while store.compiledDocumentCountPresentation.state != .stale {
                store.poll()
                try require(store.failure == nil && Date() < staleDeadline, "Unchanged poll key hid Runtime input staleness")
                try await Task.sleep(nanoseconds: 5_000_000)
            }
            try require(store.lastPollKey == key && store.retainedDocuments == docs, "Fixture changed the open-document poll key")
            try require(store.pdfIsOld && store.compiledDocumentCountPresentation.count == nil, "Unopened input change exposed a current count")
            try require(store.compiledDocumentArtifact?.identity == identity && store.compiledDocumentArtifact?.data == fixturePDF, "Staleness replaced the retained preview/count snapshot")
            observeStore("genuine_runtime_unopened_input_terminal_poll", store, root, ["poll_key_unchanged": true, "retained_bytes_unchanged": true, "controlled_compiler": true])
        }
    }

    @MainActor static func measuredArtifact(_ store: WorkspaceStore) throws -> CompiledDocumentArtifact {
        guard let artifact = store.compiledDocumentArtifact else {
            throw Failure(description: "Expected measured artifact; state=\(store.compiledDocumentCountState), failure=\(store.failure ?? "none")")
        }
        return artifact
    }

    static func digest(_ data: Data) -> String { SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined() }
    static func pdf(_ pages: [String]) -> Data {
        let data = NSMutableData()
        var box = CGRect(x: 0, y: 0, width: 400, height: 300)
        let context = CGContext(consumer: CGDataConsumer(data: data as CFMutableData)!, mediaBox: &box, nil)!
        for text in pages {
            context.beginPDFPage(nil); context.textPosition = CGPoint(x: 30, y: 200)
            let line = CTLineCreateWithAttributedString(NSAttributedString(string: text,
                attributes: [NSAttributedString.Key(kCTFontAttributeName as String): CTFontCreateWithName("Helvetica" as CFString, 16, nil)]))
            CTLineDraw(line, context); context.endPDFPage()
        }
        context.closePDF(); return data as Data
    }
    @MainActor static func withStore(_ body: (WorkspaceStore, URL) async throws -> Void) async throws {
        let base = ProcessInfo.processInfo.environment["BUG273_FIXTURE_ROOT"].map { URL(fileURLWithPath: $0) } ?? FileManager.default.temporaryDirectory
        let root = base.appendingPathComponent("bug273-" + UUID().uuidString).resolvingSymlinksInPath()
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
        try main.write(to: root.appendingPathComponent("main.tex"), atomically: false, encoding: .utf8)
        try chapter.write(to: root.appendingPathComponent("chapter.tex"), atomically: false, encoding: .utf8)
        try "FG\n".write(to: root.appendingPathComponent("nested.tex"), atomically: false, encoding: .utf8)
        // This fixture injects build-status DTOs, not Runtime build jobs. Keep
        // the genuine Runtime/Session while preventing timer queries for those
        // synthetic operation IDs from racing asynchronous PDF extraction.
        var store: WorkspaceStore? = WorkspaceStore(automaticallyPoll: false)
        store!.open(root)
        do {
            try require(store!.failure == nil && store!.selection == "main.tex", "Actual Runtime project failed: \(store!.failure ?? "missing selection")")
            try await body(store!, root)
        } catch { store = nil; throw error }
        store = nil // ARC closes the own Runtime/session; no modal termination path.
        if ProcessInfo.processInfo.environment["BUG273_KEEP_FIXTURES"] != "1" { try FileManager.default.removeItem(at: root) }
    }
    @MainActor static func prepare(_ store: WorkspaceStore, _ root: URL, _ operation: String, _ data: Data) throws {
        let url = root.appendingPathComponent(".latexide/builds/\(operation)/main.pdf")
        try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try data.write(to: url)
        store.operation = operation; store.buildState = "succeeded"
    }
    @MainActor static func arrive(_ store: WorkspaceStore, _ root: URL, _ operation: String, _ data: Data) async throws {
        try prepare(store, root, operation, data)
        store.receiveCompiledDocumentBuildStatus(status(store, root, operation))
        await store.compiledDocumentTask?.value
    }
    @MainActor static func status(_ store: WorkspaceStore, _ root: URL, _ operation: String) -> [String: Any] {
        ["id": operation, "state": "succeeded", "exit_code": 0, "stale": false,
         "pdf_path": root.appendingPathComponent(".latexide/builds/\(operation)/main.pdf").path]
    }
    static func observe(_ step: String, _ fields: [String: Any]) {
        var row = fields; row["step"] = step
        row["nonce"] = ProcessInfo.processInfo.environment["BUG273_NONCE"] ?? "XCTest"
        print("BUG273_OBSERVATION " + String(decoding: try! JSONSerialization.data(withJSONObject: row, options: [.sortedKeys]), as: UTF8.self))
    }
    @MainActor static func observeStore(_ step: String, _ store: WorkspaceStore, _ root: URL, _ fields: [String: Any] = [:]) {
        var row = fields; row["root"] = root.path; row["selection"] = store.selection ?? "none"
        row["count"] = store.compiledDocumentCountPresentation.count as Any? ?? NSNull()
        row["state"] = String(describing: store.compiledDocumentCountPresentation.state)
        row["pdf_sha256"] = store.compiledDocumentArtifact?.identity.sha256 ?? "none"
        row["workspace_generation"] = store.compiledDocumentWorkspace.uuidString
        row["operation"] = store.operation ?? "none"
        observe(step, row)
    }
}

#if !BUG273_CLI
final class CompiledDocumentCharacterCountTests: XCTestCase {
    func testActualTeXWholeDocument() throws { try CompiledDocumentCountControls.testActualTeXWholeDocument() }
    @MainActor func testFocusAndRetainedArtifact() async throws { try await CompiledDocumentCountControls.testFocusAndRetainedArtifact() }
    func testUnicodeWhitespaceAndAllPages() throws { try CompiledDocumentCountControls.testUnicodeWhitespaceAndAllPages() }
    @MainActor func testArtifactReplacement() async throws { try await CompiledDocumentCountControls.testArtifactReplacement() }
    @MainActor func testBuildStatesAndUnavailablePDF() async throws { try await CompiledDocumentCountControls.testBuildStatesAndUnavailablePDF() }
    @MainActor func testLateCompletionAndWorkspaceReset() async throws { try await CompiledDocumentCountControls.testLateCompletionAndWorkspaceReset() }
    @MainActor func testLoaderCancellationBoundsReplacementWork() async throws { try await CompiledDocumentCountControls.testLoaderCancellationBoundsReplacementWork() }
    @MainActor func testArtifactLoadRetriesOnceWithFreshAdmission() async throws { try await CompiledDocumentCountControls.testArtifactLoadRetriesOnceWithFreshAdmission() }
    func testInvalidGenerationPath() throws { try CompiledDocumentCountControls.testInvalidGenerationPath() }
    @MainActor func testSourceModesAndPreferences() throws { try CompiledDocumentCountControls.testSourceModesAndPreferences() }
    @MainActor func testUnreadableTextAndInvalidPDF() async throws { try await CompiledDocumentCountControls.testUnreadableTextAndInvalidPDF() }
    @MainActor func testUnopenedInputChangeReachesTerminalPoll() async throws { try await CompiledDocumentCountControls.testUnopenedInputChangeReachesTerminalPoll() }
}
#endif
