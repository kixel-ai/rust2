#!/usr/bin/env bash
# Prove two lemmas with Verus on kio's pure machines, on the Rust itself: one SendCredit
# step keeps WithinCredit and WellFormed, and WarmSettle's options_rank_below, the
# statement Ranked.lean proves on rust2-lean's translation. verus.patch adds the specs and
# proofs, and rewrites the constructs Verus refuses, in kio's lab/pure-machine.
#
# Usage: just driver verus-kio
# Runs in kio's own `.#verus` shell at the pin, so it needs no toolchain from rust2; Linux
# only, as that shell's Verus release is.
set -euo pipefail

# kio's head whose `.#verus` shell packages the Verus release its vstd pin names. Its
# lab/pure-machine is identical to kio.sh's 073df54.
rev=8013885f8c9f53cfe010c0f50d618f530464776c

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
driver=$(cd "$here/../.." && pwd)
# The nightly workspace's target directory.
target=$(cd "$driver/.." && pwd)/target
work=$target/verus-kio
kio=$work/kio
mkdir -p "$work"
if [ "$(git -C "$kio" rev-parse HEAD 2>/dev/null)" != "$rev" ]; then
	rm -rf "$kio"
	git clone --quiet --filter=blob:none https://github.com/kixel-ai/kio "$kio"
	git -C "$kio" checkout --quiet "$rev"
fi
# Patch a clean tree, so an edit to the patch always lands and Verus always reruns.
git -C "$kio" restore --source="$rev" --staged --worktree -- lab/pure-machine
git -C "$kio" clean --quiet -fd -- lab/pure-machine
git -C "$kio" apply "$here/verus.patch"

start=$SECONDS
nix develop "git+file://$kio?rev=$rev#verus" --command \
	cargo verus verify --locked --manifest-path "$kio/lab/pure-machine/verify/Cargo.toml" --target-dir "$work/target"
echo "$(( SECONDS - start )) s: cargo verus verify" >&2
