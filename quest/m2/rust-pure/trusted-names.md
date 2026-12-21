# [S] rust2-pure trusts definitions, not names

## Goal

`rust2-pure` trusts a foreign function or intrinsic only by what defines it, and accepts `try_reserve` as unable to panic.

## Plan

Three rules in `nightly/driver/pure/src/verify.rs` are wrong today:

- **Foreign functions by name (unsound).** `allowed` (`:308`) accepts any import called `log`, `round`, `pow` and so on, so a crate's own C function with such a name counts as pure. The errno accessors (`:99`) are matched the same way. Trust these names only when the sysroot's crates declare them. A crate's own declaration needs an audit with a reason.
- **Every intrinsic (unsound if one is added).** `InstanceKind::Intrinsic(_) => {}` (`:626`) accepts them all. Move `leaf.rs`'s allowlist (`nightly/extract/src/leaf.rs:289`) into `rust2-driver` for both, and fail on an unknown one by name.
- **The allocator (too strict).** Every import fails the panic check (`:103`), so freeing memory blocks a proof: it alone stopped `Decoder::varint` and `Decoder::bytes` in the [decoder pilot](/nightly/driver/pure/README.md#decoder-checks). With no custom global allocator in the crate graph, treat allocation, reallocation and deallocation as unable to panic, as `leaf.rs` does for deallocation. Follow a custom allocator's own methods. Running out of memory aborts rather than panics, so document it as outside the guarantee.

`try_reserve` then passes, while `reserve` and `push` still report capacity overflow. It is the only fallible growth on stable `Vec` and `String`: `try_with_capacity` and `push_within_capacity` are still unstable.

Verify with fixtures for a foreign `log`, an unlisted intrinsic, a drop of a `Vec`, `try_reserve`, and a custom allocator that panics. Rerun the 29 decoder roots and update the README's results.
