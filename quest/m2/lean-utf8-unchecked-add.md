# [XS] Accept unchecked usize Add in rust2-lean's UTF-8 precondition reader

## Goal

Accept `usize` plain `BinOp::Add` in `driver/lean/src/lower/utf8.rs` so `moq-net`'s `Path::as_str` and `fixture_dep::short::Short` translate under overflow-checks-off builds (`rust2-lean -- --release`) while keeping negative controls refused. Non-goals: adding a general unchecked-arithmetic range prover or `Sub` modeling.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1534](https://github.com/kixel-ai/rust2/issues/1534), following [#1526](https://github.com/kixel-ai/rust2/pull/1526#issuecomment-7505338143)): ✅ fix in m2 with the narrow sound `usize` `BinOp::Add` change (rejected: closing).

Root cause (from [#1526](https://github.com/kixel-ai/rust2/pull/1526)):

- `Reader::value` in `driver/lean/src/lower/utf8.rs` handles `BinOp::AddWithOverflow` but treats plain `BinOp::Add` (emitted when overflow checks are off, such as `rust2-lean -- --release`) as opaque, causing `Short::join` and `moq_net::Path`'s `from_utf8_unchecked` to be refused at its span.
- `utf8.rs` does not model `Sub` at all, and only introduces `Sym::Add(end, Const(1))` after `buf[i] = ascii_byte` where MIR's array bounds check (`i < N <= isize::MAX < usize::MAX`) remains active in release builds, so `i + 1` cannot wrap; `copy_from_slice` checks `start <= stop <= N` and `stop - start == src.len()` at runtime regardless of overflow checks, and `bytes()` checks `N <= max` of the length integer type.

Implementation:

- Accept `Rvalue::BinaryOp(BinOp::Add, ops)` for `usize` locals in `Reader::value` (`driver/lean/src/lower/utf8.rs`) and document why `Sym::Add` stays sound without overflow checks (no wrap before narrowing cast, and bounds checks remain on indexing and `copy_from_slice`).
- Add an integration test in `driver/lean/tests/translate.rs` running `rust2-lean -- --release` (overflow checks off) over `fixture_dep::short::Short` (confirming the unchecked MIR arm is exercised) and `refused::unchecked` (confirming negative controls stay refused).

## Closes

- [#1534](https://github.com/kixel-ai/rust2/issues/1534)
