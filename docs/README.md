# Documentation map

## Authority and status

`AGENTS.md` governs the project. This pack supplements it, not replaces it. Requirements marked MUST are proposed elaborations of its requirements; SHOULD indicates a preferred approach subject to a documented tradeoff. Examples and candidate designs are illustrative, not frozen APIs or wire formats. A conflict with AGENTS.md must be reported and resolved before implementation; do not silently choose one. Accepted ADRs record decisions within those boundaries. Changes to foundational invariants require maintainer approval.

| Document | Purpose |
| --- | --- |
| [PRODUCT.md](PRODUCT.md) | Product scope, users, workflow, MVP and non-goals |
| [architecture/SYSTEM.md](architecture/SYSTEM.md) | Components, boundaries, ownership and vertical slices |
| [architecture/RUNTIME-FEASIBILITY.md](architecture/RUNTIME-FEASIBILITY.md) | Runtime foundation evaluation and proof-of-concept criteria |
| [specification/DOCUMENT.md](specification/DOCUMENT.md) | Authoring model, serialization, validation and compatibility |
| [specification/BINDINGS.md](specification/BINDINGS.md) | Application interface contract and event/state semantics |
| [specification/STUDIO.md](specification/STUDIO.md) | Ribbon workspace, editor behavior and preview workflow |
| [specification/CLI.md](specification/CLI.md) | Local automation interface and command semantics |
| [development/ROADMAP.md](development/ROADMAP.md) | Dependencies, milestones and initial planning outputs |
| [development/ACCEPTANCE.md](development/ACCEPTANCE.md) | Reproducible procedural release scenarios |
| [development/CODEX-PLANNING-PROMPT.md](development/CODEX-PLANNING-PROMPT.md) | Ready-to-use initial Codex prompt |
| [adr/README.md](adr/README.md) | Decision register and unresolved questions |
| [adr/TEMPLATE.md](adr/TEMPLATE.md) | Template for architecture decision records |
| [planning/M0-01-REPORT.md](planning/M0-01-REPORT.md) | Masonry spike results, native evidence and open feasibility checks |

The M0-01 report is an implementation evidence record for the isolated spike. The other documents describe requirements and proposals. Release claims need their own observed acceptance results.
