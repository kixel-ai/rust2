# [S] Drop --yolo and --yolo --prove from rust2-vm and vango test

## Goal

Remove `--yolo` and `--yolo --prove` (along with `tier=yolo`, `Mode::Yolo`, `Mode::Prove`, and their separate `.r2ir` cache partitions) from `rust2-vm` and `vango test`, leaving a single sound, borrow-checked MIR interpreter (`rust2-vm test` with zero mode flags and opt-in `vango test --mir`), and remove the `--yolo` soundness exception from `AGENTS.md`.

Non-goals: making `--mir` the default for `vango test` (MIR refuses `unsafe`/FFI/threads/async/integration tests, requires the pinned nightly toolchain, and runs 20× slower than native on compute-heavy pure suites like `kla-serial`), or deleting `rust2-vm` / `vango test --mir`.

## Plan

Decided 2026-12-15 (maintainer, `/quest-plan` opt-in audit): ✅ drop both `--yolo` and `--yolo --prove` while keeping single sound checked `vango test --mir` opt-in and `rust2-vm test` checked by default with zero mode flags (rejected: making `--mir` the unconditional or auto-hybrid default for `vango test`; dropping `--yolo --prove` alone while keeping `--yolo`; keeping all three modes; dropping `mir-vm` entirely).

Evidence from [Vango workspace runs](/bench/build/README.md#vango-workspace-runs) and [historical standalone driver runs](/bench/build/README.md#historical-standalone-driver-runs): checked `--mir` reuses `rustc` incremental compilation state and runs `moq-hub` in `1.911 s` (6× faster than native `vango` at `11.518 s` and faster than incremental Cargo at `2.089 s`). Because early execution disables incremental state, `--yolo --prove` costs `5.171 s` (2.7× slower than `--mir`), while plain `--yolo` saves `24 ms` (13%) on `codec-all`, `470 ms` (25%) on `moq-hub`, `1.103 s` (3%) on `kla-serial`, and up to 35% CPU on standalone `moq-hub` — not enough to justify unsound borrow-invalid passes, split `.r2ir` caches, and an `AGENTS.md` exception.

- **Driver (`nightly/driver/vm/`):**
  - Remove `--yolo`, `--prove`, `Mode::Yolo`, `Mode::Prove`, `Proof::Yolo`, and the early-execution / post-execution analysis branches so `rust2-vm test` always runs full `rustc` analysis before executing MIR and reports `tier=mir` (or refusal/compile errors).
  - Collapse the `.r2ir` cache partition to one checked-proof key (preserving `Check` vs `Test` separation as needed) and keep refusal-before-execution and diagnostic replay intact.
- **Vango integration (`vango/crates/vango/`):**
  - Remove `--yolo` and `--prove` from `vango test`, keeping opt-in `--mir` (rejecting unknown `--yolo`/`--prove` flags cleanly).
- **Docs, rules, tests, and benchmarks:**
  - Remove the `rust2-vm test --yolo` / `tier=yolo` exception from [AGENTS.md](/AGENTS.md).
  - Update [vango/README.md](/vango/README.md), [quest/m1/vango/README.md](/quest/m1/vango/README.md), [quest/m2/mir-vm/README.md](/quest/m2/mir-vm/README.md), [quest/m2/mir-vm/async-shims.md](/quest/m2/mir-vm/async-shims.md), [quest/m3/mir-vm-persistent-frontend.md](/quest/m3/mir-vm-persistent-frontend.md), [quest/m4/fork.md](/quest/m4/fork.md), [bench/build/mir-vm.py](/bench/build/mir-vm.py), and [bench/build/mir-vm.test.py](/bench/build/mir-vm.test.py) to reference, test, and benchmark checked `--mir` only (preserving historical baseline rows in [bench/build/README.md](/bench/build/README.md) with a note).
  - Update `nightly/driver/vm/tests/` and `vango` integration tests to remove YOLO-only assertions and confirm `--mir` caches, replays diagnostics, and rejects invalid borrows.
  - File or update a comment on [kixel-ai/quest#1717](https://github.com/kixel-ai/quest/issues/1717) noting `--yolo` was dropped in favor of sound checked `--mir` (no cross-repo PR here).

## Related

- [mir-vm: direct MIR VM and safe no-borrowck tier for vango](/quest/m2/mir-vm/README.md) - parent epic whose Stage 1 checked `--mir` path remains
- [Spike persistent frontend daemon](/quest/m3/mir-vm-persistent-frontend.md) - Stage 2 frontend work now targets checked MIR only
- [kixel-ai/quest#1717](https://github.com/kixel-ai/quest/issues/1717) - downstream guidance issue referencing `--yolo`
