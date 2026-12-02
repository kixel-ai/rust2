# [S] Report binding renames and exclude internal proof metadata in API changelogs

## Goal

`ffi/release/package.py`'s generated release changelog reports per-language public identifier renames from `api.json`'s `names` table and ignores internal proof/merge metadata so release notes show only real API changes.

Non-goal: redesigning the overall markdown format of `changes.md`.

## Plan

In `ffi/release/package.py:1620-1692`, `api_items(api)` immediately slices `api["api"]` and never reads top-level `names` (`BTreeMap<language, BTreeMap<key, name>>` serialized by `ffi/src/merge.rs`), so per-language renames in a breaking release are omitted. At the same time, `resolve()` (`package.py:1646`) strips only `("docs", "span", "methods")`, leaving internal proof/merge fields from `ffi/src/ir.rs` (`Traits.{leaf_eq,leaf_hash,leaf_sized}`, `Function.leaf`, `Access::Field.{read,unfrozen,copy}`, `Record.sizes`) in the diff, so internal body or std changes that flip a leaf proof produce false-positive `"Changed"` entries.

Guidance:

- Audit every internal field stripped by `ffi/src/merge.rs` (`unleaf`, `bare_function`, `bare_record`, `Access::Field` normalization) and exclude all of them from `package.py`'s changelog comparison.
- Diff `old.get("names")` vs `new.get("names")` strictly for **renames** (keys present in both `old` and `new` for a language whose public name changed, handling `error ... / as ...` and `... / omitted ...` keys cleanly as `ffi/src/lock.rs` does) so adding or removing one Rust item does not spam all 8 languages. Handle older baselines lacking `names` gracefully.
- Extend `ffi/release/test_package.py` with realistic `api.json` payloads covering per-language renames, added/removed items (no rename spam), missing `names`, and flipped internal `leaf_*`/`sizes` fields (producing `"None."`).

## Closes

- [#1187](https://github.com/kixel-ai/rust2/issues/1187)
