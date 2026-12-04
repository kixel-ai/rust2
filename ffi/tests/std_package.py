"""Check the npm tarball against the record of it that `package.py std --check` compares across versions."""

import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import sys
import tarfile


def check(tarball):
    """Check the files npm packs against `ffi/release/std`: its declarations and the other files' digests."""
    files = {}
    with tarfile.open(tarball, "r:gz") as tar:
        for member in tar.getmembers():
            if member.isfile():
                name = PurePosixPath(member.name).relative_to("package").as_posix()
                files[name] = tar.extractfile(member).read()
    root = Path(__file__).resolve().parents[1] / "release/std"
    # The compatibility check needs the declarations themselves to type-check old callers.
    declarations = files.pop("std.d.ts")
    digests = {name: hashlib.sha256(data).hexdigest() for name, data in files.items()}
    snapshots = {"web.d.ts": declarations, "web.json": (json.dumps(digests, indent=2, sort_keys=True) + "\n").encode()}
    for name, contents in snapshots.items():
        if "UPDATE_EXPECT" in os.environ:
            (root / name).write_bytes(contents)
        elif (root / name).read_bytes() != contents:
            raise SystemExit("the npm package changed: bump the web version in ffi/release/std.json and run "
                             "UPDATE_EXPECT=1 just ffi test api_web_package")


if __name__ == "__main__":
    check(sys.argv[1])
