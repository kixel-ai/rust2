"""Check that mise.windows.toml pins each tool the flake's shells give `just ci` at the flake's version.

Reads `nix eval --json .#toolVersions` on stdin, and the mise config at the path given, or the root's.
With --fix, moves each stale pin to the flake's version, refreshes mise.windows.lock with the `mise`
on PATH, and fails, writing nothing, on a pin the flake's version can't name: `just fix-mise`.
"""

import argparse
import functools
import json
import os
import re
import subprocess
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
    "typescript": "http:typescript",
    "esbuild": "http:esbuild",
    "pyright": "npm:pyright",
    "mypy": "pypi:mypy",
    "deno": "deno",
    "bun": "bun",
    "wasm-bindgen-cli": "github:wasm-bindgen/wasm-bindgen",
    "go": "go",
    "dotnet-sdk": "http:dotnet",
    "jdk": "java",
    "kotlin": "kotlin",
    "dart": "dart",
    "kotlinx-coroutines": "http:kotlinx-coroutines",
    "xz-java": "http:xz-java",
    "netstandard-ref": "http:netstandard-ref",
    "babel-parser": "http:babel-parser",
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
    "swift": "mise's swift backend can't install swift.org's Windows installer",
}
# Pins that differ from the flake's version: the flake's, the pin, and why.
DRIFTS = {
    "pyright": ("1.1.415", "1.1.414", "npm never published the 1.1.415 the flake builds from its tag"),
}
# Pins with no flake tool, and what each is for.
HELPERS = {
    "uv": "installs the pypi: tools",
    "http:mingw": "the GCC and ar cgo links with on Windows, where the flake has no MinGW",
}


def pinned(spec):
    """A pin's version, from either form mise takes."""
    return str(spec["version"] if isinstance(spec, dict) else spec)


@functools.cache
def releases():
    """Each quest release's version and the commit its tag names, from GitHub."""
    listed = subprocess.run(
        ["git", "ls-remote", "--tags", "https://github.com/kixel-ai/quest"],
        check=True, capture_output=True, text=True,
    ).stdout.split()
    commits = {}
    for commit, ref in zip(listed[::2], listed[1::2]):
        tag = re.fullmatch(r"refs/tags/v(\d+\.\d+\.\d+)(\^\{\})?", ref)
        # An annotated tag's own object comes first; the commit is its peeled ref.
        if tag and (tag[2] or tag[1] not in commits):
            commits[tag[1]] = commit
    return commits


def same(name, flake, version, releases):
    """Whether the pin installs the flake's version of the tool."""
    if name == "quest-cli":
        # The flake's quest reports the commit flake.lock pins, which the pinned release's tag must name.
        return releases().get(version) == flake
    if name == "jdk":
        # Temurin's build numbers are its own: compare the feature, interim, and update.
        release = re.compile(r"(?:temurin-)?(\d+\.\d+\.\d+)")
        ours, theirs = release.match(version), release.match(flake)
        return bool(ours and theirs) and ours[1] == theirs[1]
    # A pin's build metadata, such as python-build-standalone's release date, names its download.
    return version.partition("+")[0] == flake


def compare(flake, tools, releases):
    """Each error, with the (name, key, pin, flake version) of a pin that only needs moving, else None."""
    errors = []
    for name in sorted((PINS.keys() | UNPINNED.keys()) - flake.keys()):
        errors.append((f"{name}: the flake's toolVersions no longer lists it; drop it from sh/check-mise.py", None))
    for name, flake_version in sorted(flake.items()):
        if name in UNPINNED:
            continue
        key = PINS.get(name)
        if key is None:
            errors.append((f"{name}: the flake has {flake_version}, which mise.windows.toml lacks and sh/check-mise.py excepts nowhere", None))
            continue
        if key not in tools:
            errors.append((f"{name}: mise.windows.toml has no {key} for the flake's {flake_version}", None))
            continue
        version = pinned(tools[key])
        want = flake_version
        if name in DRIFTS:
            drifted_from, drifted_to, _ = DRIFTS[name]
            if drifted_from != flake_version:
                errors.append((f"{name}: the flake moved to {flake_version}; pin it and drop its drift", None))
                continue
            flake_version = drifted_to
        if not same(name, flake_version, version, releases):
            errors.append((
                f"{name}: mise.windows.toml pins {key} at {version}, but the flake has {want}",
                (name, key, version, flake_version),
            ))
    pins = set(PINS.values()) | HELPERS.keys()
    for key in sorted(tools.keys() - pins):
        errors.append((f"{key}: mise.windows.toml pins it, but the flake has no such tool", None))
    return errors


