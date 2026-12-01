# [XS] Fetch swole's source before the binding benchmark builds against it

## Goal

Nightly's "Bench the bindings" and every Valgrind run build `ffi/target/bench-rust` against
swole's harness again, so both pass.

## Plan

Failing since 2026-11-26, every run: Nightly
[job 142115467319](https://github.com/kixel-ai/rust2/actions/runs/46494457546/job/142115467319)
and Valgrind [run 46506846941](https://github.com/kixel-ai/rust2/actions/runs/46506846941)
(Valgrind's last pass, 2026-11-25, predates the culprit):

```
error: failed to load manifest for dependency `swole`
  failed to read `/nix/store/mf52rafvq5c4p9kchgg11n12xm26nfd9-source/crates/swole/Cargo.toml`
  No such file or directory (os error 2)
error: recipe `bench-build` failed with exit code 101
```

`ffi/justfile`'s `bench-build` finds swole's crate with `nix flake metadata --json
"github:kixel-ai/swole/<rev>?narHash=..." | jq .path`, which names the source's store path
without realizing it. On a developer host the path is already in the store, so it passes
there; on a fresh runner nothing else fetches it, since the bench shell takes swole's built
package, not its source. Confirm that on a fresh store (a `--store` under `.tmp/`, or a
runner) before fixing.

The recipe looks the pin up in each checkout's own `flake.lock` on purpose: `just ffi count
compare <base>` builds both revisions in one bench shell, and each must build against its
own swole pin. Keep that lookup and realize the source it names, for example with `nix flake
prefetch --json`, whose `storePath` exists once it returns, rather than taking the path from
the shell, which would silently build a base with the head's harness across a pin bump.
Validate with `nix develop .#bench --command just ffi count run --out .tmp/metrics.json` on
x86_64 Linux against a scratch store lacking the path, and with a `compare` across two
revisions that pin different swole revisions.

Culprit: [#1046](https://github.com/kixel-ai/rust2/pull/1046) - moved the harness to kixel-ai/swole and resolved its crate through an unrealized store path (found by check).
