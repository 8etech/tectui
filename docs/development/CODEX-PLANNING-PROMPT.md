# Initial Codex planning prompt

Copy the following prompt into Codex from the repository root. This task is intentionally planning-only.

---

You are preparing the initial implementation plan for TectUI, a Rust-first, document-driven native GUI framework and AutoCAD-inspired visual designer by 8eTech.

Read the root `AGENTS.md` in full first, then `README.md`, `docs/README.md`, all architecture, specification and development documents, and the ADR register. Treat AGENTS.md as the governing requirements. The companion documents are proposed elaborations; distinguish binding requirements from recommendations and illustrative API/schema examples. Do not silently resolve contradictions by dropping requirements.

## Objective

Produce an evidence-based, dependency-ordered implementation plan that can be used for subsequent Codex tasks. Do not implement the application or spike yet. Do not initialize a workspace merely for scaffolding, install dependencies, change licensing, publish packages, or modify existing specifications. Planning documents are the only authorized modifications in this task. Preserve unrelated repository changes.

## Required investigation

1. Inventory the actual repository, branch status, existing Cargo files, code, build/test setup, license and docs. Report what exists versus what is merely specified. Do not assume a blank checkout or working software.
2. Reconcile requirements across the documents. Identify inconsistencies, underspecified behavior, dependencies, and requirements that could prove infeasible. In particular, inspect the shared runtime preview requirement, retained widget identity, document-first workflow, typed action/state contract and cross-platform verification.
3. Evaluate plausible runtime foundations, including Masonry and a smaller retained runtime assembled from Rust building blocks. Verify current upstream versions, license and relevant APIs against available upstream source/documentation; state when internet or sources are unavailable. Do not fabricate compatibility claims. Evaluate actual preview embedding, OS text/IME, focus, accessibility, layout, headless testing and packaging, not just screenshot rendering.
4. Propose the smallest meaningful M0 feasibility spike with an explicit fixture, steps, candidate comparison, measurable evidence, failure criteria, commands to be established and platforms to verify. Explain what would cause a candidate to be rejected. Make clear which evidence requires later implementation or native testing.
5. Propose a minimal Cargo workspace and dependency direction appropriate to the current repository. Avoid speculative crates, custom renderer/font stack reinvention, duplicate designer widgets, arbitrary document code execution, or webview dependencies.
6. Resolve only low-risk planning assumptions where reasonable, record them explicitly, and propose ADRs for decisions requiring evidence or maintainer approval. Do not freeze example Rust APIs or JSON syntax before their semantics are settled. Keep license and branding decisions with the maintainer.
7. Break M0–M5 into actionable, dependency-ordered vertical slices. For each item state its ID, prerequisites, scope, likely affected files/components, outputs, tests and observable completion conditions. Prioritize the Connection Form workflow; advanced components, constraint solver, dynamic plugins, self-hosting and broad widget catalogs are deferred.
8. Map every MVP-01 through MVP-13 requirement to planned implementation work, test method and evidence. Distinguish unit/headless verification from actual Studio interaction and native platform verification. Identify environmental blockers and avoid promising unsupported OS coverage.

## Required files

Create `docs/planning/` if it does not exist, preserving any existing files. Write or update the following planning artifacts, or use equivalent existing paths if the repository already has a consistent convention and explain the mapping:

- `CURRENT-STATE.md`: repository inventory, baseline capabilities, requirement gaps, blockers and facts versus assumptions.
- `FEASIBILITY-PLAN.md`: candidate comparison, references, hard gates and detailed M0 spike procedure.
- `IMPLEMENTATION-PLAN.md`: proposed architecture boundaries, dependency-ordered work items, milestone exits and explicitly deferred scope.
- `ACCEPTANCE-TRACEABILITY.md`: MVP-01–13 mapping, test/evidence plan and platform verification status.
- `OPEN-DECISIONS.md`: unresolved issues, recommended defaults if evidence supports them, needed experiments and maintainer decisions. Mark recommendations as proposed, not accepted.

If sources are unavailable, proceed with a qualified plan and list missing evidence. Do not stall on nonessential clarifications. Do not create code, empty crates, fabricated test results or accepted ADRs during this task. Any recommended specification amendments should be listed as proposals rather than applied to the governing documents.

## Final report

Summarize the recommended architecture direction, major risks, key decisions still open, planned first vertical slice, files created, and exactly what was inspected or verified. Include the first proposed implementation task for M0, scoped so it can be issued separately. Explicitly distinguish a planning-complete state from a working or accepted MVP. Do not claim tests were executed if they were not.

Stop after producing the plan. Wait for maintainer authorization before implementing the first spike.
