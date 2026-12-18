# [M] Free moved C handles and keep static fixture borrows valid

## Goal

The C `refs` fixture passes Memcheck without suppressions and still matches native Rust's transcript, drop order and borrow invalidation.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Fix ownership in the fixture. A move leaves a C handle shell to free, while a public `&'static mut` can outlive its holder.

Reproduce all five definite leaks with `valgrind --quiet --error-exitcode=99 --leak-check=full --errors-for-leak-kinds=definite,indirect target/tmp/rust2-ffi/api/api-test refs`. [The borrow fixtures](https://github.com/kixel-ai/rust2/pull/1717) introduced both sites. In `ffi/tests/api.c`, follow `add_book` for both leaves passed to `api_Shelf_tuck_ref`, the inner node and the spare meter. Save and free each shell after the move without dropping the payload twice.

In `ffi/fixtures/api/src/lib.rs`, replace `Moor::new`'s `Box::leak` with reachable, process-lifetime storage that lends a distinct stable flag exactly once per instance. Never reclaim or lend it again on handle close. Test simultaneous holders and an escaped flag, and retain the stale-borrow check after `reset`.

Compare `refs` against the native example and run `api_valgrind` through `just ffi sanitize`. Keep [the checked-view ABI](https://github.com/kixel-ai/rust2/pull/1968) separate. Its `refs()` also calls `views()`, so require both to pass the same leak check when present.

## Hosts

- linux - the scheduled sanitizer job and Memcheck

## Closes

- [#1976](https://github.com/kixel-ai/rust2/issues/1976)
