# [M] Verify Vango test parity and retire Swole test and nextest

## Goal

Run the full `moq` and `rust2` suites with default `vango test` on Linux and macOS and match Cargo’s test selection and outcomes. Verify real foreign runners and complete native link keys before replacing `cargo nextest` and retiring [Swole test](https://github.com/kixel-ai/swole/issues/294).

## Plan

The [sandbox and preload decision](https://github.com/kixel-ai/rust2/pull/1850#issuecomment-7719465125) leaves these checks independent of the other Vango quests.

- Repeat the parity comparison without `--real-time` or package exceptions. Five kio host-timer cases failed on each OS with deterministic waits enabled.
- Use the full transitive native archive and dylib evidence from the linker in each target’s verdict key. Change only a transitive native input and verify the affected verdict misses while an unrelated sibling hits. Keep targets with incomplete evidence uncached.
- Run real tests through `adb`, `simctl`, `sde` and `cross --init` without host preload. Verify the host receives the private libtest log and the correct case results for passing and failing batches, including across separate filesystems.

## Waiting

- moq-dev/moq: [Isolate intentional kio host-timer waits](https://github.com/moq-dev/moq/issues/11968) and confirm the affected tests pass with Vango’s default preload on Linux and macOS.

## Required

- [Transitive native link inputs](/quest/m0/vango-transitive-link-inputs.md) - supplies the link evidence for verdict keys
