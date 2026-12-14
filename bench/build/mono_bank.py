"""Generate mono-bank.sh's bank crate: one public function per generic instance that the census saw codegened
in a workspace unit, external, and naming only third-party types, which reifies that instance so every crate
loading the bank reuses its copy under `-Z share-generics`.

Usage: python3 -I mono_bank.py <census dir> <workspace packages file> <cargo tree file> <bank dir>
writes <bank dir>/src/lib.rs and <bank dir>/Cargo.toml's dependencies, and prints the candidate count. The tree
file is `cargo tree -e normal --prefix none -f "{lib}|{p}|{f}"` of the build the bank serves: the bank depends
only on crates in it with one version each, and with that build's features, so it adds no crate or feature to it.
`prune` then drops each line rustc rejects, and each dependency no line still names:
python3 -I mono_bank.py prune <lib.rs> <cargo JSON messages>
and `blast` sizes what a lockfile bump rebuilds with and without the bank:
python3 -I mono_bank.py blast <bank Cargo.toml> <member|lib lines>
"""

import collections
import glob
import json
import os
import re
import sys

SEGMENT = re.compile(r"(?<![\w:@'])([A-Za-z_][A-Za-z0-9_]*)::")
# An identifier that starts a path: a crate root, a primitive, a keyword, or else a local item or type parameter,
# which the census prints without its crate.
START = re.compile(r"(?<![\w:@'])([A-Za-z_][A-Za-z0-9_]*)")
PRIMITIVES = {"bool", "char", "str", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128",
    "isize", "f16", "f32", "f64", "f128", "as", "dyn", "mut", "const", "fn", "for", "unsafe", "extern"}
BLOCK = re.compile(r"\{(?:closure|async block|async fn body|coroutine|async closure|gen block)@")
SYSROOT = {"std", "core", "alloc"}


def load_units(census):
    for path in glob.glob(os.path.join(census, "*", "unit.json")):
        with open(path) as f:
            unit = json.load(f)
        unit["dir"] = os.path.dirname(path)
        yield unit


def tree_crates(path):
    """Lib names of the tree's normal, non-proc-macro registry crates with exactly one version."""
    versions = collections.defaultdict(set)
    for line in open(path):
        # cargo tree separates the trees of several packages with a blank line.
        if not line.strip():
            continue
        lib, package, features = line.rstrip("\n").removesuffix(" (*)").split("|")
        package = package.split()
        if "(proc-macro)" in package or any(field.startswith("(/") for field in package):
            continue
        versions[lib].add((package[0], package[1].lstrip("v"), features))
    return {lib: next(iter(v)) for lib, v in versions.items() if len(v) == 1}


def expression(name):
    """A Rust expression reifying the printed instance, or None where none can name it."""
    if "<impl " in name:
        return None
    shim = re.fullmatch(r"std::ptr::drop_glue::<(.*)> - shim\(Some\(.*\)\)", name)
    if shim:
        return f"std::ptr::drop_in_place::<{shim.group(1)}>"
    if " - shim" in name or "{" in name:
        return None
    return name


def prune(source, messages):
    """Drop each line of the bank source that a rustc error in cargo's JSON messages points at, then each
    dependency of the bank's Cargo.toml no surviving line names; fail if an error points outside the bank or no
    error points at a line, since no pruning could then converge."""
    bad = set()
    for line in open(messages):
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        diagnostic = message.get("message") or {}
        if message.get("reason") != "compiler-message" or diagnostic.get("level") != "error":
            continue
        lines = {s["line_start"] for s in diagnostic["spans"] if s["file_name"].endswith("mono-bank/src/lib.rs")}
        if not lines and diagnostic["spans"]:
            sys.exit(f"an error outside the bank: {diagnostic['rendered']}")
        bad |= lines
    if not bad:
        sys.exit("no rustc error points at a bank line")
    with open(source) as f:
        text = f.readlines()
    kept = [line for number, line in enumerate(text, 1) if number not in bad]
    with open(source, "w") as f:
        f.writelines(kept)
    used = set(SEGMENT.findall("".join(kept)))
    manifest = os.path.join(os.path.dirname(os.path.dirname(source)), "Cargo.toml")
    with open(manifest) as f:
        head, _, deps = f.read().partition("[dependencies]\n")
    deps = [line for line in deps.splitlines(keepends=True) if line.split(" = ", 1)[0] in used]
    with open(manifest, "w") as f:
        f.write(head + "[dependencies]\n" + "".join(deps))
    print(len(text) - len(kept))


def blast(manifest, members):
    """Print the bank's dependency count, the members loading it, and how many of those members' builds a
    lockfile bump of each dependency rebuilds today on average (the bank makes it every member), and for how
    many dependencies that is a single member. <members> holds `member|lib` lines of each loading member's
    normal dependency graph."""
    with open(manifest) as f:
        deps = [line.split(" = ", 1)[0] for line in f.read().partition("[dependencies]\n")[2].splitlines() if line]
    graphs = collections.defaultdict(set)
    for line in open(members):
        member, _, lib = line.rstrip("\n").partition("|")
        graphs[member].add(lib)
    counts = [sum(dep in graph for graph in graphs.values()) for dep in deps]
    print(len(deps), len(graphs), round(sum(counts) / len(counts), 1), counts.count(1))


def main():
    if sys.argv[1] == "prune":
        return prune(*sys.argv[2:])
    if sys.argv[1] == "blast":
        return blast(*sys.argv[2:])
    census, packages, tree, bank = sys.argv[1:]
    workspace = set(open(packages).read().split())
    crates = tree_crates(tree)
    copies = collections.Counter()
    for unit in load_units(census):
        if unit["package"] not in workspace or unit["crate"] == "build_script_build" or "proc-macro" in unit["types"]:
            continue
        for line in open(os.path.join(unit["dir"], "items")):
            if not line.startswith("MONO_ITEM fn "):
                continue
            name, _, cgus = line[len("MONO_ITEM fn ") :].rstrip("\n").rpartition(" @@ ")
            if "[Internal]" in cgus:
                continue
            # A shim's ` - shim(Some(T))` suffix names no crate; filter on the item it belongs to.
            starts = set(START.findall(name.partition(" - shim(")[0])) - PRIMITIVES
            if starts and not BLOCK.search(name) and starts <= SYSROOT | crates.keys():
                copies[name] += 1
    used = set()
    lines = []
    for name, count in sorted(copies.items(), key=lambda kv: (-kv[1], kv[0])):
        expr = expression(name)
        if expr is None:
            continue
        used |= {s for s in SEGMENT.findall(expr) if s in crates}
        lines.append(f"pub fn i{len(lines)}() -> *const () {{ {expr} as *const () }}")
    os.makedirs(os.path.join(bank, "src"), exist_ok=True)
    with open(os.path.join(bank, "src", "lib.rs"), "w") as f:
        f.write("#![allow(warnings)]\n#![feature(never_type)]\nextern crate alloc;\n")
        f.write("\n".join(lines) + "\n")
    with open(os.path.join(bank, "Cargo.toml"), "w") as f:
        f.write('[package]\nname = "mono-bank"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n\n[dependencies]\n')
        for lib in sorted(used):
            package, version, features = crates[lib]
            features = json.dumps([f for f in features.split(",") if f and f != "default"])
            rename = "" if lib == package else f'package = "{package}", '
            f.write(f'{lib} = {{ {rename}version = "={version}", default-features = false, features = {features} }}\n')
    print(len(copies), len(lines))


if __name__ == "__main__":
    main()
