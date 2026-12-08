# Documentation map

## Authority and status

`AGENTS.md` governs the project. This pack supplements it, not replaces it. Requirements marked MUST are proposed elaborations of its requirements; SHOULD indicates a preferred approach subject to a documented tradeoff. Examples and candidate designs are illustrative, not frozen APIs or wire formats. A conflict with AGENTS.md must be reported and resolved before implementation; do not silently choose one. Accepted ADRs record decisions within those boundaries. Changes to foundational invariants require maintainer approval.

| Document | Purpose |
| --- | --- |
| [PRODUCT.md](PRODUCT.md) | Product scope, users, workflow, MVP and non-goals |
| [architecture/SYSTEM.md](architecture/SYSTEM.md) | Components, boundaries, ownership and vertical slices |
| [architecture/RUNTIME-FEASIBILITY.md](architecture/RUNTIME-FEASIBILITY.md) | Runtime foundation evaluation and proof-of-concept criteria |
| [specification/DOCUMENT.md](specification/DOCUMENT.md) | Authoring model, serialization, validation and compatibility |
| [specification/EDITING.md](specification/EDITING.md) | Rust editing sessions, transactions, history and safe saves |
| [specification/BINDINGS.md](specification/BINDINGS.md) | Application interface contract and event/state semantics |
| [specification/STUDIO.md](specification/STUDIO.md) | Ribbon workspace, editor behavior and preview workflow |
| [specification/CLI.md](specification/CLI.md) | Available commands, JSON schema, diagnostics and exit statuses |
| [development/ROADMAP.md](development/ROADMAP.md) | Dependencies, milestones and initial planning outputs |
| [development/ACCEPTANCE.md](development/ACCEPTANCE.md) | Reproducible procedural release scenarios |
| [development/CODEX-PLANNING-PROMPT.md](development/CODEX-PLANNING-PROMPT.md) | Ready-to-use initial Codex prompt |
| [adr/README.md](adr/README.md) | Decision register and unresolved questions |
| [adr/TEMPLATE.md](adr/TEMPLATE.md) | Template for architecture decision records |
| [planning/M0-01-REPORT.md](planning/M0-01-REPORT.md) | Masonry spike results, native evidence and open feasibility checks |
| [planning/M0-01A-REPORT.md](planning/M0-01A-REPORT.md) | Follow-up evidence on IME, accessible labels and clipping |
| [planning/M0-02-REPORT.md](planning/M0-02-REPORT.md) | Provisional foundation recommendation, dependency strategy and remaining acceptance conditions |
| [planning/M0-03-REPORT.md](planning/M0-03-REPORT.md) | Native Windows accessibility remediation, notification gap and remaining foundation gates |
| [planning/M0-EXTERNAL-VERIFICATION.md](planning/M0-EXTERNAL-VERIFICATION.md) | External desktop verification, evidence archive and experimental descendant notifications |
| [planning/M0-WINDOWS-NATIVE-ACCEPTANCE.md](planning/M0-WINDOWS-NATIVE-ACCEPTANCE.md) | Windows DPI, Japanese IME and UI Automation acceptance results |
| [planning/M1-01-REPORT.md](planning/M1-01-REPORT.md) | Portable V1 document core, verification and proposed next task |
| [planning/M1-02-REPORT.md](planning/M1-02-REPORT.md) | Editing and persistence implementation, filesystem tests and proposed CLI slice |
| [planning/M1-03-REPORT.md](planning/M1-03-REPORT.md) | Read-first CLI, platform verification, M1 exit assessment and M2 prerequisites |

M0-01 and M0-01A record evidence from the experimental spike. M0-02 evaluates that evidence and proposes decisions. Release claims need their own observed acceptance results.
