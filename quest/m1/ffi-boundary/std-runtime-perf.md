# [M] Remove Owner boxing from copied string returns

## Goal

Remove the extra owner allocation on immediately copied Rust string returns across bindings. Preserve checked host strings, C++ owned buffers, and the four-word reference ABI.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Drop `Box<Owner>` double-boxing on copied `String` returns** across all bindings while keeping host-copied checked `Str` (rejected: turning `std.Str` into a Rust-owned disposable handle; leaving `Box<Owner>` alloc+free on every returned string).

Decided 2026-12-15 (maintainer, `/quest-back` + pre-start `quest advise`):
- ✅ Fix Go/Swift list owner sharing directly instead of passing `take = true`, and split copied-string transport and nested `Result` union ABI migrations cleanly across bindings (rejected: bundling all ABI migrations into one unsplit PR or forcing `take = true` on Go/Swift lists).

Decided 2026-12-16 (afk, /quest-afk): keep the transport migration here and track the [nested Result union and inactive fields](https://github.com/kixel-ai/rust2/issues/1953) separately. The runtime, list and async changes ship independently. The pre-start advice and implementation brief chose a bounded incremental scan under the existing lock to preserve multi-parent and thread-exit reclamation instead of a retirement graph.

- **Eliminate `Box<Owner>` double-boxing on immediately-copied `String` returns (`ffi/std/lib.rs:433-457,839-841`):** provide a lightweight non-`Owner` string return path (or direct `String`/`Vec<u8>` buffer header without boxing `Owner { vtable, bytes, OnceLock<Node> }`) for returns that bindings immediately copy and free. Keep `Waker::lower`'s owned `Box<std::task::Waker>` contract unchanged for foreign futures that retain the waker past `poll`.
- Preserve the owned `Buf::string` contract for C++ and any caller retaining the buffer. Update producers, consumers and cleanup together, with allocation measurements for immediately copied returns and differential tests of retained values and failures.
- Verify the ABI snapshot and bump the ABI and package versions if the layout changes. Run each binding's differential suite and record before/after measurements in `bench/ffi/README.md`.
