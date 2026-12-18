# [XL] Cross a mutable container as a reusable std.Vec, std.String, or std.BytesMut handle

## Goal

rust2-ffi exports a `&mut` of a `Vec<T>`, `String`, `Bytes`, `BytesMut`, or `Box<[u8]>`, and a
`&mut [T]` borrowing one, in every position (a sync call, an `async fn` or `Poll`, an
`Option<&mut>`, a callback, and a returned borrow tied to it) and in every binding, as a
runtime handle the caller makes once and reuses, instead of copying it in and writing it
back or refusing it. moq-net's `read_batch(&mut Vec<Frame>, max)` and
moq's eight `&mut` byte-buffer cursors export through it, and Rust's semantics hold: the
call or future borrows the handle exclusively, keeps its capacity, and leaves what it changed,
a cancelled future's partial changes included.

## Plan

Decided 2026-12-07 (maintainer, `/quest-run`): this quest no longer waits on the std packages' first registry publishes (rejected: keeping the std-packages epic as a blocker).

The [rs.* spike](/bench/ffi/rs.md) measured a handle against today's copy and writeback in
every `just ffi bench` binding: a fill of 100 items costs 1.4 to 7 times less as one handle
call in every managed binding, and 6 to 7 ns more in C and C++; reading the contents nears
a native list's price only through one bulk copy of a long vector (within 40% at 10,000
items, up to 2.4 times at 100), while a call per element costs 10 to 280 ns; and per-`T` glue costs about 15 KiB a library, for the two element types moq needs.

Decided 2026-11-29 (maintainer, [kixel-ai/rust2#1121](https://github.com/kixel-ai/rust2/pull/1121) pick):

- `&mut` of a container crosses as a reusable `rs.Vec<T>` (and `rs.String`, `rs.BytesMut`)
  handle in every position and every binding, including C and C++ sync calls (rejected:
  keep C and C++'s copy and writeback in sync calls), with `len`, `get`, `set`, `push`,
  `clear`, `to_vec`/`toNative`, `copy_into`, and `extend`.
- A container taken by value or returned stays the language's own list, string, or bytes,
  exposed behind uniform `rs.*` type aliases across every language (distinct from the `&mut`
  handle type) so bindings do not randomly mix `rs.*` and bare native types per language
  (rejected: also accept `rs.Vec` as a second signature; return handles everywhere). (Amended 2026-12-10 below.)
- Minimal per-`T` exports, emitted only for each `T` some export takes `&mut`; a type-erased
  element vtable only once an export's instances pass the [binding package size](/bench/ffi/README.md#package-sizes) budget.
- No record holds an `rs.*` handle, so no record needs disposal.
- Refuse a container handle owned by another `rust2` library at conversion via the existing owner vtable pointer check (`ffi/std/lib.rs:449-466`) so foreign handles never reach this library's allocator. *(Superseded 2026-12-15 below: establish library identity on `Object<T>` / handle conversion instead of reusing immutable-buffer `Owner::of`.)*
- Differential tests against native Rust in the api fixture: a future that pends after
  changing the value, then completes or is dropped; capacity kept across calls; a `&mut [T]`
  write visible in the vector.

Decided 2026-12-04 (maintainer, [kixel-ai/rust2#1322](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7415673950)):

- ✅ A `&mut` container borrows through [Ref and RefMut](/quest/m1/ffi-refs/README.md)'s rules: a `&mut Vec<T>` parameter takes a `RefMut<Vec<T>>`, which the owned `std.Vec<T>` handle makes with `.as_mut()`, a future holds it exclusively for its life, and a returned `&mut [T]` is a `RefMut<[T]>`; this quest keeps its handle types, per-`T` methods, and by-value rule, and builds no borrow machinery of its own (rejected: separate handle-borrow machinery).

Decided 2026-11-30 (maintainer, /quest-run):

- ✅ Name the runtime crate `rust2-std`, and name its binding packages and namespace after it (`@rust2/std`, `Rust2Std`, `std.Bytes`), so this quest's `rs.*` types are `std.*`, keeping `rs.` only as a short alias where `std` clashes, such as C++'s `std` namespace (rejected: `rust2-code`; keep `rust2-rs`; rename the Rust crate only).

Amended 2026-12-10 (maintainer, `/quest-plan` backlog audit):
- ✅ This quest is the sole owner of `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles (reconciled with values, which keeps shared `&Vec`/`&[u8]`/`&[T]`/`&Bytes` on strict `.as_ref()` except for [eligible synchronous shared inputs](/bench/ffi/views.md#parameter-rule) and skips parallel value-node handles for mutable containers), and drops the redundant `std.Bool`/`std.U32` primitive alias mandate (matching Go, Python, and Kotlin already landed on `main`).

Amended 2026-12-12 (maintainer, [kixel-ai/rust2#1133](https://github.com/kixel-ai/rust2/pull/1133) advisor): ✅ in TypeScript, a by-value or returned `Bytes`, inside a record, list, or enum too, is `@rust2/std`'s immutable `std.Bytes` as shipped in [kixel-ai/rust2#1722](https://github.com/kixel-ai/rust2/pull/1722), so a record may hold one; it needs no dispose, since the collector frees it.

Decided 2026-12-12 (maintainer, `/quest-plan`): ✅ in TypeScript, `std.Bytes` stays the immutable `bytes::Bytes` type, so the reusable handle a `&mut Bytes` crosses as is `std.BytesMut` (`rs.BytesMut` where `std` clashes), following `Ref`/`RefMut`: `Bytes` is to `BytesMut` as `Ref` is to `RefMut`, and `.as_mut()` makes the `RefMut<Bytes>` from it (rejected: `std.Bytes` for both the immutable value and the handle; `std.BytesRefMut`, which Kotlin's `FooRefMut` capability interfaces already mean as the `&mut self` methods of `Foo`).

Decided 2026-12-13 (maintainer, [PR #1717](https://github.com/kixel-ai/rust2/pull/1717#issuecomment-7674029534), splitting the finished `references` quest) *(superseded 2026-12-15 below)*: ✅ this quest also applies Rust's region constraints to every argument's type, since a borrow stored into an argument has no carrier until it lands. Today `&mut Vec<&'a T>` is refused, and an object taking a lifetime is `'static` in every signature, so `Slot<'a>::set(&self, &'a T)` is refused as lending C's borrow for `'static`. Once either crosses, record the lenders a stored borrow adds to the argument holding it, and hold them before the call releases its locks.

Decided 2026-12-15 (maintainer, `/quest-back` + pre-start `quest advise`): ✅ split stored argument borrows out into [stored argument borrows](/quest/m2/ffi-stored-arg-borrows.md) (keeping them refused with source spans here), establish library identity on `Object<T>` / handle conversion instead of reusing immutable-buffer `Owner::of`, and sequence this quest behind [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md) (which already requires values) (rejected: bundling stored argument borrows into `mut-containers.md` or starting ahead of `ffi-refs/values` and non-C native surfaces).

## Required

- [Native-feeling Ref and RefMut surfaces per binding](/quest/m1/ffi-native-surfaces/README.md) - migrates non-web bindings onto `std_ref` (via `ffi-refs/values`) before all-binding mutable container handles
- [TypeScript 7.0 core Ref/RefMut and ReadonlyBytes surface](/quest/m0/web/ts-surface.md) - migrates TypeScript onto `std_ref` before all-binding mutable container handles

## Related

- [Frame delivery](/quest/m2/frame-delivery.md) - `read_batch` waits on this
- [Binding package sizes](/bench/ffi/README.md#package-sizes) - the glue budget per-`T` exports spend
