# TectUI implementation plan

The first product slice is a Connection Form authored from an empty Studio document, saved and reopened, then run as a standalone Rust app. A user edits the username, toggles Remember, submits the latest committed input, and sees status change when a local worker completes. The CLI can inspect and modify the same source. Work beyond the experiment remains proposed. See the [governing requirements](../../AGENTS.md), [product fixture](../PRODUCT.md#reference-application), and [acceptance traceability](ACCEPTANCE-TRACEABILITY.md).

[M0-01](M0-01-REPORT.md) demonstrated native Windows hosting. [M0-02](M0-02-REPORT.md) provisionally prefers Masonry. [M0-03](M0-03-REPORT.md) proved live accessible naming and raw off-screen reads with temporary patches and reproduced missing descendant notifications. The [external verification suite](M0-EXTERNAL-VERIFICATION.md) demonstrates a notification correction in the isolated Windows graph. Production runtime work remains gated on supported accessibility fixes, genuine composition, native scaling, independent native platform verification and owner acceptance.

[M1-01](M1-01-REPORT.md) delivered and verified the portable source, registry, diagnostics and canonical Connection Form. [M1-02](M1-02-REPORT.md) delivered document transactions, history and guarded saves. [M1-03](M1-03-REPORT.md) verified the local read-first CLI on NTFS and ext4 under WSL2. M1 meets its portable exit criteria. The runtime foundation gates still apply before M2.

## Proposed boundaries

```mermaid
flowchart LR
  Studio --> Editor[Editor transactions]
  CLI --> Editor
  Editor --> Core[Portable document and registry]
  Core --> Compiler[Validation and lowering]
  CLI --> Compiler
  Compiler --> IR[Validated interface]
  IR --> Generator[Derived Rust bindings]
  IR --> Runtime[Retained runtime]
  Runtime --> Platform[Native host and rendering]
  Studio --> Runtime
  App[Rust app and handlers] --> Runtime
```

The diagram shows data and service flow. In Cargo, the native runtime depends on portable contracts and the applications depend on their respective libraries. A proposed workspace starts in M1 with a portable `tectui-core` library and a local CLI. Keep the document and registry, validator/compiler, and editing engine as distinct modules initially. Introduce a native runtime library in M2, the Connection Form example in M3, and the Studio binary in M4. Export a small Rust facade as part of the runtime library initially. Split compiler/editor modules into crates when dependency inspection or consumers justify it. Place generator and harness modules beside the layers they exercise until separate packaging pays for a split. Avoid creating empty workspace members. [System architecture](../architecture/SYSTEM.md)

**Runtime boundary.** Lower the document to validated nodes with planned property defaults and typed state/action references. Keep foundation layout, renderer and widget handles inside runtime modules. The runtime maps persistent node IDs to instance IDs for introspection. It maintains separate app state and widget transient state. Studio owns selection and history. Studio places the shared runtime under its host with environment-specific input and composition plumbing, as proved in M0. Preview uses a separate sample store and mock handler registry. Both Studio and the CLI submit edits to the same transaction engine.

**Dependency order.** M0 can run alongside portable contract discussions. Product runtime work waits for M0 and the M1 validated representation. Studio command work can start against the M1 engine, but actual Studio acceptance waits for runtime embedding and bindings. Code generation can proceed beside Studio once the dynamic contract is stable. Early headless tests accumulate into the M5 clean-checkout suite.

## M0 — Feasibility

| Work item | Prerequisites | Scope, likely paths and outputs | Completion and risk |
| --- | --- | --- | --- |
| **M0-01** Prove one runtime in two hosts | Authorization; native session, backend and toolchain | `spikes/runtime-m0/`, fixture and README. Build the Masonry experiment for standalone and in-canvas rendering and platform interaction. Keep it isolated. | Produce locked dependencies and F-01–12 observations under the [spike procedure](FEASIBILITY-PLAN.md). Highest risk is focus, IME and accessibility across the canvas boundary. |
| **M0-02** Compare and propose a decision | M0-01 and M0-01A evidence | [Report](M0-02-REPORT.md) and [proposed ADRs](../adr/README.md) compare the runtime candidates and record a reference graph, supported fixes, and remaining evidence. | Evaluation complete. Production selection remains open until the acceptance conditions in the report are met and the maintainer approves. |
| **M0-03** Test remaining foundation gates | M0-02, portable M1, native desktop access | Isolated Masonry and AccessKit probes, native Windows regressions and portable procedures for remaining hosts. | Experiments complete. Foundation acceptance is blocked on a supported dependency configuration and remaining native evidence. [Blocker register](M0-03-REPORT.md#9-outstanding-blocker-register) |

**Exit.** A reproducible feasibility result, dependency/hosting decision backed by evidence, and initial architecture and format notes. An unresolved hard gate yields a follow-up experiment and an open foundation decision.

## M1 — Portable source, edits and CLI read path

| Work item | Prerequisites | Scope, likely paths and outputs | Completion and risk |
| --- | --- | --- | --- |
| **M1-01** Define and load the reference source | Agreement on portable boundaries, document and validation decisions | Root Cargo manifest/toolchain policy, `crates/tectui-core`, document spec and valid/invalid fixtures. Version, opaque IDs, bounded strict parsing, ordering, initial shared registry, typed declarations, extension and relative-path policy, diagnostics and validated form. | Canonical parse/write/parse is byte stable, references resolve, and invalid UTF-8, duplicate keys/IDs, unknown core or required extensions, type mismatch and over-limit inputs fail with stable diagnostics. Canonical goldens and unknown optional extension round trips. `cargo tree`/headless build verifies no native dependency. |
| **M1-02** Mutate and safely persist | M1-01 | Core transactions/history/save modules. Insert/delete/duplicate/reparent/reorder, set properties and layout, add declarations, bind/map, and compose reference-safe edits. Distinguish structural safety, draft diagnostics and strict save. | Tests assert same state/history after failure or cancel, undo/redo and redo-branch discard, stable IDs or fresh duplicate IDs, dirty tracking back to saved state, preservation on replace error, and detectable stale-file conflicts. Exercise save replacement on Windows as well as the primary developer OS. |
| **M1-03** Ship a read-first CLI slice | M1-01, M1-02 persistence | `apps/tectui-cli`. Create a minimal valid file, read-only inspect and strict validate. Document versioned JSON and error/exit behavior. | Integration tests invoke binaries on fixtures. JSON stdout parses with stable fields, stderr and exit statuses match contract, New refuses overwrite and reads do not modify bytes. |

**Exit.** The source is loadable, inspectable and editable with deterministic output and tested rollback. Support for a second format version adds explicit migrators and migration tests then. Unsupported version diagnostics are required from the first reader.

## M2 — Run the real document natively

| Work item | Prerequisites | Scope, likely paths and outputs | Completion and risk |
| --- | --- | --- | --- |
| **M2-01** Render a validated standalone form | M0-02, M1-01 | Native runtime/facade and fixture. Lower built-ins into retained instances with geometry/ID lookup. Implement row/column measurement, logical DPI, sizing, alignment, spacing, clipping and constraints. Resolve one real local relative resource with bounded lookup/decode and explicit dependency on its document root. | Native launch opens the fixture, resize affects expected geometry at several sizes, and measured headless geometry/hit clipping agree under known font/scale conditions. Missing/unsafe/oversized resources produce diagnostics, including traversal and redirected-path tests. Risk is mismatched measurement or containment. |
| **M2-02** Operate the form | M2-01 | Runtime events, redraw/invalidation, keyboard and pointer, accessible widget names/actions, text editing and platform bridge. Retain state during unrelated changes and expose narrow test observation of state, focus and geometry. | Headless procedural test resolves stable IDs and observes focus, hit testing and actions. Native test exercises resize, scale, pointer capture, keyboard activation, text editing and OS accessibility. Record clipboard and IME for each tested configuration. |

**Exit.** Launch the validated fixture in a native resizable app, operate the specified widgets and retain identity. Capture early platform evidence before expanding the widget catalog.

## M3 — Connect the Rust application contract

| Work item | Prerequisites | Scope, likely paths and outputs | Completion and risk |
| --- | --- | --- | --- |
| **M3-01** Deliver the typed dynamic form | M2-02, M1 contract rules | Runtime bindings, facade and `examples/connection-form/`. Validate initialized string/bool values and handlers before interaction. Wire username and checkbox two-way, status one-way and Connect to a snapshot of committed state. | Native form sends exactly one action with the expected payload. Test missing declarations/handlers, arity/type violations, programmatic echo suppression, unrelated update preservation and the documented IME submit policy. |
| **M3-02** Deliver the controlled worker | M3-01 | Runtime UI-context wake/update API, example worker and deterministic fixture control. Batch typed writes as agreed, schedule redraw, and document failure/stale-target handling. | Observe Working, dispatch another real event before releasing the worker gate, then observe Connected. A closing or replaced instance cannot receive stale writes. No required async executor. |
| **M3-03** Generate equivalent Rust bindings | M3-01 stable contract, generator decision | Compiler generator module and optional build/CLI entry point. Emit deterministic artifacts in generated output, with identifier and type diagnostics. Can land while M4 is underway and is scheduled before the proposed M5 exit. | Same runtime behavior in both loading paths. Compile-pass and compile-fail examples cover signature changes and collisions. Label/layout edits leave the generated contract byte-stable. |

**Exit.** A dynamic-contract Rust reference app demonstrates typed events/state, two-way input and controlled async updates. Code generation has an explicit work item and shares the dynamic runtime path.

## M4 — Author, save and preview in Studio

| Work item | Prerequisites | Scope, likely paths and outputs | Completion and risk |
| --- | --- | --- | --- |
| **M4-01** Build the authoring loop | M1-02, M2-02, M0-02 | `apps/tectui-studio`. Actual ribbon commands, hierarchy, inspector, shared selection and contextual tools. Wire New/Open, save/save-as, dirty warning, undo/redo and required form widgets through transactions. | Native tester starts empty, inserts controls, changes text through Inspector, undoes/redoes, saves and reopens. Undo back to saved state clears dirty. Failed open/save and dirty close preserve current work. |
| **M4-02** Edit the reference contract and host the preview | M4-01, M3-01 | Studio Bindings/Events tools and validated preview host. Create/edit declarations and mappings, use sample payloads and a resettable mock action log, and route input based on mode. Handle invalid drafts and return focus explicitly. | Native tester authors all Connection Form bindings and events via Studio, observes isolated preview action, verifies parity against the standalone form, and saves unchanged runtime values. Reference edits are atomic, stale preview state visible if retained. |
| **M4-03** Manipulate responsive layout | M4-01, M4-02 | Canvas overlays, selection including multiple selection, layout-aware drag/reorder/reparent, zoom and pan, supported dimension/constraint handles and snapping. Provide keyboard alternatives and transient feedback. | Test hierarchy/canvas synchronization at non-unit zoom. Cancel and invalid drop preserve history and bytes. Drag commits one transaction, keeps responsive layout rules and is undone/redone through ribbon and keyboard. Test at native resizes. |

**Exit.** Author, preview, save, reopen and visually revise the form through the real shell. No manual JSON editing is required for the reference workflow. Single selection first is staging within this milestone.

## M5 — Local tools and release evidence

| Work item | Prerequisites | Scope, likely paths and outputs | Completion and risk |
| --- | --- | --- | --- |
| **M5-01** Add CLI writes and preview tooling | M1-03, M1-02, M2-02, M4-02 for visual check | CLI applies typed edits via the same transactions, provides registry inspection and supports runtime rendering where a verified backend exists. Explicit unsupported capability errors. Expose generation per M3-03 decision. | Test CLI stdout/exit, read-only operations, rollback, stale file, typed literals and one actual CLI edit visible after Studio reopen. Render uses the same form and mocks. |
| **M5-02** Package the runnable form | M2-02, M3-02 | Example release config, packaging instructions and platform feature/dependency manifest. Document asset handling and required native system dependencies. | On a clean supported system, run the package without Studio or undeclared services. Complete a form interaction. Record native libraries, renderer and shipped files. |
| **M5-03** Run and report the full gate | M3-03, M4-03, M5-01, M5-02 | Checked-in fixture, CLI/headless/native procedures, platform evidence and current README/build instructions. Use the [traceability matrix](ACCEPTANCE-TRACEABILITY.md). | Execute all 13 scenarios from a clean checkout and separately verify each platform/backend claimed. Capture revision, commands, logs, and counts. Report incomplete acceptance if any required evidence is missing. |

**Exit.** The full fixture workflow is reproducible, packaged and supported by recorded acceptance results. Platform-limited or experimental publication is a separate maintainer decision.

## Deferred

M6 candidates include reusable components, broader controls, theme systems, advanced layout, richer assets and portable packages, multi-window, and expansion of static extension APIs. M7 self-hosting requires demonstrated runtime readiness. The foundational slice leaves advanced constraint solving, collaboration, arbitrary scripting, dynamic plugins, cloud services and new graphics/text infrastructure outside scope. Core capabilities scheduled above include shared preview, safe local resource resolution, reliable text and accessibility, and testable transactions.
