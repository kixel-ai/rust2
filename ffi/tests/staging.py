"""Linux integration test. Run from the repo root with
nix develop --command quest gate python3 -I ffi/tests/staging.py

Simulate mbx's symlinked targets and Cargo's final links without collecting any
real build cache. Use real compiled executables, extraction and callbacks.
"""

import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile
import threading

TOOLS = ("rust2-ffi", "rust2-extract", "rust2-pack")
PAIR = ("ffi_exe", "extract_exe")


def context(root, label):
    return json.loads((root / f"{label}.json").read_text())


def check_pair(ctx, version):
    for key in PAIR:
        path = Path(ctx[key])
        assert "/.work/stage/" in str(path), path
        with path.open("rb") as exe:
            exe.seek(-1, 2)
            assert exe.read() == version.encode(), path


def export(root, label, version):
    # Nested exports start outside the pending callback's Cargo environment.
    keep = ("HOME", "PATH", "USER", "TMPDIR", "RUST2_STD", "RUST2_TOOLCHAIN",
            "RUST2_CARGO_SHIM", "SSL_CERT_FILE", "CARGO_HOME", "NIX_SSL_CERT_FILE")
    env = {k: os.environ[k] for k in keep if k in os.environ}
    env.update(LABEL=label, VERSION=version, CARGO_TARGET_DIR=str(root / label))
    args = [root / "xtask-run", "ffi", "run", "--out", label]
    if label != "base":
        args.extend(["--baseline", "base/api.json"])
    result = subprocess.run(args, cwd=root, env=env, capture_output=True)
    if label == "fail":
        assert result.returncode and b"planned callback failure" in result.stderr, result.stderr
        assert not (root / "ffi/fail").exists()
    else:
        assert result.returncode == 0, result.stderr


def callback(root, label, version):
    assert os.environ["RUST2_FFI_CALLBACK"] == "1"
    ctx = context(root, label)
    check_pair(ctx, version)
    if label == "pending":
        for other, tag in [("peer", "1"), ("replacement", "2")]:
            export(root, other, tag)
            paths = context(root, other)
            assert all((paths[k] == ctx[k]) == (other == "peer") for k in PAIR)
        check_pair(ctx, version)
    if label == "fail":
        sys.exit("planned callback failure")
    os.execv(ctx["ffi_exe"], [ctx["ffi_exe"]])


def cargo(root, args):
    label = os.environ.get("LABEL")
    version = os.environ.get("VERSION", "0")
    if not label:
        # mbx must resolve the real toolchain, never this shim.
        os.environ["PATH"] = ":".join(p for p in os.environ["PATH"].split(":") if p != str(root / "bin"))
    if not args:
        callback(root, label, version)
    if label and args[0] == "metadata" and Path.cwd() in (root, root / "nightly"):
        print(json.dumps({"build_directory": str(Path.cwd() / "target")}))
        return
    if args[0] == "build" and "--target-dir" in args and set(TOOLS).intersection(args):
        name, = set(TOOLS).intersection(args)
        output = Path(args[args.index("--target-dir") + 1])
        assert ".work/stage" in str(output) and output.name == "output"
        target = root / ("nightly/target" if name == "rust2-extract" else "target")
        original = target / "debug" / name
        original.parent.mkdir(exist_ok=True)
        if not label:
            # Cargo still uses the real build cache, but publishes to our disposable target.
            args[args.index("--target-dir") + 1] = str(target)
            build = subprocess.run([os.environ["REAL_CARGO"], *args], check=True, stdout=subprocess.PIPE)
            artifact, = [m["executable"] for m in map(json.loads, build.stdout.splitlines())
                         if m.get("executable") and m["target"]["name"] == name]
            shutil.copy(artifact, root / name)
        # Never modify Cargo's hardlinked build artifacts.
        original.unlink(missing_ok=True)
        shutil.copy(root / name, original)
        with original.open("ab") as exe:
            exe.write(version.encode())  # ELF tolerates trailing bytes.
        dest = output / "debug" / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        os.link(original, dest)
        print(json.dumps(dict(reason="compiler-artifact", target=dict(name=name), executable=str(dest))))
        shutil.rmtree(original.parent)
        (root / f"{os.environ.get('LANE')}-{name}").touch()
        return
    if "RUST2_FFI_CONTEXT" in os.environ:
        path = Path(os.environ["RUST2_FFI_CONTEXT"])
        ctx = json.loads(path.read_text())
        assert not (root / "nightly/target/debug").exists()
        check_pair(ctx, version)
        if label:
            (root / f"{label}.json").write_text(json.dumps(ctx))
            (root / f"{label}.ctx").write_text(str(path))
            ctx["ffi_exe"] = sys.argv[0]
            path.write_text(json.dumps(ctx))
        elif "moq-web" in str(ctx["mode"]):
            with socket.socket(socket.AF_UNIX) as sock:
                sock.connect(str(root / "permit"))
                sock.sendall(b"?")
                assert sock.recv(1) == b"!"
                (root / "admitted").touch()
    tool = os.environ["RUST2_TOOLCHAIN"] + "/bin/cargo" if label else os.environ["REAL_CARGO"]
    os.execv(tool, [tool, *args])


