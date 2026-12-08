# M0-01 Masonry feasibility experiment

This isolated Cargo package runs the same Connection Form in a native window and inside a clipped region of a mock editor. Read the [original report](../../docs/planning/M0-01-REPORT.md), the [M0-01A follow-up](../../docs/planning/M0-01A-REPORT.md), and the [licensing policy](../../LICENSES/README.md). The mock shell exists to test one candidate host.

## Build and run

Use Rust 1.100 or newer and the checked-in lockfile. The Windows verification used Rust/Cargo 1.100.1, Visual Studio 2022 Build Tools 14.44 and a Windows 11 Vulkan driver. Run commands from the repository root.

```powershell
$manifest = 'spikes/runtime-m0/Cargo.toml'
cargo build --release --locked --manifest-path $manifest
cargo run --release --locked --manifest-path $manifest -- --mode standalone
cargo run --release --locked --manifest-path $manifest -- --mode hosted
```

The native runner traces resize, frame dispatch, geometry, pointer events, OS IME events and OS accessibility requests. The Windows procedure records clipboard assertions separately. Use synthetic fixture values. Connect logs the exact UTF-8 bytes and a debug representation locally.

### Headless tests

The Masonry harness uses its bundled Roboto fixture and CPU rendering. On the tested MSVC toolchain the test-only dependency `libdeflate-sys 1.27.0` needs C11 atomics. Set these flags only for the relevant shell and target.

```powershell
$manifest = 'spikes/runtime-m0/Cargo.toml'
$env:CFLAGS_x86_64_pc_windows_msvc = '/std:c11 /experimental:c11atomics'
cargo fmt --manifest-path $manifest -- --check
cargo check --locked --manifest-path $manifest --all-targets
cargo clippy --locked --manifest-path $manifest --all-targets -- -D warnings
cargo test --locked --manifest-path $manifest
```

Tests exercise geometry after resize, independent camera transform and display scale, CPU rendering, clipped hits, pointer capture, mode routing, stable focus and selection across an unrelated label update, and accessibility tree/action data. Harness text entry uses synthetic commits.

### Windows native procedure

Run the following in an unlocked interactive Windows desktop. It brings the two fixture windows to the foreground, moves the mouse, uses Windows keyboard and clipboard paths, invokes a button through UI Automation and captures the fixture client surfaces. It restores the cursor and restores the clipboard if it still contains the test data. Let the script finish before interacting with those windows or using the clipboard.

```powershell
powershell.exe -NoProfile -STA -File spikes/runtime-m0/native-windows.ps1 -Exe spikes/runtime-m0/target/release/tectui-runtime-m0.exe -EvidenceDirectory spikes/runtime-m0/target/evidence/native
```

For manual checks, start the standalone window at 480×320 and resize it toward 720×480 and the 260×200 minimum. In the hosted window, use the View tab and the Resize form and Toggle zoom buttons. In Design, right-drag to pan and click a widget to select it. Confirm the inspector and selection outline agree. In Preview, click and focus the same mapped control, then type, edit, copy and paste. Only Preview should log a hosted submit. Switch back to Design and verify shell focus and that the form is inert. Try panning a control partly outside the clip and resize the host. In Preview, check that the clipped part is neither painted nor hit.

The procedure queries the provider's raw `IsOffscreen` value and UIA's defaulted value separately. It checks visible, partial, full and right-drag panned clipping, then observes whether Tab, Enter and Invoke can still reach the fully clipped widget. See the [upstream reproductions](examples/README.md) for the isolated label proof and the AccessKit-only comparison.

M0-03 extends the provider reproduction with ancestor-only clip changes and supports a disposable two-override candidate. Its run verifies live naming, bounds, and raw off-screen reads and probes UIA notifications. The checked-in package still selects the published graph. [M0-03 native procedures](examples/m0_03/NATIVE-VERIFICATION.md) · [Results](../../docs/planning/M0-03-REPORT.md)

Use the external verification suite for new native Windows, Wayland, X11 and Apple Silicon runs. It adds the descendant-event experiment, pinned preparation, backend checks and a review archive with tester-entered results. [External verification instructions](../../docs/planning/M0-EXTERNAL-VERIFICATION.md)

### Genuine Windows IME

Use an unlocked desktop with Microsoft Japanese IME already configured. Record `Get-WinUserLanguageList`, OS build, monitor scales, and input method. Run each mode with `*> path-to-mode.log` on the Cargo command above. Use physical input for this procedure.

