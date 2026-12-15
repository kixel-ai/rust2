# rust2-pure

Check whether Rust code can panic or reach I/O, clocks, OS randomness or
other host calls. The driver runs Cargo for the host with a MIR sysroot, following calls
through dependencies and the standard library. A failure names a root and a
chain of source locations to an untrusted operation.

```sh
nix run github:kixel-ai/rust2#pure -- -- -p my-library
just driver pure --manifest-path path/to/Cargo.toml -- -p my-library
just driver pure --annotated-only -- -p my-library
```

Pass Cargo arguments after `--`. Without a package selection the driver
checks the workspace. Cargo builds in `target/rust2-pure` unless you supply
`CARGO_TARGET_DIR`. Build scripts and procedural macros run as usual.

## Roots

By default, public library APIs and binary entry points must be pure and
panic-free. Use `--allow-panic` for purity alone or `--allow-impure` for
panic-freedom alone. To disable both public checks, select at least one
resource check with `--deny-alloc` or `--deny-lock`.

A public re-export exposes the dependency's public methods and
associated functions as independent roots. For example, a crate consisting
of `pub use std::time::Instant as Clock;` fails at that export because
`Clock::now` reads the host clock. The check includes applicable trait implementations,
default methods on re-exported traits, public methods on types returned
from private modules and trait methods on types hidden behind `impl Trait`. Type aliases retain their arguments, so an alias with
a fixed hasher only exposes methods available with that hasher. A private
import adds no root.

Use `--annotated-only` to check just selected functions, modules and impls,
including private items. Dependencies of those roots still count. The
selection must contain at least one annotated root across all packages.

```rust
#[cfg_attr(rust_pure, rust_pure::pure)]
fn decode(input: &[u8]) -> Option<u8> {
    input.first().copied()
}
```

Declare the cfg for ordinary Cargo builds.

```toml
[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ["cfg(rust_pure)"] }
```

## Trust boundary

The checker allows Rust allocation, computational intrinsics and pure math
imports. For example, a `BTreeMap` or a `HashMap` with a deterministic
hasher can pass. The default `HashMap` reaches the OS for its seed. The
check makes no promise about heap addresses or bitwise reproducibility.

Inline and naked assembly require an explicit audit. Place
`#[cfg_attr(rust_pure, allow(rust_pure::impure, reason = "audited AES round"))]`
on the smallest reviewed function. The checker trusts its entire body and
reports the reason under `--verbose`. Argument evaluation stays in the caller.

## Caller-supplied capabilities

The default panic check rejects unknown callbacks and trait calls. With
`--allow-panic`, a library or independently selected binary helper can pass **conditionally**
on the purity of the operations its caller supplies. Reading the clock
directly fails. Calling a supplied callback, trait implementation or
formatting sink can pass.

For example, `decode<R: bytes::Buf>` can call `R::chunk`. The checker
reports the obligation at the call site and checks the selected impl when
a concrete caller supplies `R`. The same rule covers a `fn()` parameter,
a `dyn Trait` receiver, the writer behind a `Formatter` and the destructor
stored in an owned `Bytes`. Local indirect calls get source notes.
Indirect calls inside dependencies are trusted without a note. This
includes calls through global hooks such as a logger installed with
`log::set_logger`. The check cannot tell where an indirect target came from.

The checker follows targets constructed by reachable code, including
function items, callback tables, trait object methods and drops, closures,
and futures. Returning
a lazy iterator that reads the clock fails even when the library never
iterates it. Constructing `Bytes::from_owner` with an owner whose drop
does I/O fails too. The check can reject a target that is built but never
called. A binary checked from `main` supplies its own targets and has no
caller obligations.

## Resource checks

Use `--deny-alloc` to reject heap allocation, reallocation and deallocation,
including drops, and `--deny-lock` to reject OS locks, condition variables,
parking, wakes and scheduler yields. For real-time roots, use both flags together because an allocator can lock internally. These flags add to
the default checks. Annotated roots
always count for their own effect, even on private items. Use `--annotated-only`
without any allow or deny flags to restrict all checks to those roots.

```rust
#[cfg_attr(rust_pure, rust_pure::no_alloc, rust_pure::no_lock)]
fn tick(samples: &mut [f32]) {
    samples.fill(0.0);
}
```

These are MIR reachability checks. A spare-capacity invariant can keep
`Vec::push` from allocating at runtime while its growth path still fails.
Atomics and computation are allowed. A spin loop can pass, so this does
not prove bounded latency. The checker stops at panic entry points in the
aborting build and excludes panic hooks and runtime internals.

The boundary is the imported operation. Rust allocator shims, C allocators
and Windows heap calls count as allocation. POSIX, Darwin and Windows
synchronization imports and Linux futex calls count as locking. Neither
check looks inside the other category's imports, including a custom global
allocator behind a Rust shim. Linux syscall numbers are checked at each call
site. Raw identity and clock syscalls on the allowlist can pass, while unknown or nonconstant
numbers fail. Other opaque imports require an audit, except for the purity
check's trusted math and runtime symbols and platform errno accessors.
Unknown callbacks, virtual calls, drops and assembly also fail.
Audit only the reviewed function with a reason, independently per effect,
using `#[cfg_attr(rust_pure, allow(rust_pure::alloc, reason = "preallocated capacity"))]`
or `#[cfg_attr(rust_pure, allow(rust_pure::lock, reason = "setup only"))]`.