def run(root):
    repo = Path.cwd()
    for sub in ("bin", "xtask", "nightly", "ffi/src", "stable-pool", "nightly-pool"):
        (root / sub).mkdir(parents=True)
    (root / "target").symlink_to(root / "stable-pool")
    (root / "nightly/target").symlink_to(root / "nightly-pool")
    shim = root / "bin/cargo"
    shim.write_text(f"#!{sys.executable} -I\n" + Path(__file__).read_text())
    shim.chmod(0o755)
    subprocess.run(["just", "xtask", "--help"], check=True, stdout=subprocess.DEVNULL)
    tests = subprocess.run(["cargo", "test", "--no-run", "--locked", "-p", "rust2-ffi-tests",
                            "--test", "fixtures", "--message-format=json-render-diagnostics"],
                           env=dict(os.environ, RUSTC_WORKSPACE_WRAPPER=shutil.which("clippy-driver")),
                           stdout=subprocess.PIPE, check=True)
    runner, = [m["executable"] for m in map(json.loads, tests.stdout.splitlines()) if m.get("executable")]
    os.environ.update(REAL_CARGO=os.environ["RUST2_CARGO_SHIM"] + "/cargo",
                      RUST2_CARGO_SHIM=str(root / "bin"), PATH=f"{root}/bin:{os.environ['PATH']}",
                      RUST2_STD=str(repo / "ffi/std"))

    def evicted(lane):
        for name in TOOLS[:2]:
            assert (root / f"{lane}-{name}").exists(), (lane, name)

    for case in ("lacks_recursion", "leaf_profile"):
        subprocess.run([runner, "--exact", case, "--nocapture"], cwd=repo / "ffi/tests",
                       env=dict(os.environ, LANE="fixtures", RUST2_STEP_RUN_ID=root.name), check=True)
    evicted("fixtures")
    with socket.socket(socket.AF_UNIX) as server:
        server.bind(str(root / "permit"))
        server.listen()

        def admit():
            while True:
                conn, _ = server.accept()
                with conn:
                    assert conn.recv(1) == b"?"
                    assert not (root / "nightly/target/debug").exists()
                    conn.sendall(b"!")

        threading.Thread(target=admit, daemon=True).start()
        subprocess.run([repo / "target/xtask/debug/xtask", "ffi", "surface", "--check"],
                       env=dict(os.environ, LANE="surface"), check=True)
        evicted("surface")
        assert (root / "admitted").exists()

    (root / "xtask/Cargo.toml").touch()
    shutil.copy(repo / "nightly/rust-toolchain.toml", root / "nightly")
    shutil.copy(repo / "target/xtask/debug/xtask", root / "xtask-run")
    (root / "ffi/Cargo.toml").write_text('[workspace]\n[package]\nname="sample"\nversion="0.0.0"\nedition="2024"\n')
    (root / "ffi/src/lib.rs").write_text("pub fn foo(x: u8) -> u8 { x }")
    export(root, "base", "1")
    export(root, "pending", "1")
    export(root, "fail", "3")

    def tree(label):
        path = root / "ffi" / label
        assert (path / "api.json").is_file()
        return {p.relative_to(path): p.read_bytes() for p in path.rglob("*") if p.is_file()}

    for label in ("pending", "peer", "replacement"):
        assert tree("base") == tree(label), label
    for label in ("base", "pending", "peer", "replacement", "fail"):
        assert not Path((root / f"{label}.ctx").read_text()).parent.exists()
        if label != "fail":
            assert all(not Path(context(root, label)[key]).exists() for key in PAIR)


if Path(__file__).name == "cargo":
    cargo(Path(__file__).parent.parent, sys.argv[1:])
else:
    Path(".tmp").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=".tmp") as directory:
        run(Path(directory).resolve())
