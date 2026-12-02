"""Check the npm tarball against the file digests published in rust2-std."""

import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import sys
import tarfile


def check(tarball):
    """Check the files npm packs against the digests released inside the runtime crate."""
    digests = {}
    with tarfile.open(tarball, "r:gz") as tar:
        for member in tar.getmembers():
            if member.isfile():
                name = PurePosixPath(member.name).relative_to("package").as_posix()
                digests[name] = hashlib.sha256(tar.extractfile(member).read()).hexdigest()
    path = Path(__file__).resolve().parents[1] / "runtime/std/web.json"
    contents = json.dumps(digests, indent=2, sort_keys=True) + "\n"
    if "UPDATE_EXPECT" in os.environ:
        path.write_text(contents, encoding="utf-8", newline="\n")
    elif contents != path.read_text(encoding="utf-8"):
        raise SystemExit("the npm package changed: bump rust2-std's version and run "
                         "UPDATE_EXPECT=1 just ffi test api_web_package")


if __name__ == "__main__":
    check(sys.argv[1])
