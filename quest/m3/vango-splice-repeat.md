# [S] Keep a vango splice across builds with no new edit

## Goal

A `vango build` or `vango test` after a [splice](/vango/README.md#splice-body-only-edits), with no edit since, costs what a no-op build does (0.6 to 0.9 s on moq-relay) rather than compiling the edited crate and splicing again (about 4 s there).

## Plan

Found in [kixel-ai/rust2#1753](https://github.com/kixel-ai/rust2/pull/1753): a splice leaves the edited unit's stamp at its baseline, so its dependents stay fresh against it, and every build first undoes the last build's splices so each link's output matches its own stamp. A build after a splice therefore finds the unit stale again, recompiles it, and splices the same patch back. [`bench/build/vango-splice.sh`](/bench/build/vango-splice.sh)'s moq tree measured that at about 4 s against a 0.6 s no-op.

- Record in each splice's record the edited units' source `InputSet` digests and the executable's digest after the splice.
- In `splice::restore`, keep a record whose units' current sources still match it and whose executable still has that length, modification time, and digest; undo the rest as now.
- Treat a link action whose output is a kept record's spliced executable as fresh, and report the kept unit `Spliced` without compiling it, reusing the record's patch digests for `applied_patch_digests`.
- Test that a second `vango build` after a spliced edit runs no rustc and leaves the binary's output unchanged, and that an edit after it splices against the baseline again.

## Hosts

- linux - ELF splicing
