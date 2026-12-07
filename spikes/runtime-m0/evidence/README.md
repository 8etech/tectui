# Recorded M0-01 evidence

- [Windows procedure](windows-procedure.txt) records observations from the optimized binary in the native Windows test. The [standalone](standalone.log) and [hosted](hosted.log) traces include native action events, viewport and widget geometry, redraw counts and submit payloads.
- [Standalone](standalone.png), [Design](hosted-design.png), [Preview](hosted.png) and [clipped Preview](hosted-clipped.png) are native window client captures from the same run. They support appearance checks.
- [Build and headless tests](windows-build-and-test.txt) records the toolchain, MSVC test flags and locked Cargo check results.
- [Packages and licenses](windows-resolved-packages.tsv) and [resolved features](windows-resolved-features.tsv) come from locked Cargo metadata filtered for `x86_64-pc-windows-msvc`. [Native graph](windows-native-graph.txt), [duplicate packages](windows-duplicates.txt), and [PE imports](windows-pe-dependents.txt) supplement the metadata.

The [report](../../../docs/planning/M0-01-REPORT.md) explains which observations passed and which limitations remain.

## WSLg

- [Build, four headless tests, and linked libraries](wslg-build-and-test.txt) and [Linux dependency graph](wslg-native-graph.txt).
- Wayland first frames in [standalone](wslg-wayland-standalone.log) and [hosted](wslg-wayland-hosted.log).
- XWayland missing-library reproduction in [standalone](wslg-xwayland-standalone.log) and [hosted](wslg-xwayland-hosted.log). After supplying the runtime libraries in a temporary path, [standalone](wslg-xwayland-with-libraries-standalone.log) and [hosted](wslg-xwayland-with-libraries-hosted.log) both drew frames.
