"""Exercise the real Cargo streams. Pass a pre-split rust2-ffi as the second binary to
compare every diagnostic and generated file, including the API written on a reuse hit.
Run in the pinned nightly environment with RUST2_STD and RUST2_EXTRACT set.
For --missed, build both collectors with the first refusal's first construct changed
to NOT_INFERRED and its note set to (c.api.functions[0].span, "inference note")
before returning Collected. Only an inference bug produces this diagnostic.
"""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

FORMATS = ("human", "short", "json", "json-diagnostic-short", "json-diagnostic-rendered-ansi",
           "json-render-diagnostics")
GOOD = """pub struct Owner(pub u32);
impl Owner {
    pub fn gone(&self) -> u32 { self.0 }
}
"""
BAD = """#![allow(non_snake_case, unused_variables, dead_code)]
pub struct Lone(u8);
pub fn lone() -> Lone { Lone(0) }
pub fn among(a: Option<&Lone>, b: Option<&Lone>, c: Option<&Lone>) {}
pub fn first_lone<'a>(a: &'a Lone, b: &Lone) -> &'a Lone { a }
pub fn unsupported(value: (&str, u8)) -> u8 { value.1 }
macro_rules! clash { () => {
    pub fn one(_A: u8, A: u8) {}
    pub fn two(_A: u8, A: u8) {}
} }
clash!();
"""


