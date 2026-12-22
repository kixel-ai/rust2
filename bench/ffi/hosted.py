"""Make the generated stand-in feature-split and give it the Go check's native reference."""

from pathlib import Path
import runpy
import shutil
import subprocess

STANDIN = Path("ffi/.work/moq-ffi")
manifest = runpy.run_path("bench/ffi/release_lto.py")["facade"](Path("ffi/.work"))
shutil.copytree(manifest.parent, STANDIN, dirs_exist_ok=True)
(STANDIN / "examples").mkdir()
shutil.copy("bench/ffi/go_transcript.rs", STANDIN / "examples/transcript.rs")
# The packager runs the example with --locked, and moq's lock names moq-ffi's own release and dependencies.
subprocess.run(["cargo", "metadata", "--format-version", "1", "--manifest-path", STANDIN / "Cargo.toml"],
               check=True, stdout=subprocess.DEVNULL)
