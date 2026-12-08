# TectUI

**Engineer interfaces. Program applications.**

TectUI is a proposed native, Rust-first GUI framework and visual interface engineering environment by 8eTech. Its primary authoring workflow is a visual designer inspired by AutoCAD's ribbon and object-oriented editing tools. A version-controlled interface document defines presentation and a typed application contract; ordinary Rust implements application behavior.

The name, `.tectui` extension and package names are working assumptions. The project owner has established MPL-2.0 for runtime and reusable framework libraries and GPLv3 for Studio. See the [licensing policy](LICENSES/README.md) for scope and open decisions. External publication requires a maintainer decision.

## Intended ecosystem

- **TectUI Studio:** visually author, inspect, revise and preview interfaces.
- **TectUI document:** an open, editable representation of presentation, layout and application contracts.
- **TectUI runtime:** embed the interface in a native desktop application independently of Studio.
- **TectUI Rust API:** expose typed application state and named actions.
- **TectUI CLI:** inspect, validate, edit and eventually render and generate bindings without opening Studio.

## Intended workflow

Create a window in Studio; insert controls using the ribbon; organize them into responsive layouts; define application properties and actions; connect widgets to that contract; preview with sample data; save the `.tectui` document; implement its contract in Rust; build and test a standalone executable. Presentation-only changes should not require application logic changes.

## Documentation

Start with [AGENTS.md](AGENTS.md), the governing repository instructions. See [the documentation index](docs/README.md) for supporting specifications and [the Codex planning prompt](docs/development/CODEX-PLANNING-PROMPT.md) for the initial planning task.

## Project status

The portable Rust core loads, validates and canonically serializes V1 `.tectui` documents. The checked-in [Connection Form](crates/tectui-core/tests/fixtures/connection-form.tectui) shows a responsive layout and its typed application contract. Build and run the headless tests from the repository root with Rust 1.94 or later.

```sh
cargo check --locked --workspace --all-targets
cargo test --locked --workspace
```

A Rust caller can use `tectui_core::load(&bytes)` and read the validated model or its canonical bytes. The default editing feature adds validated document transactions, undo/redo, dirty-state tracking, and file sessions with guarded Save and create-only Save As. See the [V1 document specification](docs/specification/DOCUMENT.md), [editing API](docs/specification/EDITING.md), and [M1-02 results](docs/planning/M1-02-REPORT.md).

Native feasibility work is isolated in the [M0 experiment](spikes/runtime-m0/README.md). Production runtime, Studio and release platform support remain future work.

## Command-line tool

Build the local `tectui` executable with Rust 1.94 or later.

```sh
cargo build --locked -p tectui-cli
cargo run --locked -q -p tectui-cli -- --help
cargo run --locked -q -p tectui-cli -- new demo.tectui
cargo run --locked -q -p tectui-cli -- inspect demo.tectui --json
cargo run --locked -q -p tectui-cli -- validate demo.tectui
```

The debug executable is `target/debug/tectui` on Linux and `target\debug\tectui.exe` on Windows. Creation requires an unused path. Inspection and validation leave source bytes untouched. Use the executable directly to test exit codes. [CLI syntax and JSON contract](docs/specification/CLI.md) · [M1-03 verification](docs/planning/M1-03-REPORT.md)
