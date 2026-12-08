# ADR 004 — Foundational dependencies and maintenance

- Status — Proposed
- Date — 2026-12-07
- Related work — M0-02, M1, M2, M4

## Proposed decision

Keep persistent source, registry/schema metadata, validation, logical IR, transactions, undo/redo, typed properties/actions, public binding generation and document CLI commands in native-free components. The CLI document path and public generated interfaces must build without the native runtime. Map logical types and stable IDs to Masonry types only inside the concrete runtime. Keep platform and renderer dependencies private to native implementation modules. A tested capability can justify a new boundary; an unproven need for many interchangeable backends does not justify a general backend trait.

## Pins, features and toolchain

Use the tested lock as a reference only. Propose exact pins for Masonry and Masonry winit at 0.5.0, imaging_vello 0.0.3 when directly needed, a coherent wgpu 30.0.2 stack, and dev-only Masonry Testing 0.5.0. Keep the actual graphics, text and AccessKit dependencies together as listed in the [M0-02 dependency strategy](../planning/M0-02-REPORT.md#production-boundaries-and-dependency-strategy). Use Rust 1.100.1 for native development and verify the declared 1.100 minimum before claiming it. Select OS glue with target-specific dependencies, validate Wayland and X11 independently, require accessible native configurations, and keep CPU harness flags and MSVC compression workarounds test-only.

## Upgrades, patches and licensing

Review coordinated upgrades with lock/feature and platform dependency diffs, MSRV checks, rebuilds, headless parity tests, and native regression on affected paths. Include UIA no-default property reads for clipping, supported Name and composition tests. Keep upstream reproductions as the preferred maintenance path. Any production dependency patch requires separate authorization, an exact source revision, upstream tracking, a responsible owner, release-specific regressions, preserved notices and an explicit removal trigger. Prefer a maintained public API over a private integration.

Respect [ADR 001](001-split-licensing.md). GPLv3 Studio can depend on MPL-2.0 framework code. Reusable libraries cannot depend on Studio-specific GPL code. Review resolved code, assets, binary dependencies and required notices and source terms for each distribution target.

## Verification and revisit conditions

When M1 is separately authorized, verify the normal/build dependency closure of portable components, CLI document commands and binding generation with the native runtime absent. Verify fixtures and signatures contain no renderer, platform or widget IDs. The production native dependency choice still awaits [foundation acceptance](002-runtime-foundation.md). Revisit the pins, toolchain or boundary when a validated fix, security update, portability change or a measured integration cost provides reason.

M0-03 verified the existing portable dependency closure and changed only two package sources inside an isolated test graph. The override versions match their published versions. Production pins and features require renewed review on the supported graph with the outstanding accessibility and native evidence. [M0-03 dependency comparison](../planning/M0-03-REPORT.md#7-dependency-remediation-results)