### Linux pilot

In [moq](https://github.com/moq-dev/moq/commit/14436ecfce05f062ad5656f41836840d9170b14b),
checking the playback callback body with f32 samples reaches `Mixer::fill`'s
vector growth path and channel backoff through `try_recv` to `sched_yield`.
Checking `Mixer::retire` separately finds the free on failed handoff and
the yield through `try_send`. These are possible paths, not observations
of a running audio device.

Keep kuic's `sh/rs/frame-drop.sh` check. It rules out non-cleanup drops
rooted in a decoded frame. The receive loop legitimately copies incoming
datagrams into owned storage, and a resource check cannot distinguish
that allocation from an unwanted frame drop.

## Panic boundary

Purity checks argument evaluation and explicit I/O up to the panic runtime.
For example, `Vec::with_capacity(n)` can panic on capacity overflow. That
possibility alone does not make the allocation impure. In contrast,
`panic!("{}", read_clock())` must pass the purity check for `read_clock()`
because Rust calls it before entering the panic runtime.

The guarantee excludes panic handling, including the handoff from
`panic_fmt` to `panic_impl`, the standard handler and user hooks. A hook
can write to stderr even when the checked code passes.

## Proving a parser cannot panic

Run `just driver pure -- -p my-library` for public roots. An annotation
selects its own property even without a flag. Use `--annotated-only` to
skip public roots and check just the annotations.

```rust
#[cfg_attr(rust_pure, rust_pure::no_panic)]
fn byte(input: &[u8]) -> Option<u8> {
    input.first().copied()
}

#[cfg_attr(rust_pure, rust_pure::no_panic)]
fn prefix(input: &[u8]) -> Option<&[u8]> {
    if input.len() >= 4 { Some(&input[..4]) } else { None }
}
```

The first pass follows optimized MIR, including dependencies and drops.
It collects reachable assertions and panic calls. A chain shows
what the compiler could not rule out. It does not establish that any
particular input triggers it. The check uses the selected Cargo profile's
overflow and debug assertions, with aborting panics, optional UB
instrumentation disabled and optimized standard library MIR. The guarantee
assumes valid Rust, including the safety contracts of unsafe operations.

When MIR finds a panic path on an eligible local root, the driver emits
LLVM IR once for the crate at `-Copt-level=3`, retaining overflow and debug
checks. MIR success costs no second compilation. Both examples get this
proof by default, including under `--annotated-only`. Use `--no-llvm-proof`
to require a MIR proof. Remove the former `(llvm)` argument on `no_panic`
and the old `--llvm-proof`, `--deny-panic` and `--deny-impure` flags.

The driver follows calls from the exact local symbol. The LLVM result
covers that optimized build only. A report such as
`3 surviving traps: 2 bounds, 1 overflow` lists the optimized calls with
source locations and call chains, including inlined frames. Other classes
are `slice`, `div-by-zero`, `unwrap/expect`, `explicit-panic`, `alloc-capacity`
and `other`. Missing definitions, indirect calls and unrecognized symbols
leave the proof incomplete. MIR reports list possible traps separately.
Generic roots without a concrete instance and deferred calls through
function items, closures, futures, callback tables or vtables need a MIR
proof. Opaque operations also block discharge.

Unknown callbacks, foreign calls and assembly require an audit. Allocation
is strict too. `Vec::reserve` can panic on capacity overflow. Even
`try_reserve`, which returns allocation errors, can reach an opaque allocator.
The checker gives neither an implicit exemption for OOM. To trust a function
whose invariants were checked separately, use
`#[cfg_attr(rust_pure, allow(rust_pure::panic, reason = "validated by caller"))]`.
This covers only that body, independently of any purity audit.

### Decoder checks

The original MIR-only pilot used the equivalent of `--allow-impure --no-llvm-proof -- --locked --lib -p PACKAGE` on [moq](https://github.com/moq-dev/moq/commit/eecd03aef772ae26028dc05e01ec269ad996512a) with `--features _fuzz` and [rind](https://github.com/kixel-ai/rind/commit/185f97a4452d1ac4db8e32971e0357ed3e8442f6). All three refused. These are MIR witnesses, including deliberate harness assertions and constant shifts. No malformed input was shown to panic a production decoder.

- moq-net — QUIC width shift in coding/varint.rs:246, short input length increment in coding/decode.rs:249, announce counter in lite/compress.rs:80. Harness indexing, arithmetic, expect and assertions in fuzz.rs at 483, 1263, 1385, 1419, 1496, 1646, 1665, 1704 and 1771.
- kuic — transport parameter shift at transport_parameters.rs:554, skipped packet indexing and ACK increment at fuzz.rs:159 and 360, mux indexing at connection/mux/fuzz.rs:19, benchmark arithmetic and indexing at fuzz/bench.rs:63, 100, 117 and 144.
- rind — SPKI through ASN.1 length shift at high/asn1.rs:842, ECDSA through high/sec1.rs:60, SLH-DSA length mismatch at high/signature/slh_dsa.rs:102. PKCS#1, PKCS#8 and SPKI roots also reach entry counter increments at low/entry.rs:49 and 77. Agreement and ECDSA private key dispatch remain opaque at high/agreement.rs:157 and high/signature/ecdsa.rs:585.
