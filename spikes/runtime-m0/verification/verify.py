# SPDX-License-Identifier: MPL-2.0
"""Prepare a pinned native spike run and archive its explicitly recorded evidence."""

import argparse
import csv
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import zipfile

SPIKE = Path(__file__).resolve().parents[1]
TOOLCHAIN = "1.100.1"
WINDOWS = "x86_64-pc-windows-msvc"
TARGETS = {
    "windows": WINDOWS,
    "wayland": "x86_64-unknown-linux-gnu",
    "x11": "x86_64-unknown-linux-gnu",
    "macos": "aarch64-apple-darwin",
}
MODES = ("standalone", "hosted")
STATUSES = {"PASS", "FAIL", "BLOCKED", "SKIP"}
EVIDENCE = ("environment.json", "source.json", "dependencies.json", "automated.json",
            "checklist.csv", "observations.csv", "prepare.log", "standalone.log",
            "hosted.log", "notifications.log", "windows-native.log",
            "windows-standalone.log", "windows-hosted.log")


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def fingerprint():
    paths = [SPIKE / "Cargo.toml", SPIKE / "Cargo.lock", SPIKE / "native-windows.ps1"]
    for folder in ("src", "examples", "verification"):
        paths.extend(path for path in (SPIKE / folder).rglob("*")
                     if path.is_file() and path.suffix in {".rs", ".py", ".ps1", ".cs", ".md"})
    files = {
        path.relative_to(SPIKE).as_posix(): hashlib.sha256(
            path.read_bytes().replace(b"\r\n", b"\n")
        ).hexdigest()
        for path in sorted(paths)
    }
    digest = hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()
    git = lambda *args: subprocess.check_output(["git", "-C", str(SPIKE), *args], text=True).strip()
    return {"git_revision": git("rev-parse", "HEAD"),
            "spike_has_local_changes": bool(git("status", "--porcelain", "--", ".")),
            "source_sha256": digest, "files": files}


def environment(requested, scale):
    return {
        "platform_requested": requested,
        "os": platform.system(),
        "os_version": platform.version(),
        "kernel_release": platform.release(),
        "architecture": platform.machine(),
        "session_type": os.environ.get("XDG_SESSION_TYPE", "") if platform.system() == "Linux" else "",
        "display_variables_present": {key: bool(os.environ.get(key))
                                      for key in ("DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET")},
        "requested_os_scale_percent": scale,
        "toolchain_required": TOOLCHAIN,
    }


def environment_blocker(info):
    requested = info["platform_requested"]
    os_name = info["os"]
    machine = info["architecture"].lower()
    if requested == "windows" and (os_name != "Windows" or machine not in {"amd64", "x86_64"}):
        return "Windows x86_64 is required"
    if requested == "macos" and (os_name != "Darwin" or machine not in {"arm64", "aarch64"}):
        return "Native Apple Silicon macOS is required"
    if requested in {"wayland", "x11"}:
        if os_name != "Linux" or "microsoft" in info["kernel_release"].lower() or os.environ.get("WSL_INTEROP"):
            return "Independent native Linux is required. WSLg is excluded"
        if machine not in {"amd64", "x86_64", "aarch64", "arm64"}:
            return "The pinned Linux verification targets are x86_64 and AArch64"
        variable = "WAYLAND_DISPLAY" if requested == "wayland" else "DISPLAY"
        if info["session_type"] != requested or not info["display_variables_present"][variable]:
            return f"A {requested} desktop session with {variable} is required"
    return None


def checklist():
    checks = {
        "DISPLAY": "Confirm OS session and actual backend, first frame, resize and OS scale",
        "INPUT": "Check pointer, Tab and Shift+Tab, editing, clipboard and exact activation payload",
        "A11Y": "Inspect the editable control name, identity, bounds, focus and native activation",
        "IME": "Use real composition and record preedit, candidate selection, commit, cancel and focus transfer",
        "CARET": "Observe candidate position relative to the caret at this OS scale and in the hosted transform",
    }
    for mode in MODES:
        for key, check in checks.items():
            yield {"id": mode.upper() + "-" + key, "manual_check": check, "status": "", "observation": ""}
    yield {"id": "HOSTED-CANVAS",
           "manual_check": "Use Design and Preview, resize form and viewport, pan, zoom and classify clipping",
           "status": "", "observation": ""}
    yield {"id": "HOSTED-CLIP-EVENTS",
           "manual_check": "Observe platform visibility and, on Windows, record raw UIA reads and property-change notifications",
           "status": "", "observation": ""}


