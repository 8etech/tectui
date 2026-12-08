# Architecture decision register

Accepted decisions are listed below. Other rows describe decision topics. Use TEMPLATE.md and allocate sequential ADR numbers when writing actual records. Document decisions based on evidence and mark them Proposed, Accepted, Rejected or Superseded. Foundational changes require maintainer approval as described in AGENTS.md.

- [ADR 001 — Runtime and Studio licensing](001-split-licensing.md)
- [ADR 005 — Portable V1 source and validation boundary](005-document-v1.md)

Proposed records from [M0-02](../planning/M0-02-REPORT.md)

- [ADR 002 — Runtime foundation](002-runtime-foundation.md)
- [ADR 003 — Preview hosting](003-preview-hosting.md)
- [ADR 004 — Foundational dependencies and maintenance](004-dependency-containment.md)

Implemented for M1-02 and submitted for maintainer review

- [ADR 006 — Validated transactions and guarded file publication](006-editing-and-persistence.md)

Implemented for M1-03 and submitted for maintainer review

- [ADR 007 — CLI source commands and output contract](007-cli-source-contract.md)

| Topic | Timing | Questions to resolve |
| --- | --- | --- |
| Runtime foundation | M0 | Proposed in ADR 002. Provisionally prefer Masonry pending supported accessibility fixes, native IME and independent platform evidence. |
| Preview integration | M0 | Proposed in ADR 003. Same-tree hosting demonstrated on Windows with native accessibility and composition gates open. |
| Workspace and dependencies | M0/M1 | Proposed in ADR 004. M1-01 verified the portable closure. Native dependency and toolchain choices remain open. |
| Document v1 | M1 | ADR 005 records the implemented source, diagnostic and canonical rules. ADR 006 records duplicate IDs and insertion ID ownership. Future migrations remain a separate decision. |
| Editor transactions | M1 | ADR 006 records strict commits, bounded history and stale-file handling. Consumer draft and conflict presentation remain open. |
| Widget and layout model | M1/M2 | Registry shape, logical units, min/max sizes, clipping, overflow and text measurement? |
| Binding contract | M1/M3 | Types, initial values, action registration, update order, async bridge, Rust code generation? |
| Security/resource limits | M1/M2 | File/depth/count limits, path containment, asset decoding and diagnostics? |
| Studio bootstrap | M0/M4 | Which shell toolkit supports shared runtime hosting and ribbon behavior? |
| CLI, headless testing and packaging | M1/M5 | ADR 007 records the CLI read contract. Runtime harness, schema export, CLI edits and distributable packaging remain open. |
| Styling/components/asset packages | M6 | Reuse, style resolution, archives and component scoping? |
| Remaining license and branding policy | Maintainer | GPLv3 designation, standalone CLI and documentation licenses, name availability and publication policy |

A spike may inform multiple records. Do not write false evidence or claim a decision is accepted simply because it was listed here. Record unresolved blockers and the experiment needed to resolve them.
