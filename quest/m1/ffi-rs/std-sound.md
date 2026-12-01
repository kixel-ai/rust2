# [L] Make rust2-std's safe API sound for any caller

## Goal

Every safe function `rust2-std` exports is sound whatever safe Rust calls it, so the crate on crates.io holds to Rust's contract and not only the generated glue's. A function that takes ownership of, or calls through, a pointer or callback from the C side, such as `Waker::lift`, `ForeignFuture::lift`, `ForeignReader::lift`, `close_drain`, and the Dart and Node runtimes' entry points, is `unsafe fn` with a `# Safety` section, and the glue states the invariant it upholds at each call.

## Plan

- Audit every `pub` item of `ffi/runtime/std/` (about 80 functions in `lib.rs`, and `future.rs`, `dart.rs`, `node.rs`): a safe function whose soundness rests on a raw pointer, handle, or function pointer it was given becomes `unsafe`. Drop the crate-level `clippy::not_unsafe_ptr_arg_deref` and `clippy::missing_safety_doc` allows in `lib.rs` once none applies.
- Update the generators in `ffi/src/` to call them in `unsafe` blocks with the invariant beside each.
- Making a function `unsafe` breaks rust2-std's Rust API, so it bumps `ABI` and the major version: land it in the same ABI bump as [the foreign std.Vec](/quest/m1/ffi-rs/std-foreign-vec.md) rather than in a bump of its own.

Found by the review of the first rust2-std publish (https://github.com/kixel-ai/rust2/pull/1145): until then, `lib.rs` documents the crate as the glue's alone.

## Related

- [Cross another library's std.Vec](/quest/m1/ffi-rs/std-foreign-vec.md) - the next ABI bump, which this rides
