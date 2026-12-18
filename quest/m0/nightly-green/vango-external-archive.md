# [M] Make Vango's warm native archive checks reliable under tracing

## Goal

After a native archive edit, the bundled leaf rlib changes, the unbundled leaf stays byte-identical and both the app and its test observe the new value. The ordinary suite and the full Vango dispatch trace finish within their existing deadlines.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Establish which artifacts were compared before changing build behavior. Diagnose trace cost separately from the byte mismatch.

Reproduce [the scheduled failure](https://github.com/kixel-ai/rust2/actions/runs/49857539697/job/153633212969) in `native_link::external_archive` from [the native invalidation tests](https://github.com/kixel-ai/rust2/pull/1852). In `vango/crates/vango/tests/build.rs` this case uses a path dependency, so prelink is off. The output helper takes the first matching filename. Record every candidate and the files actually consumed by each link, action explanations and archive member fingerprints before the edit, in the empty profile with a warm daemon, after restoring the old profile with `--no-cache`, and on a clean rebuild.

If the fixture compared unrelated outputs, select the artifacts of the actual actions unambiguously. Otherwise fix the first action producing or reusing incorrect bytes. Retain the metadata, middle-crate, cache-hit, fresh-build and executable assertions. Time the phases with and without strace and remove demonstrated redundant work. Verify `just vango test` and `nix develop --command nix shell .#strace --command python3 -I sh/coverage.py vango` with user namespaces enabled.

## Hosts

- linux - dispatch tracing and user namespaces
- nix - the workflow's patched strace

## Closes

- [#1980](https://github.com/kixel-ai/rust2/issues/1980)

## Related

- [Unbundled native state](/quest/m0/vango-unbundled-prelink.md) - covers prelinked registry dependencies
