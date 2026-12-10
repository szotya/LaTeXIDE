# Execution ledger — shared native LaTeX IDE

Current increment2026-10-31: [definition navigation](definition-navigation-verification.md), [completed plan](superpowers/plans/2026-10-31-definition-navigation.md), [review/fix dispositions](definition-navigation-review.md). The [Enter/popup follow-up](completion-enter-verification.md), project completion, independent IDE audit and foundation/UI/basic-completion/Codex sections remain chronological evidence for their original increments.

## Accepted scope

- 2026-10-30: the user accepted the design with Apple Silicon-only Mac support, Windows 11 x64 (Intel/AMD), acquired stable open-source compilers with provenance checks, and direct undoable agent edits.
- The user clarified x86 meant the standard x64 release for Intel/AMD; no separate 32-bit application.

## Pre-flight

- Task 2 produces UTF-16/revision/undo contracts consumed by Tasks 3/5/6: shared protocol types and native adapters must use the same indexing and history.
- Task 3 produces a single runtime accessed by GUI and MCP: the bridge must attach, not reopen a separate document model.
- Task 4 produces immutable PDF build generations used by Tasks 5/6: no frontend may treat an old PDF as the latest successful current-source build after a failure.
- Ruling: work directly in the user-provided empty workspace, without Git/worktree helper scripts — no repository exists and Git initialization/commits were not requested; cost: local files/evidence, not commits, are the recovery source.
- Ruling: proceed from the already accepted design without another plan-approval round — the user authorized this implementation and routine execution choices are delegated; cost: subsequent scope changes need corresponding plan updates.
- Tectonic doctor found the app-bundled Tectonic 0.17.0, but smoke compilation failed because its default global cache was outside writable roots. This is NOT a compiler PASS or evidence of a corrupt compiler. Use the acquired compiler with a project-local cache.
- Upstream metadata retrieved: Rust stable 1.99.1; Tectonic stable 0.17.0 with arm64 Mac and x64 Windows MSVC asset digests; Windows App SDK 2.6.4; C++/WinRT 3.0.260818.1; rmcp 3.8.0; interprocess 2.4.7.
- Malwarebytes URL reputation for the official Tectonic release page: unknown. It did not scan binary content and does not establish malware-free status. No local `clamscan` was found on PATH.

## Tasks

- Task 1: acquisition complete — seven official pinned archives hash-verified; Rust 1.99.1 installed locally; Tectonic 0.17.0 Mac arm64 and Windows x64 MSVC binaries acquired and architecture-checked. Release qualification remains pending due to the advisory findings below.
- Task 2: core contracts pass — 13 tests cover Unicode/UTF-16, stale revisions, direct user/agent edits, delta undo/redo after save, BOM/CRLF, disk conflicts, traversal and retargeted symlinks. Evidence: `evidence/core-red.log`, `evidence/core-green.log`. Edits return compact metadata so typing does not serialize a full document each time.
- Task 3: C ABI and same-runtime local IPC contracts pass — C lifecycle/edit/save/undo/redo harness and three real socket integration tests passed. The Rust workspace also type-checks for x86_64-pc-windows-msvc (`evidence/windows-rust-check.log`); no Windows native runtime was executed.
- Task 4: implemented and locally verified — six supervisor tests and three runtime integration tests pass. TeX Live 2026 produced a real PDF; offline compilation is separately proved in the compiler-review evidence. Windows execution remains unrun.
- Task 5: Mac/MCP foundation implemented and real local workflow verified; release/performance/accessibility and broad real IME qualification remain incomplete.
- Task 6: source/project/build procedure implemented; five-crate Rust Windows cross-check and portable adapter functions pass on Mac. Windows restore, native linking and runtime unrun because no environment is available.
- Task 7: one fresh-context whole-foundation review completed; six Important findings fixed in one reproducing-test pass. Local evidence and docs updated; full two-platform/student-release acceptance remains incomplete.

## Decisions and observed failures

- Ruling: copy verified Rust component payloads directly into the project prefix instead of running the upstream shell installer — its option parser split the `T9 Data` prefix at the space (`Option 'Data/…' is not recognized`). A path-with-spaces regression test failed first and now passes. No global toolchain or shell environment was changed.
- Tool acquisition tests: 5/5 pass, including SHA-256 mismatch, tar traversal, escaping symlink and space-containing prefix.
- Native compiler sample: the first run's explicit system font name was unavailable. The portable fixture now selects font files supplied by the bundle. Basic Hungarian Unicode + math PDF compiled successfully, then compiled successfully again with `--only-cached`. This is not a full template compatibility or malware certification.
- A local socket bind probe confirmed default execution sandbox denial (`errno=1`); the explicitly scoped /private/tmp IPC integration tests passed when run with the needed tool permission. This was an environment restriction, not a failed document-state contract.
- Ruling: Tectonic 0.17.0 prebuilt release is a development/test candidate, not release-qualified — exact-version advisory matching of its 437 locked crates found 14 affected package versions, 33 advisories in total. Some may be optional/build/dev-only; runtime reachability and native C dependencies remain unassessed. No package was classified malicious by that check, but this does not prove absence of malware. Evidence: `evidence/acquisition/tectonic-advisories.json`. Cost: compiler selection/patching and platform qualification remain required before a student release.

## Compiler integration and requested cross-platform handoff

- TeX Live 2026 is the primary compiler basis after the targeted Tectonic review. Official Unix and Windows installers passed GPG/SHA-512 verification. The project-local Mac installation is approximately 209 MB / 63 package records. Unicode, accented paths, multiple files, fonts and math compiled with OS-enforced network denial. This establishes the tested local scope, not universal compatibility or malware certification.
- Supervisor tests: `bash scripts/cargo-local.sh test --workspace --offline` → 19 contract tests pass (13 core, 6 build); actual runtime: `python3 tests/compiler_runtime_contract.py` → 3 pass. The runtime test first exposed credential-env inheritance and loss of the latexmk bin alias through canonicalization; restricted environment and alias preservation fixed them.
- TeX Live package format generation needed a private space-free TMPDIR because upstream tlmgr passed an unquoted status-file path. The project prefix and HOME remained unchanged.
- The user confirmed there is currently no Windows machine/runner and requested maintained Markdown and a reusable Windows/future-Linux skill. Added `docs/DEVELOPER_HANDOFF.md`, project `AGENTS.md`, and `skills/latexide-platform-development/` with target references. No global memory or personal skill was changed.
- Skill validation: the official quick validator initially lacked PyYAML. Installed that helper dependency only under `.local/skill-validation`; the validator then returned `Skill is valid!`. A fresh-context forward check recovered the platform boundaries and shared edit/undo contract, and found two stale status rows now corrected. See `docs/skill-validation.md`.

## Native Mac, MCP and Windows source phase

- Official rmcp 3.8.0 + Tokio 1.54.1 bridge added. A real stdio client test failed first for the absent binary, then initialize/tools/read-dirty/direct-edit/agent-save/native-undo/revision-conflict passed. Agent cannot configure the compiler.
- Added native SwiftPM/AppKit/SwiftUI/PDFKit `.app` and project-local build/run scripts. Explicit Rust static linking, bundled local TeX Live and bridge, no developer-home path in product code.
- Native tests exposed and fixed surrogate-boundary acceptance, incorrect FileEntry cast on project open, and SIGPIPE in the Swift host's shutdown (the last was hidden by Python's signal defaults). Evidence: `swift-adapter-red.log`, `swift-project-red.log`, `swift-tests.log`.
- Real CUA UI probe opened our disposable project, observed MCP comment at r2 after agent save, used native Edit→Visszavonás (r3/dirty), saved, compiled with bundled TeX Live and observed Hungarian PDF text/math in PDFKit. One debug RSS snapshot: 174080 KiB/170 MiB. A hardware Cmd+Z attempt did not visibly change state; menu undo was the verified UI action, and direct key-routing is checked separately in the native adapter test.
- Windows C++/WinRT/WinUI source, UTF-16 adapter, IME/history mapping, PDF page view, pins and PowerShell build script added. Official nuspec inspection exposed modular transitive dependencies; native/universal groups yield 16 pinned packages. Full SDK includes WebView2/AI SDK dependencies; no such control/model is instantiated by this product. No Windows native build success is claimed.
- Ruling: compact metadata polling is used for the first native host instead of the proposed event callback — same runtime/revision contract is preserved; cost: idle polling remains and must be measured/replaced for later optimization.
- Ruling: preserve unsaved data by requiring the running app to close normally before scripted rebuild, rather than force-killing it. Cost: run script may stop until the developer closes the old instance.
- User-requested Markdown and skill references updated for file-entry shape, native composition, IPC host signals and actual Mac/Windows commands.

## Final independent review and fix pass

- Reviewer verdict before fixes: request changes; 0 Critical, 6 Important, 3 Minor. Full findings, scopes and author rulings: `docs/foundation-review.md`. No second review is claimed.
- Final: fixed unsaved Mac project switch — `testProjectSwitchPreservesUnsavedWorkspace` RED→GREEN.
- Final: fixed rejected composition lock in core/native adapters — IPC near-limit rejection and AppKit rollback/edit-again tests RED→GREEN; Windows recovery code source updated, execution unrun.
- Final: fixed dotted filename PDF path — controlled-child `dotted_source_filename_retains_the_complete_pdf_stem` RED→GREEN.
- Final: fixed actual XeLaTeX diagnostics — captured-style fontspec `file:line:` regression RED→GREEN.
- Final: fixed Windows prefix disagreement — profile/script/docs aligned to `.local/texlive-windows-x64`; low-impact path correction, source consistency checked, no mirrored unit test added.
- Final: fixed hardcoded Mac installer profile — different checkout with spaces renderer test RED→GREEN; effective generated profile included in command evidence. Complete second installation unrun.
- Final suites: Rust 21/21 (13+8), Swift 7/7, IPC 5/5, real MCP 1/1, compiler runtime 3/3, profile renderer 1/1; all-five-crate MSVC x64 type-check passed.
- Final: minor (deferred): separate MCP save without a revision change can leave the Mac modified badge stale; core state/save/history are correct.
- Documentation minor findings were reconciled under the user's explicit ongoing Markdown/skill maintenance request. The local Codex Run action now points to the canonical script.
- Final: Ruling: retain all nine reviewer-set-aside scopes as explicit unqualified work rather than claim a full release — Windows/hardware/accessibility/lifecycle, deferred IDE functions and external disk freshness, malware/corpus/snapshot, TeX filesystem isolation, release memory, and adversarial hardening remain unproven. Cost: this is a verified local foundation, not a completed two-platform student release. Full item-by-item rulings and costs are in `docs/foundation-review.md`.

## Final local artifact and maintained documentation

- The final `.app` rebuilt successfully; `file` confirms arm64, `otool` confirms system AppKit/SwiftUI/PDFKit and static Rust linkage. `codesign --verify --strict` exit 0 after omitting the docs-disabled TeX tree's optional dangling `man` alias from the generated bundle only. Evidence: `macos-app-build.log`, `macos-codesign-check.log`, `macos-app-manifest.json`.
- Fresh C harness was relinked against current static Rust and passed. Python acquisition/profile units: 6/6; project skill formal validator: valid; six handoff/skill Markdown entrypoints had no broken links.
- Final visual reinspection: UNRUN/blocked by CUA ScreenCaptureKit -3812, repeat after reconnect/reset also failed. The pre-review GUI cycle was observed; post-fix build/native tests do not claim a second visual pass. The running saved test instance was preserved.
- All material Mac work, fixes, version/platform boundaries and remaining checks are recorded in the central handoff, this chronological ledger, verification/review documents, and the project skill/reference files. No global skill/memory, Git repository, remote publication or system-wide tool installation was created.

## Developer UI refinement — new user request

- User requested UI much closer to JetBrains + VS Code, polished and developer-friendly. Follow-up specifies several prepared palettes, system-following and fixed appearance, and syntax colors for LaTeX constructs with readable prose.
- Current user-edited `evidence/mac-gui-project/main.tex` is preserved; its visible extra prose is not a fixture to overwrite. Inspect source/UI without changing that document.
- Design and plan: `docs/superpowers/specs/2026-10-30-developer-ui-design.md`, `docs/superpowers/plans/2026-10-30-developer-ui.md`. This is authorized native UI refinement of the existing architecture; direct implementation remains the execution method.
- Baseline live CUA/AX works again. Screenshot capture is visibly reduced/distorted; it is not suitable as the only visual-quality evidence. Existing core/runtime/IME contracts must remain intact.

### UI phase: shared syntax, palettes and retained tabs

- Added bounded Rust lexical coloring and additive `get_syntax` operation. Six new syntax contracts pass with the existing 21 Rust contracts. Native read responses now carry actual BOM/EOL metadata. Runtime syntax request is revision protected and leaves source/history unchanged; IPC suite6/6 passes.
- Shared local resource package `shared/ide-theme` carries four palette families × light/dark. Both palette contrast and persisted System/Light/Dark selection tests passed across all eight variants. No external UI dependency was added.
- New file tabs retain dirty Rust documents/history when hidden. Native tab tests pass. The existing ten-retained-document budget remains explicit; hiding a tab is not core eviction. Metadata refresh now updates dirty flags even when an agent save leaves revision unchanged.
- The native editor's new highlighter changes text attributes only, defers marked text and restricts syntax requests to visible windows. New gutter/current-line and caret helpers are under test. The first complete UI compile exposed an app-module access-level mismatch in the Find command; corrected before runtime acceptance.
- UI source now contains custom compact chrome/activity rail, project hierarchy, source tabs/breadcrumb, native PDF tools, diagnostics/output panels, Quick Open/commands and appearance popover. Rendered acceptance remains pending; source/build is not visual proof.

- Execution update: the independent Windows adapter/source task was delegated under the applicable dispatching-parallel-agents workflow after fixing the shared palette/syntax contract. Mac/shared implementation remains in this session; one fresh whole-change review will cover the integrated result.

### UI phase: visual validation and Windows integration

- Controlled native renders now show the compact layout, syntax/gutter, real tabs and actual separately compiled PDF in four palette/appearance combinations. Scope is explicit in `evidence/ui-redesign/render-scope.json`: not live screen capture; PDFPage is vector-drawn at the PDFView coordinates because the off-screen AppKit cache excludes GPU tiles.
- First renders exposed oversized default panels and deferred initial highlighting. Corrected: project panel230px, output160px, preview42% default, accessible drag dividers, immediate initial/theme color pass; ordinary edits remain debounced. A PDF observer publishing during view update was deferred to the next main-queue turn.
- Native tests13/13 passed before final packaging, including non-mutating attribute recolor, IME deferral, tab dirty/history retention and theme contrast/preferences; controlled render1/1 passed separately. These are narrower than live desktop acceptance.
- Live CUA later failed with ScreenCaptureKit -3811/-3812 and a Dock timeout. Read-only IPC independently confirms the existing user sample is still saved at r25, build succeeded. Its content is preserved.
- Windows source delegation returned compact layout, shared palettes, System/fixed modes, attribute-only coloring, native Find/gutter, plain-text paste, retained tabs and actual status. Parent reran structural checker (5XML/42handlers) and both portable C++ harnesses: PASS. Windows native compilation/render/runtime remains unrun. Full port record: `docs/windows-ui-port.md`.
- Final lexical refinements cover optional prose-title delimiters and text-mode prose inside math. An840000-byte late-window debug measurement was32ms before that refinement; this is a narrow lexer timing, not app latency/RAM qualification.
- Packaging now stages/verifies before promotion and retains the prior bundle rather than truncating a running executable. A Rust archive content stamp triggers Swift relinking for Rust-only changes. No user project file was altered by these packaging changes.

## PAUSED at user request — 2026-10-30

The user explicitly requested a pause until tomorrow. Stop further implementation, builds, tests and UI actions until an explicit continuation. Current code, verified outcomes, running-app preservation and remaining documentation closure are recorded in `docs/PAUSED-HANDOFF.md`. No active build/test/reviewer remains.

## Resumed and developer-UI closure — 2026-10-31

- User explicitly resumed the paused task. The pause checkpoint is historical; no new architecture approval or feature scope was introduced. No application source changed during this continuation.
- Reconciled the final UI implementation and single fresh review: two P2 findings, both fixed in the prior one-pass correction. Final: fixed Mac selection/viewport state across tab switching and final-tab destruction/recreation — `EditorViewportTests.testTabSwitchAndLastHideRestoreSelectionAndViewport` actually failed with collapsed selection/y0 before the restore change, then passed; scalar-boundary restoration also passes. Full native suite:15pass,1opt-in render skipped; render separately1pass. Evidence:`viewport-behavior-red.log`, `native-tests.log`, `native-render.log` under `evidence/ui-redesign`.
- Final: fixed Windows project fallback leaving Build pointed at another/missing main file — `ProjectFiles.h` chooses per-project `main.tex`/first TeX file and OpenFolder assigns it before Load. Portable helper checks pass. Source-provable finding, not a fabricated native Windows RED/runtime result; target validation remains unrun.
- Final suite evidence from2026-10-30: Rust29 (13document+8syntax+8build), native15, IPC6, real MCP1, compiler-runtime3, all-five-crate MSVC x64 type-check, Windows5XML/42handlers and both pure C++ harnesses pass. Resume compared packaged artifact hashes, Rust archive stamp and input timestamps: all match, no newer source input. Unchanged suites/build/review were not repeated merely because the chat resumed.
- Final: Ruling: keep lexical highlighting without full TeX macro expansion — ordinary syntax is distinguished while custom semantic macro meanings are not inferred — cost: incomplete semantic interpretation remains explicit.
- Final: Ruling: keep visual hiding with retained core documents, not eviction — unsaved source/history survive and hidden documents remain reachable — cost: hiding still occupies the ten-retained-document budget.
- Final: Ruling: Windows Quick Open/commands/PDF remain source-level partial parity — filename filter/action menu/page rendering are the implemented controls — cost: no fuzzy-popup/searchable-command/PDF-text parity claim.
- Final: Ruling: preserve unrun platform/hardware/capture boundaries — Windows native execution, hardware input/OS-theme/accessibility/release qualification require their own proof — cost: tested Mac development implementation is not a full two-platform student release. Full reviewer dispositions:`docs/developer-ui-review.md`; Windows title-bar/RichEdit/parity decisions:`docs/windows-ui-port.md`.
- The old GUI runtime was clean (two documents; successful build) and quit normally. Launched the final canonical app and opened only our separate demo. A real packaged-bridge stdio MCP process inserted/saved a Unicode comment r2. Native AX displayed it. Native Edit→Visszavonás removed it; IPC proved r3/dirty with the prior agent save still on disk. Native File→Összes mentése restored clean baseline. Toolbar Build succeeded/nonstale and produced a16665-byte PDF. The original user sample's hash stayed unchanged. Evidence:`evidence/ui-redesign/resume-2026-10-31/{before-restart.json,live-mcp-edit.log,live-undo.json,live-build.json,live-final-state.json}`.
- CUA `super+z` did not produce an observed edit; native menu undo is verified, hardware shortcut acceptance is not. ScreenCaptureKit -3812 returned on the Build observation and rebind, so final post-build PDFKit display/readable screenshot remain unobserved. The valid runtime PDF, earlier live PDFKit observation and controlled native renders stay distinct. No forced shutdown or stored theme/font change was performed; a normal restart resets ephemeral tabs/zoom.
- Closed remaining documentation: UI-plan checkboxes with explicit qualification gaps, current handoff/package-manifest pointers, historical pause/foundation boundaries, README, Windows-port integration and skill-validation procedure. Reusable UI/Windows/Linux skill references already contain the shared contracts. The previous dirty-marker minor was resolved by revision-independent metadata refresh during UI work; it is no longer an open deferred minor.
- Fresh closure checks:17 Markdown documents /51relative targets,0broken; skill formal validator `Skill is valid!`; strict ad-hoc bundle signature valid;4packaged artifacts and Rust relink stamp match. Reports:`markdown-links.json`, `skill-validation.log`, `codesign.log`, `bundle-integrity.json` under the resume evidence directory. Relative-target check excludes web/anchor validation.
- Ruling: preserve the local checkout and rollback bundles — no Git repository/integration target exists and no commit/push/publication was requested — cost: source/evidence files remain the local recovery record. No finishing-branch menu, merge, cleanup or repeated review is applicable.

## Native IDE intelligence — 2026-10-31

- The user resumed explicitly and requested actual Cmd+Z verification, a coherent customizable premium IDE for research/development, a native assistant using an existing local agent and command candidates while typing LaTeX. Confirmed choices: native panel + **Codex CLI**. Work proceeded under the accepted architecture and prior local authorization, without another permission loop. Design/plan and `docs/IDE_PRODUCT_DIRECTION.md` record the workflow/capability boundary; `AGENTS.md` now requires this product-quality context.
- Keyboard diagnosis used a separate native event probe. On `com.apple.keylayout.Hungarian`, CUA `super+z` produced logical y/keyCode6, while `super+y` produced logical z/keyCode16. A real saved MCP edit r4 was undone by actual logical Cmd+Z to r5/dirty, redone to r6/clean (matching saved content), then undone/saved to baseline r7/clean. Evidence: `evidence/keyboard-2026-10-31/{KeyEventProbe.swift,events.jsonl,actual-undo.json,actual-redo.json,actual-saved.json}`. No system layout change or physical-key/Cmd+Y alias was added.
- A real focused-field regression was then reproduced: SourceTextView could consume another native editor's shortcut and mutate Rust history. Added first-responder ownership and menu routing through `WorkspaceStore.undoCommand/redoCommand`; focused native prompt/Find fields retain their own UndoManager. Logical y and extra Option/Control combinations are not stolen. KeyboardRoutingTests and layout/save/redo characterization pass.
- Shared completion added in `crates/latexide-core/src/completion.rs`, Workspace API and additive protocol/FFI `get_completions`. It borrows current authoritative text, returns bounded UTF-16 replacement/candidate/argument positions, preserves existing arguments/stars and avoids comment/verbatim/escaped input. Six contracts pass after absent-API, argument and star reproductions. `tests/ipc_contract.py` now checks dirty authoritative source/stale revision/nonmutation. This is an authored initial command catalog, not a full language server/project macro index.
- Native completion added in `Editor/CompletionController.swift` and NativeEditor hooks: themed non-key popup,80ms query debounce, Up/Down/Tab/Enter/Escape, first argument, one shared undo, document/revision/caret/text freshness, selection/IME/focus/scroll teardown and persisted off switch. No external UI dependency. Actual own-fixture typing showed the candidate popup; Down+Tab inserted `\subsection{}`, Cmd+Z/redo worked, and the fixture was restored clean.
- Independent assistant implementation was delegated only under the applicable dispatching-parallel-agents skill and limited to its Assistant source/test boundary. Parent integrated a single PDF/Assistant inspector, durable dimensions/mode/completion preference and project/window lifecycle. The subprocess JSONL transport is bounded, nonblocking, per-pipe SIGPIPE protected, cancels before turn ID and stops owned children on EOF/timeout/deinit. Private descriptor/project binding and late-event rejection are tested. Model/provider comes from existing Codex configuration; Connect only initializes, Send creates an ephemeral thread. No global auth/config write request was added.
- The assistant's raw filesystem policy is read-only, other inherited MCP servers/apps/shell/web are disabled per thread, and project operations use the current protected IDE bridge. Native transcript/tool/Stop/error states are real. Unsent text/attachments live in AssistantSession through PDF/hide view recreation; explicit project/new-conversation reset clears them. Conversation history is window-local, not persisted to disk. The CLI observed is `Codex Desktop/0.166.0-alpha.5.1`; alpha/provider-wide production qualification is not claimed.
- One fresh integrated read-only review reported0Critical/3Important/1Minor; author regraded the concrete popup ownership leak Important. All four findings reproduced/fixed in one pass: prompt/attachment loss, starred-command duplication, stale Return/Tab consumption and popup retain cycle. Review-specific RED logs and author dispositions: `docs/intelligence-review.md`. No second review was performed.
- Actual model validation found an additional real integration failure: `auto` MCP approval still prompted and `never` rejected `read_document`. A new controlled subprocess regression failed first (`assistant-live-approval-red.log`). The transient config now lists exactly nine existing IDE tools in `enabled_tools` and grants per-tool `approve`, leaving unknown defaults at `prompt`. Installed schema, official config docs and OpenAI resolver source confirmed the semantics. Entire assistant group then passed16 active tests (`assistant-live-approval-green.log`). Global permissions/config were not changed.
- Final app live sequence on our own `evidence/intelligence-2026-10-31/demo-project`: actual Codex `workspace_info/read_document` completed and returned the correct title; second successful turn read and applied one requested Unicode comment without saving. IPC proved r2/agent/dirty and unchanged disk. Source Cmd+Z → r3/clean; Shift+Cmd+Z → r4/dirty. Composer-local Cmd+Z left source at r4; source Cmd+Z → r5/clean baseline. Toolbar Build succeeded/nonstale,16664-byte PDF; live PDFKit text and readable screenshot observed. User original hash stayed unchanged. Reports: `live-*.json`, `live-build.json`, `live-ui-observations.json`. One earlier model read failed before the fix; the two successful model turns are not substituted fixtures.
- Live-tool boundaries: CUA NSOpenPanel's Open button remained disabled for the own fixture, so the existing `--project` developer argument selected it. A renamed old bundle sharing the identifier was closed normally before selecting the intended process; no forced kill. This does not establish a native picker defect. The Hungarian CUA logical mapping is documented; broad physical keyboard/IME/accessibility validation remains separate.
- Final current checks: `bash scripts/cargo-local.sh test --workspace --offline`35pass; staged `bash scripts/build_macos.sh`exit0; canonical Swift test invocation46executed/43pass/3opt-in skips/0failures; opt-in controlled native render2/2; installed-CLI initialize-only1/1. Fresh IPC7/7, stdio MCP1/1, actual TeX Live compiler3/3 and all-five-crate MSVC x64 check PASS. Evidence: `evidence/intelligence-2026-10-31`. Full native suite was rerun after the actual-model approval fix; pure Rust remained unchanged afterward.
- Windows/Linux implications: shared query is available/type-checked, but completion popup, focus/menu and Codex client are currently Mac implementations. Port native process/input/IME/draft/lifecycle behavior with real target tests. No Windows native runner or Linux UI appeared. Updated handoff/README/skill references preserve this distinction. Remaining real-IDE capabilities and release validation are tracked in the product direction rather than represented by decorative controls.
- Closure: `codesign --verify --strict --verbose=2 dist/LaTeXIDE.app`exit0; arm64 confirmed; new `macos-app-manifest.json` hashes4artifacts and matches canonical palette/Rust archive stamp with0newer source inputs. Initial ad-hoc manifest helper used the wrong canonical JSON path; correcting it to `shared/ide-theme/Sources/IDEThemeAssets/Resources/editor-themes.json` completed the check, without a product change. Formal skill validator valid;28Markdown documents/75relative targets,0broken. Reports are in the intelligence evidence root. App remains open on the restored clean own fixture and successful PDF. All source/evidence/documentation remains local; no commit, remote publication or global skill/memory update occurred.


## Project-aware completion — 2026-10-31

- User explicitly requested own macros, ref labels and cite BibTeX keys, plus continued MD/skill maintenance. Ruling: extend the existing Rust/native design inline under the existing authorization; no extra approval, Git initialization/commit or remote publication. A full language-server migration or per-keystroke filesystem scan was not needed. Design/plan: `docs/superpowers/{specs/2026-10-31-project-completion-design.md,plans/2026-10-31-project-completion.md}`.
- Task1: shared index/context implemented in completion/tex_scan/project_index/workspace.12real missing-feature RED tests preceded product code; initial17project contracts passed, then context-boundary/comment-env regressions and review tests expanded this to21. Query does not open editor documents or mutate history; active/open buffers shadow disk, including dirty cross-file agent edit/undo. Own macro signatures, reference/citation lists, BibTeX nesting/pseudoentries, scalar/full-key ranges, duplicates and limits are covered by real filesystem tests.
- Explicit budgets:128files/8MiB/1MiBper-file/8192symbols/10000visited/20candidates. Source errors/limits yield partial coverage. Path strings share storage per file. Discovery/metadata cache1s, forced unopened content re-read on acceptance even with identical size/mtime. Ruling: retain deterministic lexical precedence active → other open sorted → remaining sorted, rather than infer TeX execution/include order; cost: dynamic scope/conditional/package semantics remain future work.
- Measured same101file/~3.8MiB corpus: unoptimized core cold208–225ms/warm p95~.17ms. Prose-skipping allocation refactoring alone did not materially reduce that debug cost. Ruling: optimize only latexide-core in the dev profile (`opt-level=2`), preserving debug symbols/assertions and other crates' profile; cost: optimized-core debugger stepping can be less direct. Final cold17.854ms/warm p50.028ms/p95.033ms; these are core-only timings, not complete keystroke/render/release/RAM measurements.
- Task2: additive `refresh_project` and item kind/index metadata wired through protocol/FFI. Actual preserved-time IPC regression first returned sec:old, then9/9socket tests PASS. Native RED proved stale-other-buffer/disk acceptance; parent added forced query + exact range/insertion/selection validation and correct stale Enter/Tab fallthrough. Actual AppKit insert/caret/one undo and zero-match partial-status tests pass. One test execution was interrupted because a deliberately failing case's cleanup opened a modal dirty termination prompt; only its own temp-fixture cleanup was corrected to save before termination. An intermediate wrong-caret status test was corrected to marker-derived native selection, without a product change.
- Task3: current themed popup has macro/ref/bib type badge and actual file/line; partial state is visible in popup and status bar even with no items. New opt-in `ProjectCompletionRenderTests` produced three genuine core-backed native renders,1PASS, separately inspected. No mock language service or model call was used.
- Single fresh read-only integrated reviewer found P1 overlapping malformed lookahead, P2 early closing brace in an unfinished list and P3 missing comma-space suggestions. Author accepted all and regraded P3 Important because it affects a common typing action. One fix pass, no re-review: all3core reproductions RED→GREEN; both list bugs also native RED→GREEN. Literal env short lookahead, fast macro/arity parsing and aggregate signature budget replaced overlapping scans. Own900KB begin-case5.398s →43.242ms; five near-limit variants now3.8–43.3ms with a generous1s regression guard.
- Additional fix in same pass: an already complete key made native acceptance return false and insert a literal Tab/history entry. Actual AppKit RED showed `ref{sec:overview\t}`/r2 instead of unchanged r1; identical current candidate now consumes acceptance and sets caret without editing/history. Full current native suite remains green. Review findings and every declined scope/ruling: `docs/project-completion-review.md`. No deferred review minor remains.
- Live preflight found the prior intelligence sample was user-origin r25/saved, not the old r5 baseline. Hashes of that saved source and the original mac-gui-project sample were recorded and preserved. Normal Cmd+Q, staged app launch via existing --project into a new own seven-file fixture. CUA -3811 required reset/rebind; AX/input then worked, screenshots remained tiny/distorted. Do not claim readable live screenshot; actual controlled PNGs are separate.
- Live macro: typed my after slash (two native char transactions), Down+Tab → mynorm{} r4/tx3; actual logical Cmd+Z → prefix r5, redo → insertion r6, further undo restored slash r9/clean. Live reference: other-file sec:methods r2, undo r3/clean. Live citation: comma-space after knuth1984 accepted unused lamport1994 r2, undo r3/clean. Exact snapshot reports under `evidence/project-completion-2026-10-31/live-*.json`.
- Live dirty project: protected same-session IPC agent renamed methods label to sec:methodology, r2/dirty, no save; active reference stayed r3. Native query offered/inserted that dirty definition (reference r4). Two actual Cmd+Z actions restored candidate then agent definition. Toolbar Build succeeded/nonstale,11889-byte PDF; PDFKit AX showed title/resolved reference/E[X]. All5retained documents clean, previous user inputs hashes unchanged. No new model turn/global config/preference change. Existing diagnostics retain3initial-pass rerun warnings despite the resolved final PDF; final-pass filtering is a later compiler/UI quality task.
- Final verification: `cargo-local.sh test --workspace --offline -- --nocapture`56PASS (13doc+8syntax+6base+21project+8build); final staged Mac build exit0; canonical Swift suite56executed/52PASS/4opt-in skips/0failures; separate project render1PASS; fresh IPC9, stdio MCP1, actual TeX Live runtime3; all-five-crate MSVC x64 type-check PASS. Four opt-in skips are prior CLI handshake, prior two render methods and the new project render; new render ran separately. No changed assistant/provider claim is inferred.
- Task4: current handoff, README, product capability matrix, latest-verification pointer and project skill/reference routing updated. Windows/Linux must port the actual fresh/native/scalar/IME/status behavior; their native execution remains unrun. Full TeX expansion/LSP/include graph and release/RAM/accessibility/corpus evidence remain open. Package/hash/formal skill/link closure is recorded in the final verification artifacts.

- Final native acceptance polish was also reproduced before change: pending refresh reopened the just-accepted complete key popup. `accepted-popup-red.log` then native57executed/53PASS/4opt-in skips after remembering the final accepted context. No second review; same fix pass.

- Final closure: restarted the final package after popup suppression, repeated comma-space citation Tab, then Down moved the source caret (column29→30), proving normal source navigation resumed. Undo restored clean source; fresh PDF/PDFKit succeeded,11901bytes. `live-final-package.json` records the later two-document clean session separately from the earlier full workflow. Strict ad-hoc signature valid;4artifacts hashed, palette/core-stamp consistent,0newer source inputs. Formal skill valid;33Markdown/92relative targets/0broken. Artifacts remain local and the latest app stays open on the clean own sample/PDF.

## Enter popup follow-up — 2026-10-31

- User reported that Enter selected a completion but only Escape closed its chooser. Initial real-window Return/keypad characterization passed against existing product code; live `sec` → `section{}` and project reference acceptance also worked. The user subsequently reported correct behavior. Original stuck state/cause not reproduced; no production fix or RED→GREEN claim is made.
- Added `CompletionKeyboardTests.swift`: five real NSWindow/NSEvent cases (Return, keypad Enter, Down-selected macro, exact reference no-op, citation list). Assert the retained popup is invisible/detached after acceptance and pending debounce/color callbacks, source remains first responder, next Enter inserts newline, and undo preserves the transaction boundary. All5PASS on first execution. Existing stale/IME/field-focus suites remain in the full run.
- Canonical handoff Swift command with `--filter CompletionKeyboardTests` →5PASS; full command →62executed/58PASS/4opt-in skipped/0failures. Logs: `evidence/completion-enter-2026-10-31/{keyboard-initial,keyboard-tests,native-tests}.log`. The four opt-in cases were not rerun for this test/documentation-only follow-up.
- Existing bundle checked rather than rebuilt: four packaged hashes equal the project-completion manifest, no newer production inputs, `codesign --verify --deep --strict --verbose=2 dist/LaTeXIDE.app` exit0. No Rust/compiler/model/provider/Windows check rerun is implied; their prior reports stay historical.
- Live source/AX and tiny distorted screenshots are separate from precise native popup visibility assertions. User continued editing main.tex to r6/dirty during the live check. Stopped global undo; restored only the two exact own-test buffers through expected-revision edits. Main contents/revision/dirty state and all disk hashes remained unchanged by restoration; app stays open with user work. Reports: `live-before.json`, `live-restored.json`, `live-observations.json`.
- Updated handoff/README/latest verification and reusable keyboard guidance in project skill references. Windows/Linux must verify actual target event → insertion → popup disappearance → source focus → ordinary next Enter with their native controls. Their native execution remains unrun. No commit, publication, app restart, preference change or model request.
- Closure: formal skill validator `Skill is valid!`; 9 changed/context Markdown documents / 54 relative targets / 0 broken. Whole-tree check separately recorded one absent main-report target in the unrelated newly added audit backlog; it was preserved rather than modifying that work. `verification-summary.json` records the fresh native and unchanged-bundle scope.

## Full IDE capability audit — 2026-10-31

- User requested a complete assessment against JetBrains IDEs and VS Code, an implementation gap list and modifications toward a fully qualified product. Delivered `docs/IDE_AUDIT_2026-10-31.md`, structured/Markdown backlog under `docs/ide-audit-2026-10-31/`:226requirements across17domains,50comparison rows,51primary vendor/upstream sources.206requirements concern the LaTeX/research/developer workspace;20are larger universal-language/product verticals. All proposed changes remain planned.
- Read the maintained handoff/product direction/project skill and source owners; inspected real document/runtime/compiler/native/assistant/Windows contracts. Source identity is hash-based because this workspace has no Git repository. No Git initialization, commit, remote action, global memory or global skill install was performed. Product code was not changed by this audit; the workspace received concurrent project-completion/keyboard increment updates, recorded separately.
- Fresh `bash scripts/cargo-local.sh test --workspace --offline`56PASS; `build -p latexide-ffi -p latexide-mcp --offline`exit0; Python acquisition/profile6PASS; Windows Rust all-five-crate MSVC x64 check exit0; structural5XML/42handlers and both pure C++ helper compile/run PASS. Target Windows/Linux native execution remains unrun.
- First canonical Swift run failed with IPC `EPERM` under the execution sandbox, causing downstream assertions. Root cause traced to runtime/socket creation; repeated with local IPC permission without changing product security. After the source/test increment changed, final own canonical run59executed/55PASS/4opt-in skips/0failures and unchanged hashed inputs during that run. The subsequent separate Enter increment's62executed/58PASS/4skips is preserved in its own evidence; no combined test count is claimed.
- Authorized IPC runs: `python3 tests/ipc_contract.py`9PASS; `python3 tests/mcp_contract.py`1PASS; `python3 tests/compiler_runtime_contract.py`3PASS using actual TeX Live/latexmk/XeLaTeX. Fresh C harness compiled against the current dynamic FFI library and passed lifecycle/edit/save/undo/redo on its own temp project. `codesign --verify --strict --verbose=2 dist/LaTeXIDE.app`exit0 for the existing bundle; no new app package or notarization result is inferred.
- Added `evidence/ide-audit-2026-10-31/audit_probes.py`, using disposable `/private/tmp` fixtures only. Seven observed boundaries recorded in `audit-probe-results.json`: eleventh background read hits document_limit;300individual edits retain256undos; unsaved runtime close/reopen has no recovery; external disk change leaves stale clean buffer while save correctly conflicts; controlled zero-exit compiler's5non-PDF bytes accepted; actual unopened input change leaves old PDF stale=false; partial first IPC frame blocks a valid second client for0.501s until disconnect. These are reproduced gaps/limits, not fixes, not adversarial remote exploitation or Windows observations.
- Existing bounded core timing test rerun with `--nocapture`:101files/~3.8MB,cold15.275ms,50warm queries p50.029ms/p95.037ms. Core dev opt-level2, not end-to-end completion/release/RSS/competitor benchmark. Inspected existing controlled workspace/reference PNGs without overwriting them; no fresh live screenshot/model turn or user's dirty document manipulation occurred.
- Proposed architecture retains one Rust document authority and direct undoable agent edits. Adds recovery/buffer lifecycle, workspace transactions, one project manifest, typed/async services/events, complete BuildManifest and validated artifact states before adding semantic navigation/refactor/SyncTeX/Git/provider UI. Full polyglot and remote/collaboration verticals remain visible with separate scope. No new per-edit approval workflow is introduced.
- Maintained current handoff and project-local skill routing/reference. Formal skill/link/data/hash validation is recorded in the audit evidence root; this is a narrow documentation/reference extension, not a new agent-onboarding or Windows/Linux qualification result.
- The final freshness guard detected a later active definition-navigation increment modifying13production inputs and adding new definition source/tests after the audit's successful native run. Read its exact query/range/dirty/forced-refresh/Cmd-click contract and changed LANG-06/C10 from missing to partial/source-observed; no prior green result is attributed to the new increment. Saved immutable observed source copy, `snapshot-candidate.json` and `snapshot-delta.json`. The final artifact validator reports this qualification boundary explicitly rather than claiming current-source green.
- Artifact verification: generator/validator exit0;226unique planned items across17domains,50comparison rows,51unique primary sources; CSV/JSON/Markdown consistent; prerequisites exist and form an acyclic graph. Relative-link check at this closure39Markdown documents/262targets/0broken. Formal project-skill quick validator `Skill is valid!`, exit0. Exact evidence: `artifact-validation.json`, `skill-validation.log`; final manifests retain source and output hashes. Product-source/runtime assertions remain scoped to their actual earlier test inputs.


## Definition navigation — 2026-10-31

- User requested Cmd+click own macros, ref labels and cite BibTeX keys, plus continued MD/skill maintenance. Ruling: extend the accepted shared lexical index and existing inline/local/no-Git workflow — keeps completion/navigation consistent without a language-server migration or another routine approval round; cost: TeX expansion/include scope remains lexical. Spec/plan: `docs/superpowers/{specs/2026-10-31-definition-navigation-design.md,plans/2026-10-31-definition-navigation.md}`.
- Core missing-API RED in `core-red.log`; new definition.rs, Workspace method and exact index ranges then11contracts PASS. Source hits are exact full tokens, including command backslash and individual Unicode ref/cite keys; whitespace/delimiters/prefix-only/ignored contexts are excluded. Query forces unopened disk refresh, never opens buffers or edits/saves/history. Dirty buffers and undo determine targets; source revision/scalar validation preserved.
- Exact target coordinates exposed an old multiline-BibTeX-key limitation (one initial core case failed); whitespace/newline after entry opener is now accepted. Disk symbols use Document's BOM/CRLF decoder; monotonic UTF-16/name-line cursor avoids repeated prefix scans. Removed now-unused command-line tracking from the lexical iterator. Full Rust workspace67PASS, including prior malformed-input budget regressions (rust-tests.log).
- Actual IPC unknown-command RED in ipc-red.log; additive get_definition protocol/runtime implemented, full10socket contracts PASS. Current MCP stdio roundtrip1PASS; existing nine-tool assistant allowlist unchanged. No extra MCP tool/model request needed for native navigation.
- Native missing-member RED preceded code. AppKit SourceTextView.mouseDown applies exact Cmd modifiers and glyph-rectangle hit testing; ignores blank layout space, stale view and marked text. DefinitionResolver does resolve/read/re-resolve and validates target identity/revision/selected text before expected-revision load; EditorNavigation applies exact ranges only to the matching target revision. Nonmodal compact feedback shows missing/partial/multiple matches. Existing line navigation remains supported.
- Native first integration run showed that NSWindow.sendEvent did not route synthetic mouse-down in the hidden off-screen window; identical events sent to the actual production source mouseDown passed. Preserved failed log native-first-integration.log; this was a test-dispatch correction, not a product workaround. Queued test-owned mouse-up prevents fallback event-loop hangs. Nine current native cases cover all3kinds, dirty target/undo, normalized encoding, focus/source selection preservation, far-below-viewport scroll, modifiers/blank space, IME/stale state, missing target and 10-document limit. Full suite71executed/67PASS/4opt-in skips/0failures (native-tests.log).
- bash scripts/build_macos.sh exit0: staged arm64 bundle, static-core hash relink, local ad-hoc signature; old running bundle inode retained. Shared all-five-crate MSVC x64 type-check PASS. Windows/Linux native execution remains unrun. The running user's dirty session was neither edited nor restarted; isolated native controls provide event/selection evidence, not a new live-session Cmd-click claim.
- One fresh read-only integrated review:0Critical/2Important/1Minor. Author accepted both Important issues and regraded duplicate BibTeX precedence Important for editing-time consistency. All3reproduced in review-core-red.log/review-native-red.log and fixed in one pass: clicked-character ownership, common last-per-file TeX/Bib normalization, persistent navigation consumption. No repeated review or deferred Minor. Every considered-but-bounded behavior is ruled on in docs/definition-navigation-review.md.
- Final affected full suites: Rust69PASS (13definition contracts), native73executed/69PASS/4opt-in skips/0failures (11definition cases). Fresh IPC10/MCP1 and all-five-crate MSVC x64 type-check PASS. Final staged arm64 app exit0;4artifact hashes, palette/core stamp and strict local signature verified,0newer production inputs. Final logs have -final suffix; initial results stay historical. No new compiler/model/provider or Windows/Linux native claim.
- Current handoff/README/product capability matrix and project skill updated, including dedicated definition-navigation reference and Windows/Linux port notes. Core decode/range/freshness policy, exact native gesture/focus/scroll, shared history and cross-widget navigation consumption are reusable contracts. Evidence root: evidence/definition-navigation-2026-10-31/.
- Closure: formal project-skill validator valid; all current42root/docs/skill Markdown files /283relative targets /0broken. Final artifact manifest and verification-summary.json preserve actual test/signature/source-freshness scope. Current app bundle includes the final review fixes; the previously running user instance was not restarted, so it loads the new code on a normal save/relaunch. Unrelated audit artifacts were preserved, without relabeling their older test snapshot.
# 2026-10-31 — Párhuzamos tervek és privát GitHub-fejlesztési alap

A felhasználó az auditból egymástól függetlenül fejleszthető csomagokat és teljes GitHub-repót kért; a megerősített cél **szotya/LaTeXIDE, private**. A repo létrejött, GitHub connector metaadatában visibility=private, default_branch=main, id=1441089882. A kezdeti push és távoli CI eredményét a lenti lezárás rögzíti.

Elkészült 24 fő + 20 külön választható, összesen 44 terv a `docs/superpowers/plans/2026-10-31-parallel/` alatt. A 226 követelmény mindegyike pontosan egy gazdát kapott. Csomagonként saját branch/fájlhatár, port/DTO, első RED→GREEN assertion, öt review-fókusz, követelményenkénti acceptance, integrációs szomszéd és másolható indítófeladat szerepel. P00 a közös bekötés koordinátora; a jövőbeli contracts crate **planned**, ebben a fázisban nem készült új termékszolgáltatás. A csomagok izolált fejlesztése párhuzamosítható, a valódi provideres integráció függőségei külön megmaradnak.

Fő belépési pontok: [csomagjegyzék](development/README.md), [közös szerződés](superpowers/specs/2026-10-31-parallel-development-design.md), [állapotfrissítés](development/BASELINE_DELTA.md), [clone/CI](development/REPOSITORY.md). A definíciós inkrementum már működő Cmd-click részét a terv megőrzi; az audit régi kimenete nem lett átírva.

Repository-alap: teljes jelenlegi forrás/lockfile/teszt/projekt-skill/dokumentáció; README és CONTRIBUTING; kizárások, attribútumok, szerkesztőbeállítás; read-only tokenű, commitra rögzített hivatalos Actions; PR-/issue-sablon és CODEOWNERS. Lokális toolchain/build/appbundle/session/credential nincs stagingben. Történeti evidence byte-jait és audit-CSV-ket a Git attribútumok változatlanul őrzik. Nyílt projektlicencet nem választottunk a felhasználó helyett.

Tényleges helyi ellenőrzés (`evidence/repository-2026-10-31/`):

- `python3 scripts/validate_development_packages.py`: PASS, 44 csomag, 226 egyedi gazda, 0 keresztcsomagos írtútvonal-ütközés; követelménygráf aciklikus, 47 generált artifact egyezik.
- `python3 -m unittest discover -s tests -p 'test_*.py'`: 6 PASS.
- `bash scripts/cargo-local.sh test --workspace --locked --offline`: 69 PASS; változatlan termékkódon friss közös regresszió.
- Projekt-skill formális validátor: `Skill is valid!`; új reusable reference a párhuzamos végrehajtásról.
- Git staging: 898 kezdeti fájl / kb. 9,5 MB; korlátos titok-/útvonal-/executable mintaszűrés PASS, 0 finding. Ez nem teljes biztonsági scan.
- Indexben lévő Markdown: 95 dokumentum, 495 relatív target, 0 hiányzó verziózott cél. Történeti evidence/audit-CSV byte-drift 0. Ezek az első staging pillanatkép számai; lezáráskor az új eredményfájlokkal bővülhetnek.
- Két workflow és két issue-form YAML struktúrája a helyi validator-only PyYAML segítségével ellenőrzött. A távoli futás eredménye még külön szükséges.

Önellenőrzés: lefedettség, lépésenkénti assertion/port, típuskonzisztencia, öt célzott review-eset és arányosság. Javítva a közös típusok függőségi iránya, tulajdonregiszteres manifest-validálás, optional standalone crate/lockfile eljárás, P00 közösfájl-kivétele és a Windows minősítés pontos tesztbemenete. Nem állítunk új független termékreview-t.

Platformhatár: Mac appot nem indítottuk újra, a dirty felhasználói session megmaradt. Most nem volt új natív/TeX/online-modell/RAM/AX kör. A távoli közös Rust Windows/Linux teszt sem WinUI/desktop támogatás. A P0 kiadási és natív kvalifikációk tervezett csomagokban maradnak. Globális skill vagy memória nem módosult.


### Repositoryimport adatvédelmi pontosítása

Az első, 898 fájlos széles staging push-át az automatikus jóváhagyási ellenőrzés visszautasította: a nyers evidence/helyi metaadat esetleges sessiontartalmát a korlátos scanner nem zárta ki. A parancs nem futott le, így abból commit/push nem keletkezett. A készletet szűkítettük teljes forrásra/tesztre/tervre/dokumentációra; `.codex` és minden nyers történeti output helyi marad. Három auditsegéd és hat nyilvános compiler-provenance fájl pontos kivétel, friss GPG-ellenőrzéssel. A nyers fájlok a lemezen változatlanok, csak az indexből kerültek ki; a publikus jegyzék csak relatív útvonalat/méretet/SHA-256-ot tartalmaz. [Pontos ellenőrzés és készlethatár](development/IMPORT_VERIFICATION.md), [importmanifest](development/source-import-manifest.json). A korábbi 898-as staging szám nem feltöltött repositoryt jelent.
### Távoli repository és első CI — 2026-10-31

A szűkített import `09f529b85942c24369f664cc96caa6e00501ce65` root commitként sikeresen pusholva `origin/main` ágra; friss `git ls-remote` ugyanazt az SHA-t adta. A GitHub private állapot ismét ellenőrzött. 44 csomagissue létrejött: 24 core, 20 optional, 6 P0-t birtokló csomag; mind planned, nincs más személy hozzárendelve. [Issue-kiosztás](development/github-issues.json).

Első távoli [terv/Python/tartalom CI](https://github.com/szotya/LaTeXIDE/actions/runs/41225178569): PASS. Első [Rust/Mac CI](https://github.com/szotya/LaTeXIDE/actions/runs/41225178555): Ubuntu és Windows közös Rust PASS; Mac közös Rust/build PASS, natív tesztfordítás FAIL. Konkrét hiba `AssistantSessionTests.swift:188`: a runner Swift-je `weak let` helyett mutable `weak var` deklarációt kíván. A helyi Swift 6.4.2 korábban elfogadta a `weak let`-et. Javítás egyetlen tesztsor `weak var released`; production kód és az életciklus-assertion változatlan. A CI most kiírja a Swift-verziót is. Ez compile-RED, nem sikertelen termék-életciklusteszt. A célzott helyi futás első próbáját a külső sandbox user-cache tiltása szakította meg; explicit projektbeli module-cache és engedélyezett natív futtatás szükséges. A javítás távoli lezárása lent következik.

Helyi célzott javítás-ellenőrzés: a kanonikus projektbeli cache-/scratch-/config-/security útvonalakkal, `CLANG_MODULE_CACHE_PATH="$PWD/.local/clang-module-cache" swift test ... --filter AssistantSessionTests.testDroppingSessionStopsOwnedChild`: **1 PASS / 0 failure**, Swift 6.4.2. Saját kontrollált subprocess-fixture; nincs modellkérés, élő appváltás vagy production kódmódosítás. Nyers kimenet `/private/tmp/latexide-assistant-weak-var-test.log`, nem feltöltött.

### Tiszta clone tesztsegédje — 2026-10-31

A második távoli Mac-kör már lefordult, és az összes nem asszisztens natív csoport átment; a 16 asszisztenseset mind ugyanazzal a hiányzó fájllal állt meg: a kontrollált `assistant-fixture.py` forrás korábban a nyers evidence fával együtt maradt helyi. Ez importhiba, nem 16 külön termékhiba. A teljes 137 soros, kizárólag mesterséges JSONL-stdin/stdout forgatókönyvet használó forrást elolvastuk és `tests/fixtures/assistant/assistant_fixture.py` alá másoltuk; a Swift teszt ezt a hordozható útvonalat használja. Nincs modellhívás, credential vagy valódi projektírás. Az eredeti helyi fájl megmaradt, nyers evidence nem került vissza az importba. A helyi evidence-index az új kanonikus forrást külön jelöli. A harmadik távoli kör ellenőrzi a tiszta clone teljes útvonalát.


Az asszisztensfixture javítása helyben a teljes érintett csoporton 17 futtatott / 16 PASS / 1 opt-in skip / 0 hiba. A CI pathfilter a `tests/fixtures/**` változásait is követi; a korábbi három render és a telepített CLI handshake továbbra opt-in, a történeti WorkspaceRender helyi demo-build függősége kifejezetten dokumentált unqualified kör.
### Repository és tervek lezárása — 2026-10-31

A végső `0ed9d70ac2f341db44c6b5d23ea3bc4220c5149d` CI-forrásverzión minden végrehajtott kör zöld: [Source and contract checks](https://github.com/szotya/LaTeXIDE/actions/runs/41226223214), [Rust and Mac checks](https://github.com/szotya/LaTeXIDE/actions/runs/41226223228). Friss jobnaplóból ellenőrzött számok: Mac Rust69, Ubuntu Rust69, Windows Server Rust57; natív Mac73 futtatott /69PASS /4opt-in skip /0hiba, Swift6.1.2; IPC10/MCP1. A Windows kisebb száma a Unix-only tesztekből ered. [Részletes scope és gépi összegzés](development/REMOTE_VERIFICATION.json), [importlezárás](development/IMPORT_VERIFICATION.md).

A 44 GitHub-issue API-ból visszaellenőrzött:24core+20optional, mind planned,6P0-gazda. A repó private. A széles nyers-evidence feltöltés korábbi automatikus visszautasítását szűkített forráskészlet oldotta; a feltöltött történetben nincs azt tartalmazó korábbi commit. Nyers adatok helyben maradtak, csak relatív út/méret/hash és a kilenc pontos source/public-provenance kivétel került publikálásra a privát repóban. A mesterséges asszisztensfixture külön tesztforrás, nem nyers sessionadat.

Frissült a handoff, Windows/Linux referencia és baseline-delta: GitHub Rust-execution már van, de Windows11WinUI/Intel+AMD eszközmátrix és Linuxdesktop/IPC továbbra unrun. Projekt-skill formális validátor ismét `Skill is valid!`; csomagvalidator mind226 követelmény/44terv egyedi gazdáját és a44issue-t ellenőrzi. A záró dokumentációs commit nem változtat product-/test-/workflowforrást; ezért a már zöld natív mátrix eredménye a rögzített forrásazonossággal marad érvényes.

Átadott eredmény: teljes jelenlegi termékforrás,44 végrehajtható munkacsomag-terv,226-os kiosztás, saját GitHub-issue-k, CI és onboarding. A tervezett szolgáltatások/vertikumok implementációja külön munka. Nem indult új fejlesztési agent vagy termékfunkció-végrehajtás; nem történt élő user-app újraindítás, publikált release vagy globális memória-/skillmódosítás.
## P00 contract-v1 indulási kapu — 2026-10-31, aktív fejlesztés

Felhasználói kérés: kezdjünk fejleszteni és nevezzük meg a csomagot, hogy mások párhuzamosan indulhassanak. Választás: **P00 szerződések/integráció**. Codex-managed izolált worktree, `feature/p00-integration`, alap `de9873848feec25499e9bba630010cfe4d7d0195`. A fő checkout és a felhasználó futó/dirty appja megmaradt. A GitHub #1 saját feladat `status/in-progress`, más csomag saját útvonala szabad.

Implementált a független contracts crate; közös snapshot/UTF-16/edit validálás, típuskötött1.0boríték, inert manifest és determinisztikus integrációs sorrend.44csomag első portja és308wire-/határvektor kész; natív Codable-próba az öt UI-családra. Core/protocol/build/ffi belső contracts dependency és core/build/ffi önalias adja a path-importos tesztseam-et. Nincs production providerregisztráció, új MCP-tool vagy új felület.

A P00 verifier ismert argv-listákat futtat (nem manifest-parancsot), valódi exit/timeoutot és forrás-/log-/artifactazonosságot rögzít. A kötelező unrun/failed kör nem PASS. Source-input változás megbuktatja a jelentést; buildhiba és artifactcsere blokkolja a natív dekódolás futtatását. A sourcefingerprint a generátor specifikációs bemeneteit is tartalmazza; a nyers log/report ignorált cache-ben marad.

TDD-nyom: hiányzó publikus API compile-RED; utána8manifest/6snapshot/4envelope konkrét eset tényleges unimplemented-RED→GREEN. A portvektorok compile-RED→GREEN; natív5család missing-type RED→GREEN. Python kezdetben5NotImplemented hiba, majd a két build/run függőséghiba, egy generátorbemenet-frissességhiba és a bővített jövőbeli fejléc hibája külön reprodukálva javult. Aktuális célzott eredmény21Rust contract teszt és9Python teszt; standalone seam1; natív schema5család. A teljes közös baseline a módosítás előtt69PASS, az első teljes helyi shared verifier kiválasztott körei PASS; a záró friss futás/review/CI az eredménynaplóban lesz.

Ruling: `OwnedRequirement.prerequisites` szükséges a valódi gráfellenőrzéshez, serde-defaulttal a korábbi tervezett alakhoz; konstruktorfrissítés költsége a v1 fagyasztás előtt vállalt. Ruling: path-importos tesztseam és későbbi P00-regisztráció; nem hozunk létre `--all-features` alatt törött üres modult. Ruling: read-only snapshot a jelenlegi core logikai UTF-8/LF állapota; lemezes BOM/EOL csak a runtime-nál marad, snapshot-save tilos. [Részletes döntések és költség](development/results/P00.md).

Platformhatár: helyi Apple Silicon Rust és Foundation/Codable ellenőrzések; nincs Windows11WinUI/Linuxdesktop/élő app/online modell/TeX/AX/release RAM eredmény ettől. A teljes P00/QA-08/14/OS-10 részleges marad, mert valódi provider-/runtime-/platformfüggőségei vannak. [V1 hozzájárulói útmutató](development/contracts/v1.md).

Review előtti friss teljes helyi `verify.py --profile shared --native-schema --offline`: workspace90/90, seam1/1, Python9/9, natív schema5család PASS; mindkét oldalon azonos `3d09a6556dc1ed6d06e8fe1f9e6d701a76b55a01e4520275eb041e8ac2169256` sourcefingerprint. Hét termék-/platformkör explicit unrun. Generátorellenőrzés és44terv/226követelmény ellenőrzése PASS; projekt-skill `Skill is valid!`; külső Cargo-verzióhalmaz változatlan.

Egy friss whole-branch review után egy javítási kör: a tényleges ellenőrzési bemenetek fingerprintje, logikai FEFF/fizikai BOM különválasztása, explicit UTF-8 a generátor/validator hívási láncban, pontos artifactbájt-ellenőrzés és Windows útvonalalak. A byte-frissességi Minor találat a digestelt manifest eltérésének hatása miatt Importantként javítva. A platformsemantika korlátai és a review minden félretett tétele [P00 eredményben](development/results/P00.md) külön döntést kapott. Második reviewer vagy re-review nem indult.

A valódi hibák RED→GREEN reprodukciója után friss teljes helyi kapu: Rustworkspace90/90, önálló seam3/3 (köztük két valódi core→contract FEFF-regresszió), Python13/13, öt natív schemacsalád PASS; sourcehash előtte/utána `77d410993b45a81bd7820dff2f3e6f182081d9f2e3e570be10ea0ffb3ec89d02`. Skillvalidátor és diffcheck PASS. A Python R3–R5 a Python coordinator saját tesztje, a Rust port/manifest teszt Rustban marad; mindkettő szükséges. CSV LF csak a generált kiosztásra/Git-szövegre, a történeti audit CSV-bájtokat kivétel őrzi. A közös planning scriptek módosítása P00 integrátori tulajdonként rögzített. A source-ellenőrzés Windows Server runnerre is kiterjed; ez továbbra nem WinUI/Windows11 kvalifikáció.

Közzétéve külön feature-ágon és [draft PR#45-ben](https://github.com/szotya/LaTeXIDE/pull/45). A review előtti távoli teljes mátrix zöld; a javítás utáni forrásverzió új CI-t kap. Main-merge és user-app újraindítás nem történt; a teljes P00 csomag továbbra részleges.

P00 indulási szelet átadható: kód-SHA `cd007374bb6e53724d273cade90dc59d7ec2b62d`, `feature/p00-integration`. Javítás utáni [Source CI](https://github.com/szotya/LaTeXIDE/actions/runs/41234693571) és [Rust/Mac CI](https://github.com/szotya/LaTeXIDE/actions/runs/41234693623) success, élő API-/jobnapló-ellenőrzéssel. Mac/Ubuntu Rust90, Windows Server Rust78; önálló seam3 mindhárom platformon. Mac natív73 futtatott/69PASS/4opt-in skip/0hiba, Swift6.1.2; schema5család, IPC10/MCP1. Source structure és13coordinator-teszt Ubuntu/Windows Serveren sikeres; a régi tool-acquisition6teszt Ubuntu-only maradt. Skillvalidátor, változott Markdown76relatív link és tartalomguard PASS. A záró Markdown átadás nem módosítja a rögzített product/test/workflow forrást; a verifier-input fingerprint továbbra azonos. A43további csomag saját ágról/saját útvonalakon indulhat; P00 a közös hookok gazdája és issue#1 nyitva marad. Nem állítunk teljes QA-08/14/OS-10 vagy natív Windows11/Linuxdesktop lezárást.


### Branchvédelmi ruleset — 2026-10-31

A felhasználó reális branchvédelmi ruleset beállítását kérte. Előzetes API-felmérés: private `szotya/LaTeXIDE`, `main` alapág, 0 ruleset, klasszikus védelem `404 Branch not protected`; egyetlen közreműködő `@szotya` admin. A meglévő #45 P00 draft PR és munkabranch külön maradt. A GitHub-csatlakozó repository-admin hozzáférést igazolt, de ruleset-műveletet nem kínált; a beállítás hitelesített GitHub CLI-n keresztül történt.

Alkalmazott input: `.github/rulesets/main-protection.json`. `gh api --method POST repos/szotya/LaTeXIDE/rulesets --input .github/rulesets/main-protection.json` → létrejött a [26284711 main-protection](https://github.com/szotya/LaTeXIDE/rules/26284711), `active`, `~DEFAULT_BRANCH`, üres bypass. Az öt szabály: PR 0 kötelező approval mellett, beszélgetéslezárás és squash/rebase; GitHub Actionshez kötött `Planning and Python contracts` (`15368`), strict aktuális alapág; lineáris előzmény; force push/törlés tiltása. Egyedüli gazda mellett nincs CODEOWNER-/last-push-approval, kötelező signing, queue vagy nem létező release/security check.

Visszaellenőrzés: `gh api repos/szotya/LaTeXIDE/rulesets/26284711`, `rules/branches/main`, `branches/main`, a megfelelő P00 munkabranch-végpontok, `commits/main/check-runs` és `pulls/45`. A kért JSON mezőinek rekurzív Python-egyeztetése PASS; main `protected:true`, mind5 szabály aktív, `current_user_can_bypass:never`, munkabranch 0 szabály. Az előírt check megfigyelt main-eredménye success. A main `de9873848feec25499e9bba630010cfe4d7d0195`, a feature `a0451d1e7be660c4c42dc8e77a4406ee48d250d3` és a draft PR headje változatlan. [Gépi pillanatkép](development/BRANCH_PROTECTION_VERIFICATION.json). A sandboxból több CLI-lekérés kapcsolati hibával állt meg; a végső teljes csak olvasó kör engedélyezett hálózati eléréssel exit0/PASS. Nem szabályhiba vagy sikertelen termékteszt.

Korlát és döntés: a Rust/Mac workflow útvonalszűrt, a docs-only PR-on hiányzó jobok required checkként blokkolnának. Most a minden PR-on futó source/Python job kötelező. A Rust/Mac eredmény nem kikényszerített; a stabil feltételes összesítő kapu és annak forrás/docs-only távoli próbája tervezett, nincs implementálva. A meglévő CI-trigger nem változott. Független aktív reviewer belépésekor 1 approval felülvizsgálandó.

Frissült a [policy](development/BRANCH_PROTECTION.md), a repositorybelépő, a handoff és a projekt-skill párhuzamos-fejlesztési referenciája. A beállítás közös fejlesztési folyamat, OS-től független; új Mac/Windows/Linux termékfuttatás nem történt. Tiltott push/törlés/merge próbája és élő appmódosítás nem történt. A GitHub-beállítás éles. Az első lezáráskor a konfiguráció és átadási fájlok helyi munkafaváltozások voltak; a felhasználó ezután kifejezetten kérte a commitot, push-t és PR-t. A friss távoli `main` egyezik a helyi `de9873848feec25499e9bba630010cfe4d7d0195` alapverzióval; `git switch -c szotya/branch-protection` exit0. A hét konfigurációs/dokumentációs fájl ezen a külön branchen kerül verziózásra.

Helyi lezáró ellenőrzések: `git diff --check` exit0; `python3 scripts/validate_development_packages.py` PASS (44 csomag, 226 egyedi követelménygazda, 0 owned-path konfliktus, 47 generált artifact, 210 relatív tervlink). A két új JSON parse-/scope-ellenőrzése és a policy/repository/skill-reference 14 relatív linkje PASS; az új handoff-/ledger-célok léteznek. `PYTHONPATH="$PWD/.local/skill-validation" python3 <skill-creator>/scripts/quick_validate.py skills/latexide-platform-development` → `Skill is valid!`, exit0. Ezek dokumentációs/konfigurációs ellenőrzések, nem új termék- vagy platformtesztek.

A kért verziózás előtt a külön branchen ismételt csomagvalidator ugyanilyen PASS; `python3 -m unittest discover -s tests -p 'test_*.py'` → 6 PASS / 0 hiba. A skillvalidátor, a konfiguráció-visszaellenőrzési snapshot mezőegyezése és a 14 relatív link ismét PASS. A történeti API-snapshot időbélyege és az akkor megfigyelt branchek változatlanul megmaradtak; ezek nem az új dokumentációs PR headjének CI-eredményei.

## P00 integrációk folytatása — 2026-10-31

A felhasználó a hiányzó P00-integrációk/ellenőrzések folytatását kérte, a többi csomagot maga indítja. Alap `f9e050b01f33deb239f823283f9c7e5d84f2b5fa`, ugyanaz az izolált P00 worktree/branch. [Folytatási terv](development/contracts/p00-integrations-plan.md): állandó aggregált CI, valódi Rust manifest-port/queue, valódi FFI/native/IPC/MCP verifier és külön bizonyítékazonosság.

Élő GitHub-olvasás: PR45 mellett külön adminisztrációs PR46 dokumentál aktív mainvédelmet; annak és más csomag fájljainak implementációját nem foglaljuk. `gh api repos/szotya/LaTeXIDE/rules/branches/main` aktuálisan `Planning and Python contracts` nevű, GitHub Actions integration15368-hoz kötött checket és strict alapágfrissességet adott. A mátrix checknevei eddig nem adták ezt az összesítőt. A távoli szabályt nem változtattuk.

Task1: `ci_gate.py` explicit SHA/Git NUL-path diffből dönt; hiányzó tartomány FAIL, ismeretlen/kód-/manifest-/workflowváltozás teljes kör, ismert Markdown-dokumentáció source-kör. `--no-renames` megtartja az eltávolított kódutat. Fix `always()` aggregate a planning/changes/runtime eredményeket együtt ellenőrzi; a Rust/Mac workflow reusable lett. Hat valódi CLI/Git-teszt az új eszköz hiányából RED (29assertion) után GREEN; `verify.py --profile structure`19Python-teszttel PASS. Ez helyi CI-döntési logika, nem új natív platformminősítés; az új workflow távoli próbája még unrun. Nyers logok az ignorált folytatási scratch-ben maradnak.


### P00 stabil required check távoli lezárása — 2026-10-31

A felhasználó külön kérte a #45 pontos nevű `Planning and Python contracts` összesítőjének commitolását/pusholását és a merge-blokkolás ellenőrzését. A P00 munkafában időközben már elkészült `ee47a5fa0c2368ce36b14b74fe461a03f2f48f00` commitot tiszta, `git archive`-ból képzett snapshoton ellenőriztük, a folyamatban lévő nem commitolt P00-munkát megőrizve. A hat `test_ci_gate.py` teszt PASS; `verify.py --profile structure` PASS; a régi hat gyökér-Python-teszt PASS. YAML-ellenőrzés igazolta a pontos checknevet, `always()`-t, mindkét planning platformot és a feltételes reusable runtime függőségét.

`git push origin ee47a5fa0c2368ce36b14b74fe461a03f2f48f00:refs/heads/feature/p00-integration` exit0. [CI41238078035](https://github.com/szotya/LaTeXIDE/actions/runs/41238078035) hét jobja success: scope-választás, Ubuntu/Windows planning, Ubuntu/Mac/Windows runtime és az állandó összesítő. `gh pr checks 45 --required` PASS; az API szerint az összesítő `completed/success`, GitHub Actions app15368, a fenti pontos SHA. `gh pr view 45` eredménye `mergeStateStatus:CLEAN` a korábbi BLOCKED helyett, `isDraft:true`. A hiányzó check miatti blokkolás megszűnt; draftból készre állítás és main-merge nem történt. A távoli ruleset változatlan.

Ez a CI-kapu működési bizonyítéka, nem új Windows11WinUI/Linuxdesktop vagy élő csomagolt app kvalifikáció. A handoff és a reusable skill-reference frissült. E lezáró dokumentáció a rögzített CI-kódot nem módosítja; a külön #46 és a más P00-fájlokon folyó implementáció megmarad.

### PR45 review és a két PR összevezetése — 2026-10-31

A felhasználó mindkét PR ready-re állítását és sikeres ellenőrzések utáni squash merge-et kérte. A ready átmenet CodeRabbit-checket indított. #46 minden ellenőrzése success lett, és `expected_head_sha=390550a1640587ee159c8fd3f306c5781a84d2fa`, `merge_method=squash` mellett mainbe merge-ölve: `0ccdf45b3c6c166fc6bfb8e9b0a8098229e670e4`. [Main source CI](https://github.com/szotya/LaTeXIDE/actions/runs/41240189244) success. #45 CodeRabbit-checkje success, review-ja azonban öt nyitott megjegyzéssel CHANGES_REQUESTED lett; a merge nem történt meg.

A felhasználó az igazolt hibák **v1-kompatibilis** javítását és utána zöld CI melletti squash merge-et engedélyezte. Külön helyi `szotya/p45-review-fixes` branch a publikált `f1ff2a0`-ból; az új main három közös dokumentációs konfliktusa a P00- és adminrekordok megtartásával feloldva. A másik P00 worktree nem pusholt queue/runtime folytatása változatlanul külön marad.

[Öt tétel döntése és a reprodukciós bizonyíték](development/results/P00-REVIEW-2026-10-31.md): három javítás (vertical core-ID tiltás és additív trusted-target helper; egyszeri scalar-offset bejárás az editvalidálásban; literál checkoutgyökér és hibás glob-fájl deklarációjának elutasítása), két elutasított sémamódosítás (dokumentált 1 MiB kódolt keret/bytearray és a befagyasztott P21 `e` név). A csomagazonosító és mindkét glob-eset tényleges RED→GREEN; az emelt caller-budgettel sem átjárható kódolt kvóta új regresszióval igazolt szerződésdöntés. A lokális perf-parancskeret40s-nál megszakadt, a régi tesztgyermek később80,05s belső méréssel végzett; ez nem PASS. Új teljes Rust94PASS, célzott batch54,51ms; structure/Python21 és gyökér-Python6PASS, öt Swift-schemacsaládPASS. A 308 vektor és a natív probe alakja byte szerint változatlan; a teljes natív/platformminősítés ettől nem kész.

### P00 Task2: valódi manifest-port és queue

Új Rust coordinator-modul és `latexide-integration` CLI a meglévő IntegrationPort/validate_manifest/merge_manifests mögött. Bounded JSON, pontos filename/package kötés, normál forrásfájl, symlink nélküli út és létező hookszülő. A deklarált fájlok ellenőrzése read-only, nem teljes Git-diff-engedélyezés vagy provideracceptance. Hét célzott teszt compile-RED (hiányzó új API/binary) után GREEN; saját queue P00 és QA-08→MCP-03/P03 hiányzó providerrel, QA-14/OS-10 saját előfeltételei is unqualified. Teljes helyi shared verifier: workspace97/97, seam3/3, Python19/19 és queue PASS, sourcecd6671ed7e1b6f5f32e01023289a8139e64ae2492aebd80bceb974df0981c7e9 stabil. Windows/Linux natív kör ebből unrun; nincs ABI/IPC/tool változás.

Írás közben a rendszerlemez elfogyott. Csak a saját P00 targetcache került az eredeti T9 projekt külön `.local/p00-worktree-cache` könyvtárába; a worktree és más fejlesztések nem mozdultak. A visszaellenőrzés13GiB szabad rendszerhelyet mutatott. A target symlink generált adatként ignorált, a legitim `crates/*/src/bin/*.rs` explicit source-kivételt kapott. A saját jövőbeli Swift-scratch is e külön cache-re mutat. E cache-symlink nem ad source- vagy manifestútvonal-jogosultságot.

A párhuzamos required-check vizsgálatból közben `f1ff2a0` commit érkezett ugyanarra az ágra, a folyamatban levő Task2-fájlokat megtartva. A handoff/ledger/skill külső bejegyzéseit appendelve őrizzük; nem állítjuk vissza az ágat. A koordinátori scope és a termékproviderek külön státuszt kaptak a port-/work-registryben.

### P00 Task3: valódi provider-verifier

Új `integrated` profil a fix nevű probes adapterekkel: friss workspace buildtermék-clean,97Rust és3seam teszt, valódi read-only queue, FFI/static/MCP build Cargo által kibocsátott artifactokból, acquisition6/IPC10/MCP1, friss SwiftPM natív tesztkép,69PASS+4engedélyezett opt-in skip/0hiba, wire-séma1program/5család. Source/binary/test/guide külön identity; artifactkészlet fogyasztás előtt/után és a végén egyeztetett. Minden summary/index az adott végrehajtás nonce-ához kötött. Nulla teszt, ismeretlen skip, rossz számláló, elmaradt summary vagy sikertelen build nem PASS. A sourcewalk a natív forrást/headert/theme-et, teszteket, workflow-kat, script-/toolbemeneteket és guide/skillt is lefedi.

Az új16Python regresszió kezdetben hiányzó/még nem érvényesített viselkedés miatt RED (külön hibás inventory utáni régi green report, két toolbemenet, duplikált skip-ID és failure-event/tcase eltérés is reprodukálva), majd GREEN. A report atomikusan running→valós eredmény; hibás leltár failed aktuális reportot ad. A testcase-outcome és assertion/error eseményszám külön, sikertelen parancsnál a friss érvényes summary is megmarad. A226-os gépi leltár történeti megfigyelését nem írjuk át; current_verification és acceptance külön. QA-08→MCP-03, QA-14→QA-08 és OS-10→QA-14 továbbra unqualified.

Friss teljes helyi `verify.py --profile integrated --offline`: a16kiválasztott kötelező kör mind PASS; source009fb581328d3f3fe2de3daf6b9db4fed1af2e0faab765bf4d5606945e91408c előtte/utána azonos. Coordinator35/35; Rust97/97; seam3/3; acquisition6/6; IPC10/MCP1; XCTest73futtatott/69PASS/4skip/0hiba; schema1program öt családon. Artifact3runtime+1XCTest+1schema, mindcurrent. Hét termék-/platformkör explicit unrun (Windows11WinUI, Linuxdesktop, liveapp, online modell, TeXLive, releaseperformance, AX). Helyi macOS27.2 arm64, Rust1.99.1, Swift6.4.2, Python3.14.8; formális skill-validátor PASS. Nem új user-app launch vagy modellkérés.

A távoli main közben0ccdf45 lett a külön adminisztrációs#46 squashával. A P00#45 már ready, ezt megőrizzük. A forward main→P00 integráció és a záró review/CI ezután következik; mainre nem merge-elünk és történetet nem írunk át.

### Friss főág közös alapja

A külön chatben a v1-kompatibilis review-javításokkal a PR45 squash merge-ölve lett (`bd8a62db87c15b53406ddc266b68bca738fe5263`). A folyamatban levő queue/runtime munka ezért új `feature/p00-provider-integrations` ágat kapott ugyanebben az izolált worktree-ben. A beolvasás ismert közös `f1ff2a0` bázisról háromutasan történt; a reviewed common/envelope/verticals/snapshot-test forrása bájtonként azonos a friss mainével, az új koordinátori modul és verifier megmaradt. Branchvédelmi JSON/API-pillanatkép változatlan.

A szigorúbb generator és az új `.gitignore` ownership együtt három fixture-tesztet buktatott (hiányzó fixture-bemenet). A másoló fixture `.gitignore`-ral kiegészítve RED→GREEN; valamennyi38Python-szerződésteszt PASS. A korábbi közös alapon (`9e43efa`, source3bb9fe9e37c68482ad0366a62abacdb83fd202877f0a49c9f5cdee4a9c0f8ce3) teljes integrated16kör PASS, de ez a review-javítások előtti bizonyíték: Rust97/seam3/coordinator36/acquisition6/IPC10/MCP1/native69PASS4skip/schema5. Az új összevont alap teljes integrált körét és CI-jét külön rögzítjük.

### Folytatás: friss review és CI-próba

A `e047bf8` összevont alap teljes helyi integrated eredménye PASS:16kötelező kör, Rust101, seam3, coordinator38, acquisition6, IPC10/MCP1, XCTest73futtatott/69PASS/4opt-in skip/0hiba, schema1program/5család. A clean Git-head rögzítve; sourcece6dccb1dd3582c7956f7328d031065746fa83dcd5332060ce12188a8c836c69 előtte/utána azonos. Az ugyanilyen forrású CI41243110598 runtime-jobjaiban Mac/Ubuntu101Rust, Windows Server88Rust, seam3 és coordinator38 minden platformon PASS; Mac integrated is PASS. Ez a resource-review-javítás előtti kör, nem a következő commit bizonyítéka.

Az egyszeri friss reviewer a teljes folytatást és a friss mainhez képesti deltát vizsgálta. Critical0, Important1, Minor0. Fontos találat: a natív tesztkép mellett a Bundle.module által olvasott buildelt színpaletta nem volt artifactként kötve. Két regresszió három RED-assertionnel reprodukálta a csere és a hiányzó kötelező resource hamis elfogadását. A builder/profil `native_theme_resource`-ot is kér, ugyanazokkal a pre/post/end ellenőrzésekkel; teljes Python40/40 GREEN. A teljes integrated újrafutás és friss távoli CI a javítás lezárásának része. Új review-kör nem indult, minor nincs elhalasztva.

Valódi docs-only próba: [PR48](https://github.com/szotya/LaTeXIDE/pull/48), head923e9200abe8bd9a78365e9edefac9649330206c, basee047bf8. Pontosan egy Markdown-fájl; [CI41243154091](https://github.com/szotya/LaTeXIDE/actions/runs/41243154091) completed/success, selector runtime_required=false és changed_path_count=1. Két planning success, runtime ténylegesen skipped, az állandó aggregate completed/success GitHub Actions15368-tól, pontos headSHA-val API-ból ellenőrizve. A próbaPR merge nélkül lezárva, kizárólag a saját, SHA-val egyeztetett ideiglenes ág törölve. A ruleset változatlan; a korábbi docs-only unrun korlát ezzel megszűnt.

### Egyetlen review-javítási kör lezárása

Javított kód: `f0db31917cfa78775e6d115249c71ae6b1e83542`. Parancs: `python3 integration/registry/verify.py --profile integrated --offline --cargo-executable <telepített-cargo>`, a projekt útmutatójában leírt `CARGO_HOME`/`RUSTC`/`RUSTDOC` környezettel. Clean Git-head, source61215a9f0ee2f0f904206e6fdb87071c5f96adf66a16e9ca6da955e389e30e16 előtte/utána azonos.16kötelező kör mind PASS: Rust101, seam3, coordinator40, acquisition6, IPC10/MCP1, XCTest73futtatott/69PASS/4név szerinti opt-in skip/0hiba, schema1program/5család. A hat aktuális artifact három runtime-termék, XCTest-binary, másolt theme JSON és schema-binary; mindegyik `current`, a fogyasztók előtt/után/végén ellenőrzött. Mac27.2 arm64/Swift6.4.2/Rust1.99.1/Python3.14.8. A hét korábban felsorolt termék-/platformkör továbbra unrun.

A reviewer Important találata javítva: `test_native_build_binds_the_generated_resource_beside_the_test_binary` és `test_native_resource_is_mandatory_in_the_builder_and_profile` három assertion RED→GREEN; teljes Python40/40 és teljes integrated16/16 GREEN. Critical nem volt, elhalasztott Minor nincs. Újabb reviewer nem indult. A távoli javítás utáni CI külön bizonyítékot kap.

### Javított forrás távoli lezárása

[CI41243478829](https://github.com/szotya/LaTeXIDE/actions/runs/41243478829), `f0db31917cfa78775e6d115249c71ae6b1e83542`: mind a hét job completed/success, beleértve az állandó `Planning and Python contracts` összesítőt. Check app15368 és pontos headSHA API-ból egyeztetve. Élő jobnaplók alapján Mac/Ubuntu101Rust, Windows Server88Rust; seam3 és coordinator40 mindhárom platformon. Mac integrated acquisition6, IPC10/MCP1, XCTest73futtatott/69PASS/4előre megnevezett opt-in skip/0hiba, schema1program/5család PASS. Mac/Ubuntu source61215a9f0ee2f0f904206e6fdb87071c5f96adf66a16e9ca6da955e389e30e16 a helyivel azonos; Windows saját checkout-bájtazonossága cda03a8057106a8424f33f4e480228e0c857b2fe17518aafc22ec467b3a7030a. Ez nem natív Windows11/WinUI vagy Linuxdesktop eredmény.

A teljes folytatás [PR47](https://github.com/szotya/LaTeXIDE/pull/47), branch `feature/p00-provider-integrations`, alap mainbd8a62d. A korábbi PR45 már külön chatben merge-ölve; PR47 e folytatást viszi, main-merge itt nem történt. A lezáró Markdown-commit a javított product/test/workflow-kódot megőrzi; a terv pipái megváltoztatják a verifier-input hashét, ezért e commit friss required CI-állapota a PR Checks felületén külön követendő. P00/issue1 nyitva, MCP-03/P03 és a teljes acceptance továbbra hiányzik.

### PR47 külső review-megjegyzéseinek kezelése — 2026-10-31

A felhasználó a review átnézését, a szükséges javításokat és sikeres friss CI után a mainbe merge-öt kérte. Kiinduló head2c0c34e, mainbd8a62d; munkafa tiszta. A CodeRabbit teljes review-ja21:42UTC-kor jelent meg: három Minor, futási hibára vonatkozó actionable találat nincs. Mindhárom állítás a tényleges forrásból ellenőrzött és javított:

| Review-thread | Javítás és igazolás |
| --- | --- |
| [Handoff státusz](https://github.com/szotya/LaTeXIDE/pull/47#discussion_r4433399974) | A csak DTO-kra igaz régi „service nincs” állítás helyett explicit read-only P00-koordinátor/verifier adapter; termékprovider továbbra nincs. A többi QA/platform/undo szerződés megmaradt. |
| [Duplikált ledgerrekord](https://github.com/szotya/LaTeXIDE/pull/47#discussion_r4433399979) | A merge során bekerült első branchvédelmi blokk eltávolítva. A megmaradó eredeti4313bájtos rekord a friss mainével byte szerint azonos; időrendi főági bejegyzést nem írtunk át. Nincs általános Markdown-átformázás. |
| [Runtime státuszszöveg](https://github.com/szotya/LaTeXIDE/pull/47#discussion_r4433399986) | A manuálisan karbantartott work-status JSON most „is covered by regression checks” állítást ad; nem azt mondja, hogy a runtime romlott. A generátor nem állítja elő ezt a mezőt. |

`python3 integration/registry/verify.py --profile structure` PASS,40Python,73generált contractartifact/44csomag/308vektor,47tervartifact/226egyedi requirementgazda. Source019987bd19d4ddb87f6409a591d965a45ca4dc667bbcd45047eb290809e59889 előtte/utána azonos. `python3 -m unittest discover -s tests -p 'test_*.py'`:6PASS. Célzott JSON- és handoffellenőrzés, az egyetlen megmaradt ledgerblokk és main byte-egyezése PASS; `git diff --check` tiszta.

Ez alacsony hatású szöveg-/státuszkorrekció, új unit teszt vagy runtime-módosítás nélkül. A gépi statusfájl verifierbemenet, ezért az új commit teljes required CI-jét megvárjuk. A tényleges tesztszámokat/friss SHA-t és a squash merge eredményét a PR és az issue aktualizálja. Új hordozható szerződés vagy platformeljárás nincs; a projekt-skill meglévő státusz-/bizonyítékhatára érvényben marad. A teljes P00/QA-08/14/OS-10 acceptance ettől továbbra részleges, MCP-03/P03 és natív célplatformok hiánya nem tűnik el.

### Issue1 önálló readiness/frissesség szelet — 2026-10-31

Kiinduló friss main37eeeea, korábbi PR47 teljesen merge-ölve, főági CI41245528715 success. A felhasználó a még önálló P00-feladatokat és a pontos csomag/natív várakozási határt kérte; külön `feature/p00-acceptance-readiness`, ugyanaz a tiszta managed worktree. Az aktuális nyitott PR-lista üres, a helyi queue csakP00.

Task1: új evidence modul és read-only `--recheck-report`. A trusted checkválasztás, teljes sourcehalmaz/artifact/resource/log/tesztszámláló/leírás újraellenőrzött; nincs report-parancs-végrehajtás vagy inputfelülírás. Eredeti9teszt hiányzó API/CLI miatt RED17; booleanként hamisított exit/sequence külön RED2→GREEN. Task1 teljes50Python GREEN. A summary/Rust-parser megosztott helper, nem két eltérő szabály.

Task2: a226történeti baseline és44csomag tervezett service/test/manifest forrása külön source-only megfigyelés. LANG-06partial megmarad. A gráf/tulajdon/sidecar egyezését ellenőrzi, a fájl/manifest nem provideracceptance.8hiányzó API RED után, majd üres/dupla/vakuus feltétel RED3→GREEN; teljes59Python GREEN. A Task1 staged EOF-figyelmeztetései javítva; a Task2 strict guard egy új EOF-sort megfogott, commit előtt korrigálva. Nem lett hibás guard vagy teszt PASS-ként elszámolva.

Task3: a valódi reporthoz és a recheck stdoutjához kötött evidence_validation/capability_inventory/p00_readiness. Három endpointteszt hiányzó API-RED után GREEN; a leltár/számláló olvasása közbeni késői resourcecsere két külön hamis PASS-a RED→GREEN, végső artifact/log/source-ellenőrzéssel. A Mac adapterfeltétel sharedtesztre átnevezésének külön RED-je is javított. Normál structure körben a binary/native mező unrun, saját teljes integrated státusz nem állítható. A gépi sidecar és a relatív Windows/POSIX contributor guide külön kezeli a hard DAG-ot és a validation/program scope-okat.

A teljes helyi integrated és a változatlan report read-only újraellenőrzése a következő kapu; tényleges eredmény külön bejegyzés. Nincs új Rust DTO/C ABI/MCP/kvóta/produktprovider vagy natív frontendmódosítás, nincs user-app restart. A teljesP00 még részleges, valódi MCP-03/P03 és megfelelő natív acceptance nélkül nincs teljes requirement-lezárás. Nem43tervezett csomag elkészülte az általános P00-kapu.

### Önálló szelet első integrált bizonyítéka

Teljes `verify.py --profile integrated --offline` helyben PASS, source78917d8c6cbe274ebcfdb05f6accc6a75c1a61e8229b0cd30c647a288f104abd előtte/utána azonos.65Python, Rust101, seam3, acquisition6, IPC10/MCP1, natív73futtatott/69PASS/4név szerinti opt-in skip/0hiba, schema1program/5család;16kötelező kör PASS. Minden source/selection/artifact/log/test/description identity current; p00_readiness.independent_status passed, acceptance partial, külső blocker MCP-03/P03. Ez a consumer-pontosítás előtti checkpoint, nem a záró forrás bizonyítéka.

A közvetlen/transzitív consumerjelöléshez további regresszió hiányzó mező RED→GREEN: MCP-03 külön mutatja QA-08direct, QA-14transitive, OS-10transitive kapcsolatát. Teljes66Python GREEN. A végső forrás/terv/handoff a saját következő teljes integrated/recheck és CI köréhez kötött; a nyers log/report ignorált marad.

### Friss review és egyetlen javítási kör

Az egyszeri friss reviewer66Python-tesztet önállóan sikeresen futtatott: Critical0, Important1, Minor1. Important: a legutolsó evidence-pass közben létrejövő új forrásfile nem volt a korábban felfedezett halmazban. A célzott add/remove/change regresszió három valódi RED után GREEN; a végső teljes rediscovery source_changed/stale_source állapotra érvényteleníti a reportot, a külön identityt, a source-only leltár frissességét, a követelménymezőket és az önálló P00-feltételeket.

A81d6928 [első távoli CI-je](https://github.com/szotya/LaTeXIDE/actions/runs/41248094035) Mac/Linux körben sikeres; Windowson a66Python-tesztből65PASS/1ERROR, ezért a Rust shared unrun és az összesítő failed. Nem számoljuk Windows-PASS-nak. A CP1252 kimenet helyben az érintett CLI JSON-tesztet buktatta (UTF8-dekódolás), az új cp1252/ascii teszt RED2→GREEN. A lokális report stdoutja ASCII-escaped, UTF8-kompatibilis JSON, a fájlok UTF8-ak; v1 wire/fixture nem változott. Fix nevű szintetikus Python-suite-okhoz legfeljebb8KiB nyers logvégi diagnosztika került a CLI összesítőbe, külön célzott missing-API RED→GREEN teszttel. Nem kerül nyers report vagy történeti user-evidence Gitbe.

Aktuális Python:69/69 PASS normál és kényszerített cp1252 kimenettel is. A teljes integrált futás és a valódi friss Windows CI a javítás utáni kapu, eredménye a [folytatási PR49-en](https://github.com/szotya/LaTeXIDE/pull/49) követhető. A korábbi81d6928 clean integrated/recheck sourcec3c45e3ecabbff16a49367b27f4eeb4c581cb1dd4e75bd9d8e20f30120e85e96 mellett mind6identity current volt, az inputreport SHA-ja a tényleges CLI-recheck után változatlan maradt; ez a korábbi checkpoint, nem a javított commit bizonyítéka.

Elhalasztott Minor: a Python ignorált `__pycache__` bytecode-ot készíthet/frissíthet a recheck importjainál. A report és a verziózott adat/forrás nem íródik át, folyamat/builder nem indul. A szó szerinti nulla fájlírás nincs implementálva; a Python `-B` kapcsolója letilthatja ezt az interpreter-cache-t. Újabb review-agent nem indult.

### Javítási kör további platformhatára és bizonyíték

A69Pythonos javított53623f7 clean integrated kör sourceabe9129281c649b090ca5de7c686e7ce054a1880267b7edddc523dfae31a3f24 mellett PASS,16kötelező kör, current evidence/önállópassed/acceptancepartial. A távoli41248939028 Windows planning körben is sikeres; ez az aktuális következő commit előtti checkpoint.

A check saját platformjelölését is a kiválasztott futás platformjához kötöttük. Egy másik OS-re átírt rekord korábbi hamis current állapota célzott RED→GREEN; teljes70Python PASS. A végső producer/report/source-metaadat, az outputkódlap és a közvetlen/transzitív feltétel egységes ellenőrzése ebben az egyetlen javítási körben történt. A legfrissebb teljes integrated/recheck és távoli végrehajtás pontos SHA-ja/eredménye a PR49 leírásában és az Issue1 aktuális állapotában kerül visszaellenőrzésre. A nyers helyi report és a CI-jobnapló az adott futás tényleges eredménye; korábbi forráskör nem nevezhető a későbbi commit PASS-ának.

## P18 standalone inherited-FD publikálási integráció — 2026-11-01

A konkrét `p18-fd-phase4-20261101-4vz63c4h` átadás 403 forrás- és 2048 evidence-fájlja saját read/hash/mode/leltárellenőrzésen eltérés nélkül átment. Izolált `szotya/p18-inherited-fd-phase4` branch, frissen visszaolvasott és fetch-elt `origin/main`/tesztalap: `d5ab1a3b7acce41d4849ee3751f67cd1efee50d7`. Csak a 20 P18-owned forrás/teszt/helper/manifest/eredménynapló került át; a 383 közös történeti baseline fájl nem import. A frozen input, producer-report, régi patch, phase3 review és a fő checkout/worker-fák megmaradtak. A helyi byte-kötés nem signed/OS-atomi/immutable garancia.

A saját phase4 kódreview ellenőrizte a parent-only CString/attribute/action előkészítést, a Darwin child-only SETEXEC műveletet, a 0/1/2 allowlistet, a Rust exec-error pipe és az eredeti child PID/group megőrzését, valamint a macOS cfg-határt. A régi P03 phase3 review nem az új FD-delta független jóváhagyása. A saját új kontrollok a non-CLOEXEC file/pipe és magas FD4096/8192 mellett a szülő flags/offset/bytes változatlanságát, a normál stdio/új compilerpipe-ot, ENOENT/ENOEXEC/pre-exec hibát és saját ordinary-descendant dropot is lefedik.

Rutinszerű publikálási delta: három személyes abszolút dokumentációs út repository-relatív példa lett; a phase4 driver egy Cargo jobbal és soros teljes OS-körrel dolgozik. A CI friss privát `LATEXIDE_P18_PHASE3_ROOT/fixtures` könyvtárat készít elő a Mac-verifiernek: a generációs teszt ezt explicit kéri, hiányát nem skip/assert/sandbox-gyengítés oldja fel. A manifestben kért handoff/ledger/skill-reference frissült. Nincs production modulregisztráció, DTO/Cargo/wire/C ABI/MCP vagy más package implementációs módosítás.

Első saját macOS 27.2 arm64 ellenőrzések (történeti A cohort), külső privát scratch/cache és már meglévő offline Rust/TeX használatával, sorosan:

- Az inspected `phase4_run.py --suite fd`, majd `--suite all` új label/target mellett 7 PASS / 0 FAIL / 0 ignored / 83 filtered, illetve 87 PASS / 0 FAIL / 0 ignored / 3 filtered. Mindkettőnél friss tesztkompiláció, pontos kötelező ID-k és változatlan source/binary/tool hash. A 7 a 87 részhalmaza.
- `phase4_evidence.py before`, `phase4_run.py --suite tex`, `phase4_evidence.py validate`: 1 PASS / 0 FAIL / 0 ignored / 89 filtered; kontroll és védett multifile/BOM/CRLF/fontspec PDF egy-egy oldal. Valódi parser/text/render PASS, a két render byteazonos és vizuálisan ellenőrzött; read-only TeX metaadat/selected hash változatlan. Ez saját szintetikus compiler-workflow, nem az élő natív app.
- `cargo test --workspace --no-run --message-format=json --locked --offline --jobs 1 --target-dir <own-workspace-target>` után kizárólag az aktuális `profile.test=true` artifactok listázása és soros futtatása: 186 PASS / 0 FAIL / 5 named ignored / 191 discovered. Nem-test CLI-t nem próbáltunk tesztharnessként futtatni. Dokumentációs tesztek külön unrun. A workspace átfed a P18 körrel, a számok nem összeadandók.
- `cargo check -p latexide-core --tests --target x86_64-pc-windows-msvc --locked --offline --jobs 1 --target-dir <own-windows-target>`: exit 0; type-check, nem Windows runtime.

Saját code-source digest a fenti körökben `a20aec1462649fceb7ad9a5fbca21a0883fe243e440982bacb2009b371f618aa`; producer receipt `3c443033d87ae75214990843c059f7b1022c6801c6bea9414b54864d58be5e58` külön. A producer történeti compile/setup/discovery/report hibái megmaradnak és nem a publikáló futásai. A nyers saját log/receipt/build/PDF a helyi evidence-határon belül marad. A friss PR-HEAD required CI/review/base/conversation és merge-readback külön publikálási kapu, nem a régi CI továbbnevezése.

P18 és SEC-01/02/05 részleges marad. Production VFS/Runtime/native/P09/BuildSupervisor és Stop/Join, macOS 14 floor, Windows 11/WinUI/HANDLE és Linux runtime/desktop, setsid/controller-death/cross-user/whole-OS továbbra unrun. A P23 szigorú AX-FAIL nincs felmentve; nincs GUI/focus/TCC/model/letöltés/telepítés vagy worker-adminisztráció.

Publikálási source-kapu: az első `verify.py --profile structure` a saját külső summary-cache artifact-root bekötése miatt összesítve failed maradt, noha 70 Python-teszt exit 0 volt. Ezt nem neveztük PASS-nak. A saját ignorált `target` a verifier által támogatott, ugyanahhoz a privát külső cache-hez tartozó gyökérre mutat; kapu-/termékkód vagy assert nem változott, a hibás report/log megmaradt. Az új `--profile structure` kör generated-contracts/development-plans/coordinator70/documentation kapuja PASS. Külön `python3 -B -m unittest discover -s tests -p 'test_*.py'`: 6 PASS. A nyers saját receipt a forráskód-, log- és toolhash-t külön őrzi; e záró dokumentáció után a végső structure-kör és a PR-HEAD CI újból aktuális forráshoz kötött ellenőrzés.

PR54 első commitja `374196a`; az [első távoli futás](https://github.com/szotya/LaTeXIDE/actions/runs/41341898684) workflow-konfigurációs hibával, 0 job és 0 teszt mellett állt meg. A szintaktikailag érvényes YAML job-level `env` alatt használta a `runner.temp` kontextust, amit a [GitHub context-availability szerződése](https://docs.github.com/en/actions/reference/workflows-and-actions/contexts#context-availability) csak step-szinten enged itt. A két fogyasztó step saját `env` mezőjébe került ugyanaz a privát fixture-út; kapu/skip/assert és Rust-kód nem változott. Az eredeti failed workflow és commit megmarad; a javított PR-HEAD teljes CI-je új kapu, nem vak újraindítás.

A `90c67be` [új CI-je](https://github.com/szotya/LaTeXIDE/actions/runs/41342270882) már valódi jobokat indított: a két planning és az Ubuntu Rust/provider kör success. A Mac fixture-előkészítés success, de a Rust-kör failed (a megjelent részszámláló 159 PASS / 19 FAIL / 5 ignored); az utána függő natív/runtime körei unrun. A Mac job logja nem tartalmazta a tényleges Rust-hibák szövegét, csak a verifier összesítését, ezért egy failure-only, repo-n belüli logútvonalra korlátozott, checkenként legfeljebb 64 KiB-os diagnosztikai step került a saját publikálási workflow-ba. Ez nem rerun/bypass vagy assert/skip-módosítás; az ok feltárása és a friss kötelező CI tovább nyitott.

A `170c3fe` [diagnosztikai CI](https://github.com/szotya/LaTeXIDE/actions/runs/41342935578) már megmutatta, hogy a hét új inherited-FD kontroll Mac CI-n is PASS; a 19 hiba a generation-capture útban jelentkező általános `Storage` eredmény (egy kapcsolódó assert eltérő hibakategóriát látott). A capture I/O-lépéseknél csak test buildben jelenik meg stage/kind/errno diagnosztika; az eredeti hibatérkép és fail-closed döntés változatlan. E diagnosztikai forrás új saját Mac27.2 arm64 teljes P18 köre friss targeten 87 PASS / 0 FAIL / 0 ignored / 3 filtered, változatlan source/binary/tool hash; code-source `f0ffa6d45506130e564b2b19e7b5bbedbf6bcb07f25642992f4f16b22855ec26`. Ez nem az előző workspace/TeX cohort újrafuttatása és nem javított Mac15 CI-PASS. A valódi CI-errno feltárása, az ok kezelése és a friss required gate még folyamatban.

Az `edf26ce` [következő CI-je](https://github.com/szotya/LaTeXIDE/actions/runs/41343625068) `snapshot_publish` lépésben EACCES/errno13-at mutatott. Saját friss, kizárólag szintetikus 0700/0500 könyvtárakon Mac27.2 alatt a descriptor-relative `renameatx_np(RENAME_EXCL)` és a szülő-fsync mind a külső, mind egy külön privát belső fájlrendszerkontrollon sikeres, bytevesztés nélkül. Ez nem Mac15 eredmény: a CI Mac-fixture előkészítésében azonos két mode-kontroll külön naplózza a rename és fsync eredményét, az eredeti Rust-kaput változatlanul hagyva. A saját belső kontroll egyedi privát tempje megmaradt; nem történt OS/ownership/beállításmódosítás vagy idegen FD-hozzáférés.


### P18 Mac15 privát rename/seal javítás és végső helyi cohort

A `ba3b53c` [CI-je](https://github.com/szotya/LaTeXIDE/actions/runs/41344272762) saját üres fixture-ökön 0700→rename success, 0500→rename errno13 és mindkettőn sikeres parent-fsync eredményt adott. A 19 generation-hiba oka az előre write-disabled könyvtár átnevezése, nem a descriptoröröklés vagy a sandbox. Az [Apple rename(2) szerződése](https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/rename.2.html) dokumentálja e korlátozást. A helyi Mac27.2 eltérő viselkedését nem tekintettük Mac15 felmentésnek.

A capture most a host-authority lease és privát 0700 generation alatt először exkluzívan átnevezi a még 0700 inputstaginget, majd a builder megtartott descriptorain zárja az inputgyökeret/nested könyvtárakat 0500-ra. Az inputfájlok már 0400-ak. Ready token, compilerlaunch és output-előkészítés csak a sealed-mode/uid, tényleges byte-digest/identity és cancellation ellenőrzése után lehet; a végső `validate_files` is megmaradt. A köztes fájlnév nem host capability. Hiba/cancel/tamper nem ad Ready-t; no-overwrite és az eredeti projekt ellenőrzése megmaradt. Ez nem same-UID immutability vagy OS-atomi filesystem-publication, és nem változtat raw open flaget, allowlistet, kvótát, ABI-t vagy runtime ownert.

Három új valódi regresszió a rename/seal köztes pontján ellenőrzi a privát mode-okat/host lease-t; azonos size+mtime mellett módosít snapshotbyte-ot; illetve késői cancelt kér. `phase4_run.py --suite rename` a régi sorrenden friss binárissal 0 PASS / 3 FAIL / 0 ignored / 90 filtered (a várt tranzakciós határ nem figyelhető meg), a javítással 3 PASS / 0 FAIL / 0 ignored / 90 filtered. Mindkét nyers log/forrás/bináris/receipt megmaradt; ez viselkedési RED, nem compile/setup hiba. A driver a három pontos, nem nulla kiválasztott ID-t megköveteli.

Végső, formázott code-source digest: `8a1b0919c38ac5df1edbe6f9e4d6f8c7dea46c105cc25d4bd33f7fdbbac9d85a`. Saját új Mac27.2 arm64 targetek/címkék, offline egy Cargo job, soros tesztek:

- `phase4_run.py --suite all`: 90 PASS / 0 FAIL / 0 ignored / 3 filtered, a hét inherited-FD és három rename regresszióval; friss fordítás, változatlan source/binary/tool. Receipt SHA256 `c0689e15a08dab968f0c0a62828ec789198eb89db65b8b495c25d8fd327244ac`.
- `cargo test --workspace --no-run --message-format=json --locked --offline --jobs 1 --target-dir <own-fresh-workspace-target>`, majd az aktuális `profile.test=true` artifactok tényleges listázása és `--test-threads=1` futtatása: 189 PASS / 0 FAIL / 5 ignored / 194 discovered. Az öt kihagyott ID: `os_subprocess_boundary_probe`, `p18_os_probe_child`, `review_focus_r2`, `security_service::execution::tests::compiler_adapter_real_tex_offline`, `security_service::generation::tex_tests::generation_real_tex_offline`. A külön P18-kör opt-in OS-próbákat, a külön TeX-kör a generation-TeX-et futtatja; az átfedő számlálók nem összeadandók, doctest unrun. Workspace receipt SHA256 `dca0dde316cf445ebe81add924ae2fad33ef6a262e0cc95d87c7dbcb0f2c2363`.
- `phase4_evidence.py before`, friss `phase4_run.py --suite tex`, majd `phase4_evidence.py validate`: 1 PASS / 0 FAIL / 0 ignored / 92 filtered; két egyoldalas PDF valódi parser/text/cross-reference/render PASS, byteazonos render vizuálisan is ellenőrzött. Read-only TeX metaadat/selected bytes változatlan. TeX receipt SHA256 `ce4f6dcc6706f1057a1ce8ff4c256e482a8b6d5779d31db6e4eb59b8d46dce8f`, PDF-validation SHA256 `bb95f810244138fc5b893c38ffdee1b8a756f16628df4e3818ac218647adcc10`.
- `cargo check -p latexide-core --tests --target x86_64-pc-windows-msvc --locked --offline --jobs 1 --target-dir <own-fresh-windows-target>`: exit0, változatlan source/tool; type-check, Windows runtime unrun. A három módosított Rust-fájl `rustfmt --edition 2024 --check` ellenőrzése PASS.

Két érvényes PR-review észrevétel javult a failure-only logstepben: explicit Bash shell kell a Windows job Python-heredocjához, és a `timed_out` verifierkimenet is diagnosztikát ad. A kivont tényleges Bash/Python script saját szintetikus failed/timeout/passed/outside-path fixture-ökkel bizonyította a két legfeljebb64KiB-os tailt, a passed kihagyását és a repo-n kívüli log elutasítását. Ez nem natív Windows failure-branch futtatás. A két nem funkcionális történeti helper-refaktort a reviewer a forrás/receipt-megőrzési indok után visszavonta; nem neveztük implementált javításnak. A friss HEAD required CI/review/conversation kapuja külön marad; nincs skip, assertgyengítés, allowlist-bővítés vagy P23-felmentés.


### P18 aktuális publikálási blokkoló: nem kvalifikált ignored tesztek

A tesztelt rename/seal javítás normál követő commitként/pushként került ugyanarra a PR54-re: `33ef2d6606244a63b2cd979bc97cf4b266fa17ad`, parent `ba3b53c904726d6a341e8dd9000693e23db09682`; a tested/remote main továbbra `d5ab1a3b7acce41d4849ee3751f67cd1efee50d7`. Kilenc scope-fájl staged guard0finding; teljes tracked403/0finding, diff check és friss structure70/docs PASS. A két tényleges CI-diagnosztikai review-finding javítása bizonyítékkal megválaszolt/lezárt; a két helper-refaktor elhalasztása nem implementált fix.

A [41346030822 futás](https://github.com/szotya/LaTeXIDE/actions/runs/41346030822) Mac15 [124965962795 jobja](https://github.com/szotya/LaTeXIDE/actions/runs/41346030822/job/124965962795) már189 Rust PASS / 0 FAIL / 5 ignored / 194 összes esetet adott, a cargo subprocess exit0. A hét FD és három új rename-window eset ott is PASS; a korábbi19capture-hiba megszűnt. Ez önmagában nem verifier/CI-PASS: a változatlan `evidence.rust_summary` alapértelmezett required validálása nem enged nem kvalifikált skipet, ezért az öt korábban felsorolt ID-ra `Unqualified test skip` eredményt ad. A raw CI-log timestamp-elt payloadjának saját, változatlan parserrel való újraolvasása ugyanezt a194/189/5 megfigyelést és pontos hibát reprodukálta; `allow_failures=True` kizárólag e megfigyelés kiolvasásához használt, nem a kapuban és nem PASS-nak. Parser SHA256 `63608f127368da1295334a97077cfcbe252b7fc8348d45ab53d28665e47d0ed0`; nyers CI-log SHA256 `8ba55e51440ffae238b3b7ae32073b3913844f1995b040e7757145b226ec9548`.

A függő isolated-module-seam/integration-queue/runtime-build/IPC/MCP/native-controls ebben a Mac-körben unrun; a külön tools6 és schema1program/5wire-family PASS ezt nem pótolja. Az új helyi90P18/189workspace/TeX eredmény nem teljes Mac15 integrated-PASS. A normál CI-ben hiányzó két parent-OS és két TeX opt-in kör, valamint a privát gyermek-helper viszonyát a szigorú integrated-kapuhoz külön kvalifikálni kell; a helyi read-only TeX eredményt nem lehet a runner előfeltételének helyettesíteni. A publikáló nem ad skipallowlistet, nem távolít el assertet/required lépést és nem telepít runtime-ot. PR54 nyitva marad, merge nincs. Új döntés szükséges a CI-kör szabályos kvalifikációjáról/előkészítéséről; P18/SEC és P23/platform acceptance változatlanul részleges.

Megőrzés a commit előtt: a403frozen forrás/2048evidence újrahash/mode/leltár eltérés nélkül; mind az öt megfigyelt munkafa HEAD/index/staged változatlan. A live P18 és P00 worker forrásában rendre10 és25 eltérés figyelhető meg az induló read-only snapshothoz képest; ezeket nem importáltuk és nem írtuk. A fő checkout/P03/P23 forrás változatlan. A byteállapotot és a saját izolált módosításokat külön rögzítjük, idegen változás okát nem állítjuk.

## P00 natív reply-jelölt publikálása — 2026-11-01

A `p00-native-reply-20261101-review-b7c4d9ee` packet saját hash-, mód-, méret- és leltárellenőrzése 467 forrásfájlon és 191 evidence-fájlon eltérés nélküli. A térképe byteazonos a `2258d6c5` P03-reviewed inputtal; a review SHA256 értéke `b7c4d9eeb1296d29314bccf0f5a04b1f7e4db0700aadfa63ba31f25ccbf0e0da`. A friss main-alap `d5ab1a3b7acce41d4849ee3751f67cd1efee50d7` régi adaptere miatt a checked-v1 guard egésze és a tíztesztes RuntimeReplyTests fájl része a jelöltnek. Két pontos kód- és tesztfájl, négy szelektív dokumentációs/skill-út; más P03-provider, UI, AX, CI, Rust vagy IPC forrás nem importált. A blokkolt P18 PR külön marad.

Saját új macOS 27.2 arm64 / Rust 1.99.1 / Swift 6.4.2 kör: `cargo build -p latexide-ffi -p latexide-mcp --locked --offline --jobs 1 --message-format=json --target-dir <own>` PASS; `swift build --package-path apps/macos --scratch-path <own> --disable-sandbox --build-system native --jobs 1 --build-tests` link PASS. Pontosan tíz source-azonos ID listázása után `swift test ... --skip-build --filter RuntimeReplyTests`: 10 PASS / 0 FAIL / 0 skip / 0 unexpected. Valódi main C ABI és Save/undo/BOM/logikai U+FEFF kontrollok; a teljes helyi natív és élő GUI kör unrun. `cargo test --workspace --locked --offline --jobs 1 --target-dir <own> -- --test-threads=1`: 101 PASS / 0 FAIL / 0 ignored. A source/tool/static/testbinary kötés stabil; code-source digest `96ecbd7a5b2b11467eb962d82f1266265afde7b014a274c42b65f9c755bbc105`.

A producer és a P03-review 66/415/68/10, illetve 22 required / 98 Python / 105 Rust / 86 natív PASS + 4 opt-in körei külön történeti eredmények; nem saját újrafuttatások és nem összeadandók. A veszteségmentes string-token fa és a typed raw-0 guard megőrzi az 1 MiB-os frame-et, a depth/chunk/UInt64, bytearray, document/revision0/offset/total/progress és domain-code határokat. Nem ad teljes generált schema-, wire-ID-, capability- vagy R4 lifetime-garanciát.

A saját targetkönyvtár hiánya miatti első build és a Swift CLI list/filter discovery-hiba megőrzött setup/CLI failure; fordítás vagy teszt nem futott le bennük. A source-kapu első körében 70 Python-teszt sikeres volt, de a coordinator és documentation check a külső summary-cache miatt `Output outside declared directories` hibával failed lett. A korrekciós preflight egy helyett két failed checket talált, ezért megállt az alias módosítása előtt; a shell következő parancsa mégis elindította a második kört. Abban ismét 70 Python-teszt sikeres volt, de az összesítő változatlanul failed. Mindkét report megmaradt. A tényleges javítás kizárólag a saját ignorált verification aliast kötötte a meglévő engedélyezett target alá. Változatlan verifierrel az új `structure-docs-final` report generated-contracts/plans/70 Python/documentation eredménye PASS. Az átfedő körök számlálói nem összeadandók.

Az első publikált commit `d69f23c`, [PR58](https://github.com/szotya/LaTeXIDE/pull/58), [CI41349325124](https://github.com/szotya/LaTeXIDE/actions/runs/41349325124): hét job success. Mac15 Rust 101, seam 3, IPC 10, MCP 1, tools 6; XCTest 79 PASS + 4 név szerinti opt-in / 83 módszer; schema 1 program/5 wire-család PASS. Ubuntu Rust 101, Windows Server Rust 88, mindkettőn seam 3 és coordinator 70 PASS. A kötelező GitHub Actions összesítő success. A review három dokumentációs olvashatósági megjegyzését a szövegezés javítja, a tesztelt natív kód változatlan. Az új PR-HEAD CI/review/merge/readback külön kapu.

Pontos hash-ek, teszt-ID-k, a hibák sorrendje és a fennmaradó korlátok a [P00 eredménynaplóban](development/results/P00.md#natív-v1-reply-jelölt-szűk-publikálási-integráció--2026-11-01), a megőrzendő szerződés az új [skill-referenciában](../skills/latexide-platform-development/references/runtime-protocol.md). Issue 1/4, teljes P00/MCP-03, R2–R5, P23 AX, platform- és élő acceptance nyitott. Worker HEAD/index, felhasználói session és GUI nem módosult.


### P00 completion-guard: diffen kívüli review értékelése

Az `ea68923` HEAD hét kötelező CI-jobja success, a három docs-review javítás elfogadott. A review body két további kódállítása miatt a már előkészített merge nem indult el. A „UInt64 == Int nem fordul” állításra a telepített Swift `BinaryInteger` generic equality operátora és a pontos kifejezést fordító saját/CI/RED/GREEN build ad cáfoló bizonyítékot; ezen a soron nincs cast-változtatás.

A completion-limit/caret hiányát két új teszt valóban reprodukálta: 12 módszerből 10 PASS / 2 FAIL, összesen 6 assertion-failure esemény és 0 unexpected. A meglévő Rust 20 jelöltes limitjét és a már továbbított `caret_utf16` értéket a két engedélyezett natív fájl guardja köti: legfeljebb 20 item, `start <= caret`, utána `caret - start <= length`. Nincs új UI-, caller-, Rust-, wire- vagy csomagfüggőség. A javítással a friss izolált Foundation/C ABI-only kör 12 PASS; külön az eredeti teljes SwiftPM package új linkje és 12 pontos XCTestje is PASS / 0 FAIL / 0 skip / 0 unexpected. Két átfedő kör, nem 24 módszer.

A változatlan Rust source/static mellé az új natív source/test/bináris saját kötést kapott: code-source `10b42d014d60ff1fe89a993c8a7560c9fb81c657f09804e2d3e9da80f7478add`, native12 receipt SHA256 `9cee9285ec6a9d483371b84a40a90545a280615af62e4b36ff1957e7205bc809`. A korábbi Rust 101 eredmény történeti, nem újrafuttatott Swift-delta bizonyíték. A frozen P03-review az eredeti inputon marad; a completion-javítás külön publisher-delta. Friss source/CI/review és új expected-HEAD merge-szándék szükséges, a régi szándék nem használható fel. [Pontos sorrend és korlátok](development/results/P00.md#pr58-diffen-kívüli-review-és-completion-guard-javítás).


## P01 RecoveryPort első szelet publikálói integrációja — 2026-11-01

A kész átadott scope csak olvasó checkpoint-validátor, nyugtázott journal-visszajátszás és szintetikus source-adapter; teljes DOC-01/P01 acceptance nincs. A fagyasztott 388 source / 57 evidence fájl hash-, mód-, méret- és leltáregyezése ellenőrzött. A producer `d5ab1a3` tesztalapját és receiptjét nem írtuk át. A friss remote main `b1940162e84abf91fa4caabddde65e6c019d31aa`; új izolált publikálói branch, öt pontos kezdeti import, 383 régi baseline-fájl és az aktív worker új durable-journal forrása nem input. A korábbi P00 decoder/main és a blokkolt PR54 külön marad.

Saját macOS 27.2 arm64 / meglévő Rust 1.99.1, privát másolt offline cache/target/temp, `CARGO_BUILD_JOBS=1`, soros `--test-threads=1`. Tényleges Cargo argv: `test -p latexide-core --test document_contract --locked --offline --jobs 1 --message-format=json -- --test-threads=1` import előtt 13 PASS; ugyanez `recovery_contract` célon import után 16 PASS. `test -p latexide-contracts --test compatibility --test snapshot_contract --test envelope_contract` azonos kapcsolókkal 20 PASS; `test --workspace` azonos kapcsolókkal 117 PASS. Minden kör 0 FAIL / 0 ignored / 0 filtered; a körök átfednek. A recovery executable friss fordításból jött, 16 tényleges PASS ID/lista és változatlan source/tool/binary kötés mellett. Célzott `rustfmt --check --edition 2024` a három Rust-fájlon PASS. `cargo run -p latexide-contracts --bin latexide-integration --locked --offline --jobs 1 -- --root .` P00/P01 queue PASS, `not_applied`; runtime-hook nem történt.

A saját forrásreview nem talált javítandó hibát a szűk szeletben. Külön, frissen fordított exact SHA-helper 22 vegyes byte-/padding-/block-/1 MiB-határ vektoron Python hashlibgel egyezett; nem 22 további recovery- vagy crash-teszt. A producer korábbi 16/20/13 és három várt mutáns-FAIL köre történeti, külön megmarad. Az első saját producer-map összehasonlítás listát hasonlított maphez, ezért 0 teszttel assertionnel megállt; explicit sémanormalizálással mind a 388 SHA/mód/méret egyezett. A sikertelen adminisztratív kísérlet is megőrzött, nem teszt-RED vagy forráshiba.

A négy dokumentációs útvonal (P01 napló, handoff, ez a ledger és a parallel-development skill-reference) a szükséges publisher-delta. A három Rust-fájl és a request-manifest byteazonos maradt. Nincs közös Runtime/Cargo/Save/native új funkció, új függőség, második authoritative store, automatikus Save vagy GUI/AX/TCC művelet. [Pontos forrás-/bináris-kötés és parancsok](development/results/P01.md#szűk-publikálói-integráció-a-friss-mainre--2026-11-01), [hordozható szerződés](../skills/latexide-platform-development/references/parallel-development.md#p01-read-only-recovery-slice). Tartós writer/checkpoint/framing/nyugta, processcrash, OS lock, undo/evikció, natív restore és Windows/Linux desktop unrun. Az aktuális PR-HEAD CI/review és merge utáni főági readback külön kapu; issue 2 nyitott marad.

Végső `python3 -B integration/registry/verify.py --profile structure` saját targetbe zárt outputtal PASS: generated contracts, development plans, 70 coordinator Python és fixed-guide documentation. Kiválasztott source `9cecc4214e5875c2d82fd7880256e7aff3a6f925cec27eea47c44d0aadd69490`; a reusable guide benne van, a handoff/ledger/result journal külön manuális/staged/Git-blob ellenőrzést kap. Ez a kör nem futtatott natív vagy Windows/Linux desktop tesztet.


## P04 explicit-observation VFS első szelet publikálása — 2026-11-02

A `p04-first-slice-20261101-6d127e87` packet 388 source / 108 evidence hash-, mód-, méret- és leltáregyezése ellenőrzött. Történeti produceralap d5ab megmaradt; a friss remote és saját izolált tesztalap `1ce8fdddc7d9a0dafbf2d8e2a4c9ee01880e2482`. A patch csak az öt új owned pathra alkalmazható. A 383 baseline és a későbbi live filesystem-producer forrása nem importált; a main P00/P01 változásai megmaradtak. Három korai parancs nem indulhatott a már hiányzó régi cwd-ben, 0 teszt/Git írás; tényleges repóleltár után új kezelt publikálói checkout készült, visszaállítás/takarítás nélkül.

Saját meglévő Rust 1.99.1, egy build job, privát másolt offline cache/target/temp és soros tesztek. `cargo test -p latexide-core --test document_contract --locked --offline --jobs 1 --message-format=json -- --test-threads=1` import előtt 13 PASS; `vfs_contract` célon import után 15 PASS. `cargo test --workspace` azonos kapcsolókkal 132 PASS, benne VFS15 és korábbi P01 recovery16; körök átfednek, 0 FAIL / 0 ignored / 0 filtered. Friss VFS executable, pontos 15 ID/lista és változatlan source/tool/binary kötés. Célzott `rustfmt --check --edition 2024` PASS; `cargo run -p latexide-contracts --bin latexide-integration --locked --offline --jobs 1 -- --root .` P00/P01/P04 queue PASS, `not_applied`. Külön SHA-helper 22 vegyes byte-/padding-/block-/1 MiB-vektoron Python hashlibgel egyezett, nem új VFS/PDF/binary-asset workflow. A producer 15/76/32/136 köre történeti, nem újrafuttatásként szerepel.

A saját review az explicit complete host-observation, digest/kéréskötés, dirty overlay, revízió/epoch/identitás/konfliktus, quota/UTF-8, pontos útvonal és atomi publikálás határát ellenőrizte; a kész szeletben javítandó megállapítás nem maradt. Négy dokumentációs út külön publisher-delta; a három Rust-fájl és a kérésmanifest frozen-byte-azonos. Nincs Runtime/Cargo/Save/compiler/native/CI/dependency új scope, sem GUI/AX/TCC vagy felhasználói session-művelet. [Pontos eredmény és korlátok](development/results/P04.md#publikálói-integráció-a-friss-mainre--2026-11-02), [hordozható szerződés](../skills/latexide-platform-development/references/parallel-development.md#p04-explicit-observation-vfs-slice).

Az összes handoff-limit unrun maradt: OS watcher/overflow/walk/identity/confinement és teljes volume/platformmátrix; P00/P18 capture/security authority; shared runtime/consumer/multi-root; natív fókusz/IME/save/undo; Windows11 Intel+AMD és Linux desktop; release/production. A kért P09 preallocation/total-memory, valid-empty-PDF-stream és binary-input határ nincs a P04 inputjában: nincs parser/provenance-validity állítás vagy javítás; az adapter utólagos kvótája a külső producer előzetes allokációját nem korlátozza. Teljes P04 és az issue 5 nyitott. Az aktuális PR-HEAD kötelező CI/review/conversation, expected-HEAD merge és actual-main CI külön kapu.

Végső structure profil saját target alatti outputtal PASS: generated contracts, planning, 70 Python és fixed-guide documentation; kiválasztott source `97cf0ce243ed73b5dffae55685425f2e174806ba7062ebcd97f9555f7f9e3fc5`. A handoff/ledger/result journal külön manuális/staged/Git-blob ellenőrzést kap. A forráskapu nem natív/platform/release acceptance.


## P19 korlátos szintetikus fault-harness publikálása — 2026-11-02

A frozen 396 source / 107 evidence leltár hash/mód/méret szerint egyezik. Csak a 13 owned új path került a friss `5693ae893d86f042f2a453f652b69d0a0376a00b` mainről indított izolált publikálási branchbe; a 383 történeti baseline nem importált. Öt mainbeli változás és tizenkét új baseline-source megmaradt. A producer d5ab tesztalapja, régi receiptje, patchje és eredménye változatlan; a saját új kör külön bizonyíték.

Soros, meglévő Python 3.14.8 / macOS arm64 / privát külső scratch. `python3 -B -W error::ResourceWarning tests/quality_corpus/test_harness.py`: pontos 19 módszer PASS, 29 subtest, 0 FAIL/error/skip/ignored/filtered/blocked/unrun. A belső 32 producerhívás várt negatív outcome-jai külön maradnak. `python3 -B -W error::ResourceWarning tests/quality_corpus/run.py --report "$P19_SCRATCH/evidence/synthetic-matrix.json"`: 10 saját helper-fault PASS és külön 16 seed1901 property PASS; eltérő, átfedő egységek. Mind a tíz mátrix-case forrás/helper/interpreter/nonce/input/ack/sequence/raw disk/recovered byte/log és teljes saved-receipt kötése frissen visszaellenőrzött. A negatív kontrollok elutasítják a partial editet, bool-revíziót, csonka/hibás eventet, artifact-elhallgatást és módosított verdictet; skip/timeout/missing/zero nem siker.

Meglévő Rust 1.99.1, privát másolt offline Cargo-cache, új saját target, `--locked --offline --jobs 1`: friss `latexide-integration` CLI a P00/P01/P04/P19 manifest queue-t `not_applied` állapotban ellenőrizte. Nem alkalmazott közös hookot és nem futtatott kérésmanifest-parancsot. A 19 saját Python-módszer nem azonos a közös coordinator suite-tal. A változatlan `python3 -B integration/registry/verify.py --profile structure` végső futása PASS: generated contracts, plans, 70 közös Python és fixed-guide documentation; helyi teljes Rust/native/IPC/TeX kör nem futott.

Az első intake-adminisztráció téves receiptmező-értelmezésen assertionnel állt meg, 0 teszt/build/írás mellett. A tényleges full-source-map és átvezető source-receipt kötés ellenőrizve, a hibás kísérlet külön megőrizve. A saját review nem talált nyitott javítandó hibát a kész szűk szeletben. A három Python-fájl, corpus, README-k és request frozen-byte-azonos; a result journal/handoff/ledger/skill-reference külön dokumentációs delta.

[Pontos eredmény és parancsok](development/results/P19.md#publikálói-integráció-a-friss-mainre--2026-11-02), [hordozható határ](../skills/latexide-platform-development/references/parallel-development.md#p19-bounded-synthetic-fault-harness). P01/P03-provider, TeX/font/SVG/PDF/ref/SyncTeX recipe, hosszú soak, fizikai fault, natív Mac, Windows11/WinUI Intel+AMD, Linux desktop és teljes QA-01/02/05/09/issue20 acceptance unrun/partial. A P09 parser preallocation/total-memory, valid-empty-PDF-stream és binary-input/provenance hiányai külön és nyitottak; ez a szintetikus modell nem javítja és nem minősíti őket. Nincs runtime/Cargo/Save/native/compiler/CI/dependency új scope; direct edit/explicit Save/Save utáni undo megmarad. PR-HEAD CI/review/merge és actual-main readback külön kapu.

Structure source-kötés: `6a7ac12ac002eaf43765c06e18c765f64600687f349c2d974b7d32f262ac8adb`. A handoff/ledger/result journal külön manuális/staged/Git-blob ellenőrzést kap. A normál PR- és főági CI eredménye ettől külön.


## P09 kontrollált offline artifact-szelet publikálása — 2026-11-02

A `p09-controlled-first-slice-context-20261102-52c6a4e8-custody4` packet 392 source / 373 selected evidence SHA/mód/méret/original-path-map egyezése ellenőrzött. Az új receipt az eredeti392/53e79e és tényleges mellékelt59f0 producer reportot köti; az előző ready3 3b16 producer-hibán blokkolt 0 build/teszt/push/PR/merge kör és reportja megmaradt. Saját friss remote/tesztalap `2ea71ef59a0f771ed2a0746f190c8c891c1bc13b`, külön kezelt publikálási branch. Csak a kilenc új owned út importált, 383 baseline nem; a main öt módosított és 25 új fájlja megmaradt. Az élő408/helper/arena forrás nem input.

Saját meglévő Rust/Cargo1.99.1, macOS arm64, privát másolt offline cache/új target/temp, egy build job és soros tesztek. `cargo test -p latexide-build --test pipeline_contract --locked --offline --jobs 1 --message-format=json -- --test-threads=1`: pontos 19 PASS, 0 FAIL/error/skip/ignored/filtered; friss `fresh=false` executable, 19 source-ID/lista és fordítói depfile alapján három Rust + három PDF input kötött. A szélesebb hétfájlos inventory README-je dokumentáció, nem fordítói input. Azonos opciókkal `-p latexide-contracts`:32PASS; `--workspace`:151PASS, 0 FAIL/ignored/filtered. A 19 és32 a151 része, a körök nem összeadandók. Célzott rustfmt PASS; friss P00/P01/P04/P09/P19 coordinator queue `not_applied`, parancsot/hookot nem alkalmazott. A nonce csak a saját validációs kísérletet azonosítja, nem új BuildPort-wire kötés. A történeti producer/Poppler/render/TeX eredmény nem újrafuttatás.

A kötelező saját review a 392-es régi in-process CoreGraphics és a más SHA-jú 408-as helper/preflight findingjeit külön értékelte. IR-001 közvetlen spawn/FD-határa nincs a régi kódban, ez nem portolt fix/FD-isolation PASS. IR-002 új preflight branch hiányzik; a régi adapter explicit Filter/DecodeParms policy nélkül delegál, ezért strict dictionary policy és e régi konkrét kontroll unrun, nem fixed. Valid compressed-empty elutasítás, natív repair/conformance/nested-font-image hiány és postallocation decodedlimit megmarad; nincs preallocation/total-memory/time isolation. Raw binary image/font input, trusted host/compiler completion és tényleges provenance nincs bekötve. [Pontos táblázat és eredmény](development/results/P09.md#publisher-integration-on-current-main--2026-11-02), [hordozható szerződés](../skills/latexide-platform-development/references/parallel-development.md#p09-controlled-offline-artifact-slice).

A három Rust-fájl, három kontrollált PDF és inert request frozen-byte/módazonos; a result journal/fixture README/handoff/ledger/skill-reference külön dokumentációs delta. Nincs lib/runtime/Cargo/Save/compiler/native/CI/dependency új hook, második állapotforrás, implicit Save vagy GUI/AX/TCC/live session művelet. Teljes BLD-01/02/03/P09/issue10, TeX/BuildSupervisor/OS race/process tree/SyncTeX/multipass/raw asset, generic strict PDF/resource, natív Mac14/Windows11/Linux desktop és production/release acceptance partial/unrun. Non-Mac P09 zero-case nem PASS. A változatlan structure-kapu generated contracts/plans/70 coordinator Python/fixed-guide documentation ellenőrzése PASS. A friss PR-HEAD CI/review/expected-HEAD merge/actual-main CI külön kapu.

Végső structure source-kötés: `a5adfab812d91f9adec7e10aefa019ce96f9b37a7ea1717f3d09895db5c2320b`. A handoff/ledger/result journal külön manuális/staged/Git-blob kontrollt kap; nem natív/platform/production acceptance.


## PR54 szigorú P18 CI-integráció folytatása — 2026-11-02

A felhasználó kifejezetten engedélyezte a konfliktusfeloldást, a kapugyengítés nélküli P18 CI-integrációt, a review kezelését és kizárólag teljesen zöld CI utáni squash merge-öt. Saját munkafa, a `908b012` PR-head és friss `3e3b196` main additív összevezetése: csak handoff/ledger/skill konfliktus; a main öt új integrációja megmaradt. A fő checkout nem commitolt dokumentációja és a többi worker változatlan.

A hat kezdeti új `test_p18_ci.py` regresszió a hiányzó integráción 6 FAIL, majd 6 PASS; a teljes korai Python-kör 76 PASS. A TeX-fájl/mode csere és a helper artifactkötés további kontrollt kapott. A macOS Rust-kör minden ignored esetet sorosan végrehajt; a négy pontos OS/TeX-parent ID és a külön `test=false` helper, továbbá négy valódi PDF parser/text/reference/render és a teljes TeX-fájl/link-azonosság kötelező. A required aggregate, az ismeretlen skip elutasítása, sandbox, kvóták és termékassert-ek nem gyengültek. A compiler/native/runtime production-bekötése nem bővült.

`tools/texlive/prepare_ci.py --destination <fresh-private-prefix>`: a Python HTTP kliens első HTML-válaszát a rögzített SHA-512 ellenőrzés elutasította; e failed próbát megőriztük. A macOS curl-lel letöltött dátumhoz kötött installer hash-e és GPG-aláírása egyezik a korábban rögzített metaadattal; friss privát prefixen a signed dated repositoryból az infrastruktúra, a hét csomaggyökér/függőségei és a XeLaTeX formátum elkészült. Nincs rendszertelepítés vagy skip/fallback. A kezdeti helyi integrated-a a PATH régi Pythonja miatt a forrásfingerprint előtt setup-hibás; integrated-b a kézzel előre létrehozott target hiányzó CACHEDIR.TAG védelmén állt meg, Rust/runtime unrun. Nem hamisítottunk safety taget: a következő saját, nem létező targetet maga a Cargo hozza létre. Minden korábbi log/report megmaradt, nem PASS-nak átnevezve.

A friss teljes integrated és PR-head CI/review/merge tényleges eredménye a következő bejegyzésben kerül rögzítésre. Mac/Windows Server/Ubuntu CI és natív Windows11/Linux desktop, macOS14-minimum, production P18/P09/Runtime, P23 AX és teljes SEC acceptance továbbra külön scope.


### PR54 friss helyi integrált eredmény — 2026-11-02

A Cargo tényleges buildje által létrehozott saját külső targettel és a frissen, signed dated repositoryból provisionált TeX-szel `bash <own-scratch>/pr54-run-integrated.sh e` futott: `python3 -B integration/registry/verify.py --profile integrated --offline --cargo-executable <existing-rust>/cargo --timeout 600 --output .local/pr54-evidence/integrated-e.json`. Az e-kör mind a 17 required lépése PASS; stabil source SHA256 `f096768fd4a0903f6b3ee23d63ae82b7f2241038426fb120478d1a989afde5a1`. Aktuális körök: Rust workspace243 PASS/0FAIL/0ignored; coordinator80 PASS; seam3 PASS; négy pontos P18-parent és négy compiler-PDF parser/text/feloldott referencia/render PASS; tools6/IPC10/MCP1 PASS; natív85 módszerből81 PASS/4 korábban név szerint engedélyezett opt-in skip/0FAIL; schema1program/5wire-family PASS. A négy PDF két kontroll/védett renderpárja byteazonos; a két reprezentatív render vizuálisan is ellenőrzött. A TeX4121 fájljának hash/mode-ja és52 symlinkcélja változatlan. A körök átfednek, nem összeadandók. Külön root Python6 PASS; staged content guard50 fájl/0finding. A teljes tracked guard a merge előtti régi HEAD-nél új fájl hiánya miatt nem értelmezhető; a commit utáni tracked kör külön ellenőrzés.

A d-kör Rust243/0/0 eredménye megmaradt, de új PDF coverage-kapuja hibásan keverte a külön Cargo-programok rövid neveit és CoreGraphics-diagnosztikáját; ezért akkor runtime/native unrun. Két célzott regresszióval reprodukáltuk, majd a négy ID-t a tényleges `security_policy_contract` Cargo-targethez kötöttük; a friss e-kör utána teljes PASS. Az új tíz P18 CI-kontraktusteszt és a teljes80Python-kör PASS. A c-kör dangling target alias setup-hibája is megmaradt; a Cargo saját CACHEDIR.TAG-jét tényleges közvetlen build hozta létre, nem kézi pótlás vagy takarításvédelem-kikerülés.

Friss PR-HEAD távoli CI/review/merge még külön kapu. A Mac27.2 helyi eredmény nem Mac14-minimum/Windows11/Linux desktop vagy production compiler/P18/P09/P23/SEC-acceptance. A négy meglévő natív opt-in skip-lista változatlan; Rust/P18 skipengedmény nincs.


### PR54 kód-HEAD teljes távoli kapuja — 2026-11-02

A `f75ef3b7baffc4d7cf099bae8185869f0508f4e6` merge-parentjei a megőrzött `908b012` PR-head és a friss `3e3b196` main. A [41522551744 CI](https://github.com/szotya/LaTeXIDE/actions/runs/41522551744) mind a hét jobja success; a szükséges `Planning and Python contracts` GitHub Actions-kapu is success. Mac15 alatt a teljes17required integrated lépés PASS, forrásdigest azonos a helyi e-körrel (`f096768fd4a0903f6b3ee23d63ae82b7f2241038426fb120478d1a989afde5a1`): Rust243/0FAIL/0ignored, coordinator80, seam3, négy P18-parent/négyszeres PDF-kapu, tools6/IPC10/MCP1, natív81PASS+4változatlan név szerinti opt-in skip/85módszer és schema1program/5család. Ubuntu Rust150 és Windows Server Rust121 PASS/0ignored; mindkettőn coordinator80/seam3 PASS. Eltérő, átfedő platformkörök, nem összegzendők; Windows11/WinUI és Linux desktop tovább unrun.

A kért teljes CodeRabbit-review ugyanerre a `f75ef3b` commitra 2026-11-02 20:56:10 UTC-kor APPROVED, a check SUCCESS. Mind az öt korábbi beszélgetés resolved, új nyitott megállapítás nincs; friss `gh pr view 54 --json headRefOid,mergeable,mergeStateStatus,statusCheckRollup` readback MERGEABLE/CLEAN, `main` tovább `3e3b196`. A read-only report-recheck current; a commit utáni teljes tracked guard443fájl/0finding. A nyers teljes CI-log és a három platform summary saját külső evidence-gyökérben megőrzött. Sem skipallowlist, required-check/ruleset/adminbypass, sandbox-, assert- vagy kvótaváltozás nem történt.

Ez a bejegyzés a bizonyított kód-HEAD checkpointja. A záró dokumentációs HEAD saját friss CI/review-t kap; kizárólag annak sikere után végezhető a felhasználó által engedélyezett normál squash merge. A tényleges merge-commit és main-readback a [PR54](https://github.com/szotya/LaTeXIDE/pull/54) állapotában követhető; korábbi PASS-t nem nevezünk a későbbi HEAD mérésének. P18/SEC/production/native minimum/platform/P23 elfogadási határai változatlanok.


### PR54 teljes review új megállapításai és G-kör — 2026-11-02

A `d1cdca1` dokumentációs HEAD CI41523972617 mind a hét jobja sikeres volt, de a külön kért teljes32fájlos CodeRabbit-review 21:08:37 UTC-kor hat új megállapítással CHANGES_REQUESTED lett. Ez nem írja át a `f75ef3b` korábbi, saját forrására érvényes APPROVED/CI-PASS checkpointját; az új aktuális headhez új kapu kell. A reviewer PR-szintű auto-pause állapota `@coderabbitai resume` kéréssel feloldva, repo-/billing-/ágvédelmi beállítás változtatása nélkül.

1. A synthetic-secret szülő eddig csak a subprocess exit0-t kérte; libtest nulla találattal is0. Új valódi zero-match subprocess regresszió: régi feltétellel0PASS/1FAIL, javítással PASS; a szülő pontosan egy summaryt,1PASS/0FAIL/0ignored-t és sikeres exitet kér, a meglévő boundary/environment assert-ek megmaradtak.
2. A read-only-root kizárás a már meglévő descriptor/inode ancestry ellenőrzést használja mindkét irányban; lexical/canonical spelling nem az önálló overlap-szerződés. Négy saját uppercase/Unicode parent/child-alias eset ellenőrzött. A helyi Mac27.2 régi canonicalize útja ezeket már elutasította, ezért ezeket nem nevezzük reprodukált exploitnak vagy RED-nek; strukturális erősítés és valódi filesystem-karakterizáció, friss Mac15 CI külön.
3. Az azonnal egymást követő második pre-spawn file-validálás csak a tényleges test-hook callback után marad; a production út megszakítás nélküli első validálása, host lease, cancel/output/spawn-határa, a mutáló hook utáni ellenőrzés és a meglévő race/tamper/cancel tesztek megmaradtak. Nem mértünk numerikus gyorsulást.
4. Linux open flagek a már a workspace lockban szereplő `libc=0.2.191` architecture-specifikus konstansaiból jönnek. Linux-only közvetlen core dependency; a gyökér lockban egy dependency-edge, a seam külön lockjában ugyanaz az edge és a már rögzített package/checksum. Darwin flag változatlan; Linux ARM runtime nincs állítva.
5. Phase4 full-discovery mindkét raw streamje a failure/count ellenőrzések előtt `xb` módban megmarad. Két valódi Python-subprocesses szerződésteszt failed-exit/zero/duplicate és existing-log eseteken reprodukálta a bizonyítékvesztést/overwrite-ot; javítás után12P18Python PASS. Phase2/3 történeti helperforrás változatlan; új phase4 helper/receipt-forrás külön cohort.
6. A skill korábbi provisioning-tilalma egyértelműen csak a2026-11-01checkpoint, az aktuális eljárás a linkelt Required P18 CI cohort; skipallowlist és required eset eltávolítása tovább tiltott.

A teljes F-kör Rust245/0FAIL/0ignored és Python82/PDF4 PASS mellett az elavult külön seam-lockot a változatlan --locked kapun elutasította; a függő runtime/native unrun, report megőrzött. A lock szabályos offline frissítése után új G-kör: `bash <own-scratch>/pr54-run-integrated.sh g` → mind17required PASS, source `d2efeb5779fccd55ba6466ba0e9316543e3ddfc2e8ac438349218875a5789f2c` stabil. Rust245/0FAIL/0ignored; coordinator82; seam3; négy friss compiler-PDF parser/text/reference/render PASS; tools6/IPC10/MCP1; natív81PASS+4változatlan opt-in/85módszer; schema1program/5család. A körök átfednek. A signed/provisionált TeX állapota változatlan. Korábbi E/F/RED/approval/reportok append-only megmaradtak. Az új review-repair HEAD friss required CI/review és normál squash/main-readback állapota a PR54-en irányadó; nincs gate-/assert-/sandbox-/kvótalazítás, production/native/platform/P23 acceptance-bővítés.


### PR54 Windows raw-log fixture javítás — 2026-11-02

A `5c3d563` [CI41527337872](https://github.com/szotya/LaTeXIDE/actions/runs/41527337872) Mac15 és Ubuntu runtime-köre sikeres; Windows planning/shared alatt az új discovery-teszt 81PASS/1FAIL/0skip eredménnyel megállította a coordinator-kaput, így a Windows Rust-kör unrun maradt. A pontos ok: a saját Python-fixture `sys.stdout.write` LF-jeit Windows CRLF-re fordította, a teszt viszont az eredeti LF-bájtokat várta. A production driver a helyes tényleges raw CRLF-bájtokat veszteség nélkül őrizte meg. A fixture most `sys.stdout.buffer.write(...encode("utf-8"))` útvonalon ad explicit bájtokat; a duplicate-discovery próba LF és CRLF inputtal is ellenőrzi az eredeti raw byte-ok megőrzését. Nincs normalizálás, assert-/skip-/gate-lazítás vagy driver/product változás. Teljes saját Python82 PASS/0FAIL/0skip; a korábbi G Rust245/native és a failed Windows report történeti, az új fixture-HEAD saját teljes távoli CI/review-t kap.


### PR54 alias-fixture hordozhatóság, kihagyás nélkül — 2026-11-02

A `88b420f` CI41528066812 mind a hét jobja success, a binary discovery-fixture Windowson is pontosan megőrizte az LF/CRLF-t. A korábbi5c3d563 review-ja közben egy új case-sensitive-volume fixture-pánikot jelzett a generation alias-tesztben (4447953668). Nem alkalmaztuk a javasolt `continue`/silent skip megoldást. Mindkét saját storage/read-only alias-teszt a tényleges dev/inode azonosságot nézi: feloldott fizikai alias esetén kötelező a megfelelő InvalidInput/Configuration elutasítás; NotFound spelling esetén saját0700, bizonyítottan eltérő dev/inode könyvtár jön létre, amelyen kötelező pozitív capture/prepare kontroll fut. Más I/O-hiba pánik, nem skip. A kanonikus eredeti név és egy biztosan külön ASCII könyvtár minden futáson kötelező negatív/pozitív kontroll, az uppercase és NFD változat külön, fresh fixture-ön fut. Így sem a deny-, sem az allow-ág nem tűnhet el a fájlrendszer névszabályai miatt.

A két pontos Rust-teszteset aktuális saját friss fixture-rel egyenként1PASS/0FAIL/0ignored; a storage-teszt négy név-, a read-only-teszt négy név×két subtree-esetet jár. Nincs termékkód-/assert-/kapu-/skipallowlist-változás. Az actual case-sensitive APFS kötet runtime-kvalifikációja külön unrun; a saját megfigyelt volume valódi alias-elutasítása és a ténylegesen létrehozott külön könyvtár pozitív ága tesztelt. A korábbi teljes G és88CI checkpoint megmarad; az új test-only head saját teljes CI/review kapuja a PR54-en követhető.

## PolyForm Perimeter licenc és nyilvános közzététel előkészítése — 2026-11-03

A felhasználó a PolyForm Perimeter 1.0.1 melletti nyilvános repót választotta, miután tisztáztuk a contributor-szerzőség és a külön meghívással adott collaborator írási jog különbségét. A hivatalos `https://polyformproject.org/licenses/perimeter/1.0.1.txt` változatlan szövege a gyökér `LICENSE`; 4529 byte, SHA256 `5c7a5ccd847fcc285dda039e511ba013693fe979dfc5faee47f6fb59c7add337`. A `NOTICE`, `LICENSING.md`, README, CONTRIBUTING, repository-útmutató és a hordozható skill-reference az eredeti projektanyagok, külső komponensek, licencjogok és GitHub-hozzáférések határát írja le. Nincs saját licenckorlátozás hozzáírva a hivatalos szöveghez, általános újralicencelési CLA sem készült.

Az API a kezdéskor `private` repót, admin tulajdonost, két meglévő `write` collaboratort és egy függő `write` meghívást adott. Az aktív `main-protection` (26284711) bypass nélküli PR-/strict required-check-/linear-history-/force-push-/törlésvédelme változatlan; a szükséges check `Planning and Python contracts`, integration15368, kötelező approval0. Workflow-token alapjoga `read`, PR-review-approval tiltott. A közzététel ezeket nem alakítja át új látogatók írási jogává.

A helyi fő checkout dirty és elavult, ezért a friss `927ecf57dee3df48ec5f3076ed154e074156e0fe` távoli main `git archive` snapshotján készült a licencváltozás, külön Git-indexszel; nem történt checkout/stash/reset vagy idegen helyi dokumentumok átemelése. A tíz eredeti módosított/új fájl hash-e, a fő HEAD, státusz és index-diff külön helyi megőrzési snapshotot kapott. A régi dokumentációs és PDF-munka nem része e publikációnak.

Tényleges előzetes ellenőrzések:

- `git fetch --prune origin` és az aktuális GitHub branch/collaborator/invitation/ruleset/workflow-permission API-olvasások megtörténtek. A 11 valódi távoli branch mellett a helyi remote-HEAD alias adja a 12 ellenőrzött refet; tag nincs.
- Helyi `check_publication.py source`: 1314 Git-objektum, 712 egyedi blob, 13 911 157 byte és 444 eltérő fájlútvonal; a GitHub/OpenAI/AWS/Google/Slack credential-, privátkulcs-, helyi állapotútvonal- és méretmintákra 0 találat, PASS. Ez korlátos higiene, nem teljes biztonsági vagy licencjogi audit.
- Helyi `check_publication.py metadata`: 62 issue/PR-rekord, 189 issue-megjegyzés, 63 inline review-megjegyzés, 58 workflow-run, 0 release és 0 artifact; a mintákra 0 találat, PASS. A nyers API-adatok csak az ignorált `.local` alatt maradnak.
- `python3 integration/registry/verify.py --profile structure --output .local/publication-validation/report.json` az első licencdokumentációs snapshoton PASS: generated-contracts, development-plans, 82/82 Python coordinator teszt, 0 skip/hiba és dokumentációs ellenőrzés. A handoff/ledger véglegesítése után a pontos commit-jelölt új ellenőrzést kap.

A `check_publication.py logs` 58 workflow-runból 56 letölthető archívumot ellenőrzött: 594 logfájl, 7 926 340 byte, a credentialmintákra 0 találat, PASS. Két run logját a GitHub nem tette elérhetővé (404/410); ezek tartalma nem ellenőrzött. Artifact és release nincs. A végleges index-higiene, licencazonosság/linkellenőrzés, pontos PR-HEAD required CI/review, normál squash, main-CI és GitHub-public/permission readback külön záró lépések; ezen előkészítő bejegyzés nem állítja ezeket késznek. A két első, hálózatkorlátozott olvasási kísérlet sikertelen volt; a hivatalos licenc és a metaadatok engedélyezett hálózati olvasással ellenőrzöttek.

Platformkövetkezmény: ugyanaz a forráslicenc érvényes az eredeti Rust/macOS/Windows és jövőbeli Linux projektanyagokra, a külön jelölt komponensek kivételével. Termékkód, compiler, runtime, teszt- vagy CI-kapu nem változott; ez nem új natív platform-, teljes biztonsági vagy bináris kiadási minősítés. A tényleges nyilvános állapot későbbi visszaolvasása a lezáró naplóbejegyzés feladata.

## Nyilvános forrás és jogosultságok visszaellenőrzése — 2026-11-03

A [PR63](https://github.com/szotya/LaTeXIDE/pull/63) végleges headje `d5707660e1f3d87889e14e285bc5faca232d16dc`. Tíz licenc-/dokumentációs fájl változott, termékkód, teszt, workflow és jogosultság nem. A külön olvasó review a korábbi sole-collaborator feltevést javíttatta a reusable skillben; a CodeRabbit további egy Minor megjegyzése a branchvédelmi útmutató „privát marad” mondatát pontosította 2026-10-31-es történeti állapotként. Mindkettő javítva, a review-szál lezárt; a végleges head CodeRabbit-checkje `completed/success`, a GitHub merge-státusz `CLEAN` volt. A licenc továbbra byteazonos a hivatalos forrással, a 21 új relatív link és whitespace/index-higiene PASS.

Tényleges közzétételi lépések:

- [PR-HEAD CI41633745218](https://github.com/szotya/LaTeXIDE/actions/runs/41633745218): 7/7 job `success`, köztük a Mac/Ubuntu/Windows Server runtime és az állandó `Planning and Python contracts` összesítő. Utóbbi a pontos headre `success`, GitHub Actions app 15368; a CodeRabbit app 347564 checkje is ehhez a headhez kötött. A korábbi `b6c5f28` sikeres CI-je nem helyettesítette a végleges kör ellenőrzését.
- Normál squash merge `expected_head_sha=d5707660e1f3d87889e14e285bc5faca232d16dc`, adminbypass nélkül: main `3c0d032b347fd8a816dce724067487cc86aaab68`. A teljes Git-tree `4cdd22fd958c58b019c96a66dfd868527773aded`, pontosan a tesztelt jelölt fája; a main ref és a LICENSE tartalma külön API-olvasással ellenőrzött. A [main-push CI41634714704](https://github.com/szotya/LaTeXIDE/actions/runs/41634714704) a pontos merge-SHA-ra külön is 7/7 sikeres jobbal zárult; ezt `gh run view` visszaolvasás igazolta.
- `verify_publication_state.py pre-public` → PASS: még `private`, helyes main/tree/licenc, 12 branch, változatlan 3 collaborator-fiók (tulajdonos + 2 write), 1 függő write-meghívás, main ruleset/effective rules és workflow-tokenjogok.
- A felhasználó által választott közzététel végrehajtása egyszer: `gh repo edit szotya/LaTeXIDE --visibility public --accept-visibility-change-consequences` → `exit 0`.
- `verify_publication_state.py post-public` → PASS: `public`, ugyanaz a main/tree és LICENSE; collaboratorok, meghívások, `main-protection` (26284711), bypass nélküli PR-/strict required-check-/linear-history-/force-push-/törlésvédelem változatlan. Kötelező approval továbbra is 0; a nyilvánosság nem oszt upstream írási vagy merge-jogot. A workflow-token alapjoga tovább `read`, review-approval tiltott.
- `curl -q --fail --location --silent --show-error` a GitHub repo API-ra és a raw main LICENSE-re, credential/config nélkül → `exit 0`. A válasz repository-azonosító 1441089882, `private:false`, `visibility:public`; a licenc 4529 byte, SHA256 `5c7a5ccd847fcc285dda039e511ba013693fe979dfc5faee47f6fb59c7add337`, a hivatalos szöveggel byteazonos. `gh api repos/szotya/LaTeXIDE/interaction-limits` → `{}`, issue-k engedélyezettek; korábban privátként ez az endpoint 405-ös választ adott.
- `git fetch --prune origin` után a licencelt main lokálisan is beolvasott, de a fő checkout HEAD-je, indexe és tíz eredeti dirty/új fájljának hash-e tovább változatlan. Nem történt stash/reset/checkout, a korábbi helyi útmutatók/PDF-ek nem kerültek e publikációba.

A nyers API-válaszok, anonim readback, hashmegőrzési snapshotok és bounded ellenőrzések az ignorált `.local` alatt maradnak; a publikus dokumentáció redaktált összegzés. A korábbi 712 blob/56 hozzáférhető Actions-log/metadata vizsgálat korlátos higiene; két régi log nem volt elérhető. Nem teljes titokkeresés, biztonsági audit, licencjogi szakvélemény vagy bináris kiadási minősítés. A forráslicenc minden célplatform eredeti projektanyagaira ugyanúgy vonatkozik; a friss source CI nem Windows11 WinUI/Linux desktop vagy teljes Mac termékacceptance.


## Windows/Linux fejlesztői tér, tulajdon és skill — 2026-11-03

A felhasználó tényleges GitHub-előkészítést kért: Windows/Linux branchek, szükséges mappaszerkezet, pontos módosítási irányelvek és ezek vezetése a projekt skilljében. Az elfogadott Mac-munkafolyamat az irányadó, a közös Rust-mag egyetlen hiteles állapot marad. A munka nem natív portimplementáció.

A friss `dd14b4e047a5a13e5a4b2b30942895864bd809dd` origin/main alapból külön, app által kezelt `platform-onboarding` worktree és `szotya/platform-onboarding-20261103` munkabranch készült. Az eredeti fő checkout tíz helyi módosított/új fájlja, HEAD-je és indexe külön helyi hash-snapshotot kapott; checkout/stash/reset és felhasználói app-újraindítás nem történt. A GitHub connector létrehozta a `szotya/p21-windows` és `szotya/p22-linux` kezdőágat ugyanerről a főági SHA-ról. Más munkabranch vagy jogosultság nem módosult.

Új közös belépő: `docs/development/PLATFORM_DEVELOPMENT.md`, induló `PLATFORM_PARITY.md`, Windows/Linux README és célplatformi AGENTS, `apps/windows/Features/PlatformParity/`, `apps/linux/platform_probe/`, `tests/windows_native/`, `tests/linux_native/`, saját P21/P22 eredménynaplók. A könyvtárakat érdemi README őrzi Gitben, nincs üres/fiktív frontend, Cargo-projekt, mindig zöld natív teszt vagy kész providert állító manifest. A tervekben megnevezett Qualification.cpp/main.rs/qualification.ps1/test_runtime_dir.py továbbra létrehozandó, explicit unrun.

A `package-specs.json` forrásból P21 a teljes meglévő Windows natív fát, buildscriptet, natív és hordozható adaptertesztet, Windows-validációs/UI-dokumentumot birtokolja. P22 a teljes Linux-appfát, saját natív tesztfát és későbbi buildscriptet birtokolja. Megszűnt a korábbi blanket P00 WinUI- és probe-only Linux-korlát. Közös Rust/runtime/session/IPC/C ABI/MCP, root Cargo/lock/toolchain, paletták, workflow és központi dokumentáció/skill továbbra P00-integráció. A generátor opcionális branch/belépő hivatkozást olvas, a P21/P22 terve és a gépi jegyzék a tényleges kezdőágat mutatja; más csomag branchneve változatlan. A contract-v1 DTO, P21 `e`, bytearray, 308 vektor, quota és C ABI nem változott.

A root README/AGENTS/CONTRIBUTING, repository-útmutató és termékirány a friss eljárásra vezet. A projekt SKILL.md és a Windows/Linux/parallel-development reference leírja a teljes natív tulajdont, közös P00-határt, aktuális brancheket, konkrét Mac-teszt/dokumentum/base-SHA paritáskötést és a planned/unrun különbséget. A két target-reference korábbi private/kezdeti-CI megfogalmazása történeti helyett a tényleges public repóhoz és a legutóbbi teljes CI-hez igazodott.

Tényleges helyi ellenőrzések a saját előkészítési munkafában:

- Tiszta baseline: `python3 -B scripts/validate_development_packages.py` PASS; `python3 -B integration/registry/generate_contracts.py --check` PASS, 73 artifact /44 csomag /308 vektor.
- `python3 -B scripts/build_development_packages.py` és `python3 -B integration/registry/generate_contracts.py`: 47 terv-/73 szerződésartifact generálva. A friss validator 44 csomag /226 egyedi követelménygazda /0 owned-path konfliktus /253 relatív link, PASS.
- `python3 -B integration/registry/verify.py --profile structure --output .local/platform-preparation/report.json`: PASS, source `c18b8f7099dd93828b30be94fc750db659b59088ee61b480ccb659882982f48b`; 82/82 coordinator Python PASS, 0 skip/hiba. Ez a ledger véglegesítése előtti saját checkpoint, nem a későbbi commit vagy távoli CI helyettesítője. Rust/native/online/release/platform körök ebben a profilban unrun.
- `python3 -B -m unittest discover -s tests -p 'test_*.py'`: 6/6 PASS.
- Formális skill-validator első próbája `ModuleNotFoundError: yaml` környezetblokkal leállt. Hivatalos PyPI-ból PyYAML6.0.3 ideiglenes, projekten kívüli targetbe került; sem root dependency/lock, sem rendszertelepítés nem változott. `PYTHONPATH=<temporary-validation-deps> python3 -B <skill-creator>/scripts/quick_validate.py skills/latexide-platform-development`: `Skill is valid!`.
- Saját, csak olvasó hozzáadott-link/ownership ellenőrzés: 87 új vagy hozzáadott relatív link és 14 konkrét natív/common routing assertion PASS; a shared session/IPC/C header/root lock/workflow egyedüli gazdája P00. Nem teljes GitHub fájlszintű ACL vagy teljes PR-diff enforcement.
- `git diff --check`: exit0; a v1 fixture/Windows/Linux DTO/Cargo.lock diffje üres.

A read-only onboarding baseline-próba korábban hiányzó publikált branch/checkout, szűk P21/P22 tulajdon és hiányzó Mac-baseline-kötés problémáját rögzítette. Az új útmutatóval ugyanaz a hat belépési kérdés megválaszolható; a végső diff/link felülvizsgálat és a pontos PR-head távoli CI/publikáció külön záró kapu. A normál PR-integráció után a más által nem módosított kezdőágak csak fast-forwarddal vehetik át az előkészített main-t, majd remote readback és az eredeti tíz fájl/index/HEAD megőrzésének újraellenőrzése következik.

Platformhatár: a P21/P22 csomag planned, Windows11 WinUI Intel+AMD és Linuxdesktop acceptance unrun. Toolkit/disztribúció még nincs kiválasztva; nincs új compiler-, GUI-, runtime- vagy kiadási képesség. A mainvédelem, required check, tokenjogok és collaboratorok változatlanok.


Előkészítési review lezárása: a független olvasó mind a hat onboarding-kérdésre megtalálta a választ, 87 új helyi linket feloldott, és egy konkrét hibát jelzett: a dokumentált közös paletta-P00 útvonal hiányzott a gépi registryből. Javítás: `shared/ide-theme/` és a meglévő közös `crates/latexide-build/src/process.rs` P00 integrációs tulajdon, a Windows natív pinekkel együtt karbantartandó `tools/windows-nuget-lock.json` P21-tulajdon. A forrásból újragenerált tervek/jegyzék/registry és a dokumentáció egyezik; a célzott read-only visszaellenőrzés szerint a finding feloldott, új overlap vagy ellentmondás nincs. Az elfogadott runtime/ABI/fixture és required CI változatlan. A korábbi privát/nincs kiválasztott licenc mondat a közös csomagszerződésben az aktuális public/source-available állapotra pontosítva.


### PR65 első pontos-head CI és dokumentációs review-javítás

A `e8068fb25b302829742d62644f7bdbe05d440233` [PR65 CI41659387273](https://github.com/szotya/LaTeXIDE/actions/runs/41659387273) 7/7 jobja success. A required összesítő a pontos headre GitHub Actions app15368-tól success. A tényleges naplókból: Mac Rust245 /81 natív PASS+4 változatlan opt-in skip /seam3 /Python82 /tools6 /IPC10 /MCP1 /P18-PDF4; Ubuntu Rust150 /Python82 /seam3; Windows Server Rust121 /Python82 /seam3. A számok eltérő/átfedő scope-ok, nem összeadandók. Mac/Ubuntu source `81c1677217292f5d8c31f06fd2d9600607e28549b28e586f233ba35ea3670bbd` a helyi végleges structure-jelöltével egyezik, Windows saját checkout-identitása külön. Az eredeti checkout HEAD/index/status és mind a tíz fájl hash-e újra változatlan.

Az automatikus review két Minor észrevételt adott. A Microsoft hivatalos PowerShell 5.1 execution-policy/scope leírásával ellenőrizve a Windows belépő dokumentálja a Get-ExecutionPolicy és -List ellenőrzést, és csak a helyi szabályzat által engedett, ismert checkout scriptjéhez ad munkamenetnyi RemoteSigned példát. Group Policy elsőbbsége megmarad, gépi/user tartós policy-változtatás nincs; e PowerShell-parancsokat itt nem futtattuk Windows eredményként. A másolható skill repón kívüli dokumentumlinkjei publikált GitHub URL-re váltottak; a kód-/evidence-munka továbbra a megtalált checkout verziójához és repository-relative útvonalaihoz kötött. A skill belső reference-linkjei relatívak maradnak, így a teljes skillmappával másolhatók. A scanner által jelzett skillkarbantartási szöveg a felhasználó kifejezett dokumentációs kérését hajtja végre, nem futásidejű önmódosító vagy jogosultságot átíró kód. Runtime, ABI, registry-adat és required workflow a review-javításban változatlan. Az új head saját ellenőrzést kap; a korábbi siker történeti checkpoint.


## Windows/Linux fejlesztői tér közzétéve és visszaolvasva — 2026-11-03

A végleges `47010f8ac3c4729fef66516852dd1b52b08334aa` [PR65 CI41661395216](https://github.com/szotya/LaTeXIDE/actions/runs/41661395216) 7/7 jobja success; az állandó `Planning and Python contracts` check a pontos headre GitHub Actions app15368-tól sikeres. A review-javítás utáni saját structure-kör is82/82 PASS, source `a0253431f47d6e175dd236a7054cf7216ccd6470491cd370fc8fb82d489c5ecb`. Az ideiglenes könyvtárba másolt teljes skillben16 belső relatív link és6 publikált repólink mögötti helyi forrás feloldása PASS. A két eredeti Minor javítását a CodeRabbit Addressed-ként jelöli, mindkét thread resolved; külön független olvasó a két javításban maradó hibát nem talált.

A CodeRabbit következő review-ja kvótalimit miatt completed/neutral lett; az eredeti CHANGES_REQUESTED review ettől még blokkolta a main merge-et. A felhasználó kifejezetten engedélyezte az elavult botreview adminisztratív elvetését és a normál merge-et. A `PRR_kwDOVeVJWs8AAAABVwAGyQ` review `DISMISSED` állapotba került indokolt auditüzenettel. Ez nem új CodeRabbit-approval és nem ágvédelem-/CI-lazítás; fizetős review vagy billing-változtatás nem indult. A pontos head/base újraellenőrzése után a mergeStateStatus CLEAN lett.

A GitHub connector normál squash merge-et végzett `expected_head_sha=47010f8ac3c4729fef66516852dd1b52b08334aa` mellett: main `6222243b307b373b1f5e5b01ccd197eea869197d`. `git fetch origin main` után a tesztelt PR-head és a main teljes Git-tree-je azonos: `80bc7f30da4f00f6386269216d13e099aaca9f01`. A két kezdőágat előbb az eredeti `dd14b4e` headen olvastuk vissza, majd külön expected-SHA-val és `force=false` mellett mindkettő a6222243 főági alapra fast-forwardolt. Három külön remote-ref olvasás szerint main/P21/P22 ugyanaz a6222243. Más fejlesztő munkájának resetje vagy force push nem történt.

GitHub fájlreadback: a közös platformbelépő (`143ba776a56916854cb43b73fc32043bc77639f1`), projekt-skill (`7bfae6539b794d722f7962e2b09e3e81e4db4dde`), Windows README/AGENTS (`e655d513c89049f70482f345db24570ce4dc744a` / `426d79073a28e00385b9299445ca0cb76bccf06f`) és Linux README/AGENTS (`2ca0f6f4859ae060dd19d69d0d90aae3b2d9e514` / `ccfbfb3b549a2e6d22e1657a1625afb143c14a32`) blobja mind egyezik a helyi `git hash-object` eredményével. A #22/#23 issue megőrzött eredeti törzse elé belépőblokkok kerültek a branch/app/AGENTS/teszt/eredmény/skill/paritás linkekkel; state open, planned termékállapot és követelmény-checkboxok változatlanok.

Az eredeti fő checkout tíz fájljának hash-e és HEAD/index/status-a a külön megőrzési snapshothoz újra egyezett. A következő könyvelési commit kizárólag a jelenlegi handoffot, két csomageredményt, tervcheckboxokat és e záró naplót rendezi; a fejlesztői szabály és skill a PR65-ben már publikált állapotban marad. Windows11 WinUI/Intel+AMD, Linuxdesktop/GUI/XDG termékfuttatás, új toolkit vagy natív buildworkflow továbbra nem része az előkészítési eredménynek.

A merge utáni [main CI41672111643](https://github.com/szotya/LaTeXIDE/actions/runs/41672111643) a pontos6222243 commitra külön is7/7 completed/success jobbal zárult, köztük mindhárom runtime és az állandó required összesítő. A pusztán dokumentációs közzétételi zárás saját `python3 -B integration/registry/verify.py --profile structure --output .local/platform-preparation/receipt-report.json` ellenőrzése82/82 coordinator PASS/0skip/hiba; a kiválasztott forrásidentitás változatlan a0253431. A záró PR öt Markdown-fájlt módosít, nem vezet be új platform- vagy runtime-szerződést. A mostani publikált fejlesztői állapot használható; a natív Windows/Linux termékelfogadás változatlanul unrun.

## Tesztelők nyilvános GitHub issue-útmutatója és három űrlap — 2026-11-03

A felhasználó a GitHubon megtalálható, közérthető útmutatót kért hibákhoz, hiányzó funkciókhoz és feature-ötletekhez. A friss `e49939794bf9d0d5cd2312d915cbc194b0d8a4c1` main külön forrássnapshotjában készült a [közös magyar belépő](TESTING.hu.md): háromutas választótábla, hatlépéses beküldés, a tényleges mezőkhöz igazított kitöltés, három egyértelműen kitalált példa, másolható sablonok és javítás-visszaellenőrzés. A README eleje és a CONTRIBUTING ide vezet; az issue-választó [configja](../.github/ISSUE_TEMPLATE/config.yml) külön útmutató-linket ad és engedélyezve hagyja az üres issue-t.

A meglévő [hibabejelentő](../.github/ISSUE_TEMPLATE/bug.yml) három fejlesztői mezőjét hat közérthető mező váltja, közülük öt kötelező. A [Hiányzó funkció](../.github/ISSUE_TEMPLATE/missing-function.yml) hat mezőjéből négy kötelező; az elvárás forrása és melléklete opcionális. Az [Új funkcióötlet](../.github/ISSUE_TEMPLATE/feature.yml) öt mezőjéből négy kötelező. A kérés első hasznos hatóköre és egy-két megfigyelhető eredménye technikai tesztterv nélkül leírható. A SHA és belső package/audit-kód nem kötelező; a bizonytalan besorolás és ismeretlen adat jelölhető. A hiba/hiány/ötlet külön útvonal, de a végső besorolást a fejlesztők végzik. Nincs automatikus `planned` címke, határidőígéret vagy új jogosultság. A meglévő `bug` címke távoli létezését külön visszaolvastuk; a fejlesztői Csomagfeladat űrlap byteazonosan megmaradt.

Tényleges helyi ellenőrzések:

- `python3 .local/tester-github-guide-2026-11-03-1a648dns/validate_guide.py` → PASS: duplikált YAML-kulcsok kizárása, támogatott mezőtípusok és egyedi ID-k, kötelező/opcionális mezők, az útmutató és a három űrlap mezőneveinek egyezése, három közvetlen `?template=` hivatkozás, üresissue-fallback, az új repositoryhivatkozások célja és whitespace/kódblokkok ellenőrzött. A meglévő, kizárólag helyi PyYAML-helpert használja; nem telepít új függőséget és nem küld be issue-t.
- A forrássnapshot gyökeréből `python3 integration/registry/verify.py --profile structure --output ../structure-report.json` → exit 0, `passed`: generált szerződések, csomagtervek, 82/82 coordinator Python-teszt (0 hiba, 0 kihagyás) és dokumentációs kapu. Nyers logok és reportok az ignorált `.local/tester-github-guide-2026-11-03-1a648dns/` alatt maradnak.
- `gh api repos/szotya/LaTeXIDE/labels/bug --jq '{name:.name}'` → `bug` létezik. Az aktív main-protection ruleset 26284711 külön readbackje változatlanul PR-t, feloldott szálakat, szigorúan aktuális `Planning and Python contracts` checket (Actions app 15368), lineáris történetet és squash/rebase-t követel; bypasslista üres. Settingsmutáció nem történt.
- A böngészős `issues/new/choose` olvasás a GitHub bejelentkezési oldalára irányított. Bejelentkezett űrlapmegjelenítés, kitöltés, fájlcsatolás és tényleges beküldés **unrun**; nyilvános próbaissue nem készült. A helyi YAML-/linkegyezés nem élő GitHub-formpróba. A közzétételhez a pontos PR-head CI/review, normál védett merge és a nyilvános main fájljainak külön visszaolvasása tartozik.

A gyökércheckout HEADje, indexe és kilenc helyi módosított/új fájljának hash-e a helyi validátor szerint változatlan. A korábbi részletes hibajegy-/feature-útmutatók, PDF-ek és helyi feature-űrlap megőrzöttek, nem kerülnek véletlenül e változtatásba. A reusable jelentési eljárás a projekt-skill parallel-development referenciájában szerepel. Ez dokumentáció és issue-űrlap: nincs termékkód-, CI-kapu-, licenc-, hozzáférés- vagy platformeljárás-változás; nincs új Mac-, Windows- vagy Linux-runtime-eredmény.


## P01 kombinált qualifier/recovery publikálói integráció előkészítése — 2026-11-03

Konkrét `p01-cohort-qualified-v2-20261103-b9a793d3-attempt2` READY input. A receipt `fa3d69ac4ef3b74f76c9715b41af14aced8c80b0aedfb089f6cc43c7a771bffa`; 17 qualifier/403 historical/22 kiválasztott és 11983 újraellenőrzött reused evidence-fájl integritása igazolt, új termékteszt nélkül. Friss remote/base `45f5824f3c3620d6802f2779c7f348d156c6b3c1`, tree16931a3e71af398e2e79f31ae50db174543d8dc4; ruleset26284711 aktív, bypass üres/never, required Actions15368 Planning and Python contracts. Saját új managed worktree, normál szotya/branch, meglévő munkafák HEAD/indexe nem módosult.

Csak a négy qualifier-fájl és a korábbi28 P01 owned útvonal deltája került be. A közös Rust/FFI öt fájlja a friss mainen még a történeti d5ab alappal egyezett; a korábbi read-only recovery/teszt prefix megmarad. A shared handoff/ledger/skill a mainre épül, a korábbi P00/P04/P19/P09 és Windows/Linux contributor-policy bejegyzéseit megőrzi. A package-specs/owners régi kontextusát, script CRLF-reprezentációt és teljes17/403 fát nem importáljuk. Saját friss kombinált ellenőrzés és PR/CI/review/merge **unrun**; a következő bejegyzés csak tényleges eredményt rögzíthet. A régi blocked/report/source/failed/mutáns evidence megmarad.


### P01 fresh-main integrációs tesztkontraktus: BLOCKED — 2026-11-03

A saját friss structure-parancs (`python3 -B integration/registry/verify.py --profile structure --offline --output .local/p00-verification/structure.json`) exit1: generált szerződés/planning/documentation PASS, coordinator162/161PASS/1FAIL/0ERROR/0skip. A fail a main változatlan `tests/contracts/test_p18_ci.py:54` globális no-`--skip` assertionje, amely a source-pinned P01 négy külön-kohort kizárását is elutasítja. A qualifier canonical SHA32423f97a7c55f3a4e054352f12756dc784f85b387f803e3c739f3b6944a45d6 változatlan; allowed_skips nincs, P18 actual/PDF függőségek megmaradtak. Saját selected-source374 before/after SHA `8870de040bb80ee7e4ab0c1546939d7c1e9cd5c774a9694211819bd7168951b9`. Ezt nem nevezzük strict-gate PASS-nak.

Az érintett P18 contractteszt a kapott qualifier4+P01-28 scope-on kívüli új útvonal, ezért nem módosítottuk vagy kerültük meg. Külön engedélyezett szűk tesztkontraktus-integráció és utána friss kombinált validáció szükséges. Rust/C ABI/cohort build/run, commit/push/PR/CI/review/merge0/unrun; saját managed worktree és minimális31-path változat megőrzött, issue-k nem változtak. Az első intake-reader relatív MAIN-source feloldási setup-hibája 0 termékművelettel megőrzött; az actual162-es failed kör külön nyers report/log/test-ID/nonce receipttel megmarad. Történeti P00149 és P03 split148+1 /46normal+2parent/32+5 nested nem új aktuális főági futás. Végállapot BLOCKED→idle.

### P01/P18 no-skip contract szűk kompatibilitás — 2026-11-03

Új konkrét27b7c2cf continuation a meglévő candidate-re, egyetlen hozzáadott
`tests/contracts/test_p18_ci.py` útvonallal (33 felső scope). Az induló481
source byteazonos a lezárt BLOCKED receipt mapjával; régi report/history megmarad.
Friss exact main45f5824 és strict required-check/ruleset readback egyezett.
Saját célzott original-method RED1FAIL, majd a szűk tesztjavítás után4PythonPASS;
18 beágyazott skip/proof/dependency/partial-stale modellvariáns elutasított.
Az eredeti method aktív, a négy P18 identity/PDF és no-allowed-skips őr megmarad;
P01 csak a négy külön literal parent/helperID és kötelező friss proof/raw-log
artifact mellett választható le. Nem készült új termék/verifier/workflow/séma
módosítás; canonical qualifier és frozen403/17/inputok változatlanok.
A modellfixture nem Rust/Windows/Linux acceptance. Teljes friss structure,
Rust/C ABI/cohort/CI/merge még unrun; új eredmény csak tényleges futásból kerül ide.


### P01/P18 continuation actual gate: BLOCKED — 2026-11-03

A27b7c2cf test-compat javítás után full structure165/165PASS, 0skip/hiba.
Canonical qualifier4 és P18 validator változatlan. A tényleges shared kör
Cargo286normálPASS/4P01-filter után a saját logsymlink-realpath elrendezésen
elakadt; a failed kohort megmarad. Új, byte/mód szerint egyező481-fájlos
T9 source fixture valódi könyvtárain, külön target/label/roots mellett ismét
165PythonPASS és Cargo286normálPASS. A canonical qualifier ezután ugyanazon
P18artifact ROOT/TEX_RUN címkével újrafuttatja a23 normál testimage-et:284PASS
és2P18 real-TeX AlreadyExists FAIL, exit101/timeoutfalse. Ez nem full-gate PASS.
A P01 két exact-parent és32+5 nested eset nem indult; C ABI és remote kör unrun.

A source-selected374 before/after82ef6dbc96b4a26743739db60efc74980ed078cfda9d10d96897b9f295413fd2
egyezett; a forráskopi before/after byteazonos a managed checkouttal a futáskor.
A saját snapshot nem kapott másolt Git-metaadatot; tested-base45f5824 a managed
checkout nyugtájából külön származik. A TeX-provision before/after687f373f
egyezett. A normal-replay hiba további canonical qualifier/fixture-invocation
integrációt igényel; ezt a test-only continuation tiltja. Újabb termékscope
vagy futtatási kerülőút nem indult. A szűk diff/negatívok és mindkét actual
failed kör saját új continuation report/receipt alatt megőrzött, a korábbi
a67e8a99 BLOCKED report változatlan. Commit/push/PR/CI/merge0; idle.

### 2026-11-03 — P01 c8e147a9 normal-replay namespace: friss helyi kapu PASS

Ugyanazon b9a793d3-attempt2 jelölt,45f5824 managed alap. Szűk qualifier/test és
háromsoros Cargo-env observation javítás, reusable recovery-reference; P18
production validator/core/security/workflow/ci_gate/sandbox változatlan.
A schema3 proof mind23 normal-image-nek saját exclusive0700 namespace-t,
46 külön phase-rootot/23 külön labelt és source/bináris/nonce/argv/provision
kötésű0600 receiptet ad; read-only/final inventory újraellenőrzött.

Actual célzott AlreadyExists RED1ERROR→GREEN;9 namespace-method PASS. A saját
alias-path1ERROR és az első globális review_focus_r2-számolásnál FAILED teljes
kör megőrzött (abban structure173PASS/Cargo286PASS). Külön Cargo-scope RED1ERROR
után változatlan P18 target-validator + tényleges Cargo-env binding; új source-2,
friss target/roots/label. Végső structure/shared Python174PASS; Cargo286normálPASS,
46 discovery/23 normal-image286PASS/4P01-filter, exact-parent2PASS és32+5 nested,
childPASS0. Kombinált Rust288PASS; seam3PASS, P18 PDF parser/render4PASS.
Friss actual Cargo static/dynamic FFI-ből új public C helper, load-command pin;
C ABI/IPC19PASS41helper, ancestor5PASS6helper,0FAIL/0ERROR/0unrun. Saját sandbox,
9s helper-alarm/<=10s parent-wait, nincs GUI/live app vagy controller-kill.

Parancsok: unittest namespace kontrollok, `verify.py --profile structure` és
`--profile shared --offline --timeout 600`, meglévő Cargo/Rust/TeX, jobs1.
481 fájl byte/mód before/after egyenlő; selected374 SHA dced8f22; full shared
report f045ce13, schema3 proof3184c1bb. TeX before/after687f373f változatlan;
letöltés/telepítés0. Részletek és teljes SHA-k: `docs/development/results/P01.md`.
A három végső Markdown eredményfrissítés selected-source-on kívüli metadata.
Távoli main45f5824, strict required Actions15368 változatlan/bypass0;
exact-HEAD remote CI/review/protected publikálás még függő. Platform/GUI/
power-loss/client-ACK/exactly-once/production acceptance nem következik ebből.

Végső read-only: a default CLI recheck invalid_test_summary (a helyi explicit
Cargo/offline helyett default argv-t épít) megőrzött failed próba. A közvetlen
P01 validate PASS, az eredeti tényleges builderkonfigurációval teljes
`evidence.revalidate_report` current; source/artifact/log/parent/namespace
őrök változatlanok. E CLI-korlát külön marad a sikeres required helyi kaputól.

### 2026-11-03 — PR68 Windows Python raw-LF regresszió, új source-4 PASS

Az első2aaf968 PR-head Windows planning/runtime Python-kapuja failed:174tests,
120PASS/54failed_tests;2failure/73error esemény/0skip. Szintetikus CRLF került
a parent marker útvonalába és child raw headerbe; nem natív Windows eredmény.
A naplók és failed körök megőrzöttek, CI-job retry nincs. Célzott platform-
newline RED1ERROR, részleges LF-fix child-header1ERROR és failed source-3
structure (Rust unrun), majd teljes fixture-only UTF-8/LF GREEN1PASS. Production
parser/qualifier/core/security/CI/sandbox nem módosult e follow-upban.
Új source-4/target/roots/label:175PythonPASS,286normal+2exact-parent=288RustPASS,
külön32+5nested, childPASS0, seam3/P18PDF4PASS. Új source-bound C ABI19+ancestor5
PASS47helper; selected a3dd3b06, shared cc552235, proof578af469; teljes hash-k
és parancsok a P01 eredménynaplóban. Remote javított HEAD CI/review/merge függő.

### 2026-11-03 — AKTUÁLIS c8e147a9 zárás: PR68 BLOCKED → idle

Kiválasztott állapot: nem a történeti local PASS, hanem bf4ebcc current HEAD
required Actions15368 aggregate FAIL (run41728576237). Ubuntu planning/runtime
SUCCESS; Windows156/175PASS19ERROR; Mac121/175PASS54failed_tests,
2FAIL/73ERROR esemény. További raw-rewriter CRLF/negatív-symlink portability,
Mac lexical/canonical system-alias és anchor-walk hibák nyitottak. CodeRabbit
2aaf968 review CHANGES_REQUESTED,9unresolved (6Major2Minor1Trivial), bf4ebcc
új automatikus review még in_progress. A runtime/FFI move/identity/full-state/
foreign-entry/setup-failure jelzések source-level olvasva, új product-runtime
reprodukció nélkül; current namespace-only scope core/runtime írást tilt.
Main45f5824 változatlan,2normálcommit/push32útvonal,PR68nyitva; merge/bypass/
ruleset/admin/job-rerun0. További qualifier/Python portability és runtime/FFI
policy-review scope kell ugyanehhez a jelölthöz; nincs önálló új candidate.
A local source-4 PASS és minden historical failed/unrun megmarad. Záró három
Markdown helyi metadata, bf4ebcc-tree-n kívül; a selected source a3dd3b06 marad.

### 2026-11-04 — PR68 d4198f2b scoped CI/public-recheck fix, friss helyi PASS

Azonos b9a793d3-attempt2 candidate, bf4ebcc head /45f5824 main. Fixed-commit
481-source input receipt25781086, byte/mode/Git-blob ellenőrzött, NOT_READY.
Friss primary snapshot18unresolved/10Major; required Actions15368FAIL,
CodeRabbit check success mellett CHANGES_REQUESTED. A korábbi bf2c9fe0 report
BLOCKED marad, egyetlen régi evidence sem változott visszamenőleg.

A hat scoped review-fix: explicit lexical/canonical owner/P18 root; CRLF
marker/child header; inert Windows symlink native path-role; observed-pin inert
Darwin plan fixture; caller-selected offline/custom-Cargo public CLI recheck +
actual Rust tool binding; deklarált330/60s parent összdeadline, gyermek/case és
normal/discovery10s marad. A test_integrated_verification.py közvetlen fixture
emberi válasszal és koordinátori path-helyesbítéssel engedélyezett. Core/Runtime/
Workspace/recovery/FFI/P18-validator/security/wire/gate/workflow változatlan.

Célzott RED/raw/setup-failure megőrzött; végső scoped 5 PASS + public 1 PASS,
P01 Python-model tesztek 96 PASS; Darwin planning mode-boundary 2 ERROR → 2 PASS,
teljes companion 20 PASS, evidence 13 PASS. Ezek Python-model eredmények,
nem natív provider-runtime vagy production minősítések.
Friss saját T9 source/target/tmp, offline meglévő tools, jobs1:
structure/shared Python182PASS; normal286 +exact-parent2=framework288PASS,
külön32+5nested, childPASS0, seam3/P18PDF4PASS. Public --recheck-report az
azonos offline/custom-Cargo opciókkal current/exit0, nincs execution/rewrite.
Selected a1a85336; shared640e6345, proof81cf4d1d; teljes SHA-k és parancsok a
P01 resultban. TeX687f373f unchanged; letöltés/telepítés0. Végső három Markdown
metadata-only változás. Következő: ugyanazon PR CI-fix push és remote readback;
nyitott Runtime/Major thread/P00 READY hiány mellett nincs merge.

A d419 első scoped head eee2c35 (run41824287631) Windows/Ubuntu planning és
runtime kapui SUCCESS; Mac181/182PASS1FAIL, aggregateFAIL. Late-mutation unit
hook lexical/canonical source-path eltérés miatt nem aktiválódott; a failed
joblog és head-snapshot megőrzött. RED1FAIL→GREEN1PASS alias-owner regresszió,
fixture-only hook összehasonlítás; production guard változatlan. Új source-2/
target/roots/label:183PythonPASS,288RustframeworkPASS (286normal+2parent),
külön32+5nested/childPASS0, seam3/P18PDF4PASS, public recheck current/exit0/
report unchanged. Selected6b96ab6c, shared5a4f6972, proof7a4d4e0a; teljes SHA-k
és actual parancsok a P01 resultban. Root unittest6PASS, content481PASS.
Nincs CI-job rerun, nincs core/P00-import; ugyanazon PR következő fix headje
következik, Runtime/Major/P00 READY blokk továbbra megmarad.

A publikált fbff72b5 kód-head (run 41825437758), majd a handoff-only 91d7b582
head (run 41827837836) Actions CI-je 7/7 SUCCESS, required aggregate app 15368.
A hat CI-fix, a late-hook és négy saját doc-megjegyzés bizonyítékos PR-választ
kapott, 11/20 thread resolved; 9 nyitott Runtime/recovery/Workspace/FFI szál
maradt (5 Major / 3 Minor / 1 Trivial), nincs új approval vagy P00 READY.
A két új, nem inline Minor doc-pontosításban a rögzített meglévő Cargo-path
explicit változódefiníciót kapott, a 96-os ledger-count Python-model határa
helyben is kiírt. Shell-szintaxis/tool-path read-only ellenőrzött; nem futott
új build/mérés. Két saját 481-fájlos source-copy + 481 frozen input és 50
artifact/log hash recheck PASS; selected 6b96ab6c, régi c8 report/TeX unchanged.
Az új metadata-only commit saját exact-HEAD CI-je külön kapu, a végső receipt
a d4198f2b continuation reportjában. Összállapot BLOCKED / next idle, merge nincs.


### 2026-11-04 – PR68 c17c249f: maradék test/doc review szűk részscope

Kezdeti cutoff, a külön pin-companion engedély előtt:

Friss 430f58e input 481 fájl, P00 closed input 482 + capsule 3517 fájl hash/mode verified; külön receipt SHA-k a P01 resultban. A RUNTIME.md négy spacing javítása whitespace-only, régi counts/status/hash változatlan. Két testhelper-javítás privát jelöltben: default evidence retention/static OnceLock nem cleanup, és TMPDIR unset std::env::temp_dir fallback. Ezek 12d99f12/31208 byte identitását a változatlan canonical SOURCE_PINS elutasítja; pin-frissítés e scope-on kívül, ezért a helper nincs a publisher diffben és a két finding not_fixed/blocked marad.

Egy std-only derived harness build linkelt (dep-info + actual linker argv), de a kötelező sandboxos discovery SIGABRT -6, 257 ms, 0 selected; mind a négy tervezett control unrun. Nincs baseline RED/PASS, Core/Runtime/Session/crash-matrix vagy új platform acceptance; nincs sandbox-fallback/replay. Saját raw/binary/forrás/nonce és a preflight EPERM/schema-read hiba megőrzött. P00 F05 négy path before-blobja egyező, saját-copy dry-run exit 0, 481 source változatlan; productpatch nem alkalmazott, producer same-agent evidence nem P03/READY. F01–F04 és F05/Runtime Major, valamint Workspace-localization termékscope továbbra nyitott.

Csak a RUNTIME spacing és saját evidence docs/skill publikálható; új exact-HEAD CI/review/base külön kapu. Aktuális parancsok, hash-kötések és final receipt a P01 resultban/saját c17c249f reportban. Issue/meta/worker/head/main/index/idegenforrás nem írva, merge NOTATTEMPTED. Teljes publication blocked, a lezárt részscope findings_final, next idle.


C17 pin-companion folytatás: explicit kiegészítés után csak a durable_tests.rs SOURCE_PINS sor három értéke frissült 12d99f12/31208/420-ra, a másik két pin és minden sentinel/parent/child/budget/guard logika byte/AST szerint változatlan. Külön pin-red-source: 1 Python teszt / 1 FAIL; pin-green-source: ugyanaz az 1 teszt PASS, négy final/wrong/missing/stale fixture-variánssal. A permission modell kizárólag a privát unit-fixture-ra hat, production catalog nincs mockolva. A publisherbe most a két helper-javítás, spacing, pin és közvetlen regresszió együtt importált, friss source-admission sikeres. Az első sandboxos discovery -6/0 eset és a négy unrun kontroll megmarad; nincs új Rust/Cargo/full-suite replay vagy native/runtime elfogadási állítás. P00 patch továbbra not_applied/P03+READY hiányos; új exact-HEAD CI/review külön, merge NOTATTEMPTED, next idle.

### 2026-11-04 – PR68 reviewed F05 READY integráció

A 6ba13ed9 packet 482 source / 5787 evidence file hash/size/mode ellenőrzött;
kizárólag négy reviewed F05-path a friss 56cdbe1 publisherre.
Identical saved physical byte + same project scope + repeated nofollow identity:
explicit OpenDocument tartós rebind, dirty/revision/origin/undo megmarad.
Három engedélyezett Save-hiba magyar, codes/Reply/Save-authority változatlan.
F01–F04 not_fixed; nincs full issue READY vagy merge-approval.

A 23 eredeti assert megmaradt; CI-fixture exkluzív r01–r26 root/joinolt 9 s watchdog/
bounded tesztlog. Külön F05 source-pin és verify.py pre-Cargo/normal namespace:
source/run/tool/binary/argv/nonce, 26 pontos nem ignored ID, saját literal
negatív link és late inventory rebind kötelező. Legacy3 pins/négy kizárás/
330–60 s parent/10 s normal-discovery budget változatlan, c17 helper 12d99f12 megőrzött.
A verify.py companion szükséges: enélkül a kötelező root/nonce nem jutna a Cargóhoz.

Saját source-red/green/target/cache/log, existing Rust 1.99.1/offline/locked/jobs1.
190 Python-model PASS; végső pin 6 célzott PASS. Sandbox deny+own write PASS.
Cargo test --lib --no-run exit0 RED 19.605 s/GREEN 24.552 s, compiler/dep-info/link/binary
rögzített. Lokalizáció RED 1 FAIL  →  GREEN 1 PASS; összes16exactPASS; átfedő
normalFFI 28 PASS / 0 ignored3.877 s, 26 F05 marker/2 link/cold rebind PASS.
cargo build --lib nem teszt .a/.dylib/.rlib exit0/2.264 s.
Nem Session/Ccaller/IPC/GUI/Windows/Linux/production acceptance.
Producer104/P03 118 külön történeti kohort; c17SIGABRT0 case4unrun változatlan.
Előkészítési AssertionError/API-ERROR/script-szintaxis/EPERM raw megmarad.
Tényleges parancsok és hash-k a P01 resultban és a saját next-6ba13ed9-3c65a981 gyökérben.
Új exact-HEAD CI/review/base/main külön kapu; négy valid Major mellett nincs merge,
végén idle.

PR68 F05 első remote cutoff: c219e02/run41881209133, required aggregate FAIL.
Mac 190 Python PASS / 312 raw Rust PASS, 28FFIPASS, de0PR68_CASEmarker: az első Cargo-argv
--nocapture nélkül elnyelte a successful outputot. Strict F05guard FAIL; normal/
exact-parent és függő provider-lépések unrun. Failed raw változatlan.
Saját source-ci2: közvetlen planassertRED1 FAIL → GREEN 1 PASS; egy --nocapture flag
a P01 Mac Cargo-fázisban, teljes190 Python PASS 23.602 s. Rust/product/F05pin/legacy
guard/ignore/skip/budget változatlan. Új headhez új CI, nincs job-rerun vagy
helyi Rust/helper-replay; F01–F04 tovább merge-blocker.

F05 d9f0302/run41882922235: requiredFAIL, Mac 190 Python/312 raw Rust PASS,26 marker.
A régi CLI reason nélkül nem mutatja a qualifier okát; normal/parent részfázis
állapot ismeretlen a bounded logban. Következő CLI kiírja a meglévő reason mezőt.
Független scope-regresszió: schema2 source_root/cwd határ az új F05-hookokban,
RED 1 FAIL → GREEN 1 PASS; kizárólag régi build-only suite kihagyja az új combined-F05
discovery/normal elvárást, saját összes régi őre és a combined26guard megmarad.
Teljes191 Python PASS 23.994 s; nincs Rust/parent/helper replay vagy budget/skip/pin módosítás.

F05 CI3/989a89e/run41884760110:191 Python/312 raw Rust PASS,26 marker, qualifierFAIL
pontos P18 outcome-shape reasonnel. Initial --nocapture interleavelte a P18
marker/status sort. Új initial --show-output, P18 és normal/parent változatlan.
Két új F05 Cargo-read a meglévő kanonikus16 MiB; default/normal 1 MiB változatlan.
Nem üres F05-pines teljes inert kvalifikációs/verifier modell:
RED 2 FAIL 1 ERROR → GREEN 3 PASS, teljes193 Python PASS 24.888 s. Nem actualRust/child/Runtime.
P01 current pointer frissült. Silent-skip Minor4471356078 a hard26 case/no-skip
szerződés miatt nem alkalmazott; commit-wide projectscope Minor4471356092
új reviewed P00 scope, not_fixed. F01–F04 open; új exact-HEAD CI külön.

F05 CI4/3189530/run41886989079: Mac 191 / 193 Python PASS 1 FAIL 1 ERROR, Rust unrun.
Új F05-model lexical/canonical binary string eltérés system alias fölött,
változatlan exclusionguard helyesFAIL. Saját parent-alias RED 1 FAIL 1 ERROR → GREEN 2 PASS,
egyetlen model-only canonical összehasonlítás; teljes193 Python PASS 28.145 s.
Mindkét teljes F05-model most mindig valódi alias alatt. Production verifier/
Rust/P18/pin/guard/deadline változatlan. Failed raw megőrzött, új head sajátCI,
nem job-rerun. CodeRabbit auto-pause után ugyanazonPR resume, settings/bypass nincs.

F05 CI5 / 78db31f / run41888175214: Mac és Linux 192 / 193 Python PASS + 1 FAIL,
Windows 190 PASS + 1 FAIL + 2 ERROR; Rust runtime-lépések unrun.
Fixture-env kontextus túl korai visszaállítás + inert permission-modell lexical
owner alias hiba. Saját örökölt-P18/alias/777-mode RED 1 FAIL + 1 ERROR  →
GREEN 2 PASS; teljes 194 Python PASS, 27.390 s.
Csak fixture: LIFO test-lifetime env és canonical mode-owner; symlink nem mockolt.
Production verifier / Rust / P18 / pin / quota / deadline változatlan.
Saját F05 docs count/status spacing whitespace-only, értékazonosság ellenőrzött.
Failed raw megmarad; új head saját CI, nincs job-rerun vagy merge.

F05 CI6 / 433a459 / run41889957078: Mac 194 Python és 312 raw Rust PASS,
qualifier FAIL: P01 evidence quota. Raw szám nem qualified framework/parent.
1068-row inert F05-fixture RED 1 FAIL a változatlan 1 MiB proof-kapun.
Külön exkluzív 0600/nlink1, fixed-path/hash-bound fázis-inventory manifest:
teljes jegyzék cold rederived, late manifest is rejected, quota nem emelkedik.
Model proof 2053717 → 146130 byte; külön manifest 462700 byte / 1068 sor.
11 egyedi F05-model PASS + külön átfedő quota megfigyelés; teljes 195 Python PASS,
33.953 s. Rust / P18 / pin / skip / ignore / deadline változatlan.
Nincs régi Runtime/helper/parent replay; új head saját CI, Majorok mellett nincs merge.


F05 CI7 / fa4e5bc / run41892594317: 7 / 7 Actions SUCCESS, required aggregate
SUCCESS; Mac 17 required passed, 195 Python PASS, 312 normal + 2 exact-parent =
314 framework PASS / 0 FAIL / 0 ignored / 4 normal filtered. Külön nested
32 + 5, child PASS 0. Seam 3 / P18 PDF 4 / tool 6 / synthetic IPC 10 / MCP 1 /
wire 1 PASS; native 81 PASS / 4 változatlan opt-in SKIP / 85 módszer.
CodeRabbit check SUCCESS, formal review CHANGES_REQUESTED nem approval.
F05 resolved, F01–F04 és a két külön Minor not_fixed/open; merge nincs.
Az új Minor 4472064573 szerinti lokalizációs ledger-token GREEN 1 PASS-ra
javított, a mért 16 exact / átfedő 28 FFI eredmény változatlan.
Csak handoff/P01/ledger metadata-delta, saját diff/source/CI receipt külön;
nincs új helyi Rust/helper/parent futás, P18/pin/guard/quota/deadline változás.
Windows/Linux natív, live app/model, TeX Live runtime, release-perf és
accessibility tovább unrun; hosted synthetic eredmény nem production acceptance.
Korábbi failed raw, c17 SIGABRT / 0 case / 4 unrun megőrzött, végén idle.


### 2026-11-06 – PR68 mind a hat review finding javítása

Új közvetlen user authorization: F01–F04 és két Minor javítása, szükséges tesztek,
CI/review, majd kizárólag minden kapu sikerénél protected merge.
Path-független, store-on kívüli privát projekt-lineage; edit/undo/redo előtt és
publikáláskor project/store/writer-lock inode guard. Unknown entry/cohort retained,
bounded nofollow quota. Directory/lock setup failure explicit in-memory státusz,
selected corruption soha nem fallback. Incremental text/history + sealed high-water
receipt, egy tartós file barrier az edit ACK előtt; checkpoint Save/compactionnél.
Bare F05 Cargo mindhárom env hiányánál valódi saját fixture-t futtat, nincs skip.

Új 6-case RED → GREEN, missing-log RED → LXPTR002 required-log guard;
bővített 10 Runtime PASS; átfedő teljes FFI 38 PASS / 26 F05 / 0 ignored / 0 filtered.
Python 195 PASS. A retention unit most bounded 1..2 checkpointot és mind a 40 undót
ellenőrzi, egy legacy source-pin frissült, sentinel/parent/deadline változatlan.
F05 closure 7 source pin, mind a 26 ID tovább mandatory. Bare workspace P18 env
hiányában failed; hivatalos wrapper-verifier P18 OS EPERM miatt 37 FAIL, függő
lépések unrun. Native baseline wrapper 1 FAIL / 0 timing EPERM. Raw megmarad;
külön hostengedélyes own-fixture attempt és friss remote CI/review folyamatban.
Nincs telepítés, régi c17 replay, idegen PID vagy worker/frozen/main checkout írás.
Részletes implementáció/actual command/result: P01 result és RUNTIME.md.

Az önreview után az incremental high-water külön, atomikusan cserélt privát
receipt lett: POSIX data/receipt/directory ordering, egy végső médiaflush.
Új integritás és előkészítési hiba kontrollok: teljes FFI 40 PASS / 12 follow-up /
26 F05 / 0 ignored / 0 filtered, 5.61 s. A korábbi host-verifier 322 raw PASS után
fresh-artifact hiány miatt failed, ezért végső friss source/target futás külön.
A baseline native ABI mérés p50 32.039 ms (1 KiB) / 61.039 ms (1 MiB), 40-40 minta;
prototípus/current-final külön kötött, nem GUI vagy release-performance acceptance.

Végső local shared PASS: 195 Python / 326 framework Rust (324 normal + 2 parent),
0 fail/ignored, 4 normal filtered; 32+5 nested külön, child PASS0, seam3/P18PDF4 PASS.
Végső native ABI p50 3.724 / 4.568 ms (1KiB/1MiB), baseline32.039/61.039ms,
40-40 minta; restore/dirty/undo/disk assertions PASS. GUI/release perf tovább unrun.
Új PR-HEAD required CI és review következik; merge csak minden kapu után.


PR68 friss review, 2026-11-06: az 1e484cd HEAD Actions 7/7 SUCCESS (Mac: 195 Python, 326 framework Rust, külön 37 nested; native82 PASS/4 opt-in SKIP), de három új Major megmaradt. Új reprodukció: 15 follow-up tesztből 13 PASS/2 FAIL (Save-finalizálás utáni reopen `edit text range/quota`, 48 idegen entry `recovery_quota`). Javítás: minden sikertelen full commit eldobja a cached logot; a kvóta a fixed owned current/previous/preparing artifactokra számol, az idegen/unreadable unselected könyvtárakat nem járja; az owned 256 MiB/32 entry korlát megmarad, sparse retained-data negatív kontrollal. Az incremental receipt rename elé explicit Darwin F_BARRIERFSYNC került, unsupported esetben kötelező sikeres F_FULLFSYNC fallback, egyéb I/O hiba elutasítva, a végső explicit full flush megmarad. Teljes FFI 43 PASS/0 FAIL/0 ignored/0 filtered, 6.74 s futás; 15 follow-up és 26 F05 átfedő részhalmaz. Új unit kontroll valódi fájlon barrier/full-flush fallbacket és propagált I/O hibát ellenőriz; teljes shared/native eredménye külön következik. A korábbi POSIX-only sorrendezési állítás és az 1e484cd natív timing történeti, nem az új barrieres kód minősítése.


A három új Major javításának friss teljes shared kapuja PASS: 195 Python, 328 normal + 2 exact parent = 330 Rust framework; külön 32+5 nested subcase, 0 child PASS, 4 normal filtered. Seam3/P18PDF4 PASS, source `ea82df9f429e9b9cfaf06b14794d2a766a78aaa8bb72af787c0766f8fc832a24`, proof `e4f9232079d8d77d6c6da25e53b0db0e462aa887881c43269ff75a2253ffd85b`. Saját `verify-source-barrier`/üres target és változatlan belső sandbox/installed offline toolchain; nem a korábbi target replay-e. A külön valós barrier/full-flush syscall-fallback kontroll 1 PASS. Új archive `75f4e63c155e7944b13cae58398c50d37cb04661b10f59b8dda350ed301f88ae` mellett NativeRuntime/C ABI/runtime-lock 40-40 minta: 1KiB p50/p95/max 4.019/5.035/5.087 ms; 1MiB 5.681/6.056/6.122 ms. Restore/dirty/undo és változatlan disk PASS. Ez nem csomagolt UI-event vagy release qualification. Az F02 reviewer elismerte az incremental synchronous javítást, de a csomagolt app saját szerkesztőútjának mérése és egyeztetett target még hiányzik; a korábbi explicit GUI/NSApp.run tilalom megmarad. Csak saját instrumentált bundle előkészítése folyik, launch eddig0; ehhez külön szűk emberi döntés szükséges. Az új kódhead exact CI/review/merge kapuja tovább függő.


75bd651 exact-HEAD Actions 42280320570: 7/7 SUCCESS, required aggregate15368 SUCCESS; Mac integrated195Python/330frameworkRust/37nested/seam3/P18PDF4/native82PASS+4unchangedopt-inSKIP. A friss CodeRabbit review1 új ABI-findinget adott (4496766162): a Darwin libc fcntl default ága variadic intet olvas a két sync parancsnál is. Az explicit `0_i32` argumentum javítja az UB-t, a barrier/fallback/final-flush szemantika változatlan. Az Apple xnu fcntl-base.c forrásában ellenőrzött; az eddig sikeres tesztek nem bizonyították az UB hiányát. Új barrier-I/O kontroll1 PASS, teljes FFI43 PASS/0failure/0ignored/0filtered (5.04s); F05 pin csak az érintett delta-source sha/bytes/mode értékén frissült. A friss ABI-helyes natív archive/mérés és saját signature-verified bundle külön kötést kap; az új kódhead CI/review-je még külön kapu. A csomagolt UI-méréshez kért korábbi GUI-tilalom alóli szűk kivétel még függő, launch0; merge nem történt.

Az ABI-helyes natív archive `5b4417cbf11ed36f7c23275107d1d1260868e83a0592fc25d109ef6bc455a4db` új mérésén 1KiB p50/p95/max 3.978/4.594/5.050 ms; 1MiB 5.010/5.728/6.232 ms, 40-40 minta. Restore/undo/dirty/disk változatlanság PASS. A csomagolt alkalmazás mérésének ettől külön GUI-kapuja megmarad.


PR68 saját csomagolt UI-kör – 2026-11-06: a felhasználó külön engedélyezte a saját NSApp/ablak/helyi insertText mérést (40–40 minta, eredeti p95≤16,7ms), szükséges javítás/újramérés mellett; globális input/TCC/modell/élő userapp nincs. Az eredeti egysoros workload p95 18,235/783,306ms, FAIL. Saját PID2s profil: teljes sorindex-újraépítés és TextKit glyph/paragraph-layout költség. A sorindex cache most validált UTF-16 edit alapján frissül, azonos hossz/újsor nélküli edit nem szkennel dokumentumot. Viewport coloring/ruler nem kér total glyph countot; a kijelölés/coloring invalidálás nem kényszerít rekurzív layoutot. A 2 új pure-cache API-teszt hiányzó API compile-RED után PASS; valódi emoji/newline/native undo/redo kontroll is van. A noncontiguous kísérlet teljes89method futásában84PASS/4SKIP/1FAILmethod(2viewport-assertion), ezért kikerült; a változatlan viewport-tesztekkel új teljes89method85PASS/4SKIP/0failure. Külön korlátozott6mintás soft-wrap és memory-only baseline kísérlet csak saját példányon, nem productváltozás/acceptance. Memory-only1MiB egysor p95~608ms; baselinefactory egy privát callban tér el, különarchive/hash, nincs recovery/undo qualification.

A végső viewportot megőrző app ugyanazon92b041c6 executable-hash-sel mért40–40mintán egysor p95 45,666/510,243ms, 80oszlopos LF-sorokon33,783/30,497ms. Recovery enabled, tényleges runtime-drop/reopen, dirty/revision, recovered undo és változatlan disk minden durable körben PASS. Eredeti16,7ms cél FAIL; a normál sorokra50ms javaslat számszerűen teljesül, de külön emberi kritériumdöntésre vár, nem csendes gate-lazítás. A végső fullnative suite külön ABI p95 6,995/8,095ms, nem UI/hardveres frame qualification. Teljes minták/fixture/source/app/archive/argv/PID/nyers failed kísérletek saját pr68-review6-20261106 receiptben; a rendszerlemez átmeneti telítődése miatt saját metadata/log/controller másolat új T9 publisher könyvtárban, régi adatok/tárak nem takarítva. Részletes, platformonként külön tartott határ: docs/recovery-latency-review.md és UI-skill-reference. Rust/CABI/CI guard/pinek/26F05/Cargo.lock változatlanok a16db0f1 óta.

A natív UI-jelölt friss structure kapuja195Python/generated/planning/documentation PASS (source78f46844), teljes natív89method85PASS/4név szerint változatlan opt-inSKIP/0failure; a korábbi failed viewport-kör nem kerül PASS-ként újracímkézésre. A végső app összes Rust/Swift inputja az aktuális jelölttel byteazonos, a későbbi eltérés csak a tényleges eredményt rögzítő Markdown. Új saját exact-HEAD CI/review következik; F02 kritériumdöntésig nyitott, merge nincs.


PR68 a625f3b / run42287641480: Windows/Linux kapuk SUCCESS; Mac195Python/330frameworkRust/37nested/seam3/P18PDF4/IPC10/MCP1 PASS, de native-build ERROR az új SourceLineMapTests összetett filter-kifejezésének régebbi Swift type-check limitje miatt; native-controls UNRUN. Explicit UInt16/Int lépések ugyanazokat a scalar-boundary eseteket és mindhárom eredeti methodot megőrzik. Új review4497251981/4497251994: composition-ruler és CRLF cache/editor drift. Valós saját marked/insertText RED5method:3PASS/2FAIL,9assertion. Javítás után öt method PASS, majd teljes91method87PASS/4változatlan opt-inSKIP/0failure,14.39s; core megmarad kompozíció alatt, end egyetlen undo, literal UTF-16/caret/next-edit/disk kontrollok PASS. Ruler a transient marked textből kér geometriai mapet; accepted edit/composition után a coordinator a normalizált store.texthez igazítja a view-t és caret-et, normalizált replacementből frissíti az indexet. Rust/CABI/pin/guard/Cargo.lock változatlan.

Új84352204 executable-hash:40–40 saját minta, normál80oszlopos LF p95 33,874/37,136ms; egysor32,896/519,369ms. Recovery enabled, runtime-drop/reopen, dirty/revision, recovered undo és változatlan disk PASS. Eredeti16,7ms FAIL marad, javasolt normál50ms kritérium explicit emberi döntésre vár. A korábbi bináris/mérések és a private memory/soft-wrap kontrollok változatlanok; nem átminősített eredmények. Új exact-HEAD CI/review a következő kapu.


A CRLF-korrekció végső gyors útja csak a replacement UTF-16 hosszváltozását ellenőrzi; normál billentyűnél nincs teljes dokumentum-összehasonlítás. Az öt új/eredeti line-map method és a teljes91method87PASS/4változatlanSKIP/0failure ismét PASS (20,42s); a külön ABI-p95 7,038/7,036ms, leíró mérés. Ugyanazon3adcfae6 apphash-en40–40 mintás normál LF p95 31,702/30,187ms; egysor33,901/509,957ms. Reopen/dirty/revision/undo/disk kontrollok PASS, eredeti16,7ms cél FAIL, normál50ms kritériumdöntés még függő. Minden korábbi mérés megmarad.


A transient index státuszsori fogyasztóján ugyanebben a marked-text esetben külön RED1method/1assertion reprodukálta a 4-es oszlopot a helyes3 helyett. A ruler és caret közös display-geometriával javult, core tovább változatlan marad kompozíció alatt. A teljes91method87PASS/4változatlanSKIP/0failure,19,176s; külön ABI p95 7,130/10,759ms, leíró adat. Legújabb9aefca1b apphash40–40 mintán normál LF p95 34,216/32,177ms, egysor32,856/513,615ms. Mindkét workloadon recovery/reopen/dirty/revision/undo/disk kontrollok PASS; eredeti16,7ms tovább FAIL, normál50ms elfogadás tovább emberi döntésre vár. A korábbi hash-ek/körök megmaradnak, nem változnak új eredménnyé.


## PR68 szigorú natív UI-kapu — 2026-11-07

**PR68 szigorú UI-kapu – 2026-11-07:** az eredeti p95 ≤16,7 ms feltétel mind a négy saját csomagolt esetben PASS, ugyanazon `ba15ffbb` binárissal, 40–40 mintán. Egysoros 1 KiB/1 MiB: 13,491/16,109 ms; 80 oszlopos LF: 14,129/15,832 ms. Tényleges képfrissítés, szó szerinti core/editor-egyezés, recovery/reopen/revízió/dirty/undo és változatlan disk PASS. Az 50 ms-os javaslat elutasított; a régi ~608 ms nem megváltoztathatatlan AppKit-korlát. Teljes helyi natív: 133 method =129 PASS /4 változatlan opt-in SKIP /0 failure. Friss helyi integrált17 PASS (Python195/Rust331/native129 PASS+4 SKIP), exact-head hosted CI/review és protected merge még függő; a régi `ef22b231` zöld CI nem minősíti ezt a kódot. [Mérés, hash-ek, minden failed kísérlet és határ](recovery-latency-review.md), [terv](superpowers/plans/2026-11-06-pr68-native-latency.md).

**Megvalósított folytatás:** korlátos, egysoros ASCII-fragmentek és szigorúan tanúsított glyph-geometria; Unicode/attribútum/IME fallback; szó szerinti UTF-16 guardok; rajzolási színezés; field-specific Observation és revíziótól független tab-metadata; valódi hosting lifecycle/viewport tesztek; szinkron, ablakprofilú BGRA viewport-rajz, teljes backing-pixel damage és megismételt caret-redraw elhagyása. A recovery encoder változatlan byte-okat kiadó blokk-összehasonlítást kapott, új archive `1abc94f4`; csak ennek F05 source SHA/size kötése frissült, a másik hat pin/mode/nonce/receipt/flush/ACK guard és a C ABI/lock/profile változatlan. A friss teljes F05-kohort integráltan PASS:329 normal+2 exact parent=331 framework Rust, külön37 nested,0 child PASS/4 normal filtered. Az offline default327 PASS/6 ignored korábbi részhalmaz; nem ehhez hozzáadandó. Globális input/TCC/modell/élő userapp nincs.

A teljes natív kör a végső termékforráson 17,682 s alatt futott. A 39. csomagolt jelölt négy p95-e teljesítette az eredeti határt; a nyers maximumok és az összes korábbi failed kísérlet külön megmaradnak. A friss integrált ellenőrzés, új commit/push, exact-head CI/review és elvárt-heades protected squash merge következik. A c17 befagyasztott futás nincs újraindítva; Windows/Linux/hardveres power-loss/online model/release acceptance nincs állítva.


Friss helyi integrált minősítés — 2026-11-07:17/17 required lépés PASS, Python195/Rust331 (329 normal+2 exact parent; külön37 nested;0 child PASS;4 filtered)/native133 (129 PASS+4 változatlan named opt-in SKIP), seam3/P18PDF4/tools6/IPC10/MCP1/schema1. Új saját source/target/fixture és kötelező runtime-clean, source `a6685a87d71f1ec1ee8930a76a578fbff16aeae79d8d4fd966d5acf8a883af36`, parentproof `69451071f8b51debb7051b41edd7221a68c930d07730d25eef8581bdc641da10`. A hiányzó Cargo cache-tag miatti első harness-hiba és annak UNRUN függőségei megmaradnak; az új, saját Cargo-címkézett cache-t használó kör sikeres. A termék/guard forrása azonos, az utána következő változás csak ezt rögzítő dokumentáció. A következő kötelező kapu az új commit exact-head hosted CI/review-je.


**PR68 review follow-up – 2026-11-07:** a `7a648ac` exact-head Actions kör mind a hét jobja SUCCESS. Az új review két Minorját közvetlenül javítottuk: a SourceTypesetter fixture-ek létrehozáskor regisztrált, main-actoros teardownja menti a saját tesztállapotot, megszünteti a store-t és eltávolítja a saját projektkönyvtárat; a P01-eredménylap két relatív linkje a valós docs-célra mutat. Teljes új sealed natív kör:133 method=129 PASS/4 változatlan opt-in SKIP/0 hiba,19,472 s; a saját fixture-prefixekből nulla maradt. Termék/Rust/CI-guard nem változott, az azonos binárisú négy szigorú UI-mérés változatlanul érvényes. Az új follow-up head CI/review-je és az F02 részletes mérési bizonyítékának reviewer-hozzáférése még merge-kapu.

Futtatás: `swift test --package-path <sealed-source>/apps/macos --scratch-path <own-swift-cache> --disable-sandbox --jobs 1`, a `native-review-fixture-teardown-complete` controller/forrásmanifest alatt. Mindkét javított dokumentációs célfájl létezése külön ellenőrizve; `git diff --check` PASS. A friss strukturális/generated/planning/documentation ellenőrzés PASS,195 Python-teszt PASS (source `a06701053b15fb582e0b142e41244f951b72d9fcfaec98d3ceb8035bb07bd5a5`); termékkód nem változott.


**PR68 fizikai fixture-kapu – 2026-11-07:** a Candidate40 driver a mintavétel és projektmegnyitás előtt a tényleges Data méretét, teljes byte-receptjét, ebből levezetett sorelrendezését/sorszámait és SHA256-át validálja; négy negatív kontrollnak el kell buknia. Azonos bináris40–40 minta mellett egysor p95 13,685/15,868 ms,80-byte LF sorok10,029/11,854 ms, mind a négy PASS az eredeti16,7ms határon. Minden kép/text/recovery/reopen/dirty/revízió/undo/disk kontroll PASS. A Candidate39 régi adatai megmaradnak; annak méret-/layout-címkéihez hiányzott a futáshoz kötött preflight. A40 új nyers riportja/driverje/bindingje külön explicit engedéllyel nyilvános és pontosan visszaolvasott a PR-ban; [részletek](recovery-latency-review.md#final-physical-fixture-qualification--2026-11-07). A termék/Rust/verifier változatlan231f06b CI-je7/7 SUCCESS. Az utolsó dokumentációs head CI/review és az F02 újraellenőrzése még merge-kapu.

Futtatás: a változatlan normál debug profilú, aláírás-ellenőrzött saját app két soros controllerrel (`run-packed-strict-candidate-40-single.py`, `run-packed-strict-candidate-40-lines.py`), egymás után, párhuzamos helyi build/teszt nélkül. Bináris SHA256 `915dcd821c137e03f3233a823724432e444e9f6d03266cf87446cc05e3c17055`; compiled manifest `fe0ca2f9cdc324701f33668ae1d1fe191a842bcc1d25bc749864798a961da718`. Eredeti40minta/p95index37/16700000ns clock és post-clock tényleges új kép assert változatlan; nincs átminősített failed futás. A szöveges méret-/layout-címke helyett a fizikai Data validálása és receptből számolt hash zárja a reviewer által talált bizonyítási rést. Natív133 és195Python a231f06b fixture/link javításon PASS, a fresh Actions teljes7/7 SUCCESS; ez a következő commit csak dokumentáció/skill mérési eljárás.


**PR68 recovery-jelzés és végső termékmérés – 2026-11-07:** a szálon kívüli5814084752 Major igazolódott: a UI nem jelenítette meg a recovery.enabled=false/last_error állapotot. A külön recoveryWarning és az editor előtti tartós jelzés most a tényleges hibakódot mutatja, az in-memory szerkesztés/explicit Save és az önálló műveleti hibák megmaradnak; egészséges projektre váltva eltűnik. Két valódi Core/native eset PASS, teljes natív135=131 PASS/4 változatlan SKIP/0 hiba,19,192s. A végső Candidate41 azonos binárisán40–40minta: egysor p95 14,455/14,794ms,80-byte LF11,207/11,726ms, mind a négy PASS az eredeti16,7ms határon; fizikai preflight/kép/text/recovery/reopen/undo/disk kontrollok PASS. A mérődriver byte-azonos40-nel, Rust/archive/CABI/flush/ACK/CI-guard változatlan. [Új végső bizonyíték](recovery-latency-review.md#final-product-qualification-after-recovery-warning--2026-11-07). A friss head CI, a Major célzott újraellenőrzése és a megmaradt formális CHANGES_REQUESTED döntés rendezése még szükséges; puszta38 resolved szál alapján nem történt merge.

Parancs/kör: `native-recovery-warning-complete` sealed `swift test --package-path <source>/apps/macos --scratch-path <own-cache> --disable-sandbox --jobs 1`,135 method; `run-packed-strict-candidate-41-single.py` és `run-packed-strict-candidate-41-lines.py` sorosan, párhuzamos helyi build nélkül. A fallback-teszt csak saját blockerfájlt használ, nem ír élő apphoz/TCC/modellhez; a törölt fixture-ek saját ideiglenes tesztprojektek. Az ENOSPC előtti failed compiler-run megmarad;12 felsorolt saját inputarchive APFS-clone összevonásnál SHA/mode/mtime változatlan, signed app és receipt fixture érintetlen. Bináris `080858ba1f70b3b77b0da24d619622235d55c48476577735cab67abf3e0bbbf4`, compiled map `5963b78376eacdfe455231f9d1446a086650166398f1b7379b004911127cf991`; két külön engedélyezett, pontosan visszaolvasott publikus blokk rögzíti az összes nyers mintát és a teljes40->41 source-map rekonstrukciót.


## 2026-11-14 — P12 focused frozen Rust review and minimal library integration

A közvetlenül engedélyezett `p12-bibliography-recovery-20261114-1355b374-9a7c4e2b` körben a qualified frozen526 forrás before/copy/after byte/mode azonossága igazolt. Egy friss offline/locked/jobs1 Cargo build, actual wrapper-CWD/dep-info/forrás/rlib/link/bináris/tool/env/fixture/nonce kötés után az egyszeri Rust22 review:20normál PASS(12golden+4binding+4recovery),2várt célassert-pánik exit101,0váratlan FAIL/ERROR/TIMEOUT/ignored/filtered/UNRUN. Három előzetes metadata-korrekció és a1504történeti evidence-transport módeltérés külön megőrzött; SDK38 strong closure UNQUALIFIED marad.

Friss remote main `f0ed65e` és aktív ruleset/Actions15368 required-check readback után csak28 P12 forrás/fixture, a minimális core-lib export, a canonical-lib SHA és a két exact-marker should_panic annotáció integrált. Cargo/lock/DTO és a provider/oracle/guardtörzsek bytejai megmaradtak; p01_ci pinfrissítés nem kellett. Az első saját integrációs harness missing-capture/digest-mező ERROR,compiler-child0/case0/22UNRUN megőrzött; a javított, külön üres targetes sourcecohort22/22PASS(20normál+2should_panic),0hiba/kihagyás/unrun. A friss review és az integráció külön receipt, nem régi producer PASS átemelése. [Részlet és SHA-k](development/results/P12.md).

Ruling: a kötött szűk feladat és egyszeri kohorsz elsőbbséget kap a történeti teljes P12 implementációs terv új RED/agent/cleanup lépéseivel szemben; saját executor-ledger/evidence marad, más worker vagy modell nincs bevonva. Ruling: a tiszta dedikált publisher checkout új `szotya/p12-bibliography-recovery-20261114` branchén dolgozunk; korábbi branch és minden worker/frozen fa megőrzött. A manifest registry-owned fájlokat sorol,24 companion fixture külön leltár/compile-time binding mellett, globális registry/policy módosítása nélkül. Az exact-HEAD CI/review/merge továbbra önálló publikálási kapu. LANG-11 részleges, #13OPEN; nincs bibliográfiai UI/Runtime/MCP/network vagy native/platform/AX/security/production elfogadási állítás, appindítás0.

P12 helyi regresszió: core-lib11 + contracts32 + seam3 PASS; inert integration-queue, planning és generated-contracts PASS; rootPython6 és külön coordinator195/195 PASS, skip/error0. Külön target/cache mellett a két Rust22 kohorsz nem ismétlődött. A wrapper jobserver-FD figyelmeztetése a nyers logban megmarad, serial jobs1 és exit0 mellett; nem erős erőforrás-kvalifikáció.

## 2026-11-14 — PR70 CI-format, Windows checkout és literal-comment review-javítás

Az első [exact-head hosted CI](https://github.com/szotya/LaTeXIDE/actions/runs/43646775106) FAIL: Linux/Mac tényleges Rust futás után a szabványos `- should panic` megjelenítést a named-outcome parser elutasította; Windows P12-ben21PASS/1FAIL, mert a Cargo-manifest checkout CRLF byte-jai eltértek az LF pintől. Az eredeti failed logok és a downstream UNRUN állapotok megőrzöttek. Közvetlen felhasználói engedély a szűk formátumfixre/céltesztre, majd teljes szükséges P12 CI/review-javítási és protected merge-felügyeletre; a korábbi iterációkorlátot ez felváltja, a lezárt frozen22 továbbra nem játszható újra.

Az `integration/registry/p01_ci.py` csak a pontos opcionális libtest-qualifiert ismeri fel, változatlan canonical ID-val; a reservált privát child ID qualifierrel sem kerülheti meg az evidence elutasítását. A célteszt kezdeti RED és a privát-child bypass külön RED után10/10PASS, teljes coordinator205/205PASS,0skip/error/failure. Számlálás, summary/header/duplikáció/terminal/quota/required-gate őrök megmaradnak. A root `.gitattributes` csak a három ténylegesen pinnelt Cargo-fájlhoz ír elő LF-et; az eredeti raw SHA assertion és Cargo/lock bytejai nem módosulnak, a szándékos CRLF golden továbbra `-text`.

A parser-review helyi reprodukciójában a négy új `review_comment_*` esetből három a várt kommenthatár-assertnél FAIL, az unterminated kontroll PASS; ebben a RED-kohorszban a régi22UNRUN. A javított provider a `@comment`-hez saját, matching-delimiter számlálót használ: az idézőjel/százalékjel literal, az entry/string/preamble értékszkenner változatlan. Új üres target, friss offline/locked/jobs1 build, actual compiler-CWD/dep-info/rlib/link/source/nonce kötés és discovery26 után26/26PASS=24normál+2eredeti exact-marker guard,0FAIL/ERROR/TIMEOUT/ignored/unique-filtered/UNRUN. Csak a parser aktuális forráspinje frissül; a régi oracle/fixture/guardtörzsek bytejai megmaradnak. A publikus rustdoc rögzíti a borrowed UTF8 fragmentbyte és UTF16 reportrange különbségét. [Pontos report/receipt SHA-k](development/results/P12.md).

Tényleges parancs: `cargo test -p latexide-core --test bibliography_contract --no-run --locked --offline --jobs 1 --message-format=json`, majd soros exact-method `--nocapture --test-threads=1`,10s/eset; `python3 -B -m unittest discover -s tests/contracts -p test_libtest_should_panic.py`; `python3 -B integration/registry/probes.py unittest --suite coordinator --result <private-scratch>/coordinator.json`. Az új kohorszok külön saját receiptet kaptak, a frozen22 és minden korábbi FAIL/ERROR bizonyíték megmarad. A shared Windows CI-portabilitási javítás nem WinUI/native acceptance; Mac-hosted Rust nem Linux desktop/SDK38/production kvalifikáció. Appindítás, AX/TCC/OS/model/schedule változtatás0; LANG-11 részleges, #13OPEN. Az új commit CI-je, automatikus review-ja és tényleges main CI-je külön publikálási kapu.

## 2026-11-15 — P00 rmeta helper: friss publisher-review és main-integráció

A `CI-P00-RMETA-TO-MAIN-20261115-31c8e6a4` konkrét task500forrása és463történeti evidence-eleme before/copy/after SHA/mode kontrollal saját friss T9-rootba került. A12symlink csak literal célként másolt;264 origin/transport módeltérés külön megmarad. A main529 primary Git-blob/SHA ellenőrzött; a korábbi publisher-worktree archivált, új saját checkout indult a friss remote `3dafd13` alapról. Csak a kijelölt helper/test kétfájlos jelölt importált; a régi500baseline és az aktív backend/UI57 nem került át.

A helper byte-azonos `44a59370…`. Friss független frozenreview12eredeti+6receiverPASS,2valódi expected assertion guard,0váratlan FAIL/ERROR/TIMEOUT/skip/filtered/UNRUN. A saját rootra adaptált harness változatlan receiver/oracle-t és új source/interpreter/compiled-code/fixture/argv/env/CWD/nonce kötést használ,10s/eset; pozitív input csak szintetikus sentinel, nem sysrootmetadata. A current-main integráció külön fixture/nonce/processes mellett szintén12+6PASS+2expectedguard,531forrás before/after változatlan. [Teljes SHA-k és határok](development/results/P00.md#malformed-proc-macro-metadata-fixture--2026-11-15).

A publikált tesztből a személyes történeti path/raw stderr kikerült; helyette pinnelt szintetikus sablon és host-native caller locator van, a nyers eredeti privát evidence marad. A helper és guardtörzsek nem változnak. A Windows CI-hez szükséges companion a meglévő strict summary API-ban kizárólag a kilenc új, ott unavailable POSIX-method skip-ID-jét nevezi meg; más OS/old/unknown/diagnostic/backend skip és hibás counts továbbra elutasított. Két új portable kontroll: a hiányzó CI-kötés kontrollált RED, utána2/2PASS. A többi required check/app és a régi205teszt megmarad.

Tényleges `python3 -B integration/registry/probes.py unittest --suite coordinator --result <private-scratch>/coordinator.json`:219/219PASS,0skip/error/failure,22.672s; root discovery6PASS. A12eredeti és2portable ebben benne van, nem összeadandó. A helyi20-as private kohorszok végrehajtott20case-ből18PASS+2expectedguard, nem22vagy219új eset. Utólag csak a testmodul docstringje és a Markdown pontosult, a többi AST/fixture érték egyezik. Nincs helyi Rust/Cargo/Swift/compiler/OS/AX/GUI/model run vagy telepítés; mindez nem native/SDK38/production acceptance. Az új exact-head CI/review/protected merge és tényleges mainCI külön kapu. A konkrét gyermek WRA-87/#73; WRA-5/#1 nyitott marad, tracker/issuebody/peer/schedule írás0.

PR87 első head `69c737e`: [CI43712173537](https://github.com/szotya/LaTeXIDE/actions/runs/43712173537)7/7SUCCESS, CodeRabbit-checkSUCCESS mellett formális CHANGES_REQUESTED egy valós umask-fixture Minor miatt. Windows219=210PASS+9pontosanmegnevezett POSIX-skip; Mac/Linux219PASS. Mac Rust357 és native131PASS+4opt-inSKIP; Linux/Windows Rust177/148, seam3platformonként. Ez nem merge-approval és nem teljes platformacceptance.

Umask077 alatt friss C10 RED1: a0755/0644 kért negatív módot a maszk0700/0600-ra szűkítette. A szűk tesztfix a két saját negatív fixture-t létrehozás után chmodolja; C10 saját077maszkot és addCleanup-visszaállítást kap. Külső077/022kontroll mindPASS, maszk nemszivárog. Új forrás/fixture/nonce20-as kohorsz:12+6PASS+2várt valódi guard,0váratlan error/failure/timeout/skip/unrun,531forrás változatlan; új teljes coordinator219/219PASS,22.556s. Helper, CI-plan/adapterszabályok és eredeti guardtörzsek változatlanok; minden korábbi receipt/RED/CI megőrzött. A reviewer-fix friss exact-headCI/review és actual-mainCI kaput kap.

## P12 canonical project-index integration — 2026-11-15

The three product paths are `crates/latexide-core/src/project_index.rs`,
`crates/latexide-core/src/services/bibliography/index_adapter.rs` and
`crates/latexide-core/tests/bibliography_index_contract.rs`. The adapter and
project-index implementation were imported byte-for-byte from the frozen
`p12-project-index-20261115-41838c96-68b4f209` candidate onto main
`9a1f9327a6ebdf060d28e6da96e1e84d680202dc`. Four independent Workspace boundary tests were appended to the
new test file. Canonical parser/fingerprint/provider, its26-method oracle and
fixture pins, Cargo/lock, Workspace/lib/tex_scan/completion and all frontends
remain unchanged. No new dependency, runtime, DTO, wire or C ABI is introduced.

Canonical accepted entry fragments and report rows remain paired even when
empty/invalid/overlong keys are rejected. The adapter locates only their header
key spans, respecting percent trivia and parenthesized/mixed-case types. Existing
monotonic UTF16 conversion binds the real path, line and current open revision.
Standalone provider diagnostics keep their synthetic anchor and are not exposed
as project diagnostics. Existing dirty-buffer precedence, revision caching,
last declaration per file, active/open/lexical file precedence and cross-file
definition alternatives remain. The256-byte key cap, per-file/aggregate/filecount/
symbol/discovery limits and partial/skipped status are preserved.

Actual own build command, with pinned paired compiler/sysroot and copied offline
registry, fresh target and instrumented rustc/linker:

```sh
cargo test -p latexide-core --test bibliography_contract --test bibliography_index_contract --test project_completion_contract --test definition_contract --no-run --locked --offline --jobs 1 --message-format=json
```

The four discovered binaries were then run once per exact named method with
`<test-binary> <method> --exact --nocapture --test-threads=1`, a10s timeout and
256MiB child-RSS ceiling. This is a fresh publisher cohort, separate from the
producer's69 results. Actual result:73 unique methods/73 invocations PASS =
9original Workspace +4own review boundaries +26canonical +21completion +13definition;
71normal plus2exact-marker should_panic guards,0unexpected FAIL/ERROR/TIMEOUT/
ignored/UNRUN. The1382 filtered observations belong to the individual exact
invocations and are not extra PASS. Peak child RSS:13467648bytes;
slowest case:0.087710s. Build exit0 in28.549s. The initial
publisher harness incorrectly expected a crate-directory CWD; actual wrapper
argv and dep-info showed workspace-root CWD and the exact relative source. That
pre-test metadata assertion was corrected, then only the previously unstarted
cases ran on unchanged source/binaries. No rebuild or case replay was used.
The producer's baseline assertion RED1 and reporting metadata ERROR1/correction1
remain historical evidence; they are not publisher case failures or passes.

Source/nonce/tool/CWD/env/argv, current dep-info, newly compiled core rlib,
direct linker inputs, test binaries, discovered names, per-case fixture hashes,
raw stdout/stderr and exits are sealed in the private executor's review1 receipt.
Report SHA256:`dedeb94af916b1154abbc3d90fda1ee728d833970f71be34d9830f5e8d5f5aeb`.
Receipt SHA256:`9118c760afbab7fc161d407987929b7d5683a3313eff724063f19a01a7b68693`.
The intake verified531frozen source +223evidence files byte/mode/hash and the
fresh main's531 Git blobs. `scripts/build_windows.ps1` has the repository-declared
CRLF checkout versus LF Git blob; this observed transport exception is recorded
separately and no source or attributes were normalized.

The new test path alone is added to P12 ownership in package-specs and generated
packages/plan/owners. `project_index.rs` stays an explicit P00 manifest hook.
No strict verifier, skip, quota, refusal, required-check/app or review policy is
weakened. WRA-97/#83 track this child; WRA-17/#13 remain open. The required hosted
CI, exact-head CodeRabbit review, protected expected-head squash and actual-main
CI are separate publication gates and their final readback is recorded in the
publisher receipt. These library tests do not qualify native GUI, Windows/Linux
desktop workflows, live MCP, research/network import, AX/security, SDK38 strong
closure or production/release. App launch0; automatic Save0.

**P12 publication continuation, 2026-11-16:** after the explicit user resume, the existing73-method Rust cohort and its actual source/binary bindings were verified without replay. Fresh Python coordinator219/219 PASS,0failure/error/skip, 27.281s; package validator and generated-contract check PASS. The shared two-slot/25GiB reserve lease was granted for the coordinator phase and released after its child was reaped. No Rust build budget reset, GUI/app launch or scheduled task. The current PR exact-head required CI, public CodeRabbit, protected merge and actual-main CI remain separate gates; final IDs/results belong to the publisher receipt. WRA-97/#83 are the scoped child; WRA-17/#13 remain open.

Actual remaining-check commands:

```sh
python3 -B scripts/validate_development_packages.py
python3 -B integration/registry/generate_contracts.py --check
python3 -B integration/registry/probes.py unittest --suite coordinator --result <own-T9-scratch>/coordinator.json
```

## UI57 current-main publisher integration — 2026-11-16

**UI57 current-main titlebar integration, 2026-11-16:** the seven-path R2 candidate moves the workspace controls into one native titlebar accessory and fixes Build/Stop intrinsic hit sizing. Fresh main82449 Rust FFI/MCP and Swift product/test builds PASS, directly linked to the new archive (not the donor9a1f library). Own UI21/21 PASS:13original+2review+6regression,18exact raw PNGs and12owned geometry/hit records;0case failure/error/skip/timeout. Two exact new integration paths and native render-output registration retain the four old skips and all strict CI guards. The Swift app product strict signature passes; the debug XCTest resource-envelope inspection failure is separately preserved, without resign/replay. [Result, actual commands and limits](development/results/UI57.md). Required PR/main CI and exact-head CodeRabbit are separate publication gates. Full#57/WRA-55 live AC3/AC5/display acceptance stays open; live user app launch0.

Two compiler calls: fresh current-main Cargo FFI/MCP then Swift app/test jobs1. Actual UI21(13+2+6),18PNG/12geometry PASS, peakRSS264404992bytes; no selected skip/error/timeout. Strict native registration preserves the existing4skip gate; expected Python routing RED2 is separate from native results. Python full coordinator and current-head hosted publication gates remain independently recorded by the publisher. Historical R1/R2/pause/storage failures and receipts remain unchanged.

**UI57 strict Python registration check, 2026-11-16:** actual coordinator221/221PASS,0failure/error/skip; the two new mocked routing/collision methods are GREEN after the preserved expected RED2. Package validator and generated-contract check PASS. Native15target+6regression results remain a separate actual current-main cohort; mocked Python output is not native acceptance. The fresh own render directory enables the9new render methods while the exact4legacy skips/count/refusal/quota gates remain unchanged.

The final native registration also clears inherited UI57_CASE, so external case labels cannot redirect or collide with the run-owned geometry/action outputs. Its additional expected routing assertion RED1 preceded this isolated environment change; method count remains2 and no native/Rust/Swift source or binary changed.

Final current-source Python coordinator221/221PASS after the case-marker isolation guard,0failure/error/skip; the first221GREEN and the additional expectedRED1 remain separate. The same2registration methods prove inherited render/case-marker isolation and collision refusal. No native/Rust/Swift binary was rebuilt or replayed.

**PR107 CI path-alias correction, 2026-11-16:** initial head cdb45b368c8ab5de33b5ea0b9081179c164ec458 / run43892385654 failed the new mocked render-registration path comparison on macOS and Windows: canonical /private/var versus /var, and long runner name versus RUNNER~1. The test now resolves its expected temporary root just as the existing production adapter does. Own alias-fixture reproduction was expected RED1 of2methods,0errors; collision refusal remained PASS. This correction changes only the portable test expectation, with no production gate, skip, Rust/Swift source or binary change. Runtime checks blocked by that Python dependency are UNRUN in this first hosted cohort; they are not native failures or PASS. The failed remote run and raw diagnostics remain preserved; a new exact-head CI is required.

After the canonical-path expectation correction, the full coordinator221/221PASS with TMPDIR pointing through an owned directory alias,0failure/error/skip. This new Python cohort is justified by the observed CI failure; the earlier GREEN cohorts remain separate. Rust/Swift/UI21 were not rebuilt or replayed; remote Windows/macOS exact-head results remain pending.

## UI57 double-click review continuation — 2026-11-16

The native drag gap now checks an explicit AppleActionOnDoubleClick value on a
double click: Maximize dispatches performZoom and Minimize dispatches
performMiniaturize. Single/triple clicks and nil, empty, None, Fill or unknown
values keep the previous drag path. A detached view returns before reading the
preference or invoking a window action. This is the accepted narrow review scope;
full system titlebar action parity remains open in #57 / WRA-55.

Three new actual native routing methods use an owned hidden NSWindow subclass.
Its zoom, miniaturize and drag overrides only count calls and retain the original
event; they never call the Window Server implementations. Synthetic events go
directly to the owned view. Tests inject the preference reader, without writing
system preferences, and assert that the window remains hidden, nonkey and nonmain.
The detached control fails if the preference reader is invoked.

| Local result | Actual evidence |
| --- | --- |
| Additional Swift product/test compile | PASS, exit 0, 36.824 s; one invocation |
| Fresh discovery | 153 methods; original 150 plus the exact three additions |
| Selected native cohort | 24 unique methods / 24 invocations: 3 new + 21 retained PASS |
| Failures / errors / timeout / skip / selected unrun | 0 / 0 / 0 / 0 / 0 |
| Maximum case duration / peak RSS | 1.690 s / 266256384 bytes (253.92 MiB) |

RSS comes from wait4 ru_maxrss for each owned child and is checked after the case
against 256 MiB. It is not an RLIMIT_AS cap or OS containment claim. Each case has
a 10 s timeout and is waited/reaped once. No completed case was retried. The nine
render methods already belong to the required retained 21; they ran once within
this 24-method cohort and produced 18 new controlled PNG byproducts. There was no
separate render repeat or live screenshot/GUI acceptance phase. The old UI21 and
its 18 renders remain bound to their original sources and image.

The already built current-main Rust FFI archive was rehashed and linked directly:
`7e452de81b1d31490fbbee60dbc35348a0d45485836027bfd4b3d8ca96864359`,
from main `82449fa49c98d25328d0f01b55fbe258cc8b1853`. No Rust build ran in this
continuation. The new test image SHA256 is
`6258b9bbdf39409ed79c89d7d9cc4f6d77c34594f475a3177d11d16f2bdd7b52`; actual verbose linker
records bind that archive to the fresh product/tests. The original two compiler
calls stay consumed; this separately authorized one-call Swift allowance is now
also consumed, with zero remaining. Source staging, caches, scratch, logs and
the new raw case evidence stay in the own publisher roots under the unchanged
two-slot / 25 GiB reserve gate. No previous binary, raw log or report was replaced.

Actual command forms:

```text
swift build --package-path <source>/apps/macos --scratch-path <own>/swift-build2 --cache-path <own-review>/cache/swiftpm --config-path <own-review>/cache/swift-config --security-path <own-review>/cache/swift-security --disable-sandbox --build-system native --jobs 1 --build-tests -v
swift test <same own package/scratch/cache options> list --skip-build
xctest -XCTest LaTeXIDEKitTests.<exact-class>/<exact-method> <new-test-bundle>
```

This cohort qualifies direct routing and retained document/draft/undo/recovery
controls. Displayed double-click/zoom/miniaturize/drag behavior, full AC3/AC5,
Windows/Linux desktop, external AX/TCC, hardware/IME and release/SDK qualification
remain unrun. The earlier signing inspection belongs to its original images;
distribution packaging/signing was not requalified here. No live user app,
NSApp.run, window show/order/key/main/activation, global input, real Window Server
spy action, peer/agent/model or scheduled task was used. The required current-head
PR checks, formal review/conversations, protected expected-head squash and actual
main push CI are separate publication gates recorded in the publisher receipt.
The local Python 221 cohort from the preceding correction was not replayed;
the new exact-head hosted planning/runtime checks must qualify the published tree.

## P12 project-index disk freshness integration — 2026-11-18

Current-main base `ac4199ed73ee081baa604b7f14b3ab2091aeb47d`; serial candidate
`p12-index-freshness-20261116-c0d5a0ad-9c31f7a2`. Verified 534 producer source and
699 evidence files, and independently 537 main Git blobs. Imported only the
project_index freshness hunk and new 8-method test; retained prior UI57 work.
Detailed behavior, commands and bindings are in the [P12 result](development/results/P12.md#p12-project-index-disk-freshness--2026-11-18).

The cache now fingerprints bounded decoded disk text after TTL/explicit refresh
using the unchanged fixed-block SHA256 helper; a parse miss consumes that same
text. Same-length/same-mtime edits invalidate symbols/ranges; unchanged content
reuses parsed symbols. The 1 s warm window, three decoder allocations, dirty/open
revision precedence, source/symbol quotas, Save/undo and canonical pins remain.
No dependency, Runtime/MCP/v1/C ABI/native source or policy gate changed.

The producer's shared-process negative control was1PASS/7AlreadyExists fixture
failures. Added a process-local fixture sequence and internal allocation-observer
mutex, retaining all 8 assertions. Own fresh offline/locked/jobs1 build PASS in
26.657 s: one new normal core rlib and five linked test images. Actual discovery 81;
own 81/81 PASS (79 normal + 2 exact-marker should_panic), once in 74 execution processes,
including all 8 freshness methods together under default libtest parallelism.
No failure/case error/timeout/ignored/unrun/replay; max 4.470807 s / 11632640 bytes,
each process checked against 10 s / 256 MiB. Group RSS is reported as a group.
One own reader ERROR on an interleaved timing diagnostic was retained; 57 existing
raw processes were checked without replay, then only 17 unstarted processes ran.
Preparation errors are retained separately. Case-report SHA256:
`526c4f2af9421e7b1822af634483b2aa1892a70b9fa0dd5b244bc6ea6e640fc6`.

All heavy work used the shared two-slot/25GiB-reserve gate and own T9 roots;
each lease released after own child wait/reap. Scratch 814273189 bytes < 3 GiB,
compiler allowance 1/2 used; old UI57 budgets/artifacts unchanged. Added only the
new exact P12 source owner and generated views, preserving all old requirements
and tests. Package/generated checks PASS. Current-head required CI and formal
review/conversations, protected expected-head squash and actual-main CI remain
distinct publication gates, recorded in the executor receipt. Parent #13/WRA-17
stays open; no issue/Linear mutation, peer/model task, app/GUI/NSApp/AX/TCC/global
input, renderer or live user-document operation occurred. Native Windows/Linux
and full product/SDK/release acceptance remain unrun.

The fresh Python coordinator passed 221/221, 0 failures/errors/skips, exit 0 in
26.275 s, under its own gate lease; it did not launch a compiler. Scratch after
this phase was 837455913 bytes. Required remote CI remains a separate result.

## PR126 freshness review fixes — 2026-11-18

Review5958935630 requested six changes on the first9e3bb06f head, despite its
7/7 hosted Actions PASS. Verified the root causes, preserved its two source
files/raw review and fixed only project_index.rs plus the freshness test file.
Digest/budget reuse, unified decoded-size admission and hashing every actual
disk read address the three cache paths. Private fixed clock/read controls cover
metadata-only reuse, the metadata/read writer transition, warm budget misses and
pre-expiry explicit force. Fixtures retry retained names without reuse/deletion,
recover a poisoned serialization guard and reset observation with Drop.

Fresh final local cohort87/87PASS=81retained+4core+2fixture;85normal+2original
exact guards,78execution processes, six discoveries. Two caught helper panics
are separate controls. The10 freshness/fixture cases ran together under default
libtest parallelism;11 other library units were not selected. All selected
failure/error/timeout/ignored/unrun/replay0; max4.547762s/11452416bytes.
Fresh normal core +5 linked integration images +1 actual core-unit image;
build29.615s, compiler allowance2/2consumed. Source/images stable throughout.
Case report SHA256:`8d7e300cf2c06e5783d32e04fc5c7405279f4799957043a3ea5b80e308e9b4fd`. Build report:`95a8c102caea78eb814ad12a41d44daf5ae1306a917144b8c0ea92262c45add9`.
Pre-fix runtime of the new regressions remains UNRUN; code-flow confirmation is
not labeled runtime RED. Scratch976594311bytes<3GiB; all own children reaped and
shared leases released. Old cohorts, errors and UI57 authority stay untouched.
No new public API, decoder/helper/Cargo/policy/gate change, GUI, peer/model or
live app operation. New exact-head hosted CI/formal review and actual-main gates
remain separate; details in the [P12 result](development/results/P12.md#pr126-freshness-review-fixes--2026-11-18).


## UI56 source-character-count integration — 2026-11-18

The status bar displays the active complete `store.text` as two extended-grapheme counts: total and excluding Unicode whitespace. Raw LaTeX commands/comments count; no PDF/body extraction (#69) is performed. The appearance toggle defaults on when `ide.showSourceCharacterCount` is absent. `WorkspaceView` passes its existing preferences instance into `WorkspaceStatusBar`; the observed instance and presentation retain identity. The compatible `UserDefaults` adapter preserves the public constructor and every existing key/default/clamp; selected tests inject memory storage.

Only the reviewed six UI56 product/test paths changed: `AppearancePicker.swift`, `ThemeCatalog.swift`, `Chrome/WorkspaceStatusBar.swift`, `Editor/SourceCharacterCount.swift`, the preferences argument in `WorkspaceView.swift`, and `SourceCharacterCountTests.swift`. Base main `789fd01aa931177ebe9c77a60a278d628c84b155` contains PR126; its538 canonical files were copied afresh, then these six deltas applied (540 resulting source files). UI57/current P12 changes remain. No dependency, C ABI, registry, required-gate or refusal-policy change. Publisher child WRA-164 is scoped; #56/WRA-54 remains open.

The reviewed packet's producer20 PASS and independent review28/28 (same20 +8) are historical separate runs, not48 distinct tests. This publisher made one fresh offline/locked/jobs1 FFI build from current Rust sources, including the header binding; the old archive was not reused. One fresh SwiftPM build compiles all32 normal Kit sources, the actual App source, local theme/CLatexCore/Security dependencies and a private test carrier with the original20 plus the reviewer's8. The shipped `apps/macos/Package.swift` and public test body are unchanged by the carrier. The carrier only redirects paths and selects tests; its source,32objects, image and actual App/test link commands are hash-bound.

Actual commands use `CI_UI56_ROOT` for the newly assigned own T9 root, installed pinned tools, private scratch/cache/config/security/TMPDIR, no downloads and jobs1. Full argv/env/source/image/case records remain in the own publisher receipt:

```sh
cargo build --manifest-path "$CI_UI56_ROOT/source/Cargo.toml" -p latexide-ffi --locked --offline --jobs 1 --target-dir "$CI_UI56_ROOT/source/target"
swift build --package-path "$CI_UI56_ROOT" --scratch-path "$CI_UI56_ROOT/swift-build" --cache-path "$CI_UI56_ROOT/swift-cache" --config-path "$CI_UI56_ROOT/swift-config" --security-path "$CI_UI56_ROOT/swift-security" --manifest-cache local --build-system native --jobs 1 --disable-automatic-resolution --disable-prefetching --disable-keychain --disable-netrc --build-tests --disable-swift-testing -v
swift test <same private path/options> --disable-swift-testing list --skip-build
xctest -XCTest LaTeXIDEKitTests.<class>/<method> <fresh-own-test-bundle>
```

FFI build20.359s/RSS284524544bytes PASS; `liblatexide_ffi.a` SHA256 `54334f542ecddaae2e9feb72ed684ccbdb4bdf1668d3fcdf92c6b9ca2131b711`. Swift build26.115s/RSS701988864bytes PASS. The SwiftPM default sandbox was retained; no `--disable-sandbox`, OS policy or permissions configuration change. One discovery found exactly28 unique methods; each ran once in its own known child, with a10s deadline and measured RSS ceiling256MiB. Actual28/28 PASS,0unexpectedFAIL/ERROR/timeout/skip/selectedUNRUN/retry; maximum0.212s and28901376bytes RSS. Test-image SHA256 `37d3ecff9ee641935b69fd3b422170323fdf702d34dff160b42812d9fcaa2e6a`. The App executable was built, never launched. Own footprint approximately1.20GB, below3GiB, shared admission max2heavy/25GiB reserve; all own leases released after wait/reap. Threshold observation is not OS containment or hostile same-UID immutability.

The I08 review fixture's seeded NSRange(2,1) splits an astral scalar. Count/nonmutation assertions remain actual PASS; valid editor selection/range validation is not qualified. The large1,245,184-byte fixture is a pure Swift String, not a new Runtime file allowance. Store initialization registers its existing passive timer, but no RunLoop is pumped. This cohort does not open Runtime6, instantiate views/windows, run NSApp, access real UserDefaults, perform live typing/file switching/keyboard undo/restart, AX/VoiceOver, compiler/model calls, or Windows/Linux native execution. These and full parent/release acceptance remain UNRUN/open. Fresh exact-head CI/app/formal review/conversation resolution, protected squash and actual-main push CI remain separate publication gates.

Post-integration checks: `python3 scripts/validate_development_packages.py` PASS; `python3 integration/registry/generate_contracts.py --check` PASS; `python3 integration/registry/probes.py unittest --suite coordinator --result <own-result>`221/221PASS,0failure/error/skip, 24.355s; maintained-document probe PASS. These are local structural/Python results, not hosted required-check or parent acceptance.


## UI56 PR155 caret-cache review fix — 2026-11-18

CodeRabbit review 5961272871 found that the original status-bar body reads both source and caret fields and directly traverses the full source on every body evaluation. This is a valid static performance finding, not a measured live typing regression. In the same authorized files, `WorkspaceStatusBar` now holds a single-entry `SourceCharacterCountCache` in SwiftUI `State`; each ephemeral presentation receives that persistent cache. The cache is keyed to the full String, invalidates on text changes (including same-length changes), and retains one source/count entry. The preference's early guard skips cache access while disabled; enabling after text changed computes the current source. No global cache, store/history change, dependency or new product path.

Four new public tests in `SourceCharacterCountTests.swift` check reuse across new presentation instances plus seeded caret changes, same-UTF8-length source invalidation, disabled/enabled freshness and edits that join combining/ZWJ graphemes. The compute spy records actual recount inputs/calls. New tests against the pre-fix image are UNRUN; do not claim RED. No actual view, keyboard or Runtime workflow is qualified.

A separate fresh private carrier/source/scratch preserved the first source/image/raw records. One additional `swift build <same private options above> --build-tests --disable-swift-testing -v` compiled all 32 normal Kit sources, the actual App and the new test image: PASS, 23.068 s, wait4 RSS 708493312 bytes. The Rust/Cargo/header inputs and the first own fresh FFI archive were reverified unchanged; no second Rust build was needed. Both actual App/test driver and clang links bind that own archive. The shipped Package.swift remains unchanged and the SwiftPM default sandbox remains enabled.

One `swift test <same options> --disable-swift-testing list --skip-build` discovered exactly 32 unique methods. Each ran once as `xctest -XCTest <canonical-method> <fresh-own-bundle>`: 32/32 PASS = 20 original + 8 reviewer + 4 new cache controls, 0 failure/error/timeout/skip/retry/selected UNRUN. Maximum 0.114 s and 28852224 bytes RSS, within the 10 s/256 MiB case thresholds. Test image SHA256 `40c630bfd293800051e7e52f70a74b818ec4aa2397cc8fa19a0c963fac0a821b`. The earlier 28 and new 32 are overlapping runs, not 60 distinct methods. Cumulative own Rust builds 1, Swift product/test builds 2; all first-phase evidence remains. Shared max 2 heavy/25 GiB reserve and own 3 GiB admission remain; lease release follows child wait/reap.

Only the three cache source/test paths plus the UI56 handoff/ledger/skill paragraphs change in this follow-up. Public PR scope remains the original six product/test + three documentation paths. The old cf7270d-head CI passed 7/7 (Mac native 169 PASS + the four unchanged opt-in skips, Rust 384 including the two parent controls); this is historical until a new exact-head CI/review and protected merge/actual-main CI pass. I08's scalar-unsafe seeded range remains only model coverage. Live UI/AX/UserDefaults/typing/keyboard undo/app restart, Runtime6, Windows/Linux native and full parent/release acceptance remain UNRUN/open. No app launch, peer message, tracker/issue or settings write.

Post-cache-fix local package validator and generated-contract check PASS; fresh coordinator 221/221 PASS, 0 failure/error/skip. Maintained-document and diff checks are separate final local checks.


## P02 current-main memory commit and CI fixtures — 2026-11-19

The frozen c72 producer packet contains551source files and880selected evidence files, bound by receipt `6b1c8351d60c8032140cf25a9318fb340580232efb842dcc52202fd5597c13f2`. This integration derives from the540 actual Git blobs of main `2792b8fe8d15a9452b5f68c94e7019c089bd075a` plus exactly16 accepted product/test deltas (5 existing paths,11 new); no wholesale551-file import. Original packet0400/0500 physical modes and canonical0644/0755 Git modes are distinguished. Producer1build/10PASS and the earlier reviewed1build/14PASS are separate historical results with equal product bytes; they do not approve this publisher's CI/test delta.

The canonical transaction provider and bounded actual Workspace/VFS capture feed an immutable opaque plan. `RuntimeTransactionGate::commit_multi` checks the same real Weak owner, uses nonblocking locking, revalidates the full snapshot and converts all UTF16 ranges before one `Workspace::apply_edit_group` call under that guard. Multi-document edits share one undo/redo group. Existing document Save, direct agent-edit behavior and C ABI/Session endpoints remain separate. This internal Rust path is not a new public bulk-edit command or full DOC-04/06/08/09/10/11/12/P02 acceptance.

Normal registered tests previously required undeclared `P02_RUNTIME_FIXTURES`, `P02_WORKSPACE_FIXTURES` and `P02_RUN_NONCE`. Workspace regression bodies also run both standalone and inside FFI. The two allowed fixture helpers now use image-stem/own-PID/label children, retain exclusive freshness assertions and emit those identities; every existing oracle remains. `p02_ci.py` provisions fresh caller-owned roots and a source/tool/run/command/parent-bound64hex nonce, validates pinned sources, actual Cargo-emitted images, exact discovery, named outcomes and bounded physical inventory, and seals a required proof. Missing/zero/stale/foreign/wrong-source/image/nonce/parent observations refuse. Non-Mac Cargo discovery is fixed `--list`; Mac reuses the already qualified P01 discovery without replaying methods for P02. Read-only and final report validation recheck nested inventories. The P01 normal rerun clears inherited P02 variables and provisions a separate per-image namespace tied to its existing driver nonce, scratch, discovery and source. Three existing F05 source pins changed only to the accepted source bytes; prior count/refusal/child/gate guards remain. The CI selector already requires runtime for all these paths; no selector/workflow policy change was needed. The common Cargo log is one artifact when P01 and P02 share it; the focused duplicate-registration control was RED before the fix and GREEN afterward, retaining the original duplicate-path refusal. Cargo headers must name the exact emitted image by its absolute or caller-cwd-relative display; foreign relative paths refuse.

The first actual cohort gave32canonical +66FFI named PASS, then the inventory guard correctly refused the source-defined `m03-recovery` sibling omitted by the initial adapter. Its required store/record role is now bound to the actual m03 root/image/PID. Before a readback continuation, T9's device number changed while source bytes/inodes remained equal; the old physical proof was rejected, not normalized into success. That refusal, old98 results and the original adapter/raw data remain preserved. The second/final build uses a new target/cache and physical cohort. The old build's optional debug-stripping helper LLVM warning remains recorded; the final local debug build uses the existing pinned LLVM directory and explicit strip=none, with no toolchain file/install/download or OS configuration change.

An additional source-confirmed integration issue was that original m03 unconditionally opened persistent recovery, although the existing product explicitly returns `recovery_unconfirmed_platform` outside macOS. Its entire Mac test body remains byte-identical under its supported target declaration. A new shared memory-only redo/undo/disk-preservation test runs everywhere; a required non-Mac method asserts the exact existing refusal and no storage creation. The catalog requires27Runtime methods on each target with different named recovery obligations, not a skip/default or a passing recovery stub. There are no new `#[ignore]` methods or command skips. Mac recovery positive and non-Mac unsupported-platform evidence remain different claims; native platform support is not added.

Actual local commands use `CI_P02_ROOT` for the fresh own root and the existing pinned Rust executables/cache. Full argv/env/raw/source/image/namespace receipts stay private:

```sh
cargo test -p latexide-core -p latexide-ffi --no-run --locked --offline --jobs 1 --target-dir "$CI_P02_ROOT/target02" --message-format=json
<each fresh canonical/ffi/workspace image> --list --format terse
<each fresh image> --ignored --list --format terse
<canonical image> --nocapture --test-threads=1
<ffi image> runtime::transactions::tests:: --nocapture --test-threads=1
<workspace image> --nocapture --test-threads=1
python3 integration/registry/probes.py unittest --suite coordinator --result <own-result>
```

Final compile-only phase PASS,46.786s, source before/after equal. Test source digest `b3e80c78dcd87ce5365012356e13c7bfa0ca30ee8081cf80c99da4dcbaace1f7`; maintained docs and the final Cargo path/artifact registration controls were added afterward and require their own checks/current-head CI. Six exact discovery processes, three actual test processes,107/107named PASS:32canonical/67FFI/8Workspace,0failure/error/ignore/timeout/selected-unrun in this final cohort. FFI discovered110, selected67 and reported43explicitly unselected local methods; other emitted test images remain locally UNRUN. Maximum selected-process duration389ms. The FFI67 includes27Runtime +32canonical +8Workspace bodies, so the107 compound identities include shared test bodies. Physical proof covers47marked project fixtures plus one required Mac recovery store. Twenty-four read-only actual-evidence negative controls gave expected guard failures, not additional Rust test passes. Fresh coordinator245/245PASS,0failure/error/skip; its24P02 controls are inert Python models, separate from actual Rust execution. The earlier32+66 and final107 overlap; no205distinct-test claim. Local Rust product-build allowance2/2used,0remaining; no hidden product retry. Shared max2heavy/25GiB reserve, own5GiB cap and exact own lease release after child wait/reap remain required; no hostile same-UID/OS containment claim follows from these logical receipts.

Package/generated/document/diff checks and exact PR-HEAD CI/app/formal CodeRabbit/conversation readbacks are separate publication gates, followed by protected expected-head squash and actual-main push CI. Scoped producer WRA-187/#178 remains distinct from open parentWRA-7/#3. No tracker/primary issue/worker/global-state write, peer/model call, GUI/AX/app launch, local TeX or OS/sandbox experiment. File operations, atomic durable multi-file Save, crash/fault acceptance, public transport exposure, native Mac workflow, Windows/Linux native and full parent/release acceptance remain partial/UNRUN.


## PR211 first-head CI portability and hook pins — 2026-11-19

PR211 head `94f0f31c3f4ca7f7d899731f0ee63aeecd0e9792`, [CI44493060129](https://github.com/szotya/LaTeXIDE/actions/runs/44493060129), failed closed. Ubuntu planning passed. Windows planning/runtime Python reported213PASS/23ERROR/9unchanged POSIX-only skips; Rust was not selected after that dependency failure. Ubuntu Rust reported70PASS/1FAIL and Mac99PASS/1FAIL before stopping at the existing bibliography canonical-hook guard. Expected-panic guard output is not an additional failure. Original job logs/check identities are retained separately from the next head.

CPython3.13 adds filename-derived execute bits for `.exe/.bat/.cmd/.com` in Windows path stat, while its descriptor view has no filename. The P02 observer now compares every path-before/after field exactly, binds device/inode/size/owner/link-count/mtime to the descriptor, and compares its mode to that precise documented presentation. POSIX and non-executable-suffix mode mismatches still refuse. Pure modeled changed-field controls and a real nonexecuted `.EXE`-suffix file cover the boundary; these local tests are not Windows runtime acceptance. The inert cross-target plan test supplies only the tracked POSIX source-mode fact for a virtual Mac plan on a Windows host; production P01 mode/hash guards remain unchanged. See [CPython's pinned source](https://github.com/python/cpython/blob/v3.13.17/Modules/posixmodule.c#L1843).

The accepted P02 export adds one line to `crates/latexide-core/src/lib.rs`. Only `CANONICAL_LIB_SHA256` in `tests/fixtures/bibliography/binding_pins.rs` (under that crate) changes from `c1c9db1b3e53d65b199e26cdcb553d334d4df69869f0fccaaf24a5a643566e46` to the actual `50c143c8189d4f0252f19cd3008e734e95f543e4bc5f8fa4de496aa1e38dbe27`. Every oracle/provider/parser/DTO/Cargo/lock pin and all26 Rust test bodies/assertions remain unchanged. This one necessary source-hook metadata path expands the total publication diff from25 to26paths; it is not a P12 product/parser change or guard relaxation. The literal/hash delta is verified offline; actual Rust re-execution belongs to fresh-head hosted CI because the local2/2build allowance is exhausted.

Fresh own Python coordinator247/247PASS,0failure/error/skip,25.930s; the extra modeled controls are not new Rust cases. The prior own107Rust cohort remains the earlier exact product/image result, not re-execution of the pin change. Updated docs/diff and fresh current-head CI/formal review/thread resolution, protected expected-head squash and actual-main CI remain separate gates. No workflow/required-gate/skip-policy change, local compiler retry, GUI/app launch, OS configuration, peer/model, tracker/issue or worker-state write.

## PR211 review and source-bound CI selection — 2026-11-19

CodeRabbit review5972296101 on94f0f31 raised15threads. The exact bibliography hook pin and inert Windows virtual-Mac plan were already corrected at5bea838 and automatically resolved. The Windows path/fstat observer fix is qualified by that head's successful Windows runtime job. [Run44496212383](https://github.com/szotya/LaTeXIDE/actions/runs/44496212383) passed Ubuntu and Windows planning/runtime, but its Mac integrated check refused `P02 partial/foreign core selection` after489/489Rust PASS. This is a failed qualification, not successful integrated CI. Existing pipeline/recovery/VFS/compatibility tests reuse unqualified IDs such as `contract_v1_first_slice` and `review_focus_r1`; method names alone cannot select a P02 image. Both P01 normal paths now pass the actual bound image into P02 selection. Its source path selects the role first, then the complete exact role method set is required. Unknown sources do not become P02 through matching names; incomplete or foreign methods in a genuine P02 image still refuse.

The scoped review fixes retain the original transaction/refusal oracles. Workspace open validates the requested and canonical document IDs against the existing portable contract, names the offending path, and preserves the prior traversal/outside-root rejection. w01 still prepares a main.tex transaction after unsupported names are refused. Undo/redo bounds only the derived `undo:`/`redo:` presentation label at a UTF8 boundary and leaves each original history origin intact. w08 adds maximum ASCII/multibyte and legacy origin roundtrips, repeated undo/redo and disk-preservation checks. The VFS raw reader consumes at most `min(per-file cap, remaining aggregate bytes)+1`; a Mac reader regression covers growth after metadata admission, exact aggregate fit, per-file cap and exhausted budget. Sequential disk capture explicitly offers individually checked per-file observations, not a point-in-time workspace state. `complete` denotes bounded enumeration; analysis freshness does not grant edit/Save/compiler-input authority. The Runtime gate continues using retained-document transaction capture under its genuine owner lock. Single/multi UTF16 conversion now shares one helper while retaining distinct empty/document-count checks. Busy prepare/revalidate/single/multi commit assertions run synchronously before unlocking; the existing finite process watchdog catches blocking regressions, and elapsed time is diagnostic only.

The CI adapter rejects every standalone named outcome outside the exact discovered set, including balanced header/summary forgeries; FFI keeps its exact scoped P02 subset within the combined image. Retained discovery records/logs must be objects before field access, so null/list/string mutations become recorded rejections. Initial/final read-only validation and the verifier's final nested check compare the returned P02 proof SHA256 with the exact single registered proof artifact. Two late-reformat controls independently exercise that race boundary. The inventory-manifest mutation now starts from its own verified positive namespace. Every selected P02 shared/integrated plan cleans the six workspace packages before the Cargo test dependency, preserving the existing `fresh:false` artifact requirement even with a warm target. No cached-image acceptance, new ignore, command skip, selector/workflow/required-gate weakening, transport endpoint or product dependency is added. Six exact P02 source pins and the sole necessary F05 workspace pin follow these source bytes; all other pins remain intact.

The central contributor entry now uses `python3 integration/registry/verify.py --profile shared` (`python` on Windows) and documents all three required P02 fixture/nonce variables, including the prerequisite for historical platform-guide/raw Cargo commands. The test header and project skill point to this procedure. `CONTRIBUTING.md` is the sole additional documentation path, bringing the publication diff to27paths; P21/P22 native source, their guides and worker trees remain untouched.

Actual local validation:

```sh
python3 -m unittest discover -s tests/contracts -p 'test_p02_ci.py' -v
python3 integration/registry/probes.py unittest --suite coordinator --result <own-result>
git diff --check
```

The first focused Python adapter cohort32/32PASS,4.640s, preceded the review's Rust source changes. After final source pins, the full coordinator253/253PASS,0failure/error/skip,26.601s; its32P02 controls are inert Python evidence models. The printed retained-directory collision is an expected existing negative control, not a failed test. Generated-contract check73artifacts/44packages/308vectors PASS, development packages44/226requirements/0ownership conflicts PASS, documentation/repository-content/diff checks PASS. No local Rust build/test compilation was attempted:2/2build allowance remains consumed, and the prior107Rust cohort does not qualify these new source bytes. The new Rust regressions and changed code require the follow-up exact-head hosted matrix. Fresh formal CodeRabbit approval and all relevant resolved threads, protected expected-head squash, and actual-main CI remain subsequent gates. No GUI/app/AX/local TeX/model/peer/OS experiment, tracker/primary issue/global/worker write or frozen-input mutation.

## PR211 nested inventory and disposable-model review — 2026-11-19

Exact head `b5666266f2d05b014cb8c437d5bb76545df99634` passed [CI44500650194](https://github.com/szotya/LaTeXIDE/actions/runs/44500650194), including the required aggregate from GitHub Actions15368. Mac integrated Rust493/493 consists of491normal identities and2bound parent methods; Ubuntu311/311 and Windows282/282Rust PASS, with seam3/3 on each target. Mac/Ubuntu coordinator253/253PASS; Windows244PASS/9unchanged POSIX-only skips. Mac runtime/native build, IPC10/10, MCP1/1, schema1/1 and P18PDF4/4PASS; native controls173PASS/4existing opt-in skips. These are separate target runs and overlapping method sets, not an additive distinct-feature count. CodeRabbit check135479337448/app347564 succeeded, formal review5972973156 APPROVED that exact head, and all15 inline threads were resolved. Review5972971002 additionally posted three valid nonblocking outside-diff observations; approval did not make those disappear.

The P02 observer now compares the inventory binding again after parsing its JSON, while preserving the existing namespace-reference and parsed-content checks. A controlled semantic-preserving rewrite during the nested read previously returned current evidence with the old digest; it now refuses. All three earlier raw workspace command examples in the reusable parallel-development reference now state the three mandatory fresh caller-owned variables immediately beside the example and point to automatic shared-verifier provisioning. Each inert Python Model registers addCleanup immediately after exclusive directory creation. Its narrow PermissionError retry makes its own read-only marker writable for removal on Windows; other errors propagate. This teardown covers constructor/setup and assertion failures. It deletes only the newly created disposable model tree, not older retained cohorts, actual Rust fixtures/images/logs, the input packet or unrelated state.

Actual local commands, with separate own disposable fixture roots and retained output logs:

```sh
PYTHONPATH=tests/contracts python3 -m unittest test_p02_ci.P02Fixtures.test_inventory_reformat_during_nested_readback_refuses test_p02_ci.P02Fixtures.test_model_cleanup_handles_readonly_files_and_partial_setup -v
python3 integration/registry/probes.py unittest --suite coordinator --result <own-result>
git diff --check
```

Both focused controls gave expected RED against the prior adapter/model (2failures,0.197s: no inventory refusal and no teardown). After the fix both passed,0.635s. The full coordinator255/255PASS,0failure/error/skip,25.671s, now includes34P02 Python control methods using inert models. Original RED logs and their retained trees remain historical. No Rust source/pin changed; all16product/test bytes match b566626, with local product-build allowance still2/2consumed. New adapter/documentation/test bytes need a fresh normal PR-head CI and formal review. No new dependency/endpoint/native code, gate/skip weakening, local Rust/TeX/GUI/model/peer execution or tracker/primary issue/global/worker/frozen-input write. The publication diff remains27paths.


## UI69 lexical body-count source publication — 2026-11-20

The five-path frozen candidate is imported onto main `5b3a65a34f7204026c331fcc3fc225a781352892`: `AppearancePicker.swift`, `ThemeCatalog.swift`, `Chrome/WorkspaceStatusBar.swift`, new `Editor/LatexBodyCharacterCount.swift` and its XCTest file. All 555 frozen files match their receipt;553 canonical main blob identities and the exact five-path delta were checked. All 68 physical product inputs are byte-identical to the qualified product cohort. The existing UI56 `SourceCharacterCountCache`, raw presentation, defaults and source/history remain unchanged. No Runtime, manifest, dependency, workflow, gate, registry scope or unrelated owner change is included. Registered CI source pins do not cover these five Swift paths, so no pin change is needed.

The default remains complete raw source. The persisted `ide.characterCountMode` opt-in selects a bounded default-catcode lexical body count: supported text contributes extended grapheme clusters excluding Unicode whitespace; supported formatting preserves text, while comments, math, keys and metadata are omitted. Unknown constructs are partial; dynamic/malformed/over-budget input is unsupported. Both states withhold the precise number. Limits include1MiB source,64 nesting levels and bounded command length. The body cache retains one byte-exact source/revision/mode entry and is separate from UI56 raw caching. This is not TeX expansion or rendered/PDF text measurement.

The original exact own driver used `swift build --disable-sandbox --build-system native --jobs 1 --configuration debug --product LaTeXIDE -v`, with its recorded private package/scratch/cache/config/security paths and environment. One driver exited 0 and was reaped in 24.065606458 s; stdout reports product completion 16.46 s. The original runner wrapper exited 1 at its verbose source-argument qualifier because unquoted frontend paths contained spaces. That FAIL remains unchanged. The normal cfg(test)=false FFI SHA256 is `fe5fbc92b3b28863f6704a78fb147baf7f7dd54def82765ccf4e3f0fec1ebe56`; the arm64 MH_EXECUTE SHA256 is `2266ce8ed0c0c14e2fd17f970142ea4a583bb23239d5beb73592f88b8896ae23`. Neither archive nor image is copied into the publication tree. Local native allowance1/1 consumed,0remaining; this publication adds 0 local compiler/test-image drivers.

Read-only postprocessing used the saved `python3.14 -B <own-evidence-root>/metadata/qualify_recorded_responsefiles.v2.py` on retained artifacts. It follows the actual swiftc command at stdout8/14/1180 to each regular/nofollow quoted `@sources` file, then exact33Kit+1App+1Theme+generated-accessor membership, three maps,36arm64 objects and the final clang link at stdout1189 with that exact FFI archive and image. Missing/false/duplicate/outside sources or changed identities refuse. The separate metadata-v1 BLOCKED (`-target` versus the actual single `--target=`) and earlier report-name/hash harness error remain preserved. The new v2 changes only that target-form recognition and its separate output file; postqualification JSON SHA256 `13f0443eca24206a421cacf7c934aa63fa99751668af89df98e46e4e4264f4b0` is PASS. Actual verbose/response-file observations are not an independent kernel exec trace. The own134-entry relevant receipt is SHA256 `15547e2da101f47419e9dee1ffc4f8b450c273ec1391afea7a9f7f6104af9983`.

Twelve XCTest methods are included for lexical Unicode/whitespace/text/math/key/definition behavior, explicit failure status, bounds and cache keys; the product-only build and metadata cohorts did not execute them. Hosted discovery/execution, source/required check with its app identity, current-HEAD formal review/thread resolution, expected-HEAD protected squash and actual-main CI are separate publication gates, bound by the publisher receipt. The original I/O root cause remains UNRESOLVED. App/GUI/AX/TCC, live UserDefaults restart/typing, signing validation, Windows/Linux native and full#69/release acceptance remain UNRUN/open; no issue/tracker closure follows.


## UI69 PR243 parser review — 2026-11-20

CodeRabbit review on9a5ffd8 requested three valid correctness changes in the existing allowed body parser/test paths. Opaque groups now carry the caller depth and check the combined budget immediately and on every nested opening; math braces and environment stacks also retain enclosing depth. Exactly64 balanced groups remain supported, while a65th opaque/group/environment level withholds the number. The line-break control consumes an optional star and one optional length, retaining following literal brackets; linebreak accepts only one simple strength0–4 argument and refuses unsupported syntax. The LaTeX kernel documents these spacing forms in [ltspace.dtx](https://raw.githubusercontent.com/latex3/latex2e/develop/base/ltspace.dtx).

Four new public-API methods cover opaque/optional arguments at the combined64/65 boundary, outer math/environment budgets, starred/plain/length line breaks, valid strengths and malformed strengths. The original12 methods remain,16 XCTest wrappers total. These regressions were not executed locally against either old or new code: local native/compiler/test-image allowance remains0 and no RED/GREEN runtime claim is made. Current parser SHA256 `920c1c0d4e938f3f8d53d86f83ca5b749c7da373c3ee5e039772cb37c89b0c41`; current test SHA256 `9676f342d9e6e4484d5207e73ca8f7dfc4f0ca4b49d9920e36a2c51b2f5b2599`. UI56 raw source, the other three UI integration paths, Rust/C ABI, manifests and dependency/gate policy remain unchanged.

The frozen product-build/postqualification remains historical and does not qualify these changed parser/test bytes. The minimum new qualification recipe is the normal exact new-HEAD hosted Source and contract checks: fresh integrated Mac runtime/normalFFI/native test image, actual discovery and all16 body cases plus the retained native cohort and exact existing skips. Its commit/source/binary/argv/result bindings replace reliance on the old image; no new local native driver is requested or run.

The initial PR CI run44722771343/job136242513801 passed491 Cargo cases and255 Python coordinator cases but the separate P01/P18 proof phase failed with Missing/stale P18 invocation proof. Native build/controls were dependency-UNRUN, not PASS. The full failure log and original review are retained in the publisher ownroot; no Actions artifact existed for the unprinted normal-phase child logs. Read-only inspection found the existing normal invoke default10s, but the exposed log does not prove a timeout or the exact child cause. No P01/P18 implementation, refusal, budget, workflow or required-gate change was made. The source review fix creates the next necessary hosted run; avoid replaying the superseded old HEAD just for new UI evidence. Parent#69, GUI/AX/restart/signing/platform/release and original I/O-cause boundaries remain open/unrun as above.


## UI69 PR243 literal-length review — 2026-11-20

The follow-up review correctly found that an opaque optional line-break length hid unknown/dynamic commands. The existing two parser/test paths now validate a supported literal dimension: a signed decimal with dot/comma, ASCII trivia and one supported lowercase unit. Comments are ignored with their line ending; no macro is expanded. Unknown control words retain partial status, dynamic/definition controls are unsupported, and malformed/unsupported literal expressions withhold the number. The caller nesting budget and existing source/command bounds still apply. The cited LaTeX kernel spacing contract remains the semantic reference above.

Two new public-API methods cover both plain/starred controls with input/mystery expressions, command-free literal lengths, comments hiding a dynamic-looking string, supported signed/decimal/unit/trivia forms and rejected empty/malformed/glue expressions. The original 16 methods remain, 18 XCTest wrappers total. Local Swift/Rust/test execution is still 0; new runtime validation belongs to the next exact-HEAD hosted integrated normal-FFI/native build/discovery/unfiltered-controls cohort. The historical2266 image and the successful301aace image are not reused as qualification of the changed bytes.

The prior301aace run44725878587 completed all7 required workflow jobs successfully. Its Mac integrated source digest is `0320026d93eb282ef51712353ccea5662111963a26df415a7aa62b9259b76a41`:255 Python PASS; Rust summary493 PASS (including its separately bound parent/cohort semantics); native193 cases,189 PASS,4 exact existing skips,0failure/error. These are distinct suite/cohort counts, not additional product requirements or a sum with the next run. The required aggregate used GitHub Actions15368. CodeRabbit had one remaining actionable length finding despite its successful check; that formal review blocked merge and is addressed here. No bypass, workflow/required-gate/P01/P18 policy change or replay of the superseded old HEAD was used. The original initial Missing/stale P18 invocation proof failure is preserved and its cause remains unproven; it did not reproduce in the next necessary source CI. GUI/AX/TCC, live restart/signing, Windows/Linux native and full#69/release acceptance remain open.

## P12 Runtime bibliography rename-apply integration — 2026-11-25

The reviewed slice composes onto main df8331d7b8526f52f6615af23a2973b4676414d7
without a wholesale private-tree import. Main555 and proposed564 source custody
were verified. The exact14-path delta contains9new Rust modules and5modifications.
Three SOURCE_PINS literals track existing runtime.rs/transactions/mod.rs hook
bytes; all other registry AST remains unchanged. Eight producer test bodies are
byte-identical; their separate test-only helper retains explicit producer context
or generates a fresh random nonce under temp_dir for ordinary libtest.

Core adapters preserve canonical bibliography parsing, exact source/old-text and
scalar-safe UTF16 anchors, complete target validation and existing Workspace/edit
bounds. The internal Runtime apply token retains a Weak owner, immutable preview
and retained capture. Every attempt consumes it, including foreign/busy/gone
refusals. Final source/context/revision/generation/ABA checks and one shared
in-memory history group share the actual owner guard; actual Runtime Undo/Redo
is exercised. Dirty Unicode/BOM/CRLF, same-metadata disk changes, stale/context,
duplicate/collision/closed/missing targets, contention, teardown and quota
refusals are covered. Explicit Save, public C ABI/Session/UI transport, Runtime-close,
Save/VFS and additional cross-file diagnostics are separate.

Actual local command, once:

cargo build --package latexide-ffi --lib --tests --offline --locked --jobs=1 --message-format=json --verbose

Cargo exit0,18.022046584s, wait/reaped. Fresh normal cfg(test)=false Core/FFI
and a separate cfg(test)=true FFI image were built. Normal/test FFI link the same
new normal Core rlib; actual compiler argv/CWD/source manifest, dep-info and
binary mode/size/hash bindings were retained. Normal Core SHA256
fde5337414670497bd26ddd3bd2bc8062989b0f9d1694cd232dc0011547798ad;
normal FFI archive d8021087cb5952c7ac91113eca449968efe006e081680d07c5cf2ab433207060;
executed test image bbc347b288d2d909494007ebd50ed77c9ca2dbcdb6b674e3fc5baa09219cd34c.
The normal archive itself was not executed. Build1/1consumed; no new local
Cargo/compiler/link/version invocation followed.

The original own qualifier incorrectly required every dependency probe exit0.
Its ERROR/STOP remains. A first metadata correction also stopped on an own wrong
assumption that probe OUT_DIR identifies the executable build-script directory.
The specifically authorized data correction reads exact recorded source paths and
Cargo artifact src_path/filenames. Only the pinned proc-macro2 1.0.107
proc_macro_span feature probe exit1 is classified separately. All other48
recorded compiler/linker wrappers exited0 and all49 were reaped. No generic
ignore, skip-list, policy, required-gate or authentication relaxation is included.
Own metadata errors and prior receipt-path/copy-mode corrections stay separate
from product outcomes.

One --list --format=terse discovery on the unchanged image found118methods.
Each of the eight exact runtime::bibliography::rename_preview::rename_apply::tests
ra01 through ra08 methods ran once with --exact --show-output --test-threads=1,
max10s/process, P12_ROOT/P12_NONCE absent and a fresh own T9 TMPDIR.
Result8/8PASS,0FAIL/ERROR/ignored/selected-UNRUN/retry;110unique other methods
unselected,117siblings filtered per exact process. Seventeen fresh physical
fixture contexts retain independent nonce/path/raw-output bindings. Maximum
observed process duration0.105359s. Exact leases were released after own
processes were waited/reaped; gate configuration unchanged.

This is the publisher's first main-default-fixture cohort, separate from historical
producer8 and independent reviewer12. Same Mac/toolchain and retained test
authorship limit independence; SDK38/OS containment is unqualified.
No full local workspace, TeX, Swift, GUI/AX/TCC/VoiceOver, live app, native
Windows/Linux, security or release execution occurred. Exact-HEAD hosted CI,
formal review/all conversations, protected expected-HEAD squash and actual-main
push CI remain separate gates. Full#13 stays open.

## PR269 bibliography Runtime platform controls — 2026-11-26

The exact approved 21-path source was published as commit `abfef3a91b3cef0ffff8a956bc7c3cca747359db`, tree `1dd2abc3048ac29c9e4cc2b3acd846164ab4b9b6`, over main `df8331d7b8526f52f6615af23a2973b4676414d7`; the tested private HEAD `09c9f46e` and all local raw/images remain separate and unchanged. PR269's first run [45799812273](https://github.com/szotya/LaTeXIDE/actions/runs/45799812273) passed both Planning/Python matrix jobs and the Mac integrated job. The Mac verifier reported 501 Rust workspace, 3 seam, 4 PDF, 255 coordinator Python, 12 tool, 10 IPC, 1 MCP and 1 schema-control PASS; native XCTest reported 195 total, 191 PASS and 4 unchanged named SKIP. The ordinary hosted integration-queue step passed; the earlier private Cargo-driver launcher FAIL remains historical.

Windows and Ubuntu Rust jobs failed in the eight new `ra01`–`ra08` positive Runtime controls. Each FFI image reported 67 PASS/8 FAIL; the workspace stopped before later dependent checks. Windows' partial workspace summary was 282 PASS/8 FAIL, not a complete successful cohort. The actual error was `analysis_outside_root`, from `workspace_analysis_capture` calling the existing production `services/vfs/filesystem.rs` non-Mac implementation, which deliberately refuses `root_identity` and capture. This is a test/platform-contract mismatch, not evidence of a portable successful analysis implementation. The original failed jobs/logs are preserved.

The follow-up only changes the bibliography Runtime test file and this handoff/ledger/skill guidance. All eight positive test bodies remain on macOS. Two named non-Mac tests call the real `Runtime::new`/Workspace/preview path and require the exact production refusal before an apply token exists. They verify clean fully/partially open workspaces and dirty Unicode/physical BOM/CRLF data with unchanged memory, revision/history and disk. No ignore, successful model producer, platform/VFS implementation, gate/parser/skip allowlist or pin relaxation is added. The maintained source parser records eight selected Mac methods versus two selected non-Mac refusal methods; that read-only source audit is not native execution.

This correction is a necessary in-scope CI fix under the exact-payload publication authorization. No local Cargo, Swift, full-workspace or GUI replay is used for it; the consumed local four Cargo phases/one PDF Swift build remain consumed. The corrected commit must receive its own hosted builds and actual Windows/Ubuntu refusal executions plus the unchanged Mac positive cohort. At this source-writing point those new runs are UNRUN; first-head Mac PASS cannot be relabelled onto the follow-up. Formal review, resolved conversations, exact required-check app, fresh base, expected-HEAD squash and actual-main CI remain publication gates. Full issue13, native Windows11/Linux GUI, AX/SEC and release acceptance remain open.

## PR269 six review corrections — 2026-11-26

CodeRabbit's first formal review on public `abfef3a9` requested six changes. Its test/platform finding is implemented by `8abb93770608c9a52a1fa616e95e48508e740a62`; [run45803731485](https://github.com/szotya/LaTeXIDE/actions/runs/45803731485) gave7/7ActionsSUCCESS on that exact HEAD. The CodeRabbit check completed successfully, while the formal review remained CHANGES_REQUESTED with six unresolved threads; check success is not approval or conversation resolution.

The remaining source corrections are narrowly bound to those comments. Citation apply validates its original full analysis capture once, then selects the canonical winner from the same immutable bound projection under the same exclusive Workspace borrow. Source revision/digest/old-token and winner checks remain. It no longer constructs and reparses a fresh bibliography merely to revalidate the original capture again. Rename preparation/commit sort endpoints per file, advance one scalar-safe UTF16/line/column cursor, keep exact digest/revision/old-text checks and pass those validated positions into the batch builder. Preparation also projects the validated edits and uses the retained owner's physical BOM/line-ending metadata with the shared normal Document encoder to enforce the encoded1MiB ceiling before issuing a token; apply still repeats the encoded-size guard.

The binary-asset finding uses its documented text-only alternative. P04's complete filesystem producer still reads all regular files and refuses unsupported binary/non-text content. Core and internal Runtime bibliography entry points explain that root requirement and annotate the existing analysis_incomplete error with the unsupported-asset class and original producer refusal. The frozen producer does not expose the offending path through that error API, so no exact-file diagnostic is claimed. No second directory scan, weaker filesystem fallback, invented successful projection, P04/Workspace source/pin update or new wire field is introduced. Exact per-file capture diagnostics remain a separate producer enhancement.

The content scanner now rejects an empty HEAD inventory in tracked mode, while a staged ACMR delta may be empty for a deletion-only change. Genuine Git roots and Git command failures remain mandatory in both modes. The new targeted unittest first reproduced one expected RED failure; after the one-line scanner correction, all7affectedsource-copy controls passed with0failure/error/skip. A separate private actual Git repository reproduced the old empty_git_candidate refusal, then accepted the corrected zero-content staged delta and still scanned the retained HEAD's one blob. These are focused Python/actual-Git controls, not Runtime or full-CI qualification.

Four additional Mac-only normal-Core/actual-Runtime controls are prepared: 999tail citations after a900KiB/astral prefix plus one declaration (1000edits total and shared Undo); ordinary citation completion plus observed source/canonical-winner refusal; PNG whole-capture refusal with the text-only diagnostic and unchanged state; and over/at-limit physical BOM size preflight. The existing eight positive Mac controls remain, alongside the two actual non-Mac whole-refusal controls. No new local Rust/Swift build has yet run at this source-writing point. The next isolated validation is a normal Core/FFI build, a separate FFI libtest image build and these twelve affected/new named Mac controls, each bounded to10s; full local workspace, native GUI/AX and live app remain outside scope. Prior local4Cargo phases/1PDFSwift build remain consumed and their evidence is not relabelled as this new source.

The source change in document.rs factors the existing encoder for reuse; it adds no document store or authority. All mandatory P01/P02/F05 source-pin literals, quota/skip/parser policy, OneRuntime, revision/generation/ABA/UTF16, explicit Save and shared Undo contracts remain. Source, normal library, testimage, fixture/nonce, selection and raw exits must be bound to the new candidate. Subsequent documentation-only commits and the published HEAD need explicit identity separation from any earlier local build; hosted CI/formal review/resolved conversations/protected expected-HEAD squash and actual-main CI are required. Same-host evidence is not independent OS/toolchain or OS-atomic/signed immutability. Full issue13/nativeWindows/Linux/GUI/AX/SEC/release acceptance stays open.

## PR269 review local qualification — 2026-11-26

The scoped review source `2b970d522280554c9a9a4c90655d8f468e6b6e8e` (tree `f200cda62bee0e75cf968f1d29dae8adc94415d7`) passed its targeted local qualification. A subsequent documentation-only child records this result; it does not rename the local image as a fresh execution of the published child.

Actual Cargo selections were `cargo build -p latexide-ffi --locked --offline --jobs 1 --target-dir <isolated-target> --message-format=json` and `cargo test -p latexide-ffi --lib --no-run --locked --offline --jobs 1 --target-dir <isolated-target> --message-format=json`. The placeholder denotes the own external target directory recorded in private raw receipts, not a shared target. The normal Core and FFI artifacts had profile.test=false and fresh=false. The separate FFI unitimage had profile.test=true and fresh=false, linking the exact current normal Core rlib. Compiler arguments, dep-info, current source modes/hashes, library/image hashes and raw exits are bound. All real compilation/link calls succeeded; only the exact locked proc-macro2 negative feature probe and its forwarding wrapper are classified separately by source/build-script/Cargo caller/argv/wait-reap identity.

The image's retained all/ignored discovery contained122unique methods and0ignored. The source-bound partition is67P02 methods,43existing PR68/recovery methods and12bibliography methods. Only the12bibliography methods were executed here, each once with `--exact <method> --test-threads=1 --show-output` and a10s bound. All12PASS;0FAIL/ERROR/TIMEOUT/ignored/UNRUN among those selected. Each exact run reports121filtered; the110unique unselected methods are not claimed PASS and filtered counts are not added across cases. The original default std fixture helper generated fresh exclusive random-nonce contexts under the own TMPDIR; P12_ROOT/P12_NONCE were absent. Physical file/nonce/observation/raw bindings and unchanged-image/source readbacks are retained. The new1000-edit/900KiB-prefix control is correctness evidence, not a latency acceptance result.

Before compilation, the private clone's0600/0700 modes triggered the strict source catalog. They were corrected to the actual committed0644/0755 Git modes; no byte or pin literal changed. After successful builds/listing, the first summary expected79methods and omitted43existing recovery methods. The correction compares the complete122-name source-derived set with the already retained raw discovery; no second discovery or case replay was used. A later own dep-info locator initially used Cargo's top-level FFI artifact directory; the final reader uses the recorded compiler out-dir/crate-name/extra-filename instead. These metadataERRORs remain separate from the twelve successful Runtime methods.

The staged-deletion fix separately produced one expected pre-fix RED and7/7affectedPythonPASS, plus a real private Git fixture that accepts zero ACMR content while still scanning the retained HEAD blob. The six earlier Git-context controls and independent P09 inert review remain historical cohorts with their original source/hunk boundaries.

The two new Cargo phases bring the task's lifetime phase count to6; the old4phases/1headlessPDFSwiftbuild and all original FAILs remain consumed/preserved. No new full-workspace, TeX, Swift/native GUI, AX/TCC or live app build/execution was added. Both exact T9 leases were released and owned children waited/reaped. Same host/toolchain, original provider authorship and publisher-authored regressions are explicit; read/hash does not establish OS-atomic/signed immutability or a complete SDK/OS closure. The next gate is fresh hosted execution and formal review on the exact public HEAD, resolved conversations, fresh strict required-check app/base, protected expected-HEAD squash and actual-main CI. Native Windows/Linux feature/GUI, public bibliography transport, full issue13, SEC/AX and release acceptance remain separate.

## PR269 normal Document position resolution — 2026-11-26


PR269 normal-image follow-up, 2026-11-26: the e3d5a122 hosted Mac Cargo phase completed503normal methods with exit0, but subsequent qualification failed with a missing libtest terminal summary; its dependent gates remainedUNRUN. The FFI Cargo partition took10.18s against the unchanged10s normal-image qualification bound, which is a timeout hypothesis rather than a retained exact child-status proof. Normal Document multi-edit preparation still resolved each Position by scanning from the beginning. The current follow-up resolves all requested original coordinates in one ordered pass and preserves input-order position/replacement errors, overlap, encoding and quota guards. A differential unit control compares every cached offset/error against the unchanged public byte_offset method on empty/multiline/astral/invalid inputs. The1000-edit/900KiB Runtime regression now places all citations on one line, strengthening coverage of normal column resolution; no assertion, timeout, pin or skip rule is relaxed. New normal-library/image and affected-control validation isUNRUN at this source-writing point; earlier source/results remain historical.

PR269 unit-carrier correction, 2026-11-26: the first normal-position candidate c311eab2 built normal Core/FFI successfully, but its separate Core libtest build failed on two new unwrap_err calls because the existing Patch success type does not implement Debug. No selected method ran; all13 remainedUNRUN. The correction uses err().expect for those two assertions and adds no Debug implementation or product behavior change. The failed build and first source/image/raw remain preserved. The task has consumed8Cargo phases so far, including this failure; two necessary corrected-source targeted phases are planned, with no timeout/assertion/pin/skip relaxation. Corrected-source execution isUNRUN here.

PR269 Core fixture correction, 2026-11-26: candidate e2fbad03 completed both targeted normal-library/Core+FFI unitimage Cargo phases successfully. Its first differential Core unit failed before checking offsets because Document::load requires an existing file identity. All12Runtime methods remainedUNRUN. The corrected cfg(test) carrier creates exclusive retained files under its caller TMPDIR, with POSIX0700directory/0600files where supported. Its timestamp/PID fixture label is not an authentication token or a Windows ACL claim. No oracle, production code, pin or timeout changes. Only one new Core-libtest Cargo phase and the affected differential retry are needed; the already compiled byte-unchanged e2fbad03 normal Core/FFI component may perform its twelve still-first Runtime invocations. These are two explicitly identified local source cohorts; a later exact public HEAD still requires complete hosted CI/review. Ten prior Cargo phases and both first failures remain preserved.

## PR269 normal-position follow-up qualification — 2026-11-26

The failed public run45811918855 on e3d5a122 is preserved: its normal Cargo process exited0 with503normal methods, while the subsequent qualification reported a missing libtest terminal summary and left parent/dependent gatesUNRUN. The122-method FFI Cargo partition took10.18s; P01's unchanged normal-image bound is10s. A timeout is a source/log-based hypothesis because that failed child's detailed artifact was not retained. It is not rewritten as a proven process status or a successful full gate.

Normal Document preparation independently had repeated per-edit line/column prefix scans. The correction sorts the original requested coordinates, advances per-line scalar cursors once, stores each offset/failure by its original input index, and retains start/end/replacement error precedence. Missing-line versus invalid-column/split-surrogate messages, overlap, physical BOM/CRLF encoding and file/edit quotas remain. The unchanged public byte_offset method supplies a differential oracle over empty/multiline/astral/invalid coordinates and error precedence. The large-prefix Runtime case retains1000edits,900KiB and an astral scalar, and now puts all citations on the same line. No assertion or time limit was removed.

Two current local cohorts are explicit. Normal Core/FFI and both unitimages were built with exit0 on source `e2fbad03d1cda50b5a8a6f12d3b757df8e362a55` using `cargo build -p latexide-ffi --locked --offline --jobs 1 --target-dir <isolated-target> --message-format=json` and `cargo test -p latexide-core -p latexide-ffi --lib --no-run --locked --offline --jobs 1 --target-dir <isolated-target> --message-format=json`. That Core unit's first own fixture failed before checking offsets because it lacked a real file identity. The corrected carrier source `72631ab4fb22c50e19d60af78fed907a580e9a23` only changes cfg(test) fixture setup and documentation; its normal Document body and all other product code/config are byte-identical. Only `cargo test -p latexide-core --lib --no-run --locked --offline --jobs 1 --target-dir <new-isolated-target> --message-format=json` was needed for the corrected carrier. Placeholders denote the actual external own paths retained in private receipts, not shared cache targets.

The corrected Core differential test PASS uses exclusive retained files under its caller TMPDIR, with POSIX0700/0600where supported; its PID/timestamp label is not an authentication token or a Windows ACL proof. The still-first twelve actual-Runtime controls PASS on the unchanged earlier normal Core/FFI component. Each ran once with `--exact <method> --test-threads=1 --show-output` and the unchanged10s bound. Source, library, actual compiler argv/dep-info, image, fixture/nonce and raw/exit bindings are retained separately. The Core image has17methods/1selected/16unselected; FFI has122/12/110. All selected outcomes are positive with0failure/error/timeout/ignored/unrun. Unselected methods are not PASS, and per-case filtered counts are not added. The final whole public source has not been relabelled as a fresh local full-gate run.

The first new carrier had two E0277 errors from unwrap_err's Debug requirement on the existing Patch success type; that compilation and source remain failed evidence. err().expect fixes only the test extraction. The next real fixture failure is separately retained. Lifetime Cargo phases are11, including both failures; the final fixture round uses one Core-only phase and no new normal FFI, Swift, TeX, GUI or full-workspace replay. Exact leases are released and owned children reaped. The7affectedPython controls/actual-Git counterexample are a byte-matching earlier component result, not a fresh replay on this source. Pins, parser/oracle, quota, skip and required gates remain unchanged.

The public follow-up is one fresh versionable commit over e3d5a122, excluding private intermediate commit history, raw logs, paths, caches and images. Fresh exact-HEAD hosted CI/formal review/conversations, fresh strict required app/base, protected expected-HEAD squash and actual-main CI remain required. Same-host/toolchain and original provider/publisher regression authorship are explicit. Read/hash is not OS-atomic/signed immutability. Native Windows/Linux feature or GUI, transport, full issue13, AX/SEC and release acceptance remain separate.

PR269 P01 normal-observation failure preservation, 2026-11-26: a205da40/run45829151091 retained504normal Cargo PASS with exit0, but the required Mac gate failed with Missing/unknownF05namespaceproof and dependent gatesUNRUN. The FFI Cargo partition took14.31s. No exact failed-child status was retained, so this remains distinct from a proven timeout. Two new synthetic Python regression methods reproduce3expectedREDassertions: timed-out/nonzero normal records must be rejected before namespace revalidation, and a recorded capture error must keep its original cause. The validator now performs the unchanged command/status/finite-time/log binding before namespace readers, rejects any earlier recorded P18/F05/P02capture error and includes the original normal phase/status/exit/timeout/duration in process-failure diagnostics. No command,10sbound,nonce/source/image/hash/counter/namespace field or required gate is relaxed. Corrected-source maintainedPlanning/Python isUNRUN here; there is no new Rust/Swift/TeX/GUI run and11consumedCargo phases stay consumed.

## PR269 P01 normal-result validation — 2026-11-26

The a205da40 Mac job139941078373/run45829151091 is retained as FAIL:504normal Cargo methods passed with exit0, but subsequent qualification reported Missing/unknownF05namespaceproof and left dependent gatesUNRUN. Its FFI Cargo partition took14.31s; the failed normal child's exact status was not retained. Windows/Ubuntu and formal review passed on that HEAD, with six resolved original threads; they do not override the required Mac failure.

normal_observation previously attempted namespace revalidation before checking the actual child result, and ignored previously recorded capture-error fields. A secondary missing namespace could mask the first timeout/nonzero/capture cause. The correction moves the same command/status/finite-time/log binding ahead of namespace readers, rejects recorded P18/F05/P02capture errors and includes phase/status/exit/timed_out/duration in process-failure diagnostics. Every existing success, source/nonce/image/namespace/hash/count and10sbound remains; this adds fail-closed handling rather than accepting a partial proof.

Two added methods in tests/contracts/test_p01_ci.py use the existing explicitly synthetic F05 model: timed-out/nonzero records and a failed inventory capture must retain the original cause before a secondary namespace reader is called. The unchanged validator gave3expectedassertionFAIL across those2methods,0ERROR. On current own HEAD `69b1087691c291dcae44d5ed24fcc709d18ccd2e` (tree `60b7d7d36ed72cf62a7a2549b9215a145a55e293`), the maintained command `python -B integration/registry/verify.py --profile structure --timeout 300 --output <own-report>` passed257coordinator contracts, and `python -B -m unittest discover -s tests -p 'test_*.py'` passed13root methods. The new methods are already included in257. Exact own paths, source/HEAD/index, selected names, command/process/raw/exit and released lease are retained privately; placeholders avoid developer-specific paths in reusable guidance.

The own result reader initially expected12root methods and used an overescaped digit pattern. Its metadataERROR and positive command raw remain separate. Current-HEAD AST enumeration and standard unittest discovery bind the same13methods; no test was replayed to repair the reader. Source565file kind/mode/size/hash plus HEAD/index are rechecked after execution, with owned children closed. Synthetic validator results are not actual Rust Runtime qualification. There is0newCargo/Rust/Swift/TeX/GUI build; the lifetime11Cargo count and earlier12normalRuntime/1Coreunit source cohorts stay distinct. No previous public FAIL is relabelled PASS.

The public delta now has23paths, including the necessary maintained P01 regression file; product Rust and Rust-test bytes are unchanged from a205da40. A fresh published-HEAD full CI/formal review/conversation/base/required-app gate is mandatory before protected expected-HEAD squash, then actual-main CI. Same-host/toolchain and provider/harness authorship limits remain; no OS-atomic/signed immutability, native Windows/Linux/GUI/AX/SEC/release or full issue13 acceptance is asserted.

PR269 normal contracts build profile, 2026-11-26: the strict P01 fix exposed the actual 0a50fc5a/run45833603206 Mac failure: normal-15 timed_out=True, exit-9, duration10033ms, after504normal Cargo methods had passed. Earlier missing-summary/F05proof errors remain historical. Recorded normal compilation used Core opt2 but contracts opt0, both with debug_assertions=true and overflow_checks=true. Existing contracts/common.rs performs scalar UTF16 boundary traversal on the synchronous normal transaction path. The candidate extends the existing dev package opt2 setting to this existing dependency, retaining debug symbols/assertions/overflow checks and the10snormal-image bound. No dependency, code algorithm, wire/schema, quota, source pin, skip or required gate changes. Fresh normal-library/unitimage and13affectedcontrol qualification isUNRUN at this source-writing point. Prior11Cargo phases remain consumed; two necessary new targeted phases are planned, not a budget reset.

## PR269 normal contracts profile qualification — 2026-11-26

The strict P01 validator exposed the original normal-15 process status on public0a50fc5a/run45833603206: timed_out=True,exit-9,duration10033ms.504normal Cargo methods had passed, but dependent gates remainedUNRUN. Earlier masked namespace/missing-summary failures remain unchanged. Actual prior normal compilation used Core opt2 and contracts opt0, with debug/overflow checks enabled. The existing contracts scalar UTF-16 validation runs on the synchronous normal transaction path.

Cargo.toml now applies the same existing package-specific dev opt2 policy to the existing contracts crate. No dependency, source algorithm, ABI/wire/schema, source pin, fixture authority, quota, timeout, assertion, ignored/skip or required policy changes. The normal FFI profile otherwise remains opt0. Actual compiler artifacts for normal Core/contracts and the separate Core-unit carrier bind opt2,debuginfo2,debug_assertions=true,overflow_checks=true. Cargo pipelined Core compilation consumes the exact contracts rmeta whose sibling rlib is emitted by that same normal compiler artifact; normal FFI and its unitimage link that rlib, and FFI unitimage links the exact normal Core rlib.

On own source HEAD `edfa9240825184fb56f36421529f28d5d24458bc` (tree `82a3288db95c96b47efd531a40be8e06c23d3af5`), `cargo build -p latexide-ffi --locked --offline --jobs 1` and `cargo test -p latexide-core -p latexide-ffi --lib --no-run --locked --offline --jobs 1` completed successfully in an isolated target. The two necessary new phases bring the cumulative Cargo count from11to13; old phases and failures are not reset. Fresh actual images discovered17Core/122FFI methods with zero ignored. Exactly1Core differential plus12normal-Core-linked Runtime methods passed as first invocations, each under the unchanged10sbound. The Core unit compares batch offsets/error precedence against the unchanged individual resolver. Runtime checks include the900KiB-prefix/same-line999citations batch, source/winner staleness, binary-capture diagnostic and encoded-BOM boundary. The remaining16Core/110FFI methods are unselected, not PASS. No fullworkspace, Swift, TeX or GUI build was added.

The first own metadata reader incorrectly demanded rlib rather than Cargo's actual pipelined rmeta during normal Core compilation. A continuation then retained an empty-target prebuild guard, which was incompatible with admission of the already built images. Both pre-test ERROR records and original scripts are preserved. The corrected reader binds complete existing-image inventory, frozen successful Cargo records, exact compiler callers/artifacts and source identity without another build or test replay. The precise locked proc-macro2 negative feature probe remains separately classified; all actual product compiler/linker calls require exit0 and wait/reap. No generic exit1 exception is introduced.

Source565files plus HEAD/index and normal library/unitimage/raw/exit/fixture/selection bindings were rechecked; the exact own lease was released and owned children joined. The earlier257coordinator/13root Python cohort remains separately source-bound and is not relabelled current. Documentation-only overlays follow this local qualification; every new published HEAD needs complete hosted platform CI, formal exact-HEAD review, resolved conversations and fresh strict base/required-app protection before expected-HEAD squash, then actual-main CI. Same-host/toolchain and original provider/harness authorship limits remain. No OS-atomic/signed immutability, native Windows/Linux feature, GUI/AX/SEC/release or full issue13 acceptance is asserted.

PR269 Cargo pin-context compatibility, 2026-11-26: public9d8a4e2b/run45837615982 passed25/26bibliography checks but binding_04 correctly rejected the previous complete-root-Cargo digest after the intentional contracts dev-profile change. The new literal comes from the frozen published24path manifest plus authenticated immutable GitHub Cargo blob/commit and actual CI-caller HEAD, not runtime provider output. Its only semantic difference from caller-pinned CI20 Cargo is the existing contracts dev opt2 policy; all other fields and the other9pin literals remain unchanged. Only ROOT_CARGO_SHA256 is updated; no oracle/parser/provider/contract, assertion, skip or10sbound changes. Corrected target qualification isUNRUN at this source-writing point;13prior Cargo phases remain consumed and1necessary affected-target phase is planned.

## PR269 complete-Cargo source-pin compatibility — 2026-11-26

On public9d8a4e2b/run45837615982 the bibliography target correctly rejected the complete rootCargo digest at binding_04_canonical_library_hook_and_cargo:25PASS/1FAIL/0ignored. Both Mac and Ubuntu first failures remain retained. This is distinct from the preceding0a50normal-15 timeout and is not a fullCI success.

Only ROOT_CARGO_SHA256 changes from bd05c6527cc067ac8e194ff4ca4d8c54ab653606c336912d97cfd9da712f063f to0a47f3af2f90c21b9111b65ffa097772d15bcfb12cd29d454c06e4c501cb5cac. The replacement comes from the already frozen24path public manifest and authenticated immutable GitHub Cargo blob/commit plus the actual CI caller's9d8a4e2bHEAD. The old digest remains bound to the original external caller-pinned CI20 receipt. TOML comparison proves the only semantic delta is the existing contracts dev package opt2 entry; all other manifest fields and9other literals are unchanged. Runtime/provider/parser/golden output does not generate the expected digest. The whole-file Cargo guard, oracle/parser/provider/contract pins, assertions, discovery/ignored/filtered counts and10sbound remain intact.

On own source `838a1e0cf19dde57170f9a88cb20d7466f122ad1` (tree `72b2f673acc987b9c6d32e9a7f2af36b0c9cdfb9`), the targeted command `cargo test -p latexide-core --test bibliography_contract --no-run --locked --offline --jobs 1` builds fresh normalCore/contracts plus the genuine canonical integration-test image. Its first attempt stopped before real rustc because the private wrapper did not admit the new exact phase label. The originalCargo101/raw/script remain. The corrected wrapper admits only this specific normal-library/canonical-test phase, preserving exact callers, artifact/source/tool hashes, compiler exits, debug/overflow checks and process joining. One necessary corrected attempt succeeds; lifetime attempts increase from13to15, not a reset.

Actual discovery found26unique/0ignored. Only the affected `binding_04_canonical_library_hook_and_cargo` was executed, once after correction, with exit0 and the unchanged10sbound; the other25methods are unselected, not PASS. Source565/HEAD/index plus normal library/testimage/raw/exit bindings were rechecked; exact own lease released and owned children joined. Earlier12normalRuntime+1Coreunit onedfa9240 and257+13Python on69b10876 remain separate source cohorts, with unchanged production Rust/Cargo bytes but no replay claim. The public versionable tree adds only documentation overlays after this qualification. New exact-HEAD hosted CI, formal review, resolved conversations and strict fresh base/app checks are required before protected squash, then actual-main CI. No GUI/native Windows/Linux feature, AX/SEC/release or full issue13 acceptance is asserted.


UI69 maintained Store workflow tests — 2026-11-26: import only `StoreBodyCharacterCountWorkflowTests.swift` and `StoreWorkflowSupport.swift` into `LaTeXIDEKitTests`. Frozen producer evidence on `df8331d7b8526f52f6615af23a2973b4676414d7`: targeted Store6 6/6 PASS, C03 all13 literal oracles; a separate complete30-source test target compiled/linked in18.511s but its image was not run. P23 accepted the unchanged two-file source/artifact scope with zero findings and zero reviewer native runs. Publication uses fresh main `b6534625552ce9ed474a7aed66db3afc5c481221`, whose native tree and exposed FFI bindings match the tested base; closed PR269 Rust changes remain. Publisher local native build/discovery/test is0. Fresh exact-HEAD hosted CI/review remains required; rendered C04, live app, AX/TCC, speech, Windows/Linux feature, SEC and release remainUNRUN.


PR270 review corrections — 2026-11-26: the initial2176d630 hosted integrated run passed506qualified Rust and197native controls with4existing named skips; its successful CI export includes aggregate counts, not per-method stdout. Three scoped test/helper corrections add the raw8/7 assertion while visible body mode remains selected, retain only validated Session cleanup ownership before diagnostic persistence, and preserve primary errors alongside secondary trace-write errors. Validation/cleanup authority and all13C03 literal rows remain byte-identical; no production contract, skip, timeout or oracle is relaxed. Publisher local native build/discovery/test remains0. The revised source requires new exact-HEAD hosted CI/review; diagnostic-write fault injection and rendered/live/AX/platform/release acceptance are not claimed.


## Runtime main-admission source-only reconciliation — 2026-11-27

The publisher read the primary GitHub main branch/tree and PR270 state, verified the four initial frozen receipt/source/evidence inventories plus the once-bound CabiClosing2 packet, and prepared an unapplied32-path Rust integration on61b01840. Existing UI69 Store tests and documentation are preserved; the latest980-byte expected-revision fixture repair is included within the complete earlier module/API closure. The proposed payload also contains these three minimal documentation additions.

Actual operations were bounded Python read/hash/copy, literal/AST pin and source/API inspection, and primary-API GET. No repository verifier, Cargo/Rust/Swift build, discovery, Runtime/Session/native case, Git/stage/commit, push/PR or merge ran. A source-only Merkle tree is a proposal identity, not an actual Git HEAD/index or runtime result.

Frozen evidence stays separate: P00 six actual Runtime workflows; P01 six unchanged plus two reviewer methods; P08 six external normal-Core methods over the exact52-line typed transaction adapter. P03 public C ABI has historical6 PASS plus two later PASS for corrected C07 and first C08 on the unchanged normal archive/C image. Those nine total invocations cover eight logical areas; there was no fresh8 replay. The original seven invocations, own C07 FAIL and old C08 UNRUN remain historical. Private main-admission public C ABI remains NOT_EXPOSED_UNRUN. Earlier failures, consumed attempts, images and raw reports remain historical. Hash equality is not an OS-atomic, signed or immutable guarantee; producer/reviewer and same-host/toolchain limits remain.

The current standard gates still pin old bytes in P02 SOURCE_PINS, P01 F05_SOURCE_PINS and the canonical bibliography lib-hook fixture. Pin-only drafts must derive from the external caller-pinned MainAdmission manifest and retain every catalog/parser/refusal/skip guard. The six new macOS methods also require caller-owned private fixture root,64hex nonce, exact launched parent and externally bound compiled-source digest; the existing maintained runner does not provision them. No fallback, skip or oracle weakening is proposed here.

Next: scoped maintained fixture integration and pin-only compatibility review, then one current-source normal Core/FFI/unit-image qualification with the affected existing cohorts and the maintained shared gate; any reviewer-test variant has a separate source/image identity. Retain source/library/image/nonce/selection/raw/exit/free/StopJoin binding. Exact final-payload publication approval, hosted CI/review and protected merge/main CI are later decisions. Full issue, GUI/AX/TCC/live app, native Windows/Linux, SEC and release acceptance remain UNRUN.


### Main6 publication CI witness integration — 2026-11-30

The exact46-file/1249348-byte producer payload is preserved in its initial publication checkpoint. A separate scoped CI delta adds the missing hosted normal-FFI producer to integration/registry/p00_main_fixture.py and the macOS reusable workflow, provisions phase2fixtures, and removes one extra EOFblankline without changing Rust tokens. The normal builder runs only in explicit hosted macOS mode, caps Cargo at300s/jobs1/locked, retains actual compiler exit/wait/parent and source records, selects only fresh normal Cargo artifacts, binds the Core extern and preserves private single-link witness copies. Its source catalog is checked against caller GITHUB_SHA/Git blobs and the versioned checkout-EOL contract; no source pin is rewritten from observed output. The full validator and existing workflow required/skip/timeout/sandbox policies remain unchanged. Command python -B -m unittest test_p00_main_fixture.CINormalWitnessModels -v passed4inert methods; no local native/compiler/helper cohort ran. Frozen local shared9/9 on6de62b3e, the25focused guards and scoped independent image-binding review remain separate. Fresh published-HEAD CI/review/conversations and protected merge/actual-main CI are mandatory and tracked per HEAD in the PR/publication receipt.

### PR271 hosted fixture and Cargo-entry correction — 2026-11-30

The first published59d5b8ec run46329824307 failed on strict fixture setup: Linux lacked the modeled Mac catalog precondition, non-Mac P02 fake models inherited an unprovisioned P18 prefix, and macOS compared the rustup shim with the correctly bound concrete normal-build Cargo tool. Only the fixture preconditions/environment and workflow entry are corrected. The production catalog, normal witness, quota, source/image/parent/nonce/skip guards and timeouts remain unchanged. Targeted unittest selection: missing-witness fixture1PASS; the two P02 methods initiallyERROR on a test-module locator and then2PASS after its minimal correction (0.540s). The first PASS is not replayed; no full Python/Rust cohort or local native process ran. The actual new published HEAD requires fresh hosted CI and review before protected merge; previous failed logs and producer results retain their original identities.

### PR271 review source and proof corrections — 2026-11-30

The31inline threads and one documentation comment were checked against the public diff. Three CI setup findings were already fixed by363a0146, whose Actions run46330896085 finished7/7SUCCESS. The new follow-up addresses functional freshness/budget, structural-frontier, preview-total/encoding, recovery/reopen baseline and nested-proof findings within existing source paths. Language/navigation retain local digest wrappers over the existing Core SHA-256 helper, with55/56/64-byte vectors. Fourteen affected Python/inert guard methods pass in0.154s, including quota-before-read, explicit cfg(test), same-source witness replacement, extern replacement, Git/compiler source agreement, late nested recheck errors and P18 identity/panic parsing. Nine new Rust regression methods are prepared only; compiler/native execution remains0locally and exact new-head hosted qualification is mandatory. Optional test-writer/read-only-wrapper deduplication is a documented deferral, not a correctness fix; missing Main6 fixtures still fail closed through the maintained entry. Historical producer/previous-CI cohorts and every retained ERROR/FAIL remain separate.

PR271 run46334010350 retained actualFAIL: Linux/Windows Core units8PASS/2FAIL, macOS94PASS/2FAIL after successful compilation and289PythonPASS. The two failing new language models supplied revisionSome(0), rejected by the existing SnapshotFile::text rule before their intended paths. The shared fixture now suppliesSome(1), with all success/cancellation/frontier assertions unchanged. Seven of the nine added Rust methods passed in the Mac Cargo process; these observations do not qualify the failed full gate or itsUNRUN dependents. The five Workspace regression bodies passed unchanged. This is a concrete fixture correction followed by new-head hosted qualification, with no local native replay and no skip/oracle/timeout change.

### PR271 process-wait measurement regression — 2026-11-30

On7124754f/run46334709708 all589Cargo methods passed, including the nine new Rust regressions; the normal phase was attempted but qualification failed withP01 wait bound/type before parent/dependent acceptance. Source inspection identified the launch-error refactor charging admission to the child interval. A mock clock/Popen control produced EXPECTED_RED11005 !=5, then GREEN with admission11000msseparate from5mschild; the unchanged command_record guard rejects10001ms. Only the new clock model and affected launch-error model were checked:2PASS,0.085s. P01 failures now include record name/duration/bound for diagnosis, without changing any uint/status/timeout/argc/log/source assertion. No Rust/product byte, parent deadline, normal10s wait or global controller limit changed. Prior failed/full and partial cohorts remain historical, and no local native replay occurred.

### PR271 complete optional-title diagnostic boundary — 2026-11-30

CodeRabbit comment4734165319 identified that section[emph{Short}]{Long} stopped at the inner command diagnostic despite a complete optional argument. The projection shares its balanced optional-span parser with the title-gap check, skips only wholly contained diagnostics, and stops at the first outside diagnostic. One new Rust method covers command/nested/star/plain/label positives plus incomplete, outside-command, free-text and unmatched-brace negatives. No source pin, public DTO, v1, Cargo dependency, quota, skip or timeout changes. The new method is locallyUNRUN; source/static review is distinct from the required actual next-head hosted cohort. Earlier14inert guards, changed-pin context and2clock/startup controls remain separately bound, without replay.

### PR271 direct-image timeout diagnostics — 2026-11-30

Run46337022449 preserves290Python/590rawCargoPASS and an actual normal-11 timeout(exit-9,10075ms); unlike the earlier prelaunch accounting error, this is a real child timeout. The existing failed-log step had exported only the Cargo tail, omitting direct-image records. A bounded diagnostic addition exports at most128normal records, selected scalar status/image/duration fields, and the last16canonical libtest method IDs from a64KiBfailed-log tail. No environment, nonce/proof body or arbitrary normal stdout is exported. Command-record refusal now includes the exact image basename; all guard AST remains unchanged. The affected inert failure method passes(two modeled statuses), and both hosted Python blocks parse statically. This necessary diagnostic HEAD must qualify in hosted CI before any performance conclusion, formal acceptance or merge. No local Rust/Swift/TeX/helper/image was executed and no timeout/skip/oracle changed.

### PR271 preserve all controls in a separate normal-Core test image — 2026-11-30

The bounded diagnostic run46338496181 identified the actual timeout image as latexide_core, normal-24,exit-9,10070ms. Its last canonical method was the new near1MiB BOM/CRLF preview test. Other images passed, including security-policy9203ms and FFI6609ms;290Python and590Cargo methods passed, while parents/dependents remainedUNRUN. Five new Workspace review tests are moved byte-for-byte as one module to crates/latexide-core/tests/publication_review_contract.rs, with the original workspace::analysis::publication_review_tests method prefix. Public reexports link the same APIs to normal Core. No cfgfalse product token, case/oracle/large input, skip, dependency, Cargo profile or10snormal bound changes. The generic Cargo/normal pipeline checks discovered methods against observed outcomes; explicit required-five presence is added by the subsequent Main6 qualifier correction below. Canonical P00 ownership and its exact generated counterparts plus the integration manifest register only this path. One own preparationERROR from editing derived packages.json first was retained; correcting the canonical package-specs locator changed only the relevant generated ownership/plan/manifest files. Both maintained source generators validate. No Rust/compiler/image was executed locally.

CodeRabbit outside-diff review6106124260 also found lexical target containment rejecting a canonical external target. Resolving the target with strict=True preserves source/fresh/image equality and executable/containment assertions. The new portable inert canonicalization model produced EXPECTED_RED(one positive ValueError/error,0.007s), then it and the existing per-image/method namespace control passed2/2in0.014s, including foreign/stale/hash-negative cases. This is not OS-junction or native-platform acceptance. Source/pin compatibility is bound to a new immutable source checkpoint before the following literal update. New-head hosted CI/formal review remains required; prior approved3c7bda21 and failed cohorts retain their own identities.

### PR271 explicit required-five review coverage — 2026-11-30

The actual bc134a90/run46340403812 completed7/7SUCCESS:291Python,592qualifiedRust(590named+2parent),3seam,8PDF,queue,13tool,10IPC,1MCP,197nativePASS/4existingnamedSKIP and1schema. The source digest isba2ee384938b7d4915c6330d06c0cb668fba4113ba211bd84cda45eaf8c88d96; private runner artifacts remain hosted observations, with their raw log retained separately. These results qualify the moved five-case image and demonstrate the timeout repair, not the following new guard.

CodeRabbit4734413456 correctly found the generic runner could accept a removed or zero-method review image. A new inert missing-image control reproduced EXPECTED_RED(ValueError not raised,1failure,0.004s). The Main6 qualifier now requires the explicit five-name roster in one fresh compiler-emitted image from the exact source path, exact nonignored discovery, and successful per-method Cargo and normal outcomes. Cargo section selection uses the same emitted image basename; missing/duplicate/foreign headers or outcomes refuse. Full log binding is checked before and after bounded byte reads, including actual read-byte length/hash. This is additive Mac Main6 acceptance, with the original six workflow methods and all P01 generic guards unchanged; it does not alter other platforms’ qualification scope. Six affected inert controls passed in0.029s, covering each method missing from all three phases, zero/duplicate/ignored, foreign/stale/failure/tamper and retained proof-swap/ABA/witness refusal. A final inert-builder binaryUTF8/LF write preserves the same local ASCII wire bytes and avoids Windows newline translation; it is not a new native-platform result. All Rust bodies, pins, timeouts, skips and Cargo settings remain byte-identical to the prior passing source. Final exact-head hosted CI/formal review is mandatory.

### PR271 real command-log schema correction — 2026-11-30

The new required-five guard exposed its own integration error onf5e0e48f/run46342241771:294Python/590rawCargoPASS, requiredRust qualificationFAIL(reason bytes), dependent seam/queue/PDFUNRUN. verify.py::execute_step intentionally emits only kind=command_log,path,sha256. The earlier inert fixture supplied a fuller file binding and missed that mismatch. A new test invokes the actual producer while stubbing Popen, obtains its exact compact schema in discovery/normal/Cargo records, and reproduced KeyError(bytes) asEXPECTED_RED(1error,0.047s), with0real child processes.

The narrow reader correction preserves all caller-supplied optional bytes/mode/identity fields through bound_image. It captures full length/mode from the externally hash-admitted log, keeps the original1MiBnormal/discovery and16MiBCargo limits, verifies actual read length/hash, and closes with unchanged admission plus the original supplied binding. This is read custody, not a source-pin update or observed-to-expected authority replacement. The actual producer/reader control and six affected presence/proof controls passed7/7in0.077s; wrong supplied size and altered content are rejected. The missing-image/name, ignored/duplicate/failure, source/fresh/binary, proofABA and witness guards remain. No Rust/body/pin/Cargo/timeout/skip byte changes. Current source requires one fresh hosted maintained qualification and formal review; prior fullbc134a90 success remains historical.

### PR271 canonical libtest discovery grammar — 2026-11-30

Run46343328511 on e88972fc passed295Python/590rawCargo methods; formalMain6 remainedFAIL at the new reader’s footer-specific discovery check, so seam/queue/PDF wereUNRUN. An exact input-receipt-bound --list --format terse raw log(9578bytes,SHA8af89ceacba0b84474a904afec2f7a2245d3852bfdc7e8c25bc805083206847a) and its command record were separately read/hash/mode verified. It contains87historical IDs with no footer; these old methods are not rerun or counted as current PASS. The upstream current P01 parser already accepted the actual new image’s discovery; the duplicate formatter assumption was the error. A five-ID footerless positive reproduced EXPECTED_RED(1ValueError/error,0.003s).

Main6 qualify/validate and the actual runner/final-recheck callers now explicitly share the existing P01 parse_discovery function. Counter equality still requires all five canonical IDs exactly once and an empty ignored set; unknown syntax and duplicate IDs retain the P01 parser’s refusal. Default Cargo and direct-normal successful outcome guards, real compact command_log handling, read-byte/hash/closing custody and every quota/wait/source/nonce/binary gate remain. Nine affected inert controls passed in0.118s: footerless/footed positives and unknown output, actual metadata producer, required roster negatives, original proof/ABA/witness checks and final callback errors. Static AST caller audit confirms5explicit canonical-parser call sites and an unchanged p01_ci.py. No Rust/test-body/pin/Cargo/timeout/skip change or local native run occurred. One current-source hosted qualification and formal review remain required; previous failures stay retained.

### Private Session normal-C-ABI CI admission — 2026-11-30

Composed from current mainb68dde97:9exact retained Session imports,2maintained imports and6CI/test/registry/workflow paths; maintained Python receives the separate P01-F01 metadata-reader correction. Commands: the standard p03_ci.py run entry with caller-pinned normal reference/compiler template and the exact N01/N02/N03 selection;0Rust-build,1C-link≤60s,3actual≤10s PASS,6maintained inert EXPECTED_REFUSAL,6new standard unittest guards PASS. The late independent F01/P2 finding is preserved; the owner fix binds build/library target, Core/FFI Cargo test/features and both real compiler argv roles. The separately authorized2I08methods PASS,3negative target/FFI/Core feature subassertions; total14Python controls, not14Rust methods. Metadata-only requalification retains the original3native source/image/raw results and explicitly records the4reader/receiver/catalog/guard deltas, without fresh-native relabeling. Full shared/hosted pipeline and independent after-fix reviewUNRUN. P18 remains5ACCEPT/1UNQUALIFIED for binary-byte equivalence; oldP01review does not qualify the new CI delta. Known slow second-client/serial3sread remains outside this cohort. No wire/header/newexport, GUI/AX/platform/release claim, publication or issue-close.

## Session progress CI receiver — 2026-11-30

Private source composition: main `b68dde97` plus the prior17 code paths, exactly two GREEN Session replacements and `tests/ffi_session_progress.c`;605 source files. The previous three documentation deltas remain UNAPPLIED in the publication preview. Normal Rust/Core builds0; the exact GREEN normal archive and two actual Core/FFI compiler/Cargo role witnesses are reused only after matching the full163 product-file map. The retained mixed normal/unit dep-info inventory is read/hash custody, not a new unit execution or a normal unit-image claim.

Actual command scope: `python3 -B -m unittest test_p03_ci.P03ProgressCIAdmissionTests -v` selects six methods; all PASS, including valid normal roles and contradictory target/FFI/Core-feature refusals. `python3 -B integration/registry/p03_ci.py run-progress` reached one successful C11 link and six expected inert refusals, then its own linkmap UTF8 reader errored before any C case. The single byte-reader correction preserves exact archive-path bytes. The scoped retained-link continuation then ran H01/S01 once each, both PASS at14.985/12.731ms, with fresh64hex fixture nonce, actual parent/PID, matching frees, own endpoint absence and wait/reap. Python/inert methods were not replayed; original failed entry/raw/source and all setup errors remain. One SDK header alias is typed separately from its canonical header; regular source/proof/archive symlinks still refuse.

No full shared/hosted run, new Rust build, Git commit/push/PR/merge, live app/GUI/AX/TCC, platform or release qualification occurred. The exact private preview needs the assigned I08/GREEN independent review dispositions, full current-source shared and exact published-HEAD hosted gates, and a separate concrete publication authorization. It does not inherit PR271 authority or close issue1.

## Maintained progress standard CI ingress — 2026-11-30

Private21→22path preparation over unchanged main `b68dde97`: exact import of `tests/contracts/test_session_progress.py` and the C fixture-helper delta in `tests/ffi_session_progress.c`, plus minimal `p03_ci.py`/catalog integration. No Rust product/header/wire/dependency change. The prior21path reader-error/continuation result remains historical and unchanged.

Actual current command: `python3 -B -m unittest test_p03_ci.P03ProgressCIAdmissionTests -v`,6/6PASS. The standard `python3 -B integration/registry/p03_ci.py run-progress` supplies a fresh source/normal-role/SDK/parent/nonce receipt to the maintained runner: one `--guards-only` child gives6EXPECTED_REFUSAL with0compiler/product children, and one actual maintained child performs one C11 compile/link and first H01/S01,2/2PASS with B12.382/12.519ms. C child deadlines remain10s, B1s and A hold2s. Raw-byte exact archive-path qualification of the hash-bound linker map preserves arbitrary symbol bytes without lossy decoding. Every child is wait/reaped; C matching-free/own endpoint cleanup and fixture identity are retained. Rust/Core/Swift build0, old lifecycle/Rust replay0, new metadataERROR0.

Full current CI606/source494, the strict603-file maintained carrier and frozen602-file normal build context are separately bound. All163product files match the original normal Core/FFI compiler/Cargo target/features; the I08 validator hash is unchanged. P01 independent13Python and P18 scoped6 controls are historical reviewer dispositions, not20new CI tests. P02 review is pending. The exact22path private payload and3UNAPPLIED documentation changes need current-source full Planning/shared and independent integration/hosted gates plus a separate publication decision. No Git/publication/tracker/GUI/AX/platform/SEC/release claim or issue-close.

## Current22 receiver/Planning qualification — 2026-11-30

The receiver guard was already migrated from the older21path context; no duplicate implementation fix was applied. `tests/contracts/test_p03_ci.py` gains one full-receiver inert metadata regression with1positive+5expected-refusal subcases and0native children. The genuine retained standard2 positive was separately accepted read-only; the hash-consistent nonUTF8/same-basename/other-target R15 graph refused at the exact raw archive-path guard. Frozen original findings/raw/receipts remain unchanged.

Planning was derived from `.github/workflows/ci.yml`: `python integration/registry/verify.py --profile structure`, `python -m unittest discover -s tests -p test_*.py -v`, `python scripts/check_repository_content.py --tracked`. Selection is unchanged; verbose output enables exact named accounting and task timeouts are stricter. Discovery311/13 matched actual raw method identities exactly, with311+13PASS/0FAIL/ERROR/skip and4/4required structure checks PASS. The root unittest command is also run locally as the workflow Linux command's supplemental cohort; this is not a Linux OS result. Nonselected Rust/native/platform/model/TeX/release/AX rows remainUNRUN, notPASS. Exactly one full Planning start, aggregate cap300s; no compiler/native/old lifecycle replay.

A separate private Git-index/tree/root-commit context supplies genuine source/HEAD/index admission. Only canonical mode presentation differs from frozen private source; bytes are equal, no expected source pin was rewritten, and the actual private HEAD/index/ref stay unchanged through testing. This tests the19code-path tree over main `b68dde97`; the three proposed documentation changes remain UNAPPLIED. The22path private preview is refreshed with an explicit22→22byte delta. P02scoped8 is transferred historical review, not8new CI tests. Full current shared, hosted Python3.13 Ubuntu/Windows, current integration review and exact public authority/PR/merge/mainCI remain separate. A precise nonPython recipe is prepared as UNRUN, not executed.

### 2026-11-30 — current22 normal witness and first full local shared attempt (private)

Implemented only a strict local witness entry, explicit local normal provenance consumer and its inert Python regression (`p00_main_fixture.py`, `p03_ci.py`, `test_p03_ci.py`). The canonical Git modes preserve all16 P02 pins without changing literals. Existing offline92-package registry checksums and the4104-file/52-link TeX prefix were verified; mixed P00/P09 feature packets were read-only and not imported.

Actual commands: `python3 integration/registry/p00_main_fixture.py --local-normal-witness <private-checkout> <fresh-normal-root> <env-file> <caller-admission> <caller-sha>`; `python3 integration/registry/verify.py --profile shared --offline --cargo-executable <pinned-cargo> --timeout 300`. One bootstrap (Cargo24.55s/exit0) and one shared invocation (268.54s/exit1), retry0. Required gates5PASS/1FAIL/5UNRUN. Python312PASS and Cargo609PASS are scoped outcomes; the strict P01 normal-FFI image batch timed out at10.010s. P01 parents, formal Main6, seam, queue, PDF validation and normal C ABI entries were not accepted. Earlier own source-count/resource-dir/probe-argv/dep-info/custom-build-name reader errors and corrections remain preserved; no native retry repaired metadata. Private source/index stayed stable. No publication or GUI/platform/release acceptance is claimed.

### 2026-11-30 — CI-F01 partition implementation and preserved source-gate failure

Implemented versioned deterministic FFI method partitions with exact fresh-discovery union and unchanged10s children. Atomic Main6(6)/F05(26)/P02(67) families remain together; the retained147-method source plans three further16-method groups. This is a static/historical source plan until new actual discovery. Producer/reader/closing guards reject zero, missing, duplicate, unknown, ignored, stale image, source/compile nonce/parent/fixture/raw/body or timeout mismatches. Referenced child records preserve full data under the unchanged proof quota; P00 consumes the exact Main6 group. Production Rust/ABI/wire/skip/timeouts/source-pin literals unchanged.

Validation:6 inert fault-family methodsPASS after preserving the original6 baselineERROR; one fresh normal `--local-normal-witness` bootstrapPASS (Cargo23.604s). One `verify.py --profile shared --offline --timeout 300` invocation54.967s/exit1: required3PASS/1FAIL/7UNRUN, coordinator318 methods/309PASS/9failed methods,1failure and9error occurrences,0skip. Shared Cargo/workspace/discovery/direct Rust/C-link/TeX/PDF did not start. The nine failed existing fixture methods were corrected in a separate source copy and all9PASS in a targeted Python-only recheck. Their P00 closing-scope and F05 failure-precedence assertions remain strict. Windows extra fake-image stat facts use the existing explicit inert fixture seam; no Windows run is claimed. Corrected source full gateUNRUN; previous609/312 and normal-1 timeout are historical, never summed or relabeled. Current Git payload is private; docs are UNAPPLIED. No full-profile retry or public operation.

### 2026-11-30 — Corrected source current normal/shared qualification

Current private HEAD `844edc08055dc36103858d1a29ecb3227b40d468`, code tree `04e8333e48ede3b417a4691dcd2f328c35996182`, selected sourceSHA `3d18e1b162cb78fcc21a91a09bf3e808c29841ff232221d6c95f474da3828639`;606 full source/494 maintained carrier files. One fresh normal bootstrap: Cargo21.416s/exit0, 29 actual normal Cargo artifacts/36 compiler records/380 consumed inputs/105 project inputs. One canonical `verify.py --profile shared --offline --timeout 300`: 404.400s/exit0; required status counts `{"passed": 11}`. Final current local verdict `PASS_CURRENT_LOCAL_SHARED`; read-only recheck `current`. The historical609/312,309/9,6 targeted and9 corrected cohorts are retained separately, never added or relabeled.

The pre-bootstrap CI compatibility delta keeps P02's strict per-image `normal-i` role while its unique child directory, full exact command and `normal_partition` parent bind the actual `normal-i-pNNN` child/source/image/compile nonce/controller/fixture. Producer and closing reader require the exact role; unexpected role/namespace remains a refusal. Existing normal-command regression has positive/negative role subcases inside the one standard suite; no separate targeted6/9 replay. No Rust product/header/wire/dependency, SOURCE_PINS, quota, skip, timeout, sandbox or oracle guard changed.

Actual source-bound results: generated-contracts:passed; development-plans:passed; coordinator-contracts:passed tests=318 passed=318 failures=0 errors=0; documentation:passed; runtime-clean:passed; rust-workspace:passed tests=611 passed=611 failures=0 errors=0; isolated-module-seam:passed tests=3 passed=3 failures=0 errors=0; integration-queue:passed; p18-compiler-pdfs:passed tests=8 passed=8 failures=0 errors=0; p03-session-lifecycle:passed tests=3 passed=3 failures=0 errors=0; p03-session-progress:passed tests=2 passed=2 failures=0 errors=0. All original FAIL/ERROR/raw/witness/source and consumed counters remain. The three documentation changes are UNAPPLIED overlays and are not the tested checkout bytes. Same host/toolchain and CI-author qualification; sequential custody is not signed/OS-atomic/same-UID immutable. Windows/Linux/liveGUI/AX/TCC/SEC/release/full-issue acceptance remainsUNRUN.

### 2026-12-01 — PUB26-F01 exact workflow repair and current shared qualification

Current private HEAD `c69804ea6dbf347c1741125dea132ebb276c1cc2`, code tree `e05c2c1157cbe33d4e7fe3e5b0adf78c5e7aaeb9`, selected sourceSHA `7e567801d050a7b8ea9646b059dc19fb1eac7abcd3cac198caac0e30e65d13c0`;606 full source/494 maintained carrier files. One fresh normal bootstrap: Cargo23.863s/exit0, 29 actual normal Cargo artifacts/36 compiler records/380 consumed inputs/105 project inputs. One canonical `verify.py --profile shared --offline --timeout 300`: 358.692s/exit0; required status counts `{"passed": 11}`. Final current local verdict `PASS_CURRENT_LOCAL_SHARED`; read-only recheck `current`. The historical609/312,309/9,6 targeted and9 corrected cohorts are retained separately, never added or relabeled.

Only `.github/workflows/rust-contracts.yml` changes: the hosted `P03_CI_CLANG_RESOURCE` export is `clang -print-resource-dir` followed by `/include`, matching the unchanged strict reader's bare limits.h/ptrcheck.h/stdint.h roles. One pinned readonly compiler-resource query and six data-only controls passed: old parent refusal, complete include admission, missing header refusal, wrong hash/mode refusal, ordinary-file/typed SDK alias role refusal, and exact workflow8-byte scope. All605 other files and normal/SDK/timeout/skip/oracle/source-pin contracts remain unchanged. The six controls are not native C ABI methods and were not replayed. A direct user exception allowed only the own private Git context for the required exact HEAD/blob guard; no public Git operation.

Actual source-bound results: generated-contracts:passed; development-plans:passed; coordinator-contracts:passed tests=318 passed=318 failures=0 errors=0; documentation:passed; runtime-clean:passed; rust-workspace:passed tests=611 passed=611 failures=0 errors=0; isolated-module-seam:passed tests=3 passed=3 failures=0 errors=0; integration-queue:passed; p18-compiler-pdfs:passed tests=8 passed=8 failures=0 errors=0; p03-session-lifecycle:passed tests=3 passed=3 failures=0 errors=0; p03-session-progress:passed tests=2 passed=2 failures=0 errors=0. All original FAIL/ERROR/raw/witness/source and consumed counters remain. The three documentation changes are UNAPPLIED overlays and are not the tested checkout bytes. Same host/toolchain and CI-author qualification; sequential custody is not signed/OS-atomic/same-UID immutable. Windows/Linux/liveGUI/AX/TCC/SEC/release/full-issue acceptance remainsUNRUN.


### 2026-12-01 — PR272 scoped hosted fixture and review repair

Initial exact public26 run46711494800 failed Python admission before dependent runtime gates. Inert reproduction of the aliased FFI dispatch and non-Mac local-normal origin retained2expected errors. Canonical owned paths and explicit origin fixtures passed23affected Python methods. Review repairs bind admitted byte buffers, complete frozen product sets, command shape, compile/receipt/case nonce, selected linker and exact archive object records; maintained reader/carrier pins follow only these explicit source hunks. The expanded `test_p01_ci.FFIPartitionEndToEndTests` plus `test_p03_ci` run retained25PASS/1new-fixtureERROR; adding its missing lock/toolchain fixture files produced1targetedPASS without replaying the other25. Seven changed Python modules parse, four maintained pins match, and retained ld64 syntax was checked as data only. C first-frame/version/full-buffer/deadline selfchecks are prepared for hosted compilation/execution; local native build/test/helper0. An own patch-locator assertion and the new incomplete fixture remain recorded. Old shared/native results keep their original source identity; exact-head hosted qualification and main-CI are separate required gates.


PR272 second scoped correction, 2026-12-01: the completed hosted run46716375013 retained Linux320/322,Mac319/322 Python successes and Windows fixture refusals; dependent runtime acceptance wasUNRUN. The correction restores the deliberate lexical aliases, separates stable pathname/descriptor metadata roles while preserving exact identity, and uses the actual Reply.result protocol field in C selfchecks. The targeted partition7+F05alias2+TMPDIR1+receiver1+identity/receipt2+P02plan1 cohort gives14PASS/0FAIL/ERROR/SKIP,16.933s, native0. The P02 plan fixture adds only four maintained source-mode facts to its existing inert Mac-mode model; production admission is unchanged. The extra versionable test path is separately dispositioned before export. The prior19 review threads were answered and resolved; their old-head approval is not new-head acceptance.


PR272 current fixture follow-up: run46728980092 is retainedFAIL with Windows312PASS/1inertERROR/9existingnamedSKIP, Mac322PythonPASS then597CargoPASS/12private-socket-modeFAIL, dependent seam/queue/PDF/CABIUNRUN. The P02 Mac-plan mode444 model reproduced the strict refusal; corrected444/666 models2PASS and wrong-hash injection1EXPECTED_REFUSAL, all data-only. The Mac-only workflow now declares0077 for the owned integrated-verifier process, preserving every private-socket assertion and the qualified local context; parent shells/user apps/global settings are untouched. No local Rust/C/Swift/helper calls or unchanged-cohort replay. All27paths remain the authorized scoped publication; fresh exact-head CI/review is required.


PR272 inert hook isolation: run46731190197 retained its Windows P02-planERROR; no actual native acceptance follows from that plan. The maintained P02 verifier-hook test now isolates only P02 requirements instead of admitting unrelated native P03 prerequisites on a foreign host. Targeted host/foreign unit2PASS, separate real lifecycle/progress catalog metadata2PASS, source-hash injection1EXPECTED_REFUSAL; product/compiler/CABI children0. Actual verify.py/p03_ci.py and all native catalog/selection/hash/mode/assertion guards remain unchanged; current full hosted CI is required.


PR272 security normal replay: retain8c8fa1d0/run46733619728 timeout and allUNRUN downstream gates. Split only the exact security_policy_contract image into deterministic disjoint groups of at most16 discovered methods; all groups must pass and their union must equal discovery. A separate version rejects cross-role envelopes and wrong parent/source/timeout, while TeX/PDF records remain bound to each actual child selection and namespace. This CI-only correction changes no Rust/runtime/oracle/timeout/skip and needs new exact-HEAD hosted evidence.


PR272 retain56c08cc8/run46736472209 P18-selectionFAIL and downstreamUNRUN. The CI plan now keeps the two source-declared P18 methods together, preserving the existing full-pair reader rather than relaxing it for partial children. A larger44-method inert fixture supplies a real RED→GREEN executor/reader regression; non-P18 partitions must have neither inherited P18 environment nor P18 output markers. All child10s, completeness/source/image/parent/nonce and normal Main6 guards remain; Rust and local native delta0.


PR272 retain5c327f53/run46738450844 partialFAIL and downstreamUNRUN. Source inspection identifies that ordinary generation controls require LATEXIDE_P18_PHASE3_ROOT too. A larger inert fixture reproduces the omitted-root refusal before the adapter correction. Each security partition now owns private fixture roots; non-TeX partitions admit no TeX identities/outputs and their exact method selection, actual child/parent and image are checked. The P18 full-pair consumer remains byte-identical; no product/oracle/timeout/skip change. Current hosted qualification remains required.


## P12 current-main integration and maintained default test entry — 2026-12-03

Private preparation starts from actual main `0e337d465af94c888383f209ed9c0f1c2fcd9d75` and its606 committed blobs. Only17 named P12 code paths are integrated; the FFI library keeps the PR272 Session/lifetime/StopJoin modules and appends the P12 compose-test registration. Three documentation appendices and three strict CI-pin compatibility paths form a23-path proposed publication. Frozen source603, the previous617 preparation and their receipts/errors are retained, never wholesale replacements for current main.

Actual scoped native commands: direct offline Rust compiler invocations derived from retained normal Cargo profiles/lock and pinned tool/SDK/extern records. One fresh cfg(test)=false normal-Core build consumes59 sources. The first FFI-unit attempt refused old build/protocol dependencies with E0463; those two unchanged existing normal libraries are rebuilt inside the FFI correction, followed by a successful unit image. The source-review default-entry correction and the independently noticed invalid-encoding reader correction each require a new unit image. Total:6 compile/link phases,8 actual Rust compiler calls (Core1, FFI-unit4 including the first failed attempt, existing dependent libraries2, normal caller1). The final extra FFI image and18+1 controls have direct human approval; no old counters are reset. One dependency source-list collector error is corrected from existing successful compiler raw/dep-info without rebuilding that library; read-only locator errors remain metadata history. No full local workspace or standalone normal-FFI/C ABI build is claimed.

The final default-entry image discovers165 methods exactly;18 are selected once on this final image,1per process,0failure/error/timeout/ignore,164filtered per invocation and147 explicitly unselected. The malformed-encoding explicit-proof injection gives one expected named refusal before any default fixture; it is not a business-method PASS or failure. The separate public normal-Core caller8 ran once, including NC08's two own joined natural-exit/reopen children under one case deadline. Normal8's59-source/archive/caller equivalence is rechecked after test-only changes, without replay or relabelling earlier normal runs as new. Earlier private18 and earlier default18 are preserved historical cohorts, not54 unique workflows.

The original P03 review requests the missing maintained entry; its other source/ABI/preservation findings are scoped to frozen617. It is not automatically an ACCEPT of revised entry code. The revised entry is subject to final exact-HEAD meaningful PR review and full required hosted CI before protected squash, then actual-main CI readback. The strict P01/P02/canonical hash literals come from the externally frozen caller receipt and accepted-main before-blobs, not an observed-result approval; all catalog, source, nonce, parent, zero, timeout, skip and oracle guards remain. Targeted standard Python suites pass35 P02 plus121 P01 methods,0skip. Same-host sequential byte custody is not OS-atomic/signed/same-UID immutable assurance. Native Windows/Linux/GUI/AX/SEC/release and fullissue closure remain separate.


### PR275 retained parser binding — 2026-12-03

The first hosted head `8d2f976f82992d41054b4bd6a06afa3f0a9b6858`, run47206720208, correctly failed the retained `binding_03_frozen_provider_and_contract_sources` guard:25/26canonical bibliography methods passed, and the parser literal still named the accepted-main pre-import source. The one `PARSER_SHA256` literal now comes from the externally caller-pinned frozen617 parser bytes; the actual published parser blob and local normal-Core59 closure match that supplied authority. All9other current binding literals, golden data, expected-panic guards and refusal logic remain unchanged. No product/parser byte changes or local native replay are made. The failed run/raw remain historical evidence; a new exact-HEAD full hosted matrix and meaningful review are required.


### PR275 Windows diagnostic encoding and retained fixture ownership — 2026-12-03

The terminal Windows job additionally exposed a failure-display error: its bounded log tail contained Unicode from the failed Rust transcript, but Python stdout was cp1252 and raised UnicodeEncodeError. The raw Rust phase remains exit101, not PASS; that display error is separate from the parser guard confirmed on Mac/Ubuntu. The diagnostic-only stdout now uses UTF8 with strict errors. One Python TextIOWrapper model reproduces cp1252 refusal and verifies exact UTF8 output; it is not native Windows execution. SDK/compiler/profile, log-size/path/record bounds and all source/test/refusal/skip/timeout logic are unchanged.

The 17-path initial code composition preserves 600 prior-main paths. The final 24-path publication separately overlays 4 necessary CI compatibility/diagnostic paths and 3 documentation paths, leaving 593 existing-main paths byte-identical; all PR272 Session/lifetime/StopJoin product/test paths remain unchanged. No new feature or dependency is imported. The CodeRabbit default-root cleanup suggestion is addressed as an evidence-lifecycle tradeoff: these roots contain required post-exit proof, and per-case deletion would invalidate cold readback. A caller-owned run temp directory is the archival/cleanup boundary; explicit evidence remains externally owned. No old evidence or foreign root is deleted here.


### PR275 retained RA13 fixture versus AnalysisSources — 2026-12-03

Hosted run47210707446 passed Ubuntu/Windows Rust but failed macOS at the pre-existing RA13 PNG-whole-refusal expectation (634/635 Rust methods passed). The integrated capture deliberately selects `tex/ltx/sty/cls/bib` payloads while retaining traversal/confinement/identity checks for every object. The test-only compatibility fix adds the positive PNG-with-three-targets preview and moves the original strict negative oracle to a new invalid `.tex` input. Both rename preview and citation preparation must still refuse malformed selected input, with unchanged Runtime/history/disk and exact asset/source bytes. The canonical method ID, catalog size, error-code assertions and timeouts are retained; no test is skipped and no production guard changes. This is one additional maintained regression path beyond the preceding24-path payload. No new local Rust image, discovery or case was run; fresh hosted CI/review must qualify the resulting25-path source.


### PR275 full-review Crossref literal boundary fix — 2026-12-04

Full25 review6179832228 found a valid trailing-comment refusal in the inherited Crossref literal reader on the otherwise green4da74b4f HEAD. The one owned Core path now obtains the balanced literal end, uses the existing parser trivia scanner to reject every non-trivia suffix, and derives exact literal/content anchors before returning raw/cooked text. It preserves literal percent content, complete source digests, freshness, quotas and all typed expression refusals. No parser pin or external input expectation is rewritten. A new maintained inline Core regression covers braced/quoted/decimal comments, CRLF/nonBMP anchors and six refused expression/suffix forms; its Core cfg(test) execution is left to fresh hosted CI, rather than claimed from the normal library build.

Direct user authority opened exactly3 additional phases after the prior6: normal Core build6.733s, internal normal build/protocol recompiles0.205/0.271s plus FFI-unit link1.849s, and normal public caller link1.028s, all exit0 with retained actual compiler/link argv, dep-info, source/image/nonce and raw evidence. The new cohort has one exact165-method discovery (18 selected,147 UNRUN),18 Runtime PASS and8 normal public caller PASS,0FAIL/ERROR/TIMEOUT/UNRUN in those26 selections. NC03 has two real braced/quoted inheritance subcases and one expected typed concatenation refusal within one normal-control deadline; NC08 retains two owned wait/reap natural-restart children inside one10s control. These are not extra Rust methods. Nine aggregate phases and13 actual rustc calls include all historical attempts, not a reset. No full local workspace, normal FFI C ABI, Swift/GUI/AX or live Session run was added. The final public source overlays only3 documentation paths on the qualified code; the59/33 compiled subsets are unchanged by those docs. The replacement published HEAD still requires fresh hosted CI and meaningful review before protected merge.


### PR275 canonical logical snapshot fixture correction — 2026-12-04

Run47337887304 Ubuntu retained23 Core-unit PASS/1FAIL at the new literal-trivia regression. The failure was bibliography_crossref_binding because the own synthetic SnapshotFile contained physical CRLF, which common.rs correctly rejects. This is a new test-fixture error, not a failure of the normal Workspace comment inheritance controls that already passed. The fixture now performs logical LF normalization before constructing the snapshot; independent raw-CRLF lexer assertions and an explicit InvalidPayload refusal preserve the physical/logical boundary. The original five positive literal forms, six refused suffix/expression forms and exact Unicode anchor slices remain. Only the cfg(test) module changes; normal production bytes are identical. The consumed9 local phases/13 rustc calls and actual18+8 remain unchanged, with original hashes/history. Old whole-file normal/unit artifacts are not repinned to this test-only source; current whole-file acceptance comes from the fresh hosted bootstrap and standard pipeline. No local compiler/case replay or gate weakening occurs.


## BUG273 compiled-document count — 2026-12-03 (historical producer, UNAPPLIED)

The frozen input receipt SHA256 `d4cd8b47e76cf221ea97e85b08f9217d32812be6b9e1232b18e9269228ca93a3` identifies all606 Git-blob-verified files of main `0e337d465af94c888383f209ed9c0f1c2fcd9d75`. All work occurs in an own candidate copy. This entry and the handoff/skill changes are unapplied integration hunks. The shared checkout, frozen intake and other tasks' trees are untouched. No document-open/close/tab lifecycle, Rust quota, wire, dependency, manifest or gate policy changes are included.

The source/test delta is two new product helpers, targeted build/PDF/reset/edit hooks in WorkspaceStore, the counter hunk in WorkspaceStatusBar, the count-mode/default/presentation labels and picker, the PDFPanel snapshot-input hunk, one new maintained test carrier, two existing-test expectation adjustments for the new default/lexical label, and the existing opt-in WorkspaceRender fixture snapshot admission. The extra PDFPanel hook is necessary: reopening a pathname would permit preview bytes to diverge from the counted digest. UI56 `SourceCharacterCount.swift` stays identical. The existing preference key/explicit source/body choices and visibility are preserved. No TeX regex, include walker or editor-text substitution produces the compiled value.

The snapshot uses the successful current Runtime operation id, zero exit and explicit stale boolean, the own generation PDF path, descriptor/no-follow regular-file/size/identity stability, PDF parsing and actual SHA-256. The runtime does not supply an independently signed expected digest; this is trusted in-process operation association and a stable byte snapshot, not an external compiler attestation or hostile same-UID guarantee. Preview identity and cached count share workspace UUID/operation/URL/digest. Both consume the held Data, so a later pathname replacement cannot make them disagree. The count excludes Unicode whitespace per `Character.isWhitespace` and counts extended grapheme clusters across all PDF pages, including rendered numbers/math/header/footer text. It measures extractable Unicode text, not vector glyph/OCR semantics. Textless pages and missing text extraction withhold a number. Limits are64MiB PDF,2000pages and32MiB extracted text. Windows/Linux native adapters remain UNRUN.

Actual bounded commands were issued with recorded absolute argv, own outputs/cache/TMPDIR and a fresh run nonce in private evidence (portable forms below):

```sh
cargo build --manifest-path "$BUG273_ROOT/candidate/Cargo.toml" -p latexide-ffi --locked --offline --jobs 1 --target-dir "$BUG273_ROOT/candidate/target" -vv
swiftc -parse-as-library -target arm64-apple-macosx14.0 -sdk "$SDK" -module-cache-path "$BUG273_ROOT/evidence/module-cache" <unchanged SourceCharacterCount.swift + baseline carrier> -o "$BUG273_ROOT/evidence/baseline"
swiftc -emit-library -emit-module <local theme + private Bundle.module accessor>
swiftc -emit-library -emit-module -enable-testing -module-name LaTeXIDEKit <all35 exact Kit sources, local theme dylib, own normal FFI archive, Security, retained linkmap>
swiftc <actual App.swift + own Kit/theme dylibs, retained linkmap> -o "$BUG273_ROOT/native/LaTeXIDE"
swiftc <five maintained targeted XCTest sources + private throwing-control runner, installed XCTest overlay, own Kit/theme dylibs, retained linkmap> -o "$BUG273_ROOT/native/bug273-controls"
"$BUG273_ROOT/native/bug273-controls" list
"$BUG273_ROOT/native/bug273-controls" <one exact discovered control id>
xelatex -no-pdf -no-shell-escape -no-mktex=fmt -no-mktex=tfm -no-mktex=pk -interaction=nonstopmode -halt-on-error -recorder -output-directory=<own generation> main.tex
xdvipdfmx -q -o <own main.pdf> <own main.xdv>
```

The first unchanged-main helper was EXPECTED_RED: raw focus counts127→16→127 versus the actual PDF literal oracle9, without a new build between focus inputs. This is a linked source-presentation mechanism reproduction bound to the exact status-bar source call, not a displayed GUI test. Actual own TeX PDF SHA256 `328c016051fffea91fbdbc83ed882ed2a66a0cd6fbff9dc74d10cb2d12fb6473`, extracted text `ABC DE FG 1\n2`, same bytes embedded in the maintained test. The fresh normal Rust FFI build passed44.135s; all Rust product sources still match the input. Phase2 direct Swift theme0.674s, full Kit13.918s and actual App0.999s passed; no app launch. Phase3 linked control helper passed2.355s after the installed XCTest Swift-overlay search path was supplied. Exact build source hashes, actual printed frontend/link commands, raw linkmaps, normal FFI/Kit/helper images, discovery, per-case argv/nonce/PDF and actual results are bound separately in the private receipt.

Current selected cohort11/11PASS =9new compiled-document controls +2affected existing lexical controls,0failure/skip/timeout/selectedUNRUN. Maximum case0.289s. New methods cover real TeX nested-input/fraction/comment exclusion, genuine Runtime source switching and held preview bytes, all-page Unicode/whitespace, artifact replacement, pending/error/cancel/timeout/no-PDF/stale/observation states, late completion/workspace reset/actual edit, wrong generation/arbitrary path/symlink refusal, stored source/lexical/compiled preferences and textless/invalid PDF. In the actual Store focus sequence compiled9 remained constant while raw counts were127→16→2→127. A separate two-page CoreText PDF counted4; replacement counted3. Build arrivals are fixture DTOs passed through the production arrival hook, not actual UI/BuildSupervisor executions. Canonical XCTest wrappers compiled with five targeted test files; the helper executed the same throwing control bodies. Full XCTest-runner execution and other methods remain UNRUN. Static review found that the existing WorkspaceRender fixture still seeded only store.pdf; it now copies its explicit compiled demo fixture into a fresh own generation and admits the same snapshot used by preview/count. Its affected direct typecheck passed0.659s within phase3; no GUI was run and no successful controls were replayed.

Preserved failures: two initial XeTeX invocations failed because the packaged driver expanded its space-containing self directory without quoting; a direct-driver metadata wrapper then tried to read a driver-consumed XDV and raised FileNotFoundError, so that emission is unqualified. The later no-PDF XeTeX plus direct PDF driver is the qualified fixture. This consumes3of4allowed TeX attempts, not an additional successful-document cohort. Initial Kit macro sandbox EPERM and dependent App no-module failure remain; only those affected compiler invocations were repeated through the normal permission tool path, with compiler/SwiftPM sandbox flags unchanged. The control-helper missing XCTest overlay is a separate setup failure; only that affected step was repeated once. Six pure passing controls were not replayed when one default-sandbox Runtime open/IPC control failed; that one affected case then passed through the normal permission path, and the four remaining Store controls ran once. Three logical large build phases, each driver below600s; the baseline is a separate small4.777s compiler/helper, with internal compiler/link commands counted separately. No installation/download/global environment or OS change.

The own BUG273 lease uses the unchanged max2/25GiB gate and4GiB growth allowance. Final disk footprint, released lease, frozen-input and source/image/artifact cold readbacks belong to the private FINAL/receipt. GUI/manual/AX, live preferences restart, complete shared/hosted CI, signing, Windows/Linux native and release remain UNRUN; public application/stage/commit/push/PR/merge/tracker writes are0. The ready patch is for the coordinator's frozen handoff and CI publisher, not a claim that main or release already contains the fix.


## BUG273 publication export — 2026-12-04 (UNAPPLIED)

The prior producer section is historical. This export consolidates the unchanged reviewed product and canonical test bytes with their later actual-XCTest evidence and scoped independent review. The base is main `0e337d465af94c888383f209ed9c0f1c2fcd9d75` (606 files); three new source paths make the complete candidate 609 files. The publication delta is exactly 15 paths: seven product, four maintained test and four documentation/skill paths. Full repository count, payload byte size and patch byte size are separate quantities. No private qualifier, SDK tree, binary, raw log, run nonce or independent renderer is added to published source. The existing maintained WorkspaceRender fixture remains one of the original four test paths; its GUI execution remains UNRUN.

The later canonical XCTest entry compiled the unchanged two test files with a registration entry against source/hash-matched normal Kit/Theme/FFI. Apple XCTest supplies the original XCTestCase objects; the installed public XCTestSuite runTest API creates actual XCTestRun records. One discovery registers the exact nine CompiledDocumentCharacterCountTests and two selected LatexBodyCharacterCountTests methods, leaving 16 other lexical methods explicitly unselected. Each selected method ran once in its own 10s-bounded child: 11/11 PASS, zero failure/error/unexpectedException/skip/timeout/retry/selectedUNRUN. The one direct `swiftc -j1` test-image build passed in 8.024676s; maximum child 0.207343s, maximum XCTest run 0.146971s. Actual loaded normal-library paths, framework events/records, source/image/digest/selection bindings and cold readback were retained privately. The earlier helper 11 is a separate overlapping cohort, not 22 unique requirements or a relabeled XCTest result.

NSApp was nil at every case entry and exit. Existing memory preference storage and fresh own projects were used. Five own PID/project-root-bound private Session descriptors were observed; all five descriptor/endpoint pairs were absent after exact child wait/reap. This is endpoint and child cleanup evidence, not the internal cfg(test) Stop/Join observer. Build-arrival status DTOs remain explicit fixtures, while source open/select/edit enters genuine Runtime. The unchanged oracles give the complete TeX fixture 9, focus-independent 9 versus raw 127→16→2→127, two-page Unicode 4, replacement 3 and no current count for stale/failed/unextractable output. No new standalone TeX/PDF build was needed for that XCTest entry.

P23's independent source verdict is scoped ACCEPT with zero new product findings over 609 pinned files and the 15-path delta, plus readback of producer 11 evidence. The reviewer did not replay the canonical methods or run its own PDFs through the fixed normal Kit/Store. Its two PDF arithmetic crosschecks passed at 62/58 non-whitespace graphemes. A exact preregistered text order passed; B exact preregistered text order failed, B reading order remains UNQUALIFIED, and independent pdftotext extraction was unavailable. The related controller ERROR and corrected metadata errors are preserved. Source ACCEPT, arithmetic checks, actual selected XCTest and future full integration remain different result units.

This packaging step changes only the relevant documentation after compilation. All 11 product/test payload bytes, all 35 compiled Kit inputs, the reused Theme/FFI closure and the two canonical XCTest inputs are hash-preserved. The prior fixture/setup failures and bounded corrections remain in their historical producer evidence; the later actual XCTest entry used one successful build, zero correction and no case replay. The actual-XCTest input is qualified local evidence, not a published-HEAD or full-suite result. No native build, test, TeX, PDF, GUI or model execution occurred during this export.

Own-base application verifies exact UTF-8 text and file modes for all 609 candidate files, with no change outside the 15 allowed paths. Shared document appendices from PR275 must be retained during a later fresh-base integration; a full-file replacement would lose them. This export does not compose BUG274 document-close, Core-overflow or other workers' Store/Rust changes. A combined branch has different source/normal-FFI identity and requires its own CI qualification. Initial publication handoff remains zero; the busy CI chat is not contacted. No Git/tracker/peer/scheduled operation occurs. Private transfer metadata binds the payload, hunks, compiled closure, postcompile documentation and cold readback.

Remaining UNRUN: full XCTest suite and the 16 unselected lexical methods, standard hosted/Xcode/SwiftPM pipeline on the final combined source, displayed GUI/AX/TCC/live preferences, Windows/Linux native, main/release/SEC. READY here means qualified local input only; publication and release acceptance remain separate.


BUG273 current-main publisher qualification — 2026-12-05: integrated only the owned count delta on main `10515d3210a1fb5a1b149a94a6042cbb73144c73`, retaining P12/Session/CI changes. Source620 is separate from the historical source609 and the fifteen-path publication delta. Fresh normal `cargo build --offline --locked --jobs 1 -p latexide-ffi` completed in20.920s, the normal35-source Kit `swiftc -j1` link in19.704s, and a new installed-XCTest canonical image in5.933s. One exact11-case discovery and the original nine compiled-count plus two lexical XCTestCase wrappers each ran once:11PASS,0FAIL/ERROR/SKIP/TIMEOUT/retry,16existing lexical methods unselected. The headless receiver checks NSAppnil and the own nonce/actual parent; five observed own Session descriptor/endpoint pairs are absent after wait/reap. Normal Core/FFI dep-info, actual compiler cfgfalse, archives, header, Kit linkmap and loaded normal Kit/Theme/XCTest identities are retained separately. Only unchanged Theme is reused; no old Core/FFI/Kit/test image is relabelled. This is fresh combined-source local qualification, not22 unique methods, fresh TeX compilation, GUI/AX/live preferences, Windows/Linux, SEC/release or full-issue acceptance. The prior P23 B exact-orderFAIL/reading-orderUNQUALIFIED remains. These documentation lines are postcompile metadata; current-head hosted CI, full review and protected merge/main-CI remain the publication gates.


BUG273 hosted CI follow-up, 2026-12-05: initial PR276/bf17749d run47446644493 passed the shared Rust/Python/seam/PDF/Session work, but native XCTest reported205PASS/1FAIL/4namedSKIP. The affected StoreBodyCharacterCountWorkflowTests lexical workflow had already confirmed the expected unsupported status and nil count; its shared StoreWorkflowSupport.swift still required the old Szövegtörzs partial/unsupported UI labels. Align only those two hardcoded expected strings with the accepted Forrásbecslés labels. Keep exact raw/body counts, status, nil, issue and display-text checks and all13 lexical substeps; no parser/quota/oracle/skip weakening or duplicate helper. This direct CI-compatibility correction is one additional existing test-support path beyond the original15; there is no new product feature/dependency. The fresh local Core59/FFI17/Kit35/canonical2 compiled inputs and original11PASS remain byte-identical; this support file was not in that selected local image. No successful local native cohort is replayed or repinned as a new whole-source result. New exactHEAD hosted native/full review must qualify the resulting16-path source; the first hostedFAIL and old artifacts remain historical.


BUG273 PR276 full-review corrections — 2026-12-05: authorize a symlinked selected project root by resolving its parent directory while still refusing redirected generation directories, PDF-leaf symlinks, wrong generations and relative paths. Latch local edit invalidation to the completed operation, including in-flight and cached stale=false observations, explicit Save and shared Undo; clear it only for a new build or workspace reset. Clear the poll-cache hint on observation failure so the next successful unchanged observation can recover the retained PDF/count. Add these regression substeps to the existing canonical methods, preserving their original oracles and catalogue.

The first review source compiled a normal Kit and canonical XCTest image; observation-cache control PASS, extended stale control FAIL, path control UNRUN after STOP. The preserved fixture reached the third-build PDF: the real 0.25s automatic poll could query the fixture's synthetic build ID during extraction. Keep that failure; do not call it a successful product run. Give only this injected build-status fixture explicit observation ownership through an internal constructor option; the public initializer still enables its normal timer and uses the same genuine Runtime/Session. LocalizedError now retains the exact assertion message on failure. After direct approval of two additional phases, fresh normal Kit18.038s and XCTest4.409s builds PASS; one exact11-catalog discovery and only the failed stale/Save/Undo control plus the previously UNRUN project-alias control ran once, 2PASS/0FAIL/ERROR/SKIP/TIMEOUT. One observed own Session descriptor/endpoint pair was absent after wait/reap. The other nine catalogue methods were not replayed on this image; the original11PASS and earlier partial cohort remain separate evidence. Normal Core59/FFI17 byte/mode/header/target/cfgfalse inputs are unchanged and reused, with no Rust/FFI/Theme rebuild. All seven authorized native phases remain consumed. Current full hosted CI and a meaningful final-source full review are still required; no GUI/AX/live preferences/fresh TeX/Windows/Linux/SEC or full-issue acceptance follows.


BUG273 final review/CI disposition — 2026-12-05: current16 HEAD b24f1d4 full review6198705188 accepted the first three fixes but found three further items. Harden the canonical artifact open with Darwin O_NOFOLLOW_ANY, confirmed in the installed SDK, and add an intermediate-parent replacement refusal to the existing path control; use the injected-status initializer in the opt-in render fixture. These new Swift hunks are locally UNRUN after seven consumed native phases; only fresh hosted native CI may qualify them. Render/GUI execution remains UNRUN.

The b24f1d4 macOS run47450637348 passed636 Cargo methods but rejected normal-7's complete Core image at10094ms against the unchanged10000ms wait bound; all downstream count/native gates were UNRUN. Extend the existing explicit partition producer/reader to a source-bound core-unit variant: exact disjoint discovery union, deterministic16-method groups, both required Core P18 methods together, private parent/helper separation, and per-child source/image/compile/nonce/parent/raw/exit/timeout plus final reobservation. Fixture-only children still reject required TeX methods and all TeX proof. Keep FFI/security/P02/Main6 policies unchanged. Two new contract methods and existing affected guards pass as22 inert Python methods, not Rust acceptance; the earlier123-method RED and22-method readerERROR remain. This necessary CI repair adds only the existing p01_ci.py and test_p01_ci.py paths, making18 scoped versionable paths; no Rust product/dependency change or new local native run is included.

The third finding is an unresolved product dependency: Runtime records only documents open at build admission, so an included chapter later opened/edited/saved through MCP can remain absent from build_revisions and return stale=false. A UI-only latch is insufficient. Full authoritative build-input capture/staleness needs a separately bounded Runtime/BuildSupervisor integration; current Rust source is preserved. This packet is not merge-ready even if its other CI gates pass. Do not waive the open review, import a live worker or claim main/GUI/AX/SEC/release acceptance.


BUG273 current source follow-up — 2026-12-05: isolate each Core fault injection with a fresh admitted on-disk producer/child fixture and assert its exact refusal reason plus no new modeled process. The one affected method with eight independent mutants PASS; the earlier22 inert methods remain a separate source cohort. This prevents a parent mutation from masking timeout/duration rejection; it does not change the CI adapter or its10000ms bound.

The37b5843a macOS run47453576647 passed the strict shared/P01 chain after Core partitioning, but native XCTest trapped on a missing positive artifact before a complete suite summary. Preserve that failure. Foundation URL standardization can remove the physical system prefix and leave an alias; this is incompatible with a complete-path no-follow open (Apple NSURL standardizingPath and open(2) contracts). Admit realpath(root) and realpath(parent) once, compare the exact expected generation directory, reject NUL and leaf symlink, and retain an immutable POSIX path for both O_NOFOLLOW_ANY and final lstat. Do not resolve a possibly retargeted parent at load time. Keep matching realpath/free and all descriptor/bytes/digest/quota guards. Positive artifact unwraps now throw an informative strict test failure rather than abort the entire suite; the existing path test also refuses NUL input. No new local native process was started; fresh hosted CI must qualify this source. Runtime build-input/MCP staleness dependency remains unresolved and merge-blocking, with no Rust product changes.


## PR276 authoritative build-input freshness — 2026-12-05

Direct user-authorized Runtime fix for review4807565399. The baseline normal FFI reproduces the unopened chapter → authenticated MCP open/edit/explicit Save false-fresh result. New operation-owned input observations cover all project-local regular files, bounded at10000entries/depth64/64MiB per file/256MiB total, with raw SHA-256 and filesystem change/identity stamps. Dirty/revision/owner changes and uncertain reobservation latch stale. Configured output/cache and IDE/VCS private storage are explicit non-source domains, never an allowed main. No dependency, wire, header, C ABI or business count-oracle changes.

Actual commands: `cargo build --offline --locked --jobs 1 -p latexide-ffi`23.745s PASS; `cargo test --offline --locked --jobs 1 -p latexide-ffi --lib --no-run`1.860s PASS; exact unit discovery169 and selected Runtime8/8 PASS, separate normal-CABI authenticated Session regression PASS with StopJoin cleanup. Source/normal archive/unit image roles stay distinct. Three P02 caller pins and one F05 Runtime pin change only for the intentional source delta; all other source/selection/nonce/parent/quota/timeout guards stay strict. The prior seven native phases are not reset, and prior hosted d077 checks do not qualify this new source. Full current-head review/CI/merge/main results are recorded by publication receipts after their actual completion. These sequential input observations do not prove an atomic or hostile-process-immutable compiler snapshot; a local Mac result is not native Windows/Linux, GUI/AX/SEC or release acceptance.


PR276 Windows source follow-up: stable Win32 own-handle identity and FILE_BASIC_INFO change-time observations replace nightly-only MetadataExt identity methods. Both held and reopened file handles must agree; query failure refuses observation. The Unix capture semantics and business oracles are unchanged. The earlier Mac normal/unit8/CABI1 cohort remains bound to its exact source; this cfg(windows) delta requires fresh hosted compilation/tests and is not native Windows desktop acceptance.


## PR276 cached freshness and queued admission review repair — 2026-12-05

Full review6202624855 identified repeated full-project hashing under the Runtime lock and lexicographic build-ID eviction. `GetOperation` now reads only cached atomic freshness plus the authoritative in-memory owner/revisions. Even initial raw admission runs on an owned observer worker; BuildSupervisor remains queued until that succeeds, under the same original timeout/cancel budget. A failed, cancelled or timed-out admission cannot launch the compiler. Subsequent metadata/name/identity/change-stamp signals invalidate the cached raw observation without rereading unchanged large assets. This local-filesystem observer is asynchronous, not an atomic or hostile-process-immutable source guarantee; MCP edits invalidate immediately through real revisions. Per-operation/owner bindings and monotonically published observation generations cannot restore a stale latch. Owned observer stop/unpark/join remains mandatory. Both maps retain the latest eight admissions by FIFO, independent of wall-clock ID ordering.

Current scoped Mac evidence: normal FFI/Core build19.699s PASS and separate unit-image build2.711s PASS; exact discovery174, all13 selected methods PASS (eight affected regressions plus five cached-status/late-generation/FIFO/pending-admission-cancel/deadline guards). A paused observer does not block status;100 status polls perform no raw recapture. Cancel/deadline prevent compiler launch while admission is pending. The separate current normal C ABI/authenticated Session open/edit/explicit Save regression and three strict pin guards PASS. Previous8/13 methods are different source cohorts, not21 unique controls; the earlier7+2 local phases remain consumed, with2 necessary review-fix phases added. Current-head full hosted checks/review and actual main-CI remain separate gates.



## PR276 late review integration — 2026-12-05

### PR276 terminal polling, explicit output aliases and history observation — 2026-12-05

Terminal Store polls continue observing the retained operation even when the editor key is unchanged, so the off-thread Runtime observer can invalidate the PDF and count after an unopened input changes. The already measured immutable PDF snapshot is reused rather than extracted again. The new headless canonical test drives the genuine Store/normal Runtime/Session with a controlled compiler copying retained qualified PDF bytes; it does not claim fresh TeX or GUI acceptance. Empty as well as missing page text withholds the precise count, including mixed text/textless PDFs. Undo/Redo immediately invalidate presentation without installing a permanent local edit latch; only the Runtime's real owner/revision result can restore freshness. Equal logical text alone cannot overrule a stale operation/revision.

Only explicitly configured output/cache aliases receive an exclusion role. Their canonical destination, held directory identity and each symlink identity/raw target are bound and reobserved; retargeting or same-target replacement invalidates, and unrelated source symlinks still refuse. The current Mac normal Core/FFI build19.378s and separate unit-image build2.894s PASS; fresh discovery175 contains the exact14 selected Runtime methods, all14PASS/0FAIL/ERROR/ignored. The new explicit-alias guard and the affected admission/identity/cache/FIFO/deadline guards are one current source cohort, not added to prior8/13 results. The separate normal C ABI/authenticated Session open/edit/explicit Save control PASS with matching free, own StopJoin and endpoint cleanup. The changed Rust inputs and normal/unit dep-info are bound independently. Four earlier and two current authorized Rust compiler phases remain consumed, separately from the prior seven native phases. No new local Swift build/test or unchanged Python-pin replay was performed. The new Swift/history/mixed-PDF/terminal-poll regressions require fresh exact-HEAD hosted native execution and full review. Windows/Linux desktop, live GUI/AX/TCC/preferences, SEC/release and full issue acceptance remain UNRUN.



### PR276 observer retirement and configured output-root review — 2026-12-05

Current full review6203012174 is addressed by returning retired observers from FIFO eviction and draining them after explicitly releasing the Runtime guard. Both existing shared entrypoints use that common dispatch helper: normal C ABI keeps its lock and authenticated Session keeps its nonblocking try-lock, authentication and stop checks. `BuildInputs::Drop` still performs owned stop/unpark/join. No wire/header/dependency change is introduced. A unit-only retirement probe checks the actual authoritative Mutex is available during observer Drop, for both request origins; FIFO retains eight entries in both maps. The cached-status regression now waits for a newer completed background observation before asserting no raw recapture.

Fresh normal Core/FFI18.832s and separate unit-image1.760s builds PASS, exact discovery176/selected15 allPASS, current normal C ABI/authenticated Session/Save PASS with own StopJoin cleanup, and three affected strict caller-pin guards PASS. Previous14/13/8 and their hosted results remain different source cohorts, not additive. These two Rust phases make eight under the new direct Runtime authorization; the earlier seven native phases remain consumed. The normal staticlib/cdylib/rlib and unit image are separately bound to actual dep-info/compiler sources. No new local Swift build/test was run.

PDF admission now resolves only the configured `.latexide/builds` output root before appending the exact operation generation. The generation and PDF-leaf no-follow refusals remain unchanged, including below an admitted output-root alias. Positive logical/physical output-alias paths and redirected generation/leaf counterexamples extend the maintained path regression; their new execution is required from fresh exact-HEAD hosted native CI. The earlier unresolved Runtime paragraphs in the UI skill reference are explicitly historical. The two additional existing dispatch call sites are necessary retirement integration paths, making27 public paths rather than25; no unrelated feature or worker payload is imported. Current full review, required check/app/conversation/base gates and actual main-CI remain separate. Windows/Linux desktop, live GUI/AX/TCC/preferences, SEC/release and full issue acceptance remain UNRUN.



### PR276 no-op composition acknowledgement review — 2026-12-05

Full review6203129755 reported one remaining Store edge after the Runtime/retirement/output-alias repairs: an empty marked-text commit could install a local stale latch although Core returned the same revision. The Store still sends the actual edit/end-composition request and performs composition cleanup, but only a changed returned revision latches build invalidation. The existing canonical late-completion regression now enters a genuine Core composition while its arrival fixture models a running build, submits an empty commit, requires unchanged source/revision and closed composition without a latch, then requires the later successful PDF/count arrival to become current. All real-edit, Save/shared-Undo, late-completion and reset oracles remain.

This changes only Swift receiver/test code and documentation. The published2989 normal Core/FFI, separate unit image and all Rust/Cargo/pin inputs are byte/mode-identical in the new source copy and reused under that explicit component role. There is no new local Rust/Swift/C-link/case or successful cohort replay. The earlier eight authorized Rust compiler phases and seven native phases remain consumed; current15Runtime/normal-CABI/Python3 and hosted327Python/653Rust/207nativePASS+4namedSKIP remain their exact prior-source cohorts. New whole-source hosted CI/full review and protected merge/main-CI are required for this Swift delta. The fixture is not fresh TeX, hardware IME, live GUI/AX/TCC/preferences or Windows/Linux desktop/SEC/release acceptance.



### PR276 bounded asynchronous retirement and continuous deadline — 2026-12-05

Full review6203199190 identified remaining lifecycle/deadline edges. Eviction now signals observer stop and transfers ownership to one Runtime-owned cleanup worker after releasing the original Runtime guard. Reserved, queued and in-flight cleanup together have an eight-item bound; a full or unavailable cleanup path refuses a new retirement/build before compiler start. The eight retained build bindings remain FIFO. Neither C ABI requests nor the authenticated Session worker join retired observers; owned stop/join remains mandatory at cleanup and Runtime close. Private queue locks protect only push/pop, never filesystem work or joins. Close still waits for owned I/O to finish; this is not hard containment of uninterruptible filesystem calls.

BuildSupervisor carries one absolute Instant from start through admission, setup, the immediate pre-spawn guard and the child wait loop. Setup cannot grant a renewed duration or launch after expiry. Its host terminal hook only signals: failed/cancelled/timed-out/nonzero/no-PDF outcomes stop observation without joining, while successful usable-PDF results keep the observer. Main admission checks the project-relative excluded route before resolving it and still checks the canonical destination. Generated/private-output and configured-alias regressions wait for a generation that started after the write before asserting freshness.

Current targeted evidence: normal Core/FFI16.893s, FFI-unit2.529s and separate Build-unit0.372s builds PASS under offline/locked/jobs1. Exact discovery selects18Runtime methods and two Build deadline methods:20PASS/0FAIL/ERROR/ignored. A deliberately blocked own cleanup probe confirms both request origins return and release Runtime while the owned join remains pending; capacity refusal is bounded. Nonzero and zero-without-PDF compiler controls stop their observers; successful controls continue observation. Setup-expiry refuses compiler launch, and an actual controlled child retains the same setup deadline. These compiler controls are not real TeX. Current normal C ABI/authenticated Session/Save and three strict pin guards also PASS with own StopJoin/endpoint cleanup. All11 Rust compiler phases under the new direct authorization and the earlier seven native phases remain consumed; earlier18/15/14/13/8 or whole hosted cohorts are separate sources, never summed as unique methods. The unchanged Swift/no-op source is not replayed locally. New exact-HEAD full hosted CI/review, resolved conversations/fresh base and actual main-CI remain gates. No new dependency/wire/header, live GUI/AX/TCC/preferences, Windows/Linux desktop, SEC/release or whole-issue acceptance is implied.



### PR276 synchronized shutdown, admission deadline and cancellable PDF loading — 2026-12-05

Full review6203481516 found a cleanup Condvar lost-wakeup and three remaining deadline/loader issues. RetirementQueue now changes its closing predicate under the same queue mutex used by the worker's empty/wait check, releases that mutex, then notifies and joins. Queued owned retirements still drain; no filesystem work or observer join runs under the queue or authoritative Runtime request lock. The shutdown regression holds that mutex while another owned thread closes the queue, verifies the predicate stays unchanged, then releases and joins; a separate subcase verifies queued ownership drains.

The Runtime's admission receives the original absolute Instant, including the wake/receive check. An already-ready capture cannot renew an expired call. Legacy duration-based preflight callers keep their adapter, while the actual Runtime uses the absolute interface. The child-wait regression's controlled compiler finishes between the original cutoff and the reset cutoff: the real deadline times out, while the explicit reset countermodel succeeds. Both own child trees are waited/reaped; this is a controlled process fixture, not real TeX acceptance.

Compiled-document counting now retains and cancels the actual detached loader. One engine awaits that loader before starting at most one latest pending request; superseded requests do not create chains of waiting tasks. Generation, workspace and operation checks refuse abandoned completions, including recovery of the same request. Cancellation is checked between bounded reads and PDF page extractions, and around hashing/parsing. One synchronous filesystem/PDFKit call remains non-preemptible, so replacement waits for it; no hard I/O containment is claimed. The headless Store regression blocks its own loader, cancels/replaces several arrivals, and checks maximum one extraction, actual cancellation and the latest retained artifact. It is new hosted-native evidence pending, not a local Swift run or live GUI/AX result.

Current targeted command/result: normal `cargo build --offline --locked --jobs 1 -p latexide-ffi`, FFI-unit and separate Build-unit no-run builds PASS. Exact current discovery and individual ten-second selections yield20 Runtime PASS and2 Build deadline PASS, with zero failed/ignored/unrun in those selections. Current normal C ABI/authenticated Session/explicit Save and three strict Python pin/catalog controls PASS with own StopJoin/endpoint cleanup. Three new Rust compiler phases bring this authorization's consumed total to14; the original seven native phases and all older failures/cohorts remain separate. No new local Swift build, dependency, wire/header or product feature. Exact new published HEAD's hosted CI, full independent review/conversations, fresh base, protected merge and actual main-CI are still required. Mac/headless evidence does not establish Windows/Linux desktop, live GUI/AX/speech, SEC/release or whole-issue acceptance.



### PR276 retained association and atomic host/input registration — 2026-12-05

Full review6203631521 identified four current-source defects. The Store now reuses a retained artifact only for its exact already-admitted workspace/operation/original DTO-path association, before any new pathname lookup. Count and preview keep the same held bytes even after the name becomes a symlink. New associations still perform the full canonical-parent/no-follow/type/size/identity/hash admission; the source regression checks both retained reuse and refusal of a new symlink association. It is hosted-native evidence pending, not a local Swift run.

BuildSupervisor supplies the exact canonical main path it selected to the Runtime admission. The observer returns its own admitted canonical main, and a mismatch refuses before compiler launch. The integration control starts with a main-to-draft symlink, lets the supervisor select draft, atomically installs a regular main before observer admission, and requires failure without launching the controlled compiler. The supervisor retains the old eight statuses plus one private pending registration until the host commits; commit evicts the same FIFO operation as Runtime, abort removes only the unreturned new record and signals cancellation. A genuine injected bind refusal tests this rollback without forcing an OS resource failure. Old operation lookups and all eight binding/status pairs remain intact.

The configured-alias identity regression now creates its replacement outside the observed project and renames it over the existing same-target alias atomically. No missing-name interval can mask an absent identity comparison. Configured routes also retain alias identity/raw targets outside the project root; only project-anchored route entries become traversal exclusions. Equivalent filesystem spellings of a private main route are compared by actual entry identity before following a link, without casefolding or globally granting aliases. Fresh regular main/generated output remain positive controls; unrelated source links still refuse.

Current targeted source: three offline/locked/jobs1 Rust builds PASS (normal Core/FFI and two distinct unit images), followed by exact discovery/23 Runtime +2 Build deadline methods PASS, one normal C ABI/authenticated Session/Save PASS and three strict Python pin/catalog controls PASS. Total new-authorization Rust phases17; original seven native phases and all previous errors/source cohorts remain retained and separate. New local Swift0. The complete exact-HEAD hosted CI/full review/conversation/fresh-base/merge/main-CI gates are still required.

Review disposition for the separate unverified PDF-format suggestion: the compiler supervisor's pre-existing success contract is exit0 plus its output-file check, not structural PDF parsing. The terminal signal is documented accordingly. PDFKit remains the Store's authoritative artifact parser and withholds an invalid count; valid textless PDFs remain previewable without a count. An unparseable successful output can retain its bounded metadata observer until staleness, FIFO eviction or close. This performance limitation is explicit; this patch does not add a competing PDF parser, wire export or UI-to-Runtime stop authority. No dependency, timeout/skip/nonce/source guard weakening or platform/GUI/AX/SEC/release acceptance is implied.



### PR276 own test roots under system temp aliases — 2026-12-05

Hosted run47532912577 on87c56348 found a test-fixture mismatch on macOS/Windows: the fixture retained a logical temp spelling while Workspace and compiler admission use a canonical main path. Ubuntu passed, but the aggregated required gate failed; macOS aborted after a second panic from an unwinding test Drop hook. These are retained failed results, not current full CI acceptance.

The fixture now canonicalizes its exclusively created own root before constructing paths. The actual canonical-main equality guard is unchanged. The cleanup regression reports lock/timeout facts to its explicit assertions instead of panicking from Drop during another assertion's unwind; it always joins the known own caller before asserting. Its lock-released, entered/returned, bounded cleanup and reservation oracles remain intact.

One precise counterexample runs the old H image under a new own same-volume temp alias: expected exit101/build_inputs_unavailable. One new cfg(test) FFI image then compiles the corrected source with the retained actual compiler argv, explicit source/cwd/SDK/extern/linkmap witness. This is a direct rustc unit build, not a fabricated Cargo artifact. All normal H compiled product inputs/modes and dependency artifacts match; those normal Core/Build/FFI roles are reused, not relabeled as fresh builds. No new normal/Build/Swift/C ABI build or successful business-cohort replay occurs. The three affected current methods pass under the own temp alias; discovery still contains the complete23 Runtime catalog. Unaffected H controls remain a separately labeled historical cohort until the new exact-HEAD full hosted gate runs.

New authorization Rust phases18 total, including this one corrected FFI unit phase; the original seven native phases and all old failures/metadata errors remain separate. Provider CodeRabbit initially refused H's full review due to its included-review quota; a skipped check is not review acceptance. The final exact source still requires current hosted CI, meaningful full review, resolved conversations, fresh base, protected expected-HEAD squash and actual main-CI. No scheduled task, dependency/wire/header/runtime semantic change, source-pin/skip/oracle/timeout weakening, live GUI/AX/TCC or broader platform/SEC/release acceptance.



### PR276 complete Windows configured-route queries — 2026-12-05

Current I run47534398310 passed all19 selected macOS integrated gates (327 Python,663 Rust including661 normal methods+2 parent roles, native208 PASS/4 named unrelated opt-in SKIP), but Windows failed with ERROR_INVALID_PARAMETER87 during configured-route admission. The prior fixture-alias fix remains valid. The new Windows log isolated a separate normal-product bug: reconstructing a verbatim drive prefix component can satisfy is_absolute before its root separator, and that partial prefix is not a valid metadata query. Rust's Prefix implementation treats non-Disk prefixes as having an implicit root; see the [primary standard-library source](https://doc.rust-lang.org/src/std/path.rs.html).

Configured alias observation now enumerates complete named ancestors from the original absolute path rather than issuing queries on reconstructed partial prefixes. Every named alias still records its actual identity and raw target. The destination directory/volume identity remains bound; source traversal exclusions, equivalent-private-entry refusal, canonical selected-main matching, quotas, non-follow policy and deadlines are unchanged. A new ordinary Runtime method checks exact verbatim-drive and verbatim-UNC entries on Windows and POSIX entries on Unix, plus actual own-directory metadata queries. UNC parsing in that method does not open a foreign share. Actual Windows acceptance still requires its new hosted run; a local Mac result is not a Windows runtime result.

Current source: fresh normal Core/FFI and FFI-unit builds PASS under offline/locked/jobs1; exact current discovery and24 Runtime controls PASS with zero failed/ignored/unrun in the selected local cohort. Current normal C ABI/authenticated Session/Save/StopJoin also PASS. Unchanged Build deadline source/results are rechecked and retained under their H role without another local replay. New authorization Rust phases20 total; original native7 and all prior failures, provider-quota refusals, raw/proof/images remain distinct. New local Swift0. This source still requires current exact-HEAD full hosted CI, meaningful full review, resolved conversations/fresh base, expected-HEAD protected squash and actual main-CI. No dependency, wire/header, global alias, settings/bypass, scheduled task or broad GUI/AX/SEC/release acceptance is added.



### PR276 resumed current review6203980283 closure — 2026-12-05

Direct user continuation resumes the paused f4578 source without resetting the consumed20 Rust phases or original native7. That HEAD's eight successful checks did not imply full review acceptance: seven scoped actionable findings remained, all retained with the pause history.

Compiler execution now waits for the exact pending host registration to commit under its own mutex/Condvar. Abort signals cancellation and removes only the unreturned new record; no successful compiler result, last-successful-PDF replacement or true terminal notification can precede commit. Pending registration consumes the original absolute deadline. An unwinding host preflight is caught, publishes Failed and the unsuccessful terminal signal, and does not leave the compiler busy after transaction resolution. Existing returned error/cancel/timeout semantics, FIFO8 and owned child cleanup remain. Tests genuinely check a prior success A, aborted B without a launch, committed C with success, a pending deadline without launch, and an owned preflight unwind followed by an accepted next build.

Input exclusions bind an actual parent-directory identity, on-disk entry name and node identity. Declared aliases retain their original stamp/raw-target/destination checks, including routes that enter below the project root through an outside alias. Only those explicitly configured project-local entries are excluded. Both raw capture and metadata reobservation resolve the current private entries; a private file in filesystem-equivalent .LaTeXiDe storage does not stale the source, while a distinct same-spelled directory on a case-sensitive filesystem remains input. Differently named same-target links continue to refuse. Exact name wins during bounded entry resolution; ambiguous identity-only matches refuse rather than granting an alias. Main-route, source quota, no-follow, source/image/nonce and deadline guards remain strict.

The expired-admission regression now queues a real successful message before calling Admission::wait and includes the live-deadline positive counterpart. It does not infer a queued result from the observer's earlier ready flag.

The Store distinguishes a failed artifact request from an active load and permits at most one new loader for that failed association after a fresh full artifact admission. Missing-path validation starts no work and does not spend the one loader retry; successful retained snapshots are unchanged. Repeated failure is capped until a new association/build/reset. This explicitly changes failed-load recovery to one bounded readmission (including stable recovery after a rejected read); it never reuses a failed read's bytes or bypasses no-follow/identity/hash/size guards. The ordinary headless XCTest removes its own artifact after admission, proves unavailable-path refusal, restores it, observes recovery once, and verifies repeated errors allocate only two total loaders. This Swift delta is hosted-native UNRUN locally; no local Swift build or GUI execution is implied.

Current targeted validation: three offline/locked/jobs1 builds PASS (normal Core/FFI and separate FFI/Build unit images); exact discovery and27 Runtime +5 Build methods PASS, zero failed/ignored/unrun in those selected local cohorts. Current normal C ABI/authenticated Session/Save/StopJoin PASS. New authorization Rust phases23 total; all earlier cohorts/errors/rate-limit refusals and original native7 remain separate, not summed as unique methods. Current exact-HEAD full hosted CI, meaningful complete review/conversations, fresh base, protected expected-HEAD squash and actual main-CI remain gates. No dependency, wire/header, gate/skip/oracle weakening, scheduled task or broad desktop/GUI/AX/SEC/release acceptance is added.



### PR276 external-route and pre-cancelled admission review closure — 2026-12-05

The full review6205875880 on0ec9b6c requested five scoped changes despite that HEAD's eight successful checks. All previous source/raw/receipts, pause history and original native7 remain preserved. Three actual new regressions first failed on the old execution flow: a traversable/writable external output whose parent cannot be listed, a volume-anchor exclusion with no named entry, and an observer cancelled before admission that still started filesystem setup.

Configured-route admission now resolves each canonical parent and checks project containment before resolving an on-disk entry. External parents require traversal, not directory enumeration; the canonical destination identity and every declared alias stamp/raw target remain checked. A volume/share anchor has no named entry to exclude, while project-local named output/cache entries retain exact parent/name/node bindings. The anchor regression makes no write at a volume root and the Windows parser-role arm makes no access to another drive/share. The writable-parent control restores only its own fixture permissions before assertions and cleanup.

The owned observer checks cancellation before entering admission. Raw admission, configured-route queries, entry-resolution loops and observation walks check the same stop flag before subsequent filesystem work. Cancellation does not interrupt an already-running filesystem call, and owned close still joins its workers; this is not hard containment or a worst-case filesystem latency guarantee. Source identity, no-follow, quota, selected-main, original deadline and alias guards remain strict.

The negative compiler controls require the actual exit codes7 and0 plus admission ready, so a preflight refusal cannot satisfy the terminal-observer test. The byte-identical binary replacement is staged outside the observed project and uses same-volume atomic replacement (rename on Unix, MoveFileExW REPLACE_EXISTING on Windows), keeping its pathname continuously present; the independent missing-file control remains.

Actual commands/results: one targeted cargo test -p latexide-ffi --lib --no-run --offline --locked --jobs 1 RED carrier, then corrected cargo build -p latexide-ffi --offline --locked --jobs 1 and a separate corrected FFI-unit image, all PASS compilation. Exactly3 preregistered EXPECTED_RED methods and the corrected current30 named Runtime methods are separate cohorts; corrected30 has zero failures/errors/ignored/unrun. Current normal C ABI/authenticated Session/Save/stale/StopJoin PASS. The unchanged Build5 compiled-source/image role is hash-checked and reused without replay; it is not a new local five-method run. New-authority Rust aggregate phases26 total, prior23 preserved, original native7 separate; new local Swift0. RED and GREEN source/plan manifests have distinct retained roles, including the recorded own manifest-reader correction.

This two-Rust-path review delta changes no Swift bytes, public C ABI/wire/header, dependency/lock, timeout, quota, skip, oracle or CI gate. Fresh exact-HEAD full hosted CI, complete independent review/resolved conversations, fresh base, expected-HEAD squash and actual main-CI remain required. Local same-host controlled fixtures are not real TeX, Windows/Linux desktop, live GUI/AX/SEC/release acceptance; sequential custody hashes are not signed, OS-atomic or same-UID immutability guarantees.



### PR276 Windows atomic-replacement fixture — 2026-12-05

Hosted run47569927246 retained a real Windows failure in binary_hidden_added_missing_and_replaced_inputs_are_not_fresh: MoveFileExW returned zero/AccessDenied5. The three new admission regressions were not the failing Windows branch. This is preserved as a failed current-source cohort, not a Runtime staleness assertion or green full gate.

The replacement fixture now pauses its own metadata observer at the acknowledged between-walk boundary before replacement, so its owned file handles cannot overlap that mutation. The helper returns the exact OS result; the observer is resumed before asserting replacement success and staleness. Replacement remains same-volume atomic with the pathname continuously present, no delete/recreate interval, retry/fallback, share-mode/ACL/OS change or weakened oracle. The dedicated missing-file arm stays separate. This deterministic fixture boundary must still be confirmed on the new Windows hosted run; the old error alone does not establish a kernel-level cause.

Actual targeted validation: one new offline/locked/jobs1 FFI-unit image PASS and exactly one affected named Runtime method PASS locally. The other29 Runtime methods, unchanged normal FFI/Core archive and prior normal C ABI scenario are not replayed; normal reuse is tied to a fresh comparison of all actual normal compiled inputs and retained images, with its original source/HEAD role preserved. New-authority Rust phases27 total, prior26 and original native7 preserved; local Swift0. No production Rust, public ABI/wire/header, dependency, timeout/skip/guard or Runtime behavior changes are in this fixture-only correction. Fresh exact-HEAD full hosted CI, complete review/conversations, fresh base, protected expected-HEAD squash and actual main-CI remain gates. No Windows/Linux desktop, live GUI/AX/TCC/SEC/release acceptance is inferred.



### Preserved BUG273 qualification history from the reusable skill

Historical blocked checkpoint before the direct Runtime authorization: the third finding was an unresolved product dependency: Runtime records only documents open at build admission, so an included chapter later opened/edited/saved through MCP can remain absent from build_revisions and return stale=false. A UI-only latch is insufficient. Full authoritative build-input capture/staleness needs a separately bounded Runtime/BuildSupervisor integration; current Rust source is preserved. This packet is not merge-ready even if its other CI gates pass. Do not waive the open review, import a live worker or claim main/GUI/AX/SEC/release acceptance.

The37b5843a macOS run47453576647 passed the strict shared/P01 chain after Core partitioning, but native XCTest trapped on a missing positive artifact before a complete suite summary. Preserve that failure. Foundation URL standardization can remove the physical system prefix and leave an alias; this is incompatible with a complete-path no-follow open (Apple NSURL standardizingPath and open(2) contracts). Admit realpath(root) and realpath(parent) once, compare the exact expected generation directory, reject NUL and leaf symlink, and retain an immutable POSIX path for both O_NOFOLLOW_ANY and final lstat. Do not resolve a possibly retargeted parent at load time. Keep matching realpath/free and all descriptor/bytes/digest/quota guards. Positive artifact unwraps now throw an informative strict test failure rather than abort the entire suite; the existing path test also refuses NUL input. No new local native process was started; fresh hosted CI must qualify this source. At that historical37b5843a checkpoint, Runtime build-input/MCP staleness was unresolved and there were no Rust product changes. The later authorized Runtime input-admission/cached-observer integration supersedes this dependency status; see the current handoff and ui.md reference. Current-head CI/review remain separate gates.


### PR276 source quota, committed latest and Windows metadata access — 2026-12-05

Full review6206189519 on the eight-check-green c07 source still requested three functional corrections and one skill-history cleanup. Two real Rust regressions first failed on the old branch: the actual raw/metadata filesystem walkers at a three-source compile-time boundary counted excluded private entries, and the FFI test carrier's actual normal BuildSupervisor dependency exposed its pending record through latest(). These EXPECTED_RED results are separate from all earlier successful cohorts.

The production source quota stays hardcoded at10000 entries in both wrappers. Only non-excluded sources consume it after exact lexical/entry-identity role checks. A separate bounded scan budget adds only the two caller-configured output/cache route shapes and two private roles; it is derived before reading source contents, not from observed files. Physical-entry resolution uses the same bounded role allowance. The test exercises literal10000 accepted sources, excluded-role work,10001st-source refusal and scan overflow as Rust counter controls, plus real excluded/private and extra-source refusal through the same actual walkers at the smaller compile-time boundary. It does not claim ten thousand filesystem fixtures or extra method counts. File64MiB/total256MiB/depth64, no-follow, identity, raw-byte and original deadlines remain unchanged.

BuildSupervisor.latest() skips only the exact pending registration ID. Explicit host status-by-ID remains available, the independent pending-registration busy guard remains, abort restores the prior latest and commit makes the new record visible. The normal-library control checks empty history, prior committed terminal state, pending abort and commit; its non-executable sentinel compiler is never launched because each preflight deliberately refuses.

Windows metadata-only handles request FILE_READ_ATTRIBUTES0x80 instead of GENERIC_READ. Reparse-point/backup flags and all handle identities remain; actual source-content opens retain read access and before/after byte/identity checks. The Windows-only regression saves the original DACL of its own temporary external parent, denies only listing while allowing owner attribute/traverse/write rights, checks real input admission and restores the original DACL before cleanup. It performs no token query, external drive/share access, global ACL/policy change or subprocess. This Windows branch is locally UNRUN and requires the new hosted Windows result.

Actual commands/results: one direct pinned rustc RED FFI-unit carrier linked only retained, verified normal dependencies; then current cargo build -p latexide-ffi --offline --locked --jobs1 and separate cargo test -p latexide-ffi --lib --no-run --offline --locked --jobs1 images PASS. Two EXPECTED_RED controls and current32 named Runtime PASS are separate cohorts, zero current FAIL/ERROR/ignored/unrun in the local selection. Current normal C ABI/authenticated Session/Save/stale/StopJoin PASS. The new normal Build source is qualified by its actual normal dependency and public latest control; old Build5 unit evidence is historical and is not retagged or replayed locally. New-authority aggregate Rust phases30 total; prior27 and original native7 preserved, local Swift0.

Duplicate chronological skill transcripts are retained in this ledger, with reusable skill/reference links and the current contract kept separately. Fresh exact-HEAD full hosted CI/meaningful full review, resolved conversations, fresh base, protected expected-HEAD squash and actual main-CI remain gates. No dependency/wire/header/timeout/skip/oracle weakening, scheduled task, GUI/AX/TCC/live preferences or Windows/Linux desktop/SEC/release acceptance is added; same-host sequential custody is not an OS-atomic/signed/same-UID immutable guarantee.



### Preserved additional BUG273 guidance history

Historical checkpoint before direct Runtime authorization: the third finding was an unresolved product dependency: Runtime records only documents open at build admission, so an included chapter later opened/edited/saved through MCP can remain absent from build_revisions and return stale=false. A UI-only latch is insufficient. Full authoritative build-input capture/staleness needs a separately bounded Runtime/BuildSupervisor integration; current Rust source is preserved. This packet is not merge-ready even if its other CI gates pass. Do not waive the open review, import a live worker or claim main/GUI/AX/SEC/release acceptance.

The37b5843a macOS run47453576647 passed the strict shared/P01 chain after Core partitioning, but native XCTest trapped on a missing positive artifact before a complete suite summary. Preserve that failure. Foundation URL standardization can remove the physical system prefix and leave an alias; this is incompatible with a complete-path no-follow open (Apple NSURL standardizingPath and open(2) contracts). Admit realpath(root) and realpath(parent) once, compare the exact expected generation directory, reject NUL and leaf symlink, and retain an immutable POSIX path for both O_NOFOLLOW_ANY and final lstat. Do not resolve a possibly retargeted parent at load time. Keep matching realpath/free and all descriptor/bytes/digest/quota guards. Positive artifact unwraps now throw an informative strict test failure rather than abort the entire suite; the existing path test also refuses NUL input. No new local native process was started; fresh hosted CI must qualify this source. At that historical checkpoint, Runtime input/MCP staleness remained unresolved; the later authorized operation-owned admission/observer integration supersedes this status.


### Runtime build freshness includes unopened inputs

`crates/latexide-ffi/src/runtime_build_inputs.rs` binds an operation's conservative project-local input superset at admission, separately from the open-document revision vector. Bind raw bytes/fingerprint, file and directory identity, owner and monotonic document revisions; reobserve against that same admitted domain and latch uncertainty/change until a new operation. Read-only opening must not mark a build stale; an MCP edit/explicit Save or edit/Undo ABA must. Exclude only the declared generated/private domains and refuse a main within them; symlink, absent/unknown, quota or read failure must never become fresh. Keep same completed PDF bytes bound to the old operation in the regression. A UI edit latch cannot replace this Runtime check. Input observations are bounded sequential reads, not a compiler sandbox or atomic snapshot. Native C ABI/authenticated Session evidence remains distinct from unit images and real TeX/GUI acceptance.


Build-input freshness must not hash/read a project on the UI/status path or while holding the Runtime lock. Prepare only immutable configuration/revision data there; gate compiler start on owned off-thread raw admission, using the existing deadline/cancel. Pending/refused input availability is distinct from a stale latch. Cache raw observations until metadata/name/identity/change signals invalidate them; document observer latency and filesystem limits rather than claiming atomic containment. Every result stays bound to its operation, owner and observation generation; a delayed unchanged result can never clear stale. Stop/unpark/join owned observers. Retain the latest eight build admissions with an insertion-ordered queue and evict both revision/input maps together, never by wall-clock ID text order. Regressions must cover a paused observer with responsive status/cancel, no repeated raw hashing, no compiler launch before successful admission, and deadline failure without stale-result resurrection.


### PR276 completed admission and configured link closure — 2026-12-05

Full review6206625567 on the eight-check-green c758 source requested a discriminating metadata quota assertion, copied-skill document links and a complete-capture recheck before ready/send. Its additional unverified configured-target-chain report was reproduced as a second real Rust assertion failure. Two EXPECTED_RED controls are retained separately: a deterministic private pause after the complete raw capture allowed an edited chapter through the old success boundary, and an external configured link reaching a project-local link was wrongly treated as unrelated source. Neither result is a current positive qualification.

The observer now requires the entire completed capture to pass the same strict metadata/entry/destination check before setting ready or delivering success. Refusal and the existing stop/deadline remain; this narrows the filesystem race window without claiming an atomic snapshot. The test-only pause is absent from normal cfg(test)=false. Configured routes also bind links reached through a link target, with at most64 link expansions and4096 named metadata queries. Only that caller-configured bounded closure adds excluded-role scan work before source observation; the source quota stays10000, depth64/file64MiB/total256MiB and raw no-follow/identity checks remain. Same-target sibling source links still refuse, replacement of an admitted intermediate link invalidates, and cycles refuse.

The metadata quota assertion uses a matching four-file snapshot, accepts it at the private test limit4 and requires the exact quota error at3; it can no longer pass merely because an extra file is absent from the snapshot. Published GitHub links preserve access to the handoff/ledger when the skill is copied; skill-internal links remain relative.

Actual local command/result: one direct pinned rustc FFI-unit carrier linked retained, verified normal Core/Build dependencies; the two exact new methods each produced the intended assertion RED within10s. New-authority Rust phases31 total, previous30 and original native7 preserved, local Swift0. No new current normal FFI or GREEN unit/case result is claimed locally: the retained RED image/linkmap and earlier evidence leave insufficient own4GiB space for another complete linked unit with its map. The corrected production source, quota assertion and new methods therefore require the already-authorized fresh maintained hosted normal bootstrap, unit/partition and C ABI checks on the published HEAD. Old cfgfalse FFI libraries are historical, not retagged as current. Exact-HEAD full meaningful review/conversations, fresh base, protected expected-HEAD squash and actual main-CI remain gates. No dependency/wire/header/timeout/skip/quota/sandbox weakening, GUI/AX/TCC/live preferences or desktop/SEC/release acceptance is added; same-host sequential custody is not an OS-atomic/signed/immutable guarantee.


### PR276 configured-route empty-tail correction — 2026-12-06

The first current hosted run47580132058 caught a real defect in the new configured-link resolver: unconditionally pushing an empty remainder appended a terminal separator, so no-follow metadata could query the link target directory instead of the next link node. Ubuntu's actual FFI cohort retained102PASS/1FAIL, including positive completed-capture refusal and the discriminating quota test; this is not full shared PASS. The failing method and full decoded raw are retained separately.

The correction never pushes an empty remainder and rebuilds named query paths from Path components so a caller-supplied trailing separator also cannot hide the link node. Prefix/root and parent components remain; this is not canonicalization, casefolding, a source-pin update or an identity fallback. The same maintained method also checks the configured route with a trailing separator before its existing same-target-sibling refusal, intermediate-link replacement and cycle assertions. No source quota, bounded hop/query work, raw/metadata identity, byte, stop/deadline, skip or sandbox guard changes.

No additional local compiler or successful case replay was started. Previous Rust31/original native7 and all failed/source/image/receipt history remain. The corrected four-file overlay references the exact immutable622-source predecessor for every other byte; it is an explicit preparation manifest, not a local Git checkout or locally compiled normal image. The published full tree and maintained hosted Git checkout must match all622 blobs/Git modes, then fresh current normal/unit/C ABI/three-OS CI, full review/conversations, protected expected-HEAD merge and actual main-CI remain required. GUI/AX/TCC/live preferences, Windows/Linux desktop and SEC/release acceptance remain separate.


## PR276 full-review6207172470 source correction — 2026-12-06

Actual hosted RED: canonical workflow run47590470358 at9a5ad0 executed the two new Runtime methods; queued_admission_refuses_an_already_invalidated_capture and first_open_clean_generated_revision_does_not_invalidate_admitted_sources both failed their named assertions, with FFI103PASS/2FAIL/0ignored. Other retained cohorts and earlier green heads remain distinct. The independent P02 coverage concern is a source-role mismatch, not dropped canonical coverage: base/current catalog and selection ASTs agree, eight real-catalog inert selector controls distinguish complete canonical/workspace/FFI from partial/duplicate selections, and the added maintained Python method passed once locally.

Changed existing runtime_build_inputs.rs shares stale admission state across the observer/receiver and caches the completed immutable admitted map in OnceLock<Arc<Snapshot>>. Cancellation/deadline precedence and refusal codes remain; newly opened clean generated files no longer stale admitted sources, while known revisions, dirty documents and newly opened admitted-source edits retain their checks. CompiledDocumentCharacterCount.swift rejects whitespace-only extracted pages before accumulating their counts, after existing byte limits. Existing tests retain every prior assertion; the native extraction-boundary fixture is within its existing canonical method.

The source-only overlay is not a local Git checkout or fresh local normal image. Execute only the required hosted canonical Planning/Runtime current-source pipeline; require actual normal/unit/caller/image/nonce/parent/selection outcomes, a meaningful full current-head review, fresh protected merge gates and actual main-CI. No local native phase was added (Rust31 plus historical native7 unchanged), no timeout/skip/role/catalog/source pin or quota was relaxed. Future hosted/main results must be recorded with their real heads and runs, not retagged from the preceding RED or earlier green source. Same-host/controlled/inert and real native roles remain distinct; no desktop Windows/Linux, GUI/AX/TCC/SEC/release claim follows.


## Core5 guarded document close and local shared qualification — 2026-12-10 (UNAPPLIED publication candidate)

Prepared the exact main-relative five-Core/four-CI delta above main `b669f0728e2fea3160aee1b2f2ec964a47814001`; no wholesale624-source or Workspace/Runtime import. P01 admits only the declared six Core5 Cargo controls in an exclusive private namespace with exact source/image/parent/nonce/result/cleanup binding; P02 retains its old16source roles plus the two explicit new Core5 paths. Exact hash/mode/catalog and zero/missing/duplicate/foreign/unclean refusal guards remain. Windows permission behavior is modeled only in the inert test; Mac uses real stat and wrong-mode refusal still fails.

Closed actual command: `python3 integration/registry/verify.py --profile shared --offline --timeout 300`, with caller-pinned Cargo, locked/jobs1 and900s whole-run bound. Shared-3:11/11required PASS,392.949s/exit0;333Python,685Rust,3seam,queue,8PDF,3+2Session actual cases and6+6inert Session guards separately. Private HEAD8710fee34577… / selected1df41446…; formal Main6 six methods/12observations is a subset, not12unique methods. Shared report SHA `5822698359728965d7f6e783a5b6ab4abb225309c124823bd53c6917d8eaf4ab`; receipt SHA `33c95235be7fa736f29072acf05ba4585a3fd60213642c7c898d03bc9c0ab573`; cold readback PASS.

This publication-readiness task performs only read/hash/copy and four mechanical DATA checks, exact patch apply/reverse and privacy/path checks. No compiler, normal bootstrap, native/shared replay or public operation. The tested nine code/test/CI files are unchanged; three docs/skill appends have a new source identity and require fresh published-HEAD CI. Earlier shared2's135PASS/34fixtureFAIL and cache error remain retained; old43artifact+35depinfo copies were kept before canonical target clean. The TableComposer33 preview and live checkpoint/VFS/CR04/registry packets are excluded. Publication needs exact payload authority, fresh base/check-app/review/conversation gates, protected expected-HEAD merge and actual main-CI. No scheduled task or automatic next work.

### Core5 PR280 CI-F01 — 2026-12-10

Run48651118848 / HEAD7f61a8c2 retained Windows coordinator RED (333 methods:318 passed, six failed methods, nine skipped; one failure plus six error instances). The isolated fix changes only the two inert Core5 marker generators through a shared native `Path` helper and adds opposite-separator refusal to the existing contract method. Production Core5 bytes and the strict reader remain unchanged. Source parsing and patch checks are DATA evidence, not a local suite/native PASS; the changed source requires fresh hosted checks and full exact-HEAD review before protected merge and actual main-CI.

### Core5 PR280 review6288881966 — 2026-12-10

The full current12 review found a missing saved VFS baseline after implicit history reopen and paired START/CLEANUP duplicate admission. Both were confirmed against current control flow. Qualification is now after successful durable history publication, so failed/uncertain rollback paths do not acquire a new baseline or Save ACK. Maintained r3 covers implicit Undo and Redo with dirty analysis and unchanged disk except an explicit Save; the existing six Rust method identities stay fixed. One added inert Python method checks the duplicate pair and a distinct r4 identity (334 coordinator methods expected from discovery, not a PASS claim). Rebound only the two changed product/test hash/size pins in the unchanged9/18 catalogs. Static source/AST/patch checks are DATA; new hosted source/image/check/review results remain pending, with local native0.

### Core5 PR280 retained literal correction - 2026-12-10

Run48656976006 at2483de12 retained coordinator334:333PASS/1FAIL on macOS and Ubuntu; the only failure was the independent P02 Workspace literal still naming the pre-review bytes. Updated that independent literal to the exact reviewed Workspace blob (fa6508e6...), already required by both production9/18 catalogs. The missing/wrong-literal refusal test remains unchanged. This corrects the CI fixture pin, without changing product source, quota, catalog or oracle behavior. Rust r3 was UNRUN behind that failed prerequisite; its first current-source run and full review remain required. Local native0.
