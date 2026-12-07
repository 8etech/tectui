# TectUI architecture planning brief

Build toward one complete Connection Form workflow. A designer authors and previews a version-controlled interface in Studio, a Rust developer supplies state and actions, and both can verify the same form through the native app and CLI. Start by finding out whether the runtime can preserve native interaction when hosted inside the Studio canvas.

- [Feasibility plan and first M0 task](FEASIBILITY-PLAN.md)
- [Proposed architecture and implementation order](IMPLEMENTATION-PLAN.md)
- [Acceptance traceability and evidence](ACCEPTANCE-TRACEABILITY.md)
- [Open decisions and proposed specification changes](OPEN-DECISIONS.md)

## Verified checkout before implementation

| Item | Observed on December 7, 2026 |
| --- | --- |
| Revision and branch | Local `main`, HEAD `18f8092` (Initial commit). Local status reported `main...origin/main` without an ahead/behind count. The remote was not refreshed. |
| Tracked files and local changes | Git tracked `README.md` and `LICENSE`. The README was already modified. `AGENTS.md` and the thirteen existing Markdown files under `docs/` were untracked. These local files were the planning baseline. |
| Implementation and build | Worktree inventory, including hidden and ignored paths outside `.git`, found no Cargo manifest or lockfile, Rust sources, toolchain pin, CI workflow, checked-in tests, runnable example, or build setup. No runtime, editor, CLI, fixture implementation, bindings, or package is present. |
| License | The tracked [LICENSE](../../LICENSE) contains the GNU GPL version 3 text. Maintainer confirmation is needed for package metadata, an only/or-later designation, downstream embedding and distribution policy, and any naming or publication decision. |
| Development host | Windows x64, OS version string `10.0.26300`. The shell reported rustc and Cargo 1.100.1. That establishes local tool availability. Native display, IME, assistive tools, GPU and packaging were not exercised. Other native hosts were not confirmed. |

The inventory used `git status --porcelain=v1 --untracked-files=all`, `git ls-files`, `git log -1`, `rg --files` (including a hidden and ignored build-file search), and local version queries. The review covered [AGENTS.md](../../AGENTS.md), [README.md](../../README.md), and the full [documentation map](../README.md), including the product definition, both architecture documents, four specifications, roadmap, acceptance procedures, planning prompt, ADR register, and ADR template.

## Governing requirements

- **Source and editing.** The editable document is authoritative. Start with UTF-8 JSON unless an accepted decision changes it. Preserve stable IDs, ordered children, safe optional extension data, deterministic output, clear diagnostics, and atomic saves where supported. Studio and the CLI use shared validated editing operations. The source remains usable independently of Studio.
- **Runtime and contract.** Use a native Rust-first retained runtime. Keep the document, schema, and compiler headless, and keep deployed apps independent of editor crates. Documents declare typed state and named actions. Rust owns effects and business logic. The same widgets, measurement, layout, and paint serve app, Design, and Preview. Preview runs with sample state and mock handlers.
- **Platform and trust.** Treat documents, resources, and supplied values as untrusted. Confine relative assets to approved roots and bound input costs. Support keyboard and accessible semantics from the first slice. Target Linux, Windows, and macOS, and record which native configurations actually pass. Preserve all thirteen release scenarios.
- **Proposed details.** Crate names and splits, runtime libraries, JSON samples and syntax, Rust API spelling, ribbon groupings, CLI spellings, and exact platform order remain open. The companion specifications elaborate on the governing requirements. See [AGENTS.md §§3–12](../../AGENTS.md#3-architectural-invariants) and the [documentation authority notes](../README.md#authority-and-status).

## Reconciliation and gaps

| Topic | Planning conclusion |
| --- | --- |
| Canvas versus preview window | Same widget semantics are mandatory. The preview window can help debug the standalone path. M0 must exercise a clipped in-canvas viewport with geometry-to-ID lookup, input ownership, and real platform integration. |
| Retained identity versus rebuilding | Unrelated live state changes preserve focused widget identity, selection, and composition. A deliberate rebuild after structural authoring edits can be investigated under declared lifecycle rules. Persistent IDs, backend widget IDs, and named application contract keys are separate. |
| Safe authoring versus strict deployment | The authoring session needs repairable states to declare and wire a contract. Strict validation gates normal save, compilation, and current preview in the proposed policy. Specify draft persistence and stale preview behavior explicitly. |
| No-op round trips versus normalization | The baseline proposes byte-identical save for already canonical files and allows explicit normalization of other valid files. Set expectations for noncanonical saves and retain optional extension semantics. |
| Canvas scope versus incremental delivery | The Studio spec allows single selection first. Treat that as a staging step and schedule the remaining AGENTS §8.3 tools. Confirm any change to release scope explicitly. |
| Generated bindings | Dynamic loading comes first. Roadmap mentions generation in M3, CLI permits M3 or M5, and the binding spec asks for explicit scheduling. Schedule code generation after dynamic semantics settle and before completing M5 as a proposed sequencing choice. |
| Resources and widgets | Local relative resource resolution is required. Portable archives and richer asset workflows can follow. Missing widget support needs a diagnostic even if the public static custom-widget registration API comes later. |
| CLI binding example | The illustrative AGENTS click example and CLI property-binding command describe different operations. Keep property binding and event mapping distinct. Exact syntax remains open. |
| Platform order and release | Linux is suggested first in AGENTS. Given the observed local host, Windows is a practical first probe if its native session is available. This is a scheduling proposal. An authorized platform-limited build has its own status and leaves unverified scenarios visible. |

## Assumptions and blockers

- **Planning assumption.** Use the local, network-free Connection Form from the product and acceptance documents. Start with one root window and a small set of built-in widgets. Leave fixture syntax open until M1.
- **Evidence blocker.** Source review can verify APIs and dependency declarations. Native clipboard and IME, accessibility actions, preview embedding, and package behavior require a runnable spike and real sessions. Dependency resolution and system prerequisites need verification on each proposed configuration.
- **Sequencing decision.** M0 can narrow the foundation choices while design work on portable document semantics proceeds independently. Runtime integration waits for the embedding evidence and a recorded decision. [Open decisions](OPEN-DECISIONS.md)

The owner approved the working plan and authorized M0-01. [ADR 001](../adr/001-split-licensing.md) records the accepted licensing split. The isolated [M0-01 experiment](../../spikes/runtime-m0/README.md) now exists, with its results in the [M0-01 report](M0-01-REPORT.md). MVP acceptance remains unrun.
