# rust2-pure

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
