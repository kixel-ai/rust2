# [S] Every binding copies the bytes a callback is lent in an inner option

## Goal

A callback lent an `Option<Option<Vec<u8>>>` (or deeper) copies the inner bytes in every binding, as [#1708](https://github.com/kixel-ai/rust2/pull/1708) made Swift do, so nothing keeps or shares a view of a buffer Rust frees when the call returns. Non-goals: changing how the C glue lends values.

## Plan

Found by [#1708](https://github.com/kixel-ai/rust2/pull/1708)'s review. The glue's `view` (`ffi/c/src/glue.rs`) lends every `Option` level above a buffer as a view with no owner, but a binding's lent lifting that only knows a top-level buffer or `Option` of one lifts the inner option as owned:

- Go: `lift_lent` in `ffi/src/go.rs` falls through to `lift`, as `Type::buffer()` is None for an option in an option, so `LiftBytes_` keeps a nil-owner view of 512 bytes or more in a lent batch: a callback keeping the bytes reads freed memory, and passing them back calls `owners().share(nil)`. Give it Swift's per-level lent recursion, ending in `lentBytesOption_`.
- Swift: `lift_lent` reached from `lift_option` for an `Option<Option<&[u8]>>` takes the spanned arm and wraps a `Swift.Span` in `Option<Bytes>`, which does not compile; lift that level with `Native.bytes(lentOption:)`, or refuse the signature with a source span if the glue does.
- Check Kotlin, Python, Node, and Web the same way.

Steps:

- Make the gate's `Option(Option(Bytes))` draw bytes past Go's 512-byte copy threshold (or add a long-bytes shape), and see Go fail before the fix.
- Fix each binding's lent lifting by type, keeping that shape as the regression test.
