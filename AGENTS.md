# AGENTS.md

## 1. Project identity and purpose

**Working name:** TectUI  
**Project:** A Rust-first, document-driven GUI framework and visual interface design environment.  
**Studio:** 8eTech

TectUI aims to make graphical interface design an engineering discipline rather than a programming exercise. It consists of an embeddable native GUI runtime, an open interface document format, a visual designer (TectUI Studio), and developer tooling.

The visual designer is inspired by AutoCAD's ribbon, contextual tools, object editing, and parametric workflows. It is not a CAD application, website builder, general-purpose graphics editor, or visual programming language.

The intended workflow is:

1. Design an interface visually in TectUI Studio.
2. Save the interface as an editable, version-controlled document.
3. Define typed state and actions at the boundary between the GUI and the Rust application.
4. Implement application behavior in ordinary Rust.
5. Validate, preview, test, and package the application independently of the designer.

The runtime must be usable without installing or distributing TectUI Studio. The designer must be able to edit an interface without access to the application's Rust implementation.

**Product philosophy:** Engineer interfaces. Program applications.

TectUI and `.tectui` are working names, not a claim of trademark, package-name, or domain availability. Do not publish packages, establish external branding, or select a license on this basis alone. Respect the repository's existing license and ownership information; if none exists, leave licensing unresolved until the maintainer decides.

The maintainer has assigned MPL-2.0 to runtime and reusable framework libraries and GPLv3 to Studio. MPL-covered framework libraries must remain independent of GPL-covered Studio-specific code. Applications and interface documents do not inherit a TectUI license merely through use of the framework or Studio. The exact GPL designation and standalone CLI and documentation licenses remain open. Preserve existing third-party terms and notices. See [ADR 001](docs/adr/001-split-licensing.md).

## 2. Instructions for agents

- Inspect the repository, existing architecture, Cargo manifests, documentation, and tests before making changes. This document describes the intended direction, not proof that any component already exists.
- Follow the user's requested scope. Prefer complete, working vertical slices over broad scaffolding or speculative abstractions.
- Preserve existing behavior and public contracts unless a change is necessary and documented. Do not silently change the document format or binding semantics.
- Do not declare a feature implemented because a button, stub, mock, example, or placeholder exists. Wire it to working behavior and test the relevant path.
- Use idiomatic Rust. Keep modules focused, interfaces explicit, errors actionable, and dependencies justified.
- Do not conceal failures, disable tests to obtain a pass, swallow errors, or substitute screenshots for functional verification.
- Do not perform destructive repository operations, publish releases or packages, introduce paid services, or change licensing without explicit authorization.
- Avoid unrelated rewrites. Never revert or overwrite uncommitted maintainer changes.
- Record significant architecture decisions, including rejected alternatives and tradeoffs, in short decision records under `docs/adr/` or the existing equivalent.
- When finishing work, summarize changes, tests actually run, results, limitations, and any remaining blockers. Distinguish verified behavior from intended behavior.

## 3. Architectural invariants

The following rules are foundational. Changes that violate them require an explicit architecture decision and maintainer approval.

### 3.1 Document-first

The editable GUI document is the authoritative definition of presentation, hierarchy, layout, styling, and the declared application interface contract. The designer must read and write this model directly. Generated Rust, runtime objects, and optimized binaries are derived artifacts, not alternative sources of truth.

The document must be usable without TectUI Studio. Provide a public, documented representation and programmatic access. Avoid a proprietary binary-only authoring format.

### 3.2 Designer-first, not designer-dependent

Visual authoring is a primary workflow. Editing an ordinary interface must not require hand-writing rendering code or modifying application logic. Conversely, applications must not depend on editor-only crates, editing history, selection state, or designer assets.

### 3.3 Native, Rust-first applications

The primary application API is Rust. The native runtime must not require a browser engine, embedded webview, JavaScript runtime, or local HTTP server. Existing Rust graphics, layout, text, and OS-integration libraries are encouraged where they satisfy the architecture.

Native here means native desktop applications without a webview; it does not imply that all controls must be OS-provided widgets. A consistent, custom-rendered widget set is acceptable if accessibility, input, and platform behavior are implemented correctly.

### 3.4 Presentation and behavior remain separate

The document may describe typed properties, bindings, presentation state, and named actions. Networking, persistence, authentication, application business logic, and privileged operations belong in Rust application code.

Do not introduce arbitrary executable code, general-purpose scripting, or a node-based programming language into the document format. A small, bounded declarative binding system is acceptable; it must be documented, validated, and deterministic.