def init_checklists(directory):
    with (directory / "checklist.csv").open("w", newline="", encoding="utf-8") as file:
        writer = csv.DictWriter(file, fieldnames=("id", "manual_check", "status", "observation"))
        writer.writeheader()
        writer.writerows(checklist())
    with (directory / "observations.csv").open("w", newline="", encoding="utf-8") as file:
        writer = csv.writer(file)
        writer.writerow(("field", "observation"))
        for field in ("desktop_and_compositor", "input_method_and_version", "actual_scale_and_monitors",
                      "graphics_backend_and_driver", "accessibility_client_and_permissions"):
            writer.writerow((field, ""))


def redact(text, directory):
    cargo = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    for path, marker in ((directory, "<run>"), (SPIKE, "<spike>"), (cargo, "<cargo>"), (Path.home(), "<home>")):
        text = re.sub(re.escape(str(path)), lambda _: marker, text, flags=re.IGNORECASE)
    text = re.sub(r"(https?://)[^/\s@]+@", r"\1<redacted>@", text)
    return text


def execute(args, directory, log, env, *, quiet=False):
    with (directory / log).open("a", encoding="utf-8") as file:
        file.write("\n$ " + redact(" ".join(map(str, args)), directory) + "\n")
        with subprocess.Popen(args, cwd=SPIKE, env=env, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True, encoding="utf-8",
                              errors="replace") as process:
            for line in process.stdout:
                line = redact(line, directory)
                file.write(line)
                file.flush()
                if not quiet:
                    print(line, end="", flush=True)
            return process.wait()


def cargo_env(directory, info):
    env = dict(os.environ, RUSTUP_TOOLCHAIN=TOOLCHAIN, RUSTUP_AUTO_INSTALL="0",
               CARGO_TARGET_DIR=str(directory / "build"), CARGO_PROFILE_DEV_DEBUG="0")
    if info["platform_requested"] == "windows":
        env["CFLAGS_x86_64_pc_windows_msvc"] = "/std:c11 /experimental:c11atomics"
    return env


def record(directory, check, status, detail):
    path = directory / "automated.json"
    results = read_json(path) if path.exists() else {}
    results[check] = {"status": status, "detail": detail}
    write_json(path, results)


def dependencies(manifest, target, env):
    result = subprocess.check_output(["cargo", "metadata", "--offline", "--locked",
                                      "--manifest-path", str(manifest), "--format-version", "1",
                                      "--filter-platform", target], env=env, encoding="utf-8")
    graph = json.loads(result)
    features = {node["id"]: sorted(node["features"]) for node in graph["resolve"]["nodes"]}
    return sorted([
        {"name": package["name"], "version": package["version"], "source": package["source"],
         "license": package["license"], "features": features.get(package["id"], [])}
        for package in graph["packages"]
    ], key=lambda item: (item["name"], item["version"], item["source"] or ""))


