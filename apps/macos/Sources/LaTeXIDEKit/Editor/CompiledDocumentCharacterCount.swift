import CryptoKit
import Darwin
import Foundation
import PDFKit

/// PDFKit's extractable text, over every page, in extended grapheme clusters.
/// Unicode whitespace (Character.isWhitespace) is excluded, including layout
/// line/page separators. Headers, footers and rendered math text are included.
struct CompiledDocumentCharacterCount: Equatable, Sendable {
    let excludingWhitespace: Int
    let pages: Int
    static let maximumPDFBytes = 64 * 1024 * 1024
    static let maximumTextBytes = 32 * 1024 * 1024
    static let maximumPages = 2_000

    init(pdfData: Data) throws {
        try Task.checkCancellation()
        guard !pdfData.isEmpty, pdfData.count <= Self.maximumPDFBytes else { throw CompiledDocumentCountFailure.limit }
        guard let document = PDFDocument(data: pdfData), !document.isLocked, document.pageCount > 0 else {
            throw CompiledDocumentCountFailure.invalidPDF
        }
        try self.init(document: document)
    }

    init(document: PDFDocument) throws {
        try Task.checkCancellation()
        guard document.pageCount <= Self.maximumPages else { throw CompiledDocumentCountFailure.limit }
        var count = 0, bytes = 0
        for index in 0..<document.pageCount {
            try Task.checkCancellation()
            guard let text = document.page(at: index)?.string, !text.isEmpty else { throw CompiledDocumentCountFailure.noText }
            try Task.checkCancellation()
            bytes += text.utf8.count
            guard bytes <= Self.maximumTextBytes else { throw CompiledDocumentCountFailure.limit }
            let pageCount = Self.countExtractedText(text)
            guard pageCount > 0 else { throw CompiledDocumentCountFailure.noText }
            count += pageCount
        }
        // A textless/scanned PDF is unavailable, never a fabricated zero.
        guard count > 0 else { throw CompiledDocumentCountFailure.noText }
        excludingWhitespace = count
        pages = document.pageCount
    }

    static func countExtractedText(_ text: String) -> Int {
        text.reduce(0) { $0 + ($1.isWhitespace ? 0 : 1) }
    }
}

enum CompiledDocumentCountFailure: String, Error, Sendable {
    case invalidArtifact, changedArtifact, invalidPDF, noText, limit, observation
    var explanation: String {
        switch self {
        case .invalidArtifact: "A fordítás hitelesített PDF-artifactja nem érhető el."
        case .changedArtifact: "A PDF-artifact olvasás közben megváltozott. Fordíts újra."
        case .invalidPDF: "A fordítás eredménye nem olvasható PDF."
        case .noText: "A PDF nem minden oldalán érhető el kivonható szöveg; nincs pontos karakterszám."
        case .limit: "A PDF elérte a szövegmérés méret- vagy oldalkorlátját."
        case .observation: "A fordítás aktuális állapotát nem sikerült ellenőrizni."
        }
    }
}

/// Issued only for the current Runtime operation's successful PDF path. Never
/// searches the project for PDFs or derives a PDF from the active editor tab.
struct CompiledDocumentRequest: Equatable, Sendable {
    let workspace: UUID
    let operation: String
    let url: URL
    // Keep the POSIX spelling that was admitted. Foundation standardization
    // may reintroduce a system alias, which O_NOFOLLOW_ANY must reject.
    let physicalPath: String
    let admittedPath: String

    init(workspace: UUID, root: URL, operation: String, path: String) throws {
        guard !operation.isEmpty, operation.utf8.allSatisfy({
            (48...57).contains($0) || (65...90).contains($0) || (97...122).contains($0) || $0 == 45 || $0 == 95
        }), path.hasPrefix("/"), !path.utf8.contains(0), !root.path.utf8.contains(0) else {
            throw CompiledDocumentCountFailure.invalidArtifact
        }
        let supplied = URL(fileURLWithPath: path).standardizedFileURL
        guard supplied.pathExtension.lowercased() == "pdf" else { throw CompiledDocumentCountFailure.invalidArtifact }
        let rootPath = try Self.physicalDirectory(root.path)
        // The configured output root may be an admitted alias. Resolve only
        // that root; a redirected generation below it must still be refused.
        let outputRoot = try Self.physicalDirectory((rootPath == "/" ? "" : rootPath) + "/.latexide/builds")
        let expected = (outputRoot == "/" ? "" : outputRoot) + "/" + operation
        let parent = try Self.physicalDirectory(supplied.deletingLastPathComponent().path)
        guard parent == expected else { throw CompiledDocumentCountFailure.invalidArtifact }
        let artifact = parent + "/" + supplied.lastPathComponent
        var leaf = stat()
        guard lstat(artifact, &leaf) == 0, leaf.st_mode & S_IFMT != S_IFLNK else {
            throw CompiledDocumentCountFailure.invalidArtifact
        }
        self.workspace = workspace; self.operation = operation
        self.physicalPath = artifact; self.admittedPath = path; self.url = URL(fileURLWithPath: artifact)
    }

