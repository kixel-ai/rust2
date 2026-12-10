# [M] Exercise moq’s shipping facade in the binding suite

## Goal

Native and web callers, surface snapshots and package-size measurements exercise the same pinned facade moq ships.

## Plan

Replace `ffi/justfile`’s locally generated stand-in with the upstream facade when available. Exercise the existing callers and compare exported symbols and shipped bytes, including native codecs present in the selected facade. Move independent broad re-export coverage into the corpus before deleting the generator.

Decided 2026-12-04 (maintainer, /quest-run): ✅ park this quest until moq ships the curated facade, closing the empty claim PR [#1326](https://github.com/kixel-ai/rust2/pull/1326) (rejected: keeping the draft open; narrowing `just ffi standin` to a guessed surface, which would have rust2 choose moq's API).

## Closes

- [#1196](https://github.com/kixel-ai/rust2/issues/1196)

## Waiting

- moq-dev/moq: the [binding migration](https://github.com/moq-dev/moq/blob/main/quest/m3/ffi-exporter.md) exposes the curated shipping facade at a revision rust2 can pin. Verify its native and web export inputs in the upstream tree.

## Parked

- until moq-dev/moq's `main` has a curated facade crate in place of UniFFI's `rs/moq-ffi`; every part of the Goal tests against it. Resume by deleting this section.
