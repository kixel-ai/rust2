# [S] Let mbx serve dependencies for cold rust2-lean and rust2-ts runs

## Goal

`rust2-lean` and `rust2-ts` use `Wrap::Workspace` so `mbx` serves dependency compilations from cache on an empty target directory in CI and fresh agent worktrees, instead of rebuilding every dependency cold on every run.

Non-goal: working around mbx 1.31's `/nix/store` caching limit, which [mbx-nix-store](/quest/m1/mbx-nix-store.md) tracks.

## Plan

`ts/src/cli.rs` and `driver/lean/src/cli.rs` currently pass `wrap: Wrap::All` to `rust2_driver::cargo::Check`, forcing Cargo to invoke the translator binary as `RUSTC_WRAPPER` for every dependency and bypassing `mbx`'s cache. Cold translator runs therefore pay 13 to 26 s on every fresh worktree and CI run (`bench/generation/README.md`), whereas `driver/src/cargo.rs` already implements `Wrap::Workspace`, which `rust2-ffi` uses to get 332 `mbx` cache hits.

Technical constraints to handle:

- `driver/src/rustc.rs` (`wrapped()`) checks that `args[1]`'s stem is `"rustc"`, which fails under `Wrap::Workspace` where `RUSTC` is `dir/./<exe>`. Adopt `ffi/src/driver.rs`'s canonicalized `current_exe()` check cleanly in `rust2-driver`.
- `ts/src/browser.rs` (`browser::root()`) creates a synthetic root package where the target crate (`moq-net`) becomes a **path dependency** rather than a workspace member. Cargo does not pass path dependencies through `RUSTC_WORKSPACE_WRAPPER`, so ensure the target crate still runs the translation callback (for example, by placing it in the synthetic workspace's `members` or handling its invocation explicitly) while external dependencies flow through `mbx`.
- Measure cold-target cache hits and wall/CPU time for both `rust2-lean` (host target, gets full dependency hits immediately on mbx 1.31) and `rust2-ts` (host build scripts/proc macros hit immediately on mbx 1.31; `wasm32` crate hits land automatically once hosts upgrade to mbx 1.32 under [mbx-nix-store](/quest/m1/mbx-nix-store.md)).

## Closes

- [#1213](https://github.com/kixel-ai/rust2/issues/1213)

## Related

- [Ask mbx to key rustc's paths under /nix/store](/quest/m1/mbx-nix-store.md) - unblocks `mbx` cache hits on `rust2-ts`'s `wasm32` crates under `RUST2_TS_SYSROOT`
- [Shorten the edit to usable generated output](/quest/m2/generation-time.md) - tracks warm-edit latency for the same drivers
