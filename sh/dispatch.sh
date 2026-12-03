#!/usr/bin/env bash
# Run `just check`, `just test`, or `just ci` over the modules the branch changed
# since BASE: the queue's explicit argument, the fixer's QUEST_LAND_BASE, or origin/main.
# --all runs every module, and --only=MODULE,... the named ones, as sh/coverage.py runs
# one module at a time. --paths takes the changed paths on stdin, one per line,
# as sh/coverage.py asks of one path. --query prints the selected modules instead.
set -euo pipefail

usage="usage: sh/dispatch.sh check|test|ci [BASE|--all|--only=MODULE,...|--paths] [--query]"
action=${1:-}
base=${2:-}
query=${3:-}
# BASE is optional before --query.
if [[ "$base" == --query && $# -eq 2 ]]; then
    base='' query=--query
fi
if [[ $# -gt 3 || ! "$action" =~ ^(check|test|ci)$ || (-n "$query" && "$query" != --query) ]]; then
    echo "$usage" >&2
    exit 2
fi

cd "$(git rev-parse --show-toplevel)"

# What every `just` reads as it loads the root justfile: each module's justfile, and
# the manifest ts's reads its moq pin from.
justs='(ffi|go|ts|driver|kla)/justfile$|ts/fixtures/model/Cargo\.toml$'
# The impact map: a module runs when a changed path matches its pattern. An
# empty pattern runs on every diff.
declare -A scope=(
    [lint]=''
    # quest check reads the quest skills' stubs, the docs, and every path a quest links to,
    # which any diff can move, in about a second.
    [quest]=''
    [sh]='^sh/(dispatch|coverage)\.test\.py'
    # The release builder's inputs and rust2-std, with the licenses it ships.
    [release]='^(ffi/(release/|runtime/std/)|LICENSE-)'
    # The model checker, on the repo's stable toolchain.
    [kla]="^(kla/|$justs)"
    # The driver and ffi build on ts's toolchain, which each holds a copy of, and both of
    # the others build on the driver's front end.
    [driver]="^(driver/|ts/rust-toolchain\\.toml$|$justs)"
    # Cargo fingerprints ffi's package files on a cold build, even release inputs and prose.
    [ffi]="^(ffi/|driver/|ts/rust-toolchain\\.toml$|$justs)"
    # The parked go translator runs on its own diff only; its shared inputs
    # (the driver, ts's toolchain and codec fixture) reach it in the nightly's
    # `just gate`, whose failure issue reports a break.
    [go]='^go/'
    [ts]="^((ts|driver)/|$justs)"
    # rust2-lean's comparisons enter the Lean shell, about 3.4 GB, so only rust2-lean's
    # own diff pays for it; the driver's front end, toolchain, and flake reach it in the
    # nightly's `just gate`, as they reach go.
    [lean]='^driver/lean/'
)
# The modules only their own diff, or `just gate`, selects.
own='^(go|lean)$'
# Cheapest first, so within one run a lint fails before the builds start.
modules=(lint quest sh release kla driver ffi go ts lean)

# Paths that only the modules every diff runs read, lint and quest, as sh/coverage.py
# checks: among them the quests, and prose no build or test reads. A crate's README is
# not, since cargo looks for one, and neither are .gitignore and .gitattributes, which git reads.
lints='^(quest/|bench/(build|ffi|generation)/|\.agents/|\.claude/|\.codex/|[^/]+\.md$|\.(editorconfig|taplo\.toml)$)'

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
        changed=$(grep . | sort -u || true)
    else
        base=${base:-${QUEST_LAND_BASE:-origin/main}}
        merge_base=$(git merge-base "$base" HEAD) || {
            echo "error: cannot resolve a merge base with $base; pass BASE, or run \`just gate\`" >&2
            exit 1
        }
        echo "$action: changes since $base" >&2
        # Untracked files count, so a new file selects its module, and a rename
        # lists both sides, since a reader of the old path is affected too.
        changed=$({
            git diff --name-only --no-renames "$merge_base"
            git ls-files --others --exclude-standard
        } | sort -u)
    fi
    # What only the modules every diff runs read selects no other.
    changed=$(grep -vE "$lints" <<<"$changed" || true)

    # A path no module claims is a shared input, such as the flake, a
    # toolchain, the root justfile, .github, or this map, so it selects
    # every module but go and lean, which only their own diff selects. A new
    # project selects everything until it is mapped.
    claimed=''
    for module in "${modules[@]}"; do
        [[ -z "${scope[$module]}" ]] || claimed+="${claimed:+|}${scope[$module]}"
    done
    shared=$(grep -vE "$claimed" <<<"$changed" | grep . || true)
    if [[ -n "$shared" ]]; then
        echo "$action: running everything but go and lean for $(paste -sd ' ' <<<"$shared")" >&2
        for module in "${modules[@]}"; do
            if [[ ! "$module" =~ $own ]] || grep -qE "${scope[$module]}" <<<"$changed"; then
                selected+=("$module")
            fi
        done
    else
        # Keep Cargo's workspace member discovery inputs, including crate roots and src/bin.
        # The driver module owns formatting and compiling the member implementations.
        driver_inputs=$(awk '
            !/^driver\/(lean|pub)\/(compare|lean|src)\// ||
            /^driver\/(lean|pub)\/src\/(bin(\/|$)|(lib|main)\.rs$)/
        ' <<<"$changed")
        for module in "${modules[@]}"; do
            pattern=${scope[$module]}
            ours=$changed
            if [[ "$module" == ffi || "$module" == ts ]]; then
                ours=$driver_inputs
            fi
            if [[ -z "$pattern" ]] || grep -qE "$pattern" <<<"$ours"; then
                selected+=("$module")
            fi
        done
    fi
fi

if [[ -n "$query" ]]; then
    printf '%s\n' "${selected[@]}"
    exit
fi

# One function per module and phase; a module skips a phase it has none for.
check_lint() {
    local scripts=(bench/*/*.sh ffi/release/*.sh sh/*.sh)
    actionlint
    shellcheck "${scripts[@]}"
    shfmt -d "${scripts[@]}"
    taplo format --check
    nixfmt --check flake.nix
    # rustup reads the nightly from the nearest rust-toolchain.toml, and a Windows checkout
    # has no symlinks, so each nightly project holds a copy of ts/'s: fail on any drift.
    local copy
    for copy in driver ffi go; do
        if [[ -L "$copy/rust-toolchain.toml" ]] || ! cmp -s ts/rust-toolchain.toml "$copy/rust-toolchain.toml"; then
            echo "error: $copy/rust-toolchain.toml is not a copy of ts/rust-toolchain.toml: cp ts/rust-toolchain.toml $copy/" >&2
            return 1
        fi
    done
}
check_quest() { quest check; }
# rust2-std, its own workspace on the repo's stable toolchain, which the dev shell's PATH holds.
check_release() {
    local std=ffi/runtime/std
    cargo clippy --locked --manifest-path "$std/Cargo.toml" --all-targets --all-features -- -D warnings
    cargo fmt --check --manifest-path "$std/Cargo.toml"
    cargo shear "$std"
    cargo sort --check --no-format "$std"
}
# `ci` runs `test` right after `check`, and `test` compiles each workspace with
# clippy-driver + build.warnings=deny, so `ci` skips the duplicate `cargo clippy` pass.
check_driver() { just driver "$([[ "$action" == ci ]] && echo lint || echo check)"; }
check_ffi() { just ffi "$([[ "$action" == ci ]] && echo lint || echo check)"; }
check_kla() { just kla "$([[ "$action" == ci ]] && echo lint || echo check)"; }
check_go() { just go "$([[ "$action" == ci ]] && echo lint || echo check)"; }
check_ts() { just ts "$([[ "$action" == ci ]] && echo lint || echo check)"; }
test_sh() {
    python3 -I sh/dispatch.test.py
    python3 -I sh/coverage.test.py
}
test_release() {
    python3 -I ffi/release/test_package.py
    python3 -I ffi/release/test_std.py
}
# rust2-std's version against crates.io's and the merge base's: a change to the crate needs a new one.
test_release_std() { python3 -I ffi/release/std.py ${merge_base:+"$merge_base"}; }
test_driver() { just driver test; }
# moq's export at the pin, cut down to C, and every binding's rendered API, which the
# surface files lock on x86_64 Linux, the queue's runner. They write target/export,
# target/surface, target/moq-c-*, and .work, apart from the tests' target/tmp, so they run
# beside the tests. Both build rust2-ffi into target/debug, one unit while `cargo build
# --bin` and nextest resolve it alike, so neither relinks the binary the other runs.
test_ffi_exports() {
    python3 -I ffi/surface/test_surface.py
    if [[ "$(uname -sm)" == "Linux x86_64" ]]; then
        # One invocation, so the export both read runs once: moq-c's checkout comes first.
        just ffi::moq-c '' ffi::surface --check
    else
        echo "test: the surface files are x86_64 Linux's exports, which the queue checks" >&2
        just ffi moq-c
    fi
}
test_ffi() { just ffi test; }
test_go() { just go test; }
test_kla() { just kla test; }
# moq-net's translation at the pin, its first consumer, before the slower test build.
test_ts() {
    just ts moq
    just ts test
}

# rust2-lean's comparisons, each in the Lean shell, which the binary cache substitutes. Each
# builds rust2-lean, which cargo's lock on driver/target builds once, then works in its own
# driver/target/lean-* directory.
in_lean() { nix develop .#lean --command just driver "$@"; }
test_lean_kio() { in_lean lean-kio; }
test_lean_moq() { in_lean lean-moq; }
test_lean_fixture() { in_lean lean-fixture; }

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
trap end_lanes EXIT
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

# Every check runs before any test, so within one run a lint fails before the test builds.
case "$action" in
    check | test) phases=("$action") ;;
    ci) phases=(check test) ;;
esac
for phase in "${phases[@]}"; do
    case "$phase" in
        check)
            for module in "${selected[@]}"; do
                declare -F "check_$module" >/dev/null || continue
                echo "==> check $module" >&2
                "check_$module"
            done
            ;;
        test)
            # A module's lanes are test_<module> and each test_<module>_<lane>.
            functions=$(declare -F)
            for module in "${selected[@]}"; do
                tests=()
                while read -r _ _ lane; do
                    if [[ "$lane" == "test_$module" || "$lane" == "test_${module}_"* ]]; then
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