### 3.5 One runtime for preview and execution

Studio's design canvas and interactive preview must use the same widget implementation, layout engine, text measurement, and rendering semantics as the deployed runtime. Selection handles, snapping guides, and editor overlays belong to Studio, not application widgets.

A preview must not require executing arbitrary application logic. Use declared sample data and mock action handlers by default; any real application execution must be an explicit separate operation.

### 3.6 One editing engine

Visual operations, property inspector edits, ribbon commands, keyboard shortcuts, and CLI mutations must share a common document editing API. All persistent mutations go through validated operations or transactions that support undo/redo where appropriate. Direct writes from individual UI panels are not an acceptable substitute.

### 3.7 Automation and accessibility are core capabilities

The framework must be inspectable, testable, and operable programmatically. Stable object identity, deterministic serialization, meaningful diagnostics, keyboard navigation, and accessibility semantics are foundational, not optional polish to add after release.

## 4. System architecture

```mermaid
flowchart TD
    Studio[TectUI Studio] --> Editor[Document editing engine]
    CLI[CLI and automation] --> Editor
    Editor --> Doc[Editable .tectui document]
    Doc --> Compiler[Validation and compilation]
    Compiler --> IR[Validated interface representation]
    IR --> Runtime[GUI runtime]
    IR --> Bindings[Generated Rust bindings]
    Bindings --> App[Rust application]
    App <--> Runtime
    Runtime --> Widgets[Widgets and layout]
    Widgets --> Render[Rendering and platform integration]
    Studio --> Preview[Design and preview host]
    Preview --> Runtime
```

### 4.1 Cargo workspace

Use a Cargo workspace. The following is the intended logical organization, not a requirement to create every crate immediately:

```text
tectui/
├── AGENTS.md
├── Cargo.toml
├── crates/
│   ├── tectui/                # Public Rust facade
│   ├── tectui-document/       # Persistent model, serialization, migrations
│   ├── tectui-schema/         # Widget and interface metadata
│   ├── tectui-editor-core/    # Commands, transactions, history
│   ├── tectui-compiler/       # Validation, IR and binding generation
│   ├── tectui-runtime/        # Runtime tree, state, events and lifecycle
│   ├── tectui-widgets/        # Built-in widget implementations
│   ├── tectui-layout/         # Measurement and layout
│   ├── tectui-renderer/       # Rendering abstraction and implementation
│   ├── tectui-platform/       # Windows, OS input, accessibility integration
│   ├── tectui-bindings/       # Application-facing binding support
│   └── tectui-test/           # Headless test harness and fixtures
├── apps/
│   ├── tectui-studio/
│   └── tectui-cli/
├── docs/
│   ├── architecture/
│   ├── specification/
│   └── adr/
├── examples/
└── tests/
```

Start with the smallest set of crates that preserves meaningful dependency boundaries. Split crates when it improves isolation, reusability, compilation, or ownership. Do not create empty crates merely to match this tree.

The document and schema layers must be usable without a window system, GPU, async runtime, or editor. The compiler must be usable headlessly. The runtime must not depend on Studio or editor-core. Platform-specific dependencies must be isolated from the portable document and editing logic. The facade should expose supported public APIs rather than requiring application authors to import internal crates.

Keep dependency graphs acyclic. If an abstraction is shared between runtime and widgets, place it in an appropriate lower-level crate instead of creating circular dependencies.

### 4.2 Technology selection

Investigate existing libraries before building replacements. Candidate technologies include:

| Area | Candidate |
| --- | --- |
| Windowing and OS input | `winit` |
| GPU abstraction | `wgpu` |
| 2D rendering | `vello` |
| Retained widget infrastructure | Masonry (Linebender/Xilem ecosystem) |
| Flex and grid layout | `taffy` |
| Text shaping and layout | `parley` |
| Accessibility | `accesskit` |
| Serialization | `serde`, `serde_json` |
| Editor bootstrap | `egui` or another suitable native Rust toolkit |

These are candidates, not mandatory dependencies or guarantees of compatibility. Verify current APIs, licensing, supported platforms, maintenance, and integration behavior before selecting them. If Masonry supplies a capability, do not duplicate its implementation without a concrete reason. Do not mix graphics stacks unnecessarily.

Before committing to a runtime foundation, build a small technical spike demonstrating a native resizable window, retained widgets, editable text, input and focus, layout, accessibility integration, and a design-preview embedding path. Document results and the decision. Keep implementation-specific types out of the public document contract.

