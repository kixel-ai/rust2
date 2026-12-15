# [M] Allow exported callback methods to borrow exported objects

## Goal

Allow exported callback trait methods to take `&Object` and `&mut Object` parameters across all binding targets once [remove-legacy-lender](/quest/m1/ffi-refs/remove-legacy-lender.md) replaces `Object::lend` with `std_ref` and [ffi-split](/quest/m1/ffi-split/README.md) separates the backends, closing the refusal gap between callbacks and closures. Non-goal: implementing throwaway `Object::lend` callback paths before `ffi-refs`.

## Plan

- On `HEAD`, `nightly/extract/src/collect.rs:3614-3619` restricts callback trait parameters to `foreign_arg(&p.ty)`, rejecting `&Object` and `&mut Object` with a `callback signature` refusal, while `closure()` (`collect.rs:5246-5261`) already admits them (guarded by `escaping_bound_vars` and `!is_opaque`).
- Admit `&Object` and `&mut Object` on callback trait methods using the same `std_ref` / lender-node lowering that `ffi-refs` establishes across all targets (`collect`, `glue`, and every per-language backend crate after `ffi-split`).
- Add differential tests across every binding target covering callback methods borrowing `&Object` and `&mut Object` (including aliasing/reentrancy error checks and drop/escape checks).

## Required

- [remove-legacy-lender](/quest/m1/ffi-refs/remove-legacy-lender.md) - replaces `Object::lend` with `std_ref` in every binding so callback borrows avoid throwaway `Object::lend` machinery
- [Split rust2-ffi into per-language crates](/quest/m1/ffi-split/README.md) - avoids cross-backend churn across `ffi/src/`

## Closes

- [#1363](https://github.com/kixel-ai/rust2/issues/1363)
