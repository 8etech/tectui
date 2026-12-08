# Runtime foundation evaluation

The foundation decision remains open. [M0-02](../planning/M0-02-REPORT.md) provisionally prefers Masonry. [M0-03](../planning/M0-03-REPORT.md) verifies accessible-name changes and raw Windows clipping reads with isolated dependency overrides. Supported property-change propagation, genuine native IME, native DPI and independent native platforms remain outstanding.

## Candidates

Evaluate Masonry/Linebender retained infrastructure against a smaller custom retained runtime assembled from existing windowing, rendering, layout, text and accessibility libraries. Consider another suitable native Rust toolkit if its retained model, extensibility and embedding can satisfy the document-first requirements. Existing complete declarative frameworks may be studied as reference implementations or candidates only if they preserve the editable document and shared preview model without a second runtime.

Candidate building blocks named in AGENTS.md include winit, wgpu, Vello, Taffy, Parley, AccessKit and Serde. Check actual dependency versions, feature interactions, licenses, MSRV, maintenance, and platform support. Do not assume all are needed or mutually compatible. Do not select a crate from a marketing description.

## Required evidence from a minimal spike

Use the same small form and basic acceptance procedure for shortlisted candidates. Implement only enough integration to test the risks. Keep spike code disposable or clearly isolated from production until accepted.

| ID | Check | Evidence |
| --- | --- | --- |
| F-01 | Native resizable window | Build/run commands; resize and DPI observations |
| F-02 | Retained widget identity | State persists through unrelated property updates |
| F-03 | Text input | Selection, editing, clipboard, focus, Unicode; IME where available |
| F-04 | Layout | Row/column resize with min size and spacing; resolved geometry |
| F-05 | Input | Pointer hit testing, keyboard traversal and button activation |
| F-06 | Accessibility | Real platform accessibility tree or inspectable adapter plus native verification status |
| F-07 | Preview hosting | Same widget implementation in editor host, visible overlay, separate design/interactive input routing |
| F-08 | Headless tests | Load fixture, inspect geometry, dispatch events or clearly identify missing backend support |
| F-09 | Idle and updates | Idle behavior and update/render observations, measured with reproducible setup |
| F-10 | Portability | Platform build/run evidence and explicit untested platform limitations |
| F-11 | Isolation | Document types and public app contracts do not leak foundation-specific types |
| F-12 | Maintenance/license | Version, relevant upstream docs, license and dependency risks |

For preview hosting, test both the ability to render real widgets inside an editor viewport and the ability to map selection/hit-test geometry to persistent IDs. A separate native preview window can be useful as a fallback, but does not by itself satisfy the design-canvas requirement. Evaluate composition and scaling, input routing, resize synchronization and event-loop coexistence. If these are infeasible with a candidate, say so rather than faking a design canvas.

## Decision method

Hard gates: no webview dependency; shared runtime for Studio and apps; workable editable-text and keyboard path; plausible accessibility integration; no forced application authoring model incompatible with the canonical document; maintainable cross-platform path. Mark each as verified, failed or unverified. Unverified is not pass. If a gate cannot be verified in the available environment, record the missing test and limit the conclusion.

Compare remaining candidates on implementation effort, dependency risk, debugging/testability, rendering consistency, extension support, build footprint, accessibility gaps and migration cost. Report measurements rather than arbitrary numerical scores. Record the selection and rejected alternatives in an ADR only after the evidence exists. If no candidate satisfies the hard gates, propose a narrower technical experiment or request a maintainer decision rather than weakening requirements.

## Deliverables

A reproducible spike, versioned fixture, build/run instructions, evidence matrix, known gaps, dependency inventory and an ADR recommendation. The initial planning prompt does not authorize implementing the spike yet; it must produce a scoped spike plan. Native platform verification may require additional machines or environments; cross-compilation alone does not establish native behavior.
