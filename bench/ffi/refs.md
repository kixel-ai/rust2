# Ref, RefMut, and lazy iterators

A design for runtime-checked `Ref<T>` (`&T`), `RefMut<T>` (`&mut T`), and lazy borrowing
iterators in rust2-ffi, the rules that make it match Rust's borrow checker, and what it
costs against today's runtime and the `DRAINED` iterator collection. Measured 2026-12-04
on an AMD Ryzen 9 5900XT (32 threads) at rust2 `be7fb8ab`, Rust 1.98.1, pinned to one core
at a 1-minute load average of 13 to 23: each number is the median of 3 runs, each the
median of 7 rounds, so read the tables for ratios rather than absolute cost.

## Method

No `Ref<T>` exists yet, so a model stands in for the runtime: the `refs-spike` crate in
[`be7fb8ab`](https://github.com/kixel-ai/rust2/commit/be7fb8abf59a8d3781469b41778c0ba1d459c0ff)
(`bench/ffi/refs/`, removed after; [kixel-ai/rust2#1322](https://github.com/kixel-ai/rust2/pull/1322)'s
first commit), which mounts the runtime's own
[`borrow.rs`](/ffi/std/borrow.rs) for its locks and adds lender nodes, `Ref`,
`RefMut`, and a borrowing-struct handle for iterators and guards. Each glue function in it
stands in for what the exporter would generate for one signature shape, such as
`fn f<'a>(&'a A, &'a B) -> &'a C`.

- **Semantics:** 20 scenario tests each run a binding's sequence of calls and check the model
  accepts what Rust's borrow checker accepts and fails where it refuses, the Rust program
  each mirrors in its comment, across threads where the rule concerns them. Two mutations
  of the model, dropping the `&self` use that ends a `&mut` loan and skipping the check
  of a reborrow's parent, fail 4 and 2 of them.
- **Cost:** `cargo run --release --bin bench` times each glue call in Rust against
  rust2-std's `Object` today, and a lazy iterator per item against `DRAINED`'s collect.
  The binding's crossing per call is [rs.md](rs.md)'s, measured in every binding; this
  spike adds no binding programs, so the binding rows below are projections from it.

The model never reclaims a node and takes a general, unoptimized path for a borrow of two
or more roots: the rows that exercise either are marked.

## The design

Every lender, an owned handle or a `RefMut`, is a **node**: a borrow lock (today's
`Borrow`) and a state word, a 63-bit epoch beside a `LENT_MUT` bit (51 bits in the runtime,
which counts the uses in progress through a loan in the same word). Nodes live in type-stable
memory, never returned to the allocator, so a node's address stays a node's and its epoch
says whose. A **`Ref<T>`** is a plain value: the referent's pointer (and length, for `str`
and `[T]`) and, for each lender
its lifetime names, the lender's node, its epoch then, and whether the lender was lent
shared or mutably. A **`RefMut<T>`** is the referent's pointer and a node of its own, which
names its lenders the same way and is the lender of whatever is reborrowed from it. Neither
holds a lock between calls, and neither needs a free.

Each use locks the borrow's roots for the call alone and checks every lender's epoch up
the chain, failing with `STD_STATUS_OUTLIVED` where a lender moved on. Rust's NLL rules
fall out of when the epoch moves, and each lock's mode follows the referent's own `Sync`,
not its lender's, since a `Sync` lender such as a `Mutex<T>` lends a `T` that may not be:

| event on a lender | lock for the call | its state |
|---|---|---|
| a `&self` call | shared, or on one thread for a value that is not `Sync` | ends a `&mut` loan: if `LENT_MUT`, bump and clear it |
| a `&mut self` call | exclusive | bump |
| a move out, or a close | taken | bump, and the value drops |
| a call returning `&'a T` lent from it | shared | the `Ref` records the epoch |
| a call returning `&'a mut T`, or `&'a T` through a `&'a mut` parameter | exclusive | bump, set `LENT_MUT`, the borrow records the epoch |
| a use of a `Ref` | its roots shared, or on one thread for a referent that is not `Sync` | none |
| a `&self` call through a `RefMut` | its roots shared, or on one thread for a referent that is not `Sync` | ends a `&mut` reborrowed from the `RefMut` |
| a `&mut self` call through a `RefMut` | its roots exclusive | bumps the `RefMut`'s own node, not its lender's |

So a `RefMut` lives until its lender is used directly or lent mutably again, as under NLL,
while calls through it change only its own node, which keeps its siblings, such as
`iter_mut`'s earlier items, valid. A `Ref` stays valid across `&self` calls on its lender,
and a `&'a T` returned through a `&'a mut` parameter keeps the lender mutably lent, as Rust
keeps it, so a direct `&self` call ends it.

**Lenders by lifetime.** The generator maps each lifetime of a return to the arguments
whose lifetimes outlive it, as rustc's region constraints say, and the return's borrow
names their lenders: an owned handle or a `RefMut` names itself, and a `Ref` its own
lenders, since `&T` is `Copy` and a `&'a T` lent from it lives for `'a` whatever becomes of
it. A `RefMut` passed on is reborrowed, so it names itself. A `'static` lifetime names
none. A borrow of more lenders than a value carries inline names one join node, whose
only state is its lenders'.

**Borrowing structs**, returned by value and holding a borrow between calls, such as an
iterator or a guard, are owned handles that keep a lender set per lifetime they hold, and
are `Send` exactly when Rust says (answer 4). Each call on one checks its lenders as a
`Ref` does, and one without drop glue holds no lock between calls. One with drop glue
(`needs_drop`) also holds its lenders locked for its whole life, shared, or exclusively for
a `&mut` lender or one that is not `Sync`, released after its `Drop` runs, so its `Drop`
never meets a changed or freed lender: today's `Object::close` drops a value its lent
handles still point into, which only their epoch check makes safe. Its items borrow
through that hold instead of locking the root again, so Rust's
`let a = it.next().unwrap(); *a = 1; it.next();` works, under three invariants:

- **Lock mode.** A call on an item takes the struct's hold shared for a `Sync` referent,
  and on one thread or exclusively for one that is not, so two `Ref<Cell<u32>>` items, or
  an item and `it.next()`, cannot race across threads. A `RefMut` item's own node still
  locks exclusively, so passing one `RefMut` as both arguments of `swap(a, a)` fails.
  An item that is a `Ref` of a `!Sync` referent also stays on the thread that made it,
  as any such `Ref` does (answer 1).
- **Closing keeps the epoch.** Releasing the life lock neither bumps the root's epoch nor
  clears `LENT_MUT`, so `let a = it.next(); drop(it); use(a);` works until the root itself
  is next used.
- **Atomic handoff.** The hold is counted per lender: the struct keeps each of its
  lenders' holds, and each item with drop glue of its own, such as a guard whose `Drop`
  writes its element, keeps only the holds of the lenders its own lifetimes name, so a
  filter borrowed for `'a` closes once the iterator drops while a guard of `'b` entries
  lives on. Each lender's hold is released once the last of its keepers drops. Until
  then every item borrows through it, so two
  guards outliving their iterator never contend for the root. An item falls back to
  locking that root directly in one atomic step with its hold's release, so no item runs
  during the struct's `Drop` or an item's. The loom model below covers it.

Such a struct, unlike a `Ref`, holds a lock between calls, so a binding whose collector finalizes it late keeps its lender locked until then,
and a caller closes it deterministically (`use`, `with`, `defer`) to free the lender at once.

## Results

### One call, in Rust (ns)

| case | today's runtime | model |
|---|---|---|
| `&self` call on an owned handle | 3.6 | 3.8 |
| `&mut self` call on an owned handle | 4.6 | 4.3 |
| make a borrow (`&self -> &Entry`): today a lent handle made and freed, the model a `Ref` value | 20.4 | 11.6 |
| `&self` call on that borrow, one lender | 11.5 | 11.2 |
| `&self` call on a `Ref` lent from a `Ref` | a chain of lent handles, not timed | 11.3 |
| `&self` call on a `Ref` of two lenders (general path) | refused | 47.0 |
| make a `RefMut` (`&mut self -> &mut Entry`), allocating its node (never reclaimed) | refused | 100.1 |
| `&mut self` call through a `RefMut` | refused | 14.2 |
| `&self` call through a `RefMut` | refused | 19.4 |
| `&mut self` call through a `RefMut` reborrowed from a `RefMut` | refused | 19.2 |

### A filter keeping every other entry, per item yielded, in Rust (ns)

| case | N=4 | N=16 | N=100 |
|---|---|---|---|
| today, `DRAINED`: collect, cloning each `&Entry` | 23.2 | 18.2 | 23.9 |
| lazy: `next()` lending a `Ref<Entry>`, until `None` | 106.9 | 51.6 | 38.0 |
| lazy: as above, reading `id` through each `Ref` | 111.8 | 59.4 | 44.3 |
| lazy: `next()` copying a `Copy` item | 82.1 | 32.7 | 17.9 |
| lazy: `iter_mut().step_by(2)` lending a `RefMut<Entry>` (a node each) | 192.1 | 134.9 | 122.6 |

The lazy rows include making and closing the iterator's handle, 2 items at N=4.

### What a binding adds

A lazy `next()` is one checked call per item, and the iterator one handle. rs.md's
per-element `get(i)` at N=100 is such a call, returning a `u32`, and its N=10 rows put a
handle's creation and free at 40 to 1,050 ns. A `Ref` crosses as a struct of four words
where today's lent handle is an object with a finalizer or `close`, so a `Ref` costs a
binding no handle at all.

| per item, ns | C | C++ | Kotlin | Python | Swift | Go | Dart | C# | Node (wasm) | Node-API | Chromium | Firefox | Hermes |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| one checked call (rs.md, `get(i)`, N=100) | 12 | 11 | 26 | 76 | 10 | 41 | 27 | 21 | 39 | 38 | 34 | 55 | 205 |
| a returned list's element (rs.md, `u32`, N=100) | 0.29 | 0.42 | 0.96 | 5.1 | 0.45 | 1.6 | 1.0 | 3.9 | 6.8 | 7.9 | 11 | 5.0 | 56 |

So a lazy iterator of small `Copy` items costs 3 to 41 times a returned list per item,
one crossing each. A full pass over a catalog of 16 tracks is 17 crossings and one
handle: about 1 µs in Kotlin, 2 µs in Python, and 5 µs in Hermes, the slowest. For records holding text, a
returned list lifts every field of every item, which rs.md's batch rows put at 57 to
1,000 ns a record in the managed bindings, while a `Ref<Entry>` lifts only the fields the
caller reads. Laziness is semantics rather than speed: `DRAINED` runs a filter's predicate
on items no caller asked for, so its cost can't be weighed against a correct path.

## Answers to the spike's questions

1. **Epoch-checked `Ref<T>` and `RefMut<T>` are sound for any `T`.** A `Ref` is a
   pointer and lenders, so a record, an enum, an object, `str` and slices (as fat
   pointers), a container, and a `!Clone` type all lend alike: `&NonClone` and `&str` cross
   in the tests with no clone. Multi-argument borrows union their lenders, through a join
   node past the inline ones (the tests check two and three). `RefMut` follows NLL as the
   table above says, a call through it holds its roots exclusively for that call alone and
   ends no sibling, and a direct use during it fails with `Exclusive` without ending it. A
   `Ref` or `RefMut` holds no lock between calls, so a collector that finalizes one late,
   or never, leaks no lock, and none needs a free but one `.as_ref()` made from a native
   value, which owns its copy (answer 2). An owned value that is not `Sync` is held on
   the calling thread for each call alone, so Go's goroutines, Dart's and Node's acting
   threads (`rust2_std::thread`), and any thread hop between calls work, while two threads
   inside calls at once fail with `Thread`; a `RefMut`'s exclusive lock needs only `Send`.
   A `Ref` of a `!Sync` referent is `!Send` in Rust, though, and stays on the thread that
   made it, recorded in a node of its own as a `RefMut`'s is: a use from another thread
   runs there through `_homed` dispatch, or fails with `Thread` on a thread the caller
   owns. Its lender's lock cannot stand in, since two lenders may lend one aliased
   referent, as two objects returning one leaked `&'static Cell<u32>` do. Such a node
   costs only `Cell`- and `RefCell`-holding referents, and dies with its lender like any
   other; a borrow with no lender, such as a `&'static Cell<u32>` a getter returns on
   every call, reuses one home node per thread instead, invalidated when that thread
   exits, so repeated calls allocate nothing.
   What the implementation must still prove:
   - **Reclaiming nodes.** A `RefMut` or join node is dead once a lender moved on; the
     runtime frees it to a free list then. Its state word's one 63-bit epoch is bumped on
     every invalidation and again on reuse, so a value naming a reused node fails with
     `Outlived` by the same check each use makes after locking: no separate generation,
     which a 32-bit field beside the epoch could wrap. A join node is reachable from each of
     its lenders, so whichever lender's bump frees it takes it through an atomic ownership
     flag or a refcount, and two lenders bumping at once cannot free it twice. A node lives at most until its own lender's next bump
     or close, a `RefMut`'s for one reborrowed from it, so a long-lived `RefMut` reborrowed
     every frame frees each child at its next `&mut` call, while `iter_mut` over a million
     items holds a million nodes until then. That protocol, and a borrowing struct's
     handoff above, want a loom model beside `ffi/tests/borrow.rs`.
   - **A value's size.** The model's `Ref` is 64 bytes, two lenders inline; the runtime's
     is one four-word `#[repr(C)]` `std_ref` for every borrow: the pointer, a length (for
     `str` and `[T]`, unused otherwise), one lender's node, and its epoch with the kind in
     its low bit, with a join node for two or more lenders. Every common C ABI already
     passes a value over 16 bytes through memory, so the fourth word costs a sized borrow
     little over three, and one type serves every borrow. In C it is
     `struct std_ref { const void *ptr; size_t len; void *node; uint64_t epoch_and_kind; }`,
     whose epoch stays 64 bits on every target: 32 bytes on 64-bit targets and 24 on
     wasm32, so each binding takes its size and offsets from the target's C ABI rather
     than from a word count.
   - **Owned handles' nodes.** A `Ref` names its lender's node, which must outlive the
     handle, so an `Object`'s borrow state moves into a node of the slab, freed with a
     epoch bump when the handle is.

2. **Signatures and the `Copy` boundary.** No target checks a borrow's lifetime at compile
   time today: Swift 6.4 accepts a `~Escapable` result tied to a borrow only behind
   `-enable-experimental-feature Lifetimes` (tested), and C++'s `[[clang::lifetimebound]]`
   only warns. So every binding returns `Ref<T>` for `&T` and `RefMut<T>` for `&mut T`, and
   takes them the same strict way:
   - A `&T` parameter takes one concrete type, `Ref<T>`, and a `&mut T` parameter
     `RefMut<T>`, in every binding: no union in TypeScript or Python, no interface in Go or
     Dart, and no overload or implicit conversion in C++, Swift, Kotlin, or C#. A caller
     passes an owned object through `.as_ref()` or `.as_mut()`, as C passes `<T>_as_ref`;
     a `RefMut<T>` to a `&T` parameter through its own `.as_ref()`, Rust's reborrow `&*m`,
     which keeps its lender and epoch; and text through `std.Str`'s `.as_ref()`. In C,
     both are one `std_ref` type. One signature per method avoids the `3^k` overloads of
     accepting three forms in each of `k` borrowed parameters, and keeps Go's value
     `Ref`s off the heap, where an interface would move them.
   - A record, bytes, or a list, which cross as the language's own values, take the same
     strict `Ref<T>` or `RefMut<T>`: its `.as_ref()` or `.as_mut()` copies the native
     value once into a Rust-owned value with a node, which the caller frees with `close`
     or a finalizer, as it does a handle. That `Ref` may be passed to any number of calls,
     and a `Ref` Rust returned passes to the next call with no copy. A `&mut T` mutates
     the Rust-side value, which the caller reads back explicitly, such as with
     `.clone()` or `.to_vec()`: nothing is written back implicitly. A one-off call
     therefore allocates, the accepted cost of one rule for every `&T`. A native list's
     `.as_mut()` makes exactly [mut-containers](/quest/m1/ffi-rs/mut-containers.md)'s
     `std.Vec<T>`. Only a value holding no handle copies: a list or record holding object
     handles converts by an explicit consuming conversion that moves each handle in, so a
     moved handle then fails with `STD_STATUS_MOVED`, and no object is cloned implicitly.
     A list of `Ref<T>` that converts into a Rust-owned `Vec<&T>` names the union of its
     elements' lenders, through a join node, and is a borrowing struct under the rules
     above, so an element whose lender has closed fails with `Outlived`. A consuming
     conversion reserves all handles before committing any moves. A failed reservation
     leaves every live handle usable. How a borrow a later call stores into such a value
     adds its lender remains open in [ffi-stored-arg-borrows](/quest/m2/ffi-stored-arg-borrows.md).
   - Receivers are the exception, auto-ref'd as in Rust: an owned `T`, a `Ref<T>`, and a
     `RefMut<T>` each expose `T`'s `&self` methods directly, and an owned `T` and a
     `RefMut<T>` its `&mut self` methods.
   - In C, every borrowed parameter and receiver takes a `std_ref`. `.as_ref()` of an
     owned object makes one with a null lender: the pointer is the handle itself, checked
     as the handle on each call, so it lives exactly as the handle does: after `_drop` a
     call fails with `STD_STATUS_MOVED`, and after `_free` it dangles as the handle does.
     [`std.Str`](/ffi/README.md#typescript-web) has a node like any owned handle, so
     its `.as_ref()` passes its pointer and length with that node and epoch, and a
     returned borrow of the `&str`, as in `fn echo(s: &str) -> &str`, names it and fails
     with `Outlived` once the `std.Str` is released.
   - `.clone()` exists on a `Ref<T>` only where `T: Clone`, runs Rust's `Clone`, and
     returns an owned `T`: a record's native value or an object's handle. A `Ref<Record>`
     reads a `Copy + 'static` field as its value and any other as a `Ref` of it.
   - A sized `Copy + 'static` `T` never becomes a `Ref`: a `&T` parameter passes the value
     and a returned `&T` is copied out. Such a type holds no `UnsafeCell` and no borrow,
     so it cannot change while shared and lends nothing, and only an address can tell the
     copy apart: an export comparing two `&u32` with `ptr::eq` sees two places where
     Rust's caller may have passed one, the one observable difference this rule accepts.
     A `Copy` type holding a borrow, such as `struct View<'a>(&'a Foo)`, is a `Ref`, since
     its copy would carry an unchecked borrow. The copy is for `&T` alone: a `&mut T` of
     a `Copy + 'static` type is a `RefMut<T>`, made with `.as_mut()` as a native value's
     is, and written back by nothing.
   - Because a `Ref` is a value, one may sit inside what a call returns, such as
     `Option<(&A, &B)>` or `Vec<&T>`, which today's lent handles refuse.
   - Text, bytes, and slices are strict `Ref`s: `str` and `[T]` are not `Copy`, even of a
     `Copy` `T`, so a returned `&str`, `&[u8]`, or `&[T]` is a `Ref<str>`, `Ref<[u8]>`, or
     `Ref<[T]>`, and the caller copies it explicitly with Rust's own `.to_string()` or
     `.to_vec()`, which return what a returned `String` or `Vec<T>` maps to today. Every
     getter returning one, such as moq's `Path::as_str`, changes shape in every binding,
     from today's copied buffer to a `Ref`, and such a parameter also takes a `Ref`, as any
     `&T` one does. A copy would hold the same bytes while Rust lets the borrow live, but
     the maintainer kept the epic's "`Copy` only" rule rather than widen it to these shapes.

3. **Lazy iterators on top.** A returned iterator is a borrowing-struct handle, and
   `next()` is a `&mut self` call on it that holds its lenders for the call. An owned item
   moves out, `()`, `Option<T>`, `Result<T, E>`, and a `!Clone` value alike (tested). A
   `&'a T` item is a `Ref<T>` naming the lenders of `'a` alone, and a `&'a mut T` a
   `RefMut<T>`, so items stay valid across later `next()` calls and after the iterator
   closes (`max_by`-style, and `iter_mut`'s disjoint items, tested), and after an input
   whose lifetime they do not name is closed: a filter's receiver borrowed for `'a`
   while its `&'b Entry` items name only the entries, where the iterator's own next call
   then fails (tested). A `Guard<'a>` item is itself a borrowing-struct handle. Nothing
   invalidates per step, as `Iterator` cannot lend from the step. No `collect()` is
   synthesized, and a predicate runs only on the items `next()` reached (tested). The
   cost is the tables' above, per item in Rust: 38 to 107 ns lending a `Ref`, 123 to 192
   lending a `RefMut`, and 18 to 82 copying a `Copy` item, where `DRAINED` costs 18 to 24,
   and one crossing an item in the binding. A struct with drop glue lends its items
   through its life lock, under the three invariants of "Borrowing structs" above, so its
   own items never wait for it to close.

4. **Borrowing structs on `Send + !Sync` lenders.** Decided: **Rust's own `Send`**,
   superseding round 1's "`Send` modulo the lender". A borrowing struct is `Send` exactly
   when Rust says, so one holding a `&'a X` of a `!Sync` `X` is not, and lives on its home
   thread through the `_homed` dispatch [ffi/README.md](/ffi/README.md) gives every value
   that is not `Send`, the api fixture's `Draft` among them. One without drop glue holds no
   lock on its lender between calls, so the lender stays usable from other threads
   between `next()` calls, and no `BORROW_HOMES` is needed. One with drop glue holds its
   lenders for its life as "Borrowing structs" above says. Nothing new is refused.

   Rejected:

   - (a) **`Send` modulo the lender**, round 1's pick, reading each shared borrow of a
     lender's lifetime as exclusive: the lock guards only what came from the lender, and
     a leaked `&'static Cell<u32>` shrunk to a `&'a Cell<u32>` field passes the rule, so two
     such structs from different lenders, moved to two threads, race on it.
   - **MIR provenance** of each `'a` field: it makes a public ABI fact, a `_homed` twin or
     Swift's `Sendable`, depend on private constructor bodies and the build profile.
   - **A list of std iterators** trusted to borrow only their lender: unsound, since
     `slice::Iter<'a, Cell<u32>>` over a leaked static slice is covariant in `'a`.
   - (b) **Scoped callbacks** (`with_iter(|it| ...)`) hold the borrow for the callback
     alone: an iterator could never be kept, returned, or awaited across, each scope
     costs a callback crossing, and an agent writing a caller gets a shape no binding uses
     elsewhere. It saves only the `Send` analysis.
   - (c) **Refusing them** with a source span keeps today's refusals of borrowing structs
     on `!Sync` lenders, including iterators over `Cell` or `RefCell` collections.

   The [`!Sync` future lender fix](https://github.com/kixel-ai/rust2/pull/1320) takes a
   lighter hold for a `Sync` view than the drop-glue rule above: each use of a view lent
   through a `!Sync` lender, a future's included, pins that lender, which any number of
   views share from any thread, beside shared borrows of the lender on any one thread,
   while an exclusive borrow, move, or close of the lender is refused, so polling or
   dropping the future on another thread, where Rust's `Send` lets it move, never
   shares the lender across two.

5. **Reconciliation with `ffi-rs`.**
   - [Mutable containers](/quest/m1/ffi-rs/mut-containers.md): its `std.Vec<T>`,
     `std.String`, and `std.BytesMut` are owned handles of `Vec<T>`, `String`, and `Bytes`,
     and a `&mut Vec<T>` parameter takes a `RefMut<Vec<T>>`, which the owned handle makes
     with `.as_mut()`, through `RefMut`'s rules, in a sync call, a future (a borrowing struct with drop glue, holding it
     exclusively, as `borrow_mut_arc` does today, so a cancelled future's changes stay in
     the handle), an `Option<&mut>`, or a callback; a returned `&mut [T]` borrowing one is
     a `RefMut<[T]>`. So that quest keeps its handle types, their per-`T` methods, and its
     by-value rule, and drops any borrow machinery of its own.
   - [Value gaps](https://github.com/kixel-ai/rust2/pull/1519): a `&mut self` method of an all-`pub`
     record keeps writing back the caller's copy in a sync call whose borrow does not
     escape, which is exact, since the caller's copy is the place it mutates; a record
     reached through a `RefMut<Record>` is mutated in place. A `&mut self` method of a
     native record returning a borrow of it has no Rust-side place to lend from and stays
     refused.
   - **ABI.** `Ref` and `RefMut` add a four-word `#[repr(C)]` `std_ref` value to rust2-std, every
     borrowed parameter and receiver's one C shape, and nodes replace `Object::lent`,
     `Lender`, and `Object::lender_local` outright, leaving no second lending path, since
     no binding package depends on rust2-std yet. The new item changes
     [`abi.txt`](/ffi/std/abi.txt), so the crate's ABI number and minor version
     move as [`tests/abi.rs`](/ffi/tests/abi.rs) requires. The status codes stay
     (`Outlived`, `Exclusive`, `Borrowed`, `Thread`, `Lent`).

## Decisions

The maintainer settled the spike's picks in
[kixel-ai/rust2#1322](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7415673950):

1. `Ref<T>` and `RefMut<T>` are values over type-stable lender nodes (rejected: handles, as
   today's lent `Object` is).
2. A returned `&str`, `&[u8]`, or `&[T]` of a `Copy` `T` is a strict `Ref`, copied
   explicitly by the caller, and the epic's "`Copy` only" automatic-copy rule stays
   (rejected: copying them into the language's own string, bytes, or array).
3. Borrowing structs on a `Send + !Sync` lender are `Send` modulo the lender (rejected:
   scoped callbacks; refusal). Superseded by round 2's decision 3 below.
4. Every borrowed parameter and receiver takes one C `std_ref`, an owned handle passing a
   null lender (rejected: a `_ref` entry point per method). Round 2's decision 2 below
   makes it four words.
5. Nodes replace today's lending outright, with no parallel path, and the version and ABI
   number follow the crate's rule (rejected: both paths under ABI 1 until a later bump).
6. The Rust-side measurement and rs.md projection suffice (rejected: per-binding iterator
   programs before implementation).
7. mut-containers borrows through `RefMut`'s rules and requires references, while
   value-gaps keeps write-back for a record's non-escaping `&mut self` (rejected:
   mut-containers keeping its own handle borrows).

The maintainer settled round 2, raised by the first review, in
[kixel-ai/rust2#1322](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7421236525)
and its [addendum](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7421239740):

1. A borrowing struct's items borrow through its life lock, under the three invariants in
   "Borrowing structs" (rejected: refusing such structs; a loud runtime limit). Round 3's
   decision 3 moves the fallback from the struct's close to the counted hold's release.
2. One uniform four-word `std_ref` (`ptr`, `len`, `node`, `epoch_and_kind`) with one
   63-bit epoch bumped on invalidation and reuse, and join nodes reclaimed atomically
   (rejected: a separate `std_slice_ref`; separate generation and epoch fields).
3. Rust's own `Send` for every borrowing struct, superseding round 1's decision 3
   (rejected: `Send` modulo the lender; MIR provenance; a std-iterator list).
4. Automatic copying stays, for sized `Copy + 'static` types only, with address identity
   documented as its one observable difference (rejected: a strict `Ref` for every borrow).
5. `&T` and `&mut T` parameters are strict `Ref` / `RefMut` in every binding, passed
   through `.as_ref()` / `.as_mut()` and `std.Str.as_ref()`, while receivers auto-ref
   (rejected: unions, interfaces, overloads, and implicit conversions).

The maintainer settled round 3, raised by the second review, in
[kixel-ai/rust2#1322](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7421616851):

1. A `&T` / `&mut T` parameter of a record, bytes, or a list is a strict `Ref` / `RefMut`
   too, made once by `.as_ref()` / `.as_mut()` copying into a Rust-owned value with a
   node that the caller frees, with no implicit write-back (rejected: passing native
   values directly with copy-in and write-back).
2. A `Ref` of a `!Sync` referent stays on the thread that made it, through `_homed`
   dispatch (rejected: provenance-based thread hops; refusal).
3. A borrowing struct's hold is counted, kept by the struct and each item with drop glue
   of its own, and released after the last drops, which moves the atomic fallback from
   the struct's close to the hold's release (rejected: refusing such items).
4. `std.Str` has a node like any owned handle, so a returned borrow of a `&str` parameter
   names it (rejected: refusing such exports). This supersedes round 2's call-scoped
   null-lender `std_ref` for `std.Str`.

The maintainer settled round 4, raised by the third review, in
[kixel-ai/rust2#1322](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7423749205),
and closed the spike: a later edge case goes to
the [ffi-refs](/quest/m1/ffi-refs/README.md) quest it concerns as an open question unless it shows the
design unsound.

1. A borrowing struct's hold is counted per lender, and each item keeps only the lenders
   its own lifetimes name (rejected: one count per struct).
2. A borrow with no lender of a `!Sync` value reuses one home node per thread, invalidated
   when the thread exits (rejected: a node per `Ref`, growing without bound).
3. A list or record holding object handles converts by an explicit consuming conversion
   that moves each handle in, and `.as_ref()` copies only values holding no handle
   (rejected: cloning `Clone` handles in `.as_ref()`).
4. A `Vec<&T>` converted from `Ref`s names the union of its elements' lenders and follows
   the borrowing-struct rules (rejected: refusing `.as_ref()` on lists of `Ref`s).
