# Architecture decision register

Accepted decisions are listed below. Other rows describe decision topics. Use TEMPLATE.md and allocate sequential ADR numbers when writing actual records. Document decisions based on evidence and mark them Proposed, Accepted, Rejected or Superseded. Foundational changes require maintainer approval as described in AGENTS.md.

- [ADR 001 — Runtime and Studio licensing](001-split-licensing.md)

| Topic | Timing | Questions to resolve |
| --- | --- | --- |
| Runtime foundation | M0 | Open. [M0-01](../planning/M0-01-REPORT.md) recommends conditionally viable pending genuine IME, accessibility fixes and broader platform evidence. |
| Preview integration | M0 | Open. M0-01 observed a viable same-tree Windows viewport, with native accessibility and composition follow-up. |
| Workspace and dependencies | M0/M1 | Minimal crate boundaries, supported toolchain, platform/backend feature matrix? |
| Document v1 | M1 | ID encoding, exact schema, default and extension rules, version migration, canonical JSON? |
| Editor transactions | M1 | Strict vs draft validation, atomicity, history, stale-file handling? |
| Widget and layout model | M1/M2 | Registry shape, logical units, min/max sizes, clipping, overflow and text measurement? |
| Binding contract | M1/M3 | Types, initial values, action registration, update order, async bridge, Rust code generation? |
| Security/resource limits | M1/M2 | File/depth/count limits, path containment, asset decoding and diagnostics? |
| Studio bootstrap | M0/M4 | Which shell toolkit supports shared runtime hosting and ribbon behavior? |
| Headless testing and packaging | M0/M5 | Deterministic harness, native verification, distributable artifact strategy? |
| Styling/components/asset packages | M6 | Reuse, style resolution, archives and component scoping? |
| Remaining license and branding policy | Maintainer | GPLv3 designation, standalone CLI and documentation licenses, name availability and publication policy |

A spike may inform multiple records. Do not write false evidence or claim a decision is accepted simply because it was listed here. Record unresolved blockers and the experiment needed to resolve them.
