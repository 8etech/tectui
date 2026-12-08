# ADR 002 — Runtime foundation

- Status — Proposed
- Date — 2026-12-07
- Related work — M0-02, F-01–F-12, M2

## Proposed decision

Provisionally prefer Masonry in one native widget tree for standalone execution and Studio preview. Retain the locked feasibility graph as a reference while testing supported accessibility fixes and native platform behavior. A runtime selection requires separate maintainer acceptance after those checks.

## Options and evidence

Masonry ran the same retained form in the standalone window and inside the clipped Studio fixture. Windows native pointer, keyboard, clipboard and UIA action evidence supports the host. The geometry/raster tests support matched layout and rendering. Native IME and independent Linux and macOS remain unverified. The label proof required a disposable upstream change, and Windows off-screen state failed in a direct AccessKit example. [M0-01](../planning/M0-01-REPORT.md) · [M0-01A](../planning/M0-01A-REPORT.md)

A foreign Studio shell introduces an event, focus and accessibility boundary without solving either reproduced accessibility gap. A custom retained runtime gives control over naming and hosting but transfers text, layout, input and harness work to TectUI. It would inherit the off-screen issue if it used the same provider. Slint's interpreter is a credible reference. Its public embedding and license path remain unverified for this use. [Comparison and source evidence](../planning/M0-02-REPORT.md#runtime-comparison)

## Consequences and revisit conditions

Product code can reuse the upstream widgets and test harness if the supported integration is demonstrated. Pre-1.0 API change is a maintenance cost. Use the narrow host and dependency proposals in [ADR 003](003-preview-hosting.md) and [ADR 004](004-dependency-containment.md).

Close the composition, naming, off-screen and independent platform gates with actual native evidence before acceptance. Revisit the custom retained option if the supported integration fails, the only path needs a long-lived fork, or native evidence shows a limitation another foundation can plausibly avoid. Separately authorized portable M1 work does not decide this question.

M0-03 showed live Name changes on the real Edit and correct raw off-screen reads at 96 DPI on Windows with two temporary overrides. The ancestor-only notification test remains open on a supported graph. Native DPI, genuine composition and independent native desktop gates also remain open. [M0-03 assessment](../planning/M0-03-REPORT.md#10-adr-acceptance-assessment)
