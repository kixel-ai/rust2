#!/usr/bin/env bash
# cargo as rustup picks it, for the dev shell, which has no rustup: linked as `cargo` into a
# directory ahead on PATH, it runs the toolchain of the nearest rust-toolchain.toml above the
# working directory, nightly/'s (RUST2_TS_TOOLCHAIN) or the root's (the shell's own cargo).
# Everything it starts keeps that toolchain, as rustup's RUSTUP_TOOLCHAIN does.
set -euo pipefail

root=$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd -P)
# Its directory as PATH spells it and resolved, since a temporary directory may sit behind a link.
link=$(dirname "$0")
PATH=$(tr : '\n' <<<"$PATH" | grep -vxF -e "$link" -e "$(cd "$link" && pwd -P)" | paste -sd: -)

dir=$(pwd -P)
until [ -e "$dir/rust-toolchain.toml" ] || [ -e "$dir/rust-toolchain" ] || [ "$dir" = / ]; do
    dir=$(dirname "$dir")
done
case $dir in
    "$root/nightly")
        # mbx's Cargo shim, which chains to the next cargo on PATH, stays ahead of the nightly.
        PATH="${RUST2_CARGO_SHIM:+$RUST2_CARGO_SHIM:}${RUST2_TS_TOOLCHAIN:?run this in the dev shell}/bin:$PATH"
        ;;
    "$root") ;;
    *)
        echo "rustup-cargo.sh: $(pwd -P) is under no toolchain file of $root" >&2
        exit 1
        ;;
esac
export PATH
exec cargo "$@"
