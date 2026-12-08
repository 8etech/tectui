# M0-03 native verification procedure

Use an unlocked interactive desktop. Run the checked-in spike and, when comparing the corrections, the disposable candidate from the same working tree. Keep results by OS, backend and build. A headless test, WSLg window, simulated IME event or recorded screenshot alone cannot satisfy a native acceptance case.

## Windows reproduction

From the repository root, build the released spike with its lockfile. The candidate script copies the locked crate sources from Cargo's cache, checks their source revisions and generates an independent manifest and lockfile. Use an unused candidate directory.

```powershell
$spike = 'spikes/runtime-m0/Cargo.toml'
$env:CFLAGS_x86_64_pc_windows_msvc = '/std:c11 /experimental:c11atomics'
cargo build --locked --manifest-path $spike --bins --examples
powerShell.exe -NoProfile -STA -File spikes/runtime-m0/examples/inspect-uia-probe.ps1 -Exe spikes/runtime-m0/target/debug/examples/accesskit_uia.exe
$candidate = Join-Path $env:TEMP ('tectui-m003-' + [guid]::NewGuid().ToString('N'))
$manifest = python spikes/runtime-m0/examples/m0_03/build_candidate.py $candidate
if ($LASTEXITCODE -ne 0) { throw 'Candidate setup failed' }
cargo fmt --manifest-path $manifest
cargo build --locked --offline --manifest-path $manifest --bins --examples
cargo test --locked --offline --manifest-path $manifest --all-targets
powerShell.exe -NoProfile -STA -File spikes/runtime-m0/examples/inspect-uia-probe.ps1 -Exe (Join-Path $candidate probe/target/debug/examples/accesskit_uia.exe) -RequireOffscreen -ObserveChanges
powerShell.exe -NoProfile -STA -File spikes/runtime-m0/native-windows.ps1 -Exe (Join-Path $candidate probe/target/debug/tectui-runtime-m0.exe) -EvidenceDirectory (Join-Path $candidate native-evidence) -RequireM003
```

The combined candidate must expose the Edit's Name as Username initially, Account name after turning Remember on, and Username again after turning Remember off in both modes. Check stable UIA runtime ID and retained input text. The released fixture uses Remember for its normal purpose. The candidate deliberately reuses that test control to change the actual label text without adding an extra tab stop.

Compare raw `IsOffscreen` with defaults suppressed, together with the full native screen bounds and viewport intersection. Visible and partially clipped Connect are expected to return false. Fully clipped and panned-out Connect are expected to return true while retaining its ID, keyboard traversal, Enter and UIA Invoke. Check hosted canvas at both 100% and 125% zoom. The direct provider probe changes only the clipping ancestor, and repeats expanded and narrowed reads on the same child. Its optional subscription records ancestor Name events as a positive control and descendant IsOffscreen notifications as separate evidence. [UIA property identifiers](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-automation-element-propids) · [Provider bounding rectangle](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationcore/nf-uiautomationcore-irawelementproviderfragment-get_boundingrectangle)

Record the OS build and actual `GetDpiForWindow` in the procedure log. Repeat at a real scale such as 150% on a configured desktop. The script's normal monitor placement targets the primary display near its top-left. Use the scaled display as primary for the automated run, or drag each window there for manual measurements. If the desktop supports distinct scales, move the window between monitors and retain `dpi`, geometry, UIA bounds and raw property readings from both before and after. Keep OS scale and designer zoom separate.

