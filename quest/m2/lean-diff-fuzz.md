# [M] Fuzz rust2-lean's admitted subset differentially against native rustc

## Goal

Add a deterministic admitted-subset Rust program generator and differential replay harness in `driver/lean/` that compares `rust2-lean` output against native `rustc` under both overflow-checks-on and overflow-checks-off profiles (values, panics, and modeled panic messages), running a fast fixed-seed batch in `just ci` on `driver/lean/` diffs and a larger salted sweep in nightly that prints its seed on failure. Non-goals: integrating upstream Rustlantis, testing `unsafe` code under Miri, or expanding `rust2-lean`'s supported Rust subset.

## Plan

Decided 2026-12-08 (maintainer, `/quest-plan` adapting ideas from `google/anneal`):

- ✅ Add deterministic admitted-subset differential fuzzing alongside automated Lean proof-boundary auditing ([lean-proof-audit](/quest/m2/lean-proof-audit.md)) in `m2`, dropping Anneal's deep MIR embedding, OS sandboxing, external kernel replay, `anneal-spec`, `LinCert`, manual guard-mutation TOML shards, bundled skills, and custom Lean LSP (rejected: proof auditor only; differential fuzzer only; drop).
- ✅ Build a purpose-built admitted-subset Rust generator in `driver/lean/` (fast fixed-seed batch in `lean` CI plus larger salted nightly sweep) rather than using upstream Rustlantis, so fuzzing exercises `rust2-lean`'s `std` models, iterators, closures, lenses, and panics with zero external generator dependency (rejected: upstream Rustlantis nightly only; both).

Implementation:

- **Generator and replay harness (`driver/lean/`)**:
  - Implement a seeded deterministic Rust program generator (e.g. a binary or example in `driver/lean/`, invoked via `just driver lean-fuzz [--seed <u64>] [--cases <n>]`) that emits one synthetic Cargo crate packing N independent cases (`case_0` .. `case_{n-1}`) plus a native runner recording each case's outcome (value or panic + panic message) using `std::panic::catch_unwind`.
  - Exercise `rust2-lean`'s modeled safe subset (matching `driver/lean/README.md`): fixed-width signed/unsigned integers (`u8`..`u128`, `i8`..`i128`, `usize`/`isize`), plain integer arithmetic (`+`, `-`, `*`, `/`, `%`, shifts/bitwise, which panic on overflow in checked builds and wrap in unchecked builds), modeled `checked_add`, `checked_sub`, `saturating_add`, and `saturating_sub` (plus `Duration`'s `checked_`/`saturating_` `add`/`sub`/`mul`, avoiding unmodeled `wrapping_*` or integer `*_mul` methods), structs/enums with derived `PartialEq`/`Ord`/`Default`/`Clone`, tuples, `[T; N]`, `Vec<T>`, `String`/`&str` (including slice/UTF-8 boundary panics), `BTreeMap`/`BTreeSet`/`VecDeque`, `Option`/`Result`, `if`/`match`/`while`/`loop`/`break`/`return`/`?`, closures, lazy and eager iterator chains (including panicking closures), `&mut` writeback and `get_mut`/`entry` lenses, `mem::take`/`mem::replace`, and explicit panics/bounds checks.
  - Run every generated batch twice: once with overflow checks enabled (`dev` / checked) and once with overflow checks disabled (`release` / unchecked), compiling the generated Lean once per mode into a native replay executable (matching `compare/moq.sh`'s `lakefile.toml` `lean_exe` setup) so one batch pays `rustc` and `lean` startup only once per mode.
  - Fail immediately if `rust2-lean` refuses any generated case (no silent filtering) or if any case's return value, panic status, or modeled panic message diverges from native Rust; print the exact `--seed`, `--cases`, profile mode, and failing case source on failure.
- **CI, nightly, and docs**:
  - Add `lean-fuzz` to `driver/justfile`.
  - Add `test_lean_fuzz` to `sh/dispatch.sh` (requiring `nix`, under the `lean` module selected by `^driver/lean/`) running a fast fixed-seed batch that keeps `just ci` on `driver/lean/` diffs quick.
  - Extend `.github/workflows/nightly.yml`'s `gate` (`Gate (lean)`) job to also run a larger salted sweep (e.g. seeded from the run ID/date and printed at start and on failure).
  - Document `just driver lean-fuzz` in `driver/lean/README.md`.

Public API: none. Wire: none.

## Related

- [Add an automated Lean proof-boundary auditor to rust2-lean](/quest/m2/lean-proof-audit.md) - sibling soundness quest from the same `google/anneal` review
- [Translate random MIR programs](/quest/m3/ts-rustlantis.md) - parallel random MIR differential quest for `rust2-ts`
- [Propagate panics in hand-written comparisons and Borrow in rust2-lean](/quest/m2/lean-monadic-compare.md) - active `rust2-lean` panic-propagation quest
- [Accept unchecked usize Add in rust2-lean's UTF-8 precondition reader](/quest/m2/lean-utf8-unchecked-add.md) - active `rust2-lean` overflow-checks-off quest
