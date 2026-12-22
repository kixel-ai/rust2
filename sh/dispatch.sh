#!/usr/bin/env bash
# Run `just check`, `just test`, or `just ci` over the modules the branch changed
# since BASE: the queue's explicit argument, the fixer's QUEST_LAND_BASE, or origin/main.
# --all runs every module, and --only=MODULE,... the named ones, as sh/coverage.py runs
# one module at a time. --paths takes the changed paths on stdin, one per line, each a
# modification or, led by `A` or `D` and a tab, an addition or deletion, as sh/coverage.py
# asks of one path. --query prints the selected modules instead, interop beside ts though a run
# folds it into ts's suite.
# A step, lane, or test the host can't run, as its `needs` declares, is refused rather than run:
# the run's last lines name each with its reason, and a run whose only shortfall is refusals
# exits 3, which no failure does. `refused LANE` prints the tests LANE's recipe leaves out here,
# each with its reason after a tab.
set -euo pipefail

usage="usage: sh/dispatch.sh check|test|ci [BASE|--all|--only=MODULE,...|--paths] [--query] | refused LANE"
action=${1:-}
base=${2:-}
query=${3:-}
# BASE is optional before --query.
if [[ "$base" == --query && $# -eq 2 ]]; then
    base='' query=--query
fi
if [[ "$action" != refused && ($# -gt 3 || ! "$action" =~ ^(check|test|ci)$ || (-n "$query" && "$query" != --query)) ]] ||
    [[ "$action" == refused && ($# -ne 2 || ! "$base" =~ ^test_[a-z_]+$) ]]; then
    echo "$usage" >&2
    exit 2
fi

host=$(uname -sm)
unset userns
# Set reason in the caller so all vango tests share one probe. Only a permission
# denial prints a reason. A missing interpreter or any other probe error fails dispatch.
refusal() {
    reason=''
    if [[ "$1" == userns ]]; then
        if [[ "$host" == Linux* ]]; then
            if [[ -z "${userns+set}" ]]; then
                userns=$(python3 -I "${BASH_SOURCE[0]%/*}/userns.py")
            fi
            reason=$userns
        fi
    elif [[ "$1" == host=* ]]; then
        [[ "$host" == "${1#host=}" ]] || reason="runs only on ${1#host=}, not $host"
    elif [[ "$1" == env=* ]]; then
        local name=${1#env=}
        [[ -n "${!name:-}" ]] || reason="needs \$$name, which is not set"
    elif ! command -v "$1" >/dev/null; then
        reason="needs $1, which is not on PATH"
    fi
}

# Read from this script's `needs` lines, before anything Bash 3.2 lacks: macOS's /bin/bash runs
# `just ffi test` where no Nix shell supplies a newer one.
if [[ "$action" == refused ]]; then
    while read -r line; do
        eval "set -- ${line#needs }"
        [[ "$1" == "$base:"* ]] || continue
        refusal "$2"
        [[ -z "$reason" ]] || printf '%s\t%s\n' "${1#"$base:"}" "$reason"
    done < <(grep '^needs ' "${BASH_SOURCE[0]}")
    exit
fi

cd "$(git rev-parse --show-toplevel)"
windows=''
case "$host" in
    MINGW* | MSYS* | CYGWIN*) windows=1 ;;
esac
# Python for Windows installs `python`; its `python3` is usually the Store's install stub.
python=python3
[[ -z "$windows" ]] || python=python

# The stable workspace's own files at the root, its manifest, lockfile, and nextest's config,
# which every module on it reads. The root's toolchain is no module's alone: the dev shell's
# stable rustc, which the drivers' tests build glue with too.
stable='Cargo\.(toml|lock)$|\.config/nextest\.toml$'
# The nightly workspace's own files, which every module on it reads, and the stable workspace's
# manifest, which cargo reads to place the stable crates the drivers build by path.
nightly='Cargo\.toml$|nightly/(Cargo\.(toml|lock)|rust-toolchain\.toml|\.config/nextest\.toml)$'
# Every C ABI backend builds rust2-c over rust2-ir, embedding the std ABI and package versions.
c_abi='ffi/(c/|ir/|std/(lib\.rs|Cargo\.toml)$|release/std\.json$|\.?(clippy|rustfmt)\.toml$)'
# The impact map: a module runs when a changed path matches its pattern. An
# empty pattern runs on every diff.
declare -A scope=(
    [lint]=''
    # quest check reads the quest skills' stubs, the docs, and every path a quest links to,
    # which any diff can move, in about a second.
    [quest]=''
    # dispatch's tests copy each workspace's manifest.
    [sh]='^(sh/((dispatch|coverage|promotion)\.test|promotion|userns)\.py|bench/build/vango-parity(\.test)?\.py|(nightly/)?Cargo\.toml)$'
    # The binding release builder's inputs, rust2-pack's checks of what release holds, and
    # rust2-std, with the licenses it ships, the std packages' files beside it (`c/runtime/std.h`,
    # `std.hpp`, `py/runtime/std.py`, `kt/runtime/types.kt` and the rest of `rust2.std`, the
    # C++, Swift and Go runtimes, `go/std/`), whose versions it checks, and the configs cargo, clippy, rustfmt, and git look for in rust2-std's directories
    # above it.
    # Its tests check std.yml, which publishes the std packages, and bindings.yml's builds.
    [package]="^(ffi/(HEAD$|release/|pack/|std/|runtime/go/std|js/runtime/std\.(ts|json)$|(c|cpp|swift|go)/runtime/|kt/runtime/(handle|refs|std|types)\.kt$|py/runtime/std\.py$|(\.cargo|\.?(clippy|rustfmt)\.toml|\.git(ignore)?|\.ignore|\.jj)(/|$))|LICENSE-|\.github/workflows/(std|bindings)\.yml$|$stable)"
    # rust2-release, the workspace release planner, on the stable workspace. Its recipes, as
    # vango's and the driver's, are xtask's, which the root justfile builds before each runs, so
    # an edit anywhere in xtask or its rust2-step and vango-graph dependencies selects each.
    [release]="^(release/|xtask/|step/|vango/crates/vango-graph/|$stable)"
    # The build cache and daemon, on the stable workspace.
    [vango]="^(nightly/Cargo\.lock$|sh/userns\.py$|vango/|xtask/|step/|$stable)"
    # rust2-ir, the API the generators share, and rust2-step, the drivers' tests' steps, on the
    # stable workspace, which the drivers build by path besides.
    [ir]="^(ffi/(ir/|\.?(clippy|rustfmt)\.toml$)|$stable)"
    [c]="^($c_abi|$stable)"
    [cpp]="^(ffi/cpp/|$c_abi|$stable)"
    [swift]="^(ffi/swift/|$c_abi|$stable)"
    [go]="^(ffi/go/|$c_abi|$stable)"
    [kt]="^(ffi/(kt/|(hash_keys(_test)?|path_components)\.rs$)|$c_abi|$stable)"
    [py]="^(ffi/(py/|(hash_keys(_test)?|path_components)\.rs$)|$c_abi|$stable)"
    # Web and Node share the TypeScript surface and package licenses via rust2-js.
    [js]="^(ffi/js/|LICENSE-|$c_abi|$stable)"
    [wasm]="^(ffi/(wasm|js)/|LICENSE-|$c_abi|$stable)"
    [node]="^(ffi/((node|js)/|std/relay\.rs$)|LICENSE-|$c_abi|$stable)"
    [cancel]="^(cancel/|$stable)"
    [step]="^(step/|$stable)"
    [web]="^(web/(host|codecs|message|streams|transport)/|$stable)"
    # Cargo probes the invocation directory's manifest even with --manifest-path.
    [xtask]='^(bench/ffi/compile\.sh$|xtask/|step/|vango/crates/vango-graph/|Cargo\.toml$)'
    # The driver, ffi, interop, and ts build on the nightly workspace, and the others on the driver's
    # front end. All four build xtask in its own workspace.
    # The VM compares codec with libtest, loading the ts fixture workspace. Cargo probes
    # its ancestors and temporary target directories. The overlay test reads Vango's adapter.
    [driver]="^(nightly/ts/(\.cargo(/|$)|fixtures/(\.cargo(/|$)|codec/|Cargo\.lock$|lang/[^/]+$|rustc$|target[^/]*(/|$)))|cancel/|ffi/ir/|nightly/(driver|extract)/|vango/crates/vango/src/harness/adapter\.rs$|xtask/|step/|vango/crates/vango-graph/|$nightly)"
    # The stable fixtures exercise the full export, including the nightly helper.
    [ffi]="^(xtask/|vango/crates/vango-graph/|moq\.toml$|LICENSE-|ffi/|web/(host|codecs|message|streams|transport)/|nightly/(driver|extract)/|step/|$stable|$nightly)"
    # ts's tests take their steps from rust2-step, as ffi's do. The one that builds rust2-ffi is
    # interop's, so an ffi edit leaves the rest of ts's suite out.
    [ts]="^(moq\.toml$|Cargo\.lock$|xtask/|vango/crates/vango-graph/|nightly/(ts|driver)/|step/|$nightly)"
    [interop]="^(moq\.toml$|xtask/|vango/crates/vango-graph/|LICENSE-|ffi/((c|cli|cpp|go|ir|js|kt|node|py|std|swift|wasm)/|release/std\.json$|(hash_keys(_test)?|path_components)\.rs$|(\.cargo|\.?(clippy|rustfmt)\.toml|\.git(ignore)?|\.ignore|\.jj)(/|$))|nightly/(ts|driver|extract)/|step/|$stable|$nightly)"
)
# Cheapest first, so within one run a lint fails before the builds start.
modules=(lint quest sh package release vango ir c cpp swift go kt py js wasm node cancel step web xtask driver ffi interop ts)
# Each workspace's modules, which a load of the workspace, to build any one member, reaches.
stable_modules=' package release vango ir c cpp swift go kt py js wasm node cancel step web ffi interop '
# Vango's repository_workspaces_match_cargo compares metadata for both workspaces.
nightly_modules=' vango driver ffi interop ts '

# Paths that only the modules every diff runs read, lint and quest, as sh/coverage.py
# checks, but for one a module's pattern claims too: among them the quests, the website, and
# prose no build or test reads. A crate's README is not, since cargo looks for one, and neither are .gitignore
# and .gitattributes, which git reads. The Windows tool pins are among them: only the lint reads
# them where Nix is. So is .github, which actionlint checks, but for the workflows package claims.
lints='^(quest/|site/|nix/windows-overrides\.toml$|mise\.windows\.(toml|lock)$|\.miserc\.toml$|\.mise/|bench/(build|ffi|generation|lint)/|\.agents/|\.claude/|\.codex/|\.github/|[^/]+\.md$|\.(editorconfig|taplo\.toml)$)'
# The pattern of every path some module claims.
claimed=''
for module in "${modules[@]}"; do
    [[ -z "${scope[$module]}" ]] || claimed+="${claimed:+|}${scope[$module]}"
done

# Whether any line of TEXT matches the extended regex PATTERN: `grep -qE` without a process,
# which costs Windows tens of milliseconds each.
matches() {
    local line
    while IFS= read -r line; do [[ "$line" =~ $1 ]] && return 0; done <<<"$2"
    return 1
}

selected=()
if [[ "$base" == --all ]]; then
    selected=("${modules[@]}")
elif [[ "$base" == --only=* ]]; then
    only=${base#--only=}
    if [[ ! "$only" =~ ^[a-z]+(,[a-z]+)*$ ]]; then
        echo "error: --only takes a comma-separated list of: ${modules[*]}" >&2
        exit 2
    fi
    for module in ${only//,/ }; do
        if [[ -z "${scope[$module]+set}" ]]; then
            echo "error: no module named '$module'; the modules are ${modules[*]}" >&2
            exit 2
        fi
    done
    # The map's order, so a lint in the list still runs before its builds.
    for module in "${modules[@]}"; do
        [[ ",$only," != *",$module,"* ]] || selected+=("$module")
    done
else
    if [[ "$base" == --paths ]]; then
        diff=$(grep . | sed -E '/^[ADM]\t/!s/^/M\t/' || true)
    else
        base=${base:-${QUEST_LAND_BASE:-origin/main}}
        merge_base=$(git merge-base "$base" HEAD) || {
            echo "error: cannot resolve a merge base with $base; pass BASE, or run \`just gate\`" >&2
            exit 1
        }
        echo "$action: changes since $base" >&2
        # Untracked files count, so a new file selects its module, and a rename
        # lists both sides, since a reader of the old path is affected too.
        diff=$({
            git diff --name-status --no-renames "$merge_base"
            git ls-files --others --exclude-standard | sed 's/^/A\t/'
        })
    fi
    # Each changed path, and those added or removed, whose existence alone a module may read.
    changed=$(cut -f2- <<<"$diff" | sort -u)
    added=$(grep -E '^[AD]'$'\t' <<<"$diff" | cut -f2- | sort -u || true)
    # Every changed path, lint-only ones included, which scope lint steps; unset under --all and
    # --only, which run every step.
    touched=$changed
    # What only the modules every diff runs read selects no other, unless a module claims it.
    unlinted() {
        grep -vE "$lints" <<<"$1" || true
        grep -E "$lints" <<<"$1" | grep -E "$claimed" || true
    }
    changed=$(unlinted "$changed" | sort -u)
    added=$(unlinted "$added" | sort -u)

    # A path no module claims is a shared input, such as the flake, a
    # toolchain, the root justfile, or this map, so it selects every
    # module. A new project selects everything until it is mapped.
    shared=$(grep -vE "$claimed" <<<"$changed" | grep . || true)
    if [[ -n "$shared" ]]; then
        echo "$action: running everything for $(paste -sd ' ' <<<"$shared")" >&2
        selected=("${modules[@]}")
    else
        # Cargo loads every member of a workspace to build any one: it reads each member's
        # manifest and looks for its targets and README, so a manifest's diff, or one of those
        # files added or removed, reaches every module on it. The nightly workspace loads the
        # stable crates it depends on by path the same way, including rust2-ir.
        # Members include path dependencies cargo adds unlisted, except those in a standalone workspace whose own
        # manifest has `[workspace]`, such as a fixture with its own lockfile. The main.rs at a
        # standalone workspace's root is the exception, since one under a member's tests/,
        # examples/, benches/, or src/bin/ is that member's target.
        standalone=$(git ls-files --cached --others --exclude-standard -- '*/Cargo.toml' | grep -vx 'nightly/Cargo\.toml' | while read -r manifest; do
            [[ ! -f "$manifest" ]] || ! grep -q '^\[workspace\]' "$manifest" || dirname "$manifest"
        done | sed 's/\./\\./g' | paste -sd '|' || true)
        # The changes to what a load of the workspace whose crates are under DIRS reads.
        loads() {
            {
                grep -E "^$1/(.+/)?Cargo\.toml\$" <<<"$changed"
                grep -E "^$1/(.+/)?(build\.rs|README(\.md|\.txt)?|src/(lib|main)\.rs|(src/bin|tests|examples|benches)(/[^/]+(/main\.rs)?)?)\$" <<<"$added"
            } | while IFS= read -r path; do
                [[ -n "$standalone" && "$path" =~ ^($standalone)/ && ! "$path" =~ ^($standalone)/main\.rs$ ]] ||
                    echo "$path"
            done | grep . || true
        }
        stable_loads=$(loads '(cancel|nightly/driver/launch|ffi/(c|cli|cpp|go|ir|js|kt|node|pack|py|std|swift|tests|wasm)|release|step|vango|web)')
        nightly_loads=$(loads '(nightly|ffi/ir|step)')
        fixture_loads=$(
            standalone=$(tr '|' '\n' <<<"$standalone" | grep -vx 'nightly/ts/fixtures' | paste -sd '|' || true)
            loads 'nightly/ts/fixtures' || true
        )
        # ffi, interop, and ts build the driver front end without the standalone tools beside it.
        front=$(grep -vE '^nightly/driver/(cancel|lite|vango|vm)/' <<<"$changed" || true)
        # The flate build lists ffi/ but never reads the contents of unrelated files there.
        ffi_entries=$(grep -E '^ffi/[^/]+$' <<<"$added" || true)
        for module in "${modules[@]}"; do
            pattern=${scope[$module]}
            ours=$changed
            if [[ "$module" == ffi || "$module" == interop || "$module" == ts ]]; then
                ours=$front
            fi
            if [[ -z "$pattern" ]] || matches "$pattern" "$ours" ||
                [[ "$module" == interop && -n "$ffi_entries" ]] ||
                [[ "$module" == driver && -n "$fixture_loads" ]] ||
                [[ "$stable_modules" == *" $module "* && -n "$stable_loads" ]] ||
                [[ "$nightly_modules" == *" $module "* && -n "$nightly_loads" ]]; then
                selected+=("$module")
            fi
        done
    fi
fi

if [[ -n "$query" ]]; then
    printf '%s\n' "${selected[@]}"
    exit
fi

# interop's test is one of ts's own, so ts runs it within its suite whenever both are selected,
# rather than in a second build after it.
ts_flate=''
if [[ " ${selected[*]} " == *" interop "* && " ${selected[*]} " == *" ts "* ]]; then
    ts_flate=1
    kept=()
    for module in "${selected[@]}"; do [[ "$module" == interop ]] || kept+=("$module"); done
    selected=("${kept[@]}")
fi

# What a step, lane, or test needs that a host may lack, declared beside it as `needs ITEM NEED
# [PATHS]`. ITEM is a lane (test_<module>[_<lane>]) or a phase's function (check_<module>), or
# a step within one as FUNCTION:STEP, which the function runs only if `runs ITEM`. A lane's
# recipe asks `refused LANE` for the steps it leaves out, each a test's nextest name, which reads
# each `needs` line as text, so each stays one line of literal words. NEED is a command on PATH,
# such as nix, host=<uname -sm>, env=<NAME>, a variable naming a fetched path, or userns, a Linux
# test's unprivileged user and mount namespaces. PATHS, a pattern of changed paths, runs a step only when one
# matches, and always under --all and --only.
declare -A need=() paths=() refused=()
declared=()
needs() {
    need[$1]=$2
    paths[$1]=${3:-}
    declared+=("$1")
}
# Whether ITEM's paths changed.
wanted() { [[ -z "${paths[$1]}" || -z "${touched+set}" ]] || matches "${paths[$1]}" "$touched"; }
# Whether to run ITEM here: wanted and not refused.
runs() { [[ -z "${refused[$1]+set}" ]] && wanted "$1"; }

# One function per module and phase; a module skips a phase it has none for.
# nixfmt, which flake.lock pins, checks the flake, its modules and the Nix build benchmark's expression.
needs check_lint:nixfmt nixfmt '^(flake\.(nix|lock)|nix/[^/]+\.nix|bench/build/nix\.nix)$'
# mise.windows.toml's pins against the flake's versions, only when a diff touches either side:
# it evaluates nixpkgs and asks GitHub for quest's release tag.
needs check_lint:check-mise nix '^(flake\.(nix|lock)|mise\.windows\.(toml|lock)|nix/[^/]+\.nix|nix/windows-overrides\.toml|xtask/.*)$'
check_lint() {
    local scripts=(bench/*/*.sh ffi/release/*.sh sh/*.sh vango/coverage-main.sh vango/runners/*.sh)
    actionlint
    shellcheck "${scripts[@]}"
    shfmt -d "${scripts[@]}"
    taplo format --check
    if runs check_lint:nixfmt; then nixfmt --check flake.nix nix/*.nix bench/build/nix.nix; fi
    if runs check_lint:check-mise; then just xtask mise --check; fi
    # Every workspace's manifests, against its sources and lockfile, in one pass.
    just xtask manifests
}
check_quest() { quest check; }
# rust2-std, on the stable workspace, with every feature an export's glue may build it with, and
# on a 32-bit target, whose u64 aligns to 4, so a layout or usize assumption fails here rather
# than in the nightly's 32-bit Android build. `node` builds only for 64-bit targets.
check_package() {
    cargo clippy --locked -p rust2-std --all-targets --all-features -- -D warnings
    cargo check --locked --target i686-unknown-linux-gnu -p rust2-std
    cargo fmt --check -p rust2-std
    stable_check -p rust2-pack
}
# `ci` runs `test` right after `check`, and `test` compiles each workspace with
# clippy-driver + build.warnings=deny, so `ci` skips the duplicate `cargo clippy` pass.
check_driver() { just driver "$([[ "$action" == ci ]] && echo lint || echo check)"; }
check_ffi() { just ffi "$([[ "$action" == ci ]] && echo lint || echo check)"; }
# Check the drivers' path dependencies on stable so they stay free of the compiler's internals.
stable_check() {
    if [[ "$action" != ci ]]; then cargo clippy --locked "$@" --all-targets -- -D warnings; fi
    cargo fmt --check "$@"
}
check_ir() { stable_check -p rust2-ir; }
check_c() { stable_check -p rust2-c; }
check_cpp() { stable_check -p rust2-cpp; }
check_swift() { stable_check -p rust2-swift; }
check_go() { stable_check -p rust2-go; }
check_kt() { stable_check -p rust2-kt; }
check_py() { stable_check -p rust2-py; }
check_js() { stable_check -p rust2-js; }
check_wasm() { stable_check -p rust2-wasm; }
check_node() { stable_check -p rust2-node; }
check_cancel() { stable_check -p rust2-cancel; }
check_step() { stable_check -p rust2-step; }
check_web() { stable_check -p rust2-web-codecs -p rust2-web-host -p rust2-web-message -p rust2-web-message-derive -p rust2-web-streams -p rust2-web-transport; }
check_xtask() { stable_check --manifest-path xtask/Cargo.toml; }
check_vango() { just vango "$([[ "$action" == ci ]] && echo lint || echo check)"; }
check_release() { just release "$([[ "$action" == ci ]] && echo lint || echo check)"; }
check_ts() { just ts "$([[ "$action" == ci ]] && echo lint || echo check)"; }
test_sh() {
    "$python" -I sh/dispatch.test.py
    "$python" -I sh/coverage.test.py
    "$python" -I sh/promotion.test.py
    "$python" -I bench/build/vango-parity.test.py
}
# A stable workspace's package's tests, enforcing clippy from the same compile.
stable_test() { CARGO_BUILD_WARNINGS=deny RUSTC_WORKSPACE_WRAPPER="$(command -v clippy-driver)" cargo nextest run --locked "$@"; }
test_ir() { stable_test -p rust2-ir; }
test_c() { stable_test -p rust2-c; }
test_cpp() { stable_test -p rust2-cpp; }
test_swift() { stable_test -p rust2-swift; }
test_go() { stable_test -p rust2-go; }
test_kt() { stable_test -p rust2-kt; }
test_py() { stable_test -p rust2-py; }
test_js() { stable_test -p rust2-js; }
test_wasm() { stable_test -p rust2-wasm; }
test_node() { stable_test -p rust2-node; }
test_cancel() { stable_test -p rust2-cancel; }
test_step() { stable_test -p rust2-step; }
test_web() { stable_test -p rust2-web-codecs -p rust2-web-host -p rust2-web-message -p rust2-web-message-derive -p rust2-web-streams -p rust2-web-transport; }
test_xtask() { stable_test --manifest-path xtask/Cargo.toml; }
test_package() {
    # Exercise the Node relay under its feature, including the host shutdown race.
    cargo nextest run --locked -p rust2-std --all-features
    stable_test -p rust2-pack -E 'not binary(semver)'
    "$python" -I ffi/release/test_package.py
    "$python" -I ffi/release/test_site.py
    "$python" -I ffi/release/test_std.py
}
# rust2-pack's API checks with the real cargo-semver-checks, a lane of their own, since rustdoc's
# builds for every target outlast the rest.
test_package_semver() { stable_test -p rust2-pack -E 'binary(semver)'; }
# The versions release holds are frozen: a change to rust2-std or a std package under one
# needs a new version, rust2-std's abi.txt a new ABI within one's ABI number, and a newer
# rust2-std patch on that number a Rust API that keeps release's. Read from git, never a
# registry, so no publish races the check.
release=origin/release
test_package_std() {
    # Built as stable_test builds it, so the lanes share one build.
    local pack=(env CARGO_BUILD_WARNINGS=deny RUSTC_WORKSPACE_WRAPPER="$(command -v clippy-driver)" cargo run --locked -q -p rust2-pack -- std)
    "${pack[@]}" crate --release "$release"
    "${pack[@]}" web --release "$release"
    "$python" -I ffi/release/package.py std --check --release "$release"
}
# vango's canonical mounts and test sandbox enter an unprivileged user namespace.
needs test_vango:trace::test::mounted_reads_and_directory_descriptors_name_the_host userns
needs test_vango:daemon::test::a_store_opens_in_the_test_namespace userns
needs test_vango:compile::test::artifact_notices_translate_before_eof_even_across_reads userns
needs test_vango:incremental_seeds_survive_edits_and_keep_runtime_paths userns
needs test_vango:runner_traces_child_fixtures_and_enumerated_environment userns
needs test_vango:runner_tracks_tls_bundles_without_exposing_siblings userns
needs test_vango:runner_replays_a_linked_fixture_only_at_its_real_path userns
needs test_vango:runner_pins_clock_and_randomness_and_refuses_sleep userns
needs test_vango:runner_reuses_only_the_unaffected_sibling_after_a_splice userns
needs test_vango:runner_verdict_tracks_native_link_inputs userns
needs test_vango:runner_verdict_tracks_transitive_native_inputs userns
needs test_vango:runner_lists_large_benchmark_partition userns
needs test_vango:runner_filtered_discovery userns
needs test_vango:runner_selects_before_custom_harness_and_retries_whole_cases userns
needs test_vango:runner_bench_marks_ordinary_cases_ignored userns
needs test_vango:runner_selected_listing_and_native_failure_keep_libtest_output userns
needs test_vango:bootstrap_switches_warm_libtest_and_matches_cargo userns
needs test_vango:bootstrap_controls_cfg_and_abort_tests userns
needs test_vango:affected_unified_tests userns
needs test_vango:affected_scope_and_relinks userns
needs test_vango:affected_after_main_advances userns
needs test_vango:affected_reindex userns
needs test_vango:affected_selection_modes userns
needs test_vango:affected_finalizers userns
needs test_vango:packages_see_the_toolchain_cargo userns
test_vango() { just vango test; }
test_release() { just release test; }
test_driver() { just driver test; }
# Windows has no pinned Swift: swift.org ships its toolchain only as an installer, which mise's
# swift backend can't unpack there (`todo!("install from exe")`), and these need swiftc.
needs test_ffi:api_swift swiftc
needs test_ffi:api_swift_protocol swiftc
needs test_ffi:std_swift_unsafe_bridge swiftc
needs test_ffi:swift_crashes swiftc
needs test_ffi:two_exports_share_std_swift swiftc
needs test_ffi:shapes::gate::swift swiftc
needs test_ffi:corpus::runtime_names_swift swiftc
# The android.jar the Kotlin binding compiles against, which mise.windows.toml lacks.
needs test_ffi:api_kotlin_android_classes env=ANDROID_JAR
# moq's export at the pin, cut down to C, and every binding's rendered API, which the
# surface files lock as x86_64 Linux's, exported for it by name off it, in one invocation, so
# the export both read runs once. Then the tests, whose exporters it built: both select each with
# --package, so Cargo resolves the same features and neither relinks the other's binary.
# In turn, not as lanes: nextest reserves all the memory mbx has while its tests build, so an
# export waiting for some would hold the Cargo lock a test waits on. Both run, whichever fails.
test_ffi() {
    local status=0
    just ffi moq-c --check-surface || status=$?
    just ffi test || return
    return "$status"
}
# ts's one test that builds rust2-ffi, which interop runs alone, building only its test binary and,
# through ts's recipe, only its native fixture. ts's suite leaves it out unless interop is selected
# too, so `--only=ts` skips it: run `--only=interop,ts` for all of ts.
flate="binary(fixtures) & test(=flate)"
test_interop() { just ts test --test fixtures -- --exact flate; }
# moq-net's translation at the pin, its first consumer, before the slower test build.
test_ts() {
    just ts moq
    if [[ -n "$ts_flate" ]]; then just ts test; else RUST2_TS_SKIP_FLATE=1 just ts test -E "not ($flate)"; fi
}

# Windows has no Nix: its tools, and the inputs the dev shells pass outside PATH, are
# mise.windows.toml's pins, whose [env] marks them.
if [[ -n "$windows" && "${RUST2_TOOLS:-}" != mise ]]; then
    echo "error: on Windows, run within mise.windows.toml's pins: mise exec -- quest gate just ci" >&2
    exit 1
fi

# Run each function at once, each line it prints led by its name, and return the first
# failure once all have ended: a module's lanes read nothing another writes, so the slowest
# lane, not their sum, is the wait for its verdict. A failed lane does not end the others,
# since a test's program may run in a process group of its own, such as the JVM the
# protocol fixture's deadline ends, which no signal to the lane would reach. Modules still
# run one after another, since one module's lanes already fill a 4-core runner.
declare -A running=()
# Job control gives each lane its own process group, which a Ctrl-C to this script's group
# would miss, so leaving early ends whatever still runs.
end_lanes() {
    local pid
    for pid in "${!running[@]}"; do kill -TERM -- "-$pid" 2>/dev/null || true; done
    wait || true
    running=()
}
# Ends whatever still runs and names each refusal last, after a failure too, so no refusal hides
# behind one. A run that refused something but failed nothing exits 3, which no failure may: a
# step or lane's own 3 becomes 1.
current=''
finish() {
    local status=$? item fn
    end_lanes
    if ((status)) && [[ -n "$current" ]]; then
        echo "==> $current failed with $status" >&2
    fi
    for item in "${declared[@]}"; do
        [[ -n "${refused[$item]+set}" ]] || continue
        fn=${item%%:*}
        echo "==> refused ${fn%%_*} ${fn#*_}${item#"$fn"}: ${refused[$item]}" >&2
    done
    if ((status == 3)); then
        status=1
    elif ((status == 0 && ${#refused[@]})); then
        echo "==> everything else passed; record the refused items in the PR's ## Validation" >&2
        status=3
    fi
    exit "$status"
}
trap finish EXIT
trap 'end_lanes; exit 130' INT TERM
lanes() {
    local lane pid status failed=0
    set -m
    for lane in "$@"; do
        # No lane reads the terminal, which would stop a background group that did.
        ("$lane" </dev/null 2>&1 | sed -u "s/^/[${lane#test_}] /") &
        running[$!]=$lane
    done
    set +m
    while ((${#running[@]})); do
        status=0
        wait -n -p pid "${!running[@]}" || status=$?
        lane=${running[$pid]}
        unset "running[$pid]"
        if ((status)); then
            echo "==> test ${lane#test_} failed with $status${running[*]:+; waiting for ${running[*]#test_}}" >&2
            ((failed)) || failed=$status
        fi
    done
    return "$failed"
}

# Every refusal among the selected modules' phases, before anything runs.
case "$action" in
    check | test) phases=("$action") ;;
    ci) phases=(check test) ;;
esac
for item in "${declared[@]}"; do
    fn=${item%%:*}
    phase=${fn%%_*}
    [[ " ${phases[*]} " == *" $phase "* ]] || continue
    for module in "${selected[@]}"; do
        if [[ "$fn" == "${phase}_$module" || "$fn" == "${phase}_${module}_"* ]] && wanted "$item"; then
            refusal "${need[$item]}"
            [[ -z "$reason" ]] || refused[$item]=$reason
        fi
    done
done

# Every check runs before any test, so within one run a lint fails before the test builds.
for phase in "${phases[@]}"; do
    case "$phase" in
        check)
            for module in "${selected[@]}"; do
                declare -F "check_$module" >/dev/null || continue
                [[ -z "${refused[check_$module]+set}" ]] || continue
                echo "==> check $module" >&2
                current="check $module"
                "check_$module"
                current=''
            done
            ;;
        test)
            # The freeze's lanes compare with release, which a checkout may hold stale or lack;
            # fetched once here, as concurrent fetches would contend for git's locks. A fetch
            # that fails (offline) leaves a held ref to check against, with a warning.
            if [[ " ${selected[*]} " =~ " "package" " ]] &&
                ! GIT_TERMINAL_PROMPT=0 git fetch --quiet --no-tags --no-prune --no-write-fetch-head origin \
                    "+refs/heads/release:refs/remotes/$release"; then
                if ! git rev-parse --verify --quiet "$release^{commit}" >/dev/null; then
                    echo "==> $release is neither fetched nor held: the freeze needs it" >&2
                    exit 1
                fi
                echo "==> warning: fetching $release failed, so the freeze checks run against a possibly stale ref" >&2
            fi
            # A module's lanes are test_<module> and each test_<module>_<lane>.
            functions=$(declare -F)
            for module in "${selected[@]}"; do
                tests=()
                while read -r _ _ lane; do
                    if [[ "$lane" == "test_$module" || "$lane" == "test_${module}_"* ]] &&
                        [[ -z "${refused[$lane]+set}" ]]; then
                        tests+=("$lane")
                    fi
                done <<<"$functions"
                ((${#tests[@]})) || continue
                echo "==> test ${tests[*]#test_}" >&2
                lanes "${tests[@]}"
            done
            ;;
    esac
done
