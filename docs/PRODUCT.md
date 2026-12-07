# Product definition

Status: proposed planning baseline. Governing requirements: [AGENTS.md](../AGENTS.md).

## Product thesis

GUI construction should be closer to engineering a structured document than writing widget construction code. The designer is a primary tool, not an optional code generator. The runtime is an embeddable library, not a designer-dependent application platform.

TectUI is not a replacement for Rust application programming. It aims to replace much of the repetitive work of constructing and arranging an interface in code. It is an alternative to webview-based application architectures, not a promise of feature parity with every Tauri application.

## Intended users

| User | Needs |
| --- | --- |
| Rust developer | Native GUI, typed application contract, predictable builds, no mandatory web stack |
| Interface designer | Direct manipulation, discoverable ribbon operations, responsive layout, preview, undo/redo |
| Automation or coding agent | Deterministic text document, schema inspection, machine-readable diagnostics, reproducible tests |
| Application end user | Responsive controls, accessible navigation, correct text input and normal desktop behavior |

A designer and a Rust programmer may be the same person. Neither must use the other person's tools to perform presentation-only or behavior-only changes.

## Primary end-to-end journey

1. Create a new interface document in Studio and name the root window.
2. Insert a column, label, text input, button and checkbox using visual tools.
3. Set layout properties and edit widget appearance using the inspector.
4. Declare a string property and a named action with a string argument.
5. Bind the text input to the property and map the button's click to the action.
6. Preview using mock values and an action log, with no execution of application code.
7. Save the source, close Studio, reopen the document and confirm the same result.
8. Implement the contract in Rust and launch the standalone app.
9. Edit presentation in Studio without changing the Rust contract, then reload/rebuild and verify the behavior.
10. Validate and modify the document with the CLI; reopen it visually.

This journey is the primary MVP product acceptance flow. A polished screenshot alone is not sufficient.

## Reference application

Use a local, network-free "Connection Form" fixture for the MVP: a username field, submit button, checkbox, status label and responsive container. The submit action reports the exact typed input and starts a controlled asynchronous operation which updates the status. No credentials, actual network endpoint or external account is necessary. A subsequent repository manager application can exercise tables, list virtualization, dialogs, asynchronous remote actions and split panes once those features exist. Do not turn the MVP into a Forgejo/GitHub integration project.

## Scope

MVP: single root window per source document, standard controls, row/column layout, typed state/actions, document validation and editing, Studio ribbon/canvas/hierarchy/inspector, shared preview runtime, local CLI and procedural verification. See AGENTS.md for required scenarios and platform gate.

Post-MVP candidates: reusable parameterized components, grid and anchored constraints, richer controls, themes, multi-window applications, localization tooling, static custom widget registration, portable asset packages and self-hosted Studio. Sequence them based on real use cases and testable dependencies.

Non-goals for the MVP: browser rendering, website building, vector illustration, general-purpose scripting, remote collaboration, arbitrary plugin execution, native GPU/font stack reinvention, exhaustive platform toolkit parity, mobile support, cloud accounts, external services or visual programming of business logic.

## Product principles and priority conflicts

- Correctness over cosmetic completeness. An unavailable tool is better than a nonfunctional button presented as ready.
- Responsive layouts over pixel-perfect screenshots at one viewport. Absolute placement may be useful, but must not be the default workaround for layout shortcomings.
- Editable documents over generated source as the canonical artifact.
- Safe preview over automatic execution of project code.
- Accessibility and input quality over a large widget catalog.
- Local operation and portability over vendor-specific services.

When principles conflict, explain the tradeoff in an ADR. Do not weaken a release gate to make progress look better.

## Success indicators

Measure the number of required acceptance cases passed, platforms actually verified, amount of manual Rust widget construction needed in the reference application, deterministic document round trips, functional parity between preview and runtime, and the ability to edit presentation without changing Rust logic. Establish quantitative latency and resource budgets from actual prototype measurements; do not invent targets or claim performance superiority before measurement.
