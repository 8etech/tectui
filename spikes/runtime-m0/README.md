# M0-01 Masonry feasibility experiment

This isolated Cargo package runs the same Connection Form in a native window and inside a clipped region of a mock editor. Read the [results](../../docs/planning/M0-01-REPORT.md) and the [licensing policy](../../LICENSES/README.md). The mock shell exists to test one candidate host.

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

For genuine IME verification, choose an already configured composition input method. In both modes that accept form input, focus Username, type a sequence that shows a candidate window, move and resize the host, and verify candidate placement near the caret. Commit one sequence and cancel another. Verify exact committed text and the corresponding native `os_ime` preedit/commit trace. Repeat hosted with zoom/pan and a non-unit OS scale. Switch out of Preview while composing and confirm the composition stays out of the shell. Record the input method, OS scale, screenshots if helpful, and observed events. The automated Windows procedure does not activate a composition input method.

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