def check(flake, tools, releases=releases):
    """Every mismatch between the flake's tool versions and the mise pins."""
    return [error for error, _ in compare(flake, tools, releases)]


def moves(flake, tools, releases=releases):
    """The new version of each stale pin, by key, and every error moving pins can't fix."""
    moved, errors = {}, []
    for error, stale in compare(flake, tools, releases):
        if stale is None:
            errors.append(error)
            continue
        name, key, version, want = stale
        if name == "quest-cli":
            tags = [tag for tag, commit in releases().items() if commit == want]
            if len(tags) != 1:
                errors.append(f"{error}, which {len(tags)} kixel-ai/quest release tags name, not one")
                continue
            want = tags[0]
        elif name == "jdk" or "+" in version:
            # Temurin's build number and python-build-standalone's release date are upstream's own.
            errors.append(f"{error}, whose build metadata only a person can pin")
            continue
        moved[key] = want
    return moved, errors


def repin(text, key, version, want):
    """The mise config text with key's pin moved from version to want."""
    quoted = key if re.fullmatch(r"[A-Za-z0-9_-]+", key) else json.dumps(key)
    pin = re.compile(rf'^({re.escape(quoted)}\s*=\s*(?:\{{\s*version\s*=\s*)?)"{re.escape(version)}"', re.M)
    text, count = pin.subn(lambda match: f'{match[1]}"{want}"', text)
    if count != 1:
        raise ValueError(f"{key}: found {count} pins at {version} to move, not one")
    return text


def fix(config, flake):
    """Move config's stale pins to the flake's versions and relock, returning the errors left."""
    text = config.read_text()
    moved, errors = moves(flake, tomllib.loads(text).get("tools", {}))
    if errors:
        return errors
    tools = tomllib.loads(text).get("tools", {})
    for key, want in moved.items():
        text = repin(text, key, pinned(tools[key]), want)
        print(f"{key}: {pinned(tools[key])} -> {want}", file=sys.stderr)
    lock = config.with_suffix(".lock")
    before = {path: path.read_bytes() for path in (config, lock)}
    config.write_text(text)
    # MISE_ENV selects mise.windows.toml, which .miserc.toml's auto_env loads only on Windows.
    env = os.environ | {"MISE_ENV": "windows", "MISE_TRUSTED_CONFIG_PATHS": str(config.parent.resolve())}
    try:
        subprocess.run(["mise", "lock", "--platform", "windows-x64"], check=True, cwd=config.parent, env=env)
        # mise lock only warns when it skips a pypi: tool's dependency graph, such as without uv on PATH.
        subprocess.run(["mise", "lock", "--check", "--platform", "windows-x64"], check=True, cwd=config.parent, env=env)
    except (OSError, subprocess.CalledProcessError) as error:
        for path, contents in before.items():
            path.write_bytes(contents)
        return [f"mise lock failed, so no pin moved ({error}); `just fix-mise` runs a mise and uv new enough"]
    return check(flake, tomllib.loads(config.read_text()).get("tools", {}))


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    parser.add_argument("--fix", action="store_true", help="move stale pins and refresh mise.windows.lock")
    parser.add_argument("config", nargs="?", type=Path, default=Path("mise.windows.toml"))
    args = parser.parse_args()
    flake = json.load(sys.stdin)
    if args.fix:
        if args.config.name != "mise.windows.toml":
            parser.error("--fix relocks only a mise.windows.toml")
        errors = fix(args.config, flake)
    else:
        with args.config.open("rb") as source:
            errors = check(flake, tomllib.load(source).get("tools", {}))
    for error in errors:
        print(f"error: {error}", file=sys.stderr)
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