    private static func physicalDirectory(_ path: String) throws -> String {
        guard let resolved = Darwin.realpath(path, nil) else { throw CompiledDocumentCountFailure.invalidArtifact }
        defer { Darwin.free(resolved) }
        guard let result = String(validatingUTF8: resolved) else { throw CompiledDocumentCountFailure.invalidArtifact }
        return result
    }
}

/// The count and the preview consume these SAME retained bytes. Later pathname
/// replacement cannot change either side. Identity includes the actual digest.
struct CompiledDocumentArtifact: Sendable {
    struct Identity: Equatable, Sendable {
        let request: CompiledDocumentRequest
        let sha256: String
    }
    let identity: Identity
    let data: Data
    let count: CompiledDocumentCharacterCount?
    let countFailure: CompiledDocumentCountFailure?

    static func load(_ request: CompiledDocumentRequest) throws -> Self {
        try Task.checkCancellation()
        let fd = Darwin.open(request.physicalPath, O_RDONLY | O_CLOEXEC | O_NOFOLLOW_ANY | O_NONBLOCK)
        guard fd >= 0 else { throw CompiledDocumentCountFailure.invalidArtifact }
        let file = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
        defer { try? file.close() }
        var before = stat(), after = stat(), named = stat()
        guard fstat(fd, &before) == 0, before.st_mode & S_IFMT == S_IFREG,
              before.st_size > 0, before.st_size <= CompiledDocumentCharacterCount.maximumPDFBytes else {
            throw CompiledDocumentCountFailure.invalidArtifact
        }
        var data = Data()
        while true {
            try Task.checkCancellation()
            guard let chunk = try file.read(upToCount: 65_536), !chunk.isEmpty else { break }
            try Task.checkCancellation()
            data.append(chunk)
            guard data.count <= CompiledDocumentCharacterCount.maximumPDFBytes else { throw CompiledDocumentCountFailure.limit }
        }
        try Task.checkCancellation()
        guard fstat(fd, &after) == 0, lstat(request.physicalPath, &named) == 0,
              sameFile(before, after), sameFile(after, named), data.count == after.st_size else {
            throw CompiledDocumentCountFailure.changedArtifact
        }
        let digest = SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
        try Task.checkCancellation()
        guard let document = PDFDocument(data: data), !document.isLocked, document.pageCount > 0 else {
            throw CompiledDocumentCountFailure.invalidPDF
        }
        let count: CompiledDocumentCharacterCount?, failure: CompiledDocumentCountFailure?
        do { count = try CompiledDocumentCharacterCount(document: document); failure = nil }
        catch is CancellationError { throw CancellationError() }
        catch { count = nil; failure = error as? CompiledDocumentCountFailure ?? .noText }
        try Task.checkCancellation()
        return Self(identity: Identity(request: request, sha256: digest), data: data, count: count, countFailure: failure)
    }

    private static func sameFile(_ a: stat, _ b: stat) -> Bool {
        a.st_dev == b.st_dev && a.st_ino == b.st_ino && a.st_mode == b.st_mode && a.st_size == b.st_size &&
        a.st_mtimespec.tv_sec == b.st_mtimespec.tv_sec && a.st_mtimespec.tv_nsec == b.st_mtimespec.tv_nsec &&
        a.st_ctimespec.tv_sec == b.st_ctimespec.tv_sec && a.st_ctimespec.tv_nsec == b.st_ctimespec.tv_nsec
    }
}

enum CompiledDocumentCountState: Equatable {
    case noPDF, building, loading, ready, stale, failed, cancelled, timedOut
    case unavailable(CompiledDocumentCountFailure)
}

struct CompiledDocumentCountPresentation: Equatable {
    let state: CompiledDocumentCountState
    let count: Int?
    var displayText: String {
        if let count { return "PDF-szöveg: \(count) · whitespace nélkül" }
        let status: String
        switch state {
        case .noPDF: status = "nincs fordítás"
        case .building: status = "fordítás folyamatban"
        case .loading: status = "szövegmérés folyamatban"
        case .stale: status = "korábbi eredmény · újrafordítás szükséges"
        case .failed: status = "sikertelen fordítás"
        case .cancelled: status = "fordítás megszakítva"
        case .timedOut: status = "fordítási időkorlát"
        case .unavailable: status = "nem elérhető"
        case .ready: status = "nem elérhető"
        }
        return "PDF-szöveg: \(status)"
    }
    var explanation: String {
        if case .unavailable(let reason) = state { return reason.explanation }
        return "A PDF-előnézet teljes, sikeres fordításának minden oldalán kivonható szöveg. Swift Character (Unicode grapheme); Unicode whitespace (szóköz, tab, sortörés) nélkül. A fejléc, lábléc és a képlet kivonható szövege is beleszámít. Képpé alakított szöveg és hiányzó PDF-karaktertérkép nem mérhető pontosan. Elavult vagy hibás fordításhoz nincs aktuális szám."
    }
}