Do not build a font shaper, GPU backend, or platform windowing stack from scratch merely to claim independence.

## 5. Interface document specification

### 5.1 Authoring format

Use UTF-8 JSON as the initial editable `.tectui` format unless an accepted architecture decision establishes a better representation. It must be readable by humans, easy for tools to manipulate, and suitable for Git review.

The specification must define:

- Explicit format version and compatibility rules.
- Root window or interface component, widget hierarchy, and stable persistent node identifiers.
- Typed properties, layout configuration, styles, and resource references.
- Named typed application properties and actions.
- Property bindings, supported binding directions, and event-to-action mappings.
- Extension namespaces, default values, and validation rules.

Use deterministic serialization, stable field ordering, and consistent formatting. Preserve semantically meaningful child ordering. Separate editable display names from persistent IDs so renaming a widget does not break references. Use explicit migrations for supported older versions; never silently downgrade or destructively rewrite an unsupported document.

Reject malformed core data and unsupported core semantics with actionable errors. Preserve unknown extension fields during supported round trips where safe; unsupported required extensions must fail validation rather than be silently ignored.

Do not persist runtime state, editor selection, undo history, temporary geometry, absolute local filesystem paths, or credentials into the canonical interface document.

Example concept (illustrative, not yet a frozen schema):

```json
{
  "version": 1,
  "name": "Example",
  "interface": {
    "properties": { "username": "string" },
    "actions": { "connect": { "arguments": ["string"] } }
  },
  "root": {
    "id": "main_window",
    "type": "Window",
    "children": [
      {
        "id": "username_input",
        "type": "TextInput",
        "bindings": {
          "value": { "property": "username", "mode": "two_way" }
        }
      },
      {
        "id": "connect_button",
        "type": "Button",
        "properties": { "text": "Connect" },
        "events": {
          "clicked": {
            "action": "connect",
            "arguments": [{ "property": "username" }]
          }
        }
      }
    ]
  }
}
```

### 5.2 Authoring versus distribution

Keep source documents textual and independently editable during the MVP. Support local relative assets through a documented resource resolver. A portable single-file archive containing the document and assets may be introduced later, with an unpacked representation for version control. Do not make the archive a prerequisite for the first working runtime.

A deployment compiler may produce a compact, validated intermediate representation or embed the interface and assets into an application executable. Compiled data is never the only editable source.

### 5.3 Validation and diagnostics

Validate at load, edit, and compile boundaries as appropriate. Check document version, identifier uniqueness, parent/child legality, property types, widget availability, reference integrity, binding direction, action argument types, and detectable binding cycles.

Distinguish temporary incomplete editor states from deployable documents. Permit recoverable editing where necessary, but prevent previewing or compiling invalid structures without an explicit, safe fallback. Return structured diagnostics with severity, stable codes, node IDs, property paths, and source locations where available.

Saving must be atomic where supported and must not destroy a valid document on failure. Test serialization round trips, invalid input, migrations, and deterministic output.

## 6. Runtime architecture

Use a retained-mode widget model or an underlying retained-mode framework. Distinguish:

- **Document state:** persistent declarations and default presentation values.
- **Application state:** typed values supplied by the Rust application or a preview fixture.
- **Transient widget state:** focus, hover, pressed state, selection, scroll position, text composition, and other interaction details.

Runtime state updates must never implicitly rewrite the source document. Treat the validated interface representation as the input from which runtime instances are created. Repeated component instances require unique runtime identities even when derived from the same persistent definition.

The runtime is responsible for widget lifecycle, input dispatch, hit testing, focus traversal, layout invalidation, rendering, accessibility semantics, and application event delivery. Use explicit invalidation and avoid unnecessary full-window redraws or tree reconstruction. Animation and platform events may legitimately request additional frames.

UI mutation should follow the platform event loop's threading requirements. Asynchronous Rust work must not block the UI thread. Provide a safe mechanism to marshal state updates and events back to the runtime; do not assume every application must use Tokio.

### 6.1 Layout

Treat layout as parent-owned behavior. Each container determines how its children are measured and positioned. The first implementation should support row/column layouts, padding, spacing, alignment, flexible dimensions, and minimum/maximum size constraints. Add grid and absolute positioning as needed; relational anchor or constraint solving is a later milestone.

Specify logical units, DPI scaling, text measurement, overflow, and layout error behavior. Avoid fixed physical pixel assumptions. Layout output should be deterministic for identical inputs, fonts, and platform/rendering conditions.

