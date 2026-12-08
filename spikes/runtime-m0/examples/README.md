# M0-01A upstream reproductions

Run from the repository root. The examples use the same locked versions as the spike. Each example can be built on its own with the imports shown in that source. The examples share no TectUI code.

## Masonry Edit name

```powershell
$m = 'spikes/runtime-m0/Cargo.toml'
$env:CFLAGS_x86_64_pc_windows_msvc = '/std:c11 /experimental:c11atomics'
cargo run --locked --manifest-path $m --example masonry_username
```

Inspect the Edit in **Masonry Username probe** with Accessibility Insights for Windows or Inspect.exe. Published Masonry 0.5.0 exposes a sibling visible Username label and an Edit with blank Name and HelpText `Username`. A placeholder is a separate accessibility field. The built-in editable TextArea has no public label association API in this release.

The optional proof below copies the registry source and spike to a fresh directory under `target/`, adds a small constructor-only label association to the copy of TextArea, and links the existing Label node by ID. The repository's normal package still builds from the published release. Use a distinct unused destination for each run.

```powershell
python spikes/runtime-m0/examples/try_masonry_label.py spikes/runtime-m0/target/label-repro
powershell.exe -NoProfile -STA -File spikes/runtime-m0/native-windows.ps1 -Exe spikes/runtime-m0/target/label-repro/probe/target/release/tectui-runtime-m0.exe -EvidenceDirectory spikes/runtime-m0/target/evidence/label-repro -RequireUsername
```

## Direct AccessKit Windows provider

```powershell
cargo build --locked --manifest-path $m --example accesskit_uia
powershell.exe -NoProfile -STA -File spikes/runtime-m0/examples/inspect-uia-probe.ps1 -Exe spikes/runtime-m0/target/debug/examples/accesskit_uia.exe
```

The probe publishes an explicit label relation, a placeholder-only comparison, and a clipping group with one visible, one partially clipped, and one fully clipped button. It uses AccessKit and winit directly and opens an unpainted window. The script reads UIA with defaults enabled and disabled and invokes the wholly clipped button. A correctly labelled Edit has Name `Username`. The Windows adapter in the locked graph leaves `IsOffscreen` unsupported in all three cases. The fully clipped button remains locatable and receives Invoke. [Expected UIA semantics](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-automation-element-propids)
