"""Check that rustup and Nix agree on the stable Rust version."""

import sys
import tomllib
from pathlib import Path


def channel(path):
    with path.open("rb") as source:
        return tomllib.load(source)["toolchain"]["channel"]


def main():
    canonical = Path("rust-toolchain-stable.toml")
    stable = channel(canonical)
    mismatch = False
    for project in ("kla", "lite/collections", "release", "ffi/runtime/std"):
        pin = Path(project) / "rust-toolchain.toml"
        version = channel(pin)
        if version != stable:
            print(f"{pin}: expected {stable} from {canonical}, found {version}", file=sys.stderr)
            mismatch = True
    return int(mismatch)


if __name__ == "__main__":
    sys.exit(main())
