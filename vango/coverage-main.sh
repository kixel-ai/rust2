#!/usr/bin/env bash
# Scheduled separately from builds and tests. Use the caller's daemon and toolchain.
# Use this for linked worktree consumers. In a regular clone, .git can be a
# directory input. Index clean main in place with vango __vango_coverage instead.
set -euo pipefail
prefix=$(git rev-parse --show-prefix)
cd "$(git rev-parse --show-toplevel)"
# Cargo merges flags from every ancestor. A nested checkout would apply
# the consumer's (possibly dirty) config on top of main's config.
scratch=$(mktemp -d "${PWD%/*}/.vango-main.XXXXXXXX")
cleanup() {
    if [[ -f $scratch/main/.git ]]; then
        git worktree remove --force "$scratch/main"
    fi
    rmdir "$scratch"
}
trap cleanup EXIT
main=refs/remotes/origin/main
if ! git show-ref --verify --quiet "$main"; then
    main=refs/heads/main
fi
git worktree add --quiet --detach "$scratch/main" "$main"
(
    cd "$scratch/main/$prefix"
    unset CARGO_BUILD_TARGET_DIR
    export CARGO_TARGET_DIR="$scratch/main/target"
    vango __vango_coverage --no-fail-fast "$@"
)