Designer drag operations must respect layout semantics: reordering in a column, changing a cell in a grid, or updating coordinates in an absolute container. Do not implement visual placement by quietly converting responsive layouts into fixed coordinates.

### 6.2 Widgets and schema registry

Use shared widget metadata describing stable type identifiers, property types, defaults, allowed children, events, and editing hints. The designer's insertion tools, property inspector, validation, and documentation should derive from this metadata where practical.

The initial set should include Window, Label, Button, TextInput, Checkbox, Row, and Column or equivalent primitives. Subsequent additions should prioritize ScrollView, selection controls, lists, tables, dialogs, tabs, and split panes based on real applications.

Custom widget registration should use statically linked Rust extensions initially. Do not establish a dynamic native plugin ABI during the MVP. Document how a registered widget supplies both metadata and runtime behavior, and provide a clear diagnostic when a document references a missing widget implementation.

### 6.3 Platform behavior

Target Linux, Windows, and macOS. Linux is the suggested initial development platform, not permission to bake Linux-specific behavior into portable APIs. Support Wayland and X11 where the selected stack permits; verify Windows and macOS separately.

Prioritize keyboard navigation, focus indicators, text selection/editing, clipboard, international input methods (IME), Unicode text, DPI scaling, and accessibility roles, names, states, and actions. Test high-DPI and resized windows. Do not claim cross-platform support or accessibility compliance for behavior that has not actually been verified.

## 7. Rust application contract

The document declares named, typed application properties and actions. The Rust API implements those actions, reads or updates state, and handles asynchronous application work. Presentation changes that preserve this contract must not require changes to application code.

Provide a small runtime-loading API initially. Add generated, strongly typed Rust bindings when the contract and type model are stable enough to support them. The dynamic and generated paths must use equivalent validation and runtime semantics.

Define ownership, initial values, mutability, supported value types, binding direction, event payloads, and error behavior. One-way bindings are the default; two-way bindings must be explicit. Prevent feedback loops and ambiguous ownership. A binding must not be able to invoke arbitrary Rust functions by string or gain access to application capabilities that were not deliberately registered.

Conceptual API, not a committed signature:

```rust
tectui::include_ui!("main.tectui");

fn main() -> tectui::Result<()> {
    let ui = MainWindow::new()?;
    ui.set_username("alice".into());
    ui.on_connect(|username| {
        // Implement application behavior here.
        println!("Connecting as {username}");
    });
    ui.run()
}
```

Generated bindings must be deterministic and must not overwrite application-authored files. Changes to declared types or actions should produce useful compile-time errors in the typed path and actionable load-time errors in the dynamic path. Do not require access to private Rust implementation details to edit a document.

## 8. TectUI Studio

### 8.1 Workspace and ribbon

Studio should resemble a modern engineering workstation: a central canvas, top ribbon, object hierarchy, property inspector, and contextual editing controls. Borrow AutoCAD's discoverability and organization, not its legacy complexity or visual identity. Use original icons and branding.

Suggested ribbon tabs:

| Tab | Purpose |
| --- | --- |
| Home | Common widgets, selection, clipboard, undo/redo |
| Insert | Widget categories, containers, reusable components, assets |
| Layout | Alignment, distribution, spacing, resizing, layout tools |
| Appearance | Typography, styles, colors and themes |
| Bindings | Typed application properties and binding configuration |
| Events | Widget events and declared action mappings |
| View | Panels, zoom, canvas settings, preview and diagnostics |

Use contextual ribbon panels for selected widget types. A container exposes layout tools; a table exposes columns; a text input exposes editing and validation properties. Make advanced operations discoverable without requiring a command line. The hierarchy and property inspector must remain useful even when a widget is obscured or off canvas.

Represent editor tools through shared metadata (command ID, label, shortcut, icon, availability predicate, etc.) where appropriate. The ribbon, menu, shortcut, and future command palette should call the same operations. Do not show apparently functional controls that have no implementation; omit them or clearly identify them as unavailable.

### 8.2 Editing engine

All persistent editing operations must be represented by explicit commands, patches, or transactions with validated application to the model. Initial commands include insert, delete, duplicate, reparent, reorder, set property, change layout, bind property, and map event.

Undo/redo must restore affected relationships and data, including persistent IDs where appropriate. Composite operations must be atomic. Coalesce continuous pointer drags or text editing into meaningful undo steps. Keep transient interaction feedback separate from committed document changes.

Provide dirty tracking, save/save-as, recovery from failed saves, and unsaved-change warnings. Never lose changes silently. Test the editing engine without launching Studio.

