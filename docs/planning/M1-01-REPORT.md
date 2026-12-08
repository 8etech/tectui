# M1-01 — Define and load the reference source

## 1. Executive summary

M1-01 is complete for project-owner review. The portable core loads the complete Connection Form, checks its typed contract and widget tree, and returns canonical V1 bytes. Checked fixtures demonstrate stable identity, child order, extension preservation and rejection of malformed data. Twelve tests passed on each of the three compiler and OS combinations below. The headless checks provide supporting evidence for the relevant MVP scenarios. Each full MVP workflow remains unrun. [Acceptance traceability](ACCEPTANCE-TRACEABILITY.md)

## 2. Implemented architecture

`parse(&[u8])` returns structurally checked `ParsedDocument` source. Its `validate()` method returns either semantic diagnostics or a `ValidatedDocument` with read-only source access and canonical bytes. `load(&[u8])` performs both and identifies the failing stage. The core takes bytes from the caller. It performs no filesystem, network, library-loading or action-dispatch operations. The validated wrapper is the handoff for later compiler and runtime consumers. [Core API](../../crates/tectui-core/src/lib.rs)

## 3. Workspace and dependency structure

The root workspace contains one package, `tectui-core` 0.1.0. It uses Cargo resolver 3, Rust edition 2024 and a Rust/Cargo floor of 1.94. Use the root lockfile with `--locked` for reproducible builds. The workspace declares the floor in package metadata and uses the developer's active compiler by default. The standalone spike remains explicitly excluded and retains its own manifest and lockfile.

The core provides one feature configuration and has no dev dependencies. Its direct dependencies are Serde 1.0.229 with `derive`, serde_json 1.0.157 with `arbitrary_precision` and `raw_value`, and serde_path_to_error 0.1.20. The whole normal and build dependency closure adds serde_core, serde_derive, proc-macro2, quote, syn, unicode-ident, itoa, memchr and zmij. The root lockfile records every resolved version. [Workspace manifest](../../Cargo.toml) · [Lockfile](../../Cargo.lock)

## 4. Document model and schema decisions

V1 uses UTF-8 JSON with one Window root, ordered children, opaque document-unique node IDs and typed widget properties. Layout is parent-owned and authored in bounded integer logical units. String and bool state declarations feed typed bindings and action arguments. An omitted direction means one-way. A widget property can take its value from an explicit literal or a supported binding. A mapping selects declared state or a typed field from its event payload. Optional namespaced extension payloads remain opaque JSON. Required namespaces fail validation until supported. Named resource declarations use slash-delimited local relative paths with a portable segment policy.

The checked-in Connection Form declares username and remember state, a typed Connect action and bound status text. It connects the Username Label to the TextInput by persistent ID and describes the responsive layout without execution logic. [Canonical fixture](../../crates/tectui-core/tests/fixtures/connection-form.tectui) · [Format decision](../adr/005-document-v1.md)

## 5. Widget registry design

Window, Row, Column, Label, Button, TextInput and Checkbox share one schema registry. Each entry provides stable type and property names, default values, allowed children, binding eligibility, typed events and payloads, and basic editor labels and categories. Validation uses the same definitions that later inspection tooling can query. Native widget implementations, layout measurement and interaction remain future work. [Registry](../../crates/tectui-core/src/registry.rs)

## 6. Parsing and validation behavior

