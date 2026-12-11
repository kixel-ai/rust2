#!/usr/bin/env python3
"""Compile cost of serde's derives against lite-json's reflect! on one generated corpus.

Generates a crate of 25 structs and 5 enums shaped like moq-auth's wire types (renames,
optional and defaulted fields, unit, internally tagged, and newtype enums), once deriving serde's
traits and calling serde_json, once wrapped in lite_json::reflect! and calling lite_json, and
counts the user-space instructions every process of a dev `cargo build` retires under
`perf stat`: cold (dependencies included, empty target directory), warm (the corpus crate
alone, incremental, after touching it), and rebuild (the corpus crate alone, non-incremental). Trials alternate between the variants; it prints each run, then the
median and range.

Run it in the dev shell, where perf comes from Nix:
    nix shell nixpkgs#perf --command quest gate python3 -I bench/lite/compile.py [--trials 5]
It calls the toolchain's own cargo, not mbx's shim, so no build cache serves either side.
"""

import argparse
import os
import pathlib
import shutil
import statistics
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[2]
WORK = ROOT / ".tmp" / "bench-lite-compile"
STRUCTS = 25
ENUMS = 5


def fields(i: int) -> list[tuple[str, str, str]]:
    """Each field as (name, type, attribute body or '')."""
    out = [
        ("root_path", "String", ""),
        ("issued_at", "u64", ""),
        ("publish", "Vec<String>", "default, skip_serializing_if = Vec::is_empty"),
        ("expires", "Option<u64>", "rename = \"exp\", default, skip_serializing_if = Option::is_none"),
        ("cluster", "bool", "default"),
        ("role", f"Role{i % 3}", ""),
    ]
    if i > 0:
        out.append(("parent", f"Option<Box<Item{i - 1}>>", "default, skip_serializing_if = Option::is_none"))
    if i % 2:
        out.append(("event", "Event", ""))
    if i % 3 == 0:
        out.append(("legacy", "Legacy", ""))
    return out


def serde_attr(body: str) -> str:
    # serde quotes paths; lite-json takes them bare.
    parts = []
    for part in body.split(", "):
        key, _, value = part.partition(" = ")
        if key == "skip_serializing_if":
            value = f'"{value}"'
        parts.append(f"{key} = {value}" if value else key)
    return ", ".join(parts)


def corpus(variant: str) -> str:
    serde = variant == "serde"
    lines = []
    if serde:
        lines.append("use serde::{Deserialize, Serialize};")
        derive = "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]"
    else:
        lines.append("lite_json::reflect! {")
        derive = "#[derive(Clone, Debug, PartialEq)]"

    def attr(body: str) -> str:
        if not body:
            return ""
        return f"#[serde({serde_attr(body)})]" if serde else f"#[reflect({body})]"

    for e in range(3):
        lines += [derive, attr('rename_all = "lowercase"'), f"pub enum Role{e} {{ Publisher, Subscriber, Relay }}"]
    lines += [
        derive,
        attr('tag = "event", rename_all = "lowercase"'),
        "pub enum Event { Connect, Revalidate { "
        + attr("default, skip_serializing_if = Option::is_none")
        + " auth: Option<String> }, Close { code: u32, reason: String } }",
        derive,
        attr("untagged"),
        "pub enum Legacy { One(String), Many(Vec<String>) }",
    ]
    for i in range(STRUCTS):
        lines += [derive, attr('rename_all = "camelCase"'), f"pub struct Item{i} {{"]
        for name, ty, body in fields(i):
            lines.append(f"    {attr(body)} pub {name}: {ty},")
        lines.append("}")
    if not serde:
        lines.append("}")
    encode = "serde_json::to_string" if serde else "lite_json::to_string"
    decode = "serde_json::from_str" if serde else "lite_json::from_str"
    unwrap = ".unwrap()" if serde else ""
    lines.append("pub fn round_trip(json: &[&str]) -> usize {")
    lines.append("    let mut n = 0;")
    for i in range(STRUCTS):
        lines.append(f"    if let Ok(v) = {decode}::<Item{i}>(json[{i}]) {{ n += {encode}(&v){unwrap}.len(); }}")
    lines.append("    n")
    lines.append("}")
    return "\n".join(lines) + "\n"


def manifest(variant: str) -> str:
    deps = (
        'serde = { version = "1", features = ["derive"] }\nserde_json = "1"\n'
        if variant == "serde"
        else f'lite-json = {{ path = "{ROOT / "lite" / "json"}" }}\n'
    )
    return f'[package]\nname = "corpus"\nversion = "0.0.0"\nedition = "2024"\n\n[workspace]\n\n[dependencies]\n{deps}'


def instructions(cmd: list[str], cwd: pathlib.Path, env: dict[str, str]) -> int:
    result = subprocess.run(
        ["perf", "stat", "-x,", "-e", "instructions:u", "--", *cmd],
        cwd=cwd,
        env=env,
        capture_output=True,
        text=True,
        check=True,
    )
    for line in result.stderr.splitlines():
        fields = line.split(",")
        if len(fields) > 2 and fields[2].startswith("instructions"):
            return int(fields[0])
    raise RuntimeError(f"perf printed no count:\n{result.stderr}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--trials", type=int, default=5)
    args = parser.parse_args()

    cargo = str(pathlib.Path(shutil.which("rustc")).resolve().parent / "cargo")
    env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTC_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER"))}
    env["CARGO_INCREMENTAL"] = "1"
    dirs = {}
    for variant in ("serde", "lite"):
        crate = WORK / variant
        (crate / "src").mkdir(parents=True, exist_ok=True)
        (crate / "Cargo.toml").write_text(manifest(variant))
        (crate / "src" / "lib.rs").write_text(corpus(variant))
        subprocess.run([cargo, "generate-lockfile", "--offline"], cwd=crate, env=env, check=True, capture_output=True)
        dirs[variant] = crate

    results: dict[tuple[str, str], list[int]] = {}
    for trial in range(args.trials):
        for variant, crate in dirs.items():
            shutil.rmtree(crate / "target", ignore_errors=True)
            build = [cargo, "build", "--offline", "--quiet"]
            cold = instructions(build, crate, env)
            (crate / "src" / "lib.rs").touch()
            warm = instructions(build, crate, env)
            # Without incremental state, as a CI build or a cache miss rebuilds the crate.
            (crate / "src" / "lib.rs").touch()
            rebuild = instructions(build, crate, {**env, "CARGO_INCREMENTAL": "0"})
            for kind, count in (("cold", cold), ("warm", warm), ("rebuild", rebuild)):
                results.setdefault((variant, kind), []).append(count)
            print(
                f"trial {trial + 1} {variant}: cold {cold / 1e9:.2f}G, warm {warm / 1e9:.2f}G, "
                f"rebuild {rebuild / 1e9:.2f}G",
                flush=True,
            )

    print("\n| build | serde (median, range) | lite-json (median, range) | change |")
    print("|---|---|---|---|")
    for kind in ("cold", "warm", "rebuild"):
        serde, lite = results[("serde", kind)], results[("lite", kind)]
        ms, ml = statistics.median(serde), statistics.median(lite)
        print(
            f"| {kind} | {ms / 1e9:.2f}G ({min(serde) / 1e9:.2f}-{max(serde) / 1e9:.2f}) "
            f"| {ml / 1e9:.2f}G ({min(lite) / 1e9:.2f}-{max(lite) / 1e9:.2f}) | {(ml - ms) / ms * 100:+.1f}% |"
        )


if __name__ == "__main__":
    main()
