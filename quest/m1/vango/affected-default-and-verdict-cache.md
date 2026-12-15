# [M] Default vango test to affected selection and cache per-test verdicts

## Goal

Make per-test function-coverage selection the default for local `vango test` (replacing opt-in `--affected` with opt-out `--all-tests`, while keeping CI and merge-queue runs full-suite) and cache individual test-case verdicts in `vangod` keyed by each test's reached function and fixture digests, so agents automatically skip untouched tests across single edits, multi-edit sessions, and branch switches without passing flags.

Non-goals: using `sancov`-scoped selection or per-test cached verdicts in CI, pre-push `just ci`, or the merge queue (`trusted-ci` stays strictly full-target per [queue-verdict-reuse](/quest/m1/vango/queue-verdict-reuse.md)); weakening conservative fallback on non-body edits, global initializers, trait impls, macros, dependencies, or missing coverage; running a full-suite baseline coverage index pass on a local miss.

## Plan

Decided 2026-12-15 (maintainer, `/quest-plan`): ✅ make affected selection the local default for `vango test` (opt-out via `--all-tests`, disabled automatically under `CI`/`GITHUB_ACTIONS`/`just ci`) and add local/agent per-test verdict caching keyed by each test's reached function and fixture digests (rejected: keeping `--affected` opt-in; default-on affected without per-test verdict caching; dropping).

- **Default-on local affected selection (opt-out `--all-tests`):**
  - Remove opt-in `--affected` (per `AGENTS.md`'s opt-out-by-default rule) and enable coverage-based test selection automatically on local `vango test` whenever a matching pristine clean-`main` coverage index exists in `vangod`.
  - Disable affected selection and run full targets whenever `--all-tests` is passed, `CI` or `GITHUB_ACTIONS` is set, `--no-cache` or `--host` is set, or a target lacks a matching coverage index or hits a conservative-fallback edit (non-body item, `const`/`static`, trait impl, macro, dependency, unindexed symbol, or traced fixture change), printing why on stderr.
  - Ensure `just ci` passes `--all-tests` so pre-push verification always exercises full targets (replaying trusted full-target verdicts where eligible).
- **Per-test reached-function verdict caching (local/agent namespaces only):**
  - Never key a dirty test's cached verdict on the stale clean-`main` reached set alone: if edit 1 makes `fn_a` call `fn_b` and edit 2 breaks `fn_b`, clean-`main` coverage would omit `fn_b` and replay a stale pass.
  - Record the **actual reached symbols of the execution that produces each cached verdict**: for splice-eligible dirty edits, splice an instrumented (`sancov-module`) object of the dirty definition(s) into the cached clean-`main` `sancov` baseline binary so only the small selected test subset runs instrumented and captures its exact edited reached-symbol set; for uninstrumented dirty runs (where no `sancov` baseline binary or splice is available), skip writing per-test verdicts and keep affected selection plus target-level replay.
  - Key each passing per-test verdict by: test ID, digests of every function symbol reached during that execution, traced runtime fixture digests, native/dylib/env/CPU/preload/sandbox inputs, and baseline executable identity.
  - Store and replay per-test verdicts in `vangod`'s local/agent namespace only (never `trusted-ci`), so an agent iterating across multiple edits on a branch (e.g. editing `fn_a`, then editing `fn_b` while `fn_a` stays modified) or switching branches skips tests whose actually reached inputs already passed.
  - Never cache failed verdicts, unindexed/conservative-fallback targets, or tests that spawn uninstrumented subprocesses.
- **Verify:**
  - Add integration tests covering: local `vango test` selecting only affected tests with zero flags; `--all-tests` and `CI=1` running the full suite; a multi-edit sequence (`fn_a` then independent `fn_b`) replaying `fn_a`'s cached per-test verdicts while running `fn_b`'s tests; a reachability-expansion regression test (`fn_a` edited to call `fn_b`, test passes and caches, then `fn_b` is broken -> cache misses and catches the regression); branch-switch replay; and confirming local per-test verdicts never enter `trusted-ci`.
  - Measure multi-edit inner-loop `test-run` CPU and retired instructions on `moq-net` in [bench/build/README.md](/bench/build/README.md).

## Hosts

- linux - relies on Linux `sancov` unified-ELF coverage indexing and sandboxed test tracing

## Required

- [Per-test affected selection in vango test](/quest/m1/vango/affected-tests.md) - supplies the clean-`main` `sancov` per-case coverage index and conservative fallback boundary this builds on

## Related

- [Replay trusted merge-queue verdicts and pre-warm disjoint merge groups via vangod](/quest/m1/vango/queue-verdict-reuse.md) - keeps merge-queue CI strictly on full-target `trusted-ci` verdicts
- [Unify vango and vango-shim into a drop-in cargo PATH shim](/quest/m1/vango/cargo-shim.md) - delivers default-on affected tests automatically to agents running `cargo test`
