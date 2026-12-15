# [L] Bypass the C ABI in rust2-py with direct Rust calls and C extension value records

## Goal

Eliminate C-ABI `#[repr(C)]` mirror structs and `rt::List<C>` marshalling from `rust2-py` by calling Rust items directly from CPython `abi3` glue over `std_ref`, representing records as value-typed C extension structs with cached allocators and direct field offsets, speeding up numeric `array.array` construction without changing its public type, preserving `Buf::text` trusted UTF-8, removing per-call `Scope` `Vec` churn and wrapper double-allocations, and shrinking Python's generated Rust glue while keeping full differential parity and `cp311-abi3` compatibility.

Non-goals: switching records to disposable Rust-backed handles, replacing `array.array` returns with read-only `memoryview`, dropping runtime width/zero/scalar validation on forgeable Python subclasses, dropping `cp311-abi3` wheel compatibility, or implementing legacy `Object::lent`/`Lender` in the rewritten glue.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Bypass the C ABI in `rust2-py` directly** after `std_ref` migration (matching `node-native-api.md`'s sequencing so only `std_ref` is implemented; rejected: spiking first; keeping the C ABI under Python with incremental fixes only).
- ✅ **Keep records as value types (no `close()`/disposal):** implement records as C extension value structs (`PyTypeObject`, like `_n.Value`) holding converted values directly with cached `tp_alloc` and struct-offset getters/setters rather than `PyObject_GenericSetAttr`, relying on `Ref[Record]` for lazy zero-copy borrowed reads (rejected: moving records to disposable Rust-backed lazy-getter handles).

Implementation:
- **Direct Rust calls over `std_ref` (`ffi/py/src/lib.rs`, `ffi/py/runtime/python.rs`):**
  - Extract the shared borrow-check, move-reservation, and commit-ordering emission from `ffi/c/src/glue.rs:3543-3599` into a shared generator helper reused by `rust2-py` (and `rust2-kt`) so direct Rust calls preserve failed-check unmoved-handle guarantees without duplicating C-ABI logic.
  - Call the facade's Rust functions, methods, and traits directly from `extern "C"` CPython entry points without emitting or marshalling through C `#[repr(C)]` structs, `rt::List<C>`, or intermediate `Vec<R<Obj>>` containers.
  - Replace `Scope`'s 7 stack-allocated `Vec`s + `SmallVec` (`ffi/py/runtime/python.rs:458-473`) with lightweight stack/lazy storage emitted only for what a signature actually needs.
  - Factor shared CPython argument parsing, error conversion, and GIL transition helpers so per-function wrappers stop inlining redundant boilerplate across thousands of exports (targeting a major cut in the 3.76 MiB raw / 35–42 MiB stripped glue size).
- **C extension value records, wrappers & numeric arrays:**
  - Emit records as `cp311-abi3` C extension types (`PyType_FromSpec` with `PyMemberDef` / `PyGetSetDef` and cached `PyTypeObject` pointers) so construction writes fields directly without `PyObject_GenericSetAttr` descriptor lookups (`ffi/py/runtime/python.rs:1821-1841`), preserving exact `.pyi` typing and value semantics.
  - Eliminate double allocations on `str_out`, `char_out`, `nonzero_out`, and `duration_out` (`ffi/py/runtime/python.rs:798-806,986-1049,1476-1485`) and replace string formatting/reparsing of `IpAddr`/`SocketAddr` (`:1518-1652`) with direct byte/integer conversion.
  - **Retain full scalar validation** in `nonzero_in` and `char_in` (`ffi/py/runtime/python.rs:783-794,970-984`): `NonZero` is one `int` subclass across all Rust widths and both `NonZero`/`Scalar` are bypassable via `int.__new__`/`str.__new__` (`ffi/tests/api.py:1639-1643`).
  - **Keep numeric array contracts sound:** keep `block_in`'s copy whenever the GIL is released (another Python thread can mutate backing storage through an alias; borrow in place only when proven immutable or GIL-held and properly aligned for `T`, copying otherwise per `ffi/py/runtime/python.rs:1244-1245`), and keep `block_out`'s public mutable `array.array` return type (`ffi/surface/api/python.pyi:2271`) while constructing it directly without `call_py`'s intermediate `PyUnicode` + `memoryview` + `frombytes` round-trip (`ffi/py/runtime/python.rs:1265-1288`).
  - Preserve `Str`'s existing `Buf::text()` trusted-UTF-8 path in the direct glue without re-scanning UTF-8.
- **Verification:**
  - Keep `ffi/surface/{api,moq}/python.pyi`, `mypy`/`pyright` type checks, `cp311-abi3` wheel checks, and every Python differential/shapes/protocol test green.
  - Record before/after `just ffi bench`, `just ffi count`, and stripped `.so` sizes in `bench/ffi/README.md`.

## Required

- [Move rust2-ffi umbrella CLI and integration tests to stable](/quest/m1/ffi-split/stable-umbrella.md) - moves `rust2-ffi` and `ffi/tests` to stable before rewriting `rust2-py`
- [Python Ref/RefMut, Loan context managers, and direct owned-handle borrows](/quest/m1/ffi-native-surfaces/python.md) - migrates `rust2-py` onto `std_ref` so the direct-glue rewrite implements only `std_ref`

## Related

- [Generalize MIR leaf proofs into tiered effect facts for Node, Python, and Kotlin](/quest/m1/ffi-boundary/mir-effect-tiers.md) - supplies `no_foreign_callback` and `trivial_drop` facts to skip `WAITS` loop checks and trivial `handle_dealloc` GIL transitions
