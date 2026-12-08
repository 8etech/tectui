# MVP acceptance traceability

All MVP cases are **unrun**. This plan maps the governing [MVP gate](../../AGENTS.md#122-mvp-release-gate) and [procedural specification](../development/ACCEPTANCE.md) to the proposed [work items](IMPLEMENTATION-PLAN.md). The [M0-02 report](M0-02-REPORT.md) consolidates separate experimental feasibility evidence and the outstanding native checks. It leaves this release gate intact.

## Shared fixture and evidence

Version the Connection Form source, mock values, sample inputs and invalid variants. The fixture starts with username empty, Remember false, and status Ready. Connect records the exact committed username and sets Working. A test-controlled release signal lets the worker report Connected. Include an event processed between Working and release. Use bounded waits for named observations and preserve errors on timeout. Store evidence and captures outside source fixtures unless deliberately versioned.

Report tested revision, build/feature settings, crate and toolchain versions, OS/display server/architecture, renderer/adapter, device scale and fonts, commands, procedure, expected and observed result, PASS/FAIL/SKIP/BLOCKED, artifact locations, totals, and known defects. Use stable ID lookup in most tests and supplement it with coordinate hits and native platform input. Keep assertions for events and document/state changes alongside any captures.

### M1-01 evidence

The checked-in Connection Form and portable regressions cover part of the following scenarios. Full workflow status remains unrun. [M1-01 results and commands](M1-01-REPORT.md)

| Scenario | Verified in the headless core | Remaining workflow evidence |
| --- | --- | --- |
| MVP-01 | The reference source loads and validates with the required controls, hierarchy and bindings. | Native Studio authoring and save. |
| MVP-02 | Canonical serialization preserves IDs, hierarchy, property data, mappings, child order and optional extension data. Repeated serialization yields identical canonical bytes. | Reopen in Studio and save without edits. |
| MVP-06 | The reference form validates two-way string and bool bindings and a typed Connect action mapping. | Native editing and activation, Rust handler invocation and payload observation. |
| MVP-09 | Malformed input and incompatible bindings return scoped diagnostics without panic or file mutation. | Real CLI and Studio reporting, edit rollback, stale-file conflict and preservation of the last valid document and history. |

### M1-02 evidence

The editing and persistence suite adds headless evidence for the following scenarios. Studio and full MVP workflows remain unrun. [M1-02 results and commands](M1-02-REPORT.md)

| Scenario | Verified in the headless core | Remaining workflow evidence |
| --- | --- | --- |
| MVP-01 | Typed edits build a valid hierarchy and persist canonical source. | Native ribbon authoring and saving through Studio. |
| MVP-02 | Save and reopen preserve canonical bytes and persistent identity. Already canonical no-op saves do not rewrite the file. | Studio reopen and no-op save. |
| MVP-03 | A typed literal or composite edit is undoable and redoable. Undo can restore saved bytes and clear dirty state. | Inspector interaction, preview and persistence through Studio. |
| MVP-04 | Reparent and reorder preserve persistent IDs and intended child order. | Canvas interaction and responsive runtime geometry. |
| MVP-09 | Invalid transactions roll back. Injected write failure, Windows sharing failure and stale-file conflicts preserve the previous file where it still exists and retain local history. | CLI and Studio error reporting and the invalid-preview workflow. |

### M1-03 evidence

Executable tests use the public CLI on Windows NTFS and Linux ext4 under WSL2. These cases provide supporting evidence. The full MVP scenarios remain unrun. [M1-03 results and commands](M1-03-REPORT.md)

| Scenario | Verified in the CLI | Remaining workflow evidence |
| --- | --- | --- |
| MVP-01 | Create an unused file with a canonical validated Window. | Native creation and saving from Studio. |
| MVP-02 | Inspect and validate canonical, noncanonical and read-only files with byte preservation. Inspect exposes persistent IDs, hierarchy, properties and bindings. | Reopen and no-op Save through Studio. |
| MVP-09 | Malformed or incompatible documents return structured CLI diagnostics and leave input bytes intact. Missing or inaccessible files have an I/O exit. | Studio feedback and the invalid-preview workflow. |
| MVP-10 | Inspect and validate through an actual CLI process using the documented JSON and exit codes. `new` refuses to overwrite an existing document. | CLI mutation of existing source, rejected-edit rollback at the CLI, and Studio reopen. |

## Scenario matrix

| ID | Work items | Required procedure | Evidence and pass condition |
| --- | --- | --- | --- |
| MVP-01 | M1-01/02, M4-01/02 | **Studio native interaction.** New, insert responsive containers and all fixture controls from the ribbon, author properties, declare the typed contract and mappings, and save. | Action record plus saved source and strict validation. Verify required controls/hierarchy and references and that no manual JSON step was needed. |
| MVP-02 | M1-01/02, M4-01 | **Studio + document regression.** Close and reopen the canonical file, check hierarchy, names, IDs, order, properties, bindings and events, then Save with no edits. | Compare parsed snapshot plus before/after file hash or bytes. Unit tests also cover unknown optional extension data and explicit noncanonical formatting policy. |
| MVP-03 | M1-02, M4-01 | **Studio native interaction.** Edit the label in Inspector, observe layout, undo, redo, save and reopen. Check dirty state at saved revision. | Values in Inspector, runtime preview and serialized source match each step. Visible control and engine outcomes are both recorded. |
| MVP-04 | M2-01/02, M4-03 | **Studio + native runtime.** Drag a child in a responsive container, observe insertion targets, then run and resize the saved form at two logical sizes. Test invalid/cancelled gesture. | Document diff changes order/parent constraints as intended, geometry preserves padding/spacing/alignment, and invalid/cancelled gestures preserve bytes/history. Record geometry and resize observations. |
| MVP-05 | M0-01, M2-01/02, M4-02/03 | **Studio + same-renderer standalone comparison.** Use mock input in Preview and activate Connect. Exercise matched viewport/font/scale, Design mode interception, Preview focus and offset pointer routing. | Mock log contains correct payload and count, real application handler counter stays zero, source unchanged. Record matched geometry/semantics and native focus/input paths. |
| MVP-06 | M1-01, M3-01, M4-02 | **Native Rust app + headless regression.** Run saved form, enter `alice` plus a Unicode test variant, toggle Remember, and activate Connect. Include keyboard activation in separate run. | Store reflects committed string and bool and registered Rust handler receives one correctly typed action with the current value. Observe control interaction and action trace. |
| MVP-07 | M3-02 | **Native runtime + procedural check.** Trigger controlled worker, observe Working, interact before releasing worker, then observe Connected after release. Close in a separate case while completion is pending. | UI dispatch and repaint traces show responsiveness, ordered statuses and no stale write to the closed instance. No arbitrary sleeps for synchronization. |
| MVP-08 | M3-01/03, M4-01/03 | **Studio + app build/run.** Edit presentation in Studio without changing declarations, save, reload or rebuild and run the app with the same Rust code. | Contract manifest and generated output where applicable match. UI presentation changes and the typed action and state tests still pass. |
| MVP-09 | M1-01/02/03, M4-01/02 | **Negative fixtures + real UI.** Try malformed input and incompatible binding; also simulate failed edit/save and stale conflict. | Structured diagnostic and useful UI message; process/session stays available and last valid bytes and history remain usable. Draft never compiles as current preview. |
| MVP-10 | M1-03, M5-01 | **CLI process + Studio reopen.** Inspect and validate JSON output, type a valid edit against a copied fixture, reopen in Studio. Exercise one rejected edit. | Correct exit and stdout shape, deterministic relevant diff, expected Studio value, invalid edit rollback. |
| MVP-11 | M2-02, M4-02, M5-03 | **Native per claimed OS/backend.** Tab/Shift+Tab, focus indication, activation, text editing/selection, clipboard, actual IME composition/commit/cancel, DPI resize, and accessibility inspection/action. Test app and the form in Studio Preview. | OS-level evidence for keyboard, clipboard, candidate placement, IME and AT actions, paired with geometry and semantic observations. A headless tree is supporting evidence only. |
| MVP-12 | M3-02, M5-02 | **Clean environment package smoke test.** Build the distributable app, inspect dependencies, and run the actual form in a supported clean environment. | Document package and system dependencies. Native app operates without Studio, webview or undeclared external service. |
| MVP-13 | M5-03 | **Clean checkout suite.** Follow recorded prerequisites and checked-in procedures. Run Cargo checks, headless and CLI regressions, applicable native procedures and packaging smoke tests. | Commands, environment, revision, artifacts and exact pass/fail/skip/blocked counts can be reproduced. Missing required coverage keeps the gate incomplete. |

## Platform evidence plan

| Platform | Access and verification status | Planned native evidence |
| --- | --- | --- |
| Windows x64 | The isolated follow-up candidate passed native UIA Name changes, raw clipping reads, exact descendant events, pointer, keyboard and Unicode clipboard at 96 DPI. MVP implementation and acceptance are unrun. | Verify a supported dependency graph, native scaled DPI and IME, descendant UIA notifications, and clean-machine packaging against the production form. [External verification evidence](M0-EXTERNAL-VERIFICATION.md#available-verification) |
| Linux Wayland | No native session confirmed. | Record distro, compositor, renderer, scale and input method. Test real clipboard/IME and AT-SPI tree/action with a desktop accessibility client and packaging system dependencies. |
| Linux X11 | No native session confirmed. Track separately from Wayland and XWayland. | Record X11 session and supported scale path, input method, clipboard and AT-SPI. Capture IME spot placement and any documented platform limitation. |
| macOS | No native session confirmed. Architecture and oldest supported OS remain open. | Verify actual focus, Retina scaling/resizing, clipboard, macOS IME candidate placement, native accessibility tree/actions via Accessibility Inspector or VoiceOver plus action evidence, and clean package launch. |

For each release target record feature flags, OS version, architecture, native window/display path and graphics renderer. Keep an unavailable configuration visible as unverified. A build running under emulation or a CI compile check does not verify desktop input or packaging on a native session. Native coverage has to match any claimed support.

## Build checks and regression suites

- Establish exact commands for the harness, native launches and packaging in the work items. Once a workspace exists, run `cargo fmt --all -- --check`, `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`. Add supported feature combos and native/package runs separately.
- Keep versioned regressions for malformed and oversized documents/assets, extension preservation, atomic saves and conflict handling. Run pure unit/transaction tests headlessly. Add application tests for state/contract mismatches, IME commit ordering, focus retention, isolated mocks, and generated compile pass/fail when available.
- Capture visual regression images at specified fonts, viewport, device scale and backend. Track raster tolerances or dedicated platform images when justified. Native procedure records establish that ribbon and inspector controls invoke the commands and that OS interactions reach actual widgets.