1. Start in standalone at 100% display scale. Tab into Username, type `seed ` in direct input, then use the taskbar input indicator to switch the Japanese IME to Hiragana. Type `nihon` and watch the underlined intermediate text. Use Left or Right to try moving within the composition. Record the native `os_ime` preedit and UI caret.
2. Press Space to convert, open the candidate list if needed, and choose `日本` using the candidate navigation and Enter. Verify that the candidate window tracks the caret rather than the window origin. Click Connect and verify the local action carries exactly `seed 日本`. Record the selected candidate and the native commit trace.
3. Start another composition such as `kanji`. Open conversion and cancel it using Escape as needed to clear both the candidate list and the preedit. Verify there is no new committed text and the original value still submits. Capture the observed cancellation events and value.
4. Repeat in hosted Preview. In Design first use Toggle zoom and right-drag to pan the form. Return to Preview, position the caret within the existing value, and repeat conversion while noting actual candidate-window placement. With another composition active, click Design to transfer focus, then return to Preview. Capture whether the OS commits or cancels during focus transfer, whether the transient preedit clears, and whether the shell receives unintended text or actions. Repeat a focus transfer in standalone by clicking the checkbox while composing.
5. Repeat both modes on a monitor set to 150% display scale or move between configured 100% and 150% monitors while composing. Retain native preedit/commit/DPI traces, the actual placement relative to the input caret and a captured candidate window if available. Keep the hosted 125% canvas zoom separate from OS scale. Mark any individual check BLOCKED if its physical environment is unavailable.

On Linux use separate native Wayland and X11 sessions. On macOS use a native desktop and an available accessibility client. Run the same pointer, key, clipboard, composition, accessibility action and size checks. Record native dependency requirements like clipboard services, display server and graphics drivers on those systems before claiming support.

### WSLg first-frame smoke

From a Linux guest with WSLg, run the same locked build with Rust 1.100.1. The run used `CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked` and `cargo test --locked`. For each mode, run with `env -u DISPLAY timeout 12s target/debug/tectui-runtime-m0 --mode MODE` to probe Wayland, then `env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET timeout 12s target/debug/tectui-runtime-m0 --mode MODE` to probe XWayland. A frame and geometry log before the planned timeout are the smoke criteria.

The Ubuntu guest needed the X11 runtime libraries from `libxkbcommon-x11-0` and `libxcb-xkb1`. To reproduce the isolated check, download the packages into a temporary directory with `apt-get download`, extract with `dpkg-deb -x`, and set `LD_LIBRARY_PATH` to the extracted `usr/lib/x86_64-linux-gnu` for the XWayland commands. Record the renderer actually selected. The tested guest used CPU Vulkan after hardware driver warnings.

## Coordinate model

- **Authored form size** is 480×320 logical units. It describes the fixture's starting size.
- **Runtime form layout size** is the native client size in standalone mode and a host-assigned logical size in embedded mode. Resize form changes that assignment to 720×480 or back. The canvas applies a 260×200 minimum. The host window can resize its clip without changing the form's assigned size.
- **Studio viewport** is the layout box assigned by the shell. Its origin in the client is the layout result. The viewport clips both the form and the selection layer.
- **Camera** maps a point in the form border box into the viewport with `p_view = zoom * p_form + (20,24) + pan`. Camera changes use Masonry's compose transform. They do not change the size passed into layout. The test compares geometry with the transform inverted. Masonry exposes some geometry in content-box coordinates, so the comparison normalizes to the form border box before testing parity.
- **DPI and pixels** map window logical coordinates to framebuffer coordinates through the OS scale factor. Rendering uses the floating-point transforms; the physical client size and OS test pointer location are rounded at the pixel boundary. The geometry test uses a 0.01 logical-unit tolerance, then separately tests coordinate hits and CPU output at 150% harness scale. A native 96 DPI measurement is a different result.

Masonry handles Preview event transformation, focus, text editing and accessibility updates on the native window. The Design layer intercepts pointer input and captures right-drag. The form is disabled in Design and the runtime adapter removes the form from normal assistive interaction through the hidden viewport. The shell also gates application actions on mode. The Accessibility client should verify that focus and action state update on switching modes.

## Dependency graph and evidence

```powershell
$manifest = 'spikes/runtime-m0/Cargo.toml'
cargo metadata --locked --manifest-path $manifest --format-version 1 --filter-platform x86_64-pc-windows-msvc
cargo tree --locked --manifest-path $manifest --target x86_64-pc-windows-msvc -e features
cargo tree --locked --manifest-path $manifest --target x86_64-pc-windows-msvc -e normal,build,dev --duplicates
cargo tree --locked --manifest-path $manifest --target x86_64-pc-windows-msvc -i wgpu
```

The lockfile pins the complete graph. The [evidence directory](evidence/) records the resolved Windows package metadata and feature inventory, PE imports and native observations. The experiment uses the public Masonry widget and winit state APIs. The window-event wrapper observes existing events and delegates them to Masonry; it does not replace the renderer, text editor, OS accessibility adapter or event dispatcher.