def check(exe, root, fmt, color, *, missed=False, cache=False):
    src = root / "src/lib.rs"
    out = root / "out"
    manifest = root / "Cargo.toml"
    manifest.write_text('[workspace]\n[package]\nname="sample"\nversion="0.0.0"\nedition="2024"\n')
    results = []

    def invoke(name, source, *args, success=False, keep=False, env=None):
        if not keep:
            shutil.rmtree(out, ignore_errors=True)
            src.write_text(source)
        cmd = [exe, *args, "--", "--quiet", "--message-format", fmt, "--color", color]
        ran = subprocess.run(cmd, cwd=root, capture_output=True, env=env)
        assert ran.returncode == (0 if success else 1), (name, cmd, ran)
        streams = (ran.stdout, ran.stderr)
        if fmt.startswith("json"):
            events = [json.loads(line) for line in ran.stdout.splitlines()]
            finished = [e for e in events if e["reason"] == "build-finished"]
            assert finished == [{"reason": "build-finished", "success": success}], (name, ran)
            assert events[-1] == finished[0]
            for e in events[:-1]:
                assert e["package_id"] and e["manifest_path"] == str(manifest) and e["target"]["name"]
                if e["reason"] == "compiler-artifact":
                    assert not e["fresh"]
                    # Cargo hashes the wrapper path into the artifact directory and filename.
                    e["filenames"] = [Path(f).suffix for f in e["filenames"]]
            if fmt == "json-render-diagnostics":
                assert all(e["reason"] != "compiler-message" for e in events)
            else:
                assert b"rust2-ffi:" not in ran.stderr
            streams = (events, ran.stderr)
        else:
            assert not ran.stdout, ran
        files = {p.relative_to(out): p.read_bytes() for p in out.rglob("*") if p.is_file()}
        if not success and not missed:
            assert not files, (name, files.keys())
        results.append((name, *streams, files))
        return ran.stdout + ran.stderr

    if missed:
        failed = invoke("missed", BAD, "--census", "out")
        assert b"inference missed an instance" in failed
        if fmt != "short":
            assert b"inference note" in failed
        assert "instance not inferred" in (out / "sample.md").read_text()
        if fmt == "json":
            message = results[-1][1][0]["message"]
            assert message["spans"][0]["line_start"] == 6
            assert message["children"][0]["level"] == "note" and message["children"][0]["spans"]
        return results

    export = ("--out", "out")
    invoke("cold", GOOD, *export, success=True)
    api = out / "api.json"
    baseline = root / "baseline.json"
    baseline.write_bytes(api.read_bytes())
    api.unlink()
    invoke("fresh", GOOD, *export, success=True, keep=True)
    assert api.read_bytes() == baseline.read_bytes()
    assert json.loads(api.read_bytes())["api"]["records"][0]["span"]["file"] == "src/lib.rs"
    if cache:
        # Change the helper's bytes only, keeping its path and behavior.
        shim = root / "extract"
        shim.write_text("""#!/bin/sh
if [ -n "$RUST2_DRIVER_RUSTC" ]; then
    export RUST2_DRIVER_RUSTC="$HELPER"
    if [ "$1" -ef "$0" ]; then
        shift
        set -- "$HELPER" "$@"
    fi
fi
exec "$HELPER" "$@"
""")
        shim.chmod(0o700)
        env = dict(os.environ, RUST2_EXTRACT=str(shim), HELPER=os.environ["RUST2_EXTRACT"])
        stamp, = (root / "target/rust2-ffi/exports").glob("*.json")
        keys = []
        for extra in ("", "# rebuilt\n"):
            with shim.open("a") as file:
                file.write(extra)
            invoke("rebuild", GOOD, *export, success=True, keep=True, env=env)
            keys.append(json.loads(stamp.read_bytes())["key"])
        assert keys[0] != keys[1]
    invoke("compile", "pub fn broken() -> u8 { false }", *export)
    invoke("refusals", BAD, *export, "--baseline", "missing.json")
    if fmt == "json":
        messages = [e["message"] for e in results[-1][1] if e.get("message")]
        expected = ["tuple of references", "sample::one", "sample::two", "Swift", "std_ref", "the baseline"]
        assert len(messages) == len(expected), messages
        for message, needle in zip(messages, expected):
            assert needle in message["message"], message
        assert [m["spans"][0]["line_start"] for m in messages[:-1]] == [6, 8, 9, 4, 5]
        assert [m["children"][0]["level"] for m in messages[:-1]] == ["help", "note", "note", "help", "help"]
        assert all(m["children"][0]["spans"] for m in messages[1:3])
    invoke("census", BAD, "--census", "out", success=True)
    text = (out / "sample.md").read_text()
    assert "src/lib.rs:6:" in text and "src/lib.rs:11:" in text, text
    for stale in (False, True):
        changed = GOOD.replace("    pub fn gone", "  //pub fn gone") + ("\n" if stale else "")
        result = invoke("stale" if stale else "intact", changed, *export, "--baseline", baseline)
        if fmt == "json":
            error = json.loads(result.splitlines()[0])["message"]
            assert "removed" in error["message"] and error["spans"][0]["line_start"] == (1 if stale else 3), error
    # A second staged target with the same cfgs cannot gate a target-specific constant.
    staged = root / "staged.json"
    invoke("stage", "pub const ONLY: u8 = 1;", "--api", staged, success=True)
    data = json.loads(staged.read_bytes())
    target, = data["api"]["targets"]
    data["api"]["targets"] = ["other"]
    data["api"]["profiles"]["other"] = data["api"]["profiles"].pop(target)
    staged.write_text(json.dumps(data))
    assert b"cannot export const" in invoke("gated", "", *export, "--with", staged)
    assert b"differs between" in invoke("merge", "pub const ONLY: u8 = 2;", *export, "--with", staged)
    with manifest.open("a") as file:
        file.write('[lib]\nname="_1"\n')
    assert b"names no C prefix" in invoke("prefix", GOOD, *export)
    return results


def compare(root, exe, reference, missed):
    for fmt in FORMATS:
        for color in ("never", "always"):
            def run(binary):
                shutil.rmtree(root, ignore_errors=True)
                (root / "src").mkdir(parents=True)
                return check(binary, root, fmt, color, missed=missed)

            print(fmt, color, flush=True)
            before = run(reference)
            after = run(exe)
            for a, b in zip(before, after, strict=True):
                for field, old, new in zip(("case", "stdout", "stderr", "files"), a, b, strict=True):
                    if old != new:
                        if field == "files":
                            raise AssertionError((a[0], [p for p in old.keys() | new.keys() if old.get(p) != new.get(p)]))
                        raise AssertionError((a[0], field, old, new))



