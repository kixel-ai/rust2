# [M] Test the provers against what proven code really does

## Goal

A seeded test generates small safe Rust functions, exports them and checks them with `rust2-pure`, then runs each one marked safe on random inputs. It fails when a function proven panic-free panics, one proven `no_block` takes a lock, one proven `no_foreign_callback` calls back, or dropping a `trivial_drop` type does either.

Non-goals: measuring how much the provers can prove, and proving them correct.

## Plan

Today only hand-picked cases would catch a wrong proof, and `rust2-pure`'s passing fixtures are never run.

- Generate bodies from a small grammar that covers what the provers decide on: indexing, slicing, integer arithmetic and division, `Option` and `Result` unwraps, loops, recursion, statics, `Vec` growth, hand-written `Drop`, `Deref`, closures, `dyn` and function pointers, and generics. Reuse the seeding of `ffi/tests/fixtures/shapes.rs`.
- The grammar's only lock and callback are probes that really take a mutex or call a foreign function pointer, and record that they did, so the native run needs no interception. A hand-written `Drop` may use either or neither, since `trivial_drop` allows user code that does neither. A panic hook records panics.
- Build under the profile the proof checked. A custom global allocator turns allocator facts off, so check allocation in a separate build that proves `no_alloc` alone.
- Report only unsound results. Print how many functions each prover accepted, and fail if a prover accepted none, so the test cannot pass by proving nothing.
- Run a fixed seed in the merge queue and a fresh one nightly, printing the seed on failure.
- See it fail with each rule broken in turn: an assertion treated as harmless, a loop as bounded, a `dyn` call as known.

## Related

- [Scheduled CI on main passes every run](/quest/m0/nightly-green/README.md) - a fresh nightly seed helps only once a red nightly means something new