def prepare(args):
    directory = args.directory
    directory.mkdir(parents=True)
    source = fingerprint()
    info = environment(args.platform, args.scale)
    write_json(directory / "source.json", source)
    write_json(directory / "environment.json", info)
    init_checklists(directory)
    for mode in MODES:
        record(directory, mode + "_launch", "SKIP", "No launch recorded")
    record(directory, "windows_regressions", "SKIP", "No Windows regression run recorded")
    record(directory, "pinned_build", "SKIP", "No pinned build recorded")
    record(directory, "headless_tests", "SKIP", "No headless test run recorded")
    if args.expect_source and source["source_sha256"] != args.expect_source:
        record(directory, "environment", "FAIL", "Spike source digest differs from the expected digest")
        return 1
    if reason := environment_blocker(info):
        record(directory, "environment", "BLOCKED", reason)
        print(reason)
        return 2
    record(directory, "environment", "PASS", "Host prerequisites detected. Native run evidence is separate")

    env = cargo_env(directory, info)
    try:
        for key, argv in (("rustc", ["rustc", "-Vv"]), ("cargo", ["cargo", "-V"])):
            info[key] = subprocess.check_output(argv, env=env, text=True).strip()
        target = TARGETS[args.platform]
        if args.platform in {"wayland", "x11"} and info["architecture"].lower() in {"aarch64", "arm64"}:
            target = "aarch64-unknown-linux-gnu"
        if f"host: {target}" not in info["rustc"].splitlines() or f"release: {TOOLCHAIN}" not in info["rustc"].splitlines():
            raise RuntimeError(f"Install native Rust {TOOLCHAIN} for {target}")
        write_json(directory / "environment.json", info)
        released = SPIKE / "Cargo.toml"
        fetch = ["cargo", "fetch", "--locked", "--manifest-path", str(released), "--target", target]
        if target != WINDOWS:
            fetch += ["--target", WINDOWS]  # Both source overrides are staged on every host.
        if args.offline:
            fetch.append("--offline")
        candidate = directory / "candidate"
        setup = [fetch, [sys.executable, str(SPIKE / "examples/m0_03/build_candidate.py"),
                         str(candidate), "--notifications", "--target", target]]
        for command in setup:
            if execute(command, directory, "prepare.log", env, quiet=True):
                raise RuntimeError("Dependency fetch or isolated candidate setup failed")
        manifest = candidate / "probe/Cargo.toml"
        baseline = dependencies(released, target, env)
        packages = dependencies(manifest, target, env)
        comparable = lambda graph: [(p["name"], p["version"], p["license"], p["features"]) for p in graph]
        if comparable(baseline) != comparable(packages):
            raise RuntimeError("Candidate changed resolved versions, features or license metadata")
        write_json(directory / "dependencies.json", {
            "target": target, "packages": packages, "base_lock_sha256": source["files"]["Cargo.lock"],
            "overrides": {"masonry": "0.5.0 f6fd36d7086ec0bbb434dc39ffe66d000a42c753 label association",
                          "accesskit_windows": "0.35.3 6d0a5fef47a2b4a4395b8689eb6db9d35874f7f8 clip queries and events"},
        })
        for key, command, detail in (
            ("pinned_build", "build", "Locked candidate binaries and examples compiled"),
            ("headless_tests", "test", "Locked candidate tests completed"),
        ):
            tail = ["--bins", "--examples"] if command == "build" else ["--all-targets"]
            code = execute(["cargo", command, "--locked", "--offline", "--manifest-path",
                            str(manifest), *tail], directory, "prepare.log", env, quiet=True)
            record(directory, key, "FAIL" if code else "PASS", f"{detail}, cargo exit {code}")
            if code:
                return 1
    except (OSError, RuntimeError, subprocess.SubprocessError) as error:
        record(directory, "pinned_build", "FAIL", redact(str(error), directory))
        print(redact(str(error), directory), file=sys.stderr)
        return 1
    print(f"Prepared {directory}\nSpike source SHA-256 {source['source_sha256']}")
    return 0


def ready(directory):
    info = read_json(directory / "environment.json")
    if reason := environment_blocker(environment(info["platform_requested"], info["requested_os_scale_percent"])):
        raise RuntimeError(reason)
    if read_json(directory / "automated.json")["pinned_build"]["status"] != "PASS":
        raise RuntimeError("Prepare a successful native build first")
    if fingerprint()["source_sha256"] != read_json(directory / "source.json")["source_sha256"]:
        raise RuntimeError("Spike sources changed after preparation. Use a fresh evidence directory")
    return info, cargo_env(directory, info)


def native_binary(directory, name):
    return directory / "build/debug" / (name + (".exe" if os.name == "nt" else ""))


def run(args):
    directory = args.directory
    info, env = ready(directory)
    expected = info["platform_requested"]
    if expected in {"wayland", "x11"}:
        for key in (("DISPLAY",) if expected == "wayland" else ("WAYLAND_DISPLAY", "WAYLAND_SOCKET")):
            env.pop(key, None)
    log = args.mode + ".log"
    if (directory / log).exists():
        raise RuntimeError("That mode already has a log in this run. Prepare a fresh evidence directory")
    code = execute([str(native_binary(directory, "tectui-runtime-m0")), "--mode", args.mode],
                   directory, log, env)
    result = (directory / log).read_text(encoding="utf-8")
    reported = re.findall(r"^platform_backend=(\w+)$", result, re.MULTILINE)
    scales = re.findall(r"^frame_state .*? scale=(\d+(?:\.\d+)?) ", result, re.MULTILINE)
    ok = code == 0 and reported == [expected] and bool(scales)
    if expected == "windows":
        ok = ok and all(round(float(scale) * 100) == info["requested_os_scale_percent"] for scale in scales)
    record(directory, args.mode + "_launch", "PASS" if ok else "FAIL",
           f"Process exit {code}, expected backend {expected}, observed {reported}; frame scales {sorted(set(scales))}. Manual checks are separate")
    return 0 if ok else 1


