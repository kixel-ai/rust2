# rust2-pure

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
