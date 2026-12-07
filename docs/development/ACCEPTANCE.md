# Procedural MVP acceptance plan

Status: test specification, no execution evidence. This supplements, never relaxes, [AGENTS.md §12](../../AGENTS.md#12-testing-and-acceptance).

## Harness and fixture

Use a version-controlled Connection Form (see PRODUCT.md and DOCUMENT.md), deterministic local mock values, and a controlled asynchronous worker that can be released by a test signal. Initial state: username empty, remember false, status Ready. On connect, record the argument, set status Working, then on completion set status Connected. No real network access or credentials. Define the actual test API, fixture and automation commands in the implementation repository. Use semantic IDs for most scripted steps, plus real coordinate hit testing and native OS input paths. Do not use arbitrary sleeps to hide synchronization failures; use bounded observable waits and report timeout diagnostics.

Each case records the tested commit, platform, backend, build configuration, procedure, expected result, observed result, status (PASS/FAIL/SKIP/BLOCKED), and artifact paths. A screenshot does not establish action delivery. Headless tests and manual native procedures may complement one another but must be identified separately. Provide clean-checkout run instructions.

## Release scenarios

| ID | Procedure | Expected observable result | Evidence |
| --- | --- | --- | --- |
| MVP-01 | Open Studio, New, insert Column and fixture controls via ribbon; set names/properties and save | Valid document created without manual JSON editing | UI procedure, source, validator output |
| MVP-02 | Close/reopen; save without edits | Same IDs, ordering, properties, mappings; canonical bytes unchanged | Structural comparison and hash/diff |
| MVP-03 | Change label in inspector; undo; redo; save/reopen | Each visible state and document value matches; dirty tracking correct | UI observations and document snapshots |
| MVP-04 | Visually reorder a child; resize actual runtime at two or more logical sizes | Correct order, padding, spacing; no silent absolute conversion | Runtime geometry and native screenshots |
| MVP-05 | Set mock username, enter interactive preview, click Connect | Mock receives expected value; real handler not called; layout matches app under controlled inputs | Preview and runtime geometry/action logs |
| MVP-06 | Launch Rust fixture; type alice; toggle checkbox; click Connect | State is updated; exactly one action with alice | State/action assertions and native UI observation |
| MVP-07 | Trigger controlled worker; interact with window before release; release worker | UI remains responsive; status transitions Working to Connected | Event trace and assertions |
| MVP-08 | Modify label or layout in Studio without contract changes; rerun app | Same typed contract and business behavior; new presentation | Contract comparison and successful app test |
| MVP-09 | Load malformed document; attempt incompatible binding and failed transaction | Useful diagnostics; no panic or loss of last valid document | Negative fixtures and rollback assertions |
| MVP-10 | CLI inspect/validate; mutate label or insert control; reopen Studio | Correct JSON output, persisted valid change, matching visual state | CLI exit/output, source diff, Studio procedure |
| MVP-11 | On each claimed platform: tab/shift-tab, activate, edit/select text, clipboard, IME where relevant, DPI resize, inspect accessibility | Correct focus, editing, scaling and exposed roles/names/actions | Native test logs, accessibility inspection, platform matrix |
| MVP-12 | Package and run fixture on a clean supported environment without Studio or webview | Standalone execution with documented dependencies and no undeclared service | Packaging manifest and smoke test |
| MVP-13 | Run checked-in suite from clean checkout | Reproducible results and documented failures/skips | Commands, revision, summary, artifacts |

MVP-11 includes native checks, not merely cross-compilation. If an OS cannot be tested, mark it unverified. An authorized platform-limited release must state its limitations, not claim a fully accepted cross-platform MVP.

## Additional regression suites

- Document: duplicate IDs/keys, invalid root or children, unknown types, unsupported version, optional extension round trip, illegal paths, malformed/oversized assets, save failures, external-edit conflict.
- Editing: insert/delete/duplicate/reparent, reference safety, invalid transaction rollback, history branch after undo, stable IDs, repeated save/reopen, cancel drag.
- Bindings: wrong type, missing required handler, input update ordering, no feedback loop, programmatic update does not click, worker completion after close, preview isolation, generated typed contract compile-pass/fail when available.
- Runtime: focus, geometry, hit-test boundaries, clipped content, resizing, Unicode and text input, DPI and accessibility tree consistency.
- Studio/CLI: identical transaction outcomes, actual ribbon wiring, inspector schema handling, stale preview marking, invalid drop rejection, keyboard alternatives, machine-readable stdout, nonzero failures, no changes on read-only commands.

## Build and platform verification

Use established repository commands, or the baseline in AGENTS.md §12.3 once a workspace exists. Document exact feature flags, backend and environment. Keep visual snapshots at controlled fonts, viewport and scale; use tolerances or separate platform baselines where justified. CI compilation is not a substitute for GUI testing. Store generated logs and captures outside source fixtures unless deliberately versioned.

## Report template

```text
Revision / date:
OS / display server / architecture / scale:
Toolchain / dependency versions / backend:
Commands executed:
Case ID | PASS/FAIL/SKIP/BLOCKED | observed result | evidence
Totals:
Unverified capabilities/platforms:
Known defects and reproducible steps:
Verdict: accepted / not fully accepted (reason)
```

An incomplete gate is not accepted. Do not claim functional coverage from code existence or from mocked replacement widgets.
