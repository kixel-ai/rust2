#!/usr/bin/env bash
# Scope Git's checkout setup to this unprivileged planning or verification run.
set -eu
node web/zlib/harness/build.mjs
export ZLIB_ROOT="$PWD"
ZLIB_REV=$(git rev-parse HEAD)
export ZLIB_REV
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0="$PWD/web/zlib/release"
exec "$@"