def failures(exe, root):
    """Replace only the callback executable in the real helper's per-run context."""
    (root / "Cargo.toml").write_text('[workspace]\n[package]\nname="sample"\nversion="0.0.0"\nedition="2024"\n')
    wrapper = root / "cargo-probe"
    wrapper.write_text(f"#!{sys.executable} -I\n" + """
import json, os, sys
from pathlib import Path
case = os.environ["CASE"]
if len(sys.argv) > 1:
    assert "RUST2_FFI_CALLBACK" not in os.environ
    if "RUST2_FFI_CONTEXT" in os.environ:
        path = Path(os.environ["RUST2_FFI_CONTEXT"])
        assert path.parent.stat().st_mode & 0o777 == 0o700
        Path(os.environ["PROBE"]).write_text(str(path))
        ctx = json.loads(path.read_text())
        assert Path(ctx["ffi_exe"]) == Path(os.environ["STAGED_CLI"])
        assert Path(ctx["extract_exe"]) == Path(os.environ["RUST2_EXTRACT"])
        ctx["ffi_exe"] = str(path.parent / "missing") if case == "spawn" else sys.argv[0]
        path.write_text(json.dumps(ctx))
    cargo = os.environ["REAL_CARGO"]
    os.execv(cargo, [cargo, *sys.argv[1:]])
assert os.environ["RUST2_FFI_CALLBACK"] == "1"
assert not {"RUSTC", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"} & os.environ.keys()
print("private stderr", file=sys.stderr, flush=True)
if case == "panic":
    raise RuntimeError("early failure")
if case == "signal":
    os.kill(os.getpid(), 15)
if case == "large":
    print(" " * 262144, flush=True)
    print("x" * 262144, file=sys.stderr, flush=True)
data = sys.stdin.buffer.read()
assert len(data) > 131072, len(data)
if case == "large":
    assert "Census" in json.loads(data)
    print(json.dumps({"Census": {"text": "done"}}))
elif case == "truncated":
    print('{"Census":')
elif case == "malformed":
    print("garbage")
else:
    bad = 4294967295
    diag = {"span": bad if case == "primary" else 0,
            "children": [{"Note": [bad, "bad note"]}], "message": "invalid diagnostic"}
    print(json.dumps({"Export": {"diagnostics": [diag], "write_api": None, "error": None}}))
""")
    wrapper.chmod(0o700)
    probe = root / "context-path"
    out = root / "out"
    shutil.rmtree(out, ignore_errors=True)
    (root / "src/lib.rs").write_text("/// " + "x" * 262144 + "\n" + GOOD)
    for case, needle in [("spawn", "starting callback"), ("panic", "early failure"), ("signal", "signal"),
                         ("truncated", "invalid reply"), ("malformed", "invalid reply"),
                         ("primary", "unknown session span"), ("note", "unknown session span"), ("large", None)]:
        mode = "--census" if case in ("truncated", "large") else "--out"
        env = dict(os.environ, CASE=case, PROBE=str(probe), CARGO=str(wrapper),
                   REAL_CARGO=os.environ["CARGO"], STAGED_CLI=str(exe), RUST2_FFI_CALLBACK="1")
        cmd = [exe, mode, "out", "--", "--quiet", "--message-format=json"]
        ran = subprocess.run(cmd, cwd=root, capture_output=True, env=env)
        assert ran.returncode == (0 if needle is None else 1), (case, ran)
        assert probe.exists() and not Path(probe.read_text()).parent.exists(), (case, ran)
        assert b"private stderr" not in ran.stderr
        events = [json.loads(line) for line in ran.stdout.splitlines()]
        assert [e for e in events if e["reason"] == "build-finished"] == [
            {"reason": "build-finished", "success": needle is None}], (case, ran)
        if needle is None:
            assert (out / "sample.md").read_text() == "done"
        else:
            assert not out.exists()
            message, = [e["message"]["message"] for e in events if e["reason"] == "compiler-message"]
            assert needle in message and "invalid diagnostic" not in message, (case, message)
            if case != "spawn":
                assert "private stderr" in message and ("exit status" in message or "signal" in message), message


if __name__ == "__main__":
    os.environ.pop("CARGO_TARGET_DIR", None)
    os.environ["CARGO"] = str(Path(os.environ["RUST2_TOOLCHAIN"]) / "bin/cargo") if os.environ.get("RUST2_TOOLCHAIN") else shutil.which("cargo")
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve() / "sample"
        exe = Path(sys.argv[1]).resolve()
        if len(sys.argv) >= 3:
            compare(root, exe, Path(sys.argv[2]).resolve(), sys.argv[3:] == ["--missed"])
        else:
            (root / "src").mkdir(parents=True)
            check(exe, root, "json", "never", cache=True)
            failures(exe, root)
