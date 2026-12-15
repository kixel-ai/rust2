# [M] Fix C++, Swift, and Go hot-path allocations, cgo crossings, and Swift @inlinable bloat

## Goal

Eliminate the measured per-binding runtime and build-time regressions in `rust2-cpp`, `rust2-swift`, and `rust2-go` — C++ `rs::future<Op>::get()` eager `parker` allocation and `arena`/`c_buf_copy`/`std.hpp` bloat, Swift blanket `@inlinable` `.swiftmodule` bloat and `Handle`/`Arena`/`Pollable` heap allocations, and Go multi-cgo crossings, `defer` interface boxing, and `closeChecked` drain spinning — verified with before/after `bench/ffi` numbers and differential tests.

Non-goals: changing public C++, Swift, or Go API signatures (covered by [cpp-go-check-once](/quest/m1/ffi-boundary/cpp-go-check-once.md) and [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md)), polling C++ futures at construction or in `await_suspend` (preserving laziness, eager setup side effects like `Channel::send_later`, executor polling in `driver::run`, and manual `.poll(waker)` per `ffi/README.md:968-977`), reversing Go's measured `Bytes` cleanup batching / `lentFreeing_` lock without a benchmark proving a win, or adding unchecked-UTF-8 C symbols for public C archives.

## Plan

Per-language fixes (all internal to generated glue/runtime, zero public API breaks):
- **C++ (`ffi/cpp/src/lib.rs`, `ffi/c/runtime/std.hpp`):**
  - **Defer `parker` allocation in `rs::future<Op>::get()` (`ffi/c/runtime/std.hpp:1671-1699`):** keep calling `<fn>` at construction (preserving construction-time argument lowering/ownership, eager setup side effects such as `Channel::send_later` at `ffi/fixtures/api/src/lib.rs:1685-1687`, unpolled drop/cancellation laziness, executor polling in `driver::run`, and caller-supplied wakers in `.poll(waker)`). Inside `rs::future<Op>::get()`, poll once with a no-op waker first; only if pending, allocate `parker` (mutex + condvar) and waker, and poll again with the real waker so no wake is lost.
  - Replace `std::vector<std::shared_ptr<void>>` in `rs::detail::arena` (`std.hpp:1391-1425`) with a bump buffer or `std::unique_ptr` entries (dropping per-list `shared_ptr` control blocks).
  - Collapse `rs::detail::c_buf_copy` (`std.hpp:127-170`) from 3 heap allocations to 1, and lift `[T; N]` directly into `std::array<T, N>` without allocating an intermediate `std::vector` (`std.hpp:253-263`).
  - Trim `std.hpp`'s 24 unconditional STL `#include`s (`std.hpp:16-45`) to only what each generated header uses.
- **Swift (`ffi/swift/src/lib.rs`, `ffi/swift/runtime/{rt.swift,std.swift}`):**
  - Narrow `inlinable()` (`ffi/swift/src/lib.rs:3547-3644`) to tiny leaf/getter/trivial forwarding wrappers rather than stamping `@inlinable` + `@usableFromInline` onto every function, async wrapper, and cold `@inline(never)` error path — preserving C-parity getter speed (`bench/ffi/README.md:508-522`) while cutting `moq`'s 19.1 MB `.swiftmodule` and 89 s `-O` build time.
  - Store class `Native.Handle.state` inline (via `ManagedBuffer` or inline storage/atomic wrapper) instead of a separate 1-word `UnsafeMutablePointer<Int>.allocate(capacity: 1)` per class handle (`ffi/swift/runtime/rt.swift:496-497`).
  - Make `Arena.block<T>` borrow numeric `[T]` via `withUnsafeBufferPointer` instead of `allocate`+`initialize` copying (`rt.swift:818-823`), avoid allocating on empty lists (`:802-839`), reuse waker storage in `Pollable` instead of allocating a fresh `Box<CWaker>` on every `poll()` (`rt.swift:985`), and use `memcmp` for `ArrayU8xN.==` (`ffi/swift/src/lib.rs:1055`).
- **Go (`ffi/go/src/lib.rs`, `ffi/go/runtime/{rt.go,ffi_cgo.go}`, `ffi/runtime/go/std/bytes.go`):**
  - Coalesce `owners().share`, `_buf_free` (for immediately-copied `Str` and `<512 B` `Bytes`), and `_vec_free` into the primary `static inline` C preamble wrapper so calls cross cgo once instead of 2–N times (`ffi/go/src/lib.rs:874-994`, `ffi/go/runtime/ffi_cgo.go:85-89`, `ffi/runtime/go/std/bytes.go:215-242`).
  - Stop boxing `*Object` into `any` in `defer unhold_` (`ffi/go/runtime/ffi_cgo.go:344-352`) and avoid heap-escaping `arena_` on small calls (`ffi/go/src/lib.rs:2139,3715`).
  - Replace `closeChecked`'s `cCloseDrain(nil)` cgo spin loop (`ffi/go/runtime/rt.go:347`) with a single parked/blocking wait that still drains queued home-thread work (matching `ffi/std/thread.rs:469-476`). Keep Go's measured 64 KiB `Bytes` cleanup batching and `lentFreeing_` lock (`bytes.go:48-57`) unless a benchmark proves an alternative wins.
- **Verification:**
  - Keep every C++, Swift, and Go differential, shapes, protocol, and sanitizer test green (including unpolled/dropped C++ future laziness tests).
  - Record before/after `just ffi bench` timings (and Swift `.swiftmodule` size + build time) in `bench/ffi/README.md`.

## Required

- [C++23 floor, Ref/RefMut, and implicit owned-handle borrows](/quest/m1/ffi-native-surfaces/cpp23.md) - avoids throwaway edits on legacy lending paths in `rust2-cpp`
- [Swift 6.4 Ref/RefMut and ~Copyable borrow protocols](/quest/m1/ffi-native-surfaces/swift64.md) - avoids throwaway edits on legacy lending paths in `rust2-swift`
- [Go core concrete Ref/RefMut](/quest/m1/ffi-native-surfaces/go.md) - avoids throwaway edits on legacy lending paths in `rust2-go`
