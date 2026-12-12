# [S] Home &mut self value methods that store a new !Send handle in their receiver

## Goal

A `&mut self` method of a record or enum whose type may hold a `!Send` handle, such as `impl MaybeBadged { pub fn fill(&mut self) { self.badge = Some(Badge::default()) } }`, gets a `_homed` twin when its receiver holds none, so Go and Node make the handle on a home rather than on the caller's or worker's thread, where it is stranded. Found in review of [#1626](https://github.com/kixel-ai/rust2/pull/1626).

## Plan

- In `Abi::homed` (`ffi/src/abi.rs`), count a value receiver taken as `&mut self` whose type is `unsent` toward `makes`, as `escapes` counts a `&mut` parameter, resolving the receiver once alongside `function.params` rather than in a separate branch. `Handed::on_home` already supports homed `&mut self` value methods, and the glue writes the receiver back in place.
- Add a fixture method like `MaybeBadged::fill` and exercise it from Go goroutines and Node's worker window (use and drop after return), plus the transcript.

## Waiting

- Maintainer: The method this quest homes cannot be exported: rust2-ffi's extractor (`unwritten_handles` in `nightly/extract/src/collect.rs`) refuses, with a source span, every `&mut self` method of a record or enum holding any handle, `Copy` or not, so `MaybeBadged::fill` fails to compile in the fixture and never reaches `Abi::homed`. What should happen to this quest?
  - Delete it (Recommended) - the case is already a compile error, so no binding strands a handle; the `Abi::homed` change would be dead code
  - Rescope to lift the refusal for values holding only `Copy` handles, then home them - a larger feature: the written-back copy holds a new handle beside the caller's, so it needs a write-back design first
