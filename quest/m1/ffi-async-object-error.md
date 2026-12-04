# [S] Test an object error raised through a future in every binding

## Goal

Every binding lane that runs futures, Node and web included, tests a future whose `Result`
error is an object handle: it observes the pending-to-error completion, reads a portable
`io::ErrorKind`, passes the handle back to Rust by value and disposes of it normally.

## Plan

The api fixture raises object errors (`Box<Refusal>`, `Fault`, `IoError` from
[#1269](https://github.com/kixel-ai/rust2/pull/1269)) only from synchronous functions, so
no test covers `_poll` writing an error handle. `async fn ... -> std::io::Result<T>` is
the usual I/O shape in a facade.

Add an async fixture returning `std::io::Result<u32>`, with one successful completion as a
control. Check each lane beside `local_later`, using its leak checks where it has them.
Compare kinds, not OS messages.

## Closes

- [#1278](https://github.com/kixel-ai/rust2/issues/1278)
