"""Check that mise.windows.toml pins each tool the flake's shells give `just ci` at the flake's version.

Reads `nix eval --json .#toolVersions` on stdin, and the mise config at the path given, or the root's.
"""

import json
import re
import sys
import tomllib
from pathlib import Path

# Each flake tool's mise pin.
PINS = {
    "actionlint": "aqua:rhysd/actionlint",
    "shfmt": "aqua:mvdan/sh",
    "shellcheck": "aqua:koalaman/shellcheck",
    "taplo": "aqua:tamasfe/taplo",
    "just": "aqua:casey/just",
    "jq": "aqua:jqlang/jq",
    "gh": "aqua:cli/cli",
    "quest-cli": "github:kixel-ai/quest",
    "cargo-nextest": "aqua:nextest-rs/nextest/cargo-nextest",
    "cargo-shear": "github:Boshen/cargo-shear",
    "cargo-sort": "github:DevinR528/cargo-sort",
    "cargo-deny": "aqua:EmbarkStudios/cargo-deny",
    "cargo-semver-checks": "github:obi1kenobi/cargo-semver-checks",
    "python3": "python",
    "nodejs": "node",
    "typescript": "npm:typescript",
    "esbuild": "npm:esbuild",
    "pyright": "npm:pyright",
    "mypy": "pypi:mypy",
    "deno": "deno",
    "bun": "bun",
    "wasm-bindgen-cli": "github:wasm-bindgen/wasm-bindgen",
    "go": "go",
    "dotnet-sdk": "dotnet",
    "jdk": "java",
    "kotlin": "kotlin",
    "dart": "dart",
    "kotlinx-coroutines": "http:kotlinx-coroutines",
    "xz-java": "http:xz-java",
    "netstandard-ref": "http:netstandard-ref",
    "python314t": "http:python-314t",
    "python315t": "http:python-315t",
    "python315": "http:python-315",
    "clang": "http:clang",
}
# The flake tools Windows goes without, and why. sh/dispatch.sh refuses what needs them.
UNPINNED = {
    "toolchain": "rustup installs Rust from the rust-toolchain files, which sh/check-toolchains.py checks",
    "git": "Git for Windows, whose bash runs the recipes, is the host's",
    "nixfmt": "nixfmt has no native Windows build",
    "lean4": "Lean runs only in `nix develop .#lean`",
    "swift": "Windows' Swift toolchain is untried (quest/m0/windows-checks/ffi-swift.md)",
}
# Pins that differ from the flake's version: the flake's, the pin, and why.
DRIFTS = {
    "pyright": ("1.1.415", "1.1.414", "npm never published the 1.1.415 the flake builds from its tag"),
}
# Pins with no flake tool, and what each is for.
HELPERS = {"uv": "installs the pypi: tools"}


def pinned(spec):
    """A pin's version and options, from either form mise takes."""
    if isinstance(spec, dict):
        return str(spec["version"]), spec
    return str(spec), {}


def same(name, flake, version, options):
    """Whether the pin installs the flake's version of the tool."""
    if name == "quest-cli":
        # The flake's quest reports the commit flake.lock pins; the pin records it beside its tag.
        return options.get("rev") == flake
    if name == "jdk":
        # Temurin's build numbers are its own: compare the feature, interim, and update.
        release = re.compile(r"(?:temurin-)?(\d+\.\d+\.\d+)")
        ours, theirs = release.match(version), release.match(flake)
        return bool(ours and theirs) and ours[1] == theirs[1]
    return version == flake


def check(flake, tools):
    """Every mismatch between the flake's tool versions and the mise pins."""
    errors = []
    for name in sorted((PINS.keys() | UNPINNED.keys()) - flake.keys()):
        errors.append(f"{name}: the flake's toolVersions no longer lists it; drop it from sh/check-mise.py")
    for name, flake_version in sorted(flake.items()):
        if name in UNPINNED:
            continue
        key = PINS.get(name)
        if key is None:
            errors.append(f"{name}: the flake has {flake_version}, which mise.windows.toml lacks and sh/check-mise.py excepts nowhere")
            continue
        if key not in tools:
            errors.append(f"{name}: mise.windows.toml has no {key} for the flake's {flake_version}")
            continue
        version, options = pinned(tools[key])
        want = flake_version
        if name in DRIFTS:
            drifted_from, drifted_to, _ = DRIFTS[name]
            if drifted_from != flake_version:
                errors.append(f"{name}: the flake moved to {flake_version}; pin it and drop its drift")
                continue
            flake_version = drifted_to
        if not same(name, flake_version, version, options):
            shown = f"rev {options.get('rev')}" if name == "quest-cli" else version
            errors.append(f"{name}: mise.windows.toml pins {key} at {shown}, but the flake has {want}")
    pins = set(PINS.values()) | HELPERS.keys()
    for key in sorted(tools.keys() - pins):
        errors.append(f"{key}: mise.windows.toml pins it, but the flake has no such tool")
    return errors


def main():
    config = Path(sys.argv[1] if len(sys.argv) > 1 else "mise.windows.toml")
    with config.open("rb") as source:
        tools = tomllib.load(source).get("tools", {})
    errors = check(json.load(sys.stdin), tools)
    for error in errors:
        print(f"error: {error}", file=sys.stderr)
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
