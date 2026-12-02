# [M] Exercise moq’s shipping facade in the binding suite

## Goal

Native and web callers, surface snapshots and package-size measurements exercise the same pinned facade moq ships.

## Plan

Replace `ffi/justfile`’s locally generated stand-in with the upstream facade when available. Exercise the existing callers and compare exported symbols and shipped bytes, including native codecs present in the selected facade. Move independent broad re-export coverage into the corpus before deleting the generator.

## Closes

- [#1196](https://github.com/kixel-ai/rust2/issues/1196)

## Waiting

- moq-dev/moq: the [binding migration](https://github.com/moq-dev/moq/blob/main/quest/m3/ffi-exporter.md) exposes the curated shipping facade at a revision rust2 can pin. Verify its native and web export inputs in the upstream tree.
