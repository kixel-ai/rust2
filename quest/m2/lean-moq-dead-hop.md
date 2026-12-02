# [S] Prove moq's dead-hop floor property on the generated Lean

## Goal

`just driver lean-moq` checks a Lean proof of `moq`'s dead-hop floor property on `driver/lean/compare/MoqNet.lean` (`route.relay.Here.arrive`) using `rust_spec` / `Rust.Spec`, with `-DwarningAsError=true` and pinned standard axioms, exercising `Rust.BTreeMap`, `Rust.windows`, `Rust.lazyMap`, and `Rust.lazyAny`.

Non-goal: migrating `moq`'s broader proof suite out of `moq-dev/moq` into `rust2` or bumping `driver/lean/compare/moq.sh`'s pin unnecessarily.

## Plan

`driver/lean/compare/` currently checks only one Lean proof, `Ranked.lean` (kio's `WarmSettle` over fixed arrays and bitmasks), recently upgraded to `rust_spec` / `Rust.Spec` in [#1155](https://github.com/kixel-ai/rust2/pull/1155). `MoqNet.lean` (`driver/lean/compare/moq.sh`, pinned at `512e3d95`) already translates `route.relay.floor_of`, `route.relay.pairs`, and `route.relay.Here.arrive`, which rely on `Rust.BTreeMap`, `Rust.windows`, `Rust.lazyMap`, and `Rust.lazyAny`, none of which have proof lemmas or `@[spec]` triples yet.

Guidance:

- Prove the dead-hop floor property on `MoqNet.lean`'s `route.relay.Here.arrive` at `moq.sh`'s existing pin `512e3d95` (which already checks `floored` before inspecting `self.dead`): note `pairs` uses `windows 2`, so the floor covers every adjacent hop `pair[1]` (not `path[0]`), and when `floored` holds, `Here.arrive` short-circuits before reading `self.dead`.
- Put general `Rust.BTreeMap`, `Rust.windows`, `Rust.lazyMap`, and `Rust.lazyAny` `@[spec]` triples and monotonicity lemmas in `driver/lean/lean/Rust.lean` so `rust_spec` closes the proof cleanly without hand-driving binds.
- Wire the proof file into `driver/lean/compare/moq.sh` with `-DwarningAsError=true` and `#print axioms` pinned to Lean's `propext`, `Classical.choice`, and `Quot.sound` (mirroring `Ranked.lean`).

## Closes

- [#1189](https://github.com/kixel-ai/rust2/issues/1189)
