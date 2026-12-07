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

The repository contains planning documents and an isolated [M0-01 experiment](spikes/runtime-m0/README.md). The production runtime foundation, package API and release platform support remain open.
