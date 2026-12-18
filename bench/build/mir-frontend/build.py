"""Build the instrumented one-shot driver and worker from a disposable source copy."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

from run import BUILD, CLIENT, DRIVER, HERE, ROOT, VANGO


def insert(path, anchor, before="", after=""):
    source = path.read_text()
    if source.count(anchor) != 1:
        raise RuntimeError(f"expected one {anchor!r} in {path}")
    path.write_text(source.replace(anchor, before + anchor + after))


def instrument(vm):
    src = vm / "src"
    for name in ("measure.rs", "worker.rs"):
        shutil.copy(HERE / name, src)
    insert(vm / "Cargo.toml", "[dependencies]", after="\nrustix.workspace = true")
    insert(src / "lib.rs", "mod arena;", after="\nmod measure;\nmod worker;")
    insert(src / "lib.rs", "fn cli(args: &[String]) -> Result<ExitCode> {",
           after='\n\tif args.first().is_some_and(|s| s == "--serve") {\n\t\treturn worker::serve();\n\t}')
    insert(src / "compiler.rs", "let code = rustc_driver::catch_with_exit_code",
           before='crate::measure::mark("rustc");\n\t\t')
    insert(src / "compiler.rs", "self.evaluate(tcx);", before='crate::measure::mark("lower");\n\t\t')
    insert(src / "compiler.rs", "if let Some(cache) = &self.cache {\n\t\t\tmatch cache.encode",
           before='crate::measure::mark("lowered");\n\t\t')
    insert(src / "cache.rs", "fn key(&self, sources: &[u8; 32], bytes: &[u8]) -> Result<[u8; 32]> {",
           after='\n\t\tcrate::measure::mark("hash");')
    insert(src / "cache.rs", "Ok(*hash.update(bytes).finalize()", before='crate::measure::mark("hashed");\n\t\t')
    insert(src / "vm.rs", "self.output = output;", before='crate::measure::mark("execute");\n\t\t')
    insert(src / "vm.rs", "\n\t\tpassed\n\t}", before='\n\t\tcrate::measure::mark("executed");')


def main():
    for binary in (CLIENT, DRIVER):
        binary.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["cargo", "build", "--locked", "--release", "--target-dir", ROOT / "target", "-p", "vango"], cwd=ROOT, check=True)
    shutil.copy(ROOT / "target/release/vango", VANGO)
    nightly = ROOT / "nightly"
    path = [os.environ.get("RUST2_CARGO_SHIM"), os.environ["RUST2_TOOLCHAIN"] + "/bin", os.environ["PATH"]]
    env = dict(os.environ, PATH=os.pathsep.join(filter(None, path)))
    subprocess.run(["rustc", "--edition=2024", "-O", HERE / "client.rs", "-o", CLIENT], env=env, check=True)
    with tempfile.TemporaryDirectory(dir=BUILD) as tmp:
        work = Path(tmp)
        # Keep the nightly lock and workspace dependencies, omitting unrelated path dependencies.
        manifest = (nightly / "Cargo.toml").read_text()
        start = manifest.index("members = [")
        end = manifest.index("resolver =")
        workspace = manifest[:start] + 'members = ["driver", "driver/launch", "driver/vm"]\n' + manifest[end:]
        (work / "Cargo.toml").write_text(workspace.split("[profile.dev.package")[0])
        insert(work / "Cargo.toml", "[workspace.dependencies]",
               after='\nrustix = { version = "1.1.6", features = ["time", "stdio"] }')
        shutil.copy(nightly / "Cargo.lock", work)
        shutil.copytree(nightly / "driver", work / "driver", ignore=shutil.ignore_patterns("target"))
        instrument(work / "driver/vm")
        subprocess.run(["cargo", "build", "--release", "--target-dir", work / "target", "-p", "rust2-vm"], cwd=work, env=env, check=True)
        shutil.copy(work / "target/release/rust2-vm", DRIVER)


if __name__ == "__main__":
    main()
