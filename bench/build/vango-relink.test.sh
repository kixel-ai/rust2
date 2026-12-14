#!/usr/bin/env bash
# Simulate an editor saving the caller's file during the first edited build.
set -euo pipefail
bench=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$bench/../../.tmp"
root=$(mktemp -d "$bench/../../.tmp/relink-test.XXXXXXXX")
trap 'rm -rf "$root"' EXIT
export caller=$root/moq main=rs/moq-relay/src/main.rs
git init -q "$caller"
mkdir -p "$caller/$(dirname "$main")"
echo '#[tokio::main]' >"$caller/$main"
git -C "$caller" add "$main"
git -C "$caller" -c user.name=test -c user.email=test@example.org commit -qm fixture
cat >"$root/vango" <<'BUILD'
#!/usr/bin/env bash
set -eu
if grep -q 'const EDIT_1:' "$main" && ! grep -q 'const EDIT_2:' "$main"; then
    echo 'concurrent save' >"$caller/$main"
    if [[ $expected != 0 ]]; then exit "$expected"; fi
fi
mkdir -p "$CARGO_TARGET_DIR/vango/debug"
ln -sf "$(type -P bash)" "$CARGO_TARGET_DIR/vango/debug/moq-relay"
BUILD
chmod +x "$root/vango"
export expected
for expected in 0 42; do
    echo '#[tokio::main]' >"$caller/$main"
    status=0
    "$bench/vango-relink.sh" "$caller" "$root/vango" test || status=$?
    [[ $status == "$expected" ]]
    [[ $(cat "$caller/$main") == 'concurrent save' ]]
done