For real IME, follow the [Windows Japanese IME steps](../../README.md#genuine-windows-ime). Use a machine with Microsoft Japanese IME configured, capture the input profile and a candidate-window screenshot or recording relative to the caret at each tested scale. Run both standalone and Preview at 100% and the available non-unit OS scale. In Preview run at zoom 100% and again at 125% with pan applied in Design. Use physical keys for composition initiation, intermediate caret motion, candidate selection, commit and cancellation. Capture actual `os_ime` events plus the exact submitted value. Switch focus to Remember in standalone and to Design in Preview during composition. Record how the OS ends composition, whether temporary text is cleared, and the next real submitted value.

## Independent native Linux

Use separate Wayland and Xorg sessions on a native Linux machine. Save the output of `uname -a`, `cat /etc/os-release`, `loginctl show-session "$XDG_SESSION_ID" -p Type -p Desktop -p Remote`, `rustc +1.100.1 -Vv` and `cargo +1.100.1 -V`. If the session lacks `XDG_SESSION_ID`, record the compositor/session manager and confirm server type with its native tools. Retain `wayland-info` or `xdpyinfo` where available. WSL, XWayland, a nested server or a remote app forwarded into an unrelated session does not supply the requested native session evidence.

```sh
manifest=spikes/runtime-m0/Cargo.toml
cargo +1.100.1 build --locked --manifest-path "$manifest" --bins --examples
cargo +1.100.1 test --locked --manifest-path "$manifest" --all-targets
mkdir -p spikes/runtime-m0/target/native-verify
# In native Wayland, run each mode in its own terminal.
env -u DISPLAY spikes/runtime-m0/target/debug/tectui-runtime-m0 --mode standalone 2>&1 | tee spikes/runtime-m0/target/native-verify/wayland-standalone.log
env -u DISPLAY spikes/runtime-m0/target/debug/tectui-runtime-m0 --mode hosted 2>&1 | tee spikes/runtime-m0/target/native-verify/wayland-hosted.log
# In native Xorg, run each mode in its own terminal.
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET spikes/runtime-m0/target/debug/tectui-runtime-m0 --mode standalone 2>&1 | tee spikes/runtime-m0/target/native-verify/x11-standalone.log
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET spikes/runtime-m0/target/debug/tectui-runtime-m0 --mode hosted 2>&1 | tee spikes/runtime-m0/target/native-verify/x11-hosted.log
```

If a loader reports a missing system library, record it with `ldd spikes/runtime-m0/target/debug/tectui-runtime-m0` and the distro package that provides it. Record the first-frame adapter/backend from the log and the compositor's configured scale. Run the shared checks below with an enabled desktop AT-SPI service and an accessibility client such as Accerciser or Orca. Record the composing engine and version, such as IBus plus a configured Japanese engine or an equivalent Fcitx profile. Confirm the OS candidate popup is visible and anchored to the caret. Clipboard behavior and IME must each be exercised under both display servers.

## Native macOS

On a physical Mac, record `sw_vers`, `uname -m`, `xcode-select -p`, `xcrun --find clang`, `system_profiler SPDisplaysDataType` and `rustc +1.100.1 -Vv`. Use a logged-in Aqua session. Enable the Japanese input source and test using Accessibility Inspector or VoiceOver. Record any Accessibility permission grant needed for the chosen client.

```sh
manifest=spikes/runtime-m0/Cargo.toml
cargo +1.100.1 build --locked --manifest-path "$manifest" --bins --examples
cargo +1.100.1 test --locked --manifest-path "$manifest" --all-targets
mkdir -p spikes/runtime-m0/target/native-verify
spikes/runtime-m0/target/debug/tectui-runtime-m0 --mode standalone 2>&1 | tee spikes/runtime-m0/target/native-verify/macos-standalone.log
spikes/runtime-m0/target/debug/tectui-runtime-m0 --mode hosted 2>&1 | tee spikes/runtime-m0/target/native-verify/macos-hosted.log
```

Capture the actual backend and device, text and focus behavior, native candidate popup relative to the caret, and resizing at the observed macOS display scale. Exercise the same shared checks with the system clipboard and native accessibility action path.

## Shared desktop checks and pass criteria

1. In standalone, verify the first frame and resize from the authored 480×320 toward 720×480 and the minimum. In hosted mode use View → Resize form and resize the outer window independently. Record that form size and clip size are independently observable in the geometry trace. Compare corresponding controls in equally sized, unzoomed form coordinates.
2. Use real mouse and keyboard. Tab and Shift+Tab through Username, Remember and Connect. Type and edit `alpha`, select it, and perform a Unicode clipboard round trip with `Zoë 日本🙂`. Activate Connect separately by click, keyboard and the native accessibility action. Verify each path emits one exact payload. In Design, click the same control position and right-drag. Expect selection and pan with no submit. In Preview, expect the controls to be interactive, including in the visible part of a clipped control.
3. Inspect the actual Edit and Button roles, Edit name and value, stable identity where the platform exposes it, focus transitions and accessibility activation. Record the clip/bounds results for visible, partial, full and panned cases using the platform's semantics. Report missing or wrong properties as failures. Run against the supported candidate configuration when it is available. A same-tree screenshot is supporting evidence only.
4. In each mode, enter direct text `seed `, begin an actual Japanese composition for `nihon`, record intermediate text and caret motion, select `日本` through the candidate menu, commit and verify Connect receives exactly `seed 日本`. Begin `kanji`, cancel and verify no committed characters change. Start again and move focus to Remember or Design. Record whether native composition commits or cancels, whether transient text clears, and any unsolicited input or actions. In Preview repeat after pan and at 125% zoom. Repeat at a non-unit native display scale where available.
5. Save actual environment, input profiles, command and log, observed/expected outcome, PASS/FAIL/BLOCKED, and any missing artifacts. For composition include observed candidate placement relative to the caret and native preedit/commit/cancel evidence. For accessibility include inspector output and the corresponding action trace. Keep read results and property-change notifications distinct. Do not infer native desktop outcomes from WSLg.
