#!/usr/bin/env bash
# cargo fmt --all follows local dependencies into other workspaces.
set -euo pipefail

names=$(cargo metadata --no-deps --format-version 1 | jq -er '.packages[].name')
packages=()
while IFS= read -r name; do
    packages+=(--package "$name")
done <<<"$names"

exec cargo fmt --check "${packages[@]}"