def windows_checks(args):
    directory = args.directory
    info, env = ready(directory)
    if info["platform_requested"] != "windows":
        raise RuntimeError("Windows PowerShell STA and an interactive Windows desktop are required")
    if any((directory / name).exists() for name in ("notifications.log", "windows-native.log")):
        raise RuntimeError("The Windows logs already exist. Use a fresh evidence directory")
    powershell = ["powershell.exe", "-NoProfile", "-STA", "-File"]
    direct = execute([*powershell, str(SPIKE / "examples/inspect-uia-probe.ps1"), "-Exe",
                      str(native_binary(directory, "examples/accesskit_uia")), "-VerifyTransitions"],
                     directory, "notifications.log", env)
    native = execute([*powershell, str(SPIKE / "native-windows.ps1"), "-Exe",
                      str(native_binary(directory, "tectui-runtime-m0")), "-EvidenceDirectory",
                      str(directory / "windows-scratch"), "-RequireClipEvents"],
                     directory, "windows-native.log", env)
    for mode in MODES:
        path = directory / "windows-scratch" / (mode + ".log")
        if path.is_file():
            (directory / f"windows-{mode}.log").write_text(
                redact(path.read_text(encoding="utf-8"), directory), encoding="utf-8")
    result = (directory / "windows-native.log").read_text(encoding="utf-8")
    dpi = re.findall(r"^mode=\w+ dpi=(\d+)$", result, re.MULTILINE)
    scale_matches = len(dpi) == 2 and all(round(int(value) / 96 * 100) == info["requested_os_scale_percent"] for value in dpi)
    status = "FAIL" if direct or native else "PASS" if scale_matches else "BLOCKED"
    record(directory, "windows_regressions", status,
           f"Notification probe exit {direct}, native procedure exit {native}, measured DPI {dpi}, requested scale {info['requested_os_scale_percent']}%. This does not exercise IME")
    return {"PASS": 0, "FAIL": 1, "BLOCKED": 2}[status]


def archive(args):
    directory = args.directory
    with (directory / "checklist.csv").open(newline="", encoding="utf-8-sig") as file:
        rows = list(csv.DictReader(file))
    if [row["id"] for row in rows] != [row["id"] for row in checklist()]:
        raise RuntimeError("The checklist IDs must match the generated checklist in order")
    if any(row["status"] not in STATUSES or not row["observation"].strip() for row in rows):
        raise RuntimeError("Record each manual check with PASS, FAIL, BLOCKED or SKIP and an observation")
    with (directory / "observations.csv").open(newline="", encoding="utf-8-sig") as file:
        observations = list(csv.DictReader(file))
    if len(observations) != 5 or any(not row["observation"].strip() for row in observations):
        raise RuntimeError("Record each environment observation or state why it was unavailable")
    entries = {}
    for name in EVIDENCE:
        path = directory / name
        if path.is_file() and not path.is_symlink():
            entries[name] = redact(path.read_text(encoding="utf-8-sig"), directory).encode("utf-8")
    for index, path in enumerate(args.image, 1):
        if path.suffix.lower() not in {".png", ".jpg", ".jpeg"} or path.stat().st_size > 20 * 1024 * 1024:
            raise RuntimeError("Attach only reviewed PNG or JPEG screenshots up to 20 MiB")
        entries[f"screenshots/{index:02}{path.suffix.lower()}"] = path.read_bytes()
    inventory = {name: hashlib.sha256(data).hexdigest() for name, data in entries.items()}
    entries["sha256.json"] = (json.dumps(inventory, indent=2, sort_keys=True) + "\n").encode()
    with zipfile.ZipFile(args.output, "x", compression=zipfile.ZIP_DEFLATED) as result:
        for name, data in entries.items():
            result.writestr(name, data)
    print(f"Wrote {args.output}")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(required=True)
    for name, function in (("prepare", prepare), ("run", run), ("windows-checks", windows_checks), ("archive", archive)):
        command = commands.add_parser(name)
        command.add_argument("directory", type=lambda value: Path(value).resolve())
        command.set_defaults(function=function)
        if function is prepare:
            command.add_argument("--platform", choices=TARGETS, required=True)
            command.add_argument("--scale", type=int, choices=(100, 125, 150))
            command.add_argument("--expect-source")
            command.add_argument("--offline", action="store_true")
        if function is run:
            command.add_argument("--mode", choices=MODES, required=True)
        if function is archive:
            command.add_argument("output", type=Path)
            command.add_argument("--image", type=Path, action="append", default=[])
    args = parser.parse_args()
    if args.function is prepare and args.platform == "windows" and args.scale is None:
        parser.error("Windows preparation requires --scale 100, 125 or 150")
    try:
        return args.function(args)
    except (OSError, RuntimeError, ValueError, KeyError) as error:
        print(redact(str(error), args.directory), file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
