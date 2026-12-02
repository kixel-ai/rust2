"""Check the npm tarball against the file digests published in rust2-std."""

import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import sys
import tarfile


def check(tarball):
    """Check the files npm packs against the digests released inside the runtime crate."""
    files = {}
    with tarfile.open(tarball, "r:gz") as tar:
        for member in tar.getmembers():
            if member.isfile():
                name = PurePosixPath(member.name).relative_to("package").as_posix()
                files[name] = tar.extractfile(member).read()
    root = Path(__file__).resolve().parents[1] / "runtime/std"
    # The release guard needs the actual declarations to type-check old consumers.
    declarations = files.pop("std.d.ts")
    digests = {name: hashlib.sha256(data).hexdigest() for name, data in files.items()}
    snapshots = {"web.d.ts": declarations, "web.json": (json.dumps(digests, indent=2, sort_keys=True) + "\n").encode()}
    for name, contents in snapshots.items():
        if "UPDATE_EXPECT" in os.environ:
            (root / name).write_bytes(contents)
        elif (root / name).read_bytes() != contents:
            raise SystemExit("the npm package changed: bump rust2-std's version and run "
                             "UPDATE_EXPECT=1 just ffi test api_web_package")


if __name__ == "__main__":
    check(sys.argv[1])
