#!/usr/bin/env bash
# Run a test binary in a booted Apple simulator, as Cargo's and Vango's runner:
#   CARGO_TARGET_AARCH64_APPLE_IOS_SIM_RUNNER=/path/to/vango/runners/simctl.sh
# SIMULATOR_UDID picks the device, the booted one by default. A simulator shares the Mac's
# filesystem, so it writes Vango's events straight to the host.
set -euo pipefail

exe=$1
shift
# simctl passes on only what carries its prefix. Bash cannot export a name with a hyphen, such as
# CARGO_BIN_EXE_my-app, so env sets them.
prefixed=()
while IFS= read -r -d '' pair; do
    name=${pair%%=*}
    case $name in
        CARGO | CARGO_* | OUT_DIR | RUST_* | TMPDIR | VANGO_*) prefixed+=("SIMCTL_CHILD_$pair") ;;
    esac
done < <(env -0)
exec env "${prefixed[@]}" xcrun simctl spawn "${SIMULATOR_UDID:-booted}" "$exe" "$@"
