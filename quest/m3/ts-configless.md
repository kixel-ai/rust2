# [XL] rust2-ts with no ts.toml

## Goal

[rust2-ts](/ts/README.md) translates a crate's whole `pub` API with no `ts.toml`: the
package is the crate it runs on, every `pub` item is a root, a `pub` type's `Display` and
`Debug` come along with it, and no item is bound to hand-written TypeScript.

## Plan

Decided with the maintainer on 2026-11-09, in the quest audit: this waits on
[the gate](/quest/m2/wasm/README.md), which decides whether translation continues.

Decided with the maintainer on 2026-11-04: every tool is configless, with opinionated
names and defaults.

- ✅ `roots`, `package`, and `printable` go: the `pub` API is the roots, and printing
  follows the impls. This waits on moq-net translating whole, which the
  [model epic](/quest/m3/ts-model/README.md) drives toward.
- ✅ Each `bind` is a gap to close, not a platform boundary: a bound item becomes a
  translation, or a mapping of that crate built into the runtime as std's are (moq's
  model binds DEFLATE, its clock, and its task sets). Rejected: keeping `bind` as the one
  config key.

Fixtures that name a few roots become crates whose `pub` API is those roots. Split
into an epic if the binds alone outgrow one PR.

The model translating is not moq-net translating whole: at `f7a0c279` the nightly census
refused 328 items of all of moq-net and 71 of kio (form_urlencoded, tokio's runtime,
zlib-rs, arrayvec), against 41 from the model's roots. No quest owns that gap; plan it
when this starts.

Decided with the maintainer on 2026-12-07 (`/quest-plan` in `rust2`): ✅ keep `--cfg rust2_ts`
slated for removal here behind the WASM gate rather than keeping it permanently as an opt-in
escape hatch (rejected: keeping `--cfg rust2_ts` permanently). `ts/src/profile.toml` still
passes `--cfg=rust2_ts` to every crate `rust2-ts` compiles and its dependencies, while only
`ts/fixtures/crates/dep` and `ts/fixtures/encoder` currently branch on it in this repository;
`moq` uses standard single-threaded `wasm32` target cfgs instead of a `rust2`-specific cfg
([the model epic](/quest/m3/ts-model/README.md)).

Decided with the maintainer on 2026-12-03 (`/quest-plan` in `rust2`): making `--config` optional for pure-Rust crates (defaulting `package`, `pub` roots, and `Display`/`Debug` when no `ts.toml` is given) moved to [m2/ts-release/cli-ergonomics](/quest/m2/ts-release/cli-ergonomics.md) as part of prebuilt `rust2-ts` ergonomics. Removing `ts.toml` completely, retiring `[bind]`, and dropping `--cfg rust2_ts` stay here behind the WASM gate.

Public API: the command line, and what a translation exports.

## Required

- [Translate moq-net's model to TypeScript](/quest/m3/ts-model/translate.md) - the model translates with no refusals
- [rust2-wasm](/quest/m2/wasm/README.md) - its gate decides whether translation continues past the model
