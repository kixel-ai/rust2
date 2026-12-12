# [S] Refuse a function bounded by a local trait with an associated type

## Goal

rust2-ffi refuses `pub fn plain<F: Make>(f: F) -> u32`, where `Make` is the crate's own
trait with an associated type, with a source span, instead of silently exporting nothing.
The same holds for `async fn made<F: Future + Make>(future: F) -> F::Value`.

## Plan

The collector records the trait's associated-type refusal
(`nightly/extract/src/collect.rs`, near `ty::AssocKind::Type`), but the function vanishes from
`api.json` with no diagnostic. A trait without an associated type is refused as a
"callback bound", as expected. Possible paths, to be checked: `choose` folds
`Decl::Refused` into `UNMET`, so `refuse` routes it into the unheld census; or `instances`
returns an empty list.

Keep the refusal's reason and the function's span when no concrete instance satisfies the
refused local bound. Keep choosing viable concrete instances, and keep the census-only
treatment of unheld foreign bounds. Cover all three outcomes in the reject fixture,
including the `made` case [#1239](https://github.com/kixel-ai/rust2/pull/1239) couldn't
hold.

## Closes

- [#1297](https://github.com/kixel-ai/rust2/issues/1297)