### 8.3 Canvas and preview

Render the real runtime within a preview host. Implement selection, multiple selection, drag/drop, zoom, panning, resize handles, snapping, and layout-aware manipulation through editor overlays and commands. The design canvas may intercept input for editing; interactive preview must send input to the actual widgets instead.

Provide a clear distinction between Design and Preview modes. Mock state and actions in preview; preserve the authored document when interacting with it. A design edit should update the preview without restarting the entire editor whenever practical.

Studio may bootstrap with an existing toolkit. Long term, prefer self-hosting Studio on TectUI when the runtime can support the necessary controls and interaction quality. Do not delay the useful MVP solely to achieve self-hosting.

## 9. CLI, automation and developer tooling

The CLI is a first-class client of the document/compiler/editor APIs. It should be useful to both developers and coding agents without running a graphical desktop.

Desired command surface (names illustrative):

```sh
tectui new main.tectui
tectui inspect main.tectui --json
tectui validate main.tectui --json
tectui insert main.tectui --parent main_layout --type Button --id save_button
tectui set main.tectui save_button text Save
tectui bind main.tectui save_button.clicked save
tectui render main.tectui --output preview.png
tectui generate-bindings main.tectui
```

Implement commands incrementally. Documentation must distinguish available commands from proposed ones. Machine-readable output must be stable enough for automation; report errors through meaningful exit codes and diagnostics. Writes should be atomic, validate the resulting document, and avoid unintended changes to unrelated fields. Provide dry-run or patch output for consequential bulk edits when implemented.

Headless tests should be able to load a document, inspect resolved geometry and accessibility data, simulate inputs, observe action dispatch, set application state, and render screenshots where the backend supports it. Prefer stable IDs and semantic locators over screen coordinates for behavioral tests, while also testing real hit-testing and OS event paths.

Do not introduce a network daemon, remote control endpoint, or MCP server as a prerequisite. Such integrations can be added later using the same local APIs.

## 10. Security and robustness

Treat GUI documents, assets, extension metadata, and application-supplied values as untrusted inputs.

- Opening a document must not execute code, load arbitrary native libraries, invoke shell commands, make unsolicited network requests, or run application actions.
- Validate resource paths and confine document-relative asset access to approved roots. Reject traversal and unsafe archive entries. Do not automatically fetch remote assets.
- Apply practical limits to file sizes, nesting, widget counts, resource decoding, binding evaluation, and other attacker-controlled work. Reject or diagnose malformed inputs instead of panicking or exhausting resources.
- Use explicit capabilities for any future privileged or executable extension features. Keep application secrets outside GUI documents and preview fixtures.
- Avoid `unsafe` in ordinary framework logic. Where necessary for platform or rendering integration, keep it narrow and document invariants and safety reasoning.
- Audit dependencies and record important licensing or security concerns. Do not add telemetry, external accounts, or cloud dependencies by default.

## 11. Implementation milestones

Milestones are ordered by dependency and can overlap where a vertical slice benefits. Do not mark a milestone complete based solely on code existence.

| Milestone | Required outcome |
| --- | --- |
| M0: Feasibility | Runtime foundation spike; dependency decision; initial architecture and format documentation |
| M1: Document core | Parse, serialize, validate and edit a small interface; deterministic round trips; CLI validation and inspection |
| M2: Runtime slice | Open a native resizable window from a document; render controls; process input, focus and layout; basic accessibility |
| M3: Application bindings | Typed state and actions, event dispatch, two-way text binding, safe asynchronous updates; working Rust example |
| M4: Studio slice | Create, edit, save, reopen and preview the example through the ribbon, canvas, hierarchy and inspector; undo/redo |
| M5: Tooling and MVP gate | Headless procedural tests, CLI editing, preview/render diagnostics, packaging and platform verification |
| M6: Expanded framework | Reusable components, richer widgets, themes, assets, advanced layout, multi-window and extensibility |
| M7: Self-hosting | Studio implemented using TectUI, subject to actual runtime readiness |

Do not pursue advanced constraint solving, animations, collaboration, arbitrary scripting, dynamic plugins, custom graphics infrastructure, or self-hosting before the foundational vertical slice works. An experimental feature must not weaken the basic workflow.

## 12. Testing and acceptance

### 12.1 Test categories

Maintain version-controlled, reproducible tests. Separate:

