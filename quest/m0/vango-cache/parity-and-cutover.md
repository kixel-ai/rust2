# [S] Remeasure vango-cache parity against mbx and file fleet cutover issue

## Goal

Prove `vangod` + `vango-shim` beats or matches stock Cargo + mbx on [the build-speed benchmark](/bench/build/README.md#vango-shim-against-mbx) across Linux, macOS and Windows workloads (`moq` and `rust2`): cold builds, second-worktree restores, and first and repeat edits, with zero flag-allowlist bypasses, <256 MiB daemon RSS and zero broken-blob 404s. Then file the fleet-deployment tracking issue in `kixel-ai/dotfiles`, leaving `rust2`'s active `mbx` workflow glue intact until [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md) runs after fleet deployment.

Non-goals: deploying `vangod` onto fleet hosts in `kixel-ai/dotfiles`, or removing `rust2`'s `queue-build.yml` / flake `mbx` glue before fleet runners have `vangod` installed (owned by [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md)).

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ File the `kixel-ai/dotfiles` cutover issue only once `vangod` + `vango-shim` passes parity benchmarks in `rust2` (rejected: filing it before parity is measured).

Measured 2026-12-22, and lost to mbx on Linux instructions:
- **Restores:** 26× on moq-relay's `check`, 47× on its `build`, 3.4× on moq's test build and 18× on `trybuild`, because crates reading `OUT_DIR` miss with their dependents ([#2137](https://github.com/kixel-ai/rust2/issues/2137)).
- **Repeat edits:** 1.28–1.33× ([#2141](https://github.com/kixel-ai/rust2/issues/2141)).
- **Cold builds:** 1.00–1.13×. The maintainer accepted 1.05–1.06× over an uncached build on a quiet host ([cold overhead](/bench/build/README.md#cold-overhead-on-the-shim)).
- **Smaller gaps:** `aws-lc-sys`'s assembly ([#2138](https://github.com/kixel-ai/rust2/issues/2138)) and MSVC links outside a developer shell ([#2139](https://github.com/kixel-ai/rust2/issues/2139)).

First edits after a restore, RSS, blobs, `trybuild` diagnostics and the `api_*` fixtures passed.

- **Remeasure:** rerun every workload in [vango-mbx.py](/bench/build/vango-mbx.py) and replace the README section's numbers: all of them on Linux with instruction counters, and `moq-check`, `moq-build`, `moq-test`, `vango`, `std-native` and `trybuild` on macOS (`mini`) and Windows.
- **Test isolation:** before any host that runs `just ci` gets `vangod --system`, give `vango-shim`'s `missing_daemon_compiles_locally` test a system socket directory of its own: it hides only the single-user socket, so on such a host it would reach `/run/vango` and commit fixture results into the real agent namespace ([kixel-ai/rust2#1605](https://github.com/kixel-ai/rust2/pull/1605) review).
- **Fleet handoff:** once every platform passes, search open issues, then file a deployment issue in `kixel-ai/dotfiles`: deploy `vangod` on `nixos` (Tier 1 hub) and all hosts (`fedora`, `desktop`, `nixos`, `mini`, `kixtop`, `windows`), wire visibility- and trust-isolated `/run/vango/` Nix sandbox sockets, and install `vango-shim` onto agents and `public`/`private` CI slots **alongside** existing `mbx`, `mbx-cache` and `ci-slot`'s `MBX_*` exports, which stay until every repo's merge queue switches off them.
  - Link it in [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md)'s `## Waiting`, so `rust2`'s merge queue cuts over only after `vangod` is live. That quest files the later `mbx` retirement issue.

## Waiting

- kixel-ai/rust2: a fix for [#2137](https://github.com/kixel-ai/rust2/issues/2137) lands on `main`; check with `gh issue view 2137 --repo kixel-ai/rust2`
- kixel-ai/rust2: a fix for [#2141](https://github.com/kixel-ai/rust2/issues/2141) lands on `main`; check with `gh issue view 2141 --repo kixel-ai/rust2`
