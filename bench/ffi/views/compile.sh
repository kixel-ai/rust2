#!/usr/bin/env bash
set -euo pipefail
dir=$PWD/.tmp/views
for variant in timing allocations; do
    flags=()
    if [[ $variant == allocations ]]; then flags+=(-DALLOCATIONS); fi
    cc -Wall -Wextra -Werror -O3 "${flags[@]}" -I"$dir/out/include" -Iffi/moq/bench -I"$RUST2_VALGRIND_INCLUDE" \
        $(python3-config --includes) bench/ffi/views/main.c ffi/moq/bench/hooks.c \
        -L"$dir/build/release" -Wl,-rpath,"$dir/build/release" -lviews $(python3-config --embed --ldflags) -o "$dir/$variant"
done
