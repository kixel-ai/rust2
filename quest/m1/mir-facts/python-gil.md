# [M] Python keeps the GIL on every call proven not to block

## Goal

In a proven build, a synchronous Python call keeps the GIL whenever its Rust body is proven `no_block` and its glue cannot wait, call user code, or reach a custom allocator. One rule in `rust2-c` decides how Python, Kotlin and Node make a call.

Non-goals: Kotlin calls that take a `status` ([kotlin-direct-glue](/quest/m1/ffi-boundary/kotlin-direct-glue.md)), weakening `PROVEN`, and public API changes.

## Plan

Decided 2026-12-21 (maintainer, `/quest-plan`): ✅ use every proven fact in Python, replacing the narrower rule an AFK run kept in [#1896](https://github.com/kixel-ai/rust2/pull/1896).

`Abi::leaf` (`ffi/c/src/abi.rs:2597`) accepts only scalar arguments and a scalar or unit return, and `leaf` also excludes any body that touches a static. In moq's facade as exported on 2026-12-16, 602 of 1,870 distinct object methods are `no_block` but at most 355 qualify, so at least 247 still release the GIL: 115 return a handle, 68 a borrow, 35 an `Option`, and the rest mostly records, enums and scalars. How many also pass the glue conditions below is not counted yet, and a borrow whose value the glue clones does not. For a getter, keeping it went from 64.5 to 26.7 ns, and from 1,790 to 119 ns with four threads ([Leaf bodies](/bench/ffi/README.md#leaf-bodies)).

- Replace the three separate rules (`ffi/py/src/lib.rs:2869`, `ffi/kt/src/lib.rs:4419`, `ffi/node/src/functions.rs:538`) with one `Abi::call_class()`. Each generator keeps only the conditions its own glue adds, such as a JNI upcall.
- Keep the GIL when the body is `no_block`, `effectful_glue` is false, and no handle involved is thread-bound, `held`, or `chained`. Allow statics: with no loop, no recursion and no lock call, an atomic cannot wait. State that argument beside the rule, as `Abi::leaf` does. Nothing else reads the `leaf` fact, so delete it with `Abi::leaf`.
- A returned handle, string or list allocates while the GIL is held. Allow it only under the system allocator, by adding the `system` fact `nightly/extract/src/leaf.rs:67` already computes to `api.json` (additive, default false).
- This lands before [python-direct-glue](/quest/m1/ffi-boundary/python-direct-glue.md), which keeps the rule because it lives in `rust2-c`.
- Verify:
  - Extend `leaf()` in `ffi/tests/api.py` with each new shape, and with a twin of each that runs a hook needing the GIL from another thread, so a wrongly kept GIL fails the test.
  - Extend `mir_effects` (`ffi/tests/fixtures.rs`) with the custom allocator case.
  - Record before and after for the getter, handle, record and object returns with one and four threads in `bench/ffi/README.md`, alternating sides.

## Related

- [Bypass the C ABI in rust2-py](/quest/m1/ffi-boundary/python-direct-glue.md) - rewrites the glue around this rule
- [Fail an export that loses a proven fact](/quest/m1/mir-facts/lost-facts.md) - keeps these calls fast
