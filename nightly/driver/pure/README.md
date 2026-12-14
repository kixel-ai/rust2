# rust2-pure

Check whether Rust code can reach I/O, clocks, OS randomness or other host
calls. The driver runs Cargo for the host with a MIR sysroot, following calls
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

The default (`--deny-impure`) checks public library APIs and binary entry
points. A public re-export exposes the dependency's public methods and
associated functions as independent roots. For example, a crate consisting
of `pub use std::time::Instant as Clock;` fails at that export because
`Clock::now` reads the host clock. A private import adds no root.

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

## Generic roots

Crate-wide checking includes public generic functions. For example, when
`decode_quic<R: bytes::Buf>` calls `R::chunk`, the library cannot know which
implementation the caller will supply. The report marks the pass as
**conditional**, lists the call with its source span, and states the
obligation, “pure if `R: Buf` is pure.”

The checker still follows every call it can resolve, including calls through
other generic functions. A foreign I/O call in a helper fails the check even
if the same root also has obligations. Checking a concrete caller resolves
the trait call and checks the selected implementation, including its callees.
An implementation that does I/O fails at that point.

## Function pointers

A call through a function pointer must have a proven-pure target. If the
target is unknown, the checker refuses the call at its source span. Only
type parameters can introduce caller obligations.

For example, reading the length of a borrowed `Bytes` leaves its owner
alone. Dropping an owned `Bytes` can call an arbitrary destructor through
its vtable, even when the caller and callee agree on the concrete type.
This includes error paths such as rejecting an oversized datagram.

## Panic boundary

Purity checks argument evaluation and explicit I/O up to the panic runtime.
For example, `Vec::with_capacity(n)` can panic on capacity overflow. That
possibility alone does not make the allocation impure. In contrast,
`panic!("{}", read_clock())` must pass the purity check for `read_clock()`
because Rust calls it before entering the panic runtime.

The guarantee excludes panic handling, including the handoff from
`panic_fmt` to `panic_impl`, the standard handler and user hooks. A hook
can write to stderr even when the checked code passes. Rejecting reachable
panic paths is the separate [no-panic check](/quest/m1/rust-pure/no-panic.md).
