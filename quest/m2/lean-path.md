# [L] Translate moq_net::Path's inline representation in rust2-lean

## Goal

[rust2-lean](/driver/lean/README.md) translates `moq_net::Path`'s inline byte-array
representation (`Repr::Inline { len: u8, buf: [u8; INLINE] }` and `str::from_utf8_unchecked`)
and its custom `PartialEq`, `Ord`, and `Borrow<str>` impls directly from MIR, retiring the
hand-written `Path` model in `driver/lean/src/lower/path.rs` with zero changes to
`moq_net::Path`, while `just driver lean-moq` (proofs, Agda vector replay, and `Path`-keyed
ordered-map differential checks) stays green with no added axioms.

## Plan

Decided with the maintainer on 2026-12-07 (`/quest-plan` in `rust2`): ✅ after `moq-dev/moq`
deleted `quest/m3/safe-path.md` to preserve `Path`'s 22-byte inline representation, teach
`rust2-lean` to translate `Path`'s byte-array and `from_utf8_unchecked` representation
directly and delete `driver/lean/src/lower/path.rs` (rejected: keeping the hand-written
`Path` model in `driver/lean/src/lower/path.rs` permanently).

Context from `moq-net/src/path/mod.rs` and `driver/lean/lean/Rust.lean`:

- `Path` wraps `enum Repr { Inline { len: u8, buf: [u8; INLINE] }, Static(&'static str), Shared { start: u16, buf: Arc<str> } }`.
  `Repr::copy_bounded` copies bytes into `[0; INLINE]` with `slice::copy_from_slice` or
  converts via `Arc::<str>::from(&str)`. `Path::as_str` slices `&buf[..*len as usize]` and
  calls `unsafe { std::str::from_utf8_unchecked(...) }`, or slices `&buf[*start as usize..]`.
  `Path`'s `PartialEq`, `Ord`, and `Borrow<str>` delegate to `as_str()`.
- Lower the missing primitives cleanly in `driver/lean/`:
  1. `slice::copy_from_slice` on `[u8; N]` / slice ranges (updating the array/vector in
     place with bounds checks matching Rust's panic message).
  2. `Arc::<str>::from(&str)` (identity on Lean `String`, matching `Arc<T>` -> `T`).
  3. `str::from_utf8_unchecked`: Rust performs no UTF-8 check even in debug builds (invalid
     UTF-8 is UB, not a panic), and `AGENTS.md` requires generated code to panic only where
     the Rust source does. Do **not** lower invalid UTF-8 to a `Rust.M` error (which would
     let Lean prove an observable panic that Rust does not guarantee). Instead, require the
     lowering to establish the valid-UTF-8 precondition of `str::from_utf8_unchecked` (and
     refuse calls at their source span where it cannot establish that precondition) and
     lower the validated decode totally (non-monadic, e.g., `String.fromUTF8` with a
     validity proof or a total decode guarded by an `IsValidUTF8` proof obligation, with no
     extra axioms).
  4. Hand-written `PartialEq`, `Ord`, and `Borrow<str>` impls, covering **both**
     `BTreeMap<Path, V>` / `BTreeSet<Path>` lookups and outer structs/enums holding a `Path`
     that use `#[derive(PartialEq, Eq, PartialOrd, Ord)]` (such as route types): derived
     comparisons on types containing a `Path` must delegate to `Path`'s custom `PartialEq` /
     `Ord` (`as_str()`) rather than Lean's structural `deriving DecidableEq`/`Ord` on `Repr`
     (which would treat equal `Inline` and `Static` paths as unequal). Keep `as_str` /
     `Path` comparisons pure under `Path`'s representation invariant where possible, or
     propagate custom/monadic comparators consistently across both derived types and
     `Rust.BTreeMap` / `Rust.BTreeSet`.
- Delete `driver/lean/src/lower/path.rs` and update `driver/lean/README.md` (removing the
  `Path` model bullet and updating the subset/refusal lists).
- Verify with `nix develop .#lean --command just driver lean-moq` (comparing router census
  before/after, regenerating `MoqNet.lean`, checking `DeadHop.lean` keeps only Lean's three
  standard axioms, and verifying `Path`-keyed `BTreeMap`/`BTreeSet` and derived-struct
  equality/ordering differential checks across `Inline`, `Static`, and `Shared`
  representations against native `moq-net`).

Public API: none.
