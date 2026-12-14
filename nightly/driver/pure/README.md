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

A library or an independently selected binary helper passes **conditionally**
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
