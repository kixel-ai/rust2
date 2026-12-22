# rust2-pure

Check whether Rust code can panic or reach I/O, clocks, OS randomness or
other host calls. The driver runs Cargo for the host with a MIR sysroot, following calls
through dependencies and the standard library. A failure names a line and a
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

By default, public library APIs and binary entry points must be pure and
panic-free. Use `--allow-panic` for purity alone or `--allow-impure` for
panic-freedom alone. To disable both public checks, select at least one
resource check with `--deny-alloc` or `--deny-lock`.

A public re-export exposes the dependency's public methods and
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
[Lint levels](#denying-panics) select code for the panic check, and attributes
such as this one for the others.

```rust
#[cfg_attr(rust_pure, rust_pure::pure)]
fn decode(input: &[u8]) -> Option<u8> {
    input.first().copied()
}
```

### Linear values

Mark a struct or enum with `#[cfg_attr(rust_pure, rust_pure::linear)]` to
make every instance a must-consume value. Each normal path must return it
or move it into a verified consumer. Only an audited function can retire
the marked value. Moving out a field or matching the token with a wildcard
doesn't discharge it. A marked type cannot implement `Copy`.

```rust
#[cfg_attr(rust_pure, rust_pure::linear)]
pub struct AckToken(u64);

#[cfg_attr(rust_pure, allow(rust_pure::linear, reason = "retire acknowledged token"))]
pub fn retire(_: AckToken) {}

fn finish(pending: Option<AckToken>) {
    if let Some(token) = pending {
        retire(token);
    }
}
```

Unmarked wrappers can be destructured to consume their linear fields.
Ownership follows fields, captures and owning `PhantomData<T>` in non-`Copy`
owners. A `Copy` ID with a phantom token owns no token. Use a small audited
helper to push or drain values in opaque containers such as `Vec<AckToken>`
and `Box<AckToken>`. The caller cannot prove them empty. An audit covers
the named function only. A closure it returns has no verified consumer
status from that audit. Use `--verbose` to see the trusted boundaries.

Borrowing does not transfer ownership. Passing mutable access to a
consumer still requires verification, even inside an `Option<&mut AckToken>`,
`RefMut` or `MutexGuard`. Shared access to interior-mutable storage counts too.
Once a local is mutably borrowed, the checker assumes any variant is
possible. For example, `finish(slot.take())` works with a borrowed
`slot: &mut Option<AckToken>`. For an owned local, also consume the slot
by value with `finish(slot)` or match it again before returning.

The checker recognizes the exact core definitions for `?` on `Option` and
`Result` (with unchanged error type), their `unwrap` and `expect` methods,
`Option::take`, `mem::swap` and `mem::replace`. Both sides of a swap need
handling. Other unverified operations on ownership or mutable access,
including `mem::take` and `Option::as_mut`, need an audit.

This check runs on every invocation, including `--annotated-only`. It uses
rustc's move paths and initialization dataflow on borrow-checked
`mir_promoted`, including promotions, before drop elaboration can remove
moves of tokens without destructors. Cleanup paths are excluded because
panics abort. Checked workspace crates record verified consumers beside
their metadata for downstream calls.

Declare the cfg for ordinary Cargo builds.

```toml
[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ["cfg(rust_pure)"] }
```

## Trust boundary

The checker allows Rust allocation, computational intrinsics and std's math
imports. For example, a `BTreeMap` or a `HashMap` with a deterministic
hasher can pass. The default `HashMap` reaches the OS for its seed. The
check makes no promise about heap addresses or bitwise reproducibility.

Trust follows the definition, not the name. Only the sysroot's own declarations
of the platform's math, allocator, errno and `syscall` functions count, and only
its own intrinsics from a fixed list in `rust2_driver::trust`. A crate that
declares its own `log`, or uses the `libc` crate's `malloc`, needs an audit on
the declaration or on a function that calls it. An intrinsic missing from the
list fails by name.

The purity and panic checks follow a `#[global_allocator]` in the crate graph
into its own methods. Without one, allocating, reallocating and freeing count
as pure and unable to panic. A library's result assumes that the binary using
it installs no other allocator. Running out of memory is outside every
guarantee. Std aborts, but an `#[alloc_error_handler]` can do anything.

Inline and naked assembly require an explicit audit. Place
`#[cfg_attr(rust_pure, allow(rust_pure::impure, reason = "audited AES round"))]`
on the smallest reviewed function. The checker trusts its entire body and
reports the reason under `--verbose`. Argument evaluation stays in the caller.

## Caller-supplied capabilities

The default panic check reports unknown callbacks and trait calls as `unproven`. With
`--allow-panic`, a library or independently selected binary helper can pass **conditionally**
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

## Resource checks

Use `--deny-alloc` to reject heap allocation, reallocation and deallocation,
including drops, and `--deny-lock` to reject OS locks, condition variables,
parking, wakes and scheduler yields. For real-time roots, use both flags together because an allocator can lock internally. These flags add to
the default checks. Annotated roots
always count for their own effect, even on private items. Use `--annotated-only`
without any allow or deny flags to restrict all checks to those roots.

```rust
#[cfg_attr(rust_pure, rust_pure::no_alloc, rust_pure::no_lock)]
fn tick(samples: &mut [f32]) {
    samples.fill(0.0);
}
```

These are MIR reachability checks. A spare-capacity invariant can keep
`Vec::push` from allocating at runtime while its growth path still fails.
Atomics and computation are allowed. A spin loop can pass, so this does
not prove bounded latency. The checker stops at panic entry points in the
aborting build and excludes panic hooks and runtime internals.

The boundary is the imported operation. Rust allocator shims, C allocators
and Windows heap calls count as allocation. POSIX, Darwin and Windows
synchronization imports and Linux futex calls count as locking. Neither
check looks inside the other category's imports, including a custom global
allocator behind a Rust shim. Linux syscall numbers are checked at each call
site. Std's raw identity and clock syscalls on the allowlist can pass, while unknown or nonconstant
numbers fail. The same calls through a crate's own `syscall` declaration, the `libc` crate's
included, need an audit. Other opaque imports require an audit, except for std's
math and runtime symbols and platform errno accessors.
Unknown callbacks, virtual calls, drops and assembly also fail.
Audit only the reviewed function with a reason, independently per effect,
using `#[cfg_attr(rust_pure, allow(rust_pure::alloc, reason = "preallocated capacity"))]`
or `#[cfg_attr(rust_pure, allow(rust_pure::lock, reason = "setup only"))]`.

### Linux pilot

In [moq](https://github.com/moq-dev/moq/commit/14436ecfce05f062ad5656f41836840d9170b14b),
checking the playback callback body with f32 samples reaches `Mixer::fill`'s
vector growth path and channel backoff through `try_recv` to `sched_yield`.
Checking `Mixer::retire` separately finds the free on failed handoff and
the yield through `try_send`. These are possible paths, not observations
of a running audio device.

Once kuic marks its frame type and audits its retirement or drain helper, this
compiler check can replace `sh/rs/frame-drop.sh`. Until that migration lands,
the script remains a separate check because resource analysis cannot distinguish
the receive loop's legitimate datagram copies from an unwanted frame drop.

## Panic boundary

Purity checks argument evaluation and explicit I/O up to the panic runtime.
For example, `Vec::with_capacity(n)` can panic on capacity overflow. That
possibility alone does not make the allocation impure. In contrast,
`panic!("{}", read_clock())` must pass the purity check for `read_clock()`
because Rust calls it before entering the panic runtime.

The guarantee excludes panic handling, including the handoff from
`panic_fmt` to `panic_impl`, the standard handler and user hooks. A hook
can write to stderr even when the checked code passes.

## Denying panics

`deny(rust_pure::panic)` on a crate, module, item or expression guarantees that
the code it covers cannot panic, or fails at each line that may. Private code
counts, and so does everything the covered code calls.

```rust
#![cfg_attr(rust_pure, deny(rust_pure::panic))]
#![cfg_attr(rust_pure, allow(rust_pure::capacity, reason = "inputs are bounded by the frame limit"))]

fn lookup(table: &[u8], tag: u8) -> u8 {
	#[cfg_attr(rust_pure, expect(rust_pure::bounds, reason = "every table has 256 entries"))]
	let kind = table[tag as usize];
	kind
}

fn prefix(input: &[u8]) -> Option<&[u8]> {
	if input.len() >= 4 { Some(&input[..4]) } else { None }
}
```

By default every lint denies whatever the public API reaches, with no attribute.
`--allow-panic` and `--annotated-only` check only code whose source sets a level.

| Lint | Reports | Fix |
|---|---|---|
| `bounds` | an index | `get` |
| `slice` | a slice or string range | `get`, `split_at_checked` |
| `overflow` | arithmetic, where the profile checks it | `checked_add`, `wrapping_add` |
| `division` | a divisor that may be zero | `checked_div`, `NonZero` |
| `unwrap` | `unwrap` and `expect` | `?`, `match` |
| `explicit` | `panic!`, assertions and other library panics | |
| `capacity` | a growing `Vec` or `String` | `try_reserve` |
| `unproven` | a call through `dyn`, a function pointer, an import or assembly | |

`rust_pure::panic` is the group of all eight.

### Which line reports

Each problem is reported at the nearest line the crate owns, once for each lint,
however many roots reach it. Below that line, the report shows the shortest
path to the panic. A call to another crate reports at the call. A re-export
of another crate's item reports at the `pub use`. A call to a local function reports
in that function if a lint denies it there or the public API reaches it. Otherwise
the function promises nothing, and the call itself reports.

A `warn` reports without failing, and promises its callers nothing.

### Accepting a panic

`allow` and `expect` accept a site for a `reason`, which is required, and callers
then trust it. They accept only their own lint, so an accepted index still reports
its other problems. An `expect` that nothing matches fails. Accepted sites hold for
downstream crates too, and `--verbose` lists each one a check relied on.

Put an `allow` for a foreign function on its declaration, or accept each call.

### Proofs

The first pass follows optimized MIR, including dependencies and drops. The
check uses the selected Cargo profile's overflow and debug assertions, with
aborting panics, optional UB instrumentation disabled and optimized standard
library MIR. The guarantee assumes valid Rust, including the safety contracts
of unsafe operations. A report shows what the compiler could not rule out,
not that some input triggers it.

When sites remain, the driver emits LLVM IR once for the crate at
`-Copt-level=3`, retaining overflow and debug checks. In each function it clears
every kind of panic that LLVM left out, so `prefix` above passes. Clearing happens
before any lint fires, so an `expect` there is unfulfilled. The result covers that
optimized build only. Use `--no-llvm-proof` to require a MIR proof.
`--verbose` says which of the two proved each function.

LLVM cannot clear a generic function without a concrete instance, a callable that a
function holds rather than calls (in a closure, future, callback table or vtable), or a
function where it left an indirect call or a missing definition. One index that
survives keeps every `bounds` report in its function.

`Vec::reserve` and `push` can panic on capacity overflow, so they report.
`try_reserve` returns that error instead and passes, as does dropping a `Vec`. It
is the only fallible growth on stable `Vec` and `String`.

### Testing the proofs

`tests/oracle.rs` runs what the checker proves. It draws functions from a seeded grammar
(`nightly/extract/oracle`), checks them for panics, locks and allocation, runs each
natively on 500 inputs, and fails if one panics, takes a mutex or allocates against its proof.
The merge queue runs a fixed seed. The nightly runs the day's, as does

```sh
just driver test --run-ignored only --test oracle
```

which prints the seed. Set `RUST2_ORACLE_SEED` to replay one.

### Decoder checks

No malformed input was shown to panic any of these decoders.

- **moq-net** — `decode_quic` on a byte slice passes, by LLVM. `Decoder::bytes` has no
  problem of its own. An `overflow` survives in
  [Decoder::slice](https://github.com/moq-dev/moq/blob/cc7d1ea1a758290418434211d15690075eb46394/rs/moq-net/src/coding/decode.rs#L164-L201)
  and `Decoder::varint`, which both call `short`. It subtracts the remaining length from
  the original length before saturating addition. Construction sets them
  equal. Reads consume a prefix or restore a previous slice. Even after
  inlining, LLVM lacks that receiver invariant.
  [Caller checks](https://github.com/kixel-ai/rust2/issues/2076) would need
  to establish it upstream. `varint` also adds one to a slice's length.
  `AnnounceDecoder::start` has 27 reports, from hash tables, allocation and logging.
- **kuic** — `TransportParameters::read` on a byte slice has three:
  an `overflow`, a `slice` and an `explicit` in private functions it calls.
- **rind** — The 23 key constructors have 279. Four private-key ones in agreement and
  ECDSA stop only at one function pointer each. The others reach formatting, assembly, CPU
  intrinsics, OS imports and indirect dispatch. ML-DSA and SLH-DSA also
  depend on generic parameter sets, which LLVM cannot check.

The whole public API of moq-net has 38,298 reports on 8,503 lines, in 81 MB and under
three minutes. LLVM clears another 966.

Reproduce on x86_64 Linux with [moq](https://github.com/moq-dev/moq/commit/cc7d1ea1a758290418434211d15690075eb46394)
and [rind](https://github.com/kixel-ai/rind/commit/20ae287287f82478f2df6fced0480c5aa0133f4d),
in fresh disposable copies under `.tmp` in rust2. The commands use the dev profile
and default features. The wrappers instantiate generic readers without `_fuzz`
assertions. Exclude the incidental `AnnounceEncoder::start` from the tally.
All four exit nonzero.

```sh
attr='#[cfg_attr(rust_pure, deny(rust_pure::panic))]'
just driver pure --manifest-path "$PWD/.tmp/moq/Cargo.toml" --allow-impure -- --locked --lib -p moq-net

net=.tmp/moq/rs/moq-net/src
sed -Ei "/pub fn (slice|varint|bytes)\\(/i $attr" "$net/coding/decode.rs"
sed -i "/pub fn start(/i $attr" "$net/lite/compress.rs"
sed -Ei "/pub fn from_(spki|pkcs1|pkcs8|sec1)\\(/i $attr" \
  .tmp/rind/rind/src/high/{agreement,oaep,signature/{any,ecdsa,ed25519,ed448,ml_dsa,rsa,slh_dsa}}.rs
printf '\n%s\n#[unsafe(no_mangle)]\npub fn pilot(mut b: &[u8]) -> bool { decode_quic(&mut b).is_ok() }\n' \
  "$attr" >> "$net/coding/varint.rs"
printf '\n%s\n#[unsafe(no_mangle)]\npub fn pilot(side: Side, mut b: &[u8]) -> bool { TransportParameters::read(side, &mut b).is_ok() }\n' \
  "$attr" >> .tmp/moq/rs/kuic/src/transport_parameters.rs

just driver pure --manifest-path "$PWD/.tmp/moq/Cargo.toml" --annotated-only -- --locked --lib -p moq-net
just driver pure --manifest-path "$PWD/.tmp/moq/Cargo.toml" --annotated-only -- --locked --lib -p kuic
just driver pure --manifest-path "$PWD/.tmp/rind/Cargo.toml" --annotated-only -- --locked --lib -p rind
```
