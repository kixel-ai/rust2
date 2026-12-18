from pathlib import Path
import runpy
import shutil

manifest = runpy.run_path("bench/ffi/release_lto.py")["facade"](Path("ffi/.work"))
shutil.copytree(manifest.parent, "ffi/.work/moq-ffi", dirs_exist_ok=True)
