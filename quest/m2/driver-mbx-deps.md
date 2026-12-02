# [S] Let mbx serve dependencies for cold rust2-lean and rust2-ts runs

## Goal

`rust2-lean` and `rust2-ts` use `Wrap::Workspace` so `mbx` serves dependency compilations from cache on an empty target directory in CI and fresh agent worktrees, instead of rebuilding every dependency cold on every run.

Non-goal: working around mbx 1.31's `/nix/store` caching limit, which [mbx-nix-store](/quest/m1/mbx-nix-store.md) tracks.

## Plan

`ts/src/cli.rs` and `driver/lean/src/cli.rs` currently pass `wrap: Wrap::All` to `rust2_driver::cargo::Check`, forcing Cargo to invoke the translator binary as `RUSTC_WRAPPER` for every dependency and bypassing `mbx`'s cache. Cold translator runs therefore pay 13 to 26 s on every fresh worktree and CI run (`bench/generation/README.md`), whereas `driver/src/cargo.rs` already implements `Wrap::Workspace`, which `rust2-ffi` uses to get 332 `mbx` cache hits.

Technical constraints to handle:

- `driver/src/rustc.rs` (`wrapped()`) currently checks only that `args[1]`'s stem is `"rustc"`, and `run()` unconditionally strips `args[1]`. Preserve all three Cargo invocation modes explicitly across `rust2-pub`, `rust2-lean`, and `rust2-ts`:
  1. Wrapping normal `rustc` (`Wrap::All`, as `rust2-pub` uses): `args[1]` is `rustc` (not this executable), so `args[1]` is stripped and the callback runs.
  2. Wrapping the translator (`Wrap::Workspace` workspace crates, `RUSTC_WORKSPACE_WRAPPER = exe` over `RUSTC = dir/./exe`): `args[1]` canonicalizes to `current_exe()`, so `args[1]` is stripped; workspace crates run the callback (or hand off to `RUSTC_WRAPPER` like `mbx` when `job` returns `Ok(None)`, mirroring `ffi/src/driver.rs:78-83`).
  3. Invoked directly as `RUSTC` (`Wrap::Workspace` dependency builds, or invoked under `mbx` with `dir/./exe` as the compiler): `args[1]` is the first compiler argument (which may be a flag or an `@path` argfile when the command line overflows), recognized via an explicit driver env marker (like `ffi/src/driver.rs`'s `config::env::RUSTC`) regardless of `args[1]`'s spelling and without stripping `args[1]`. Direct mode skips only the translation job and must still preserve target-specific setup such as `ts/src/driver.rs`'s `--sysroot` injection under `RUST2_TS_SYSROOT` and sysroot-aware `-vV` output so wasm dependencies compile against the configured MIR sysroot instead of the default sysroot.
- `ts/src/browser.rs` (`browser::root()`) creates a synthetic root package where the target crate (`moq-net`) becomes a **path dependency** rather than a workspace member. Cargo does not pass path dependencies through `RUSTC_WORKSPACE_WRAPPER`, so ensure the target crate still runs the translation callback (for example, by placing it in the synthetic workspace's `members` or handling its invocation explicitly) while external dependencies flow through `mbx`.
- Measure cold-target cache hits and wall and CPU time for both `rust2-lean` and `rust2-ts`.

`rust2-ts` sends its dependencies to mbx with the TypeScript profile intact. mbx 1.31 and 1.32 do not model `-Zub-checks=no` or `-Zmir-enable-passes=-RemoveStorageMarkers`. The bypass log from a cold TypeScript `stock` fixture confirms both reasons. Caching units built with these flags requires flag support in addition to support for `/nix/store` paths.

## Closes

- [#1213](https://github.com/kixel-ai/rust2/issues/1213)

## Related

- [Ask mbx to key rustc's paths under /nix/store](/quest/m1/mbx-nix-store.md) - unblocks `mbx` cache hits on `rust2-ts`'s `wasm32` crates under `RUST2_TS_SYSROOT`
- [Shorten the edit to usable generated output](/quest/m2/generation-time.md) - tracks warm-edit latency for the same drivers
