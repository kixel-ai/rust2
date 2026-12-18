"""Run from the repository root, once per fresh directory. See release-lto.md."""

import argparse
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import time
import tomllib


def facade(work):
    # Keep the release profile and dependency features of the pinned stand-in.
    source = Path("ffi/.work/moq-ffi")
    dest = work / "facade"
    (dest / "src").mkdir(parents=True)
    shutil.copyfile(source / "Cargo.lock", dest / "Cargo.lock")
    manifest = tomllib.loads((source / "Cargo.toml").read_text())
    # The stand-in can use TOML literal strings for Windows paths. Move the
    # parsed paths so the packager can give both checkouts a stable root.
    for dep in manifest["dependencies"].values():
        dep["path"] = Path(os.path.relpath(dep["path"], dest)).as_posix()
    manifest["dependencies"]["moq-mux"]["optional"] = True
    manifest["features"] = {"mux": ["dep:moq-mux"]}
    package = runpy.run_path("ffi/release/package.py")
    text = "".join(f"{key} = {package['toml_value'](value)}\n" for key, value in manifest.items())
    if tomllib.loads(text) != manifest:
        raise SystemExit("stand-in manifest did not round-trip")
    (dest / "Cargo.toml").write_text(text)
    lib = (source / "src/lib.rs").read_text()
    module = "pub mod mux {"
    if lib.count(module) != 1:
        raise SystemExit("expected one mux module")
    (dest / "src/lib.rs").write_text(lib.replace(module, '#[cfg(feature = "mux")]\n' + module))
    return dest / "Cargo.toml"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("work", type=Path)
    parser.add_argument("profile", choices=["mixed", "thin"])
    args = parser.parse_args()
    work = args.work.resolve()
    work.mkdir(parents=True)
    targets = {
        "darwin": ["aarch64-apple-darwin"],
        "win32": ["x86_64-pc-windows-msvc", "x86_64-pc-windows-gnu"],
        "linux": ["x86_64-unknown-linux-gnu"],
    }[sys.platform]
    if any(k in os.environ for k in ("CARGO_PROFILE_RELEASE_LTO", "CARGO_PROFILE_RELEASE_CODEGEN_UNITS")):
        raise SystemExit("unset release profile overrides")
    print(tomllib.loads(Path("moq.toml").read_text())["moq_rev"], args.profile, flush=True)
    subprocess.run(["just", "ffi", "standin"], check=True)
    manifest = facade(work)
    api, export, dist = work / "api", work / "export", work / "dist"
    env = dict(os.environ, RUST2_STD=str(Path("ffi/std").resolve()))
    # The Nix shell selects stable by default. Extraction links rustc_private.
    extract = env.copy()
    if "RUST2_TOOLCHAIN" in env:
        paths = [env.get("RUST2_CARGO_SHIM"), str(Path(env["RUST2_TOOLCHAIN"]) / "bin"), env["PATH"]]
        extract["PATH"] = os.pathsep.join(filter(None, paths))

    def run(step, environment, *options):
        before = os.times()
        start = time.monotonic()
        subprocess.run([sys.executable, "-I", "ffi/release/package.py", step,
                        "--manifest-path", manifest, *options, *targets], env=environment, check=True)
        after = os.times()
        stats = {"step": step, "wall_s": time.monotonic() - start}
        if sys.platform != "win32":
            stats["child_cpu_s"] = (after.children_user - before.children_user
                                    + after.children_system - before.children_system)
        print(json.dumps(stats), flush=True)

    run("api", extract, "--out", api)
    run("export", extract, "--api", api, "--out", export)
    for tree, features in [(export, {"mux"}), (export / "default", set())]:
        cargo = tomllib.loads((tree / "Cargo.toml").read_text())
        release = cargo["profile"]["release"]
        selected = set(cargo["dependencies"]["moq_export"]["features"])
        target = cargo.get("target", {}).get(targets[0], {})
        selected.update(target.get("dependencies", {}).get("moq_export", {}).get("features", []))
        if (selected != features
                or release["lto"] != "fat" or release["codegen-units"] != 1):
            raise SystemExit(f"unexpected features or release profile in {tree}")
    if args.profile == "thin":
        env["CARGO_PROFILE_RELEASE_LTO"] = "thin"
    run("build", env, "--export", export, "--out", dist, "--kotlin")
    for package in sorted(dist.rglob("*")):
        if package.is_file():
            print(package.relative_to(dist), package.stat().st_size)


if __name__ == "__main__":
    main()
