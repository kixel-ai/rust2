# rust2-ffi

A stable Rust CLI that exports a crate's `pub` API as a C ABI and a C header, with no
attributes in the Rust source. It runs a separate nightly rustc driver, `rust2-extract`.
Every language's generator but Python's builds on the C ABI.

It targets facades written for the exporter's mapping rules. A stock crate's
whole public API is not generally exportable: generic and borrow signatures can
be refused, and the census also lists API items left out by those rules.
[Writing a facade](FACADE.md) goes from a crate to a facade with no refusals, and says
what each refusal asks you to change.

```bash
rust2-ffi (--out dir | --census dir | --api file) [--manifest-path Cargo.toml] [--target triple]... [--with file]... [--with-default file]... [--import api.json]... [--baseline api.json | --no-baseline] [-- cargo args]
nix run github:kixel-ai/rust2/<rev>#ffi -- --out ffi   # pinned to a revision, under the caller's cargo
```

It runs `cargo check` on the package for each `--target`
or else the host, whatever cargo's config names, under the release profile unless the cargo
args pick another. It enables all features unless the caller passes
`--features`, `-F`, or `--no-default-features`. The check uses
the front end it shares with [rust2-ts](../nightly/ts/README.md) in [`nightly/driver/`](../nightly/driver).
By default Cargo runs `rust2-extract` as `RUSTC_WORKSPACE_WRAPPER` for the workspace's
own crates and as `RUSTC` for every other crate, which it compiles as rustc would.
So a compiler cache in `RUSTC_WRAPPER`, as
mbx's Cargo shim sets, serves every crate the workspace does not own, and every crate of
its own the export does not analyze, which the wrapper hands back to `RUSTC_WRAPPER` as cargo
would run a crate outside the workspace: each carries on its
command line the target's rustflags, from wherever cargo reads them, then the export's own
in `CARGO_ENCODED_RUSTFLAGS`, which cargo passes no build script or proc macro
([the export's cache](../bench/ffi/README.md#the-exports-cache)). Rustflags
past 32,000 bytes, which no environment variable holds on every platform, fail the export:
put them in an argfile, `@<path>`. A build
script's probe of the compiler, as `rustversion` and `autocfg` make,
runs the `rustc` cargo resolved, the one the glue builds with, with the target's rustflags
but not the export's, rather than the exporter's
nightly: an item a build script enables on nightly alone is exported only when that `rustc`
is a nightly. The package is the facade: once rustc has checked its library, it walks every `pub` item
reachable from the crate root, following `pub use` re-exports of other crates' items and
modules, and exports it by fixed rules, or refuses it with a compile error at its span.
So a facade such as moq-ffi exports several crates into one library by re-exporting what
it ships; a type a signature names that no path from its root reaches exports by its
public path in its own crate ([Rules](#rules)). The prefix of every C name
is the library's crate name, Cargo's `[lib] name`, which defaults to the package's name in
snake case, without its leading and trailing `_`s and keeping one `_` of each run, since C
reserves every global name starting with `_` and C++ every name holding `__`; a name left
starting with no letter, such as `__`, fails the export. `--out` writes a crate of `extern "C"` functions over the facade, which depends on its runtime,
[`rust2-std`](#the-runtime-crate) from crates.io, the header in `include/<prefix>.h`, and `exports.txt`, each C function the crate
exports, then the features any of which builds it, if any (`web` only for wasm32). C and C++ require `cargo build --features c`, which makes a
static and a shared library for those targets alone: its build script refuses another, on
which an item the target compiles would be missing, or one it leaves out left over. So a
`cfg`-gated item works on its targets and on no other ([Targets](#targets)), and the
layouts, `usize` included, are the target's the crate builds for. It builds `--locked` against the `Cargo.lock` written beside
the manifest: the facade's, with what the crate adds of its own resolved in. If that moves
any package the exports build with from the version the check resolved, the export fails.
Its manifest declares the facade's `rust-version`, raised to the runtime's. That crate enables the facade's features as the check did;
the release builder can also forward explicit `--features <dependency>/<feature>`
selections when staging a reduced API with `--api`. It resolves them as the check did,
wherever it is built: its manifest carries, as a `[patch]`, each patch or `[replace]` cargo applied
to what the library builds with on any platform, read off cargo's resolution, wherever
it was declared (the manifest, cargo's config, `--config`, or the environment), keyed by
its source's URL.
A `[replace]` from the source it replaces, which no `[patch]` can carry, is an error.
Beside the C header, `include/<prefix>.hpp` holds the same API in C++, over a header per crate,
`kotlin/<prefix>.kt` holds it in Kotlin, with `kotlin/<prefix>_2.kt` and on for an API too
large for one file's class, over JNI functions the crate builds with
`--features kotlin`, beside `kotlin/rust2/std/`, the `rust2.std` package's sources it imports
and `FastNative.kt`, an annotation a build may need with it, and
`kotlin/<prefix>.pro` the R8 and ProGuard rules an app that shrinks it needs.
`python/<prefix>.py` holds it in Python, over a CPython
extension the crate builds with `--features python`, `swift/<prefix>.swift` holds it in
Swift, over the C header as a clang module, and `go/` holds it in Go, a package per crate
over the C ABI through cgo. When `wasm32-wasip1` is among
the targets, `web/` holds it in TypeScript for the web, ES modules over the `.wasm` the
crate builds with `--target wasm32-wasip1 --features web`, and when any 64-bit
little-endian target is, `node/` holds ES modules and declarations for Node, Bun, and
Deno over a native Node-API addon the crate builds with `--features node`.
An export again rewrites only the files whose content changed, and removes from
`include/<prefix>/`, `include/rust2/`, `go/`, `web/`, and `node/` but Node's addon,
`node/<prefix>.node`, which the consumer stages there, only what it no longer writes, so a
build of an unchanged export stays fresh. In `python/packages/`, `swift/packages/`,
`kotlin/packages/` and `default/` it removes only obsolete generated files, keeps
handwritten siblings and refuses conflicting destinations or symlinks before cleanup. An export whose bindings are generated from what the last one into the
same directory had, as after an edit inside a function body, which moves only spans, generates
none of them again: it keeps a record of each file it wrote in the check's target directory,
and once each is still as written, writes only `api.json` again. A baseline check, or a
target directory emptied, generates every file. The crate's version, `0.0.0+<hash>`, hashes its Rust sources and
manifest, so exports that differ build apart in a target directory they share.

It reads no config: the package is in the current directory unless `--manifest-path` says
where, and an item the rules cannot export fails the export at its span. Nothing leaves an
item out but the source itself: `#[doc(hidden)]`, or a `cfg` that leaves it out of a build.
Hiding an item is no way past a refusal, since it takes the item out of the crate's API: an
item C cannot take needs a new rule, or a signature C can.

## Rules

Every `pub` item reachable from the facade's root, by its shortest path, is exported or
refused. `#[doc(hidden)]` items are no part of the API and are left out; type aliases
export nothing of their own. A re-export of the standard library's item is refused, since
its types map by role. A `pub use` of a whole crate, as in `pub use rustls;` or
`pub use web_transport_proto as proto;`, is refused once at that `pub use`, since it puts
every release of that crate in the facade's API; a glob of its root, `pub use dep::*;`,
re-exports its items instead, which export.

A type an export's signature names that no path from the root reaches, as moq-net's
`dial_tcp` returns kio's `Pending`, exports by its shortest public path in its own crate,
`<prefix>::<crate>::<path>`, through that crate's modules and re-exports, with what its own
signatures name in turn. This holds whether or not the facade re-exports anything else of
that crate. The glue depends on that crate directly, as the facade resolves it; a crate
another of its name shares, the facade's root names, or another registry serves is not
reached. A crate only signatures reach keeps the roles of one no export is: its error in a
`Result` crosses as its message, and its type behind an `Arc` as an opaque handle, refused
bare. std's `io::Error` is the exception, crossing whole as `<prefix>_IoError` wherever it
appears, as the table says. Its errors, the types implementing `std::error::Error`, are never reached, so an
exported error holding one is an object, as it was. A type it cannot reach, such as one no
public path names, or an error taken by value, is held by value as an opaque handle instead.

| Rust | C |
| --- | --- |
| a struct whose fields are all `pub`, not `#[non_exhaustive]`, which map, with no `Drop` of its own | a record: a struct, copied across; a `&mut self` method takes a pointer to the caller's copy and writes it back, one in a future or returning a `Result` refused, since a language raising the error would lose the change, one returning a borrow of it refused too, and one of a record holding a handle, whose handle C would hold twice |
| an enum with variants whose fields map, with no `Drop` of its own | a C enum without fields, or a struct of a tag and a union; a `&mut self` method writes back as a record's does, refused as a record's is |
| any other type that is `Copy` and `Send`, with no padding under any order of its fields, such as moq's `stats::Traffic` | an opaque value: a struct of its bytes, copied across, which only Rust makes, reads, or changes; its `pub` fields are a getter and a setter, and a `&mut self` method writes back the caller's copy alone, as a record's and an enum's does, one returning a future or a `Result` refused, since a language raising the error would lose the change; one no export returns is left out, since C could never make one |
| any other type | an object: an opaque handle to an `Arc`, freed with `_free`; one that is `Copy`, such as std's `Instant`, whose padding a `rustc` may place anywhere, is copied out of its handle where Rust takes it by value, and a closure neither takes nor returns one by value; one that is not `Send`, such as kio's `clock::Entered`, stays on the thread that made it, as [the C ABI](#the-c-abi)'s threads say |
| a type whose only generic parameters are lifetimes, such as `Path<'a>` | an object holding its `'static` form |
| a generic type, at each instance it infers | that instance as any other type, with each method whose impl and own bounds it meets; any other instance is refused |
| a `pub` field of an object or opaque value | a getter returning a copy, and a setter assigning in place, as `x.field = value` does; a `repr(packed)` struct's field that may lie unaligned, which rustc lets no reference point at, is copied out if `Copy`, else read unaligned into a `ManuallyDrop`, which the struct still owns and drops, so one that must be lent instead, a field that is not `Clone`, is refused unless aligned within the packing, as is one holding an atomic or `Cell` inline, whose unaligned copy would race a write through `&self` |
| a `pub` trait | a callback interface: a table of C functions and their data; a trait C cannot implement, such as one with a blanket impl, an associated type, or a supertrait but a marker, is left out, since C never passes one, and a signature taking one from C is refused |
| a type parameter or `impl` bounded by `Fn`, `FnMut`, or `FnOnce` alone, taking what a callback takes, objects by reference, or opaque values, and returning a scalar, a `String`, an opaque value or an owned `Send` record, with `Option` allowed only around an opaque value or a record and `Result<_, String>` allowed around any return | a C function and its `void *` data; one a lifetime bound or the return lets outlive the call, as kio's `clock::drive` and a spawned task's are, adds a `free` Rust calls once it drops it; a closure of any other signature is refused |
| a type parameter or `impl` taken by value and bounded by `Future` or `IntoFuture`, whose output no bound fixes and nothing but the returned output names, as kio's `clock::timeout` takes | `<prefix>_payload_future`: a future C implements of a `<prefix>_payload`, its own data, the function releasing it, and a tag Rust only carries, which tells its producer's payloads from others' before data is read, which Rust takes as `Pin<Box<dyn Future<Output = Box<dyn Any + Send + Sync>> + Send>>` and hands back where the function returns that output. Every binding carries any output through it as a generic input, its value or its error: TypeScript's through `<prefix>_payload_future_from`, which makes one of a `std_foreign_future` whose own data, once ready, is the payload, tagged with its poll |
| one whose every bound `Pin<Box<dyn Future<Output = ()> + Send>>` meets otherwise, or taken as `Pin<&mut F>` by a poll, as kio's `Waiter::poll_future` takes | `std_foreign_future`: a future of `()` C implements, which Rust takes as that type, or which the future the poll makes owns and pins; a boxed future of another output is the next row's, but a poll's pinned loan of one is refused |
| one whose output a bound fixes to a type other than `()`, or `Pin<Box<dyn Future<Output = T> + Send>>`, as `impl Future<Output = Result<Frame, Error>>` | `<prefix>_<output>_future`: a future C implements of that output, named for it as `<prefix>_u32_future` or `<prefix>_result_Point_Error_future`, apart for each Rust type, so `Vec<u8>`'s is `<prefix>_vec_u8_future` and `Bytes`'s `<prefix>_bytes_future`, which Rust takes as that boxed future. Its `poll` is lent a `<prefix>_<output>_slot *`, and sets the output through `<prefix>_<output>_slot_set(slot, value)`, or a `Result`'s error through `<prefix>_<output>_slot_fail(slot, error)`, each taking its value as a parameter taken by value is, so every binding lowers it as it lowers an argument: a `()` value is no parameter, as `<prefix>_result_unit_Error_slot_set(slot)` takes none, and a value holding a handle adds a last `std_status *`, as a function taking one does, where null aborts on a failed check. An output holding a borrow, a future, a callback, a closure, a reader, or another crate's type a handle holds is refused, since C cannot hand it over or the glue cannot name it, as is one that is not `Send`, which the binding's thread makes and the polling thread takes, and such a future a callback's method takes |
| a type parameter or `impl` bounded by `Read` and `Seek` alone, behind `&mut`, which no lifetime bound or return lets outlive the call, as moq-mux's `container::mp4::repair` takes | `std_foreign_reader`: a `read` and a `seek` C implements and their data, lent for the call; any other reader is refused |
| `fn` and inherent `pub` methods | functions named through their type |
| an object's `Deref` to an exported type, followed as far as the chain reaches | the target's `pub` methods and fields, a record's too, on the object, as auto-deref finds them: a method the object or a nearer target has, exported or not, hides a method, and a field a field; a `&mut self` method or a setter only while every `Deref` on the way is a `DerefMut`; and the census names each by the object's path |
| a `()` parameter of a function, not of a callback's method | nothing: C passes no argument for it |
| `Result<T, E>` | `bool f(..., T *out, E *err)`; an `E` of another crate that implements `Display`, such as `anyhow::Error`, is `String`, its message, but std's `io::Error`, which crosses whole as `<prefix>_IoError`; a `()` error, as once_cell's `race::OnceBool::set` returns, writes nothing, `bool f(..., T *out)`, and each binding raises or returns its runtime's unit error for it |
| `Result<T, E>` inside another type, or as a parameter | `<prefix>_result_<T>_<E>`: `ok`, its `value` if ok, else its `error`, the other zeroed; a `()` side is left out; of references only returned |
| a returned tuple `(A, B)` | one out pointer each: `void f(..., A *out0, B *out1)` |
| a tuple inside another type, or as a field or parameter | `<prefix>_tuple_<A>_<B>`: a struct of fields `_0`, `_1`, and so on; of references only returned |
| `async fn`, or a return that implements `Future` | a future: `f` makes it, `f_poll` polls it, `f_future_free` drops it, and `f_start` makes it and polls it once, returning a handle only if it pends; a function that is not `async` runs at the call, as in Rust, and when its future borrows the arguments, the future owns them as an `async fn`'s does, holding each in place until it drops |
| a function returning `Poll<T>` that polls through a `&Context`, a `&mut Context`, or a reference to an object exactly one associated function makes from a `Waker` alone, of a type with no generic parameters, such as kio's `Waiter`, which may be the method's own `&self`, as `Waiter::poll_future`'s is | a future of `T`, as an `async fn`'s: each poll calls the function again with the poll's context, or with an object made from its waker and kept until the next poll, so what it registers stays registered; each other parameter taken by value must be `Copy`; a method polling through its own `&self` is a function without one |
| `poll_x`, when `x` exports as a future | left out: the future is its poll |
| `bool`, integers but 128-bit, floats, `char` | `bool`, `<stdint.h>` types, `float`, `double`, a `uint32_t` code point |
| `u128`, `i128` | `std_u128`: its low and high 64 bits, an `i128`'s two's complement |
| `NonZero<T>` of an integer | `T`, or `std_u128` for a 128-bit one, in every binding but Swift, whose runtime `NonZero<T>` holds no zero; a zero passed in aborts in C; C++'s `rs::non_zero<T>`, Go's `std.NonZero[T]`, `std.NonZeroU128`, and `std.NonZeroI128`, Python's `NonZero`, Kotlin's `NonZeroU8` through `NonZeroISize`, `NonZeroU128`, and `NonZeroI128`, and TypeScript's `std.NonZero<T>` hold no zero, checked as they are made. Its option and list are its own, `<prefix>_option_non_zero_<T>` beside `T`'s |
| `[u8; N]` | `<prefix>_array_u8_<N>`: a struct of its `N` bytes, `items`, copied across; an empty one is refused |
| `[T; N]` of any other `T` | `Vec<T>` of its `N` items; taken, a binding checks its length where it converts, unless its own type holds it, as C++'s and Go's arrays do, and C's wrong length aborts; of references only returned |
| [Interned inputs](#interned-inputs) of `&str` or `&[u8]` | `std_static_str` or `std_static_bytes`, borrowed for each call |
| Other `&str`, `String`, `&[u8]`, `Vec<u8>`, `bytes::Bytes` | `std_buf`: an owned buffer returned; passed in, a view, or a buffer Rust returned, which Rust takes back without a copy unless it sits behind a pointer or in an array; `<prefix>_buf_clone` shares one the caller keeps, which a `Vec<u8>`, `String`, or `PathBuf` parameter then copies, since only a sole owner's allocation becomes a `Vec` |
| `&Path`, `PathBuf` | `std_buf` of the path's bytes as the OS holds them: on Unix any, on Windows WTF-8, which holds a name that is not UTF-16, else UTF-8 |
| `Duration` | `std_duration`: its seconds and nanoseconds; a billion nanoseconds or more passed in aborts |
| `SocketAddrV4`, `SocketAddrV6` | `std_socket_addr_v4`, `std_socket_addr_v6`: its IP, port, and for IPv6 its flow label and scope, so each holds its family alone |
| `SocketAddr` | `std_socket_addr`: `v6`, and a union `addr` of the two |
| `Ipv4Addr`, `Ipv6Addr` | `std_ipv4_addr`, `std_ipv6_addr`: its bytes in network order |
| `IpAddr` | `std_ip_addr`: `v6`, and a union `ip` of the two |
| `url::Url` | an object `<prefix>_Url`, made by `<prefix>_Url_parse`, which fails with the parse error's message, and printed by `_to_string` |
| `Arc<T>` of an exported `Send` and `Sync` object, as a parameter or a return | the object's handle: returned, a handle sharing the `Arc`, which refuses `&mut self` and moves with a lent status; taken, a lent handle, whose `Arc` Rust clones, or into whose new `Arc` an owned handle's value moves, spending it; inside a value C passes, it is refused |
| `Arc<T>` of another crate's `Send` and `Sync` type that no other rule maps, such as `Arc<rustls::ServerConfig>`, or `Arc<dyn Trait>` and `&'static dyn Trait` of another crate's trait without generic arguments, whose auto traits are `Send` and `Sync` but those the trait implies, borrowing nothing C lends, as rustls's `Arc<dyn ResolvesServerCert>` | an opaque object named by `T`'s crate and name, such as `<prefix>_rustls_ServerConfig`, with `_clone` and `_free` and none of `T`'s API: it only passes back to Rust |
| another crate's `Send` and `Sync` type taken or returned by value or lent, with no type parameters, that no other rule maps, that is no iterator or future, and that is not reached by its public path, such as one only a `#[doc(hidden)]` module names, or a standard library type no other rule maps, such as `num::ParseIntError`, named by its full path, `<prefix>_std_num_ParseIntError` | an opaque object named as the `Arc` form is, with `_free` and none of `T`'s API, holding the value: Rust takes it back by value, or borrows it; a type also named behind an `Arc` is that form, and refused by value |
| a type implementing `PartialEq` and `Hash` | beside `<T>_eq`, `uint64_t <T>_hash`, its `Hash` through std's hasher with its fixed keys, so equal values hash alike in every binding |
| a type implementing `PartialOrd` with itself | `int8_t <T>_partial_cmp(a, b)`: -1, 0, or 1 as `a` is less than, equal to, or greater than `b`, or 2 when the two are unordered; with `Ord`, `int8_t <T>_cmp(a, b)` too, -1, 0, or 1. Every binding's `<` and its kin call `_partial_cmp`, as Rust's do, and its total order, where it has one, `_cmp` |
| `std::time::Instant` | an object `<prefix>_Instant`, which only Rust makes, copied into each call that takes it and compared by `_eq` and ordered by `_cmp`, with none of its methods |
| `std::io::Error` | an object `<prefix>_IoError`, which only Rust makes, and Rust takes back or borrows whole: its `kind`, its `raw_os_error`, an `int32_t` the OS reported if any, and its message and `Debug` text; none of its other methods |
| `std::io::ErrorKind` | an opaque value `<prefix>_IoErrorKind`, which only Rust makes, compared by `_eq`, ordered by `_cmp`, and named by its `Debug` text, as `NotFound`, which tells every kind apart, or its message |
| `tracing::Level` | `<prefix>_Level`: a C enum of its five levels, `ERROR` (0) to `TRACE` (4), numbered in tracing's `Ord`, the more verbose after the less, so every language's own order of it agrees with Rust's |
| `tracing::level_filters::LevelFilter` | `Option<tracing::Level>`, whose `None` is `OFF` |
| `serde_json::Value` | an object `<prefix>_Json`, made by `<prefix>_Json_parse` from JSON text, which fails with serde_json's message, and read back by `_to_text`; its contents are the caller's JSON library's to read |
| `Vec<T>`, `&[T]`, and `Box<[T]>` of any other `T` | `<prefix>_vec_<T>`: an array of `T`'s C values, viewed passed in and owned returned, a slice as a clone; of references only returned; a boxed slice of bytes is refused |
| `BTreeSet<T>`, `BTreeMap<K, V>`, and `serde_json::Map` | as `Vec<T>`, `Vec<(K, V)>`, and `Vec<(String, serde_json::Value)>`: its items in order, from which Rust builds it, keeping the last of a key |
| `HashSet<T>` and `HashMap<K, V>` of std's `RandomState`, `VecDeque<T>`, `BinaryHeap<T>`, and smallvec's `SmallVec<[T; N]>` | as `Vec<T>` and `Vec<(K, V)>`: a hash collection's or a heap's items in no promised order; a hash collection of another hasher is refused |
| a returned iterator, such as `slice::Iter` or an `impl Iterator`, that no other rule maps, outside a future, made of core's and alloc's iterators over a slice, string, `Option`, `Result`, or collection, or serde_json's `map::Iter`, `IntoIter`, `Keys`, or `Values`, through `rev`, `chain`, `flatten`, `fuse`, `enumerate`, `peekable`, `copied`, `cloned`, or `filter`, with no trait object inside; a closure or function inside, such as `filter`'s predicate or `split`'s pattern, must drop nothing, and a `filter` only items whose drop runs nothing | what `collect::<Vec<_>>()` makes of it: every item, taken at the call, so a closure inside runs on every item, not only those a caller stopping early would reach |
| a returned `impl Trait`, or one a returned future outputs or a collected iterator yields, other than that future or iterator itself, whose hidden type is an object | that object's handle, which keeps the `impl Trait` itself, so every lifetime it captures must be `'static`: one capturing a borrow, as `impl Clone + '_` does, is refused, and `+ use<>` captures none; one hiding any other type, such as an `Option`, is refused, since the glue cannot name it |
| `Waker`, taken by value | `std_waker`, as a future's poll takes it |
| a returned `Waker` or `&Waker`, or a returned `Context`, which is only a waker lent for a call | `std_waker` of a clone of the waker, or the context's: the caller's, to wake through Rust and drop once |
| `&Context` or `&mut Context` of a function returning no `Poll` and no future | `std_waker`, which the context is made of for the call |
| `Range<T>`, `Bound<T>` of an integer | `<prefix>_range_<T>`, `<prefix>_bound_<T>`: a `std_bound` kind and a value |
| `impl RangeBounds<T>` of an integer | `<prefix>_bounds_<T>`: its start and end bounds |
| `Option<T>` | a null handle or buffer, or `<prefix>_option_<T>` |
| `Option<Option<T>>` | `<prefix>_option_option_<T>`: the outer option's struct of the inner's, which a binding holds as a nullable of its runtime's `Option<T>`; one holding a reference taken is refused |
| a `pub const` | a `#define` if a `bool` or integer, else a function returning it |
| `impl Into<X>`, `impl AsRef<X>`, or a bound implying one, as a supertrait does | `X`, or `&X` and then `String` or `Vec<T>` where `X` is `str` or `[T]` |
| `impl Into<X>`, where `X` does not map | what a `From` implementation into `X` takes: a source parameter by its bounds as above, so `impl<B: Into<Bytes>> From<B> for Timed<Bytes>` takes `Bytes`, and by each `Into<Y>` whose `Y` does not map, what converts into `Y` in turn, each `Y` once and refusing a chain longer than the crate's recursion limit; any other source as it is, so `impl<'a, V> From<&'a V> for Timed<&'a V>` takes `&V`. Two sources C passes as one buffer, such as `String` and `Vec<u8>`, are refused, unless they are forms of one value, as `&str` and `String` are |
| `impl IntoIterator<Item = X>`, where `X` is no type parameter | `Vec<X>`, or `&[Y]` where `X` is `&Y` |
| `impl io::Read`, not bounded by `Seek` | `&[u8]` |
| `impl Iterator<Item = X>` taken | `Vec<X>`, whose items Rust iterates; for `X` of `&str` or `&[u8]`, an array of buffers C lends for the call; an iterator of other references, or one a future or a callback takes, is refused |
| another type parameter | `serde_json::Value` for a serde `Serialize`, `Deserialize`, or `Deserializer` bound, as a derived `deserialize` takes, else the first of `String`, `Bytes`, and `Vec<u8>` meeting its bounds, or a foreign implementation of its one exported trait; else an instance of the function at each type the exports implement a trait bounding it for, through a blanket impl at each type implementing what the impl requires, as `&X` where that meets its bounds too and no bound, its own or one a supertrait implies, makes it outlive the call, so C keeps its handle, and, as an argument of a generic type, at each argument of an instance that meets its bounds and makes each generic type the signature names an instance |
| a const parameter of a function | an instance of the function at each value an instance of a generic type the signature passes it to has there, where each generic type the signature then names is an instance |
| a const argument | a `bool` or an integer below 128 bits; any other is refused |

A generic type infers the instances it exports at, with no config: the one at its
defaults, if each type and const parameter has one, as `frame::Buffer` at `N = 8`; the
one each inherent impl is of, such as `impl Pair<u32>`; each choice, for each parameter,
among its default and the types the exports implement a trait bounding it for, one of
the exports', which are `()`, a primitive, `String`, or an exported type or an instance
of one, such as `impl Seed<u64> for Wrap<u32>`; and each instance a signature, `pub`
field, or constant names at any choice its bounds allow, whether or not the rest of it
maps, which may name more. Inference finishes before any type is mapped, so mapping
never adds an instance. An instance that holds an instance of a type inside it, such as
`Cell<Cell<u8>>`, is refused, as it could name ever deeper ones.

A field holding a reference, as `&'a mut ClientConfig` in rustls's
`DangerousClientConfig` is, is read through it, lent where it is not `Clone`, and has no
setter, since no borrow C holds outlives a call. A returned `Cow<'_, str>` or
`Cow<'_, [T]>` for supported fixed-width numeric elements crosses as an owned
string or vector, a copy C would make of a borrow
anyway; a `Cow` anywhere else is refused, as C would hand Rust its form. A future owns
its output before it ends, so it may return a `Cow` only on its own, in an `Option`, or
as a tuple's element, and an error's only as `Cow<str>`, whose message crosses. Another crate's
type that only refused items name, as `std::net::TcpListener` in moq-tokio's
`server::Streams` is, is one no export returns, so those items are left out with it.

A record or enum holds only values and `Copy` handles: one with a field that does not map,
or that holds itself, is an object instead, and the census lists it. Go, Kotlin, Python, Swift and TypeScript
use checked borrows where the C ABI provides them. In legacy calls a borrowed return is
returned as a clone, so it must be `Clone`, and a handle in it is a new handle to the
clone, but for an object a `&self` method of an object returns borrowed from its receiver
alone, or an object's `pub` field holds, bare or as an `Option`'s `Some`, through a `Box` too: that one, if not `Clone`, is a lent handle, which holds its receiver and checks it
on each use, on one thread at a time where the receiver is not `Sync`. Any other borrow of an object that is not `Clone`, as of two arguments or through `&mut`, requires a checked C entry point,
so bindings without that support refuse it. A handle outlives every call, so every lifetime an
object takes is `'static`, as is every lifetime that must outlive one; any other lifetime
is the call's. A signature may not lend C's borrow for one that is `'static`, but for a
`&str` or `&[u8]`, which Rust interns, nor return an object that borrows, but for an
exclusive lend: a `&mut self` method of an object returning an object, bare or as a
`Result`'s `Ok`, that borrows the receiver's lifetime alone and is not `Copy`, as a lock's
guard does, which its handle holds with the receiver's exclusive borrow; a copy would
carry the borrow past it. Each of its `Clone`, `PartialEq`, `Hash`, `PartialOrd`, `Ord`,
`Debug`, `Display`, `Deref`, and `DerefMut` must hold at every lifetime, as the binding calls them on the
`'static` form, and its `Deref` target must name no lifetime. So must each of the
method's own bounds naming the receiver's lifetime, as the binding's lend gives the call a
borrow of any lifetime. A parameter is a reference
only at its top or as `Some` of an `Option`, lent as the reference alone is, so
`Option<&T>` is a null or borrowed handle, a null or viewed buffer, or an option of a
value, and not inside a `Box` or any other type. A `&mut` of a value, but a `str` or a
slice, is in and out, and not inside an `Option`, a callback, or a future, nor borrowed
by what the call returns; a `&mut` of another crate's `Arc` is refused. Only a bare
returned `&Object` is lent, never one inside what a call returns nor its error. What C could never hold, an
object no export C can call returns or lends to a closure, a generic type no export
instantiates, a type parameter bounded by another crate's trait no type C holds implements,
and whatever takes one, is left out and listed in the census. Everything
else is refused, and the census counts why.

An object's method `next` of `&self` or `&mut self`, taking nothing else, whose future
outputs `Option<T>` or `Result<Option<T>, E>`, such as moq's `announce::Consumer::next`, is
a stream: beside the method, each binding but C and C++ iterates it in its language's own
protocol, calling `next` once per item until it yields `None` or an error, which ends the
iteration with that error, thrown or, in Go and on the web, its last item. Swift's
`AsyncSequence` takes only a copyable element, so there a stream of a noncopyable object keeps
`next` alone. The adapter reads no item ahead, so a loop left early leaves the
next item to the next call, and cancelling the iteration drops the pending `next`'s
future, as dropping it in Rust would: it loses an item only where that future does when
dropped, as one that is not cancel-safe does. C++ keeps the method alone, since it has no
asynchronous iteration of its own: `std::generator` is synchronous, so a loop
`co_await`s each `next`.

## Targets

One binding serves every target its package ships to, such as one Kotlin file for each
Android ABI and the desktops, though their APIs differ by `cfg`. Each `--target` is
checked in turn, and the binding holds every item any of them has. On each target, every
item that target compiles works exactly, and no other does:

- A function, method, or constructor only some targets have is declared everywhere. On
  another target, the library defines it to fail, and the binding checks the library's
  target before calling it, raising the language's own error, as for a closed object:
  `UnsupportedOperationException` in Kotlin, `NotImplementedError` in Python, a
  `CheckError` thrown in Swift, and an error matching `errors.ErrUnsupported` returned in Go.
  C and C++ abort with the message. A type's std traits
  are its methods here, and its `Default` a constructor, except where the language's own
  protocol cannot fail: Swift traps in a member a protocol requires, such as `description`
  or `==`, and Go's `String` and `GoString` return the error's text.
- So does a variant only some targets have, when a value holding it crosses into a target
  without it, except that Swift traps and Go panics, as a value's conversion there returns
  no error. A record's fields cross whole, so one whose fields differ between targets is
  refused, as below.
- A type only some targets have is declared everywhere, and only those targets' items
  make or take it.
- A constant only some targets have exists only there. A binding compiled for each target
  declares it under the language's own condition on the target it compiles for, the fewest
  of its pointer width, architecture, system, and Apple simulator or Mac Catalyst that tell
  those targets apart from the binding's others: C's and C++'s `#if UINTPTR_MAX ==
  0xFFFFFFFFFFFFFFFFu` for a 64-bit one, Swift's `#if arch(x86_64)`, and a Go file of its own
  under a `//go:build` constraint, or none in a package that links no target with it. One
  those cannot tell apart, such as a constant only glibc's Linux has beside musl's, is
  refused at its span. A binding serving its targets at run time reads it through the same
  check of the library's target as a function: a Kotlin
  property that throws, and a Python attribute that raises and that `import *` leaves out.
  Neither is a compile-time constant, so a constant expression, such as a Kotlin
  annotation's argument, cannot use it. Node's package, which compiles each constant into
  its TypeScript, refuses one only some of its targets have.
- An item whose definition differs between two targets, such as a function whose
  signature does, a record with a field only one has, a plain enum whose variant has
  another value, or a constant of another value, is refused at its span, with a note at the other's, naming both targets.

The crate's build script sets `cfg(rust2_ffi_target = "<triple>")` for the target it
builds for, which gates each item, and refuses a target it was not exported for. It sets
`cfg(rust2_ffi_proven)` only under the profile the check proved [leaves](#python) under,
by the `PROFILE`, `OPT_LEVEL`, and debug assertions cargo tells it and the profile's
directory above its `OUT_DIR`, whose per-package overrides are then the check's, since
the glue carries the workspace's profiles. `test` and `debug` (which newer cargos define,
inheriting `dev`) share `dev`'s directory, and `bench` `release`'s, so where the
manifest sets anything of `test`'s, `debug`'s, or `bench`'s own beyond the `inherits`
cargo gives it, no build in that directory is proven. It also compares `DEBUG`, which the
crate's debug info sets, and the target's `cfg`s cargo gives it as `CARGO_CFG_*`, less the
crate's features, debug assertions, `proc_macro`, and `rust2_ffi_c_abi`, which only marks
the glue's exports: the check records them as cargo's `rustc` prints them for cargo's own
query, whose crate types drop a target's default `crt-static` as cargo's build scripts see
it, under the check's `RUSTFLAGS`, and again acting as a stable release, which lists no
unstable `cfg` or target feature, so a stable build of a nightly's export is proven too.
A `-C target-cpu`, `-C target-feature`, or other `--cfg` the check did not have makes the
build unproven. So does any `CARGO_PROFILE_<NAME>_OPT_LEVEL`, `_DEBUG`, `_DEBUG_ASSERTIONS`, or
`_BUILD_OVERRIDE_DEBUG_ASSERTIONS` of the profile or one it inherits from, set apart from the
check's environment, which would change another crate's build, or of another profile that
shares its directory (`bench` beside `release`, `test` and `debug` beside `dev`) set at all. The crate's `PROVEN` also needs the check's panic
strategy, which a build script cannot see, and its debug assertions, which `RUSTFLAGS`
may set apart from the profile. The guard misses two things. One is a package override or
`build-override` that cargo's config files or a `--config` set, which a build script cannot
see: build with the export's config. The other is the compiler: the export proves facts from
its pinned nightly's std, and the library builds with its own toolchain's. The
[drift test](#tests) compares the two for the stable release this repository pins, and
no other. A build
under another profile may run code the proof never saw, such as a body under
`cfg(debug_assertions)`, so each binding ignores the MIR proofs in that build.
Python releases the GIL and checks for a waiting event loop as usual. Kotlin calls
the plain native method. In a proven build Python skips the loop lookup for
`no_foreign_callback` calls unless the glue may drain thread-bound drops, release
a loan, convert a box or clone a borrowed non-scalar result. It keeps the GIL for leaves and for `trivial_drop` handles with no possible lender or thread affinity.
Even a handle with no Rust destructor needs deallocation, so a custom global allocator
anywhere in the crate graph disables the latter proof.
`<prefix>_target()` returns the library's target as its index among the header's,
listed in its comment, which each binding reads once when it loads.

A target's check may need its own C toolchain, as moq's `aws-lc-sys` and `ring` do even
for a check, which only its own host may have. `--api file` writes one target's API, with
the spans of its items, instead of exporting; an export elsewhere adds it with
`--with file`, as though it had checked that target too. Both must check the same
package from the same sources. The generated manifest enables common features on
every target and each target's additional features in its own dependency table.
A staged span's file is relative
to the workspace's root or cargo's home, so a checkout at another path keeps it, and is
dropped for the other target's span where the file differs.

### Crate families

Export the facade once for the whole family. The C umbrella also splits into
`include/<prefix>/<crate>.h` headers sharing `rt.h`. Each package exposes its
own items and uses the same handles as its siblings. Swift, Kotlin, Python and
the web binding write the per-crate entry points under their respective
`packages/` directories: `web/packages/<crate>/index.ts` re-exports the crate's
items from `web/`'s own modules, so every crate shares one module, its memory
and handles, `load()` and `unload()`.
The [release builder](release/README.md#crate-families) assembles the packages.

For separate roots, export the lower crate first, then pass its output
as `--import lower/api.json` when exporting its dependent. Repeat for other
owners. The exporter resolves each imported package in the upper crate's Cargo
graph, creates a family facade under the output directory, and checks the lower
contract against the unified export. A changed signature fails the import.

`--with-default file` pairs a staged reduced API with its full target. The
generated `default/Cargo.toml` compiles only the available items at the same
indices and with the same contract hash as the full build. The merged
`api.json` records this availability as a separate `<triple>@default` bit.
The release builder preserves shared features when staging that API.

## The API lock

Each export writes its API, merged across every target it serves, to `api.json` in `--out`,
with the staged API and each binding's name table. Commit that file beside the package's
`Cargo.toml` to check it automatically on future exports. With no file there, the first export
needs no baseline. Use `--baseline file` to check a different baseline instead. A break fails
the export before it writes the bindings, with an error at each affected item:

- an item removed, or no longer on one of the baseline's targets, and a target the baseline
  serves that the export does not;
- a function's receiver, parameter, return, error, or asyncness changed, a constant's type
  changed or whether it is on every target, which changes how a binding declares it, a trait method added or changed, or a trait impl such as `Clone` dropped;
- a record's or variant's field added, removed, moved, or of another type, a variant
  removed or of another value or, in an enum with fields, at another place, which is its C
  tag, one added to an enum another crate matches exhaustively, and an enum gaining its
  first variant with fields or losing its last, which changes it between a C enum and a
  struct;
- a type's handle no longer checked at run time, which takes away its `_drop`, and,
  against a baseline exported before every call taking a handle took a `status` (its
  `api.json` lacks `"rules"`), a type no export checked then, each of whose calls gains one
  and throws in Swift, and one holding a checked handle with a trait a Swift protocol
  requires, whose member threw on a failed check then and traps now;
- against a baseline exported before C++ and Go checked these once (its `"rules"` is below
  7), an item naming text, a path, a `char`, a `NonZero`, or a `Duration`, of another type in
  C++ now, or, in Go, naming or taking a path or a `[T; N]`, of another type and with no
  error for a value Rust cannot hold;
- the library's name, which every C name starts with;
- a C name that now names another item: since a name depends on every item exported
  ([The C ABI](#the-c-abi)), adding `audio::encoder_finish` renames `audio_encoder::finish`
  to `moq_audio_encoder_finish_`, and a C caller of the old name would call the new item.
  A tuple's struct, known by its Rust spelling, is renamed the same way when another
  tuple's elements run together into its name.

An item is known by its kind and Rust path. An addition passes: a new
item, method, trait impl, or a variant of a `#[non_exhaustive]` enum. A constant's value and
an item's docs may change. The check runs once, on the API every language is generated from;
it compares C's names and the C++, Kotlin, Python, Swift, Go, and TypeScript generators' own
public names. Each table holds the names its binding declares: a function, type, constant,
field, variant, a variant's field, exception class, the member a std trait exports, and in C
a tuple's struct, keyed by kind and Rust path, as `type api::Point / field x` and
`type api::Point / Clone`. A clash that renames a kept class, function, or member reports its language
and old and new names at the item's span. An error type's exception class is known by its
error type and the type the language holds it as, since Kotlin's `UShortArray` and
`List<UShort>` may share one error type: one added beside another adds a class, and a
native type respelled or gone breaks nothing while a class still bears its old name. Staged `--api` files have no binding names; a
baseline must be a complete export. An older baseline without name tables still has its
structure checked, reporting each break before the error that it lacks names, so its
re-export with this version accepts no break that check would have caught. A binding
rename that follows from a C rename is reported once, as the C rename.

An export also fails where an item keeps its API but loses a fact the committed `api.json`
proves, since its bindings then make slower calls: a function's `no_block` or
`no_foreign_callback`, a type's `trivial_drop`, `leaf_eq`, or `leaf_hash`, and the library's
`system_allocator`, that no crate sets a `#[global_allocator]`. This is no semver break,
as callers still compile, and the error says so. It is at the item, names the facts, the
targets that lost them, and the bindings that read them, and notes each call from the item's
body down to what broke the proof:

```text
error: rust2-ffi: fn `api::Counter::get` is no longer proven `no_block` on x86_64-unknown-linux-gnu, which can slow its Kotlin, Node, Python bindings
note: `no_block` breaks here: it calls `api::refresh`
note: which loops, which bounds no number of steps
```

- Only the committed file the export finds by itself is held to its facts, never one given as
  `--baseline`, such as the last release's, which may predate a loss accepted since.
- An item that also breaks reports only its break, and a gained fact passes. Refresh the
  committed `api.json` to protect one.
- Facts compare on each target both exports serve, where each checked it under the same
  profile (`PROFILE`, directory, opt level, debug assertions, and panic strategy).
- A compiler update can lose a fact with no source change. The notes then end in std, and the
  update's PR accepts the loss.

Keep the baseline outside `--out`. The exporter refuses to overwrite a baseline it checks.
To accept a break or a lost fact, export with `--no-baseline` and replace the committed `api.json` with
the new export's copy. Only `--out` accepts either baseline flag. The API's spans are relative
to the workspace and cargo's home, as a staged API's are, so a removed item's error points
where it was while its file is unchanged.

The lock compares the API and the names each generator gives it, not the signatures each
language renders, so a generator change alone, such as a Kotlin type for a Rust one, passes
it. Each target's `surface/` directory locks the binding's API as its language
renders it, for the api fixture, moq's stand-in, and the std packages, and `just ci` fails where a generator
renders another. `just ffi surface` rewrites them; a PR changing any binding's API commits
the diff. Ruff parses Python modules for the stub a type checker sees. Go uses `go doc -all`,
and Web and Node use strict `tsc` declaration emission against the local std package.
The C, C++, Kotlin, and Swift checks keep each public declaration up to its body,
without comments or private members. The files are x86_64
Linux's exports, as the merge queue runs on, since a header names its targets.

## The C ABI

For a C caller that links the static archive, run `cargo rustc --locked --lib --crate-type staticlib --features c`
in the generated glue crate. Add `--release` for its release profile. On native Linux,
pass `-B"$(rustc --print target-libdir)/../bin/gcc-ld" -fuse-ld=lld` to the C compiler
to link with rustc's bundled LLD. Relinking moq's debug archive took about half a second
in the [generation benchmark](../bench/generation/README.md).

- **Handles** are `Arc`s, and a call borrows the value as Rust's receiver or parameter
  does, checked at run time: shared for `&T`, exclusive for `&mut T`, and moved out for
  `T`, after which the handle is only freed. A `Copy` object, one whose bytes its value
  decides are initialized, as an `Option<u32>` in it does, is copied out instead, leaving
  its handle as it was. A
  value that is not `Sync` is shared on one thread at a time, and held exclusively by a
  future, which may be polled on any thread. A borrow Rust would refuse at compile time,
  or a moved-out handle, fails the call before any Rust code runs, so it changes no value,
  though a direct use it checked first may have ended a `&mut` borrow lent from one, as any
  use of the value does in Rust, and frees each buffer the caller handed it, as a call that
  ran would:
  a function taking a handle, as its receiver or held in any value it takes, takes a
  trailing `std_status *status`,
  through which it writes the `STD_STATUS_*` that failed, returning a zeroed value,
  and `<prefix>_status_message` names it. After `STD_STATUS_EXCLUSIVE` or
  `STD_STATUS_BORROWED`, `<prefix>_status_holder` gives the C name of the function whose
  running call, unfinished future, or returned value holds the borrow the check met, on
  the thread that made the failed call, or NULL if none is known: a call's shared borrow
  names none, nor does a lender a future pins through a handle lent from it, and two
  futures of one function sharing a value leave none once either ends. Each binding's error names the call, and that holder, as its own language
  names them, such as `Counter.offset`, rather than by C name. A call that passes its checks leaves `*status`
  as it was, so a caller zeroes it before each call it reads it after. A NULL `status` aborts with the message, naming
  the function, as a plain C caller may pass; each other binding raises its language's own error, as
  below. A null handle aborts. Whether a call takes a `status` depends on its signature
  alone, so an export added elsewhere, such as a `&mut self` method, changes no other
  call's. Only a type some export can misuse is checked at run time: one that is
  not `Sync`, or that an export borrows as `&mut`, moves out, or lends a closure; any
  other's handles are borrowed uncounted, which never fails, though each call taking one
  still takes a `status`. `_free` takes none. A checked type also
  has `_drop`, which drops the value at once, as a move out would, and leaves the handle to
  `_free`: a later call fails with `STD_STATUS_MOVED`, a second drop does nothing,
  and one while a call or future borrows the value fails with
  `STD_STATUS_BORROWED`. An object's `_clone`, `_eq`, `_hash`, `_cmp`, `_partial_cmp`, `_to_string`, and
  `_debug` take a `status` too, as do a record's or data enum's when it holds a handle. A setter borrows as `&mut T` and takes
  its value as `T`, so it writes the value the handle holds, or the one Rust lent it,
  while a getter's copy is C's own: a nested field is got, set, and set back. A type
  whose C++ copies share one value has `_borrowed`, true while a call or future borrows
  it, so moving it out would fail.
- **Threads**: a value that is not `Send`, an object or a future, stays on the thread that
  made it, which alone borrows, moves, polls, or drops it. A future is such a value if it
  holds one, as a poll function's holds its receiver and parameters, or makes one, as its
  output, which its last poll makes on its thread. A call or poll on another
  fails with `STD_STATUS_NOT_SEND` before any Rust code runs, so such a future's poll
  takes a trailing `status` too. A `_free` or `_drop` elsewhere drops nothing there: it
  queues the drop to the value's thread, which runs it at its next check of one of its
  values or as it exits, except the thread ending the process on Windows, whose
  `ExitProcess` has already ended every other thread, perhaps holding a lock such a
  drop takes, so what it has queued then leaks with the process. A thread running a loop that may call nothing for a while
  passes `<prefix>_thread_wake` a waker, which such a free wakes so the loop schedules
  `<prefix>_thread_drain` there. One freed once its thread exited leaks, printing why, since
  nothing may drop it. A function that makes such a value, or hands one to a closure or
  callback it takes, or to a `&mut` place, from which it may escape the call, taking none it
  must hold (one only in an `Option`, a list, or an enum with a variant holding none, as its
  receiver or nested in a record, tuple, box, or reference, may be absent), has a twin `<name>_homed` of the same signature, as do its future's start,
  `<name>_start_homed`, and `Default`'s of a type holding one, a record or enum included,
  `<T>_default_homed`: with no such value passed,
  it runs on a home, a thread Rust owns, which the value then stays on, and each later
  call on it, from any thread, runs there while the caller waits, as does a call on a
  value that is not `Send` it returns; with one passed, it runs as the function does. The first
  such value present in a call's receiver and parameters, bare, in an `Option`, or nested in a
  record, enum, list, or tuple, sends the call to that value's home, if it lives on one, as it
  does a record's or enum's `_eq`, `_hash`, comparisons, `_to_string`, and `_debug`; a value made on a thread
  the caller owns is not sent, so a call on it from another thread fails its check. Values from
  different homes are not sent: the call runs on the first's home, where any other fails its
  check with `STD_STATUS_NOT_SEND`. An `async fn` handing its callback such a value stays on
  its home for every poll, as a future that is not `Send` does, since any poll may make one.
  A home waiting on a call into
  JavaScript, or on another home, runs meanwhile what that call asks of its own values. A
  binding whose threads move calls the twins: Go for every such value, Kotlin
  and Swift for such a future made from none, which a pool's thread then polls.
- **Opaque values** are `typedef struct <T> { uintN_t opaque[n]; } <T>;`, the bytes of a
  `Copy` type with private fields, in units of its alignment up to 8 bytes: C copies one
  as any struct, and passes `&self` as a `const <T> *` and `&mut self`, a field's setter
  included, as a `<T> *` Rust writes what the call left back through, so only that copy
  changes; it never makes or reads one itself, and frees none. Its fields fill it under
  any order a `rustc` may give them, with a byte for an enum's tag where no field has a
  niche to hold it, and a variant without data in another's niche counted as that niche's
  whole scalar, which it writes, so it has no padding whichever `rustc` builds the glue,
  which asserts each target's size: `None` of an `Option<NonZero<u64>>` fills its 8 bytes.
  They must also fill a model layout at both 4- and 8-byte pointers, each primitive
  aligned to its size and a `repr`'s field order kept, so every target decides alike. Any
  other `Copy` type, such as std's `Instant`, padded on a 64-bit target, or an
  `Option<u32>` or `Option<&[u8]>`, whose `None` leaves bytes uninitialized, is an object
  instead, so no byte Rust leaves uninitialized reaches a language, which may serialize
  what it holds. Its size and alignment are the largest of the export's targets, so one
  header serves them all, a few bytes past a 32-bit target's own. A change of size is an
  ABI change, as a record's field change is.
- **In and out**: a `&mut` of a value is two parameters, the value passed in as one taken
  by value is, and a `<name>_out` pointer, through which Rust writes what the call left in
  it on every path, its errors included. C keeps what it passed, but for an owned buffer,
  which Rust takes as it takes one passed by value, and frees what Rust wrote as a returned
  value. C++ takes a reference and Swift an `inout` for this legacy form, each
  assigned what Rust wrote. Go, Kotlin and Python use checked `RefMut` for non-container values. Kotlin and Python,
  for a list, string or buffer, take a `Mut` holding the value, whose
  `value` Rust's write replaces, before any error raises. A record's or enum's `&mut self`
  receiver is one pointer, in and out at once: Rust reads the caller's copy, then frees the
  owned buffers and lists it held and writes what the call left in their place, so C keeps
  a buffer past the call only by holding a second owner, through its vtable's `share`, or
  by putting an ownerless view of it in the receiver and keeping the owner itself.
- **Lent handles** borrow from the handle a call lent them from: each use holds that one
  shared and fails with `STD_STATUS_OUTLIVED` once it was since borrowed exclusively,
  moved out, or freed, which Rust's borrow checker would refuse. A `Sync` lent handle
  pins a lender that is not `Sync` instead, as its uses and futures may run on other
  threads: any number of them share the pin, beside shared borrows of the lender on any one
  thread at a time, as Rust allows, while borrowing the lender exclusively, moving it out,
  or closing it fails with `STD_STATUS_BORROWED`. Borrowing a lent handle exclusively, or moving it out, fails with
  `STD_STATUS_LENT`, as Rust lent it.
- **`_ref` twins** give C a checked form of a call, `<name>_ref`. A borrowed receiver
  or top-level `&T` or `&mut T` crosses as a typed `<T>_ref` or `<T>_mut`. The types
  distinguish Rust referents even when their C values look alike. For example,
  `&String`, `&Vec<u8>`, `&Bytes`, `&str`, and `&[u8]` use distinct wrappers.
  An interned input takes a static view.
- **Call-scoped views** let each eligible argument of a synchronous `_ref` call
  take either a temporary value or the same checked loan as before. For example,
  `api_find_ref((api_bytes_arg){.is_view = true, .view = haystack}, (api_bytes_arg){.loan = needle}, &status)`
  searches a temporary buffer with a reusable checked needle. Set `is_view` only
  for the `view` union member. Keep the view's storage aligned, unchanged and at
  a stable address until the call returns, even across callbacks and on other
  threads. The caller retains every owner, including buffers nested in records.
  Rust converts record and non-block slice views at entry on every call, copying
  owned fields. For repeated calls, convert once with `<T>_as_ref` and pass the
  resulting `loan`. Stable storage lets Rust borrow in place in a future release
  without changing the ABI.
  This applies to shared text, byte slices, plain records and slices whose
  conversion moves no handles, only when the input lends to no return slot,
  including tuple elements and errors. Receivers, mutable loans, futures and
  automatic copies keep their existing forms.
- **Returned loans** cross directly. A returned borrow or an `Option` of one
  passes directly to another twin without a copy,
  lent from those arguments its signature ties to the return, through its bounds and those its
  types imply too (`&'b Tag<'a>` implies `'a: 'b`), from an object taking a lifetime the return
  names, whose handle holds it, and from every argument naming a generic instance's erased
  lifetime; a null pointer in its `std_ref` is `None`. A `'static` borrow names no lender,
  so it outlives every value, as a field's `&'static` read through a getter does; a
  `&'static mut` field's is lent from its holder, which may write through it.
  A twin borrowing or returning a borrow of an object that is not `Send` also has
  `<name>_ref_homed`, including for traits. Both follow the first such input to its home,
  even through a returned borrow. A borrow made on a caller-owned thread fails elsewhere
  with `STD_STATUS_NOT_SEND`. With no such input, only the homed form makes the borrow
  on a Rust-owned thread, as described under Threads.
  A shared borrow of a `Send` but non-`Sync` part follows its recorded home too, even
  for trait calls. A `Sync` part can be read from any thread. Reading it pins the lender
  against moves and exclusive access without touching the lender's other fields.
  Each type wraps the same `std_ref` layout. C rejects a borrow of the wrong type.
  Use a `<T>_mut`'s `shared` field as a `<T>_ref`, and a `std_str_ref`'s `bytes` field as a
  `std_bytes_ref` for `[u8]`. Never construct a borrow from raw fields.
  A returned `&mut [u8]` or `&mut str` is a `std_bytes_mut` or a `std_str_mut`, whose `shared`
  field is the `std_bytes_ref` or `std_str_ref`. In C++, Swift, Go, Kotlin, and TypeScript it is
  the mutable loan of the same referent (`std.BytesRefMut` and `std.StrRefMut` in TypeScript), read
  and passed on as a shared one, and in Python the export's `SliceU8RefMut` or `StrRefMut`.
  No binding writes through it, so text stays UTF-8.
  For a record, scalar or list without handles, `<T>_as_ref(value)` copies it into Rust storage
  once. The caller keeps the original C value and its buffers and can free them
  immediately. For a non-container value,
  `<T>_as_mut(value)` gives exclusive access to that Rust copy. Mutations persist
  there with no write-back to C.
  For a value holding object handles, use `<T>_into_ref(value, &status)` or, where
  mutable access is available, `<T>_into_mut(value, &status)`. These reserve every
  handle before moving any, including handles to `Copy` objects. A failed check
  (for example, the same handle twice) returns a null borrow and leaves every live
  handle usable. Success moves the objects without calling `Clone`. Free the
  original handles and C storage as usual. The conversion owns the Rust values,
  and the caller keeps the original buffers.
  Records and enums holding only `Copy` handles also provide `<T>_copy_ref`
  and `<T>_copy_mut`. These copy the Rust values without moving the handles
  or calling `Clone`. For a value with a mutating method, `<T>_ref_take(mut, &status)`
  moves the changed value out of its original mutable conversion. Release the
  empty conversion once with `<T>_ref_free(mut.shared)`.
  Reuse a live conversion across calls. Read it back explicitly with
  `<T>_clone_ref(mut.shared, &status)` where `T: Clone`. For slices of cloneable
  elements the same helper returns an owned list. Release the conversion exactly once with
  `<T>_ref_free(ref)` or `<T>_ref_free(mut.shared)`. Never use the conversion after
  release or free a borrow returned by a twin.
  Shared borrows of sized `Copy + 'static` values without embedded borrows cross
  automatically by copy, without calling `Clone`. Address identity is the one
  observable difference. A value lending storage to a returned borrow still needs
  a stable address, even a `Copy` array lending a slice. A `Copy` wrapper holding
  a reference always uses a checked borrow.
  `<T>_as_ref(self)` and `<T>_as_mut(self)` make a `&T` and a `&mut T` of an owned
  handle, `<prefix>_buf_as_ref(buf)` a `std_bytes_ref` of an owned buffer's bytes, or any range of
  them, which a `buf_free` or a move into a call ends (a view first takes an owner through
  `<prefix>_buf_copy`), and `<prefix>_str_as_ref(buf)` a `std_str_ref` of them, checked to be
  UTF-8 there, once, aborting where they are not, so no use checks them again; a returned one
  passes back in as is. `<prefix>_ref_bytes` copies a borrowed slice, or a `str`'s `bytes`,
  into a buffer, and each std trait's function has a twin too (`<T>_clone_ref`, `<T>_eq_ref`,
  `<T>_debug_ref`, ...), so a borrow is cloned, compared, or printed as Rust's `&T` is. A use fails with
  `STD_STATUS_OUTLIVED` once a lender moved on, as by `&mut`, a move, or a free. A twin
  keeps the legacy form where a lender has no `std_ref` representation, including
  mutable containers and values holding thread-bound, non-`Sync`, erased or
  borrowing objects, or where a packed struct's
  getter reads an unaligned field into a temporary. A return whose referent changes
  type still crosses by owned conversion. For example, a slice of `Cow<str>` becomes
  a list of owned strings. A lent handle's twin exists only where it returns a
  `std_ref`. A function returning a borrow of an object that is not `Clone`, from
  other than `&self` alone, has no legacy form, and every other binding refuses it with a
  source span, so it fails the whole export until every binding takes a `std_ref`.
  A top-level tuple writes each element through its own `out0`, `out1`, and so on.
  Each borrow names its own lenders, including inside a successful `Result`. A borrowed
  error crosses through `err` with its own lenders. Nested tuples keep their usual structs.
- **Future twins** make an unpolled future with `<name>_ref` or poll once with
  `<name>_start_ref`. Use the same future handle, `<name>_poll` and `<name>_future_free`
  as for the original call. These twins cover `Send` async functions, returned futures
  and poll functions. A shared object must be `Sync`. Text and byte slices use the same checked
  borrows as synchronous twins. The future holds what it borrows until completion or cancellation, including
  exclusive access to each `&mut`. An owned handle's borrow keeps the object alive by
  `Arc`. For a borrow Rust lent, keep every root handle alive until the future releases
  it. Freeing a held root aborts in `Object::drop`.
- **Exclusive lends**, a `&mut self` method's returned object that borrows its receiver,
  such as a guard, are owned handles that hold the receiver borrowed exclusively until the
  value drops: by `_drop`, by `_free` of the last handle, or by a call it moves into, as
  `commit(self)` does, which gives the borrow back once the call returns. Until then the
  receiver fails each call with `STD_STATUS_EXCLUSIVE` or `STD_STATUS_BORROWED`,
  and its `_free` leaves the value to the lend. A clone shares the borrow, which the last
  copy gives back. A call that could keep the value past it or carry its borrow out fails
  with `STD_STATUS_LENT`, as does a move into anything but a plain call: one taking an
  object whose lifetime is `'static`, or ties it to another argument or the return, itself
  or through the signature's bounds, and a field's getter or setter where the field holds
  what borrows.
- <a id="interned-inputs"></a>**Interned strings and bytes**. A function that needs `&str` or `&[u8]` for
  `'static`, including `Path::from_static` and `CertificateDer::from_slice`, takes
  `StaticStr` or `StaticBytes` from the language's std package. Construct these
  explicitly from text or bytes (`rs::static_str` and `rs::static_bytes` in C++,
  `std.StaticStrOf` or `std.NewStaticStr` and `std.NewStaticBytes` in Go). Construction
  checks text and snapshots mutable input. C lends `std_static_str` or
  `std_static_bytes` with `reserved = NULL`, keeping the bytes live and unchanged
  during each call. Reuse a wrapper across calls and exports. Each library or Wasm
  instance permanently interns each distinct value on first use, so passing
  unbounded input grows memory without bound.
- **Arrays** of a `Vec` are a pointer, a length, and an owner, as a buffer is: passed
  in, Rust copies each element out of C's array, or for a slice of a fixed-width integer
  other than `u8`, which is bytes, or `u128`, or of a float, borrows C's array in place for the call, and a binding passes its language's
  array of those numbers as one block; returned, `<prefix>_vec_<T>_free` frees
  the array and its first `len` elements, so a binding that takes the elements sets
  `len` to 0 first. A null pointer is `None`, so C passes a non-null one for `Some` of
  an empty array.
- **Values** are copied in from the caller's memory, which Rust never frees, and lowered
  into memory the caller frees once with the type's `_free`.
- **Futures** run no runtime: C polls with a `std_waker` and polls again when woken.
  A poll that finishes writes the result through the poll's own out pointers, so a
  cancelled read never loses a value. The future reuses the last waker when given the same
  one again, and owns what it borrowed: the handle it was called on stays borrowed until
  it finishes or is freed. `_start` is the call and a first poll with no waker in one:
  a future ready at once costs one call and no handle, and one that pends writes its
  handle through its `_future` out pointer, which must not be null: the last parameter, or
  the one before a call's `status`. A null waker wakes nothing
  and costs no allocation, and a future is one allocation.
- **Wakers** move into Rust, which calls `drop` once it lets go of the last clone, so a
  state machine polled with a waker, such as moq's `Driver`s through kio's `Waiter`, runs
  from the caller's event loop. Rust may call `wake` and `drop` from any thread, as a
  runtime's workers do. A waker Rust returns is the caller's, which may wake it from any
  thread any number of times, then drop it once, or pass it back into Rust, which wraps
  it as any waker.
- **Foreign futures** are a `poll`, a `free`, and their `data`. Rust calls `poll` from any
  thread, one call at a time, with a `std_waker` of its own each time, which C owns
  and drops once, until it returns true; C wakes the latest waker once the future can
  progress. Rust calls `free` once it drops the future, done or not, which may be before
  any poll. A null `poll` aborts. A payload future's `poll` writes its payload as it
  returns true. Rust releases a payload it never hands back, once, from any thread; one it
  hands back is the caller's to release. A payload's `tag`, which Rust only carries, lets
  its producer tell its own payloads from others' without reading `data`: C++ aborts on one
  whose tag is not the one its call's module gave its output type, as one Rust kept from
  another call or producer is, wherever the call's future is polled.
  A future of a value's `poll` is lent a slot, valid for that call alone, and a ready one
  sets it once before returning true, through the slot's setter: a value lent as any
  call's argument is, so a buffer is copied and an object moved out of its handle. A ready
  poll that set nothing, a pending one that set the output, or a second set aborts. A
  setter taking a status, as one whose value holds a handle does, writes a failed check to
  it; a null status aborts instead, naming the setter. Every binding's poll passes null but
  TypeScript's, whose failed check throws inside the poll, which aborts as any throw there does.
- **Callbacks** are a struct of a table and its data. Rust calls `free` once it drops the
  implementation, and may call the others from any thread. A callback takes scalars and
  buffers lent for the call, and returns a scalar. Each method is its table's member by
  its name, escaped as a field is, with Rust's keywords and `free`, the table's own, taken
  as keywords too: `delete`, `delete_`, `free`, `type`, and `data` are `delete_`,
  `delete_2`, `free_`, `type_`, and `data_`.
- **Closures** are a function and its data, which Rust calls from any thread, one call
  at a time. One lent for a call Rust calls only during the call; one Rust keeps comes
  with a `free`, which Rust calls once it drops the closure, done or not, maybe before
  any call. One takes what a callback takes, objects by reference, each lent as a handle
  to the value where it is for that call, and opaque values, copied: C borrows a lent
  handle no further than Rust lent it, and moving out of it, freeing it, or keeping a
  borrow past the call aborts. What it returns is Rust's to own: an opaque value, copied
  as Rust copies it without running its `Clone`, or a buffer `<prefix>_buf_copy` made; a
  `Result` returns false and writes its error's buffer.
  For an ordinary record, including one in `Option` or the success side of `Result`,
  the function returns `void` and takes a fresh output slot as its last argument.
  Call the same `_slot_set` or `_slot_fail` as a foreign future before returning.
  The setter takes its arguments like an ordinary call, so temporary arrays need
  live only through the setter. Rust takes the completed value after the closure returns.
  Both kept and lent closures can run on another thread, so the record must meet the
  same `Send` and ownership checks as a foreign future output.
- **Readers** are a `read`, a `seek`, and their data, lent for the call, which Rust calls
  from any thread, one call at a time. `read` writes at most the length it was given,
  `seek` takes `SEEK_SET`, whose offset's bits are a `uint64_t` that may pass
  `INT64_MAX`, `SEEK_CUR`, or `SEEK_END`, and either fails by returning false
  with an owned buffer, such as one `<prefix>_buf_copy` made or one its own `std_vtable`
  frees, which Rust raises as an `io::Error` of that message. A null function, or a read past the length, aborts.
- **The contract** is a hash of the header's declarations, its docs included: the header
  defines it as `<PREFIX>_CONTRACT`, and `<prefix>_contract()` returns it from the library
  built with `--features c`, including mixed builds. C and C++ require this exact match
  before any other call. Without `c`, the library returns the bitwise complement. Only
  bindings that copy strings accept both contracts. They copy each returned string in full
  and free it once through the producing library, including fields and formatted text.
  In the copy-only build the original allocation travels with its tagged capacity, so no
  vtable owner is needed. Callback views and retained byte buffers keep their usual rules.
  The hash covers the whole header since a static link must catch any mismatch. The
  header asserts no layouts: mainstream ABIs agree on them, and [the API lock](#the-api-lock)
  catches a layout change.
- **The std ABI** is the number `<prefix>_std_abi()` returns, and the header defines as
  `<PREFIX>_STD_ABI`: the layout of what the runtime, `rust2-std`, shares with another rust2
  export's library in the process, and how a buffer's owner reaches the library that made it.
  A binding checks the two match after the contract, before any other call. Every retainable buffer’s owner
  points first at its library's vtable, of that number, a `free`, a `share`, and a `view`.
  So a buffer one library returned passes into another's function as is: the other takes
  it without a copy, after one pointer comparison finds it is not its own, and frees it
  through that vtable once its last `Bytes` drops. A vtable of another number aborts.
- **rust2-std's C types** are the same in every export's header, whatever its prefix:
  [`c/runtime/std.h`](c/runtime/std.h), which the export writes as `include/rust2/std.h` and
  each `<prefix>.h` includes as `"rust2/std.h"`, declares `std_buf`, `std_static_str`, `std_static_bytes`, `std_duration`,
  `std_u128`, the addresses, `std_waker`, `std_foreign_future`, `std_foreign_reader`,
  `std_ref`, the layout of a borrow C holds between calls, `std_bytes_ref`, one of a byte slice, `std_str_ref`, one of a `str`, `std_bytes_mut` and `std_str_mut`, exclusive ones, `std_poll`, `std_bound`, `std_status` with its `STD_STATUS_*`, an owner's `std_vtable`,
  and `STD_ABI`, the std ABI's number, which `<prefix>.h` refuses to compile beside another
  of. So two exports' headers in one translation unit declare each type once, and a
  `std_buf` one returns passes to the other as is. It declares types alone, as a freestanding
  C11 compiles them; the functions stay each export's, `<prefix>_buf_free` and the rest,
  and any library's frees any buffer through its owner. The C and C++ package holds it apart,
  as [the release builder's std packages](release/README.md#std-packages) say. Beside it the
  export writes `include/rust2/module.modulemap`, [`swift/runtime/module.modulemap`](swift/runtime/module.modulemap),
  which makes it the clang module `CRust2Std` that Swift's `Rust2Std` imports.
- **Panics** abort, as an `extern "C"` function's do.
- **Must-use returns**: a function returning a handle, a buffer, a waker, a value holding
  any of those or a `Vec`, such as a record with a `String` field, a poll, or a fallible
  call's `bool` is `<PREFIX>_MUST_USE`, C23's and C++17's `[[nodiscard]]`, or
  GCC's and Clang's `warn_unused_result` before C23, since dropping it leaks or loses an
  error. Docs are `/** */`, which Doxygen reads.
- **Android**: the build script links the library with 16 KB pages, which Google Play
  requires of a 64-bit library from 2027-02-01 and an NDK before r28 does not do itself. A
  panic or a failed check that aborts goes to logcat as `rust2-ffi` and to bionic's abort
  message, which shows in the tombstone, `ApplicationExitInfo`, and Play vitals, since an
  app's stderr goes nowhere. A C++ build links `log`, which the header's failed check calls.
- **Names** are the prefix, then the item's path from the facade's root, each segment in
  Rust's case, joined by `_`: `track::Producer::append_group` is
  `moq_track_Producer_append_group`, and moq-net's `session::Stats` and `Session::stats`
  are `moq_session_Stats` and `moq_Session_stats`. Items of other crates are named by
  where the facade re-exports them, so two of one name need two paths. A field's getter
  and setter add `_get` and `_set` to its path, as SWIG's do, so they stay apart from a
  method of the field's name and from a `set_` method, which Rust names verb first:
  moq-tokio's `Backoff::initial` field, which moq's facade re-exports in `tokio`, is
  `moq_tokio_Backoff_initial_get` and `moq_tokio_Backoff_initial_set` beside the method
  `moq_tokio_Backoff_initial`. An enum variant's
  payload is `<enum>_<Variant>`, and its tag and a constant are the name in upper case.
  Every join keeps one `_` of each run, since C++ reserves every name holding `__`, so a
  `pub fn _deprecated` is `moq_deprecated`, and a name made of one ending in `_` is made of
  its stem: `moq_Foo_`'s `_free` is `moq_Foo_free`.
  Joining still loses where segments split, and the runtime shares the prefix, so every C
  name is registered, and only names that clash change. An item whose name matches another's,
  or one the runtime or a type's own functions take, such as a method `free` beside the
  type's `_free`, steps along its name's `x_`, `x_2`, `x_3`, ..., as do the names made from
  it: `audio::encoder_finish` and `audio_encoder::finish` are `moq_audio_encoder_finish` and
  `moq_audio_encoder_finish_`. As `x_` makes the names `x` does, an item whose made name
  clashed steps on: an enum `Status`, whose variant `Moved` would be `MOQ_STATUS_MOVED`, a
  name the runtime reserves, is `moq_Status_2`, with `MOQ_STATUS_2_MOVED`. The runtime's names keep
  theirs first, then names made from an item, then items' own as Rust spells them, then
  those a join or a step respelled, each by its kind and Rust path. A name depends on every
  item exported, so one an upstream change adds can lengthen another's.

  A field, a data enum's member, and a parameter are their Rust names, escaped where C or
  C++ would misread one. A keyword, or a name the ABI's own parameters take (`data`, `out`,
  `err`, `future`, `waker`, `out0`, ...), takes `_`, and one of them already ending in `_`
  steps on to `_2`: `new` and `new_` are `new_` and `new_2`. A macro a C or C++ system
  header defines or a GNU dialect predefines, as `c/src/macros.txt` lists them (`unix`,
  `EOF`), moves to the next of its stem's names no macro holds, keeping their order: `unix`
  is `unix_`, and `unix_` is `unix_2`. A name C or C++ reserves, one holding `__` or
  starting with `_` and a capital, first drops its leading `_`s and keeps one `_` of each
  run: serde's parameter `__deserializer` is `deserializer`. A parameter the ABI adds, such
  as a closure's `<name>_data` or the `<name>_out` a `&mut` is written back through, steps
  past every other. Two names of one scope that escape alike, as only a reserved one or one
  ending in `_` and a number can beside another, fail the export.

  An instance is named by its generic item's name, then each argument but those at their
  defaults after the last that is not, so the instance at its defaults is named as the
  item. Each argument takes the last segment of its C name, such as `Extra` for
  `mux::catalog::hang::Extra`, so `mux::catalog::Producer<mux::catalog::hang::Extra>` is
  `moq_mux_catalog_Producer_Extra`. Where two instances of one item would still share a name,
  each argument that tells them apart takes one more segment at a time, until they
  differ: the api fixture's `Counter::seeded` is `api_Counter_seeded_Point` at its
  `Point`, and `api_Counter_seeded_polar_Point` at `polar::Point`. The names depend on
  every instance the item exports at, so one an upstream change adds can lengthen another's
  name. A type instance's methods are named through it, and a function instance appends
  its arguments' names, a reference's by what it borrows and a const's by its value: the
  api fixture's `drain` is `api_drain_4` at `Batch` and `api_drain_2` at `Batch<2>`.

### The runtime crate

The glue depends on the runtime, [`rust2-std`](std/lib.rs), from crates.io, so every
glue crate one library links, such as each of a family's crates', shares one borrow table,
one set of thread ids, one pool of lender nodes, and one future executor. Unchecked `Copy + Send + Sync`
handles that cannot lend or be held across a call can use a plain `Arc`. Other handles
keep a stable [node](std/lend.rs) whose memory never returns to the allocator. Each
loan names a node and its epoch. Mutation, move, drop, handle release or recycling
ends a published epoch once, so a stale borrow fails with `STD_STATUS_OUTLIVED`.
A node goes free only at its handle's last free, which no use may race. A borrow Rust returns,
a [`Ref`](std/refs.rs), names its lender and the state it was lent at: a handle's
node, or a derived node of a second pool, which a `&mut`, a borrow of more than one lender,
or a `&T` of a value that is not `Sync` takes, and which names its own lenders in turn. A use
walks those to the handles' nodes, holds them shared, and then checks each node on the way
still stands. A use through a `&mut` loan also enters it, counted in the lender's state, and
a direct use of the lender, which ends the loan, fails while one is in progress. A `&mut`'s
own node is its lock, held alone for a `&mut` use, so two `&mut`s of one loan, as
`split_at_mut`'s, are used at once, and one passed twice is refused. A derived node is dead
once a state it names moves on, which never moves back, or once the thread it stays on exits
(a `&T` of a value that is not `Sync`, or a `RefMut` of one that is not `Send`, unless that
`RefMut` lent a borrow another thread may use), after which a use fails with
`STD_STATUS_OUTLIVED`. When fewer than half the nodes are free, allocation scans one
chunk every half chunk of allocations under the pool lock, reclaiming dead nodes no
use holds. An empty free list grows by one chunk.

The runtime's version is
`0.<ABI>.<patch>`, so Cargo's compatible line, the 0.x minor version, is its ABI,
`rust2_std::ABI`: a change to what
[`abi.txt`](std/abi.txt) holds (the layout of a `#[repr(C)]` type,
[`Vtable`](std/lib.rs) among them, an enum's discriminants, or a constant a binding
may read, an added one too, since a library's runtime and the std packages it shares a process
with match on the ABI alone), a breaking change to its Rust API, or a non-additive change to what a [std package](release/README.md#std-packages)
gives exports, such as removing or renaming one of `rust2_std`'s Python names, bumps both, and
any other change to the crate the patch version. The glue depends on the version the exporter
ships, so on any release of that ABI at least as new, which cargo unifies across a library's
glue crates. Only the glue calls it: a function whose
soundness rests on what the C side gave it, such as a handle or a callback, is `unsafe`, and
the glue states the contract it upholds beside each call.
Text the glue reads from a buffer it checks as UTF-8, unless the buffer is a `Buf::text`
view, which only a binding's own entry points, CPython's and JNI's, make of text its runtime
checked once, as it was made: the C ABI keeps the check, since any C caller reaches it.
The runtime's `bytes` is the glue's, at least 1.10.1, whose `Bytes::from_owner` takes a buffer
another library owns and frees it when the buffer becomes a `Vec`: a facade's `bytes` from a path or git patches crates.io's in the glue's
manifest, and a facade whose `bytes` is older, or whose resolution then holds two, fails the
export, as does a facade whose lockfile pins a `rust2-std` the glue cannot use.
The runtime and the `rust2-ffi` CLI share the root workspace's stable toolchain.
This lets `just ci` lint the same runtime build that crates.io users make.
The separate `rust2-extract` driver uses the pinned nightly.

[`std.yml`](/.github/workflows/std.yml) publishes the `release` branch's version through
crates.io's trusted publishing, once [`release/std.py`](release/std.py) finds it new, on each
push to `release`, so `main` gathers changes, a new ABI's among them, under a version
crates.io lacks until a maintainer cuts a release. That script refuses a version crates.io holds with other contents,
and a new one whose ABI number crates.io holds with another [`abi.txt`](std/abi.txt).
In `just ci`, [`rust2-pack std crate`](pack/src/freeze.rs) checks against git alone. It refuses
a version older than the one `release` holds, a change to what Cargo packages under that
version, a changed `abi.txt` within that version's ABI number, and a newer patch on
that line whose Rust API breaks the crate `release` holds, as `cargo-semver-checks` finds on a
Unix, a WASI, and a Windows target with each feature set an export's glue may enable there.
`abi.txt` holds the crate's `#[repr(C)]` and `#[repr(<integer>)]` items, private fields
included except on the types only their own library reads through a handle, and its `pub`
constants outside functions, an impl's too, with the private ones a binding hard-codes, which
`tests/abi.rs` lists in `WIRE`; that test checks it against the source and the crate's minor
version against `ABI`. rust2's own exports, through `just` and the tests, build with the
checkout's runtime, which crates.io may not hold yet: `RUST2_STD`, a path to it, patches it
in, named relative to the export like any other path, so two checkouts write the same
manifest. `just ffi run` exports against the published runtime unless its caller sets `RUST2_STD`, since
its export may build from another checkout.

## Every binding

Each language's binding below generates the crate's own API in that language's idiom, and
a binding added later, such as [m3's targets](../quest/m3/README.md), keeps the same rules:

- It checks `<prefix>_contract()` and `<prefix>_std_abi()` against the contract and std ABI
  it was generated with when it loads, before any other call, and fails loud on a mismatch
  in the language's own error.
- It keeps the C ABI's bulk and zero-copy payloads, with no per-byte loop on either side.
- It wraps the C ABI's futures in the language's native future. Those futures take the
  result in the poll that finishes them, so a cancel never loses a value, cost one crossing
  when ready at once, and reuse a repeated waker. The native future latches a wake that
  lands between `PENDING` and parking, proves no loss on cancel in a test that forces that
  window, and picks a semantic for concurrent pollers.
- It drives each `Driver`, such as moq's, from the language's own event loop, with no
  thread of its own and no async runtime such as tokio: it holds one `kio::Waiter` per
  driver, made from its waker, since what a poll registers lives only as long as its
  waiter, polls on each wake and at the deadline the poll returns, and frees the driver to
  cancel it; in Go, that loop is a goroutine living as long as the driver. A cancelled
  call ends only that call, as in Rust, and leaves its object usable.
- It is measured, with its generated size raw and gzipped, on
  [the binding benchmark](../bench/ffi/README.md), whose `just ffi bench` covers it.

Each generator spells its own lifting and lowering. One walker emitting instructions every
generator implements, as wit-bindgen's `Bindgen` does, would have absorbed about 12 of the
172 lines [kixel-ai/rust2#710](https://github.com/kixel-ai/rust2/pull/710) added to Go's
generator ([the spike](https://github.com/kixel-ai/rust2/pull/924)): a rule's cost is each
language's spelling, runtime, and tests.

## C++

`<prefix>.hpp` is header-only C++ over the C header, for C++23 as GCC 13 (Ubuntu 24.04's)
or newer compiles it, with
exceptions and RTTI on or off: it throws nothing of its own, only rethrowing an exception a
C++ input future raised, and reads no type information. It
includes a header per crate whose items the facade exports, `<prefix>/<crate>.hpp`, which
a translation unit may include alone to pay only for that crate and those it names: moq's
`#include "moq/net.hpp"` parses in under half the memory of `moq.hpp`. A crate's header is
named as [its Go package](#go) is, so none is the shared `rt`. Each includes the shared
`<prefix>/rt.hpp`, which includes the runtime and declares every type, so a class declares a
method that belongs to a later crate, as an instance naming that crate's type does, and
that crate's header defines it; and the headers of the crates its items name, each before
it in Cargo's order, so none includes another in a cycle. An item's crate is the one Go's
packages place it in.

The runtime is rust2-std's, the same for every export: [`c/runtime/std.hpp`](c/runtime/std.hpp),
which the export writes as `include/rust2/std.hpp` beside `std.h`, in the namespace `rs`,
since C++ reserves `std`. `<prefix>/rt.hpp` brings `rs` into the export's namespace, so
`moq::buf` is `rs::buf`, as is any other export's: a `buf` one returns passes to another's
function as is. It names no export's C function: a buffer frees and shares through its
owner's vtable, a copy C++ hands Rust is owned through a vtable of its own, and each future's
operations carry what the executor needs of its library's threads.

- **Names** are the C names without the prefix, in a namespace of it, escaped as a name
  is (`class_` for a library `class`), which C claims as the runtime's names, since its
  declarations share the global scope:
  `moq_track_Producer` is `moq::track_Producer`, and its method
  `moq_track_Producer_append_group` is `moq::track_Producer::append_group`. A keyword takes a trailing `_` (`counter::new_`),
  as does a member named as its class, one of its fields, or a member a trait gives it,
  and a parameter named as a member or as anything in the namespace, which it would hide.
  A name C++ reserves, one holding `__` or starting with `_` and a capital, first drops its
  leading `_`s and keeps one `_` of each run: `__all__` is `all_`, and serde's parameter
  `__deserializer` is `deserializer`.
  A name that moves steps along its stem's names `x`, `x_`, `x_2`, `x_3`, ..., never making
  `__`. So a macro that a C or C++ system header defines or a GNU dialect predefines, as
  `c/src/macros.txt` lists them (`unix`, `EOF`, `errno`), moves to the next of its stem's
  names no macro holds, keeping the stem's names in order: `unix` is `unix_`, as in
  moq-tokio's `tokio::unix_`, and `unix_` is `unix_2`.
  A name the escape leaves alone keeps it, and one escaped onto another's steps until free:
  the values `Delete` and `Delete_` are `delete_2` and `delete_`, in any order.
- **Objects** are classes owning their handle through a `std::unique_ptr` whose deleter
  calls `_free`, so they move and never copy, and a `Clone` type's `clone()` crosses into
  Rust for a value of its own. A type implementing `Hash` has `hash()`, Rust's, by which
  `std::hash` hashes it. Every type implementing `PartialOrd` has `<`, `<=`, `>`, and `>=`,
  through Rust's `partial_cmp`, and `<=>`: a `std::weak_ordering` through `cmp`
  with `Ord`, since Rust's `Equal` promises agreement with `==` alone, and else a
  `std::partial_ordering`. A type whose copies may share one value, by the rule below,
  owns it through a `std::shared_ptr` instead: a copy shares the handle without crossing
  into Rust, and the last copy frees it, on whichever thread drops it. `&self` methods are
  `const`, and `self` methods are `&&`, so a call that moves the value out reads
  `std::move(c).into_label()`. A handle taken by value is moved into, by a parameter taken
  by value; moving out of a shared copy another copy holds, or a pending future borrows,
  moves out a clone, leaving that copy whole, as Rust leaves a clone. A call on a
  moved-from object, or one a call moved the value out of, aborts; a dangling reference
  to an object is C++'s own undefined behavior. Under Clang with `-Wconsumed`, such a call
  on a local is a compile error: each class carries Clang's typestate attributes, behind
  macros other compilers see as empty. The abort stays for a move Clang cannot see, as
  through a reference. Lifetime annotations let Clang diagnose a view of a temporary
  `buf` or a loan saved from a temporary receiver under `-Wdangling`. The runtime
  checks the lender on every use, including where the compiler cannot track it.
  Object lvalues convert directly to shared loans, and mutable lvalues to mutable
  loans. Temporaries are rejected. A shared reborrow of a mutable loan expires
  when the parent mutates the value, and destroying the owner invalidates its loans.
  A checked `rs::ref<T>` or `rs::ref_mut<T>` uses the C ABI's typed `_ref` twins. Its
  `operator->()` returns a short-lived proxy that forwards each method through the checked
  twin, so no C++ pointer is ever formed from Rust storage. Shared proxies expose only
  `&self` methods and mutable proxies add `&mut self` methods. Copying an `rs::ref<T>`
  shares the loan. Use `clone()` for an independent object where Rust permits it.
  An `rs::ref_mut<T>` is move-only. Pass it directly to calls or convert it to a shared
  loan without consuming it. Transfer it with `auto next = std::move(loan);`.
  Using the old handle to call a method, pass an argument or reborrow aborts.
  An `Arc<T>` of an object is its class. One returned owns a handle sharing the `Arc`,
  which a `&mut self` or `self` call aborts on, as an `Arc` lends its value only shared. One
  taken is lent as a `const T &`, which the call leaves to its caller: Rust shares the `Arc`
  of a handle that holds one, and moves an owned handle's value into a new one, after
  which a call on that handle aborts. An owned handle that another copy of a sharing type
  holds, or a pending future borrows, lends a clone instead, as moving out of one does, so
  every copy stays whole; each copy of a handle that holds an `Arc` shares it.
- **Checks**: a borrow or move Rust's rules refuse aborts with its message, naming the
  function as C++ calls it, such as `Ledger::published`, and what holds the borrow it met
  if known, once the call's full expression ends: so does a use or
  poll of a value that is not `Send` on another thread than the one that made it, and
  one destroyed on another drops on its own thread: a job posted to the executor of the
  thread's latest `then` or `via` drops it, while that task lives and if the job runs on
  the thread, else its next call or its exit does.
- **Sharing** stands in for `clone` where no call can tell the two apart but by counting
  an `Arc`'s or `Rc`'s clones, which the exporter decides at compile time. A type's copies share when it is `Clone`; `Sync`,
  since one that is not is borrowed on one thread at a time, which copies on two threads
  would contend for; borrowed mutably by no export, through `&mut self`, a `&mut`
  parameter, or a closure lent one; and its clone owns no state that changes behind `&`.
  For that last, what a field reaches through an `Arc`, an `Rc`, or a shared reference,
  the clone shares, and any other field must clone by a built-in derived `Clone` or std's, with no
  `Drop` of its own, and hold only such values. So a `Mutex`, `OnceLock`, or atomic it
  owns, even behind a `Box`, keeps copies apart, as does a raw pointer, or a `Clone` or
  `Drop` written by hand or by another macro, even one marked `#[automatically_derived]`, which may count clones. std's `Clone` of a `Copy` type copies
  it. The one difference: every C++ copy of a shared object is one Rust value, so
  `Arc::strong_count`, `Rc::strong_count`, or a weak count of what it holds counts one for
  all of them, where Rust's clones would count one each. Of moq's types, `path`, `timestamp`, and `url`
  share, and its producers and consumers, whose `Clone` counts them, cross.
- **Records** are structs, and **enums** an `enum class`, or for one with data a
  `std::variant` of a struct per variant, `<enum>_<variant>`. An enum's methods and
  traits are free functions taking it first. `PartialEq` is `==`, `Display` `to_string()`,
  `Debug` `debug()`, and `Default` `default_()`. An **opaque value** is a trivially
  copyable class holding its C struct, with no public constructor, so only Rust makes one;
  a `&mut self` method of it or of a record is not `const`, and assigns `*this` what Rust
  wrote back; an enum's takes `E &self`, which it assigns likewise.
- [Interned inputs](#interned-inputs) take `rs::static_str` and `rs::static_bytes` instead of the ordinary text and byte types below.
- **Checked types** hold only what Rust's do, so a value is checked once, as it is made, and
  a call taking one checks nothing. Each is made by `try_from`, a `std::optional` that is
  empty for a value Rust cannot hold, or of a constant by an implicit constructor the
  compiler runs, so `api::same_string("é")` checks nothing at run time and an invalid
  constant does not compile. GCC 13 and MSVC (`cl`, not `clang-cl`) refuse some valid
  constants too, so there an invalid one aborts as it is made, as does an invalid value that is no
  constant, which only `try_from` takes elsewhere. Text is a `str`, owning its bytes as a `buf` does, or a
  `str_view` lending them as a `view` does: `str_view::try_from(bytes)` copies nothing, and
  `str::try_from(std::move(buf))` keeps the `buf`'s. A path is a `path` or a `path_view`,
  any bytes on Unix and WTF-8 on Windows, which any text converts to. `str()` reads each. A
  `char` is a `scalar` and a `NonZero<T>` a `non_zero<T>`, of any integer, 128-bit ones too,
  each read by `get()`. A `Duration` is a `duration`, read by `secs()` and `nanos()`, whose
  `try_from(secs, nanos)` is empty from 1,000,000,000 nanoseconds on. `try_from` of an
  integer takes any other, never narrowing it first. A constant's bytes are all it holds, a
  NUL among them too. `static_str` is made as `str` is, or of a `str`, unchecked.
- **Borrowed values** use move-only owners in the export's `values` namespace.
  For example, `api::values::Label label(native);` copies a record into stable Rust
  storage. A conversion holding handles requires an rvalue and consumes the handles.
  Pass `label.as_ref()` for a shared loan or `label.as_mut()` for a mutable one.
  Mutations stay in Rust storage. Use `label.clone()` to read back an independent
  native value when Rust supports cloning. An eligible synchronous shared input
  accepts either a call-scoped view or the matching loan, independently of the other
  inputs. Each view must stay valid and unchanged through return, including callbacks.
  Borrowed returns keep their lenders' checks, including inside options, tuples and
  errors. Sized `Copy + 'static` returns cross as copies. Text and byte slices use
  `values::str` and `values::slice_u8`, distinct from `values::string`,
  `values::vec_u8` and `values::bytes`. For instance, with `api::values::str words("one two");`,
  `api::first_word(words.as_ref()).clone()` copies the returned text into a `str`.
- **Owned bytes** are passed as an `input`, which any contiguous bytes convert to, and returned as
  a `buf`, which owns Rust's buffer without a copy, so it outlives the object it came
  from. Text and paths are likewise a `str_input` or `path_input`, which only checked text
  converts to, and a `str` or `path`. Both `buf` and `view` convert to `std::span<const std::uint8_t>`. A `view` or span
  lives only as long as the bytes it views, and a `view` lent to a callback only for the
  call; reading one past that is C++'s own undefined behavior, which Clang's `-Wdangling`
  refuses for a view or `str()` of a temporary `buf`, and from Clang 23 `-Wlifetime-safety`
  for one kept past its `buf` across statements: `buf` is a `[[gsl::Owner]]`, and `view`,
  `slice`, and `items` are `[[gsl::Pointer]]`s. A `Vec<T>` is a `std::vector`, as are a
  `VecDeque`, a `SmallVec`, and a `BinaryHeap`, in the order `into_vec` gives, and as a
  `BTreeSet` and a `BTreeMap` are, of their items or key-value tuples in Rust's order,
  which no C++ container keeps. A `HashSet` of, or a `HashMap` keyed by, a `bool`, an
  integer, a `char`, or a `String` is a `std::unordered_set` or `std::unordered_map`, as a
  parameter takes it too, whose key's `==` and `std::hash` are Rust's `Eq`, as a `str`'s,
  of its bytes, is; one of any other key is a `std::vector` of its items or key-value
  tuples, in no promised order. A list
  parameter of a fixed-width integer other than `u8` (bytes) or `u128` or of a float, as
  `&[f32]` or `Vec<u64>`, is a `slice<T>`, which Rust reads in place and copies only if it
  keeps it: a pointer and a count, or any contiguous range of `T`, such as a
  `std::vector`, a `std::array`, a C array, a braced list, or a
  `std::span<const T>`, which it converts back to. One whose
  items hold bytes is taken as `items` of `view`s, which points into a `std::vector` of them
  in place and converts any other range whose items convert and outlive the call, such as a
  returned `std::vector<buf>`, but not a range of temporaries. A `std::vector` moved in
  converts with each item moved, so a returned one passes back even when its items hold a
  `Copy` object C++ cannot copy. One whose items also move a
  handle is taken as `taken`, a `std::vector` of them moved in as it is, or any other such
  range moved in, each handle moved out of it. A socket address is a `socket_addr`, an IP
  address an `ip_addr`, and a `u128` a `u128`, each the C struct. An `i128` is an `i128`,
  of its low 64 bits `lo` and its signed high 64 `hi`. `Option<T>` is `std::optional<T>`, and an `Option`
  inside one the runtime's `option<T>`, a `std::optional` of its own type, so
  `Option<Option<T>>` is `std::optional<option<T>>`. A tuple is a `std::tuple`, and
  `Result<T, E>` a `result<T, E>`, returned or inside another value, whose `value()` aborts
  on an error. So does `operator*`, and `error()` aborts on success. The error for `()` is
  the runtime's empty `unit`. Chain calls with `and_then` and `or_else`, whose callbacks
  return a `result`, or map either side with `transform` and `transform_error`. A
  `result<void, E>` calls its success callback without arguments. Use `r.to_expected()`
  to copy or `std::move(r).to_expected()` to move into `std::expected<T, E>`, and
  `rs::result(expected)` to come back. A direct cast to `std::expected<bool, E>` can
  take the success flag as its payload. On an error, dereferencing a standard
  `expected` is undefined and its `value()` throws or aborts with exceptions off.
  A `[u8; N]` is a
  `std::array<std::uint8_t, N>`, and a `[T; N]` a `std::array<T, N>`, whose length C++
  checks as it compiles, but for a parameter whose items hold bytes, taken as `items` or
  `taken`, which aborts for another length before the call. A `result`, `future`, `task`, or
  `buf` is `[[nodiscard]]`, as Rust's `Result` and futures are `#[must_use]`: dropping
  one unread loses an error, cancels a call, or reads bytes for nothing.
- **Traits** are abstract classes, passed as a `std::unique_ptr` that Rust deletes.
- **Closures** are any callable, taken by a template parameter, which Rust calls from any
  thread, one call at a time. One lent for a call Rust calls only during the call; one Rust
  keeps it moves or copies into a copy of its own, which it destroys once done with it,
  maybe before any call. An object it lends as `&T` is a `const` reference to its class, and as `&mut T` an `api::borrow<T>`, which reaches its methods
  through `->` but neither moves nor copies. Moving out of either, or keeping a copy past
  the call, aborts. It returns bytes as anything a `view` takes and text as anything a
  `str_view` takes, copied for Rust, and a `Result` as a `result`, or anything with its
  `operator bool`, `operator*`, and `error()`, such as `std::expected`, whose error is
  anything a `str_view` takes.
- **Readers**, a `Read + Seek` lent for the call, are any value with `read(uint8_t *,
  size_t)` and `seek(int64_t, std::ios_base::seekdir)`, as `seekg` takes them, each
  returning a `result` of the bytes read or the position, whose error is anything a
  `str_view` takes, which Rust raises as an `io::Error` of that message. Not an `std::istream`, whose
  failures keep no message. A seek from the start past `INT64_MAX`, as Rust's
  `SeekFrom::Start` takes a `u64`, calls `seek_start(uint64_t)` instead, and fails in a
  reader without one. Rust calls them only during the call, from any thread, one at a
  time; a read past the size it was given aborts.
- **Futures** are move-only `future<...>`s, freed when destroyed, which cancels them and
  loses nothing. `poll(waker)` polls once; `std::move(f).get()` blocks the thread;
  `std::move(f).then(exec, callback)` polls on an executor and calls back there, returning
  a `task` that cancels when destroyed, after which the callback has finished or never
  runs and the executor is never called again: a `task` dropped before its executor starts
  the job never runs, though one dropped at once may lose that race to an executor on
  another thread; and `co_await std::move(f).via(exec)` resumes the coroutine
  on the executor. An executor is any callable taking a `void()` job to run once, later, on any
  thread: never inline, since a wake may come from inside Rust. Each wake that lands while
  the future polls polls it again, and a future has one poller at a time, since awaiting
  it moves it. A future whose output is its input's, as `within` returns, rethrows an
  exception the input raised from `poll`, `get`, and `co_await`; when the input's poll may
  throw, it takes `then(exec, on_value, on_error)`, which calls `on_error` with that
  exception's `std::exception_ptr` instead, while a Rust error still reaches `on_value`.
- A **future C++ implements** is any value with `bool poll(const api::waker &)`, or
  `std::optional<T> poll(const api::waker &)` for a function generic over its output, such
  as a binding's `future` of `void`, which Rust takes by value, polls from any thread until it
  returns true, and destroys once done with it. One a poll borrows pinned, as
  `Waiter::poll_future` does, the future that poll makes owns. One of a concrete output
  `T` has `std::optional<T> poll(const api::waker &)`, for a `Result` an `api::result<T, E>`,
  whose value or error the ready poll lowers and sets on the polling thread; a throw aborts.
- A **waker** is a shared callable, which Rust may call from any thread. One Rust returns
  wakes through Rust and drops with its last copy.
- **The contract** is checked when the program loads, before any other call: a header
  and a library from different builds abort.
- **A binding's library exports none of it.** A build of `--features kotlin`, `python`,
  or `node` alone exports no generated `<prefix>_*` function, only its runtime's
  entry points (`Java_*`, `PyInit__<prefix>` and `PyModExport__<prefix>`,
  `napi_register_module_v1`) and anything the facade exports itself, since none looks a
  `<prefix>_*` function up by name: its generated build script sets `rust2_ffi_c_abi` unless a binding
  feature is on and neither `web` nor `c`, whose callers name the functions, is.
  Without it, each C function is a private `extern "C"` the linker drops or inlines into its one caller,
  so the library has fewer symbols and less code. C, C++, Go and Swift require
  `--features c` for retainable strings, the `_ref` twins, their value conversions and release
  functions, `<prefix>_ref_bytes`, `<prefix>_buf_as_ref`, and `<prefix>_str_as_ref`.

## Kotlin

`<prefix>.kt` is Kotlin for the JVM and Android over the crate's JNI functions, which
`--features kotlin` builds into a library of its own, with no C function exported, loaded by `System.loadLibrary`, or on a
desktop JVM from a jar bundling it: when the class path holds `<prefix>/<prefix>.natives`,
whose lines name a Rust target and a library file, the host's `<prefix>/native/<target>/<file>`
is copied to a private directory under `java.io.tmpdir`, which must allow executing it, and loaded from there, and a host it lacks fails
the load naming the targets it has. A file ending in `.xz` is decompressed as it is copied, by XZ for Java
(`org.tukaani:xz`), which the loader reaches by reflection, so the Kotlin compiles without it, and whose
absence fails the load naming it. It needs
kotlinx-coroutines. It is not Kotlin Multiplatform, since Swift has its own binding and
Kotlin's Swift export is Alpha in 2.4. ART keeps the thread runnable across an `@FastNative`
call. The export requires both a bounded, nonblocking Rust body (`no_block`) and
bounded JNI glue without Kotlin calls. Even a primitive getter that can throw a
borrow error needs a Kotlin exception factory, so it uses ordinary JNI.
`_Native`'s first call registers each through `RegisterNatives`, since ART binds such a
method by its name only from Android 12, and the rules keep each. `rust2/std/FastNative.kt`
declares the annotation for a build whose classpath lacks it: the JVM, or an Android SDK
below API 34, where it became public. An Android build against SDK 34 or later leaves the
file out, as android.jar's own class serves, and a build from source of two exports in one
app compiles one copy of `rust2/std/`, as D8 refuses a class defined twice. Each value crosses JNI as a scalar, a handle as a `Long`, bytes passed
in as a `ByteArray`, bytes returned as their owner, a block of numbers as its primitive
array, and anything else encoded into a `ByteArray` as its C struct holds it. A record a
call takes or returns directly, or in an `Option`, crosses as its scalars, a nested
record's included, and an opaque value as its 64-bit words, as JNI parameters in, after a
`Boolean` saying whether an `Option` is `Some` and zeros for `None`, and through a
`LongArray` each thread keeps out, with only a record's other fields encoded;
an opaque value of one word returns as that `Long`. Past the 255 slots a JVM method takes,
the rest cross encoded.

A returned borrow keeps its lenders reachable. One of a `Send` but non-`Sync` value remains
pinned to the thread that created it, so pass it only on that thread, as Rust requires for
that value.

- **Files**: a build compiles each `.kt` file the binding writes in `kotlin/`. A file's
  top-level functions, codecs, and constants compile into one class, whose constant pool
  holds at most 65535 entries, so past 512 KiB of them, about 20000 entries, they continue
  in `<prefix>_2.kt`, `<prefix>_3.kt`, and on, in order, each of whole declarations, while
  the types and `_Native` stay in `<prefix>.kt`. Each file of a split binding is a part of
  one `@JvmMultifileClass` named as `<prefix>.kt`'s own class, `<Prefix>Kt`, as `MoqKt`, so
  Kotlin calls each function by its name in the package, and Java calls every one, whichever
  part declares it, as a static of that class, as it would in a binding of one file. That
  class holds a method forwarding to each, about 3.5 entries apiece, so it fits about 18000
  top-level functions: the shapes nightly's 8000 take 28000. A binding whose top-level
  declarations fit one file is that file alone, without the annotations.
- **Names** are in a package of the prefix: types in PascalCase without it, members in
  camelCase without their type's name (`moq.TrackProducer.appendGroup`). Pascal case
  loses where segments split, so two types whose names would match each keep a `_` at
  every split after the leading segments they share: moq's `tokio::ConnectError` and
  `tokio::connect::Error` are `TokioConnectError` and `TokioConnect_Error`. Two that
  still match, as segments apart only by case do, take a trailing `_` after the first by C
  name, as does a type named as the runtime or a generated class. Any other top-level name,
  such as a function's or an exception's, takes a trailing `_` where a type, the runtime, or
  an earlier name has it. A keyword is quoted in backticks, and a member named as one Kotlin
  gives its type takes a trailing `_`. Names of one scope that Kotlin spells alike, such as
  the fields `new` and `new_` in camel case, are kept apart in any order, as C++'s are: one
  spelled as its Rust name keeps it, and the rest take a trailing `_` until free, in Rust's
  name order (`new_` and `new`). A companion's functions are a scope apart from the
  instance's. A call's parameters are kept apart the same way, but by a number, since the
  call's own locals end in `_`: Rust's `(new_, new)` are `(new2, new)`, so a named argument
  reads as Rust's. A constructor such as `new` stays a companion function: `Counter.new(1)`.
- **Objects** are classes owning their handle, `AutoCloseable`, which each call holds
  until it returns, so the handle is freed only once no call holds it; a call after
  `close()` throws. Of a checked type, `close()` drops the value through Rust's own
  `_drop`, as Rust's `drop` would, and throws instead while a call borrows the value, as
  Rust refuses that drop, leaving the value to a later `close()`; one no call holds, as
  soon after its return, takes the value through `_drop` and frees the handle in the same
  crossing. A `close()` meeting that crossing waits until Rust commits or refuses the drop,
  then decides again: once refused, the object is open, so it throws too while the borrow
  stands, and closes if it ended meanwhile. Rust runs none of the program's code on the
  closing thread before it commits, not even the drops other threads left that thread,
  which it runs after the value's own; a refused close runs them and tries again. So a
  `Drop` that calls back into Kotlin, from any thread, finds it closed. Of any other type,
  `close()` frees the handle, and throws while a call holds it. A returned object waits in
  a nursery of the last 64 its thread returned, where `close()` frees it without the GC's
  registration, a phantom reference linked into a list under a lock. One never closed is
  registered once pushed out, by 64 later returns on its thread or with its nursery, which
  the thread holds only weakly, so a collection reaching it while it is not returning, as a
  full one does, drops it; then
  the GC frees it once it collects it, on a daemon thread a phantom reference queue feeds,
  which every export in the app shares. A `self`
  method, or passing the object by value, moves its value out and closes it once the call
  returns. `Clone` is `clone()`, `PartialEq` is `equals`, and `Hash` is `hashCode`, Rust's
  hash folded as `Long.hashCode` folds it, or 0 without one. `PartialOrd` is
  `partialCompareTo`, null when unordered, and `Ord` makes it `Comparable`, whose
  `compareTo`, and so `<`, is Rust's `cmp`: an object and its borrows compare in any mix,
  as each is the same `BookRef`; an enum class's `compareTo` stays Kotlin's
  own by declaration order, which Kotlin makes final. A value that is not `Send`
  throws an `IllegalStateException` when used on another thread than the one that made
  it, and closed or collected on another, it drops on its own at its next call or as it
  exits. A future that is not `Send` made from none lives on a home, so a coroutine a
  dispatcher resumes on any thread polls it; one a value's method makes stays on that
  value's thread.
  A field is a `val`, `firstGet`, and its setter a function, `firstSet(value)`, named as
  the C ones, since setting an object moves it in and closes its handle, which an
  assignment would hide.
- **Checks**: a borrow or move Rust's rules refuse, such as a `&mut` borrow of an object
  another call borrows, or a move out of one a closure was lent, throws an
  `IllegalStateException` naming the function and the rule, before any Rust code runs, so the call changed nothing.
- **Borrows** are `AutoCloseable`: a `rust2.std.Ref<T>` for `&T`, and a `RefMut<T>`, which
  also passes as a `Ref<T>`, for `&mut T`. Every export returns the same types, but each
  borrow stays its own library's: another export's call throws a `ClassCastException`. Rust lends one from an object, a value it holds, or another
  borrow, and each use throws an `IllegalStateException` once its lender was closed, moved,
  or borrowed exclusively. A borrowed object is a `BorrowedBook` or `BorrowedBookMut`: a
  `&Book` parameter takes a `BookRef`, which a `Book` and both of those are, and a
  `&mut Book` one a `BookRefMut`, which a `Book` and a `BorrowedBookMut` are.
  - A value converts into a borrow of a copy Rust holds until the borrow closes, or the GC
    collects it: `val label = Label(Str("red cedar"), null, null).asRef()`, then
    `labelName(label)`, any number of times, and `asMut()` for a `&mut` parameter, whose
    changes stay in the borrow: `copy()` reads them back, where Rust can clone the value. A
    value holding a handle converts by `intoRef()` and `intoMut()` instead, which move each
    handle to Rust, a `Copy` object's included. Closing the borrow ends all a call lent from
    it, and throws while a call or an unfinished future uses it or anything lent from it. A `&mut` of a list, text or bytes, or of a value holding an object no
    copy can share, takes a `Mut` instead.
  - `T` is the value's Kotlin type where one Rust type alone has it, and otherwise an
    interface naming the Rust type, which has no value: `labelName(label)` is a
    `Ref<RustString>`, apart from `firstWord`'s `&str`, a `BorrowedStr`. The conversion
    into such a borrow names the type too, as `points.asRefVecPoint()` does for a
    `&Vec<Point>`, beside `points.asRef()` for a `&[Point]`. The JVM erases `T`, so a call
    given a borrow of another type, through an unchecked cast or from Java, throws a
    `ClassCastException`.
  - The conversions, `copy()`, and a borrowed record's or enum's methods are extension
    functions of the export's package, so a file calling them imports it whole, as
    `import api.*` does. A method that may lend from its receiver is the borrow's alone, as
    `label.words()` is, since a value passed for one call has nothing to lend from.
  - A parameter read only during a synchronous call is an `Arg<T>`: the value itself, or a
    borrow of it, chosen for each parameter. A `Str`, a `Bytes`, and a plain record are each an
    `Arg`, and `Arg.of(list)` makes one of a list or an array, or the
    `of` of the interface naming its Rust type, as `RustSliceBytes.of(parts)`. Any other shared borrow, as
    of a value an `async fn` borrows or a return is lent from, takes a `Ref<T>`.
  - A borrowed error is thrown as an exception holding the borrow, such as
    `BorrowedStringException`, whose message names only its type, so throwing one reads
    nothing from Rust. Text and bytes lent mutably are a `BorrowedStrMut` and a
    `BorrowedBytesMut`.
- **Records** are data classes, compared by their fields, and **enums** an `enum class`,
  or for one with data a sealed class of a data class per variant. `Display` is
  `toString()`, `Debug` `debug()`, and `Default` a companion's `default()`. An **opaque
  value** is a class with an internal constructor, so only Rust makes one: of no more than
  8 bytes on every target, with no padding, fields of integers, `bool`s, and `char`s alone, nested or not, and a
  built-in derived or std `PartialEq`, a value class over a `Long`, compared by its bits, which
  allocates nothing unless Kotlin boxes it, as in a `List` or a nullable; otherwise a class of a `Long` for each 64-bit word of its bytes, which allocates
  nothing where the JIT sees it does not escape, whose `==` is Rust's, and whose `hashCode` is Rust's `Hash`, or 0
  without one, since none Kotlin computes agrees with its `==`. Either is shared by reference, so it never changes: a `&mut
  self` method, a field's setter included, returns the value as the call left it,
  `x = x.add(o)`, and beside Rust's own return, a `Pair`, or each element of its tuple,
  `val (y, n) = x.take()`. So does a record's or an enum's `&mut self` method:
  `walk = walk.step(2u, "b").first`.
- **Shared types.** `Arg`, `Bytes`, `Waker`, `Mut`, `Unsigned`, the borrows above but a
  borrowed object's, and the std values below are the
  `rust2.std` package's, which every export's file imports, so two exports in one app agree
  on them: one export takes the `Bytes` another returned. Each export writes its sources
  under `kotlin/rust2/std/`, and its Maven package requires the published one,
  `ai.kixel:rust2-std`. `_Native`'s first call registers the native methods a `Bytes` reads
  Rust's buffer through, alike from every export's library, as each reads through the
  buffer's owner, and frees a lent one through the library that lent it, whose budget below
  it counts against. `_Native` refuses to load beside a package of another std ABI, its
  `rust2.std.ABI`. What only a generated binding uses, such as `Bytes.lent` or the handle each
  object and borrow owns, is opt-in under `rust2.std.RuntimeApi`, and a public type's such
  functions and properties are hidden from Java.
- [Interned inputs](#interned-inputs) take `rust2.std.StaticStr` and `rust2.std.StaticBytes` instead of the ordinary text and byte types below.
- **Bytes** are a `Bytes`. Passed in, Rust's own are shared with no copy, and Kotlin's,
  which `Bytes(ByteArray)` and `Bytes(ByteBuffer)` hold without a copy, are copied once
  into a buffer Rust takes, at a call's top level or in a record; those Rust lends a
  closure or trait method are copied. A direct `ByteBuffer`'s, as a `MediaCodec` output
  is, are copied straight from its memory, from its position until its limit when made;
  a heap one's array is shared, or copied when made if it is read-only. Writing a direct
  buffer's bytes while a call copies them, or reading them while one copies into it, is a
  race whose bytes are undefined; a buffer Android made inaccessible, as `MediaCodec` does
  on releasing it, throws `IllegalStateException` before Rust reads it. A `Bytes` is
  read only through `size`, `get`, `slice`, `copyInto`, and `toByteArray()`, so no view of
  Rust's memory escapes and no read meets it freed; `copyInto(ByteBuffer)` copies into a
  buffer at its position once, as `put` does, straight into a direct one's memory, such as
  a `MediaCodec` input's. Up to 1 KiB are copied, which costs less than the GC's cleanup;
  longer ones stay in Rust's buffer, each read a JNI call that passes the buffer's owner,
  which JNI keeps reachable until the call returns, and are freed once the GC finds no
  `Bytes` reaching them, slices included. The GC sees none of Rust's buffers, so each
  library lends at most 64 MiB at once, freed or not; past that, longer ones are copied too, and that
  garbage in Kotlin's heap runs the GC, which frees them. On ART, which puts each copy of
  12 KiB or more in its large-object space at several times a lend's cost, Rust asks the
  GC to collect, from a thread of its own, once 32 MiB are lent, and again only after
  frees bring them under 16 MiB, so lent bytes a program keeps never make it collect over
  and over. A `Bytes` equals and hashes by its contents, wherever each keeps them, so a
  record holding bytes does too; Rust's lent ones are copied across in one call to compare.
  Text is the runtime's `Str`, its UTF-8, made of a `String` by `Str(text)`, which throws for
  a lone surrogate, which UTF-8 has no form of, or of bytes by `Str(utf8)`, which copies them
  and throws unless they are UTF-8, and read by `toString()`: a call copies its UTF-8 out of
  the JVM, which the JNI glue reads as text unchecked, once for a `&str` and again where Rust
  takes a `String`, and a `Str` equals, hashes, and orders by its
  bytes, as Rust's text does. A `char` is the runtime's `Scalar`, a value class of its code
  point, made of an `Int` or a `Char`; `usize` and `isize` its `USize` and `ISize`, value
  classes of a `ULong` and a `Long` no wider than the process's pointers, as a 32-bit
  Android app's are, a width each library checks is its own as it loads; a `NonZero<T>` its
  `NonZeroU8` through `NonZeroISize`, a value class of `T`'s Kotlin type; `u128` and `i128`
  its `U128` and `I128`, classes of a `java.math.BigInteger`, not value classes, which Java
  would see as the unchecked `BigInteger`; and a `NonZero<u128>` or `NonZero<i128>` its
  `NonZeroU128` or `NonZeroI128`, a class of a `U128` or `I128`. Each throws
  `InvalidValueException`, an `IllegalArgumentException`, as it is made of what Rust's type
  cannot hold, so a call checks none; one a closure or trait method throws unwinds Rust to
  the Kotlin call that reached it, which throws it on, even from a home that ran the call
  while Kotlin's thread waited, as a future that is not `Send` is made and polled on one,
  where any other exception aborts. `Option<T>` is
  `T?`, and `Option<Option<T>>` `rust2.std.Option<T>?`, only its inner option wrapped, as
  `Option.Some(v)` or `Option.None`, since `T??` is `T?`; a tuple `Pair` or
  `Triple`, or else a generated `Tuple<n>`, and also `Tuple2` or `Tuple3` when it holds a
  numeric array or a float anywhere, records included, since `Pair` and `Triple` cannot
  compare them as Rust does (so a `BTreeMap<String, f64>` is a `List<Tuple2<Str, Double>>`), and an `Err` a thrown `<E>Exception`
  holding it, whose message is its `Display`, a checked `Exception` each function that throws it declares with `@Throws`, so Java can catch it. A `()` error is the runtime's
  `rust2.std.UnitException`, whose `error` is `Unit`. A `Result` inside another value, as
  in a `Vec<Result<T, E>>`, is a `rust2.std.Result<T, E>`, `Result.Ok(value)` or
  `Result.Err(error)`, which a file importing `rust2.std.*` names apart from Kotlin's own
  as `kotlin.Result`. A `[u8; N]` is a generated `ArrayU8x<N>`,
  which copies the `ByteArray` it is made of and throws `IllegalArgumentException` unless
  it holds exactly `N` bytes.
- An **`Arc<T>`** of an exported object is the object's class. Returned, it is an owned
  object sharing the `Arc`, whose `&mut self` methods and moves throw
  `IllegalStateException`, as an `Arc` lends its value only shared. Passed in, it is lent
  as a `&T` is, holding the handle for the call: one sharing an `Arc` gives Rust another
  count of it, and an owned one's value moves into a new `Arc`, so a later use of that
  object throws `IllegalStateException`, as after a move.
- **Std values** no Kotlin or Java type holds exactly are the runtime's own, each holding
  every Rust value and made only of valid ones, with conversions to and from the
  idiomatic type that throw `IllegalArgumentException` where the other cannot hold a value
  exactly. A `Duration` is a `Duration` of `secs: ULong` and `nanos: UInt`, made from and
  converted to a `kotlin.time.Duration` (`Duration(5.seconds)`, `toKotlinDuration()`),
  which is never negative or infinite in Rust and drops what is below a millisecond past
  about 146 years. A path is a `PathBuf` of the OS's bytes, any on Unix and WTF-8 on
  Windows, made from them or from a `String`, and converted to one or to a
  `java.nio.file.Path` by `toText()` and `toPath()` (Android's `java.nio.file` starts at API 26), which throw where it is not UTF-8;
  its `toString()` shows what is not as U+FFFD, as Rust's `display` does. An `IpAddr`
  is a sealed `IpAddr` of an `Ipv4Addr`, a value class of its bits, or an `Ipv6Addr`,
  each kept of its family, so an IPv4-mapped address stays IPv6, and a `SocketAddr` a
  sealed `SocketAddr` of a `SocketAddrV4`, a value class of its address and port, or a
  `SocketAddrV6`, which keeps its flow label and scope; each prints as Rust does, and
  converts to and from `java.net`'s, which has no unresolved address in Rust, no scope in
  an `IpAddr`, and no flow label in Java. A `Vec<T>`, `&[T]`, `Box<[T]>`, `VecDeque<T>`,
  `BinaryHeap<T>` (in `into_vec`'s order), `SmallVec<[T; N]>`, or `[T; N]` of a
  fixed-width integer other than `u128`, or of a float, but for a `Vec<u8>`, `&[u8]`,
  `Box<[u8]>`, or `[u8; N]`, which are bytes, is Kotlin's primitive array of it: `ByteArray`,
  `ShortArray`, `IntArray`, or `LongArray` for `i8` through `i64`, `UByteArray`, `UShortArray`,
  `UIntArray`, or `ULongArray` for `u8` through `u64`, which a caller uses under
  `@OptIn(ExperimentalUnsignedTypes::class)`, and `FloatArray` or `DoubleArray`. It
  crosses whole: passed or returned directly, in one JNI array copy, and inside another
  value, in one bulk copy into or out of its encoding. A record, variant, or tuple holding
  one, or a float anywhere, compares and hashes it by its contents and its floats by IEEE
  `==`, as Rust does: NaN equals nothing, itself included, and -0.0 equals 0.0. Any other of these is
  a `List`, and passing a `Vec` by value closes each object in it once the call returns. A
  `HashSet<K>` or `HashMap<K, V>` crosses as a Kotlin `Set` or `Map`. Records hash every
  field, including maps and sets, independently of insertion order. Immutable structural
  keys such as a derived record of integers cross directly. Use `rust2.std.Key(value)`
  for lists, numeric arrays, `Bytes`, custom Rust equality or hashing, and records
  containing them or ordinary paths, trees or non-byte arrays. Its `clone()` returns
  independent containers with the same Rust handles. Import it under an alias when the
  export also defines `Key`.
- **Key conversions** apply recursively. Use `PathKey("a//b")` to retain the spelling
  while comparing as the host's Rust paths do. A loaded export supplies the components.
  A singleton set can be the first call's argument. Before building a multi-element
  set or a tree that hashes paths, call the export's loader once, for example
  `api.loadApiPathKeys()` (Java `ApiKt.loadApiPathKeys()`). Any earlier native call
  also loads it. Comparing or hashing paths without a loaded export throws
  `IllegalStateException`. Use `BTreeSetKey(items)` and
  `BTreeMapKey(pairs)` to collapse duplicates immediately, keeping the last equal key
  and value. Rust sorts on return. Fixed arrays use classes such as `ArrayU32x2(listOf(1u, 2u))`.
  Ordinary tree parameters, results and fields remain ordered lists. A record snapshot
  applies these conversions to the corresponding fields and returns ordinary fields on
  `clone()`. A `[T; N]` passed in of
  any other number of items throws `InvalidValueException` before the call, as Kotlin has no
  array type of a fixed length.
- **Traits** are interfaces; once Rust drops an implementation, it is closed if
  `AutoCloseable`.
- **Plain Java** compiling against the same classes reaches what Kotlin does. A
  companion's function is `@JvmStatic`, a static of the class. A JVM name Java cannot
  call takes a trailing `_` on the JVM alone: a keyword of Java's, as `new_()` and
  `default_()` are, a method of `Object`'s, or a field's getter, as `getX_()` beside `x`.
  An unsigned integer is the signed primitive of its bits: Kotlin gives a function taking
  one, and a member returning one, a mangled JVM name such as `count-pVg5ArA`, which
  `@JvmName` pins to its own. One nullable or generic is Kotlin's box, which
  `Unsigned.box(int)` makes and `Unsigned.bits(UInt)` reads, for each width. Any other
  value class, an opaque value's, `Ipv4Addr`, or `SocketAddrV4`, is its class, never the
  bits Rust would read unchecked: a function passing one is Java's through an internal
  bridge of its JVM name, the Kotlin one's taking `-kotlin`, which an object and each of its
  borrow classes have rather than their `BookRef` interface, and a value class's member,
  which Kotlin compiles to a static `@JvmName` cannot rename, is a static of its class
  taking the value first, as `Ticket.number(ticket)`. A record, variant, range, or
  exception holding an inline class, whose constructor Kotlin makes synthetic, is made by
  a static `of` of its fields, as `Packet.of(seq, payload)`; the runtime's `Duration.of`,
  `Ipv4Addr.of`, `SocketAddrV4.of`, `SocketAddrV6.of`, and each checked value class's `of`, and
  its `Ipv4Addr.bits`, `SocketAddrV4.ip`, each `port`, and each such class's `value`, stand in
  for what Kotlin mangles of theirs; `Str`, `U128`, `I128`, `NonZeroU128`, and `NonZeroI128` are classes, which Java makes with `new`. A trait
  with a method Kotlin mangles, or named as a keyword of Java's, nests an interface `Java`
  of its methods, each unsigned integer the signed one of its bits, an `Ipv4Addr` or
  `SocketAddrV4` its sealed interface, and a checked value class (`Scalar`, a `NonZero`,
  `USize`, or `ISize`) what it holds, made one as Kotlin gets it back, while `Str` and the
  128-bit integers cross as their classes. `Log.of(java)` wraps one in the trait, closing
  it as Rust drops it if it is `AutoCloseable`. An extension of a borrow or
  a value is a static of the export's class taking it first, named by the type where the JVM
  would not tell two apart: `ApiKt.asRef(label)`, `ApiKt.asRef_slice_u32(ints)`,
  `ApiKt.copy_Label(label)`, `ApiKt.Label_words(label)`. `Arg.ofUnsigned(ints)` views an
  array of unsigned integers. A data class's `copy` and `componentN`
  of an inline class, and `Duration`'s conversion to `kotlin.time.Duration`, itself an
  inline class, stay Kotlin's.
- **Closures** are function types, which Rust calls from any thread: one lent for a call
  only during the call, and one Rust keeps, as `Spawned.new` does, until it drops it,
  when it deletes its global reference and the GC may collect it. An object it lends is
  closed once the call returns. One returning a `Result` returns its value and fails by
  throwing the `<E>Exception` a function's `Err` throws, as `StringException(Str("…"))`; any
  other exception aborts, as a callback's does.
- A **reader** is a `java.nio.channels.SeekableByteChannel`, which a `FileChannel` or
  `Files.newByteChannel` is, and the one standard interface with both reads and absolute
  seeks. Rust reads and seeks it only during the call, from any thread, one call at a
  time: each read fills a `ByteArray` Kotlin allocates, which Rust copies out of, so no
  view of Rust's memory escapes to a channel that keeps its buffer. A seek from the start
  past `Long.MAX_VALUE`, as Rust's `SeekFrom::Start` takes a `u64`, calls `seekStart` of a
  channel that is also a `StartSeekable`, or a `StartSeekable.Java`, whose offset is a
  `Long`'s bits, as Java implements it. An `IOException` it throws, or a seek before the
  start or past `Long.MAX_VALUE` it cannot take, is Rust's `io::Error` of its message; any
  other exception aborts.
- **Futures** are `suspend fun`s, which resume on the coroutine's dispatcher, as C++ resumes
  on its executor, and never inside a wake: an `Unconfined` one resumes on `Default`. Cancelling the coroutine frees the future and
  loses nothing. Each call is its own future, so it has one poller. The call polls it once
  before suspending, and makes the waker it parks on only if that poll pends.
- A **stream**'s `asFlow()` is a cold `Flow` of what its `next` yields, ending at null or
  with what `next` throws: each collection calls `next` once per item, and cancelling it
  cancels the pending `next`.
- A **future Kotlin implements** is a `suspend () -> Unit`, which Rust's first poll
  launches in the calling coroutine's context, on its dispatcher, or on `Default` for one
  that does not dispatch. It runs on a job of its own, so the caller never waits on it,
  which the caller's job cancelling cancels, as does Rust dropping it; one dropped before it
  starts never runs. Once cancelled, it ends unfinished, so a cancelled call reports the
  cancel even if the lambda returns. One that throws otherwise aborts. A poll borrowing
  one, as `Waiter.pollFuture` does, is a `suspend fun` taking it, whose future owns it.
  One of a concrete output is a `suspend () -> T`, whose value the ready poll lowers on
  the polling thread, attached to the JVM; for a `Result`, the lambda fails by throwing the
  error's exception, as a call throws it, whose error Rust takes, and any other aborts.
- A function **generic over its input future's output**, as `within` is, takes a
  `suspend () -> T` and returns `T`: `suspend fun <T> within(polls: UInt, future: suspend
  () -> T): T`. What the lambda returns, or what it throws, crosses Rust as a payload
  holding a global reference, which Rust deletes from any thread if it never hands it back.
  One handed back returns its value, or throws the very exception the lambda threw, with
  its own stack trace; a payload of another producer aborts before Kotlin reads it. An
  input whose output Rust only drops, as `both`'s `first`, is a `suspend () -> Any?`.
- A **waker** is a `Waker`, which Rust may call from any thread. One Rust returns wakes
  through Rust, and the garbage collector drops it.
- A function taking a **JNI env**, `&mut jni::Env`, exports to Kotlin alone, since no
  other language has one to pass: its Kotlin function leaves the env out and passes its
  calling thread's, as `tokioTlsInitAndroid(context)` does for moq's `init_android`. A
  `jni::objects::JObject` it takes is an `Any?`, the reference Kotlin passed, which Rust
  holds only during the call. A Java exception its Rust leaves pending is what Kotlin
  gets, as from any native method, in place of what the call returned, which drops
  first. Any other JNI type, an env taken any other way, a `JObject` with no env to hold
  it under, two envs, one lent to a future or a trait Kotlin implements, or one beside a
  `&mut` value, whose change the exception would lose, is refused.
- **The contract** is checked when the library loads, before any other call: a Kotlin
  file and a library from different builds throw. That first call also notes the JVM and
  `_Native` for the calls Rust makes into Kotlin, so the library defines no `JNI_OnLoad`,
  and the crate it exports may define its own, as moq-ffi's does.
- **Shrinking**: `<prefix>.pro` keeps what the JNI glue finds by name, `_Native`, its native
  methods, and the Kotlin functions Rust calls, while R8 strips and renames the rest. It
  also stops R8 merging the classes behind the borrow interfaces, as R8 9 (build-tools 37)
  merges two that inherit one signature's default from different interfaces, whose call
  then throws `IncompatibleClassChangeError`. An Android library ships it as a consumer
  rule (`consumerProguardFiles`), which its AAR carries to each app that shrinks it.

## Python

A borrow Rust returns is a `Ref[T]`, or a `RefMut[T]` for a `&mut`: `shelf.book(0)` is a
`BookRef`, the `Ref[Book]` with `Book`'s `&self` methods, and `shelf.book_mut(0)` a
`BookRefMut` with its `&mut self` ones too. `.clone()` copies the value out where it is
`Clone`; nothing is cloned otherwise. A borrow keeps its lender alive, but moving the lender
out, or borrowing it exclusively, ends the borrow, whose next use raises `ValueError`. A
`&mut [u8]` is a `SliceU8RefMut` and a `&mut str` a `StrRefMut`, which only read. A sized
`Copy + 'static` value, such as an `int`, crosses by copy.
As in every binding, a borrow lacks the methods with no checked form, an `async` one of a type
that is not `Sync`, and an `Option<&T>` parameter takes an owned handle alone.

A `&T` object parameter takes a `Book`, `Ref[Book]` or `RefMut[Book]`, and a `&mut T` one a
`Book` or `RefMut[Book]`. Each call checks the borrow the same way whichever it is passed.
A value Python holds itself passes directly where the call can view it: text, bytes, records
and slices, to a function that keeps and returns no borrow of it. Any other borrow, and a
`&mut` of a value that is not a container, is lent by a conversion:

```python
with label.as_ref() as lent:
    print(api.label_name(lent))
with label.as_mut() as edited:
    api.rename_label(edited, api.Str("b"))
    label = edited.clone()
```

A record or enum converts by `as_ref()` and `as_mut()`, or, holding handles, which move, by
`into_ref()` and `into_mut()`. A type with no class of its own converts by a function, such
as `str_as_ref(text)`, or `slice_u8_as_ref(data)` for a `&[u8]`. Each copies into Rust's storage and leaves the original unchanged.

A `Loan[T]` has none of `T`'s methods: only entering it gives the `T`, and leaving it,
even by an exception, ends it, after which a kept `T` raises `ValueError`. It is entered
once. Those conversions return one, and so does a method returning a guard, as in
`with ledger.edit() as draft:`. A call already using the value finishes before Rust drops it.

`<prefix>.py` is Python over a CPython extension that `--features python` builds into a
library of its own, with no C function exported, on the stable ABI, so one build loads in CPython 3.11 and later with a GIL.
It exports PEP 793's `PyModExport_<prefix>` and `PyInit_<prefix>`. A free-threaded CPython
refuses it at import with an `ImportError` from the module, which would otherwise crash
loading it before 3.15. The module
loads the library from beside itself: `lib<prefix>.so`, `lib<prefix>.dylib`, or
`<prefix>.dll`. Its glue, about 40 times as fast as `ctypes`, reads each Python value into
the Rust value and calls the facade's own function, with no C ABI between, so its build compiles
none of the C functions in `src/c.rs`. A call is one crossing, which releases the GIL while Rust
runs, so Rust may call Python back from any thread meanwhile. Every handle it borrows or moves
is checked before any value moves, so a refused call leaves each as it was. A bounded call keeps it: one whose body,
and each `Deref`'s on the way, the export proves from their MIR to run no code but std's in a
bounded number of steps, and whose glue runs none either, or a `PartialEq` or `Hash` of a
built-in derive, or std's, down to primitives. The glue may allocate, as for a handle, text or
a list it returns, only where no crate sets a `#[global_allocator]`. It releases the GIL where
it would run a crate's `Clone`, `Drop`, `Display`, or key's `Ord` or `Hash`, use a value that is
not `Send`, or check a borrow lent through another than one value's handle. A bounded call waits
on no lock another thread holds across Python, so it cannot deadlock on the GIL (`CallClass` in
`c/src/abi/class.rs` gives the argument, and `nightly/extract/src/leaf.rs` the proof), but holds
it while the glue copies what it takes or returns, as long as that is. Node's addon makes a
bounded call without serving its JavaScript thread, and Kotlin one that allocates nothing and
checks no handle as `@FastNative`. The proof reads the MIR of the profile the export
checks, release by default, with every arithmetic overflow asserted, which a profile may
turn off but a build script cannot see; a build under another profile releases the GIL
across a bounded call too ([Targets](#targets)). So `demand.start()`, which returns a field, costs
27 ns, against 65 releasing the GIL, and 0.1 us on four threads at once, against 1.8
([the benchmark](../bench/ffi/README.md#leaf-calls)).
Each function, method, and property but an `async def` is the extension's own, bound in
the module or set on its class as it loads, so a call enters it with no Python frame
between; the Python declares them under `typing.TYPE_CHECKING`, for type checkers. They
take arguments by position or keyword, raise as a `def` would, and carry their
docstrings and signatures. The module passes mypy and pyright, both strict, so a typed
caller imports it with no ignores.

- **Names** are in the module: types in PascalCase without the prefix, members in
  snake_case without their type's name (`moq.TrackProducer.append_group`), and two types
  whose names would match kept apart as Kotlin's are (`TokioConnect_Error`), as are
  top-level names that clash. A keyword, a member Python gives every such class, or a
  method named as a field takes a trailing `_`, as does a field named as a member a trait
  gives its type (`default_` beside `Default`'s `default()`). A member or top-level name may be a
  builtin's (`bytes`, `int`): the module reads each builtin through an alias (`_bytes`).
  Constructors such as `new` stay static methods: `Counter.new(1)`. The module's `__all__`
  lists every export, so `from moq import *` reaches one whose Rust name starts with `_`
  too, and none of the module's own imports or helpers.
- **Objects** are classes owning their handle, freed once their last reference goes,
  except that a `Loan` closes its guard on context exit. A `self`
  method, or passing the object by value, moves its value out, after which a call raises
  `ValueError`. An `Arc<T>` of one is its class too: one Rust returns shares the `Arc`,
  so a `&mut self` method of it raises `RuntimeError`, and one passed in is lent as `&T` is,
  but an object Python owns moves its value into a new `Arc`, after which a call raises
  `ValueError`. `Clone` is `clone()`, and `PartialEq` is `==`, unhashable unless the type implements `Hash`, which `hash()` hashes it by. `PartialOrd` is `<`, `<=`, `>`, and `>=`, through Rust's `partial_cmp`, each false when the two are unordered. An object, as
  an opaque value and a record, takes weak references (`weakref.ref`). A field is a
  property, `first_get`, and its setter a method, `first_set(value)`, named as the C ones,
  since setting an object moves it in and closes it, which an assignment would hide.
- **Checks**: a borrow or move Rust's rules refuse raises, naming the function and the rule,
  before any Rust code runs, so the call changed nothing: `ValueError` for a value moved out, or a lent object that outlived the one it
  borrows from, as for a closed object, and `RuntimeError` for any other, as for a value
  that is not `Send` used on another thread than the one that made it. Freed on another,
  as the collector or the last reference there frees it, such a value drops on its own
  thread: on the next turn of the event loop that ran there when a call made a value that
  is not `Send`, though the loop calls nothing into Rust, else at its next call or as it
  exits.
- **Records** are slotted classes, written out as `@dataclass(slots=True,
  weakref_slot=True)` would make them, so no `dataclass` runs at import: an `__init__`
  taking each field, `__match_args__`, a dataclass's `repr`, and `__eq__` comparing the
  fields, a float by IEEE `==` even against itself, as Rust does. `dataclasses.fields`,
  `replace`, and `asdict` take one, as its `__dataclass_fields__` is made on its first read,
  and so does `copy.replace`. **Enums** are an `Enum` of upper-case members, or for one
  with data a class of such a record per variant, `Event.Moved(p)`. `Display` is `str()`, `Debug` `repr()`, and `Default` a static
  `default()`. Constants are module or class attributes, made anew on each read unless a
  literal. An **opaque value** is a class of the runtime's `Value`, which holds its bytes
  in place, so only Rust makes or reads one: making one raises `TypeError`. It is shared
  by reference, so it never changes: a `&mut self` method, a field's setter included,
  returns the value as the call left it, `x = x.add(o)`, and beside Rust's own return, a
  `tuple`, with each element of a tuple Rust returns, `x, n = x.take()`. A record's or an
  enum's `&mut self` method returns it alike, leaving the caller's as it was:
  `walk, before = walk.step(2)`.
- [Interned inputs](#interned-inputs) take `StaticStr` and `StaticBytes` instead of the ordinary text and byte types below.
- **Bytes** passed in are any buffer, `bytes | bytearray | memoryview`: `bytes` is read in
  place, and others, which Python may change while Rust reads, are copied. Bytes Rust
  returns owned, or a record holds, are a read-only `memoryview` lending Rust's buffer until it
  and its views are released. Those Rust lends a closure or trait method are copied into
  `bytes`. Text is the runtime's `Str`, a `str` whose constructor raises `ValueError` for a
  lone surrogate, which UTF-8 cannot hold, so a call takes it unchecked, and raises
  `TypeError` for a plain `str`; a `char` is its `Scalar`, a `str` of one Unicode scalar
  value, and a `NonZero<T>` of any width its `NonZero`, an `int` that is not zero, each
  checked as it is made, so `Str("x")`, `Scalar("é")`, and `NonZero(3)`, and returned as one.
  Text Python hands back, as a closure returns or an awaitable produces or raises it, is any
  `str`, checked as it is copied. `u128` and `i128` are an `int`, a float a `float`, whose 64 bits hold an
  `f32`'s NaN as `struct` widens one, its payload shifted up and its quiet bit kept, so a
  signaling one returns exactly where the hardware's conversion would quiet it, `Option<T>` `T | None`, and an `Option` inside it
  `rust2_std.Option[T]`, whose `value` is the `T` or `None`, so `Option<Option<u32>>` is
  `rust2_std.Option[int] | None` and its `Some(None)` `rust2_std.Option(None)`, a tuple a `tuple`, `Duration`
  the runtime's `Duration`, a `NamedTuple` of `secs` and `nanos` as Rust holds them, which
  raises `OverflowError` or `ValueError` passed in out of their range; its `from_timedelta`
  and `to_timedelta` raise rather than lose anything, as a `timedelta` holds only whole
  microseconds up to 999,999,999 days. A `Range` is a `range`, and an `Err` a raised `<E>Exception`
  holding it in `error`, whose `str` is its `Display`; a `()` error raises
  `rust2_std.UnitException`, whose `error` is `None`. A `Result` inside a value, such as a
  list's item, is `rust2_std.Result[T, E]`: `rust2_std.Ok(value)` or `rust2_std.Err(error)`,
  which `match` tells apart. An enum's, or an object's whose
  type is an enum, raises a subclass per variant, `ErrorException.Timeout`, which
  `ErrorException(error)` makes too, so `except ErrorException.Timeout` catches that
  variant alone; one of a variant a `#[non_exhaustive]` enum's crate adds after the export
  raises `ErrorException` itself. A `[u8; N]` is a generated
  `ArrayU8x<N>`, a `bytes` that raises `ValueError` unless it holds exactly `N`; a
  parameter takes any `bytes` of `N`.
- A **path** is a `str`, or any path passed in, which crosses as `os.fsencode` encodes it, so
  one that is not UTF-8 keeps its bytes. A `SocketAddr` is the `socket` module's tuple,
  `(host, port)` or `(host, port, flowinfo, scope_id)`, of that family for `V4` or `V6`.
  An `IpAddr` is an `ipaddress.IPv4Address` or `IPv6Address`, and an `Ipv4Addr` or
  `Ipv6Addr` the one of its family; one passed in with a scope raises `ValueError`.
  A `Vec<T>`, `&[T]`, `VecDeque<T>`, `BinaryHeap<T>` (in `into_vec`'s order), `SmallVec`, or
  `[T; N]` Rust returns is a `list`, and passed in is any iterable other than a `str`,
  annotated `Iterable`, or `Sequence` in a record, which keeps it; a `[T; N]` passed in raises
  `ValueError` unless it holds exactly `N`, before Rust runs. A `HashSet` or `HashMap`
  returns a `set` or `dict` and takes an `AbstractSet` or `Mapping`. Use `rust2_std.Key(value)`
  for records, data variants, sequences, ranges, bounds and keys with custom Rust equality
  or hashing. A key snapshots its inputs. Mutating them or a copy from `key.clone()` leaves
  the key unchanged. Plain records remain unhashable.
- **Key conversions** apply recursively. Use immutable `bytes`, `PathKey("a//b")` (equal
  to `PathKey("a/b")`, retaining `.path`), `SocketAddrV4.from_tuple(("127.0.0.1", 80))`
  or `SocketAddrV6.from_tuple(("::1", 80))`, and fixed arrays such as `ArrayU32x2([1, 2])`.
  Import an export before making a path key. `BTreeSetKey(items)` and `BTreeMapKey(pairs)`
  collapse duplicates immediately, keeping the last equal key and value. Rust sorts on
  return. Ordinary tree parameters, results and fields are lists. A record snapshot
  converts each such field according to its declared type and rebuilds deduplicated
  lists on `clone()`.
- **Handle keys in Python and Kotlin** retain the original handles, even inside a
  `Key.clone()`. Passing an owning collection moves each surviving non-`Copy` handle.
  This invalidates all its aliases, including keys still held by the caller. Hashing
  wrappers checks the handles again. Python may cache a bare tuple's hash. Remove a key
  before changing its equality or hash through an `&mut self` method. Borrowing a
  handle or calling a bag's `&self` method leaves it live. Collections of values can be
  borrowed, but a collection containing non-`Copy` handles cannot. Collections of
  `Arc` handles are return-only.
- **Numeric lists** follow the buffer rules below.
  Any of those lists of a fixed-width integer or float, `u8` (bytes), `u128`,
  `usize`, and `isize` aside, Rust returns as an `array.array` of its typecode, filled in one copy; the extension
  fails to load where a typecode is not exactly as wide as its Rust type. Passed in, it is
  any buffer of exactly those numbers in native byte order, one dimension and C-contiguous, such as an
  `array.array`, a `memoryview` cast to their format, or a numpy array, copied once, since
  another thread may write it while Rust reads; a buffer of another kind, width, or byte order raises
  `TypeError`. A record compares one by its numbers, numpy's included.
  An integer out of its Rust type's range raises `OverflowError`.
- **Traits** are abstract classes an implementation subclasses; once Rust drops one, its
  `close()` is called if it has one.
- **Closures** are any callable, which Rust calls from any thread, one call at a time,
  taking the GIL: one lent for a call only during the call, and one Rust keeps until it
  drops it, when it lets go of its reference. An object it lends is a `FooRef` or
  `FooRefMut`, closed once that call of it returns. What it returns Rust owns: a `Str` is copied, and an opaque value's
  bytes, so the caller's stays its own. One returning a `Result`
  fails by raising the exception of its error, such as `StringException(message)`, whose
  `error` Rust takes. Any other exception a closure or trait method raises prints its
  traceback and aborts, since Rust has nowhere to unwind it to.
- A **reader** is a `ForeignReader`: anything with `readinto` and `seek`, as a binary
  file such as `open(path, "rb")` or `io.BytesIO` has, which Rust reads and seeks only
  during the call, from any thread, one call at a time, taking the GIL. `readinto` fills
  a `memoryview` of Rust's own buffer in place, so a read copies nothing; a view of it
  kept past the read, such as a slice, aborts, as it would write the buffer once it is
  gone. An `OSError` fails Rust's read or seek with its message, and any other exception
  aborts. A value without both methods raises `TypeError` at the call.
- **Futures** are `async def`s, which run nothing until awaited, or for a function that is
  not `async`, an awaitable the call returns. They resume on the running event loop and
  never inside a wake: a wake from any thread queues the future's token and writes a byte
  to a socket the loop reads, without the GIL, or during a call on the loop's own thread,
  writes nothing and schedules the loop's dispatch once the call returns. Cancelling the task frees the future and
  loses nothing. The call polls it once before suspending, except one generic over its input
  future's output, whose value may itself be a Rust future. A future is awaited once,
  as a coroutine is. Futures and wakers run on asyncio's event loop alone: an await or a
  `Waker` where none runs, as under trio, raises `RuntimeError` saying so.
- An **awaitable Python implements** is an `Awaitable[None]`, such as a coroutine, passed
  on a running event loop, where Rust's first poll runs it as a task, or, for a future
  already done, finishes within that poll. Rust dropping it cancels the task or a supplied
  future, started or not, or closes a coroutine it never started; a call that fails before
  Rust takes it closes a coroutine and leaves a supplied future alone. One of nothing that raises,
  or that anything but Rust cancels, prints its traceback and aborts. A function generic over its
  input future's output takes an `Awaitable[_T]` and returns `_T`: the awaitable's value,
  or the exception it raised, a cancel by anyone but Rust included, raised again with its
  traceback where the returned future is awaited. An input whose output Rust only drops is
  an `Awaitable[object]`, and Rust releases what it produced. A value that is not
  awaitable, or a future of another loop, raises at the call. A poll lent one pinned,
  as `Waiter.poll_future`, is an `async def` taking it, whose future owns it. One of a
  concrete output is an `Awaitable[T]`, whose value the ready poll lowers holding the
  interpreter; for a `Result`, it fails by raising the error's exception, as a call raises
  it, whose `error` Rust takes, and any other exception aborts.
- A **stream** is its own async iterator: `async for item in feed` awaits `next()` once
  per item through `__anext__`, which raises `StopAsyncIteration` at `None` and the
  error of a `Result`'s `Err`.
- A **waker** is a `Waker(callback)`, which Rust may wake from any thread, calling
  `callback` on its event loop; `wake()` wakes it from any thread. One Rust returns is a
  `Waker` too, which wakes through Rust and drops with its last reference. Any export takes
  another's: its node gives `std_waker()`, a capsule of a new `std_waker`, which wakes and
  drops through the library that made it.
- **Shared types.** `Duration`, `Waker`, `Mut`, `Loan`, `Ref`, `RefMut`, `ForeignReader`, each record's base, and
  `Option`, `Ok`, `Err`, `Result`, and `UnitException`, which the module names as
  `rust2_std`'s rather than re-exporting, so no exported name clashes with them, are
  the `rust2_std` package's, the PyPI project `rust2-std`, which every export's module
  imports and re-exports, so two exports in one program agree on them. Its `ABI` is the
  library's std ABI, and each module refuses another at import with an `ImportError`.
- **The contract** is checked when the module imports, before any other call: a Python
  file and a library from different builds raise `ImportError`.

## Swift

`swift/<prefix>.swift` is Swift over the C ABI, for Apple's platforms and Linux. It imports
the header as the clang module `<Prefix>FFI`, which `swift/module.modulemap` declares
beside `swift/<prefix>_atomics.h`, the atomics its runtime needs that Swift's standard
library has only from macOS 15: a build puts `swift/` on its import path and links the
static library. It imports swift-collections' `BasicContainers` for `UniqueArray`, which
`rust2-step` builds at the version the tests pin, 1.7.5, and imports and
re-exports rust2-std's Swift, the module `Rust2Std` of [`swift/runtime/std.swift`](swift/runtime/std.swift),
which `rust2-step` also builds. It provides the types every export shares, `Bytes`, `RustDuration`,
`PathBuf`, `U128`, `I128`, `NonZero`, `Option`, `RustResult`, the addresses, `CheckError`, `CallError`,
`UnitError`, and `SeekableReader`, so two exports'
modules in one app agree on them, and a `Bytes` one returns passes to the other as is. It
imports `std.h`'s clang module, `CRust2Std`, whose module map the export writes beside its copy,
so a build puts `include/rust2/` on its import path too, and the header's `rust2/std.h` is that
module's. `Rust2Std` names no export's C function: a buffer Rust returned frees and shares
through its owner's vtable. `_BufOwner`, `Bytes(owner:)`, and the members starting with
`unsafe` are for bindings alone. The raw ones, which break what Rust relies on if misused, are
marked `@unsafe` (SE-0458), so a caller building with `-strict-memory-safety` is warned, and
`Bytes(owner:)` derives its bytes from the owner's buffer, so the two cannot disagree. Every
member is inlinable, so a call into it compiles as one into the export's own runtime, which
`@_spi` would forbid. Build the library with `--features c` for checked references. The generated
module needs Swift 6.4 with no experimental flags, builds in Swift 5 or 6 language
mode, and keeps the macOS 13 and iOS 16 deployment floors. Every
value of a Rust type crosses as one Swift type that holds it exactly, and back unchanged.

- **Names** are as Kotlin's, at the module's top level: types in PascalCase without the
  prefix, members in camelCase without their type's name (`TrackProducer.appendGroup`). A
  keyword is quoted in backticks, and a member named as one Swift gives its type, such as
  `init`, or as a field, takes a trailing `_`, as does a record's field named as a member
  `Display` or `Debug` gives it (`description_`). Names that clash are kept apart as Kotlin's
  are, in any order, a method by its name with its labels: Rust's `delete()` and
  `delete_(a, b)` are `delete()` and `delete(_:_:)`. Parameters have no labels but an optional borrowed object's,
  so a call reads as Rust's, and a
  constructor such as `new` stays a static function, as in `try Counter.new("c", 1)`.
- **Borrowed objects** use one signature per required borrow. For example,
  `borrowing some BookRef & ~Copyable` accepts a `Book`, `Ref<Book>` or
  `RefMut<Book>`. An `inout some BookRefMut & ~Copyable` accepts a mutable
  `Book` or `RefMut<Book>`. Pass owned objects directly without allocating a wrapper.
  All three support shared methods. Only `Book` and `RefMut<Book>` support mutation.
- **Borrowed results** use `Ref<T>` or `RefMut<T>` for checked loans, including
  optional results and tuple elements. For a checked call such as `catalog`,
  use `catch CallError<BorrowError<Ref<Book>>>.err(let error)` and read
  `error.value`. The `.check` case reports a binding failure. Sized `Copy + 'static` shared
  results without embedded loans cross by copy. Text and slices stay borrowed.
  Use `try book.title().clone()` to copy text and `try loan.shared.clone()`
  to read back a mutable value that implements `Clone`. A returned reference
  does not retain its lender. Keep the owner alive through the last use, with
  `withExtendedLifetime` if necessary. Using a loan after the lender is
  freed, moved or borrowed exclusively throws `CheckError`.
- **Borrowed values** that need stable storage take an explicit conversion.
  Use `let text = "one two".asRef()` before `try firstWord(text)`, or
  `var p = point.asMut()` before `try nudge(&p, 3)`. Changes stay in the
  conversion. A type with handles uses `try intoRef()` or `try intoMut()`,
  consuming those handles, including handles to `Copy` objects. Where several
  Rust types share one Swift type, named functions such as `asRef_vec_u8`
  distinguish them. Synchronous calls that cannot return a loan of their
  input also accept a direct view of text, a plain record or a supported
  slice, alongside a checked loan. These calls can now throw.
- **Objects** are noncopyable structs (`~Copyable`) owning their handle, freed in `deinit`,
  so there is no `close()`. Swift checks ownership at the call site. A
  `self` method is `consuming`, a `&mut self` one `mutating`, so its object must be a
  `var`, and a parameter is `consuming` by value, `borrowing` for `&T`, and `inout` for
  `&mut T`. A call on a moved object, or an object lent to a closure kept past its call,
  fails to compile. An `Arc<T>` of one is its type: returned, an object sharing the `Arc`,
  which refuses `&mut self` and a move with a `CheckError`; taken, `borrowing`, as Rust
  shares an `Arc`'s object or moves an owned one's value into a new `Arc` once, after which
  a call on it throws. A tuple holding one is a generated generic struct per arity, such as
  `Tuple2<String, Counter>`, whose fields `_0`, `_1`, ... are its elements, and an array of them swift-collections'
  `UniqueArray`. Since an optional holds one only by consuming it, an `Option<&T>` of one
  is an overload with and without it, labelled by its name, as a defaulted argument is:
  `clamped()`, `clamped(low:)`, `clamped(high:)` and `clamped(low:high:)`, up to two per
  function; `Option<&mut T>` is `inout T?`. `Clone` is `clone()`, and `PartialEq` is `==`, which Swift 6.4 makes
  `Equatable`, and `Hashable` with `Hash`, whose `hash(into:)` combines Rust's hash;
  `PartialOrd` is `<`, `<=`, `>`, and `>=`, through Rust's `partial_cmp`, and with `Ord`
  makes it `Comparable`; `Display` is `description` and `Debug` `debugDescription`, which
  Swift conforms no noncopyable type to yet. A `Copy` object,
  which Rust copies where it takes one by value, and an object thrown as an error, which
  `Swift.Error` requires be copyable, are final classes instead, whose handle a call
  holds until it returns, and moving its value out closes it, after which a call throws. A
  field is a computed property, `firstGet`, and its setter a function, `firstSet(value)`,
  named as the C ones, since setting an object moves it in, which an assignment would hide.
  An object is `Sendable` where Rust lets it cross threads, checking each borrow at run
  time: a class if its type is `Send` and `Sync`, since its holders share it, and a
  noncopyable struct if `Send`, since it only moves. A record, enum, or tuple struct is
  `Sendable` only if each handle it holds is, so Swift's compiler keeps the others on one
  task, and a use on another thread anyway, as after a suspension that resumed elsewhere,
  throws a `CheckError`, or traps in a protocol's member, as Checks says. A type thrown as
  an error is `Sendable` unchecked, since
  `Swift.Error` requires it. A future that is not `Send` made from none lives on a home, so
  any executor awaits it.
- **Checks**: a borrow or move Rust's rules refuse at run time, such as a borrow of a value
  that is not `Sync` on a second thread, throws a `CheckError`, holding the function and
  the rule, before any Rust code runs, so the call changed nothing, but that a call
  consuming an object took it, as its parameter consumes it whether or not the value moves,
  and frees it as a scope's end would. So every function taking an object, as its receiver
  or held in any value it takes, `throws`, whatever else borrows the object, and a
  field read stays a property whose getter throws, except one of a noncopyable value,
  whose getter Swift cannot let throw, which is a method, `firstGet()`. Of an object, or
  a record or enum holding one, `clone()` and a partial order's `<` and its kin throw too,
  but `description`, `debugDescription`, `==`, `hash(into:)`, and a total order's `<` and
  its kin, which `CustomStringConvertible`, `CustomDebugStringConvertible`, `Equatable`,
  `Hashable`, and `Comparable` require and cannot let throw, trap on a failed check, as
  C++'s abort, so every such type keeps those protocols whatever else is exported. A
  noncopyable type's `description`, `debugDescription`, and `<` and its kin witness no
  protocol, which Swift does not conform it to yet, so they throw. A closed
  class anywhere in a call's arguments throws too. A copy a closure returns, which has no
  caller to throw to, traps instead.
- **Records** are structs and **enums** Swift enums, with a variant's data as associated
  values, all `Sendable`. `PartialEq` is `==`, through Rust's, and `Hash` `hash(into:)`,
  making it `Hashable`; `Display` is `description`,
  `Debug` `debugDescription`, each trapping as an object's does when it holds one, and `Default` a static `default()`. An **opaque value** is a struct holding its C
  struct, with no public initializer, so only Rust makes one. A record's, data enum's, or
  opaque value's `&mut self` method is `mutating`, and assigns `self` what Rust wrote back
  once Rust ran. Checked methods keep the receiver in Rust storage through the call.
  They move the updated value back without cloning it and leave the original
  unchanged if an argument check fails.
- **Bytes** are the runtime's `Bytes`, a `RandomAccessCollection` of `UInt8` whose slices
  are `Bytes` too. Bytes Rust returns lend its buffer until Swift releases the last `Bytes`
  or slice reading it. An immutable buffer can pass back as a second owner even in
  an array, where the call releases that owner after Rust reads it. Direct receiver
  fields and conversions requiring mutable storage still copy. Swift's
  own, made with `Bytes(data)` or from any sequence of bytes, Rust copies once where it
  keeps them. `bytes.data` is a `Data`: Swift's as they are, and Rust's copied, so nothing
  writes into a buffer Rust shares, and `bytes.withSpan` lends them in place as a
  `Span<UInt8>`.
- [Interned inputs](#interned-inputs) take `StaticStr` and `StaticBytes` instead of the ordinary text and byte types below.
- **Slices** a call borrows, `&[u8]` and `&[T]` of a fixed-width integer or float, are
  read in place from a `Swift.Span<T>` for a call-scoped view, using an array's `span`, or before
  Apple's 26 releases its slice's (`array[...]`), or `Bytes` lent by `withSpan`, whose
  closure is synchronous. For a checked async byte loan pass `bytes.asRef()`.
  Bytes Rust lends a closure or trait method are a `Span<UInt8>` of Rust's own memory,
  which the compiler keeps from outliving the call. A `span` property on `Bytes` waits on Swift's lifetime dependencies, still
  experimental, and on `Data` keeping short bytes inline.
  Strings are `String`, copied, `char` `Unicode.Scalar`, `usize` `UInt`, `Option<T>` `T?`,
  and an `Option` inside it, at every level, the runtime's `Option<T>` of `.some` and
  `.none`, which a Swift optional would flatten: `Option<Option<u32>>` is
  `Option<UInt32>?`, made from a `UInt32?` by `Option(_:)`. A tuple is a Swift tuple, though
  a tuple of one is its element, `u128` a `U128` of its `high` and `low` halves and `i128`
  an `I128` of its two's complement bits' signed `high` and `low`, until the deployment
  target allows `UInt128` and `Int128`, and `Duration` the
  runtime's `RustDuration` of its `secs` and `nanos`, whose initializer throws a
  `CheckError` for a second's nanoseconds or more. `duration` is it as a `Swift.Duration`,
  which holds every one, and `RustDuration(_:)` makes one from a `Swift.Duration`,
  throwing for one negative, past Rust's longest, or with a part below a nanosecond. A
  `NonZero<T>` is the runtime's `NonZero<T>` of `T`'s integer, its `value`, made with
  `try NonZero(3)`, whose initializer throws a `CheckError` for a zero, so no call
  taking one checks it and a type holding one keeps its protocols; `NonZero<u128>` and
  `NonZero<i128>` are `NonZero<U128>` and `NonZero<I128>`. An `Err` is thrown: an exported type as itself, which conforms to
  `Swift.Error`, `()` as the runtime's `UnitError`, and any other in a generated
  `<T>Error` holding it, whose `init(error:)` makes one for a closure to throw back.
  Synchronous calls declare `throws(E)` for that error alone and `throws(CheckError)`
  for a handle or target check alone. When both can fail, catch
  `CallError<E>.check(let check)` before Rust runs or `CallError<E>.err(let e)` for
  Rust's error. Async calls keep untyped `async throws` so cancellation still raises
  `CancellationError`. A
  `Result` inside another type is the runtime's `RustResult<T, E>` of `.ok` and `.err`,
  not `Result`, which would shadow Swift's. A `[u8; N]` is a
  generated `ArrayU8x<N>`, a collection holding its bytes inline in C's struct, made by a
  failable initializer from exactly `N` bytes, until the deployment target allows
  `InlineArray`. Any other `[T; N]` is a generated `FixedArray<N><T>`, a mutable collection
  of its `items`, or for objects a `UniqueFixedArray<N><T>` of a `UniqueArray`, whose
  initializer throws a `CheckError` unless it is given exactly `N`, so no call checks it.
- A **path** is the runtime's `PathBuf` of its `bytes`, a `Bytes` sharing Rust's buffer as
  bytes do, so one that is not UTF-8 keeps them; `PathBuf("a/b")`, or a string literal,
  makes one, and `string` is its text, or nil if it is not UTF-8. Each address type is the
  runtime's of its name, as std's: `Ipv4Addr` and `Ipv6Addr` of their `bits`, as
  `to_bits` gives them, or `octets`, `IpAddr` an enum of `.v4` and `.v6`, `SocketAddrV4`
  and `SocketAddrV6` of their IP, port, and IPv6's flow label and scope, and `SocketAddr`
  an enum of either. A `Vec<T>`, `&[T]`, `Box<[T]>`, `VecDeque<T>`, `BinaryHeap<T>`, or
  `SmallVec<[T; N]>` is an array, or a `UniqueArray` of objects; one of a fixed-width integer
  other than `u8` (bytes) or `u128`, or of a float, is copied across whole, with no call per item.
  A `HashSet<K>` is a `Set<K>`, and a `HashMap<K, V>` a `[K: V]`, where `K` is a `bool`,
  an integer, or a `char`, which Swift compares as Rust's `Eq` does, and Swift copies `V`,
  as a `Dictionary` requires. Any other hash collection, and a `BTreeSet<T>` or
  `BTreeMap<K, V>`, whose order no Swift collection keeps, is an array of its items or
  pairs, since a `Set` or `Dictionary` of `String` would merge keys Rust keeps apart, as
  `é` and `e\u{0301}`; a hash collection's order is not promised.
- **Traits** are `Sendable` protocols, which Rust releases once it drops an implementation.
- **Closures** are `@Sendable` function types, which Rust calls from any thread, one call
  at a time. One lent for a call Rust calls only during the call; one Rust keeps is
  `@escaping`, boxed until Rust drops it. An object it lends is `borrowing`, or `inout`
  for `&mut T`, so it cannot outlive the call; assigning another to the `inout` one traps,
  since Rust's stays its own. One returning
  `Result<T, String>` `throws`: Rust reads its error's `description`, so a thrown
  `StringError` returns its string as it was.
- A **reader** is `inout some SeekableReader`, the runtime's protocol of
  `read(into:)` and `seek(offset:from:)` from a `SeekOrigin`, as swift-system's
  `FileDescriptor` reads and seeks, lent for the call and written back once it returns,
  so a struct's position stays. A seek from the start past `Int64.max`, as Rust's
  `SeekFrom::Start` takes a `UInt64`, calls `seek(start:)`, which by default throws. Rust
  calls it from any thread, one call at a time, and reads a thrown error's `description`
  as its `io::Error`'s message.
- **Futures** are `async throws` functions that run on their caller's executor
  (`nonisolated(nonsending)`), so a call ready at its first poll never leaves the caller's
  actor, and one that suspends resumes there, never inside a wake. Cancelling the task frees the future, losing nothing, and throws
  `CancellationError`. Each call is its own future, so it has one poller. The call makes
  and polls it in one crossing, `_start`, before suspending, and makes the signal it parks
  on only if that poll pends; the signal latches a wake that lands before it parks.
- A **stream** is `stream()`, which consumes the object into a generated `<T>Stream`
  owning it, a final class that is an `AsyncSequence`: `for try await x in feed.stream()`.
  Each loop's `AsyncIterator` ends for good at nil or an error, as the protocol requires,
  and the next loop, or `next()` on the class, calls Rust's `next` again, which may go on
  as Rust's does, as after a loop left early. Its `next` runs on the caller's isolation,
  through `next(isolation:)` and `nonisolated(nonsending)`. `AsyncSequence` takes only a copyable element, so a stream of
  a noncopyable object keeps `next` alone.
- A **future Swift implements** is an `@escaping @Sendable () async -> Void`, which Rust's
  first poll runs as a task of its own. Rust dropping it cancels the task, and one dropped
  before it starts never runs. A poll lent one, such as `Waiter.pollFuture`, is a static
  `async throws` function whose future owns it. Where a type parameter leaves the future's
  output free, as `within`'s, it is an `@escaping @Sendable () async throws -> T` and the
  function is generic over `T: Sendable`: the payload holds its value, or the error it
  threw, under a tag of the module's own, and the call returns that value or throws that
  error again where Rust hands it back. A payload of another module or type traps before
  its data is read. An input whose output Rust only drops, as `both`'s first, returns
  `any Sendable`. One of a concrete output is an `@escaping @Sendable () async -> T`, for a
  `Result` one that `throws(E)` the error's own type, which the ready poll lowers and sets
  on the polling thread.
- A **waker** is a `@Sendable () -> Void`, which Rust may call from any thread. One Rust
  returns wakes through Rust and drops once Swift releases it.
- **The contract** is checked once, at the first call into the library: a Swift file and a
  library from different builds trap.
- **A short body may inline into its caller.** Each function, initializer, subscript, and
  computed property is `@inlinable`, and what they name `@usableFromInline`, so a
  consumer's optimizer in another module can inline a call and reach the C function
  directly, with no flag of its own. A body that is `async`, is marked never to inline,
  lowers its arguments into an arena, or is longer than 12 lines is not, unless it is
  generic, as its cost is past what a direct call saves. Where the optimizer declines, the call goes to the module's
  copy, which Swift may merge with like wrappers into one that calls the C function
  through a pointer, whose cost follows where the linker places it. Their cold paths, a
  failed check's error and a handle's free, stay out of line, so a call more often looks
  worth inlining. The module's `.swiftmodule` holds the inlinable bodies, most of its size.

## Go

`go/` holds a Go package per crate whose items the facade exports, over the C header
through cgo, for Go 1.24 or later, and the runtime they share, `go/rt`. Each includes
`<prefix>.h` from `go/rt`. The raw export links archives beside the runtime in `rt/`.
[Releases](release/README.md) put each archive in a separate `internal/<platform>` module. The runtime imports the selected archive
module, whose `archive.go` links `lib<prefix>_<goos>_<goarch>.a` with a `#cgo LDFLAGS` line naming it and the
system libraries it needs, as rustc's `--print native-static-libs` prints them, which the
check of each target reads from its crates' `#[link]` attributes and build scripts. So a
build needs no `CGO_LDFLAGS`, and on a platform with no library, `rt/platform.go` fails to
compile. Go links Windows through MinGW, so only `x86_64-pc-windows-gnu` and
`aarch64-pc-windows-gnullvm` are Windows targets it links, and iOS the device's library, as
Go builds the simulator's from the same `ios/arm64`. A library a crate ships rather than the
system, as winapi's `winapi_<dll>` import libraries for MinGW, is not found where the Go
links: the release builder exports and builds with `WINAPI_NO_BUNDLED_LIBRARIES=1`, so
winapi links the system's; Linux and macOS lines exclude Android
and iOS, which Go also counts as `linux` and `darwin`. The export puts no library there.
For a raw export, build the generated crate with `--features c` for checked borrows and copy the static library into `rt/` without the LLVM bitcode
(`.llvmbc`, `__LLVM`) that Go refuses, from 1.26.11 and 1.27.4, in an archive a `#cgo` line
names. To strip unused functions from the linked executable, pass
`-ldflags=-extldflags=-Wl,-dead_strip` on Apple platforms or
`-ldflags=-extldflags=-Wl,--gc-sections` on ELF and Windows MinGW GNU ld.
See the [Apple measurements](/bench/ffi/multi-package.md#apple-codecs) for how the
archive build affects what remains. A crate's package is its name without the prefix and its
`_`: moq-mux's is `mux`, and serde_json's `serdejson`, but keeps the prefix where its
strip leaves no leading letter (`moq_2d` is `moq2d`). One that a Go keyword, `C`, `main`,
the runtime, rust2-std's `std`, or an earlier crate's package takes gains a trailing `_`,
as a crate `rt` is `rt_`. Cargo keeps crates from depending on each other in a cycle, so their packages
never import each other in one, as Go requires,
while Rust's modules may, so a package per module could not hold moq. An instance of a
generic type, or a function naming one, belongs to the last of its own and its arguments'
crates in Cargo's order, which can name them all: moq's
`mux::catalog::Producer<hang::catalog::Extra>` is in `mux`. The packages' import path is
the module of the module `go/` is in, as Go finds it: that of a `go.mod` in `go/` itself,
which the export keeps as it is, as a release's names its module path, but for one in its
own form, which it brings to its checkout's rust2-std requirement, from an earlier std ABI's
module path too, and one requiring no
version of rust2-std's Go module, which gains that requirement; or else of the `go.mod`
above `--out`, with the path to `go/`, which must require rust2-std's Go module itself
(`go get rust2.kixel.ai/std/v<ABI>@v<version>`, or `rust2.kixel.ai/std` at std ABI 1, as
Go's error says), each as `go mod edit -json`
reads it; or else
`<prefix>`, the module of the `go.mod` the export writes in `go/`, which a caller requires and
replaces with that directory, requiring rust2-std's Go module. The export needs `go` on
PATH whenever it reads a go.mod other than one in its own form, `module <path>` and
`go 1.24`, perhaps with a requirement of rust2-std's Go module.

What every export shares, whatever its prefix, is rust2-std's package `std`, the pure-Go
module [`rust2.kixel.ai/std`](runtime/go/std/std.go):
the errors a call returns, the `Bytes` Rust returns, and Rust's standard types below, so two
exports in one program agree on `std.Bytes` and the rest. Its major version is the std ABI,
`v1.<patch>.0` at `rust2.kixel.ai/std` and `vN.<patch>.0` at `rust2.kixel.ai/std/vN` past it,
as Go's semantic import versioning has it, so no `go get -u` moves a binding onto another
ABI's, while patch versions within one flow. It makes no cgo call: the runtime of whichever export loads
first registers what frees and shares a buffer through its owner's vtable, which serves any
library's alike, and each export keeps its own runtime, `go/rt`, holding its handles and the
`#cgo` line linking its library. A release's module requires at least the `std` version its
builder's checkout holds ([std packages](release/README.md#std-packages)); a checkout's tests
take this one through a `go.work`.

- **Names** are the C names without the prefix and the segments outside the item's crate,
  such as the facade's module re-exporting it, in Pascal case: `moq_track_Producer` is
  `net.TrackProducer`, its method `moq_track_Producer_append_group` is
  `TrackProducer.AppendGroup`, and `moq_mux_codec_opus_Config` is `mux.CodecOpusConfig`. Two
  types of a package whose names would match are kept apart as Kotlin's are, after the
  segments outside the crate: moq-tokio's `ConnectError` and `connect::Error` are
  `tokio.ConnectError` and `tokio.Connect_Error`. A name still shared after that keeps the
  module segment before it: the facade's `tokio::connect::Config`, `tokio::listen::Config`,
  and `tokio::quic::Config` are `tokio.ConnectConfig`, `tokio.ListenConfig`, and
  `tokio.QuicConfig`. An
  instance in another crate's package keeps its whole path. A function of a type that takes no receiver is a function of
  the package named through its type (`CounterSeededPoint`), but `new`, which is
  `NewCounter`. A constant keeps its upper case (`LIMIT`), and one that is not a `bool` or
  integer is a function of that name (`GREETINGS()`). A function of the package named as a
  type, which Go's case cannot keep apart as C's does, is `New` and that name when it
  returns that type, or an `Option` of it (moq's `clock::interval` is
  `kio.NewClockInterval`), and otherwise takes a trailing `_` (`mux::codec::opus::config`
  is `mux.CodecOpusConfig_`).
  A method named `Close` or `Error`, or as a field, and a parameter
  named as a Go keyword, a predeclared name, or a package the code uses, take a trailing
  `_` too, as does a variant's or error's name or any other in a package that another
  there, or the runtime's, takes. Names of one scope that Pascal case spells alike, such
  as the fields `new` and `new_`, are kept apart as Kotlin's are, in any order: `New` and
  `New_`.
- **Objects** are pointers to structs owning their handle, each an `io.Closer`, which
  each call holds until it returns, so the handle is freed only once no call holds it. Of
  a checked type, `Close()` drops the value through Rust's own `_drop`, as Rust's `drop`
  would, and returns an error matching `std.ErrBorrowed` instead while a call on another
  goroutine borrows the value, as Rust refuses that drop, leaving the value to a later
  `Close()`; one no call holds, as soon after its return, drops and frees in one crossing.
  A `Close()` meeting that crossing waits until Rust commits or refuses the drop, then
  decides again: once refused, the object is open, so it fails too while the borrow
  stands, and closes if it ended meanwhile. Rust runs none of the program's code before it
  commits, so a `Drop` that calls back into Go finds it closed. Only a value's home runs
  other code meanwhile, as it does before any call queued there: so a `Close()` from a
  goroutine the home waits on blocks, as a call on that value from it does. Of any other
  type, `Close()` frees the handle, and returns an error matching `std.ErrBorrowed` while a
  call holds it. A second `Close()` does nothing. A returned object waits
  in a nursery of the last 64 its P returned, where `Close()` frees it without the GC's
  registration (`runtime.AddCleanup` and its `Stop`), which costs more than the rest of a
  return and close. One never closed is registered once pushed out, by 64 later returns or
  with its nursery once the GC drops that from its `sync.Pool`, and freed once the GC
  collects it after. A call that meets
  a closed object, as its receiver or anywhere in its arguments, returns an error matching
  `std.ErrClosed`, so every such call returns an `error`; `String()` and `GoString()`,
  which return none, return the error's text. A `self` method, or passing the object by
  value, moves its value out and closes it once the call returns. `Clone` is `Clone()`, and a `pub` field a getter, `FirstGet()`,
  and a setter, `FirstSet(v)`.
- **Checks**: a borrow or move Rust's rules refuse returns an error naming the function
  and the rule, before any Rust code runs, so the call changed nothing: one matching `std.ErrClosed` for a value moved out, or a lent
  object that outlived the one it borrows from, and `std.ErrBorrowed` for any other. So
  every function taking an object returns an `error`. `String()` and
  `GoString()` return a failed check's text, having no error to return; what a closure
  returns has no caller to return one to, so it aborts with the message. A checked call
  goes through a C function of the package's preamble that keeps the status in a C local
  and returns it beside the value, so the call allocates nothing for it: cgo moves to the
  heap any Go local whose address C gets, since C may call back into Go, which can move the
  goroutine's stack.
- **Threads**: a goroutine moves between threads, so a value that is not `Send` is made on
  a home, a thread Rust owns, which runs each call on it, from any goroutine, while the
  goroutine's thread waits, and drops it there once closed or collected.
- **Records** are structs, and **plain enums** an `int32` type with a constant per
  variant (`ShapeSquare`). An enum with data is an interface each variant's struct
  implements (`EventMoved{V0: p}`), sealed so only the package's do; its methods are the
  interface's. Positional fields are `V0`, `V1`, and so on. `Display` is `String()`,
  `Debug` `GoString()`, `PartialEq` `Equal(other)`, `PartialOrd` `PartialCompare(other)`,
  -1, 0, or 1 and false when unordered, and `Ord` `Compare(other)`, the shape
  `slices.SortFunc` takes, all through Rust's, and `Default` a
  function of the package, `PointDefault()`. An object's exported `Handle_` field, and a
  trait's `<Trait>Vtable_` function, are how one generated package reaches another's,
  since cgo gives each its own C types: callers use neither. An **opaque value** is a
  struct of its bytes, `Bytes_`, and `Made_`, true once Rust made it: a zero value panics
  where Rust would read it, and `==` does not compile, since bytes alike need not be
  equal, so `Equal`, if it has one, is Rust's.
- **Borrows** use the export's `rt.Ref[T]` and `rt.RefMut[T]`. An object lends itself
  with `.AsRef()` or `.AsMut()`. A mutable loan lends a shared one with `.AsRef()`.
  Use the package function for a borrowed receiver, as in `api.LampToggleRef(lamp)`
  with a `rt.RefMut[api.Lamp]`. A shared value receiver with no other checked loans
  can also be called directly, leaving its handles open.
  For stable Rust storage, `WordAsRef` and `WordAsMut` copy a value. Conversions
  named `IntoRef` or `IntoMut` consume the handles it contains. Call `Close()` on
  the owning conversion when done, after all uses of loans derived from it.
  A returned loan borrows its lender, so closing the lender expires the loan.
  Use `StrCloneRef` or the corresponding `CloneRef` function for an owned copy.
  A borrowed error crosses as `rt.LoanError[T]` with the loan in `Value`.
- **Call-scoped views** use concrete `rt.Arg[T]` parameters. Pass `rt.View(s)` for a
  `std.Str` or `std.Bytes` read only during the call, or `rt.Loan(r)` for a checked
  reference. Keep view storage unchanged until the call returns. Borrowed text,
  bytes and slices returned by Rust are checked loans.
- [Interned inputs](#interned-inputs) take `std.StaticStr` and `std.StaticBytes` instead of the ordinary text and byte types below.
- **Owned bytes** use `std.Bytes`. Bytes Rust passes a callback are
  copied into a `[]byte`. Make a `std.Bytes` from Go bytes with `std.NewBytes`. One of 512 B or more from Rust
  reads its buffer in place through `Len`, `At`, `Slice`, `CopyTo`, `Read`, and
  `WriteTo`, and frees it once the GC finds no `Bytes` reaching it, so no Go code holds a
  slice of freed memory; a smaller one is copied, which costs less than lending it. Up to
  16 buffers lent one after another, within 64 KiB, share one GC cleanup and free
  together, so a `Bytes` kept long keeps at most 64 KiB of the others.
  The GC sees none of Rust's buffers, so at most 64 MiB are lent at once, freed or not;
  past that, larger ones are copied too, and that garbage in Go's heap runs the GC, which
  frees them. On glibc, each thread's malloc arena keeps what is freed into it for that
  thread to reuse, and a goroutine moves between threads, so reading lent bytes at full
  speed can hold up to 64 MiB of RSS per thread the reads ran on. A global allocator that
  returns freed memory, such as [mimalloc](https://crates.io/crates/mimalloc), declared in
  the exported crate, holds it near what is lent. `Copy()` copies it out. Owned text Rust returns is copied once into a `std.Str`, and Rust's
  freed at the call. `Option<T>` is `*T`, or for an object its
  pointer, nil for `None`. `Option<Option<T>>` is a `*std.Option[T]`, nil for the outer
  `None`, so only the inner level wraps: `std.Some(v)` or `std.None[T]()`, read by `Get()`,
  whose zero value is `None`. A `Result` inside another type is a `std.Result[T, E]`, `()`
  either side a `struct{}`: `std.Ok[T, E](v)` or `std.Err[T, E](e)`, read by `Value()` and
  `Err()`, whose zero value is an error of `E`'s zero. An `Arc<T>` of an exported object is
  its pointer. A call taking one holds it, as one borrowing it does, and closes
  nothing, but Rust moves the value of a handle that owns it into a new `Arc`, so a later
  call on that handle returns an error matching `std.ErrClosed`; one Rust returns owns a
  handle sharing the `Arc`, whose `&mut self` methods return an error matching
  `std.ErrBorrowed`. A tuple is `rt.Tuple2[A, B]` and so on, but a tuple of one is its
  element, and one returned whole is the function's results. A `[T; N]` is a `[N]T`, a
  `[u8; N]` a `[N]byte`.
- **Lossless types**: each holds every value of its Rust type, so one passed in and
  returned is the same value, and none panics. Where Go's own type does not, the
  runtime's crosses, with conversions to and from Go's that return an error matching
  `std.ErrInvalid` for a value the other has no room for. A `u128` is a `std.U128{Hi, Lo}`,
  converted by `Big()` and `std.U128Of(*big.Int)`, and an `i128` a `std.I128{Hi, Lo}` of its
  two's complement, `Hi` signed, converted by `Big()` and `std.I128Of(*big.Int)`. A
  `NonZero<u128>` or `NonZero<i128>` is a `std.NonZeroU128` or `std.NonZeroI128`, made by
  `std.NonZeroU128Of(std.U128)` or `std.NonZeroI128Of(std.I128)`, which fail on zero, so no
  call taking one checks it, and read by `Get()`; it holds one less than its
  value, so its zero value is one. A `Duration` is a `std.Duration`, whose
  zero value is zero and whose `Secs()` and `Nanos()` are Rust's: `std.NewDuration(secs,
  nanos)` carries nanoseconds past a second into the seconds, as Rust's `Duration::new`
  does, `std.DurationOf(time.Duration)` fails on a negative one, and `Std()` fails past
  `time.Duration`'s 292 years. An address is the runtime's mirror of `std::net`'s:
  `std.Ipv4Addr` and `std.Ipv6Addr` their octets, `std.SocketAddrV4` and `std.SocketAddrV6`
  structs of their fields, flow label and scope too, and `std.IpAddr` and `std.SocketAddr`
  one of either family, made by `std.IpAddrFromV4` and so on and read by `V4()` and `V6()`,
  whose zero value is IPv4's `0.0.0.0`, port 0. Each converts to and from `net/netip`'s,
  `Netip()` and `std.<Type>Of`, which fail on the wrong family, a zone an `Ipv6Addr` or
  `IpAddr` has no room for, or a flow label `netip` has none for; a scope is a zone of its
  number, and a zone converts by its number or its interface's name. Text is a `std.Str`,
  made by `std.StrOf(string)`, which fails unless it is UTF-8, and read by `String()`; a
  `char` a `std.Scalar`, made by `std.ScalarOf(rune)`, which fails unless it is a Unicode
  scalar value, and read by `Rune()`; and a `NonZero<T>` a `std.NonZero[T]`, made by
  `std.NonZeroOf(v)`, which fails on zero, and read by `Get()`. A path is a `std.Path` of
  the OS's bytes, which need not be UTF-8, made by `std.PathOf(string)`, which fails on
  Windows alone, unless it is WTF-8, as any path the `os` package returns is, and read by
  `String()`. Each is a struct of an
  unexported field, so no Go value holds what Rust's type does not and a call taking one
  checks nothing: the zero `Str` and `Path` are empty, the zero `Scalar` U+0000, and the zero `NonZero`,
  which holds its integer's complement, T's every bit set. Every one compares with `==`,
  a `Path` by its bytes, where Rust's compares components.
- **Lists**: a `Vec<T>`, `&[T]`, or `Box<[T]>` is a `[]T`; one of a
  fixed-width integer other than `u8` (bytes) or `u128`, or of a float, is lent in place, pinned for the call, as bytes are, and
  one Rust returns is copied out whole. A `VecDeque<T>`, a `BinaryHeap<T>` (its items in
  `into_vec`'s order), and a `SmallVec<[T; N]>` are a `[]T`
  too. A `HashMap<K, V>` keyed by a `bool`, an integer, a `char`, or a `String`, whose
  equality Go's `==` keeps, as it compares a `string` by its bytes, is Go's own `map[K]V`,
  and a `HashSet<T>` of one a `map[T]struct{}`, nil passing as empty; as with a slice, `==` does
  not compile on a record holding one, whose `Equal`, Rust's, compares it by content. Any other key's, and a
  `BTreeSet<T>` or `BTreeMap<K, V>`, whose order no Go map keeps, is a `[]T` or a
  `[]rt.Tuple2[K, V]`, a hash collection's items in no order Rust promises.
- **Errors**: a `Result` returns an `error` last. An exported error type is returned as
  itself, implementing `error` with its `Display`, else its `Debug`, and any other in a struct
  `<T>Error{Value}`, such as `rt.StringError`, in the package of the last crate a type
  in it belongs to, or `rt` for none, but `()`, which is `std.ErrUnit`. Ranges and bounds are `rt` types too
  (`rt.RangeU64`).
- **Traits** are interfaces. Once Rust drops an implementation, it is closed if it is an
  `io.Closer`.
- **Closures** are funcs, which Rust calls from any thread: one lent for a call only
  during the call, and one Rust keeps, as moq's `clock::drive` does, until Rust drops it,
  which releases it to the GC. An object it lends by reference is closed once the func
  returns. A `Result` returns an `error`
  last, whose `Error()` crosses as Rust's `String`, aborting where it is not UTF-8, as
  Rust has no caller to return that to. What it returns crosses as Rust's: a `std.Str`
  copied, and an opaque value as its bytes, so the func keeps its own; a zero one panics.
- **Readers**, `Read + Seek` behind `&mut`, are an `io.ReadSeeker`, such as an `*os.File`,
  which Rust reads and seeks only during the call, one call at a time, and never closes.
  A read of bytes and an error hands Rust the bytes, then the error on the next read, as
  Rust's `Read` takes one or the other; `io.EOF` ends it, and a read of nothing and no
  error reads again, giving up with `io.ErrNoProgress` after 100. A seek from the start
  past `math.MaxInt64`, as Rust's `SeekFrom::Start` takes a `uint64`, calls `SeekStart` of
  a reader that is also a `std.StartSeeker`, as `io.Copy` uses an `io.WriterTo`, and fails
  in any other. Their errors cross as their messages.
- **Futures** are calls taking a `context.Context` first, which block until the future is
  ready. The call makes and polls it in one crossing, `_start`, before it waits, and
  makes the waker it waits on only if that poll pends; a wake from any thread signals the waiting goroutine, which polls
  again, so a wake never polls inside Rust, and one that lands before the wait is kept. A
  context done before the call, or while it waits, returns its error and frees the future,
  which cancels it in Rust and loses nothing: the next call takes what it would have.
  Each call is its own future, so it has one poller, and its context bounds only it.
- A **stream** has `All(ctx)`, an `iter.Seq2[T, error]` that a `for item, err := range`
  ranges over, calling `Next(ctx)` once for each item: an error, ctx's included, is its
  last, and leaves the stream usable. Of a method another package keeps, it is that
  package's `<Type>All`, as `Next` is `<Type>Next`.
- A **future Go implements** is a `func(context.Context)`, which Rust's first poll runs on
  a goroutine of its own. Its context derives from the call's, `context.Background()` for
  a call without one, so it carries the caller's values and deadline, and the caller's
  cancel reaches it; Rust dropping it cancels it too, and one dropped before it starts
  never runs. Once its context is done, it ends unfinished, so a cancelled call reports
  the cancel even if the function returns. Where a type parameter leaves its output free,
  as `Within` takes it, it is a `func(context.Context) T` of the function's own type
  parameter `T`, which Rust hands back as the call's result, or `U` for one whose output
  Rust only drops; a method, which Go gives no type parameters, takes `any`. A panic in it
  is recovered as its payload and raised again on the caller's goroutine where Rust hands
  it back; one in a payload Rust drops instead, as `Both`'s first or a timed-out input's,
  is dropped with it, as Rust drops that output's own error. A payload Rust hands back that another runtime or type made panics. A poll
  taking one pinned through a waiter's own method, as kio's `Waiter::poll_future` does, is
  a call of the package taking it (`WaiterPollFuture`), whose future owns it. One of a
  concrete output is a `func(context.Context) T`, for a `Result` a `func(context.Context)
  (T, error)`, or `error` alone for `()`, whose value the ready poll lowers and sets on the
  polling thread. Its error is the one `errors.As` finds of the Rust error's type, so a
  wrapped one passes; any other error panics there, ending the program as a panic in the
  function does, since nothing awaits the poll to raise it in.
- A **waker** is a `func()`, which Rust may call from any thread. One Rust returns wakes
  through Rust, and the garbage collector drops it.
- **The contract** is checked when `rt` loads, before any other call: Go packages and a
  library from different builds panic.

## IR

[`ir/src/ir.rs`](ir/src/ir.rs) is the API as each generator reads it, with no language
decided: records, enums, objects, callbacks, functions, and constants of every export, each
by its Rust path, its span, and its docs. It is the crate `rust2-ir`, which builds on stable
Rust with what the generators share of it: `api.json`'s schema, each span as its file and
offsets, the merge of several targets' APIs, the docs' canonical Markdown, each refusal's
help, and the Cargo resolution the glue builds the facade with.

The `rust2-ffi` CLI and generators build on stable Rust. Cargo runs the nightly
[`rust2-extract`](../nightly/extract/src/lib.rs) as a compiler wrapper to collect and
merge the targets' APIs. The extractor [calls back](../nightly/extract/src/callback.rs)
into the CLI synchronously over private pipes. [`cli/src/export.rs`](cli/src/export.rs)
checks the baseline, runs the generators and returns diagnostics while rustc still
has their source spans.
The extractor also walks a wasm32 glue crate for what its host lacks.

A type is in the exact form Rust takes or returns it
(`&str` apart from `String`, `Box<dyn Trait>` apart from `impl Trait`), so a generator can
borrow where Rust borrows. `rust2-c`, in [`c/`](c/src/lib.rs) on stable Rust, decides the C
ABI from it once, names and signatures, in [`c/src/abi.rs`](c/src/abi.rs), so its C header,
[`c/src/header.rs`](c/src/header.rs), its Rust glue, [`c/src/glue.rs`](c/src/glue.rs),
the stable generators [`rust2-cpp`](cpp/src/lib.rs), [`rust2-swift`](swift/src/lib.rs),
[`rust2-go`](go/src/lib.rs), [`rust2-kt`](kt/src/lib.rs), [`rust2-py`](py/src/lib.rs),
[`rust2-wasm`](wasm/src/lib.rs), and [`rust2-node`](node/src/lib.rs) agree.
Web and Node share [`rust2-js`](js/src/lib.rs) for TypeScript, JavaScript, declarations,
and the `@rust2/std` package.
[`cli/src/glue.rs`](cli/src/glue.rs) writes them all into the export.

The glue depends on [`rust2-std`](std/lib.rs). The C and C++ headers include
[`c/runtime/std.h`](c/runtime/std.h) and [`c/runtime/std.hpp`](c/runtime/std.hpp).
Kotlin and its JNI glue include [`kt/runtime/rt.kt`](kt/runtime/rt.kt),
[`kt/runtime/lend.kt`](kt/runtime/lend.kt), and
[`kt/runtime/jni.rs`](kt/runtime/jni.rs). The shared `rust2.std` package lives in
[`std.kt`](kt/runtime/std.kt), [`refs.kt`](kt/runtime/refs.kt),
[`handle.kt`](kt/runtime/handle.kt), and [`types.kt`](kt/runtime/types.kt), with
[`FastNative.kt`](kt/runtime/FastNative.kt) for builds without Android's annotation.
Python and its extension include [`py/runtime/rt.py`](py/runtime/rt.py),
[`py/runtime/native.py`](py/runtime/native.py), and [`py/runtime/python.rs`](py/runtime/python.rs).
The module imports the shared `rust2_std` package from [`std.py`](py/runtime/std.py).

Swift includes [`swift/runtime/rt.swift`](swift/runtime/rt.swift) and imports `Rust2Std` from
[`swift/runtime/std.swift`](swift/runtime/std.swift) over the Clang module declared in
[`swift/runtime/module.modulemap`](swift/runtime/module.modulemap).
Go's runtime and each crate's package include [`go/runtime/rt.go`](go/runtime/rt.go) and
[`go/runtime/ffi_cgo.go`](go/runtime/ffi_cgo.go).

## Census

`--census dir` exports nothing. It writes `<package>.md` for the facade, which counts what exports and ranks every refusal by construct and by the type it names,
lists each refused item at its span, a binding's own refusals such as Swift's included,
each of which fails the export, and what else it left out, such as what C can never hold
and the traits C cannot implement, and why. It fails on an `instance not inferred` refusal,
which is a bug in the exporter's inference
rather than in the crate.

## TypeScript (web)

`web/` is TypeScript over the C ABI of the crate built for `wasm32-wasip1` with `--features
web`, tested on Node 24 and Deno 2, which run it as it is, and nightly in headless Chromium
and Firefox, bundled by Bun. Each file is an ES module a bundler takes as it is, importing
its neighbors by their `.ts` names; the `.wasm` needs no tool run on it after `cargo build`,
and no wasm-bindgen. The binding serves
`wasm32-wasip1` alone: an item another target has and it lacks is left out, not declared to
fail. `load(source)` of `index.ts` compiles and instantiates the module, from its bytes, a
`Response`, a `WebAssembly.Module`, or its URL, before any other call, and checks its
contract and target there. First, before the module's initializer runs, it checks the glue
contract, a hash of the C contract with every file the binding generated and the runtime
sources beside them, which `<space>_contract()` of the module's glue returns, so TypeScript
and a module of different generations of one C header refuse each other, naming both.
Without a source it loads `<prefix>.wasm` beside `index.ts`, through
`new URL("./<prefix>.wasm", import.meta.url)`, which Vite and webpack follow into the bundle;
a `file:` URL is read through Node's file system, where `process.getBuiltinModule` finds one,
since Node's `fetch` refuses the scheme. A runtime with source phase imports, Node 24 and
Deno, may pass `import source module from "<package>/<prefix>.wasm"` instead, which a crate
family's release holds in its aggregate package.

`web/` is an npm package too, since Node strips no type under `node_modules`
([nodejs#57215](https://github.com/nodejs/node/issues/57215)): beside each `.ts` the
export writes its `.js`, the types stripped by [oxc](https://oxc.rs) and each import named
by its `.js` file, and its `.d.ts`, declared from that file alone, so
every export states its type. Its `package.json` names it as the facade's package and
version, exports `index` as the package and each other module by its name, such as
`<package>/Counter` and `<package>/rt`, and the module as `<package>/<prefix>.wasm`, and
ships the JavaScript and declarations with the module `cargo build` puts beside them.
[The release builder](release/README.md) packs it for npm, building the module with
Baseline SIMD (`-Ctarget-feature=+simd128`), which every engine the binding is tested on runs:
it passes the flag to its export's check of `wasm32-wasip1`, beside its build's opt-level,
and to its build, and fails where the export's proof records a check without the feature. On moq the
module comes out 1.3% smaller stripped, with instruction counts within 0.7% but for the
largest payloads, 1.1–3.9% fewer ([bench/ffi/simd128.md](../bench/ffi/simd128.md)). A consumer's own export and
`cargo build --target wasm32-wasip1 --features web` build without it, proven too; to take
it, set the same `CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS=-Ctarget-feature=+simd128` for both,
since a build whose target features differ from its check's is unproven. `tests/fixtures.rs`
packs the api fixture's with npm, installs it into a project of its own, type-checks
`tests/api.ts` against the declarations alone, and runs it on Node, Deno, and Bun.

What every export shares is the npm package `@rust2/std`, which each module imports as
`std`, and the `package.json` takes as a peer dependency, `^<version>` of the one the export
was generated with. A peer asks for one copy, but does not guarantee it: npm resolves a
conflicting peer deep in the tree to the nearest copy, out of range or not, pnpm may give two
parents' bindings different copies, and Yarn installs no peer at all. As two copies' classes
reject each other's values, an app adds `@rust2/std` as a dependency of its own, which each
of them resolves the peer to: Rust's integers past 32 bits and its floats' NaNs, `std.StaticStr`, `std.StaticBytes`, `std.Str`, `std.Char`, `std.NonZero`, `std.Result`, `std.UnitError`, `std.None`, `std.Option`,
`std.Duration`, the addresses, `std.Bytes`, `std.Call` and `std.Cancelled`,
and their helpers, such as `std.u64ToBig`. So two exports in one app agree on each, and a
value one returns has the type another takes. The web and Node bindings
import the same package, whose source is [`js/runtime/std.ts`](js/runtime/std.ts); each keeps
its own runtime, `rt.ts`, which loads its library and reads and frees the buffers its
`std.Bytes` lend, so the package names no export's C function. A lent `std.Bytes` passed
to a call into another export's web or Node library crosses as a copy into that library's
memory, which on the web cannot read the instance that lent it, and the lender still frees
its buffer once the bytes are disposed; into the library that lent it, it crosses with no copy.
Its version, `0.<ABI>.<patch>`, is its own, in
[`release/std.json`](release/std.json), sharing only `0.<ABI>` with the runtime crate; a
compatible change bumps the patch ([std packages](release/README.md#std-packages)).
rust2 publishes a version once, from the `release` branch, through
[`std.yml`](/.github/workflows/std.yml); `rust2-ffi --std <dir>` writes it into
`<dir>/web` as this rust2-ffi holds it, which rust2's own tests install into each binding's
`node_modules`, as npm would, and the release builder packs beside a binding for its
consumers, so neither waits on a registry.

- **The platform** is the web's: the module's std is `wasm32-wasip1`'s, whose imports are a
  detail between the generated module and its binding, which implements each with the web
  API for it, so nothing of WASI ships. Its clocks are `performance.now`, from
  `performance.timeOrigin` for the real-time one; its randomness `crypto.getRandomValues`;
  its stdout and stderr `console.log` and `console.error`, a line at a time; its
  environment and arguments empty; and its exit an abort. What else the module would
  import, such as the file system, sockets, or another module's function, is refused at
  export, at the span of each call in the crate's own code that reaches it, naming the
  imports it reaches and the path down to them. The export walks MIR from each exported
  function, and each one a crate's `.init_array` static runs when the module loads,
  through every call, `dyn` implementation, function pointer, static, and drop it can
  reach, std's included, and into C and whatever Rust the C calls back, so a new std needs
  no change here: every crate builds with `-Zalways-encode-mir`, as every export's does
  for its [leaves](#python), std's from `RUST2_SYSROOT`, as the dev shell sets it, or else
  the MIR sysroot it checks once per toolchain into the user's cache from the pinned
  nightly's `rust-src`.
  A C function or static no linked library defines, which would fail the module's link, is
  refused the same way, as is a call into wasm-bindgen, whose imports on `wasm32-wasip1`
  compile to stubs that panic. `thread::Builder::spawn` and a socket's `connect` and `bind`
  import nothing there and return an error, as Rust's own build for the target does, so
  they are not refused; `thread::spawn` panics on that error, which aborts the module. The
  walk checks the generated crate, so unlike the export's other refusals it runs once
  `out/` is written, and a refused export leaves that `out/` behind, failed, as a refused
  `Cargo.lock` does. `load` still refuses a module importing anything else. Measured on
  the api fixture, stripped, with LTO at `opt-level = "s"`, that std costs 24 KB over
  `wasm32-unknown-unknown`'s (3%), 9.5 KB gzipped, and the glue 2 KB more;
  `wasm32-unknown-unknown` has no clock, so `Instant::now` panics there.
- **JavaScript objects** cross through [`rust2-web-host`](../web/host/README.md): a function
  taking `Js<C>` or `&Js<C>`, or returning `Js<C>`, is the web binding's alone, which types it
  `InstanceType<typeof globalThis.<NAME>>` of the global constructor `C`'s `Class::NAME`
  names, and checks a value crossing in is an instance of it, a `TypeError` before the call
  reaches Rust. It crosses as a token of the runtime's table, both ways, with no copy, the
  same object coming back. Every other binding leaves the function out, and the glue builds
  it under its `web` feature alone. A `Js` in a field, an `Option`, a collection, an error,
  or a callback, and any other type of the crate's, is refused at export. Rust's drop
  releases the token, or calls `close()` for a class whose `Class::CLOSE` is set, such as
  `VideoFrame`; a lent `&Js<C>` releases its token without closing the caller's object.
  A crate reaching a Web API imports it from a host module, named `rust2-web/<name>@<ABI
  version>`, which [`wasm/runtime/host.ts`](wasm/runtime/host.ts) implements, a region each,
  as [`rust2-web-streams`](../web/streams/README.md) imports `rust2-web/streams@1`.
  The walk records the host modules the module reaches and refuses an import none
  implements at the span of the call reaching it, and the binding's `host.ts` carries only
  the regions reached, so a module reaching none ships none of their JavaScript. A host
  module calls back in, as a promise's wake does, only on a microtask, never inside a call,
  and only into the instance it was called from, none once that unloads, when what it
  added, such as an event listener, is removed. [`rust2-web-message`](../web/message/README.md)
  posts typed messages to ports and workers through one, `rust2-web/message@1`, and
  [`rust2-web-transport`](../web/transport/README.md) reaches `WebTransport`, `WebSocket`, and
  `fetch` through `rust2-web/webtransport@1`, `rust2-web/websocket@1`, and `rust2-web/fetch@1`,
  each session, socket, or request closed or aborted as its token drops or the instance unloads.
  A token Rust still holds as it unloads frees what Rust's drop would have, as the runtime's
  `onTokenUnload` took it: [`rust2-web-codecs`](../web/codecs/README.md) closes each codec,
  `VideoFrame`, and `AudioData`, and a `Js<C>` Rust owns of a class whose `Class::CLOSE` is
  true closes, while an object a call only lends Rust stays open, the caller's.
- **The API** is rust2-ts's shape: each type is a module of its own, `web/<Type>.ts`, which
  exports the type by its name and its functions, each taking `self` first, so a caller
  writes `import * as Counter from "./web/Counter.ts"` and `Counter.get(c)`, and a bundler
  drops every function no caller names. `index.ts` holds the free functions, the constants,
  and `load`. Names are the C names without the prefix: a type in Pascal case, and a
  function in camel case, a constant's in upper case; a reserved word is exported as is
  from a local with a trailing `$`, so `Counter.new(std.str("c"), 1)` and `Point.default()` work
  through the module's namespace. Names of one scope that camel case spells alike are kept
  apart as Kotlin's are, in any order: functions `erase_` and `erase` are `erase_` and
  `erase`, and fields `new_` and `new`, as no field takes a trailing `_`, are `new2` and `new`.
- **Values**: a record is a plain object of its fields in camel case, positional ones `_0`,
  `_1`, and so on; an opaque value an `rt.Opaque`, its bytes, which only this export's Rust makes, so no other export's value of the same name passes. A plain
  enum is a union of its variants' names, and an enum with data a union of objects tagged
  by `tag`. A tuple is an array, `Option<T>` is `T | undefined`, or `T | std.None` where `T`
  can already be `undefined`, and an `Option` inside another a `std.Option`, `{ value }` or
  `std.None`, so `Option<Option<T>>` is `std.Option<T> | undefined`. `Result<T, E>` is a
  `std.Result`, `{ ok: true, value }` or `{ ok: false, error }`, inside a value as returned,
  and an error is that value, never thrown; a `()` error is a `std.UnitError`. `u8` through `u32`, `usize`,
  and `isize` are numbers, each checked against its width as it crosses in, as no TypeScript
  type holds one. A `char` is a `std.Char`, made by `std.char("é")` of a string of one Unicode
  scalar value or `std.charCode(0xe9)` of its code point, each throwing a `RangeError` for
  anything else, and read by `codePoint` or `toString()`. `f32` and `f64` are
  `std.f32` and `std.f64`, a number but for a NaN other than Rust's `NAN`, which `NaN`
  stands for: that one is its bits, `{ bits }` or `{ hi, lo }`, since an engine quiets or,
  once it optimizes, canonicalizes a NaN in any number it converts. A NaN's form follows
  its bits, which wasm leaves arithmetic to choose by host: Rust's `0.0 / 0.0` is `NaN` on
  ARM, but on x86 it has its sign set, so it is `{ bits: 0xffc00000 }`. A number passed for an
  `f32` must be one exactly, and `std.f32Number` or `std.f64Number` give a plain number,
  dropping a NaN's bits. `u64`, `i64`,
  `u128`, and `i128` are rust2-ts's `std.u64` and so on, a number while a safe integer and 32-bit
  limbs past it, converted from the `bigint` a wasm `i64` is at the boundary, which costs a
  getter 9% over returning that `bigint` as it is. A `NonZero<T>` is a `std.NonZero` of its
  integer's type, made by `std.nonZero(v)`, which throws a `RangeError` for a zero or a
  fraction and keeps a frozen copy of limbs, each read once, and read by `value`; its width is
  checked where a call takes it, as its integer's is. [Interned text](#interned-inputs) takes `new std.StaticStr(text)`.
  Other `String` and `&str` values are a `std.Str`,
  Rust's UTF-8 held by the runtime, made by `std.str(text)`, which throws a `RangeError` for a
  lone surrogate, or `std.strFromUtf8(bytes)`, which copies them and throws a `TypeError`
  unless they are UTF-8, and read by `toString()` or `utf8()`, a copy; text Rust returns is a
  copy of its UTF-8, checked and decoded as it crosses as `std.strFromUtf8`'s is, and a call copies a `Str`'s bytes in with no check or
  encoding in JavaScript, though Rust's shared glue still checks them as UTF-8. Each of the
  three keeps what it checked in a private field, so a call taking one throws a `TypeError`
  for anything else, a string, a number, or a `Proxy` of one included, and compares by
  identity as an object, so `String(a) === String(b)` compares text. `structuredClone` and
  `postMessage` drop a private field, so one crosses to a worker as its `String(s)`,
  `s.utf8()`, `c.codePoint`, or `n.value`, made again there. A
  type's `toString` and `debug` return a string, as every binding's do. A `bytes::Bytes`
  is a `std.Bytes`, a byte vector inside a value a `Uint8Array`, a `Vec` of numbers the
  typed array holding them exactly, any other `Vec` an array, and a `VecDeque`,
  `BinaryHeap`, `SmallVec`, or `[T; N]` as a `Vec` is; an array passed of another length
  than `N` throws a `RangeError` as it converts. A `HashMap` or `HashSet` keyed by a `bool`
  or an integer held as a number is a `Map` or `Set`, whose `SameValueZero` is Rust's `Eq`
  for that key. Any other set, a `BTreeSet` too, is an array of its items, and any other map
  an array of `[key, value]` pairs, from which Rust builds it, keeping the last of a key: no
  `Map` keeps a `BTreeMap`'s order, and a `std.Str`, a `std.Char`, and a `std.u64`'s limbs
  compare by identity. A list passed
  `undefined` throws a `TypeError`, as only an `Option` is absent. A path is a `std.PathBuf` of its
  bytes, and `Duration`, the addresses, and the ranges plain objects. A `&mut` value is a `std.Place`, whose `v` the call writes back, and a
  value's `&mut self` method, a record's or an enum's with data too, returns it first.
- **Memory**: each call lowers what it passes onto a stack of the binding's in linear
  memory, which it gives back once the call returns, and reads what Rust returns at the
  layouts C's wasm32 ABI gives the header's structs, passing a struct of one scalar as it,
  any other through a pointer to a copy, and one returned through a pointer passed first.
  A float, alone or a struct's one scalar, crosses as a struct does, read and written as
  its bits: the glue wraps each function passing one by value, and shims each JavaScript
  implements, to take it through memory.
  Text Rust returns is copied out, and its buffer freed at once, so no view outlives a
  growth of memory, which detaches it; what Rust lends a closure or trait is copied before
  any call it makes can grow memory.
- **Bytes** cross as `@rust2/std`'s `std.Bytes` in every position, including a record field,
  enum payload, list item, or `Option<Bytes>`. A directly returned byte vector or slice
  also uses this type. Read it with `length`, `at(i)`, iteration, or `slice()`, which copies
  into a `Uint8Array`. Make a field with `std.bytes(data)`, which copies a `Uint8Array`.
  [Interned bytes](#interned-inputs) take `new std.StaticBytes(data)`.
  Other direct byte arguments also accept a `Uint8Array`. Past 64 bytes a return lends Rust's buffer
  in place, read through memory as it is at each read, so a growth detaches nothing a
  caller holds; up to 64 it holds a copy, since an engine keeps a typed array that short
  in its own heap, which costs less than a lend. Disposing it, as `using` does, frees Rust's
  buffer once no call reading it in place is running, and a read after throws `Bytes is
  closed`, whichever it holds. Lent bytes wait in the nursery objects do (below), and
  one never disposed then waits for the `FinalizationRegistry`,
  which runs only once the collector does for its own heap, which no lent buffer grows: so
  past a quarter of memory lent and not yet freed, or once memory has grown by a third
  since none were, a call copies instead, so bytes nobody disposes grow memory by no more
  than a third, even a slice keeping a larger buffer whole. Held lent bytes therefore
  turn later returns into copies once memory grows a third, until they are disposed. Passed to a call, a `std.Bytes` crosses
  in place for one that reads it, as a second owner of Rust's buffer for one that takes a
  `Bytes`, and copied by Rust for one that takes a `Vec`, which owns its bytes alone.
  A record needs no disposal of its own. Spreading a record shares the same `std.Bytes`,
  so disposing the field through either record closes both views. Use `field.clone()`
  for an independently disposable owner of the same bytes. Rust shares lent fields on
  the way back too, including in a batch of frames. Bytes lent to a JavaScript callback
  for one call are copied. No view of Rust's buffer reaches a caller, as a `Uint8Array` over memory
  would: it detaches once memory grows, writes what Rust's other owners of the bytes read,
  and through a `subarray` or its `buffer` outlives the buffer it views. On Node 24, a lent
  payload costs 0.2 µs a call at any length, against a copy's 0.5 µs at 100 B, 1.1 µs at
  1 KiB, and 97 µs at 1 MiB; [the benchmark](../bench/ffi/README.md#lending-returned-bytes)
  has each engine's.
- **Objects** are an `rt.Handle`, disposed by `[Symbol.dispose]`, as `using` does; where the engine lacks that symbol, as stable Safari does, `@rust2/std` defines it as `Symbol.for("Symbol.dispose")`, which esbuild's `using` falls back to too. An `Arc<T>`
  of an object is its handle, lent to a call it is passed to, as a `&T` is, and owned by
  the caller where a call returns it. Of a
  checked type, disposing it drops the value through Rust's own `_drop`, which fails while
  a call borrows it; of any other, it throws while a call holds it. The handle is freed once
  disposed and no call holds it, so one disposed while a later argument lowers fails the
  call's check rather than reach Rust freed. A call that meets a disposed handle throws
  `<Type> is closed`. A returned object waits in a nursery of the last 64 objects and lent
  bytes returned, where disposing it frees it without a `FinalizationRegistry` entry, which
  costs more than the rest of a return and its disposal. One never disposed registers once
  pushed out, by 64 later returns or once a collection finds the nursery's sentinel, which
  then pushes out all it holds, and the registry frees it once the collector finds it
  unreachable after. On Node 24, a returned object disposed costs 0.18 µs, against 0.36
  µs with the registry entry and 0.1 µs for the C calls alone.
- **Traits** are interfaces JavaScript implements, with an optional `close()` Rust calls
  once it drops an implementation, and **closures** are functions: each is a C function
  the module imports from `rust2`, whose data is a token the binding finds the value by, so
  JavaScript never writes the module's function table. Its std traits are functions of its
  module: `toString`, `debug`, an object's `clone`, `eq`, with `Hash` `hash`, `partialCmp`
  from `PartialOrd`, undefined when unordered, `cmp` from `Ord`, the shape
  `Array.prototype.sort` takes, and `default`.
- **Futures** are a `std.Call`, a `Promise` with `cancel()`: the call polls once as it is
  made, and each wake polls again on a microtask, never inside the wake. Cancelling frees
  the future in Rust, losing nothing, and rejects with `std.Cancelled`.
  `call.withSignal(signal)` cancels it once an `AbortSignal` aborts, at once if it already
  has, rejecting with `signal.reason` as `fetch` does (whichever of `cancel()` and the
  signal comes first decides the rejection), and drops its listener once the call
  settles, so every async function keeps its
  Rust arity. A future JavaScript
  implements is any promise, a waker a function, and a reader a `std.Reader`. A function
  generic over its input future's output, as `within<T>(polls, future: Promise<T>):
  std.Call<std.Result<T, Error_>>` is, keeps what the promise settled to as its payload:
  handed back, the call resolves with the very value or rejects with the very reason, apart
  from a Rust `Err`. A payload no promise of this runtime produced aborts. A promise of a
  concrete output is a `Promise<T>`, for a `Result` a `Promise<std.Result<T, E>>`, since
  an error is a value, never thrown, which the ready poll lowers and sets as it returns.
  A promise of `()` or of a concrete output aborts on a rejection while Rust holds it.
- **Streams** are an `AsyncIterableIterator` from the type's `values(self)`, as a
  `ReadableStream`'s `values()` is, which `for await` takes: of `T` for `Option<T>`, and for
  `Result<Option<T>, E>` of `std.Result<T, E>`, whose `Err` comes last, since an error is a
  value, never thrown. Calls of `next` never overlap, and `return`, as a loop's `break`
  calls, cancels a pending one in Rust and resolves it as done; one that finished first
  still gives its item. `std.readableStream(values)` makes it a `ReadableStream` and
  `std.readableByteStream(values)` one of bytes (`type: "bytes"`) of a stream of `Bytes`
  or `Vec<u8>`, which a BYOB reader reads straight into its own buffer, a chunk across as
  many reads as it takes, and whose `Err` errors it; it takes ownership of each yielded
  `Bytes` chunk and disposes it once read whole or skipped as empty (a producer that keeps
  one yields `chunk.clone()`). Each read pulls one item and none
  ahead, and `cancel()` returns the iterator, cancelling a pending `next` in Rust, and
  disposes the item it holds and one whose `next` finished as it cancelled.
  `std.writableByteStream({ write, close, abort })` writes a `WritableStream`'s chunks
  whole into Rust, cancelling a pending write's or close's `std.Call` once the stream aborts, and
  errors at an `Err`. `write(chunk, signal)` and `close(signal)` take the stream's
  `AbortSignal`, so an `async` wrapper passes it to the calls it makes. None needs a dependency or a generated method.
- **Failure**: a run-time check that fails throws an `Error` naming the TypeScript member and the
  check, as each binding raises. Rust's panic aborts the module, as do a throw out of a
  closure, trait, or reader, since Rust has nowhere to unwind to: the message goes to
  `console.error`, and every later call throws, since nothing of Rust's state is sound.
  `unload()` of `index.ts` tears the instance down, aborted or live, so `load` instantiates
  it afresh without reloading the page or Worker, as after a panic or between tests: each
  pending call rejects, with the abort's error if it aborted, and every handle, lent
  `std.Bytes`, and returned `std.Waker` of the old instance throws once used, its
  `[Symbol.dispose]` once, while what the garbage collector finds of it frees nothing of the
  next. It throws while a call into the module or out of it into JavaScript runs, so a
  getter lowering an argument or a callback cannot unload the instance under Rust, and does
  nothing with no module loaded. It first frees each value Rust still holds that its drop
  would have, such as a codec, each whatever another throws; if any throws, `unload()`
  throws an `AggregateError` once the instance is gone, which `load` replaces as usual.
  Separate instances at once run in Workers of their own.
- **Threads**: none. wasm32 runs Rust on JavaScript's one thread, with no shared memory and
  no atomics, so no check of a value that is not `Send` or `Sync` can fail.
- **Timers**: kio's, where the facade builds with kio, from 0.7, as moq's crates do. Its host
  timers wait on a Tokio reactor, which the module never runs, so the module keeps a kio
  deadline queue of its own, `src/web/clock.rs`, entered once as kio's ambient clock. Each
  call into the module advances it to the host's clock, so a `sleep`, a `timeout`, or
  moq-net's accept deadline arms on it whether made in a call or in a future's poll. As the
  outermost call returns, JavaScript's one `setTimeout` is armed for the queue's earliest
  deadline, and once it passes calls back in, waking what waits on it; a deadline disarmed,
  as a cancelled call's is, clears the timer. Within one call, kio's `now` is the instant
  the outermost call started, and a queue Rust enters and keeps across calls, as
  `clock::Deadlines::enter` does, is the ambient clock until its guard drops, as it would
  be natively. Each call pays for the clock's read, about 75 ns on Node 24.

## Node

Build the library with `--features node` and stage it as `node/<prefix>.node` beside
the generated JavaScript and declarations. Importing the package or one of its type
modules loads that addon immediately on Node, Bun and Deno. There is no `load(path)`.
Stage a separate package directory for each sibling addon. The native initializer
checks the binding contract, std ABI and target before registering `@rust2/std` once
per environment. The contract covers the generated modules, the
[Node-API runtime](node/runtime/rt.rs) and the [thread relay](std/relay.rs).

- **Calls** use native functions exported directly by the addon. They convert arguments
  to the checked C functions' native types, including records, collections, callbacks
  and futures. Returned records are ordinary eager JavaScript objects. A 64-bit integer
  crosses as a number while it is a safe integer, otherwise as `std.u64`'s or `std.i64`'s
  limbs.
- **Objects** hold only an id, in a private field of an `@rust2/std` class, as
  `napi_wrap` and its finalizer cost more than the rest of a call. The addon keeps what
  each id stands for in its environment's table, checks its type, holds it through the
  call and checks for disposal after reentrant argument conversion. A record argument's
  getters run before the call refuses a wrong or disposed receiver. No id is reused, so a
  disposed one finds nothing. An opaque `Copy` value or a reference lent by another object
  owns nothing, so it holds its own words instead, signed with the environment's key: the
  addon takes back only what it signed, whatever `@rust2/std` it was given. A dropped
  object is freed once the garbage collector finds it. The latest 64 register for that
  only as later ones push them out, or a collection runs, since disposing one first costs
  less. Explicit disposal and garbage collection release each
  allocation once.
- **Values** are the web's, but for `usize` and `isize`, which are `std.u64` and
  `std.i64`, as each target Node serves is 64-bit; a constant only some of its targets have
  fails the export. A function only some targets have
  throws, naming it, on the others. A `std.Bytes` past 64 bytes is Rust's own buffer,
  which `at` and `slice` read through the addon, so no view of it reaches JavaScript; the
  addon tells the collector of the bytes lent.
- **Threads**: JavaScript runs on its own thread alone, while Rust calls a trait, closure,
  waker, or reader from any. Such a call from another thread waits in a queue:
  the event loop runs it, through a thread-safe function, and so does a call from
  JavaScript waiting in Rust, which runs on a worker thread while JavaScript holds a token
  Rust may call from another thread, but not a pending call's waker, whose wake only queues
  a poll. The worker acts as JavaScript's thread for the
  handles it borrows, and JavaScript's thread acts as another meanwhile but in a call the
  worker waits on, so no two running threads share an identity. A call into Rust that a
  call into JavaScript from another thread makes runs on that thread, as a Rust callback's
  would on its caller, so its thread locals and what it made, though not `Send`, are its
  own; on a worker if that thread is a home, which runs what the call asks of its values as
  it waits. The worker and
  JavaScript's thread each spin 20 µs for the other before parking, so such a call costs a handoff through shared memory, not
  a thread's wake. A wake and a drop from another thread queue the same
  way without waiting. A value or future that is not `Send` lives on a home, as a call may
  run on a worker; what a home's call queues for JavaScript, such as a wake its poll makes,
  runs before the call returns, so a future progresses only as JavaScript awaits, and a
  future's `cancel()` outside its own poll waits for the home to drop it, so what it
  borrowed is free once it returns, as on the web. A call into Rust that pends keeps the event loop alive.
- **Environments**: each Node environment that loads the addon, such as a `worker_threads`
  worker's, gets its own handle table, imports, worker threads, and queue,
  which its exit frees. Its tokens come in blocks of 2^20 the addon hands it, never reused,
  so a token names its environment: a call or wake through it from any thread reaches that
  environment's JavaScript thread, and a call once that environment exited fails, while a
  wake, waker drop, or free reaching it as it exits, such as a terminated worker's, is
  dropped. Each
  thread holds one live environment, and a second copy of the binding in one throws. A
  Rust value or future still in an environment's table drops as Node tears the environment
  down, as a worker exits or the main thread's event loop ends, on the thread that owns it,
  once no token reaches the environment: a wake, waker drop, or free its drop makes
  reaches nothing, and a call into JavaScript its drop makes aborts, as any call into an
  exited environment does.

## Tests

```bash
just ffi test     # export the fixtures, build them, and drive api from C, C++, Kotlin, Python, Swift, Go, and TypeScript on Node, Deno, and Bun
just ffi moq      # export moq's crates at the pinned revision, build them, and run moq/moq.c, moq/moq.cpp, moq/moq.kt, moq/moq.py, moq/moq.swift, moq/moq.go, and moq/moq.ts through Node's addon
just ffi moq-c    # CI's host-only debug export in target/check/moq, running moq/moq.c and, on Linux, compiling moq/moq.cpp with GCC 13
just ffi moq-cpp  # build the release static library with the default C ABI and run moq/moq.cpp
just ffi moq-swift  # use the same release static build as moq-cpp and run moq/moq.swift
just ffi moq-node  # the full export, running only moq/moq.ts through the Node binding's addon on Node, Deno, and Bun
just ffi moq-api <target>  # stage moq's API on another target into target/moq-api, merged by the exports above except moq-c
just ffi census   # census each into target/census
just ffi shapes   # round-trip every sampled type shape in every language, as the nightly does
just ffi drift    # compare the std source moq's proofs rest on with stable's, as the nightly does
just ffi oracle   # check the export's facts against what a day's fresh functions really do, as the nightly does
just ffi corpus   # census, export, and bind each crate of corpus/crates.txt through a facade, as the nightly does; it runs their build scripts
just ffi corpus-update  # take corpus/crates.txt afresh from crates.io's top crates, and resolve corpus/Cargo.lock
just ffi protocol # run longer protocol scripts from more seeds through the C ABI and every binding, as the nightly does
nix develop .#bench --command just ffi browsers  # api's TypeScript in headless Chromium, Firefox, and on Linux WebKit, lowering `using` three ways for WebKit, the clock and family fixtures', and the family's Vite and webpack bundles, as the nightly runs them
nix develop .#android --command just ffi android  # the Kotlin test, shrunk by R8, under CheckJNI on the Android device adb reaches
nix develop .#android --command just ffi bench-android  # the benchmark's Kotlin rows on HotSpot and, shrunk by R8, on ART on the Android device adb reaches
nix develop .#bench --command just ffi bench  # the binding benchmark: bench/ffi/README.md's cases from Rust, and through the export from C, C++, Kotlin, Python, Swift, Go, and TypeScript on Node over the wasm32 stand-in and over the Node-API addon
nix develop .#bench --command just ffi count run  # each single-threaded case's instructions under Valgrind, by [swole](https://github.com/kixel-ai/swole), as the Valgrind workflow counts them; `count compare main` compares with a commit, back to the hooks' cutover bench/ffi/README.md names
nix develop .#sanitize --command just ffi sanitize  # api's C and C++ scripts under ASan with UBSan, TSan, and Valgrind, its Swift under TSan, its Go under the race detector and cgocheck2, its Python looped on a debug CPython, and its C ABI under Miri
```

The `api` fixture covers each rule once, and re-exports the `dep` fixture's types, which
export into the same library. The fixture's binding serves the host and wasm32, whose
items the host's library lacks, and each language's test checks that the host's items work
and that wasm32's fail. The release builder runs the Go and Swift tests, as the
Python, C++, and web ones, against its own export of every host and no wasm32, so each
leaves what depends on its targets to `tests/targets.<ext>`, a program of its own the
exporter's tests alone run: what one export's target lacks, such as wasm32's items in the
tests' export and `stray` and `visit_stray`, which the builder's Windows target lacks, and
what wasm32 makes fallible in the tests' export, such as `Spawned`, which Go's and Swift's
signatures show. Each language's script is written at test time by
`tests/fixtures/transcript` from the fixture's `examples/transcript.rs`, whose `main` is a
typed subset of Rust checked against the export's `api.json`: an item it cannot resolve, or
a construct a language's writer cannot spell, fails the test naming it. Each function the
example defines is a hook each language's test writes by hand under the same name, for what
tests its idiom, such as futures and readers, or prints a value no two bindings shape alike.
A new rule's case is a few lines of `main`, which every language then runs; a new value
type's rule adds none, as the shape tests below cover it, unless it needs an idiom or
protocol test of its own. Kotlin's, Python's, the web's, and Node's cases that neither count
drops across a collection nor race first use run in one process, the transcript first, as
`batch` in `tests/fixtures.rs` says; each other case, and each broken contract, runs in a
process of its own.
`tests/api.c` runs the script through the C, and its transcript must match the native one
line for line; then it breaks each runtime check, which must abort with its message. `tests/api.cpp`
runs the script through the C++ header at C++23, with exceptions and RTTI on and off, compiles
it on Linux with GCC 13, the oldest GCC supported, builds it under Clang's
`-Wconsumed -Wdangling -Werror`, each case of `tests/api_strict.cpp` failing there, then checks its futures: a wake that lands during a poll, a cancel between a
wake and its poll that loses nothing, and a coroutine resumed or destroyed. `tests/api.kt`
runs the script through the Kotlin on the JVM under CheckJNI, where a warning fails it, checks its futures the same way, that a call
after `close()` throws, that `Bytes` and their slices keep Rust's buffer, past the object or
record they came from, until the GC frees it, that calls racing `close()` or the GC
read live values, that the GC frees an object never closed left in an idle nursery or
pushed out of one, and that each object of many threads' returns, closes, and drops is
freed once, and breaks each runtime check, which must throw or abort with its message.
`just ffi test` also compiles, with no device or NDK, what an Android build compiles: the
binding and its `rust2.std` package as `release/package.py` compiles a release's, against the
`android.jar` the dev shell fetches as ANDROID_JAR and no JDK, and `tests/api.kt` against the
binding of a 32-bit Android target, which lacks the 64-bit targets' `WORD`. `just ffi android` runs
the same on ART: the Kotlin and `tests/api.kt`, shrunk by R8 into an app's dex with only the
generated rules keeping what JNI looks up, against the library built by the NDK for the
device's ABI, which ANDROID_HOME and ANDROID_NDK_HOME locate, under ART's CheckJNI. It also
reads the library's segment alignment with `readelf`, which must be 16 KB, and checks that a
failed check and a panic reach logcat and bionic's abort message, which the tombstone shows.
Nightly runs it on an x86_64 emulator at API 24, the oldest moq's Android library supports, at
API 35, and at API 36 on an image whose kernel pages by 16 KB (API 35's corrupts a busy VM's
heap), and on a 32-bit x86 one at API 24, as moq's armv7 build is 32-bit.
`tests/node.ts` runs `tests/api.ts`'s script and its cases through the Node binding on
Node, Deno, and Bun, over the addon the fixture's crate builds with `--features node`: the
transcript must be native Rust's, each case must pass, and each contract it breaks must
throw or abort with its message, as the web's must. tsc checks it first, without wasm32's
region of `targets`, whose items a binding of native targets lacks. Its `threads` case runs
what the web's module has none of: a kept and a lent closure called on another thread, a
send and a wake from one, an implementation called from a thread the call joins and from
one that calls while JavaScript idles, and a returned waker's wake and close. Its `workers` case runs those calls in 4 workers at
once beside the main thread, then in a fresh worker once they exit.
`tests/api.py` runs the script through the Python, in CPython's development mode with
warnings as errors, checks its futures the same way, what frees an object or bytes nobody
closed, and the values Python's types bound, and breaks each runtime check, which must raise or
abort with its message; the Python with another contract must refuse the library. Its
`threads` case races eight threads through first use, borrows, moves, futures, and
callbacks. `api_free_threaded` checks the module refuses a free-threaded CPython by each of
its extension suffixes, and accepts a GIL build's.
`api_py_types` checks the Python with mypy and pyright, both strict, at CPython 3.11, as
`just ffi moq` checks moq's.
`tests/api.swift` runs the script through the Swift, built as a module in Swift 6's
language mode and type-checked in Swift 5's, checks its futures the same way and that
releasing frees, and breaks each runtime check, which must trap or abort with its message.
Each invalid move or borrow in `tests/api_strict.swift` must fail to compile on its own.
`swift_crashes` compiles the reduced files of two compiler crashes in the form that avoids
each, and `two_exports_share_std_swift` a second export optimized, as SwiftPM builds a release.
It runs with nixpkgs' Swift on Linux, and nightly with Apple's on macOS.
`tests/api.go` runs the script through the Go after `go vet`, failing any run that leaves a
goroutine Go's `goroutineleak` profile finds, checks its futures the same
way, plus a context done before the call, a deadline, and a handle closed during a call,
checks that bytes cross both ways, that a `Bytes` keeps Rust's buffer while only a sub-view
or a reader reaches it and that the GC frees it once none does, that the GC frees an object
never closed once 64 later returns push it out of its nursery, that each object of many
goroutines' returns, closes, and drops is freed once, and that each kind of call meeting a closed object, including one racing
`Close`, returns `std.ErrClosed`, and breaks
each runtime check, which must panic with its message; a runtime package from another
build must fail its contract check.
The `target` test exports a package for the host, for wasm32, and for both into one
binding, which builds for each, and staged with `--api` and `--with`; a build for a target
not exported fails, and items that differ between the two are refused, naming both.
The shape tests (`tests/fixtures/shapes.rs`) sample value types from the IR's `Type`, each
leaf alone and in each wrapper, then nested to depth 3 from a fixed seed, and emit a crate
of `make_N(seed)`, `echo_N(v)`, and `digest_N(&v)` per shape, with the shape in each
position a binding maps apart: a closure's parameter and return, a future, a `Result`'s
value and error, a `&mut` written back, beside other parameters, an `Option<&T>`, an
object's methods, and a trait a caller implements; the nightly's shapes go in crates of 128,
each compile of which fits beside three others on its runner. A digest hashes floats by their bits,
so a NaN's payload counts, and the sampler draws signaling and quiet NaNs. Its census
decides what exports, so a shape refused by design, for a construct `BY_DESIGN` names
(such as a closure's signature or a nested `Option`), is left out rather than failed, and
any other refusal fails the test, so a value type the exporter stops taking fails it. Each
language's driver, the web's on Node included, is a generated list of these calls whose
printed digests must match the crate's own, run natively, or as wasm under Node's WASI
for the web, where `usize` is 32 bits. The gate runs a subset; `just ffi shapes` runs
every sampled shape and, as the nightly does, more drawn from the day's seed, which it
prints and `RUST2_SHAPES_SEED` replays. A new IR `Type` variant fails `ir_covered` until
the sampler covers it.
The oracle test (`tests/fixtures/oracle.rs`) checks the export's facts, `no_block`,
`no_foreign_callback`, and `trivial_drop`, against what proven code really does. A seeded
grammar (`nightly/extract/oracle`) emits functions and types over what the provers decide on,
each form and field alone, then drawn together, whose only lock and foreign call are probes
that record they ran. A native program runs every item, proven or not, on 500 inputs, and an
item proven of a fact its run contradicts fails, as does a fact proven of nothing or a hazard
no item shows. The gate runs a fixed seed; `just ffi oracle` runs the day's, which it prints
and `RUST2_ORACLE_SEED` replays.
The drift test (`tests/fixtures/drift.rs`) compares the std source those proofs rest on between
the pinned nightly and the workspace's stable toolchain, as each ships it in `rust-src`: each
function walked or inlined into one, its impl's head, the type whose drop glue ran, and each
macro that wrote part of a body. A function a macro defines compares by its text in the macro's
definition and by the macro's call. Any difference fails, naming the function, until
`tests/fixtures/drift.toml` holds both texts' hashes and why the facts still hold, so a later
change to either asks again. It does not see an impl or a `cfg` that only one toolchain has. The
gate compares the api fixture's proofs and `just ffi drift`, which the nightly runs, moq's.
The corpus (`tests/fixtures/corpus.rs`) exports stock crates as a consumer would: each
crate of `corpus/crates.txt`, the top crates on crates.io by downloads that are libraries
building as they are, pinned by `corpus/Cargo.lock`, through a facade of its own, `pub use
<crate>::*;`. Each is censused, then, where the census refuses nothing, exported, and
its glue, C and C++ programs including its headers (compiled, not linked, since a crate
may call a platform library the host lacks), and its Kotlin, Python, Swift, and Go
built; a panic, an error, or a binding that does not build fails it, a refusal not.
Its `KNOWN` lists the crates it fails on today, each with the quest that fixes it or why
none can, which it skips. The nightly runs it in four shards, `CORPUS_SHARD=i/4`, and each writes a report
of every crate's refusals and failures.
The protocol tests run random sequences of borrows, exclusive lends, moves, drops, frees,
polls, and cancels over the api fixture's checked types, on the thread that made a value
and another, against `tests/protocol/model.rs`: an executable model of what this README
says each step returns, the status a check fails with included. A seed makes a script of
steps and the model's transcript of their outcomes, shaped by what a driver's surface can
run, and each driver runs the script through its surface and prints the outcomes back, which
must match line for line, with the counts of the script's waker where it polls with one.
`tests/protocol.c` runs them through the C ABI, `tests/miri/protocol.rs` under Miri, and
`just ffi sanitize` runs the C driver under ASan and TSan. Each binding runs them through
its own wrapper too, from `tests/protocol.cpp`, `.swift`, `.py`, `.go`, `.kt`,
and `.ts`, which runs over the web's module and Node's addon alike: its `Profile` in the model leaves out what the binding cannot write, such as a free
where its collector frees or a failed check where it aborts, and adds what the binding does
its own way, such as a close that refuses before Rust's check, a future made only as it is
awaited, or one made on a home. `protocol_profiles` checks that each flag keeps its
scripts to it. The gate runs 500 scripts of 100 steps through the C ABI, failing unless
they meet every status and make every kind of handle, and 40 to 500 through each binding;
`just ffi protocol`, run nightly, runs 20,000 of 400 steps through the C ABI and 1,000 to
5,000 through each binding. The C and Go nightly batches draw from disjoint seed ranges
that advance every six hours UTC. Their output gives the range and a command that uses
`RUST2_PROTOCOL_SEED` to rerun a single 400-step script against the same driver.
`tests/borrow.rs` and `tests/hold.rs` model the borrow check and the bindings' hold counts
under loom, and `tests/future.rs` and `tests/thread.rs` model the runtime's futures and
threads, each mounting the runtime's own source over loom's primitives. The futures' model
races a wake from another thread against a poll, a change of waker, a start, and a free:
each C waker drops once and is never woken after, a pending poll is always woken, and a
future that is not `Send` refuses a poll elsewhere and drops on its own thread, and two polls
of one future never run at once. The threads'
model races a free elsewhere against its thread's check, wake, drain, and exit, and lends
calls to homes that call each other: each value drops once on its own thread, or leaks once
that thread exited, and each home goes idle once no value or call holds it. Each explores
every interleaving, or for homes those within a preemption bound, in the gate. loom's
partial-order reduction skips an order of two threads' accesses to one atomic after a load
([tokio-rs/loom#392](https://github.com/tokio-rs/loom/issues/392)), so `tests/hold.rs`'s
`Atom` and the runtime's `AtomicBool` in `tests/loom/rt.rs` make every access conflict
with every other thread's, and `flaws_are_caught` in each of the three has the models fail
on the atomics made wrong.
The `reject` fixture's expected errors, each with its notes, are `fixtures/reject/expected.txt`.
The `lock` test exports the `lock` fixture for wasm32, staged, and the host, then again
against that export's `api.json`: its `added` feature only adds and must pass, and its `next`
feature breaks the API twice for each kind of break, once in an item only wasm32 has, each
error matching `fixtures/lock/expected.txt`.
`just ffi sanitize`, run nightly, rebuilds the `api` export with std under AddressSanitizer
and then ThreadSanitizer, runs `tests/api.c` and `tests/api.cpp` against it, the first time
with UndefinedBehaviorSanitizer too, and `tests/api.swift` against the second, and matches
their output to the native transcript; it runs `tests/api.c` and `tests/api.cpp` against the
uninstrumented library under Valgrind's memcheck, `tests/api.go` under Go's race detector
and cgocheck2, and `tests/api.py`'s checks on a debug build of the newest CPython, then its
`leaks` case, which loops them and fails unless the interpreter's references and memory
blocks end where they began; and it drives the C ABI from `tests/miri/api.rs` and the
protocol scripts from `tests/miri/protocol.rs` under Miri with strict provenance. The
protocol scripts' C driver runs under each sanitizer too.
On aarch64 the glue builds without outline atomics (`-Ctarget-feature=-outline-atomics`): the
instrumented `compiler_builtins` would answer the runtime's own atomics, before its shadow
exists, and crash it in `__asan_init`.
moq's crates export through `.work/moq-ffi`, an empty library on each that `just ffi moq`
writes in place of moq-ffi's remainder. The export serves the host and each target
`just ffi moq-api` staged in `target/moq-api` from the same moq sources, and fails on a
staged API from other sources. Nightly stages every target moq ships a binding to but the
host on the host with its C toolchain, Android's in the Android shell from the runner's NDK,
and runs `just ffi moq` on Linux over all of them, so an item two targets define
differently fails it. `moq/moq.c` publishes and subscribes to a moq-net
track in one process, polling each read and checking the returned `Frame` record's timestamp,
payload, and creation time. It scopes an origin to a set of path prefixes and hands it to a
client to publish, polls its driver until the origin's last owner drops, reads an OpusHead into hang's catalog through moq-mux,
sets and reads a field of the catalog lent to C through `catalog::Producer::mutate`, and
serves a broadcast from a moq-tokio server bound to port 0 to a client that reads it over
QUIC, both on moq-tokio's fallback runtime, whose threads wake C's. `moq/moq.cpp` does the
same through the C++ header, short of the catalog's field, at C++23 without exceptions or
RTTI, as OBS builds it, serving on an executor's thread and blocking on each read, and
`moq/moq.kt` through the Kotlin, serving in a coroutine and suspending on each read,
`moq/moq.py` through the Python, running the origin's driver and the server as asyncio
tasks and awaiting each read, `moq/moq.swift` through the Swift, serving in a task and
awaiting each read, `moq/moq.go` through the Go, running the origin's driver on a
goroutine of its own and serving on another, each read blocking under a context, and
`moq/moq.ts` through the Node binding's addon on Node, Deno, and Bun, polling the origin's
driver from the event loop on each wake and at its deadline's `setTimeout`, and awaiting
each read, whose wakes from moq-tokio's threads post to that loop.

The C++ builds take `CXX`, or `c++`, with every warning an error and `-Wshadow`, which
stands in for MSVC's warnings that a name hides another. On Windows they take MSVC's `cl`,
at `/W4` with `/permissive-`, and `/std:c++latest` for 23. From a regular Windows Git Bash
session, the C++ checks discover the installed x64 MSVC tools and Windows SDK. They use
the active toolchain when run from a developer prompt.
They link what rustc prints a program linking the library needs. Nightly runs
`just ffi test cpp` and `just ffi moq-cpp` with Clang on Linux and macOS and with MSVC on
Windows.