1. Unit tests for document serialization, validation, migrations, binding semantics, layout calculations, and commands.
2. Integration tests for compiler/runtime compatibility, widget state, event delivery, focus, undo/redo, and generated bindings.
3. Headless procedural UI tests that load real interface documents and exercise runtime behavior.
4. Visual regression tests for representative widgets and layout at controlled viewport sizes, fonts, and scale factors. Use tolerances or platform-specific baselines where necessary.
5. Native GUI acceptance tests for actual windowing, keyboard and pointer input, clipboard, IME, accessibility, and Studio workflows.
6. Packaging and platform smoke tests on Linux, Windows, and macOS.

Headless tests are not a substitute for testing native input and window system behavior. Screenshots are evidence of appearance, not proof of functionality. An automated test of the underlying command does not prove that a ribbon button actually invokes it.

### 12.2 MVP release gate

The first public MVP must demonstrate a complete interface development workflow using a small reference application. A repository manager or comparable form-based utility is a suitable eventual reference application; a smaller form can be used for the initial gate.

The gate must include the following scenarios:

| ID | Acceptance scenario |
| --- | --- |
| MVP-01 | Create a new interface in Studio, insert a layout and widgets, and save a valid `.tectui` document. |
| MVP-02 | Reopen the saved document and verify stable IDs, hierarchy, properties, and bindings; no unintended changes on a no-op round trip. |
| MVP-03 | Edit a widget through the property inspector; undo and redo the change; save and reopen the expected result. |
| MVP-04 | Rearrange widgets in a responsive layout using visual tools; verify native runtime geometry at multiple window sizes. |
| MVP-05 | Preview the document with mock data; verify the preview and deployed runtime use equivalent widget/layout semantics and the preview does not execute real application actions. |
| MVP-06 | Define a typed string property and an action, enter text into a bound input, click a button, and observe the expected action payload in a real Rust application. |
| MVP-07 | Update application state from Rust, including an asynchronous operation, and observe the correct GUI update without blocking the event loop. |
| MVP-08 | Change presentation without altering the Rust contract; rebuild or reload as appropriate and verify the application's behavior still works. |
| MVP-09 | Introduce malformed input or an incompatible binding; receive a useful diagnostic without panic, data loss, or silent acceptance. |
| MVP-10 | Inspect, validate, and modify a document from the CLI; reopen it in Studio and verify the modification. |
| MVP-11 | Navigate the reference app by keyboard, verify focus and basic accessibility semantics, and test text editing and DPI behavior on each claimed supported platform. |
| MVP-12 | Run and distribute the example without Studio, a webview, or undeclared external services. |
| MVP-13 | Run the checked-in procedural acceptance suite from a clean checkout using documented instructions and record results. |

If any required scenario fails, is skipped, or cannot be tested, report the MVP as not fully accepted. An experimental or platform-limited build may still be released if authorized and accurately labeled. Never present an untested platform as verified.

### 12.3 Build and verification

Use the repository's established commands and toolchain configuration. For a conventional workspace, the baseline is:

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Run additional feature combinations, native acceptance tests, and release builds when affected. Do not blindly use `--all-features` if platform or backend features are intentionally mutually exclusive; document the supported feature matrix instead.

Tests must not depend on private infrastructure, secrets, arbitrary sleeps, or network access unless explicitly designated integration tests. Keep required fixtures version-controlled where licensing permits. Isolate generated artifacts from source files.

For GUI work, provide reproducible test procedures and retain relevant logs, screenshots, and failure diagnostics. State the tested revision, OS, backend, test commands, and pass/fail/skip counts when reporting formal acceptance.

## 13. Documentation and compatibility

Maintain a README that explains the project, current implementation status, prerequisites, how to build and launch the runtime and Studio, how to create an interface, and how to connect it to Rust. Keep examples runnable and synchronized with public APIs.

Maintain the document specification independently of implementation details. Include syntax, semantics, version compatibility, extension policy, and example fixtures. Clearly identify unstable APIs and experimental formats. Document breaking changes and migrations; do not promise indefinite pre-1.0 compatibility without a defined policy.

Document architecture decisions, the supported platform and feature matrix, and the acceptance procedure. Favor concrete examples and accurate capability descriptions over marketing claims.

## 14. Definition of done

A task is complete when the requested behavior works through the intended user-facing path, architectural invariants are preserved, appropriate tests pass or limitations are explicitly reported, documentation is updated where behavior or contracts changed, and no unrelated regressions or destructive changes have been introduced.

TectUI succeeds when a developer can design and revise a real application interface without repeatedly writing Rust widget construction code, while retaining the performance, type safety, flexibility, and ownership of a native Rust application.
