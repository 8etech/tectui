# Development roadmap

Status: proposed sequence, not a committed schedule. Milestone names and release gates follow [AGENTS.md](../../AGENTS.md).

## Work packages and exit criteria

| Package | Depends on | Exit evidence |
| --- | --- | --- |
| M0 feasibility | Repository inventory | Shortlisted foundation, spike results, decision record, scoped backlog |
| M1 document core | Core schema decisions | Valid fixture, canonical serialization, command rollback/history, headless CLI inspection/validation |
| M2 runtime slice | M0, minimal M1 model | Native window from fixture, actual widget input, responsive layout, focus and accessibility evidence |
| M3 application contract | M1/M2 | Dynamic typed values/actions, two-way binding, controlled async update, Rust example, code-generation path |
| M4 Studio slice | M1/M2/M3, preview embedding spike | Author reference fixture from scratch, save/reopen, undo/redo, preview isolation, contract editing |
| M5 tooling and gate | M1–M4 | CLI editing, headless and native acceptance evidence, independent packaging, platform matrix |
| M6 expansion | Accepted foundation | Additional widgets, components, themes, grid/constraints, extensions as driven by real apps |
| M7 self-hosting | Runtime and widget maturity | Studio can be implemented using TectUI without sacrificing required functionality |

M0 may use a disposable hand-authored fixture before M1's schema is settled. M1 may begin with independent model work if the boundary is stable, but do not commit renderer-specific types to the schema. M2–M4 may be delivered as a narrow vertical slice to discover integration problems early. Do not treat this table as a reason to scaffold all packages at once.

## First planning deliverables

The first Codex run should inspect the checkout and write a current-state report, candidate comparison, unresolved decision list, spike plan, dependency-ordered implementation backlog, and acceptance traceability. Identify where requirements are already satisfied, contradicted, absent or unverified. Cite actual repository paths and upstream documentation when available. Separate hypotheses from evidence. Do not mark an architecture decision accepted merely because a candidate looks promising.

Use work items with an ID, goal, dependencies, likely touched components, explicit scope exclusions, test/evidence requirements, completion criteria, and risk. A work item should have an observable result, not merely "create crate" or "implement GUI". Prefer one working form end to end over a dozen unintegrated controls.

## Recommended first implementation tranche (after authorization)

1. Execute an isolated runtime foundation spike, including preview hosting, text editing and accessibility.
2. Record the foundation decision or report blockers. Establish the smallest workspace and toolchain compatible with the chosen stack.
3. Formalize the minimal document and registry schema for the reference form. Write valid/invalid fixtures and headless tests.
4. Implement validated load/serialize and transactional editing, followed by CLI inspection/validation.
5. Connect the real runtime to that same fixture and demonstrate input/state/action dispatch.
6. Expose the editor commands through a working Studio shell and prove the create-to-run workflow.

Keep each tranche independently reviewable and runnable. Do not publish packages or modify license files without authorization.

## Release policy

Use the acceptance matrix in ACCEPTANCE.md and AGENTS.md §12. A prototype, developer preview, platform-limited build, and accepted MVP are distinct statuses. Report each untested OS, skipped scenario, unsupported feature and packaging limitation. Do not redefine acceptance after a failure without explicit maintainer approval.