The structural pass checks encoding, JSON grammar, decoded duplicate keys at every depth, source limits, supported version and record shapes. Typed decoding rejects unknown core fields. Semantic validation checks unique IDs, legal hierarchy, types, layout ranges, resource paths and references, extension requirements, bindings, and action signatures. It collects independent issues where possible. Both source and canonical output are capped at 1 MiB. Container depth is limited to 48. Additional budgets cover value count, keys, strings, paths, nodes and action arguments. Only successful validation returns a canonical document. [Validation and limits](../specification/DOCUMENT.md#input-limits-and-diagnostics)

## 7. Canonical serialization rules

Canonical output uses fixed schema field order, lexically sorted map keys, two-space indentation, LF line endings and one final LF. Child and argument arrays preserve order. Empty optional records and collections, the default one-way mode and false extension requirements may be omitted. Authored widget and layout values survive even when they equal registry defaults. Optional extension arrays preserve order, and opaque JSON numbers retain their numeric value. Golden files verify byte identity after repeated load and serialize cycles. [Canonical rules](../specification/DOCUMENT.md#canonical-output-and-compatibility)

## 8. Diagnostic representation

Each diagnostic contains a stable code, severity, readable message, JSON pointer, and optional persistent node ID and one-based line and byte column. Structural failures return one error. Semantic failures sort by escaped path and then code. A missing field or diagnostic without a corresponding source span may lack an exact position. Callers can use the code and path as machine-readable identifiers. [Diagnostic code table](../specification/DOCUMENT.md#input-limits-and-diagnostics)

## 9. Test results and reproduction commands

The work was verified on the M1-01 working tree based on `58a3bcb`. In each test run there was one unit test and eleven integration tests, with zero failures and zero ignored tests. The cases cover the Connection Form, identity, ordering, argument and binding validation, structural and semantic negatives, extension round trips, stable diagnostics and resource limits. Bounded permutations and truncations exercise invariants with no additional test crate. [Integration tests](../../crates/tectui-core/tests/documents.rs)

| Environment | Commands run successfully from the root |
| --- | --- |
| Windows 11 Pro for Workstations, build 26300, x86_64 MSVC, Rust/Cargo 1.100.1 | `cargo fmt --all -- --check`, `cargo check --locked --workspace --all-targets`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`, `cargo tree --locked --workspace -e normal,build` |
| Same Windows host, Rust/Cargo 1.94.0 | `cargo +1.94.0 test --locked --workspace` |
| Ubuntu 26.04.1 LTS under WSL2, x86_64 GNU, Rust/Cargo 1.97.1, `DISPLAY` and `WAYLAND_DISPLAY` unset | `cargo check --locked --workspace --all-targets`, `cargo test --locked --offline --workspace`, `cargo tree --locked --offline --workspace -e normal,build` |

Offline reproduction requires Cargo's local cache to contain the locked dependencies. Linux evidence covers headless builds and tests. Native Linux display servers and macOS received no platform verification in this task.

## 10. Evidence of runtime dependency independence

The normal and build dependency trees on both hosts contained only the core and the Rust dependencies listed above. They contained no Masonry, Studio, Winit, Wgpu, Vello, AccessKit, platform windowing or rendering stack, or mandatory async runtime. Root and spike metadata checks independently reported separate workspace roots. The core compiled and its tests ran in a Linux process with no display environment. This is portable-core evidence. Runtime foundation and native acceptance retain their separate gates.

## 11. Licensing compliance

The reusable crate inherits `license = "MPL-2.0"` from workspace metadata. New Rust production and test source files carry the corresponding SPDX notice. The repository contains the MPL-2.0 text and the owner-approved split licensing policy. Publication remains disabled for the package. Existing repository license files and spike terms were preserved. [ADR 001](../adr/001-split-licensing.md) · [MPL-2.0 text](../../LICENSES/MPL-2.0.txt)

## 12. Remaining limitations and open decisions

- V1 has seven built-ins, string and bool application types, and no supported extension namespace. Migration is deferred until there is a successor format. Canonicalization can rewrite formatting and syntax defaults when requested by the caller.
- Asset references receive lexical checks. The future resolver must verify containment and safe decoding for actual files, including symlinks, junctions and races.
- Runtime layout and DPI mapping, accessible-name delivery, native IME and independent native platform checks remain open. Masonry is the provisional working direction. ADRs 002–004 remain Proposed. [M0-02 report](M0-02-REPORT.md)
- Editing, history, file persistence, CLI, runtime, binding execution and Studio workflows remain subsequent work. [Implementation plan](IMPLEMENTATION-PLAN.md)

## 13. Proposed M1-02 implementation task

Implement portable document transactions, history and safe persistence against the validated V1 source. Use the Connection Form to drive insert, delete, duplicate, reparent and reorder, property and layout edits, declaration and binding changes, and event mapping. Distinguish structurally safe drafts from documents eligible for normal save. Use core validation for diagnostics and enforce documented guarantees for replacement and external-modification detection.

Accept the slice when successful transactions undo and redo consistently, failed or cancelled edits preserve source and history, moving nodes preserves IDs, duplication assigns fresh IDs, and undo back to the saved state clears the dirty flag. Inject failed replacements and stale-file conflicts and demonstrate that existing bytes survive. Exercise real replacement on Windows and available Linux. Start after separate project-owner authorization. [M1-02 work item](IMPLEMENTATION-PLAN.md#m1--portable-source-edits-and-cli-read-path)
