# [XS] The foreign payload's trait object names its auto traits in rustc's order

## Goal

rust2-ffi's check of a facade with a foreign future no longer panics rustc: `Collector::payload`
(`ffi/extract/src/collect.rs`) builds `Box<dyn Any + Send + Sync>` with its existential predicates
sorted as `TyCtxt::mk_poly_existential_predicates` asserts, whatever order std's build gives
`Send` and `Sync`. Binding packages' `api fixture's checks` and moq's API staging pass again.

## Plan

Since [#1239](https://github.com/kixel-ai/rust2/pull/1239) (merged 2026-12-04), `payload`
passes `[Any, Send, Sync]` in source order. rustc sorts auto traits by `stable_cmp`, their
`DefPathHash`, which std's build decides (the same class
[#1165](https://github.com/kixel-ai/rust2/pull/1165) fixed for the translator), and asserts
the order at `rustc_middle/src/ty/context.rs:2501`. The scheduled Nightly at `becbdcd4`
passed `Binding packages / api fixture's checks`, and the one at `b4b17edb`
([47359212010](https://github.com/kixel-ai/rust2/actions/runs/47359212010)) fails it with
that panic under `Collector::payload_future`. Check dispatches since then fail the same way
in every `moq stand-in / api` leg
([47453927918](https://github.com/kixel-ai/rust2/actions/runs/47453927918)), while `just ci`
on a Nix dev shell host passes, so reproduce on a hosted runner's rustup toolchain.

Fix: sort the array with `ExistentialPredicateStableCmpExt::stable_cmp` before interning, as
rustc does, and do the same anywhere else the exporter interns more than one auto trait
(`foreign_future_of` interns one). Validate with a Check dispatch of `bindings-test.yml`.
A sketch of the fix runs on `quest-verify/checkout-std-unpublished`, in
[47459698068](https://github.com/kixel-ai/rust2/actions/runs/47459698068).

## Related

- [#1222](https://github.com/kixel-ai/rust2/issues/1222) - the open nightly failure issue
