# Binding benchmark

What [rust2-ffi](../../ffi/README.md)'s bindings cost over Rust, per language, on the moq
stand-in `just ffi bench` exports, against BoltFFI's numbers below as targets.

```bash
mbx setup  # once: the warm export rows build through mbx's Cargo shim, 1.32 or later (the web rows measured on 2.0)
nix develop .#bench --command just ffi bench  # build, run 3 rounds, and write ffi/target/bench/report.md
nix develop .#bench --command just ffi bench-run 5  # rerun what `bench` built, 5 rounds
nix develop .#android --command just ffi bench-android  # the Kotlin rows on HotSpot and on the Android device adb reaches
```

`ffi/moq/bench/export.*` time the same cases in each language, `export.rs` the floor
on the stand-in's API from Rust, and `moq-c.c` moq's hand-written rs/libmoq, which
has only the stamped write. `export.ts` runs on Node and, through `browser.ts`, in
headless Chromium and Firefox, over a wasm32-wasip1 build of the stand-in
([TypeScript](#typescript)), and on Node through the Node binding's addon
([Node-API](#node-api)). Each program runs its cases twice and prints the second,
so a JIT has warmed up, in wall time and in the process's CPU time on every thread.
`just ffi bench-run` runs each program once a round, records the 1-minute load average
over each run, and [the Rust reporter](../../xtask/src/bench/ffi/report.rs) prints each case's median over the rounds
beside the median load, then the export's build cost and sizes. Each round also times,
from an emptied target and without a compiler cache, the export (`rust2-ffi`, which
runs a release `cargo check` of moq under its driver), native and for wasm32, beside moq's
own of the same crates, and the generated crate's release build beside moq's own release
build, each with its peak RSS, through [wait4](../../xtask/src/bench.rs), and each export again
warm through mbx, from a store of the round's own that one export filled ([the export's
cache](#the-exports-cache)). [Instruction counts](#instruction-counts)
count each single-threaded case nightly on main for Kixel Quest.
[rs.* std wrappers](rs.md) times handle-backed standard-library types against today's
copied values in these programs. [Multi-package exports](multi-package.md) measures
splitting a monolithic facade into per-crate binding packages over a shared `rs` runtime. [Caller
size](caller-size.md) measures the web module cut to what one caller names, by metadce and
by linking its LTO object again. [Ref, RefMut, and lazy iterators](refs.md) models runtime-checked
borrows and lazy borrowing iterators against today's lent handles and eager collection.
[Call-scoped views](views.md) compares one-off and reused shared inputs against the generated checked calls in C and a CPython projection.
[Baseline Wasm SIMD](simd128.md) measures the web module built with `+simd128`.

| case | what it times | BoltFFI's nearest |
|---|---|---|
| handle call | `track.is_closed()`: one borrowed handle, a bool back, and moq's own read lock | `noop()` |
| u64 getter | `demand.start()`: one borrowed handle and a field read, so all but 0.4 ns is the binding's | `group.sequence()` |
| shared call, own call | the handle call on 4 threads at once, on one handle they share, then on a clone each | none |
| shared getter, own getter | the u64 getter the same way | none |
| record return | `track.largest()`: an `Option` of two `u64`s, copied across | `track.info()`, a record |
| object return | `track.info()`: a new handle, freed | none |
| bounded record, borrow, handle | Python only: `group.timescale()`, `broadcast.info()` and `info.with_priority(1)`, calls that [keep the GIL](#bounded-calls), and on 4 threads, the first two on one handle they share and the last on one each | none |
| field | `info.priority`: an `i8` `pub` field read, which no user code reaches, a leaf in Python | none |
| write | a group of 100 B `Frame` records with one `Timestamp`: `track.append_group` writes the first and `group.write_frame` writes the rest | `write_frame` |
| stamped write | the same with a new `Timestamp` per frame, as a caller holding a `u64` must | none |
| ready read | a 100 B frame written, then read through a new future ready at its first poll | `await noop_async()`, plus a write |
| woken read | a read started before its frame is written, with `track.append_frame` opening the group before its first payload is written | `await yield_once()`, plus a write |
| reader loop | one reader and writer live for all groups, including their handoff; Go waits for a real pending poll before writing | none |
| Swift drained reader | a separate executor diagnostic: one reader drained before each write, without a writer task or permit handoff | none |
| `payload-byte` | read the first byte of the 100 B payload already returned in the `Frame` record | none |
| `ready-read[size]` | ready reads of the same cached frame through fresh readers, from 16 B to 1 MiB in TypeScript | none |
| throughput | groups of 100 frames written and read across the binding, each returned payload's first byte touched, about 64 MiB | throughput |

The historical `payload` and `payload[size]` timings below measured a separate getter.
Returning the payload now contributes to the frame read in the ready, woken, loop, throughput,
and `ready-read[size]` cases. The per-size timings also include opening and closing the reader.

The four threaded cases start their threads, wait until all are ready, then time each
making a million calls (Python 100,000), as the single-thread rows do. Wall time is per call
on one thread and CPU time per call over all of them, so where the threads never meet,
each equals its single-thread row. A clone is a new handle over the same Rust value, so
both cases share moq's own state and differ only in the binding's: the gap between them is
what a binding's run-time checks cost under contention. The handle call also takes moq's
read lock, which all four threads share in both cases; the getter takes none. C, C++,
Kotlin, Swift, and Python use OS threads, and Go goroutines.
TypeScript has none: the module runs on the one JavaScript thread that loaded it.

A woken read starts its read the language's own way: by polling in C, C++, and Rust; a
`Task` and a yield in Swift and Python; a goroutine and a yield in Go; an undispatched
coroutine in Kotlin; and in TypeScript, a promise made before the
write, which polls once and pends. So it measures a task's start and its
wake, and in Swift, Python, and Go, a read the scheduler had not yet started is ready
instead of woken.

The `loop` case removes task creation per frame: one reader loops over all groups and
one writer supplies them. Kotlin, Python, Swift, and TypeScript include a permit handoff per
frame and an acknowledgement before advancing groups, bounding queued work. Swift runs
on its default global pool. Its writer can race the read's first poll, so this is a
streaming workload, not an isolated measurement of every read suspending.

Go uses the same pending-context notification as its future correctness tests: `Done`
notifies the writer only after a poll has pended with its real waker registered. It
returns nil because this benchmark never cancels. The writer cannot race that poll;
the final count asserts exactly one pending notification per frame. Go's measured
handoff is thus after registration, rather than before the call as in the other loops.

Swift also reports `drained`, a separate diagnostic on a preferred executor. This thread
drains one reader to suspension before each write, then drains it until that frame is
consumed, checking the count on both sides. It has no writer task or permit handoff and
must not be ranked against the managed `loop` row. C, C++, and Rust's existing `woken`
cases already manually poll in one loop; they remain the native floor, without printing
the same measurement twice under another name.

Each case that writes groups writes them to a track of its own, created before its clock
starts and freed after it stops. A track caches every group written to it until it is
freed: a broadcast's pool evicts by its expiry only when something polls it, and nothing
here does. Before, every case wrote to one track, so a round held all of its frames, about
1.4 GB in C and Rust, and each later case ran on a heap that grew as it ran; now a round
peaks near 290 MB there. Go and Swift peak at 1.1 and 1.2 GB, as their reads run on many
threads, each with a glibc malloc arena that keeps what it freed: with
`MALLOC_ARENA_MAX=1` they peak near 330 and 400 MB.

## Instruction counts

[SwoleSim](https://github.com/kixel-ai/swole) counts each single-threaded case's instructions
for Kixel Quest, which keeps main's history of each and bisects a regression
to its PR. [`valgrind.yml`](../../.github/workflows/valgrind.yml)
runs `just ffi count` in the bench shell nightly on main, and on each commit a bisect
dispatches it on, with the benchmarks it narrows down as its `benchmarks` input, and uploads
the `metrics.json` it writes as its `kixel-metrics` artifact. No pull request runs it:
nothing fails on a count, so a change compares on its own host instead.

```bash
nix develop .#bench --command just ffi count run                 # each case's count
nix develop .#bench --command just ffi count compare origin/main # each case's change from main
```

`just ffi count` builds the programs with `bench-build`, then runs each language of
`RUST2_COUNT_LANGS` in a separate SwoleSim process. `run` calls `swole sim` and `compare <base>`
calls `swole sim <base>` to measure both revisions with the same simulator. Each program launches
through the `target/xtask/debug/xtask` its own revision's `bench-build` built, so a compare base
must build one there. `run` passes swole only the few variables the runner lists:
SwoleSim hashes the whole environment of a program that reads it all, as xtask and CPython do, into
each metric's name, and `nix develop` and CI set some of it afresh each time. Both sides of a compare
share one environment, so it passes everything.

A compare reaches back only to [kixel-ai/rust2#1034](https://github.com/kixel-ai/rust2/pull/1034),
which moved the programs' hooks off CodSpeed's instrument-hooks: a base before it builds
them over `CODSPEED_INSTRUMENT_HOOKS`, which today's bench shell lacks, so its build fails,
and its programs would count only under `RUST2_CODSPEED`, which today's `count` no longer
sets. To compare across it, count each
revision with `just ffi count run --out <file>` in a checkout of it, in its own bench shell,
and compare the two files by name.

Counts from before [kixel-ai/rust2#1046](https://github.com/kixel-ai/rust2/pull/1046), which
moved the runner to swole, are under another fingerprint, so their Kixel Quest series end there
and new ones start: swole's preload differs, and its bytes enter the fingerprint.

The switch from stock Valgrind to SwoleSim starts another Kixel Quest series. The simulator
enters the fingerprint in each metric name. Compare instructions only within a fingerprint,
even when the benchmark names match. Keep the historical Valgrind measurements below separate.

Each binding brackets each case through [`hooks.h`](../../ffi/moq/bench/hooks.h). SwoleSim
recognizes the Callgrind client requests from rust2's pinned `pkgs.valgrind.dev` headers.
Each case has a name such as `ffi/moq/bench/export.py::python::write` or
`ffi/moq/bench/export.c::c::throughput[1024]`.
The Rust floor's cases are `#[bench]` functions instead, counted through
[swole's harness](https://github.com/kixel-ai/swole/blob/main/crates/swole/README.md), from the flake's lock, under the same names, such as `ffi/moq/bench/export.rs::rust::write`, each with a broadcast of its own.
Each program skips warm-up and runs one round with a tenth of the groups (100,000 calls per
case, 10,000 for Python). Only timed rounds measure `shared:*`, `own:*`, and Kotlin's
`objects` because contention depends on thread scheduling. SwoleSim counts instructions across
all threads during each bracket. It reports the median of five runs for threaded jobs.
Each count covers the whole loop. Time spent waiting adds no instructions.

A language joins only if its counts hold still and fit the nightly: the same build, run twice, must move no
case by more than a few percent. `RUST2_COUNT_LANGS` in [the runner](../../xtask/src/bench/ffi.rs) lists
those that pass.

### SwoleSim stability

Measured 2026-12-25 on **fedora** with SwoleSim `x86_64-e7ecbbdc1dcc`, two runs of one build, each
from its own `nix develop` shell, gave the same metric names and values for every Rust (14), C (15),
C++ (14), moq-c (1), and Python (19) case. moq-c's runtime thread runs beside its case, so its count
is the median of five.

Node (25 cases) is out of the nightly count: `RUST2_COUNT_LANGS=ts-node just ffi count run` still
counts it, but slowly. V8's idle workers make every case `threaded`, so SwoleSim
runs the program five times, one after another, retranslating everything whenever V8 changes its
code. On **azure-x64** a pass took 32 minutes and over 13 GiB, and all five
[about 2 hours 45](https://github.com/kixel-ai/swole/issues/417). The nightly has 180 minutes, build
included, on a 16 GB runner.

### Historical Valgrind stability

Measured 2026-11-14 on **nixos** with stock Valgrind 3.27.1 and the flags
CodSpeed's runner passed, in pairs of runs of one build, the largest move of any case
between two runs:

| language | largest move | |
|---|---|---|
| Rust, C, C++ | none: every count identical | joins |
| moq-c | 0.36% (`stamped`, with all the calls), 0.1% with a tenth | joins: moq's runtime thread runs beside it |
| Python | 0.21% (`throughput[1024]`) | joins: asyncio's poll of its selector depends on time |
| Swift | 52% (`throughput[16384]`), 8.8% in another pair | leaves: the global executor's threads interleave by time |
| Go | 362% (`stamped`), 330% (`record`), 84% (`loop`) | leaves: its collector and scheduler run inside each case, and its preemption signal crashes Callgrind unless `GODEBUG=asyncpreemptoff=1` |
| Kotlin | 172% (`call`), 108% (`getter`) | leaves: without the warm-up, the JIT's and collector's threads compile and collect inside each case, and the JVM's C2 code crashes under Valgrind unless its implicit null checks are off |
| TypeScript (Node) | 0.0003% (`payload[16]`), measured 2026-11-24 on **fedora** under rust2-bench, now swole | held still, but [SwoleSim is too slow for it](#swolesim-stability): see below |

Node, 24.22.2, holds still only once neither V8 nor moq reads time while counted. V8
compiles, sweeps, and collects on its own threads, by time, and Valgrind counts every
thread: with its default flags, two runs moved `write` 113%. `bench-program` passes, under
`RUST2_COUNT`, `--single-threaded`, which keeps that work on the main thread;
`--predictable --predictable-gc-schedule`, so a collection follows allocation rather than
time; `--expose-gc`, so `export.ts` collects before each case; and `--wasm-sync-tier-up`,
so the module's hot functions compile where they trip their budget, not on a worker
whenever it gets to them, which `--single-threaded` leaves on. `bench-run`, which times,
passes none. And under Valgrind `export.ts` replays the clock and the random bytes the
module's WASI imports read: a clock a microsecond later each read, from a fixed origin.
moq stamps each frame's arrival and keys its accounting by it, so with the host's clock a
count depended on how slowly Valgrind ran the case and on the host's load.

Two runs of one build on **fedora**, the largest move of any case, as each fix joined:

| Node under | largest move |
|---|---|
| V8's default flags | 113% (`write`), 69% (`stamped`), 49% (`ready`) |
| the four flags it had under CodSpeed, `--v8-pool-size=0` the fourth | 63% (`ready`), 56% (`write`), 54% (`woken`), on hosted runs and **fedora** |
| those, and the replayed clock | 8.3% (`write`), 5.6% (`woken`) |
| `--wasm-sync-tier-up` too, without `--v8-pool-size=0` | 0.0003% (`payload[16]`) |

`--v8-pool-size=0` is gone because Node reads 0 as a pool sized by the host's cores, 31
workers on **fedora**, not as none. `--no-incremental-marking` also held still, but made
each collection that the payloads' external memory starts a full pause, 6.5 times
`throughput[1024]`'s count, so incremental marking stays. The Chromium and Firefox columns
stay out: a browser's processes would each count apart.

On CI, two runs of one commit under CodSpeed (kixel-ai/rust2#805's 11a94ff) left all 58
benchmarks untouched: the largest move was Python's `throughput[1024]`, 2.4%, then its
`throughput[100]` and `ready`, under 2%, and every one of Rust's, C's, C++'s, and moq-c's
rounded to 0%.

Each leaver keeps its hooks, so it rejoins by `RUST2_COUNT_LANGS` once a pair of runs holds.

## Concurrent calls

Measured 2026-11-15 on **nixos**, an AMD Ryzen 9 5900XT (16 cores in two 8-core dies, 32
threads), through `quest gate`, against moq `ffcb7cd9`. Before is rust2 `f84ec06c`, where
every shared borrow counts on the handle's one `state`. After is the reader-biased
borrow below. Each program alternated before and after for 5 rounds, at a load average
of 1.4 to 2.9, and each cell is the median. Rust 1.98.1, GCC 16.2.0, OpenJDK 21.0.13 with
Kotlin 2.4.21, Swift 6.4, Go 1.27.3. Nanoseconds per call, CPU first, then wall. Kotlin's
CPU clock ticks in 10 ns, so its CPU cells under 100 ns are coarse.

Before:

| call | C | C++ | Kotlin | Swift | Go |
|---|---|---|---|---|---|
| u64 getter, one thread | 3.4 / 3.4 | 3.3 / 3.3 | 20 / 13 | 3.8 / 3.8 | 30 / 30 |
| 4 threads, one shared handle | 99 / 117 | 123 / 137 | 392 / 403 | 123 / 135 | 232 / 233 |
| 4 threads, a handle each | 3.8 / 4.1 | 4.2 / 4.5 | 10 / 10 | 7.4 / 8.3 | 34 / 36 |
| handle call, one thread | 6.4 / 6.5 | 6.5 / 6.5 | 20 / 12 | 10.5 / 10.5 | 31 / 31 |
| 4 threads, one shared handle | 185 / 190 | 204 / 211 | 415 / 390 | 328 / 335 | 291 / 293 |
| 4 threads, a handle each | 136 / 141 | 135 / 140 | 168 / 175 | 148 / 153 | 171 / 180 |

After:

| call | C | C++ | Kotlin | Swift | Go |
|---|---|---|---|---|---|
| u64 getter, one thread | 3.4 / 3.4 | 3.4 / 3.4 | 20 / 13 | 4.6 / 4.6 | 32 / 32 |
| 4 threads, one shared handle | 6.9 / 7.7 | 8.0 / 10.5 | 20 / 26 | 11.7 / 12.5 | 39 / 40 |
| 4 threads, a handle each | 4.2 / 4.6 | 4.2 / 4.6 | 10 / 11 | 9.0 / 9.8 | 34 / 35 |
| handle call, one thread | 6.4 / 6.5 | 6.4 / 6.5 | 20 / 12 | 9.9 / 10.0 | 32 / 32 |
| 4 threads, one shared handle | 133 / 145 | 122 / 126 | 128 / 106 | 73 / 83 | 182 / 192 |
| 4 threads, a handle each | 132 / 141 | 119 / 127 | 192 / 177 | 163 / 168 | 177 / 185 |

What they show:

1. **A shared handle's borrow no longer bounces a cache line.** Before, every shared
   borrow at the C ABI was a compare-and-swap in and a `fetch_sub` out of the handle's
   `state`, so 4 threads on one handle cost C's getter 99 ns against 3.8 on a handle each.
   Now, once two borrows meet on the count, the handle is biased, and each later borrow
   publishes it in its thread's slot of a table instead (`ffi/std/borrow.rs`, after
   BRAVO, Dice and Kogan, USENIX ATC 2019), so threads sharing it write nothing in common.
   C's shared getter is 6.9 ns, within 2 of a handle each.
2. **The language hold counts take the same table.** Go's, Kotlin's, and a Swift class's
   hold count on the object was a second contended line, which now goes to a table of the
   binding's own: Kotlin's shared getter fell from 392 to 20 ns, Go's from 232 to 39, and
   Swift's shared handle call on `TrackProducer`, a class, from 328 to 73.
3. **moq's read lock is the rest of the handle call.** With the handle's lines gone, a
   shared handle call costs what a handle each does, about 120 to 190 ns: the clones share
   moq's state, so its lock contends in both.
4. **The single-thread rows hold, except Swift's getter.** C's, C++'s, and Kotlin's are
   unchanged. Go's hold costs 0.1 ns more in a Go microbenchmark, within this row's run to
   run spread of 1 to 2 ns. Swift's getter on a noncopyable `GroupDemand` calls the same
   Rust export as C's, whose row is flat, yet costs 0.8 ns more from Swift.
5. **Swift's getter moved with its code's placement, not the borrow.** Swift calls the
   export through a merged thunk, by an indirect call, at the same bytes before and after.
   Remeasured at rust2 `c12c4c0e` (3 rounds a cell, load 1.3 to 3.5, CPU ns): shifting all
   code in 16-byte steps moves the getter between 4.0 and 4.5 with a 64-byte period, and
   shifting the Rust export alone, by up to 128 bytes, moves it by no more than 0.1. The
   earlier count-only borrow, rebuilt on the same tree, costs 4.15. A Swift wrapper marked
   `@inlinable`, so the loop calls the export directly, costs 3.5 at every shift, as
   every generated wrapper now is: [Swift's inlined calls](#swifts-inlined-calls).

The load limits these numbers: 4 threads beside others' leave the scheduler free to place
them on one die or across both, whose line transfer is slower. Read the shared rows as
their order of magnitude, against a handle each, at the same load. Rust's and Python's
columns are not remeasured: Rust borrows natively, and Python's threads serialize on the
GIL, which dwarfs the handle's own contention.

## Leaf calls

A leaf is a call the export proves runs no code but std's and the glue's, waits on no
lock, and calls no binding: a method or `pub` field of a `Send` object, taking and returning
scalars, whose body and each `Deref`'s on the way its MIR proves so, or a `PartialEq` or
`Hash` derived down to primitives (the rule since widened to [`CallClass`](../../ffi/c/src/abi/class.rs), [below](#bounded-calls)).
Python keeps the GIL across one. Kotlin also checks the JNI glue for upcalls ([Kotlin on ART](#kotlin-on-art)).
The `field` case reads `track::Info::priority`, a field; the u64 getter, `demand.start()`,
a method returning one, is a leaf since the export reads its body ([below](#leaf-bodies)).

Measured 2026-11-19 on **fedora**, an AMD Ryzen 9 9950X (16 cores, 32 threads), through
`quest gate`, against moq `ffcb7cd9`. Before is rust2 `52070b3d` with this change's
programs; after is this change. Each program alternated before and after for 5 rounds at a
load average of 4 to 26, and each cell is the median wall time in ns per call.

| case | before | after |
|---|---|---|
| C `field`, which no binding wraps | 8.1 | 8.0 |
| Python `field` | 63.3 | 26.2 |
| Dart `field` | 30.8 | 12.6 |
| Dart `hop:field` | 2,296 | 12.3 |
| Dart `hop:call`, no leaf | 2,718 | 2,549 |

Dart's three levers, apart, as variants of the generated `priorityGet` built over each side's
library, in the same rounds (wall ns):

| variant | `field` | `hop:field` |
|---|---|---|
| through the serving thunk, in an arena holding the handle (before) | 30.8 | 2,296 |
| through the thunk, with no arena or hold | 21.7 | 2,480 |
| the C function directly, not as a leaf, with no arena | 21.4 | 21.5 |
| a leaf call, in an arena holding the handle | 19.6 | 21.4 |
| a leaf call, with no arena (after) | 12.6 | 12.3 |

So the arena costs about 9 ns, `isLeaf` saves another 9, and the thunk costs nothing until
Rust holds a closure, when it hands each call to a worker thread for 2 to 3 us. A call that
is no leaf but holds only its receiver needs no arena either, only the hold: it now holds
the receiver itself. Measured 2026-11-19 the same way, 5 rounds at a load of 16 to 24,
against the leaf change alone: Dart's handle call fell from 46.1 to 37.9 ns, the u64 getter
from 31.1 to 23.4, the record return from 56.5 to 50.0, and `frame.payload` from 65.6 to
60.7, with `field` at 13.0; a call the arena still serves, such as the write, moved only
within the spread of its rounds.

Python's 37 ns is more than the 10 to 15 the per-language audit estimated for the GIL's
round trip, as `rt::call` does more around it: it may look for the event loop running, and
after the call drains what other threads freed and resumes what the call woke, all of which
a leaf skips. A call that is no leaf, such as `track.is_closed()`, which takes moq's lock,
still pays it.

### MIR effect tiers

On azure-x64 (2026-12-15), the pinned moq facade exported 5,034 functions and methods.
1,673 proved callback-free and 1,673 proved nonblocking. The sets need not coincide:
a loop can be callback-free without a bound. Of 492 objects, 56 proved trivial to
drop. Kotlin registered 189 fast methods, down from 333. The old set included handle
checks whose failure constructs a Kotlin exception. The new set includes bounded
primitive calls and fixed-size slot returns but excludes those upcalls, even for field getters.

Both all-language `nix develop .#bench --command quest gate just ffi bench` runs
ended with signal 15 before completing all languages. For the affected rows, I ran its
Python and Kotlin programs directly with the same release profiles, shared hooks
and inputs against the base (`f89cab0518`) and revised exports of moq `ad55afde`.
Each program ran three times per side in ABBAAB order. Median wall ns per call on
the shared host with concurrent builds:

| case | Python before | Python after | HotSpot before | HotSpot after |
|---|---:|---:|---:|---:|
| handle call | 168.5 | 170.6 | 50.1 | 58.2 |
| u64 getter | 72.3 | 67.3 | 41.7 | 44.8 |
| record return | 264.7 | 303.8 | 101.3 | 120.5 |
| object return | 373.4 | 412.4 | 211.9 | 257.9 |
| field | 69.9 | 78.5 | 43.8 | 45.2 |
| ready read | 3,065 | 2,373 | 1,450 | 1,781 |
| woken read | 28,088 | 24,008 | 4,212 | 4,917 |
| reader loop | 19,107 | 21,318 | 3,811 | 4,405 |

Python results were mixed and the HotSpot medians rose. Individual runs varied
substantially (the revised HotSpot object return ranged from 191 to 279 ns).
HotSpot does not implement ART's fast transition. The object case returns `track::Info`, whose
drop did not qualify. The Python fixture isolates the changed paths by counting
`asyncio._get_running_loop` calls with a pending receive. A scalar call, a loop and
a temporary handle together made zero lookups, and the waking send made one.
`just ffi bench-android` could not run on this host (`ANDROID_HOME` unset, no SDK or
device available), so there is no new ART measurement.

### Leaf bodies

A method's body, and a `Deref`'s on the way to a member, is a leaf when its MIR
([`leaf.rs`](../../nightly/extract/src/leaf.rs)) calls only bodies proven the same way and core's
intrinsics that only compute, drops nothing whose drop runs other code, has no loop, no
recursion, no assertion, and no static. So `demand.start()` and `group::Producer`'s
`start`, through its `Deref`, are leaves, as are 91 more of the stand-in's methods and
accessors: Dart makes 348 of its calls leaf calls, against 255.

Measured 2026-11-20 on **fedora**, through `quest gate`, against moq `1aa86d5e`: before is
rust2 `8798a5d7`, after is this change, each program alternating before and after for 5
rounds at a load average of 7 to 15; each cell is the median wall time in ns per call.

| case | before | after |
|---|---|---|
| Python `getter` | 64.5 | 26.7 |
| Python `shared:getter` | 1,790 | 119 |
| Python `own:getter` | 1,779 | 113 |
| Dart `getter` | 26.5 | 15.8 |

The four threads no longer hand the GIL to each other on every call, which was most of
their 1.8 us. Every other case of both languages moved within 4% either way, Python's
`field` included, whose code is the same.

### Bounded calls

[`Abi::call_class`](../../ffi/c/src/abi/class.rs) replaced the leaf rule and the two like it in
Kotlin and Node. Python keeps the GIL across a call whose body is proven `no_block` whatever it takes
or returns, as long as its glue runs no code of a crate's or binding's, and allocates only from the
system's allocator. Of the 6,029 synchronous calls Python's glue makes in moq `ad55afde`, 1,907
now keep it, against 374. Two more now look for a running event loop first, `Waiter`'s, which
take or return a `Waker`. Node makes 1,849 of its 5,225 calls without serving its JavaScript
thread, against 315, and Kotlin registers the same 191 `$fast` names.

Measured 2026-12-22 on **azure-arm** (Neoverse-V3, 64 cores), against moq `ad55afde`: before
is rust2 `df297176`, after is this change, both sides running this change's program. They alternated
before, after, after, before for 3 rounds at a load average of 9 to 11, so each cell is the
median of 6 runs and their range, in wall ns per call.

| case | before | after |
|---|---|---|
| u64 getter | 71 (70-73) | 74 (74-76) |
| on 4 threads, shared handle | 284 (283-310) | 298 (297-301) |
| record return, bounded | 170 (169-175) | 97 (97-98) |
| on 4 threads, shared handle | 5,249 (4,854-5,603) | 398 (391-401) |
| borrow return, bounded | 197 (195-202) | 114 (113-114) |
| on 4 threads, shared handle | 5,578 (4,898-5,886) | 457 (456-459) |
| handle return, bounded | 327 (324-331) | 246 (244-248) |
| on 4 threads, a handle each | 10,833 (10,273-11,079) | 6,544 (6,447-6,661) |
| object return, `track.info()` | 192 (192-196) | 112 (112-129) |
| `field` | 78 (76-79) | 79 (78-79) |
| handle call, which takes moq's lock | 154 (153-161) | 154 (154-154) |
| on 4 threads, shared handle | 4,951 (4,598-5,325) | 5,064 (4,775-5,315) |
| record return, `track.largest()`, which takes moq's lock | 202 (194-203) | 202 (201-212) |

The getter kept the GIL before too, and is 3 ns slower. The handle return frees the handle it
replaces, whose drop is not proven, so it still releases the GIL once a call, which is most of its
time on four threads.

### Python's direct glue

Python's extension called the C functions through `#[repr(C)]` copies of each value. It now reads
each argument into the Rust value, calls the facade's own function, and writes the result, through
shared entries that every function of the same types uses.

Measured 2026-12-22 on **azure-arm** (Neoverse-V3, CPython 3.14.10), against moq `ad55afde`: before
is rust2 `6dacc067`, after is this change. Both run this change's program. Instructions are of the whole
case under stock Callgrind 3.27.1 between the program's own hooks, as swole refuses aarch64. Wall
times alternated for 6 runs a side at a load average of 19 to 31: the median and range, in ns per
call. The counts are the steadier comparison.

| case | instructions before | after | change | wall before | wall after |
|---|---:|---:|---:|---|---|
| handle call | 16,446,301 | 16,415,433 | -0.2% | 155 (155-162) | 160 (158-161) |
| u64 getter | 8,644,935 | 8,144,750 | -5.8% | 75 (75-76) | 72 (72-73) |
| record return | 22,645,553 | 22,405,464 | -1.1% | 210 (202-215) | 201 (197-211) |
| record return, bounded | 14,624,633 | 13,624,638 | -6.8% | 98 (97-100) | 98 (98-99) |
| borrow return, bounded | 17,394,685 | 16,864,540 | -3.0% | 114 (114-115) | 113 (113-114) |
| handle return, bounded | 31,206,096 | 30,665,909 | -1.7% | 251 (248-252) | 239 (238-239) |
| object return | 17,755,219 | 17,205,275 | -3.1% | 130 (112-134) | 113 (112-131) |
| `field` | 9,208,674 | 9,018,794 | -2.1% | 79 (76-87) | 77 (76-78) |
| write | 45,100,615 | 37,299,060 | -17.3% | 611 (605-626) | 569 (566-588) |
| stamped write | 115,728,841 | 107,169,115 | -7.4% | 1,074 (1,048-1,099) | 1,034 (1,031-1,098) |
| ready read | 148,998,004 | 131,801,867 | -11.5% | 1,577 (1,540-1,618) | 1,486 (1,477-1,504) |
| woken read | 1,358,957,360 | 1,340,736,395 | -1.3% | 12,949 (12,889-12,994) | 12,637 (12,605-12,711) |
| reader loop | 1,128,381,797 | 1,110,717,520 | -1.6% | 11,034 (10,957-11,069) | 10,762 (10,737-10,788) |

| throughput, MB/s | instructions before | after | change | before | after |
|---|---:|---:|---:|---|---|
| 100 B | 3,072,328,871 | 2,728,178,958 | -11.2% | 62 (61-63) | 66 (66-66) |
| 1 KiB | 1,043,595,611 | 926,381,584 | -11.2% | 595 (585-603) | 634 (622-648) |
| 16 KiB | 70,951,913 | 64,013,898 | -9.8% | 7,810 (7,542-7,992) | 8,240 (7,981-8,509) |
| 64 KiB | 23,942,094 | 22,208,181 | -7.2% | 20,478 (19,127-22,123) | 22,230 (20,136-23,582) |
| 1 MiB | 44,864,880 | 44,334,871 | -1.2% | 35,100 (19,100-38,400) | 34,500 (25,500-36,500) |

The program's 1 MiB case lasts 8 ms and falls into a slow mode on either side, so its row is the
median and range of 5 processes, each the median of 55 repeats.

| what Python's build takes | before | after |
|---|---:|---:|
| `python/libmoq.so`, as built | 49,404,384 B | 45,797,792 B |
| the same, stripped | 40,181,208 B | 35,069,432 B |
| `api` fixture's extension, optimized | 8,068,328 B | 6,146,056 B |
| generated Rust it compiles | 19,265,923 B | 8,529,297 B |
| of which `src/python/` | 7,415,734 B | 8,527,714 B |
| glue crate's fat LTO release `rustc`, user time, once each | 352 s | 270 s |

`src/python/` is larger as text, since it holds the checks and moves the C functions made for it.
The C functions, now in `src/c.rs`, are no part of a Python build, which cut the glue crate's
type-check from 27.0 s to 11.0 s.

Conversions on the `api` fixture's optimized extension, in and out, alternating 5 runs a side, the
median and range in ns:

| conversion | before | after |
|---|---|---|
| `array.array` of 4 `i64` | 433 (431-435) | 198 (197-203) |
| of 1,000 | 770 (770-775) | 617 (616-622) |
| of 65,536 | 44,402 (44,024-44,539) | 43,558 (21,084-43,770) |
| 100 arrays of 8 `u32` in, one out | 8,233 (8,216-8,258) | 3,902 (3,875-3,923) |
| `Duration` | 251 (250-252) | 224 (223-227) |
| `Scalar` | 221 (220-221) | 188 (187-191) |
| `IPv4Address` | 664 (663-670) | 401 (396-404) |
| `IPv6Address` | 712 (708-718) | 572 (570-574) |
| two socket addresses | 509 (505-512) | 497 (491-500) |
| a record of `NonZero`s, out | 951 (948-952) | 756 (753-768) |

`Str`, `Scalar`, `NonZero` and `Duration` still make a plain value first and then the subclass's
copy of it: the stable ABI has no way to fill a subclass of a builtin in place.

Records stay Python classes with `__slots__`, whose slots the glue reads and writes at the offsets
their class gives, rather than native types. Medians of 9 runs in ns, for a record of 3 fields:

| CPython | made and freed, by name (before) | by offset (after) | native type | made in Python, slots | native, no keywords |
|---|---:|---:|---:|---:|---:|
| 3.11 | 50 | 26 | 22 | 92 | 54 |
| 3.12 | 55 | 30 | 22 | 103 | 59 |
| 3.13 | 53 | 28 | 22 | 97 | 56 |
| 3.14 | 56 | 29 | 25 | 75 | 71 |

Reading a field in Python costs the same, 8 to 10 ns. moq has 204 record classes, 167 of them an
enum's variants, which each need a base of the enum's too.

The maintainer settled both on 2026-12-22, over the 2026-12-14 plan for the direct glue: records stay
`__slots__` classes, as a native type saves about 4 ns a record on 3.14, and the four wrappers keep
their two allocations, so that one `cp311-abi3` wheel serves every CPython.

## Kotlin on ART

`just ffi bench-android` runs `export.kt` on HotSpot on the host and, shrunk by R8 with the
generated rules as an app is, on ART through `dalvikvm` on the Android device adb reaches,
over a library cargo-ndk builds for it. Pass a round count and optional moq checkout to
build for the attached device. Nightly runs `just ffi bench-android --prepare x86_64`
before booting either benchmark emulator, then `just ffi bench-android 3 --reuse` on
API 35 and `just ffi bench-android 1 --reuse` on API 28. Each four-core emulator gets
its own report in the run summary. Compare HotSpot and ART within each report because
the other languages run on arm64. ART has no `java.lang.management`, so its CPU time is the kernel's tick count
in `/proc/self/stat`, at HotSpot's own 10 ms resolution on Linux.

Measured 2026-11-20 on **fedora**, an AMD Ryzen 9 9950X, through `quest gate`, against moq
`1aa86d5e`, with this change, 3 rounds at a load of 6 to 8, on an Android 15 (API 35)
x86_64 emulator with 4 cores under KVM. OpenJDK 21.0.13 with Kotlin 2.4.21, R8 8.6 from
build-tools 35.0.0. Wall ns per call, the median; the CPU cells are coarse at this load's
tick:

| call | HotSpot | ART |
|---|---|---|
| handle call | 32 | 41 |
| u64 getter | 23 | 32 |
| field, a leaf | 23 | 25 |
| record return | 56 | 129 |
| object return | 97 | 230 |
| write, 100 B | 224 | 382 |
| ready read | 630 | 1,190 |
| woken read | 1,761 | 3,751 |
| `frame.payload`, 100 B | 64 | 143 |
| throughput, 16 KiB frames | 9,268 MB/s | 652 MB/s |

1. **A plain JNI call costs ART about 9 ns more than HotSpot.** The handle call and the
   getter run the same Kotlin and the same Rust on both.
2. **The spike marked leaves `@FastNative`, keeping ART's thread runnable across the call.**
   It included `_Native.track_Info_priority_get`, now excluded because a failed borrow
   calls Kotlin. The first call to `_Native` registers marked methods through
   `RegisterNatives` from the library's one exported `__contract`, since ART binds such a
   method by its name only from Android 12. The annotation blocks the collector for the
   call. A call that may wait on a lock, as `is_closed()` waits on
   moq's, or call back into Kotlin, could stall every thread's collection behind it.
3. **Throughput falls off from 16 KiB on ART alone**, near 650 MB/s against HotSpot's 6.7 to
   9.3 GB/s, while 100 B and 1 KiB frames stay within 3x. These rounds kept every case's
   frames on one track; a track per case ([below](#a-track-per-case)) raised both runtimes
   but HotSpot more, so the gap stands. [ART's throughput](#arts-throughput)
   finds why.

The spike, 5 rounds of each side alternating on one emulator at a load of 12 to 29, wall ns,
before (main) and after (`@FastNative` on leaves, registered):

| case | API 35 before | API 35 after | API 30 before | API 30 after |
|---|---|---|---|---|
| field, a leaf | 34.1 | 25.8 | 43.5 | 28.1 |
| handle call, no leaf | 40.3 | 43.6 | 80.3 | 80.8 |
| u64 getter, no leaf | 32.6 | 33.8 | 43.2 | 43.4 |

Marking the handle call and the getter too, by hand, on API 35 (3 rounds), cost 36.6 against
41.1 and 25.7 against 34.2: the same few ns, which a call the proof cannot bound may not
take. moq's export has 200 leaves, the api fixture's 17. Registration covers only those:
registering all of moq's 6,455 native methods would scan the class's methods once each, and
R8 strips the natives nothing calls, which `RegisterNatives` would then refuse, so the
generated rules keep each `@FastNative` method instead. `kotlin/rust2/std/FastNative.kt` declares
the annotation, which Android's SDK makes public only from API 34, for the JVM and older
SDKs. Compiled as a program class, R8 keeps it on the methods only by the rule naming it;
against android.jar's own class, R8 keeps it with no rule, so a build against SDK 34 or
later leaves the file out, and a build from source of two exports in an app compiles one
copy, since D8 refuses a class defined twice. Only leaves whose `eq` and `hash` walk no value of a caller's size are
marked.

`just ffi android` passes, with these rules, on API 24 (Android 7, which ignores the
annotation), 28, 30, and 35.

### A track per case

Before this change, `export.kt` never finished on API 28: within 15 s its resident memory
passed 1.7 GB under a 256 MB heap, and the emulator, with 2 GB and no swap, stopped
answering adb for the 10 minutes it was given. The binding leaked nothing: the cases that
make and free a million handles grew it by 3 MB in all, while each case writing a million
100 B frames grew it by 270 to 300 MB, the frames its one track cached. HotSpot held the
same, 2.1 GB at its peak, and API 35's emulator swapped it to zram. With each writing case
on a track of its own ([above](#binding-benchmark)), the API 28 run peaks near 380 MB and
finishes, and nightly runs it there with 2 GB, where a bench that outgrows the device
hangs and the step's 20 minutes fail it.

Measured 2026-11-20 on **desktop**, an Intel Core Ultra 7 270K Plus (24 cores), through
`quest gate`, against moq `1aa86d5e`, on an Android 15 (API 35) x86_64 emulator with 4
cores and 2.5 GB under KVM. Before is rust2 `cd40ee4d`, after is this change, 3 rounds
each at a load of 26 to 28 before and 20 to 21 after; throughput in wall MB/s, the
median:

| frame | HotSpot before | HotSpot after | ART before | ART after |
|---|---|---|---|---|
| 100 B | 159 | 161 | 52 | 74 |
| 1 KiB | 1,298 | 1,304 | 398 | 393 |
| 16 KiB | 2,553 | 7,705 | 906 | 1,368 |
| 64 KiB | 1,839 | 5,610 | 941 | 1,168 |
| 1 MiB | 2,805 | 4,017 | 744 | 935 |

The call rows moved within their rounds' spread; on ART, the 100 B write fell from 496
to 404 ns and the ready read from 1,324 to 1,162.

### ART's throughput

Profiled 2026-11-20 on **desktop**, an Intel Core Ultra 7 270K Plus, against moq `1aa86d5e`,
on an Android 15 (API 35) x86_64 emulator with 4 cores and 2 GB under KVM, beside another
agent's emulator at a load of 18 to 29, with `simpleperf` from NDK 30 as root. Each program
ran the throughput case alone in a fresh process, 6 passes of about 64 MiB, and each cell is
the median over 5 rounds of the median of its last 5 passes, every program alternating
within a round (MB/s, the slowest and fastest round in brackets):

| program | 16 KiB | 64 KiB | 1 MiB |
|---|---|---|---|
| C, `export.c`'s case through the same library | 1,973 (1,098 to 2,027) | 2,292 (2,205 to 2,304) | 2,131 (2,024 to 2,587) |
| Kotlin, each frame read but not its payload | 1,407 (1,351 to 1,431) | 1,467 (1,443 to 1,882) | 1,235 (1,170 to 1,344) |
| Kotlin, before | 878 (860 to 894) | 1,171 (1,071 to 1,230) | 1,006 (956 to 1,039) |
| Kotlin, after | 1,259 (1,249 to 1,328) | 1,403 (1,381 to 1,783) | 1,212 (1,149 to 1,225) |

1. **Fresh memory is most of the cost, in C too.** A track's default cache never evicts, so
   each frame's copy into moq, `Bytes::copy_from_slice` in `write_frame`, lands in pages
   the process never touched: 54% of C's samples and 62% of Kotlin's, after, are the page
   fault, 21 and 44% the kernel zeroing the page. A C loop copying 16 KiB on the same
   emulator moves 138 GB/s into a buffer it reuses and 61 GB/s into a fresh `malloc` freed
   after, so its bandwidth is no limit, and HotSpot's host faults far more cheaply.
2. **Before, reads past the lent budget copied into ART's large-object space.** At most
   64 MiB are lent to Kotlin at once, and a program making little garbage of its own fills
   that before ART collects the `Bytes` holding them, so later reads cross copied until it
   does. ART puts each array of 12 KiB or more in its own mapping: in 5 other rounds at
   16 KiB, a library always copying moved 509 MB/s, one always lending 1,374, and reading
   no payload 1,437, so about a third of before's reads copied.
3. **After, Rust asks ART to collect once 32 MiB are lent**, on a thread of its own, so the
   collection frees them before the budget runs out. It asks again only once frees bring
   them under 16 MiB, so bytes a program keeps reachable never make it collect over and
   over. HotSpot is never asked: it copies into its young generation cheaply, and
   collects everything at once when asked.

These rounds kept every case's frames on one track, as `export.kt` did before [a track per
case](#a-track-per-case). Measured again on 2026-11-21 over it, on the same host and moq,
on an API 35 emulator with 4 cores and 2.5 GB at a load of 17 to 29: one library, its
request to collect turned off for the before side by an environment variable, 5 rounds with
the sides alternating in fresh processes, MB/s, the median (the slowest and fastest round):

| program | 16 KiB | 64 KiB | 1 MiB |
|---|---|---|---|
| the throughput case alone, before | 861 (605 to 901) | 1,131 (1,040 to 1,151) | 1,039 (927 to 1,069) |
| the throughput case alone, after | 1,338 (1,059 to 1,356) | 1,465 (1,321 to 1,468) | 1,211 (1,178 to 1,228) |
| `export.kt`, before | 1,392 (1,196 to 1,402) | 1,086 (949 to 1,341) | 858 (718 to 936) |
| `export.kt`, after | 1,336 (1,289 to 1,378) | 1,375 (1,354 to 1,711) | 1,108 (1,067 to 1,284) |

A track per case left the budget's cost as it was: a program streaming past 64 MiB still
loses a third at 16 KiB without the request. `export.kt` moves each size's 64 MiB once a
round, so its 16 KiB pass starts with the budget empty and copies little either way, which
is why its 16 KiB row rose with a track per case alone; the larger sizes start with the
16 KiB pass's bytes still lent. Every call row moved within its rounds' spread.

## Swift's inlined calls

Measured 2026-11-16 on **nixos**, as above, through `quest gate`, against moq `ffcb7cd9`.
Before is rust2 `8ae7404b`, whose wrappers a consumer calls into the Swift module; after,
every generated body is `@inlinable`, so the bench program's loop calls the C export
itself. Each cell is the median of 3 rounds, before and after alternating at each
placement, at a load average of 2.3 to 6.2: a `.text` pad of 0, 16, 32, or 48 bytes,
linked ahead of the Swift objects, shifts all code through the 64-byte period the getter's
cost followed. Nanoseconds per call, CPU first, then wall; C's getter costs 3.4 and its
handle call 6.4.

| call | pad 0 | pad 16 | pad 32 | pad 48 |
|---|---|---|---|---|
| u64 getter, before | 4.84 / 4.87 | 4.46 / 4.48 | 4.38 / 4.40 | 4.71 / 4.73 |
| u64 getter, after | 3.39 / 3.40 | 3.39 / 3.42 | 3.38 / 3.39 | 3.33 / 3.34 |
| handle call, before | 10.08 / 10.12 | 10.11 / 10.16 | 9.95 / 10.02 | 9.97 / 10.02 |
| handle call, after | 9.87 / 9.92 | 9.85 / 9.91 | 9.90 / 9.95 | 9.79 / 9.84 |
| getter, 4 threads, a handle each, before | 9.84 / 10.49 | 8.75 / 9.99 | 8.21 / 9.11 | 9.32 / 10.09 |
| getter, 4 threads, a handle each, after | 7.24 / 7.88 | 6.99 / 7.71 | 6.71 / 7.19 | 6.92 / 7.93 |
| object, before | 26.52 / 26.61 | 26.55 / 26.68 | 25.68 / 25.77 | 25.91 / 25.99 |
| object, after | 27.62 / 27.74 | 30.22 / 30.34 | 27.72 / 27.84 | 26.68 / 26.78 |
| ready read, before | 458 / 460 | 461 / 463 | 452 / 454 | 449 / 451 |
| ready read, after | 443 / 445 | 445 / 447 | 436 / 438 | 440 / 442 |

1. **The getter costs C's at every placement.** Its loop calls `moq_group_Demand_sequence`
   directly, with no merged thunk between, so where the linker puts code no longer moves it.
2. **The handle call inlines too, but keeps its hold.** `TrackProducer` is a class, whose
   call holds its handle with a compare-and-swap and lets go with an add of its own, about
   3.4 ns over C's. Its body first inlined only once a failed check's error, a handle's
   free, and the release of a hold in the table moved out of line, and the handle's
   constants became computed properties, which another module folds instead of reading
   through an accessor.
3. **A call the optimizer declines to inline still goes through the thunk.** The program's
   `track.info()`, whose object it then drops, calls the module's copy before and after, so
   its cost still follows placement: 26.7 to 30.2 against 25.7 to 26.6. Most other rows
   fell a little: the record by up to 2 ns at three placements, a write by 1.5 to 6, a
   stamped write by 2.6 to 5.5, and the ready read, an `async` call, by 9 to 16.
   Throughput is bimodal on either side, about 2,200 or 8,600 MB/s for 16 KiB frames in a
   run, as the global executor's threads interleave.
4. **The cost is in the Swift module's build.** moq's module, 90,000 lines of Swift, takes
   81 to 89 s to build with `-O` against 66, its `.swiftmodule` 19.1 MB against 3.6, and its
   library 11.6 to 11.8 MB against 11.5; the bench program's own build is unchanged, 1.2 to
   2.1 s. The module has since grown, and bodies a direct call saves nothing on are no longer
   inlinable: [Systems binding allocations](#systems-binding-allocations-2026-12-22).

## Browser frame delivery (Linux arm64)

The [browser pipeline](dom/README.md) measures a separate untimed MoQ Lite
reader with WebTransport, WebCodecs and Canvas. Its standalone WASM reader
ships 45,476 Brotli bytes including glue, against 2,427 for translated Rust
and 807 for the hand-written reader using `@moq/net`'s QUIC decoder.
The Rust routes had overlapping latency and CPU ranges in Chromium and
Firefox. Keep compute in WASM and consider translated Rust for standalone
browser glue where cold start and size matter.

## Frame delivery

What a caller pays to hand moq a frame and read it back, by the API's shape rather than by
binding. Measured 2026-11-29 on **desktop**, an Intel Core Ultra 7 270K Plus (24 threads),
at rust2 `3289a18b`, moq `1aa86d5e6`, each program pinned to one core, 5 rounds alternating
at a load average of 8.5 to 9.7; median wall ns per 100 B frame, written and read, its
payload's first byte touched. Kotlin and Python ran in earlier rounds at a load of about 20,
so read their rows against each other only. Node runs the wasm32 stand-in, as
[TypeScript](#typescript) does, in 5 rounds of its own at a load of 11.8 to 12, each read
awaiting `readFrame` directly as the `throughput` case does.

| shape | Rust | C | Go | Kotlin | Python | Node |
|---|---|---|---|---|---|---|
| each frame written, then read: the `throughput` case | 199 | 285 | 643 | 680 | 1,170 | 1,083 |
| a group's 100 frames written, then read one at a time | 171 | 260 | 544 | 600 | 860 | 933 |
| the same through a batch call each way, a prototype | 107 | 115 | 298 | 365 | 390 | 751 |
| a batch read at the live edge, a frame per call | 208 | 296 |  |  |  |  |
| the group's frames packed into one frame, Rust only | 30 |  |  |  |  |  |

The batch prototype patches moq-net's `group::Producer` with
`write_batch(Vec<(Timestamp, Bytes)>)`, which takes the private `write_frames`' one lock per
32 frames, and `group::Consumer` with `read_batch(max) -> Vec<(Timestamp, Bytes)>`, a short
read: it waits for the first frame only, then takes what the prefetch and the group's log
hold without a lock or a waiter, so it never waits to fill a batch: a read of a frame
already written costs 9 ns more a call than `read_frame` in Rust and 11 in C. A read that
suspends wakes as `read_frame`'s does, which no row here times. The prototype drops each
frame's `arrived`, which a batch the bindings ship must carry. The export takes both calls
unchanged, and their tuples cross by value: a C caller passes the batch as an array of
views and frees what it reads in one call. The chosen batch API carries moq's `Frame`.
The current moq pin exposes `Frame::created`, so the binding already exports that type by value.

What limits each shape:

1. **moq-net's write.** Of Rust's 199 ns, `write_frame` alone costs 131: the group's lock,
   `commit`, waking readers, the track's `largest`, a clock read, and the payload's copy
   and allocation. A batch pays the lock and the track's settle once per 32 frames, for
   107 ns a frame written and read; packing the group into one frame, so moq handles one,
   leaves 30. This is every binding's floor, and no binding change moves it.
2. **A call per frame.** C pays 86 ns over Rust a frame on today's API: five crossings
   (the write, the read's start, the payload, its free, the frame's free), the read's future
   and the returned frame each boxed and freed, and a borrow of each handle. A batch call
   leaves C 8 ns over Rust.
3. **A value per frame in the language.** Batched, each managed binding still makes every
   frame's payload and `Timestamp` its own: Go copies each payload under 512 B and frees
   Rust's in a cgo call of its own, and pins each one it passes; Kotlin writes the batch
   through its byte codec and reads a `ByteArray` and a `Timestamp` a frame; Python makes a
   tuple, a `bytes`, and a `Timestamp` a frame. Node copies each 100 B payload
   into an `ArrayBuffer` of its own, which V8 gives its own backing store past 64 B
   ([Lending returned bytes](#lending-returned-bytes)): 28% of the batch's profile. Copying
   each payload of 65 B to 2 KiB into a module-wide 8 KiB slab instead, as Node's own
   `Buffer` pool does, cut Node's batch from 732 to 613 ns in the first rounds, which alternated the two, and a
   100 B copy alone from 218 to 55, in V8 only; one buffer a return is untimed.
4. **`Frame` was a handle at the measured pin.** Its private `arrived` kept it from being a
   record, and its `Bytes` kept it from being an opaque value. A `Vec<Frame>` would cross as
   a handle per frame and pay item 2's ownership cost in every language. The prototype's
   tuples crossed by value.

So no shape reaches 100x end to end: the best, a batch call, is 2.5x in C, 1.9 to 3x in the
managed languages, and 1.4x in Node, and what remains is item 1, then item 3. The browser
codec is no part of the gap: [`just ts bench`](../../nightly/ts/README.md#bench) on the same host
decoded a frame header in 22 to 30 ns through rust2-wasm in Node, Chromium, and Firefox,
amortized over the 50 to 60 headers one call decodes, within 3 ns of the hand-boundary wasm
build with its copies, and a call of one group header, `group/lite-07`, paid 76 to 172 ns
more than that build, the generated binding's own per-call cost. A call per arriving frame
header is untimed.

## Long-lived reader measurement

Measured 2026-11-13 on **nixos**, an AMD Ryzen 9 5900XT (16 cores, 32 threads), after a
loaded fedora run proved inconclusive. Baseline: rust2 `03782045`, moq `ffcb7cd9`, Swift
6.4.0, Go 1.27.3, Kotlin 2.4.21 and coroutines 1.10.2, Dart 3.13.0. The binaries and their
Nix runtime closures were copied from fedora; builds and measurements on nixos ran
through `quest gate` over SSH. No CPU affinity or scheduler settings were changed.

Five rounds, each program warming up once before printing, in microseconds per 100 B
frame (write plus read); CPU includes every process thread:

| language / executor | task per read, wall / CPU | reader loop, wall / CPU |
|---|---|---|
| Kotlin, runBlocking | 1.88 / 1.94 | 1.80 / 1.83 |
| Dart, isolate | 2.41 / 2.40 | 2.78 / 2.77 |
| Swift, global pool | 5.14 / 18.88 | 4.30 / 9.50 |
| Go | 5.54 / 7.70 | 3.41 / 4.26 |

Go's row uses five fresh rounds. Its task-per-read column uses a goroutine and
`runtime.Gosched()` before each write; only its reader-loop column uses the pending
notification in place of the racing permit. Its `loop` verifies all one million reads actually pended with a real
waker. The other managed rows use the original streaming protocol and include its
handoff; differences in scheduling mean these numbers are workload costs, not a precise
ranking of the bindings' wake primitives.

Swift's separate `drained` diagnostic measured **1.22 / 1.21 us**, while its
contemporaneous default-global loop measured 4.40 / 9.63 us. A separate instrumented
run recorded 1,010,000 initial pending polls and 1,010,000 polls pending with a real
waker: all one million reads plus 10,000 group receives. Instrumentation supplied no
timing results. The global-loop counted run had only about 40% of calls pend with a real
waker; instrumentation can affect that ratio. The drained loop's structural suspension
check needs no instrumentation. This diagnostic establishes that the binding honors
the preferred executor; it does not establish that Swift is faster than other languages.

`perf record -F 499 -g` on the original full Swift program attributed 55.5% of sampled
cycles to the dispatch-worker subtree, including 43.4% under its semaphore-wait path.
Kernel addresses were restricted, so kernel function names are unresolved. A separate
language-only control using the same permit stream, an NSLock-protected continuation
mailbox, and no Rust measured 3.78 / 8.87 us (median of five after warmup). This supports
the global executor and permit handoff as the dominant cost. The control's lock differs
from the binding's atomics, so it cannot give a precise subtraction of binding costs.

Go's profile showed scheduling, cgo transitions, and `selectgo`. An experiment replaced
its nil-`Done` select with a direct receive. On the original racing loop, five
alternating pairs suggested a 6% improvement (3.10 to 2.91 us wall). Repeating five
alternating pairs after forcing every read to pend instead measured **3.41 / 4.26 us
before and 3.84 / 4.93 us after**. The benefit did not survive the stricter workload,
so the experiment was dropped. The generated Go wait remains unchanged.

The investigation found no supported runtime change that removes Swift's native pool
cost while preserving the caller's scheduling. The default Swift loop remains above
Kotlin's and Dart's. Close the optimization investigation on that explicit limitation,
rather than promise equal absolute costs across different language schedulers. Future
measurements retain both the default workload and the isolated executor diagnostic;
no threshold is an acceptance gate and no runtime speedup is claimed.

The async-start design in [kixel-ai/rust2#741](https://github.com/kixel-ai/rust2/pull/741)
was still unmerged during these runs. It removes ready-call crossings; a pending call
still polls again to register its real waker. The harness preserves that design and
uses the stock public binding APIs.

## rust2-ffi

Measured 2026-11-13 at rust2 `534ef663`, moq `ffcb7cd9`, on an Intel Core Ultra 7 270K
Plus (24 threads), Linux, on a quiet host: the 1-minute load average, in parentheses
beside each number, ran 2 to 3, and each cell is the median of 3 rounds. CPU time leaves
out time the program waited preempted, so take the CPU tables first. Rust
1.101.0-nightly 2026-10-14 (the export's default `release` profile, no LTO), GCC 16.2.0,
CPython 3.14.10, OpenJDK 21.0.13 with Kotlin 2.4.21 and kotlinx-coroutines 1.10.2, Swift
6.4, Go 1.27.3, Dart 3.13.0.

Against main (`7008d1d3`) at the same load, measured in turn four times, a 100 B write
costs C 4 to 6 ns less, and Swift 6 and Dart 10 more in every pair: per-call cost, since
each copies a 100 B frame as often as main does. Kotlin and Go each moved within the 15 to
25 ns its own runs spread, so no row resolves the copy Kotlin lost at 100 B or 1 KiB.
Bytes Rust returned and a binding passes back cross with no copy, which `ffi/tests`
checks by address and by drop count.

Re-measured 2026-11-14 on **nixos** (AMD Ryzen 9 5900XT) at rust2 `79c46e70`, which adds
[#742](https://github.com/kixel-ai/rust2/pull/742)'s by-value `Timestamp`, against
`7008d1d3`, in turn four times at a load of 5 to 8: a 100 B write cost Swift 124 to 127 ns
of CPU against 149 to 176, and Dart 236 to 243 against 239 to 346 (241 to 247 in the three
pairs below load 7). So neither write costs more than it did before #744. A profile of
Swift's shows nothing of `Native.take` or its `Owner` outside the inlined call, and Dart's
100 B write adds two compares and two null checks a call, below what these runs resolve.

CPU time counts every thread of the process: the JVM's JIT and GC threads, Go's GC, and the
Swift global executor's workers. So Kotlin's CPU column runs above its wall column, and
Swift's woken read spends 14.1 us of CPU for 4.8 us of wall. Throughput from 16 KiB up is
bound by memory bandwidth: its cells moved up to 3x between runs even on this quiet host,
so read only the 100 B and 1 KiB rows as the bindings' cost.

### Calls (ns per call, CPU time; load average)

| call | Rust | C | C++ | moq-c | Kotlin | Python | Swift | Go | Dart |
|---|---|---|---|---|---|---|---|---|---|
| `track.is_closed()`, a handle call | 9.0 (3) | 18 (3) | 18 (3) |  | 60 (3) | 55 (3) | 26 (3) | 47 (3) | 45 (3) |
| `demand.sequence()`, a u64 getter | 0.4 (3) | 10 (3) | 10 (3) |  | 50 (3) | 49 (3) | 9.9 (3) | 38 (3) | 28 (3) |
| `track.largest()`, a record return | 18 (3) | 28 (3) | 29 (3) |  | 150 (3) | 99 (3) | 36 (3) | 69 (3) | 55 (3) |
| `track.info()`, an object return | 1.1 (3) | 31 (3) | 29 (3) |  | 190 (3) | 104 (3) | 38 (3) | 195 (3) | 239 (3) |
| `group.write_frame(at, frame)`, 100 B | 121 (3) | 143 (3) | 148 (3) |  | 240 (3) | 198 (3) | 179 (3) | 285 (3) | 214 (3) |
| the same, with a new `Timestamp` each | 122 (3) | 162 (3) | 170 (3) | 219 (3) | 390 (3) | 339 (3) | 208 (3) | 470 (3) | 455 (3) |
| a 100 B frame written and read, ready | 194 (3) | 301 (3) | 327 (3) |  | 650 (3) | 552 (3) | 471 (3) | 721 (3) | 739 (3) |
| the same, read after a wake | 308 (3) | 444 (3) | 450 (3) |  | 1,590 (3) | 6,917 (3) | 14,061 (3) | 4,765 (3) | 1,665 (3) |
| `frame.payload`, 100 B | 10 (3) | 20 (3) | 25 (3) |  | 70 (3) | 155 (3) | 85 (3) | 128 (3) | 68 (3) |

### Throughput (MB per CPU second, write plus ready read; load average)

| frame | Rust | C | C++ | Kotlin | Python | Swift | Go | Dart |
|---|---|---|---|---|---|---|---|---|
| 100 B | 563 (3) | 326 (3) | 297 (3) | 118 (3) | 138 (3) | 170 (3) | 114 (3) | 126 (3) |
| 1 KiB | 4,148 (3) | 2,823 (3) | 2,589 (3) | 1,341 (3) | 1,319 (3) | 1,218 (3) | 765 (3) | 1,104 (3) |
| 16 KiB | 11,331 (3) | 10,982 (3) | 11,715 (3) | 6,554 (3) | 8,784 (3) | 2,434 (3) | 1,648 (3) | 5,682 (3) |
| 64 KiB | 2,679 (3) | 8,637 (3) | 8,763 (3) | 2,185 (3) | 9,079 (3) | 2,522 (3) | 2,351 (3) | 6,767 (3) |
| 1 MiB | 3,742 (3) | 3,785 (3) | 6,300 (3) | 3,146 (3) | 3,586 (3) | 3,531 (3) | 4,357 (3) | 3,926 (3) |

### Calls (ns per call, wall time; load average)

| call | Rust | C | C++ | moq-c | Kotlin | Python | Swift | Go | Dart |
|---|---|---|---|---|---|---|---|---|---|
| `track.is_closed()`, a handle call | 9.0 (3) | 18 (3) | 18 (3) |  | 31 (3) | 55 (3) | 26 (3) | 46 (3) | 41 (3) |
| `demand.sequence()`, a u64 getter | 0.4 (3) | 10 (3) | 10 (3) |  | 24 (3) | 49 (3) | 9.9 (3) | 38 (3) | 28 (3) |
| `track.largest()`, a record return | 18 (3) | 28 (3) | 29 (3) |  | 74 (3) | 99 (3) | 36 (3) | 65 (3) | 54 (3) |
| `track.info()`, an object return | 1.1 (3) | 31 (3) | 29 (3) |  | 89 (3) | 104 (3) | 38 (3) | 181 (3) | 238 (3) |
| `group.write_frame(at, frame)`, 100 B | 122 (3) | 143 (3) | 148 (3) |  | 236 (3) | 198 (3) | 179 (3) | 280 (3) | 211 (3) |
| the same, with a new `Timestamp` each | 122 (3) | 162 (3) | 170 (3) | 219 (3) | 331 (3) | 339 (3) | 208 (3) | 445 (3) | 445 (3) |
| a 100 B frame written and read, ready | 194 (3) | 301 (3) | 327 (3) |  | 540 (3) | 552 (3) | 471 (3) | 694 (3) | 732 (3) |
| the same, read after a wake | 308 (3) | 444 (3) | 450 (3) |  | 1,574 (3) | 6,918 (3) | 4,757 (3) | 3,740 (3) | 1,652 (3) |
| `frame.payload`, 100 B | 10 (3) | 20 (3) | 25 (3) |  | 67 (3) | 155 (3) | 85 (3) | 115 (3) | 67 (3) |

### Throughput (MB/s, write plus ready read; load average)

| frame | Rust | C | C++ | Kotlin | Python | Swift | Go | Dart |
|---|---|---|---|---|---|---|---|---|
| 100 B | 563 (3) | 326 (3) | 297 (3) | 166 (3) | 138 (3) | 169 (3) | 121 (3) | 127 (3) |
| 1 KiB | 4,144 (3) | 2,823 (3) | 2,589 (3) | 1,404 (3) | 1,319 (3) | 1,218 (3) | 872 (3) | 1,130 (3) |
| 16 KiB | 11,330 (3) | 10,982 (3) | 11,715 (3) | 6,096 (3) | 8,784 (3) | 2,433 (3) | 2,196 (3) | 5,729 (3) |
| 64 KiB | 2,679 (3) | 8,637 (3) | 8,762 (3) | 6,651 (3) | 9,079 (3) | 2,522 (3) | 2,429 (3) | 6,971 (3) |
| 1 MiB | 3,742 (3) | 3,785 (3) | 6,298 (3) | 3,346 (3) | 3,586 (3) | 3,530 (3) | 4,847 (3) | 3,995 (3) |

### Build (median, from an emptied target)

Measured 2026-11-13 at rust2 `29e70775` plus this harness on the same host, 3 rounds, load
17 to 28, with no compiler cache. CPU time sums every process cargo ran; peak RSS is the
largest one's.

| step | wall s | CPU s | peak RSS | load average |
|---|---|---|---|---|
| rust2-ffi's export, a `cargo check` of moq under its driver | 36.6 | 231.1 | 873 MiB | 20 |
| moq's own `cargo check` of the same crates | 29.9 | 218.3 | 878 MiB | 24 |
| the generated crate's release build, Kotlin and Dart glue included | 417.2 | 843.7 | 3,168 MiB | 25 |
| moq's own release build of the same crates | 94.1 | 542.0 | 1,550 MiB | 27 |

The export adds about 13 CPU seconds over the check cargo runs anyway, and no peak memory.
The generated crate's build adds about 300 CPU seconds and 320 wall seconds over moq's own,
and doubles the peak: that build, not the export, is what a consumer pays on every export.
Nearly all of the gap is the glue crate's one rustc, and most of that is the fat LTO in one
codegen unit that moq-ffi's release profile asks for. moq's own build makes only rlibs, so
it never runs that step, while the generated crate's links optimize everything the export
reaches in one module. moq's UniFFI moq-ffi, built with that profile, took 877 CPU s and
2,259 MiB peak on 2026-11-13, beside 720 CPU s and 3,275 MiB for the generated crate a
revision later, on the same host and load (1 and 3 rounds).

### Size

| binding | files | raw | gzip | Rust glue, raw / gzip |
|---|---|---|---|---|
| C | 1 | 1,633 KiB | 242 KiB | 2,416 KiB / 134 KiB |
| C++ | 1 | 2,865 KiB | 320 KiB | none |
| Kotlin | 2 | 2,498 KiB | 361 KiB | 1,720 KiB / 79 KiB |
| Python | 1 | 1,454 KiB | 225 KiB | 3,762 KiB / 294 KiB |
| Swift | 3 | 2,147 KiB | 302 KiB | none |
| Go | 23 | 3,554 KiB | 435 KiB | none |
| Dart | 1 | 4,034 KiB | 376 KiB | 1,643 KiB / 62 KiB |
| TypeScript | 684 | 4,498 KiB | 1,000 KiB | 4,535 KiB / 259 KiB |

| native library | as built | stripped |
|---|---|---|
| `libmoq.a`, the C ABI that C, C++, Swift, and Go link | 193,455 KiB | 104,224 KiB |
| `libmoq.so`, with the Kotlin and Dart glue | 61,361 KiB | 46,029 KiB |
| `python/libmoq.so`, the CPython extension | 56,145 KiB | 42,166 KiB |
| `moq.wasm`, the wasm32 stand-in's module, with the web glue | 19,596 KiB | 17,632 KiB |

| web binding | raw | gzip | brotli |
|---|---|---|---|
| `moq.wasm`, stripped | 17,632 KiB | 4,657 KiB | 2,893 KiB |
| the TypeScript, 684 modules | 4,498 KiB | 1,000 KiB | 855 KiB |
| the npm package's JavaScript and declarations | 5,670 KiB | 1,454 KiB | 1,226 KiB |
| `export.ts` bundled by esbuild, minified | 23 KiB | 7 KiB | 7 KiB |

The stand-in measured here exported moq-net, kio, moq-pattern, hang, moq-mux, and
moq-tokio's session side, far more than moq-ffi's UniFFI interface, so its sizes do not
compare with the fork's 653 / 914 / 684 KiB below. "Rust glue" is the generated crate's
source each binding builds with: the C ABI's `src/lib.rs` and runtime, which every binding
but Python's links, and `src/jni`, `src/python`, and `src/dart`. The native libraries are
the export's default `release` build, which links all of moq's crates, and `node/moq.node`
is the shared library copied where Node's `load` looks; "stripped" is `strip --strip-all`
on a copy, and "gzip" each gzipped alone at level 6.

The web rows (measured 2026-11-19 on fedora at the same moq pin, with this table's other
rows from 2026-11-13) are the wasm32 stand-in's export, which leaves out moq-tokio, built
with moq's release profile: fat LTO at `opt-level = 3`. A module "stripped" has no custom
section, its names among them; each file is compressed alone, gzip at level 6 and brotli at
11, as a host serves it. The release builder makes the packaged module at `opt-level =
"s"` when the crate sets no level: 13,359 KiB as built, 10,981 KiB stripped, 3,250 KiB
gzipped, and 2,135 KiB brotli'd. A caller pays for what it imports: `export.ts`, the
TypeScript benchmark, names 13 of the 684 modules, and esbuild's bundle of it and the
binding is 23 KiB, against 4.5 MiB of TypeScript. The module, though,
loads whole: [Caller size](caller-size.md) cuts it to what one caller names.

### What a call spends

From the CPU tables of 2026-11-10, measured at rust2 `7383790d` at a load average of 22 to
29 and since replaced by the tables above, read against the code each call runs. In order of what it costs moq's
frame path:

1. **A call per frame timestamp.** `Timestamp` is `Copy` with private fields, so it
   crosses as its 16 bytes, and a stamped frame allocates and frees nothing in Rust. As a
   handle, at moq `1aa86d5e6` before its `Option<Timescale>` field crossed by value, it
   cost 21 ns in C, 27 in Swift, 140 in Python, 250 in Kotlin, 260 in Go, and 245 in Dart
   (stamped write minus write, in the tables above); as a value, see
   [Copy values](#copy-values): what remains is each language's call and, in Kotlin and
   Python, an object of its own.
2. **Ownership of a returned object.** An object return costs C 25 ns, but Go 263 and
   Dart 242, ten times C, and most of the difference is each runtime's per-object
   registration with its collector. Profiled 2026-11-14 on **nixos** with `perf`, for an
   object returned and closed: Go spends 39% of it in `runtime.AddCleanup` and the
   `Cleanup.Stop` its `Close` makes, a third in its three cgo crossings (the call, the
   value's drop, the handle's free), and a tenth in the collector's own threads. Dart's
   `Dart_NewFinalizableHandle`, its crossing, and the collector finalizing it cost 1,600
   instructions an object, three quarters of it: without them, a return and close took
   62 to 65 ns against 176 to 245. Since kixel-ai/rust2#828, a Go object and its handle
   are one allocation (70 fewer instructions) and a Dart close drops the value without
   an `_Arena` (136 fewer). Since kixel-ai/rust2#838, an object closed within 64 returns
   of its own skips the registration: each Go P and each Dart isolate holds its last 64
   returned objects in a nursery, registering only one pushed out unclosed, and a checked
   object's close drops and frees in one crossing. Measured 2026-11-15 on **nixos** at a
   load average of 4 to 24, 8 rounds alternating with main at `72880f48`, median wall ns:
   Go's object return fell from 254 to 174 and Dart's from 225 to 96, Go's ready read from
   833 to 728 and Dart's from 1,020 to 786, and Dart's woken read from 2,930 to 2,274.
   What Go has left is mostly its two cgo crossings, the call and the close, and the pool
   that finds its P's nursery. Since kixel-ai/rust2#880, each Kotlin thread holds one too, and
   a close no longer links and unlinks a phantom reference under a lock: Kotlin's object return
   fell from 124 to 118 ns median wall (from 112 to 94 at best) and from 56 to 38 on 4
   threads at once. Since kixel-ai/rust2#906, a checked close no call holds drops and frees in
   one JNI crossing, as Go's and Dart's do: measured 2026-11-20 on **fedora** at a load
   average of 11 to 30, 8 rounds alternating with main at `1fd44bdd`, Kotlin's object return
   fell from 93 to 77 ns wall at best, and from 132 to 83 median, as half of main's rounds
   ran at 169 to 199 and none of this one's past 92; and from 260 to 170 median CPU
   ([TypeScript](#the-nursery) has the web's). Since kixel-ai/rust2#942, the drop stores the
   handle closed as Rust commits it, so a close meeting it waits for the outcome without
   waiting on a `Drop`: Kotlin pays a JNI field write for it, and Go stores nothing after.
   Measured 2026-11-21 on **desktop** at a load average of 1 to 5, alternating with main at
   `ca5cf0b5`, median wall: Kotlin's object return rose from 91 to 94 ns (12 rounds), and
   Go's fell from 152 to 149 (8 rounds).
3. **A woken read.** C's 427 ns is Rust's 329 plus a future's crossings. Kotlin's 1.6 us and
   Dart's 1.8 us add their event loops; Go's 5.1 us and Swift's 5.7 us wall (16.6 us CPU)
   are a goroutine or `Task` and a cross-thread wake per read, and Python's 6.9 us is
   asyncio's, as BoltFFI's Python measured 10 us. This case starts a task per read; a
   reader looping on one task, which skips the start, is measured in
   [Long-lived reader measurement](#long-lived-reader-measurement).
4. **A future per read.** Since `<fn>_start` makes a future and polls it in one call, a
   ready read costs C 126 ns over the write where Rust costs 93: one crossing and one
   allocation, down from 176 with four allocations and three crossings. Measured 2026-11-13
   on an AMD Ryzen 9 9950X (32 threads) at a load average of 26, 12 rounds alternating with
   the commit before, so the tables above predate it. Over their writes, Swift pays 289,
   Go 414, Dart 522, Python 445, and Kotlin 590 (from 381, 556, 868, 659, and 615). Go's and
   Dart's include the returned frame's ownership, about 190 and 215 ns over C's object return;
   the rest is each language's own await.

   Profiled 2026-11-15 on **nixos** in user-space instructions a read adds to a write, a
   million reads alone in each language: C 1,360, Swift 2,248, Go 4,790, and Dart 5,776.
   Swift's await spent most of its share in `Task.isCancelled`'s lookup of the current
   task, the async frame's allocation, and `swift_task_switch`, the hop a `nonisolated`
   async function makes onto the global executor; since kixel-ai/rust2#839 a future is
   `nonisolated(nonsending)` and makes no hop (2,104), which on a caller's actor saves two
   jobs a read (9.9 us a ready read on the main actor, then 0.32). Dart's start made a call
   object and a completer before it knew it was ready; it now returns `Future.syncValue`
   (5,298), leaving Dart's own await, which schedules a microtask even for a complete
   future. Go's is the returned frame's ownership (`AddCleanup`, `Cleanup.Stop`, and a
   close's two crossings), and cgo's check and heap allocation of each out pointer, which
   [kixel-ai/rust2#837](https://github.com/kixel-ai/rust2/pull/837) took: what remains after both
   is one crossing. Off the main thread, glibc's malloc arena for the thread grows and
   trims with `mprotect`, which adds about 60 ns to a write and 20 to a read in C on a
   pthread (`MALLOC_ARENA_MAX=1` removes it). Swift's ready read runs in a task on such a
   thread and its write above on the main one, so its ready row carries it and C's does not.
5. **Kotlin's record codec.** A record return costs Kotlin 113 ns wall against C's 31,
   through the byte-array codec; Swift, which reads the C struct, costs 37.
6. **The handle borrow at the C ABI.** The u64 getter costs Rust 0.4 ns and C 10: the
   C ABI's borrow of each handle, a compare-and-swap in and a `fetch_sub` out of its
   state, is the whole call. Every handle argument pays it again.
7. **The binding's own call.** Over C's getter: Swift adds 8 ns (its hold count's two
   atomics, since dropped from all but its classes, as below), Kotlin 14 wall (JNI and its hold count), Dart 19 (an `_Arena` per call and
   its hold), Go 31 (cgo, `defer`, and its hold), and Python 37 (argument parsing and the
   GIL released and taken back, so Rust may call Python from another thread); Python's and
   Dart's hold counts are since dropped for a checked type, as below. BoltFFI's
   Python getter, which holds the GIL, measured 63 ns. A leaf keeps the GIL in Python and
   skips Dart's arena, and a Dart call holding only its receiver skips it too:
   [Leaf calls](#leaf-calls).

### Per-handle baseline

For [#730](https://github.com/kixel-ai/rust2/pull/730)'s one accounting: the u64 getter
is one borrowed handle and nothing else, so its row less Rust's 0.4 ns is what a handle
costs a call. Measured 2026-11-13 on desktop at a load average of 2.4 to 4.1, main at
`7b0958b3` against #730 before Go and Kotlin took their counts back, run alternately: 12
rounds of main and 6 of #730, median wall ns (CPU ns where it differs). #730 drops the hold
counts Python and Dart kept beside the runtime's for a checked type, so its call borrows
through the runtime's two atomics alone, and close drops the value through Rust.

| row | C | Python | Swift | Dart |
|---|---|---|---|---|
| handle call, main | 18 | 54 | 26 | 41 (45) |
| handle call, #730 | 18 | 53 | 26 | 42 (45) |
| u64 getter, main | 10 | 48 | 10 | 27 |
| u64 getter, #730 | 10 | 47 | 10 | 28 |
| object return, main | 29 | 99 | 37 | 238 |
| object return, #730 | 30 | 98 | 38 | 214 |
| stamped write, main | 159 | 337 | 205 | 433 |
| stamped write, #730 | 168 | 332 | 212 | 450 |

Go and Kotlin dropped theirs too at first, and gained 5 to 8 ns on the getter, but a
handle closed or moved out of was then freed only once the GC found its object
unreachable, which kept Go's cleanup and Kotlin's phantom reference registered: Go's
object return went from 183 to 691 ns and its stamped write from 429 to 1,061, Kotlin's
stamped write from 310 to 613. So each still counts its calls, freeing the handle once a
close or a move leaves no call holding it. Measured 2026-11-13 on nixos (AMD, 32 threads)
at a load average of 28 to 47, main at `e9cca797` against #730, 10 runs of each program
alternating, median wall ns:

| row | Kotlin | Go |
|---|---|---|
| handle call, main | 13 | 35 |
| handle call, #730 | 14 | 49 |
| u64 getter, main | 12 | 34 |
| u64 getter, #730 | 11 | 50 |
| object return, main | 156 | 261 |
| object return, #730 | 66 | 317 |
| stamped write, main | 457 | 745 |
| stamped write, #730 | 441 | 835 |

Kotlin's rows match main's within the noise: its object return's fastest runs took 57 and
60 ns. Go's checked call allocated its status then, since cgo moves to the heap a local
whose address it passes C; it now calls through a C function of its preamble that keeps
the status in a C local and returns it. Measured 2026-11-14 on fedora at a load average of
12 to 26, main at `11949356` against that change, 8 runs of each Go program alternating,
median wall ns (CPU ns where it differs): handle call 43 (45) to 35, u64 getter 44 (45) to
33, object return 325 (357) to 276 (312), and moq's packages went from 4,594 locals moved to
the heap to 80. Go's close calls Rust's `_drop`, a second crossing an object return and a
stamped write pay. Dart's checked calls first lost 4 ns to a status allocated per call,
now one cell per isolate, which the glue fills from the call's own once the call stopped
serving the isolate, for 1 ns more. Swift's getter costs C's since it dropped its hold count for
each noncopyable object (2026-11-11), and a `Copy` type is a value since [Copy values](#copy-values). A change to the accounting moves these rows;
measure them at the load beside them.

### Copy values

A `Copy` type with private fields whose every value fills its bytes crosses by value, as
`Timestamp` does, its `None` scale written as its niche's whole `u64`: a struct of its bytes
in C, C++, Swift, Go, and Dart, a class of a `Long` per word in Kotlin (a word value class
when it fits one), and a class of the runtime's `Value` holding its bytes in Python.
Measured 2026-11-13 at rust2 `7766768f`, moq `ffcb7cd9`, on an AMD Ryzen 9 9950X (32 threads),
Linux, at a load average of 13 to 15, the median of 3 rounds, in CPU time:

| | C | C++ | Swift | Go | Dart | Kotlin | Python |
|---|---|---|---|---|---|---|---|
| write | 163 | 165 | 173 | 260 | 251 | 280 | 224 |
| stamped write | 161 | 168 | 174 | 293 | 296 | 430 | 384 |
| stamped minus write | 0 | 3 | 1 | 33 | 45 | 150 (35 wall) | 160 |

C, C++, and Swift pay nothing for the timestamp; Go and Dart pay about their getter's call,
the `from_micros` itself. Kotlin's 35 ns wall was its call, and its CPU column adds the
collector's work on each `LongArray`. Since its value is a class of a `Long` per word, and a
`Result` of one returns its words through the thread's slots rather than encoded, the
stamped write costs Kotlin 30 ns of wall time over the write, against 270 on main's build:
measured 2026-11-14 at rust2 `2ec35316`, moq `ffcb7cd9`, on the same host, interleaved over 7
rounds at a load average of 6 to 17, the medians of each round's difference. Its CPU time,
which counts the JIT's and collector's threads, ranged from 30 to 300 ns at that load.
The thread allocates 32 B a stamped frame over the write, the `Timestamp` itself, which
`write_frame` keeps from the JIT's escape analysis, against 112 on main's. Python's is a call and a new object. The handle's cost
in the tables above came from another load, so Python's was also measured against main's
build on the same host, interleaved over 5 rounds at a load of 10 to 12: stamped minus write
fell from 205 ns to 166, and the stamped write from 441 to 391.

At moq `1aa86d5e6`, `Timestamp` gained an `Option<Timescale>` and crossed as a handle until
the exporter counted a `None` as the niche it writes. Measured 2026-11-19 on **fedora**, the
same CPU, at a load average of 17 to 24, the median of 3 rounds of `just ffi bench` each, in
CPU time, stamped minus write:

| | C | C++ | Swift | Go | Dart | Kotlin | Python | TS (Node) |
|---|---|---|---|---|---|---|---|---|
| handle, main at `2f63f110` | 40 | 30 | 56 | 149 | 111 | 210 | 218 | 283 |
| value | 20 | 10 | 7 | 58 | 36 | 220 | 138 | 138 |

Rust's own `from_micros` takes 8 to 9 ns of each, against none at `ffcb7cd9`. Kotlin's CPU
time, which counts its JIT and collector, moved within its noise.

### Against the targets

Where the cases match, on wall time: Kotlin's getter costs 24 ns against BoltFFI's 5.8,
its record return 74 against 61, its write 114 ns over Rust against BoltFFI's 56, and 100 B
throughput 166 MB/s against 105. Python's getter costs 49 ns against 63, its record return
99 against 1,120, and 100 B throughput 138 MB/s against 12.1. So Python meets BoltFFI's
and Kotlin's calls trail it by 1.2 to 4 times, behind JNI's per-call cost and the hold count.

## TypeScript

The web binding runs over its own export of the stand-in, `.work/moq-ffi-web`: the same
crates less moq-tokio, which pulls in rustls-native-certs, with no wasm32-wasip1 platform
module.
Nothing builds for wasm32-unknown-unknown, where getrandom 0.4 has no backend without a
config flag. `export.ts` imports the generated modules as a caller would, and disposes each
handle and payload it gets. A browser gives no process CPU clock, so its columns are wall
time only.

Measured 2026-11-16 on **fedora**, an AMD Ryzen 9 9950X (16 cores, 32 threads), at rust2
`ecfb751c` plus this harness, moq `ffcb7cd9`, 3 rounds at a load average of 31 to 51. Node
24.22.2, Chromium 157.0.8103.38, Firefox 159.0.1, Rust 1.98.1 for the module (moq's release
profile), Dart 3.13.0. C and Dart are from the same run, for scale; wall ns per call.

| call | C | Dart | Node | Chromium | Firefox |
|---|---|---|---|---|---|
| `track.is_closed()`, a handle call | 19 | 70 | 64 | 52 | 148 |
| `demand.sequence()`, a u64 getter | 9.1 | 46 | 69 | 54 | 126 |
| `track.largest()`, a record return | 32 | 87 | 106 | 89 | 204 |
| `track.info()`, an object return | 33 | 272 | 355 | 272 | 1,104 |
| `group.write_frame(at, frame)`, 100 B | 193 | 349 | 415 | 639 | 827 |
| the same, with a new `Timestamp` each | 196 | 474 | 575 | 650 | 1,108 |
| a 100 B frame written and read, ready | 369 | 1,057 | 1,344 | 1,041 | 2,878 |
| the same, read after a wake | 518 | 1,966 | 2,487 | 2,936 | 4,491 |
| one reader and writer, with their handoff |  | 2,434 | 2,269 | 3,686 | 5,146 |
| `frame.payload`, 100 B | 29 | 81 | 385 | 299 | 1,157 |

| frame, MB/s | C | Dart | Node | Chromium | Firefox |
|---|---|---|---|---|---|
| 100 B | 271 | 95 | 60 | 58 | 21 |
| 1 KiB | 2,061 | 1,044 | 605 | 591 | 255 |
| 16 KiB | 12,814 | 6,423 | 6,541 | 6,469 | 2,513 |
| 64 KiB | 10,312 | 6,871 | 12,228 | 11,070 | 7,218 |
| 1 MiB | 8,912 | 8,164 | 16,127 | 16,986 | 12,071 |

An object return paid the handle's `FinalizationRegistry` entry, as Go's and Dart's paid
their collectors', until [the nursery](#the-nursery). Firefox runs every row at about 2 to
3 times Node's.

### The nursery

Since kixel-ai/rust2#880, the last 64 objects and lent bytes the module returned wait in a
nursery, where disposing one frees it without a `FinalizationRegistry` entry, and only one
pushed out undisposed registers, as Go's, Dart's, and Kotlin's objects do. Measured
2026-11-19 on **fedora**, 5 rounds alternating with main at `52070b3d`, at a load average of
16 to 36; median wall ns, main then this, beside Kotlin's 8 rounds at a load of 17 to 25.
Kotlin lends only from 1 KiB, so its 100 B payload is a copy either way:

| call | Kotlin | Node | Chromium | Firefox |
|---|---|---|---|---|
| `track.info()`, an object return | 124 / 118 | 357 / 181 | 255 / 177 | 908 / 239 |
| `frame.payload`, 100 B | 67 / 66 | 415 / 212 | 244 / 209 | 1,008 / 227 |
| a 100 B frame written and read, ready | 676 / 625 | 1,258 / 998 | 1,099 / 1,129 | 2,595 / 1,534 |
| the same, read after a wake | 1,867 / 1,803 | 2,246 / 1,932 | 2,493 / 2,714 | 4,162 / 3,056 |

100 B throughput rose from 57 to 78 MB/s on Node and from 27 to 56 on Firefox. Chromium's
other rows moved both ways by up to a quarter between rounds at this load, so read only its
object and payload rows. A lent payload now costs 205 to 255 ns at every length on all three
engines (see below).

An object dropped undisposed in a nursery no later return pushes it out of waits for the
nursery's flush: a sentinel in a registry of its own, which a collection finds and then
registers all the nursery holds, as a ring the GC drops does in Kotlin. In the api fixture's
tests, a forced full collection at a time, such an object was freed by the second, on Node
and the JVM alike, in every run, against the first on main; one pushed out by later returns
was freed by the first, as before.

### The export's build cost

The web export [refuses what its host lacks](../../ffi/README.md#typescript-web) by
walking MIR, so it builds every crate with `-Zalways-encode-mir`, takes std's from the
dev shell's MIR sysroot, and checks the glue crate a second time to walk it. Measured
2026-11-17 on the same host, the stand-in's export from an emptied target through
the original `measure.py`, at rust2 `3b2e79f0` (signatures alone) and `0dc269dc` (with
the refusal), 3 rounds each, alternating, at a load average of 24 to 31; medians:

| export | wall s | CPU s | peak RSS |
|---|---|---|---|
| signatures alone | 27.1 | 76.4 | 856 MiB |
| with the refusal | 45.7 | 87.8 | 1,773 MiB |

The refusal adds about 11 CPU seconds, and its walk of the stand-in's 299,455 reachable
instances takes 6.5 s of them. Wall time ranged 24 to 60 s and 39 to 69 s between rounds
at this load, so its gap is rough; the walk's check runs after moq's crates, with nothing
beside it. Peak memory doubles, steady across rounds.

A native export reads MIR only for its [leaf bodies](#leaf-bodies), which every crate
encodes for it with `-Zalways-encode-mir`, as `cargo check` encodes none. Measured
2026-11-20 on **fedora** the same way, the stand-in's native export from an emptied target
before (rust2 `8798a5d7`) and after this change, 10 rounds each, alternating, at a load
average of 9 to 19; medians:

| export | wall s | CPU s | peak RSS |
|---|---|---|---|
| before | 23.0 | 101.8 | 896 MiB |
| after | 25.1 | 110.7 | 937 MiB |

So leaves cost the export about 9 CPU seconds, 9%, and 5% of its peak memory, and the
crates' metadata grows from 135 to 228 MB. The flag alone, measured apart at rust2
`8798a5d7` in 7 rounds at a load of 12 to 25, added 8 CPU seconds and 44 MiB, so nearly
all of it is the flag's: the proof walks only the bodies of methods whose signature a leaf
could have. CPU time ranged 95 to 117 s and 104 to 134 s between rounds, so its gap is
rough. Recording each crate's leaves in the driver as it compiles the crate would cost
less, but needs a store of facts keyed by each crate's build beside cargo's own, which
9 seconds does not repay.

The export checks the release profile, which libraries ship, so its leaves are proven
against the bodies a release build runs ([leaf profiles](../../ffi/README.md#targets)).
Measured 2026-11-21 on **fedora** the same way, before (rust2 `e8dcd892`, a dev check) and
after, 3 rounds each, alternating, at a load average of 9 to 11; medians:

| export | wall s | CPU s | peak RSS |
|---|---|---|---|
| dev check | 28.6 | 107.3 | 936 MiB |
| release check | 28.3 | 105.9 | 934 MiB |

Its own MIR optimizations, inlining most, would have cost 17 CPU seconds and 160 MiB more
in one round apiece, for no leaf more, so the check optimizes MIR as a dev build does,
which keeps what each body does. The stand-in's API is the same under both profiles, and
two more of its methods are leaves, `hang::Extra`'s `len` and `is_empty`, whose
`indexmap` makes a `debug_assert_eq!` a release build compiles out.

### The export's own passes

The driver labels its own passes for rustc's `-Zself-profile`: `rust2_ffi_collect`, the
facade's whole API collection; `rust2_ffi_leaves`, each [leaf proof](#leaf-bodies) inside
it, with the MIR it decodes; and `rust2_ffi_web_walk`, the web target's walk of the glue.
`just ffi self-profile` exports the api fixture and the stand-in, native and web, each from
an emptied target without a compiler cache, and [`self_profile.py`](self_profile.py)
prints each pass's elapsed time beside the crate that ran it and the export's CPU time.
measureme sums each activity's inclusive time, and a proof re-enters `rust2_ffi_leaves` for
each call it follows, so the leaves' calls and seconds count nested proofs again: an upper
bound. Measured
2026-12-13 on **azure-x64** (64 CPUs), at rust2 `6ca864e0`, one round at a load average
of 20 to 41, with the profiler's own overhead in every number:

| export | wall s | CPU s | pass | calls | pass s | of its crate | of export CPU |
|---|---|---|---|---|---|---|---|
| api | 9.8 | 31.1 | collect | 1 | 0.205 | 14.4% | 0.7% |
| | | | leaves | 1,204 | 0.023 | 1.6% | 0.1% |
| stand-in | 46.7 | 184.2 | collect | 1 | 3.422 | 75.2% | 1.9% |
| | | | leaves | 12,675 | 0.074 | 1.6% | 0.04% |
| stand-in, web | 71.7 | 129.3 | collect | 1 | 2.090 | 69.7% | 1.6% |
| | | | leaves | 6,268 | 0.049 | 1.6% | 0.04% |
| | | | web walk | 1 | 17.939 | 58.2% | 13.9% |

So the leaf proofs take under a tenth of a second: a cache of their results would save
nothing measurable, and the 9 CPU seconds leaves cost ([above](#the-exports-build-cost))
are `-Zalways-encode-mir`'s, which every crate pays when it compiles, before any proof
reads it. The web walk is the export's one large pass, 18 s run alone after every crate is
checked, a quarter of the web export's wall time.

#### Web walk

On **mini** (macOS arm64, 2026-12-14, moq `ad55afde`), the pinned stand-in's
`just ffi self-profile` walk took 35.79 s of 80.9 s before and 7.54 s of 37.2 s after.
Those single cold runs saw very different contention. In the first, temporary activities
around symbol discovery, C links and reporting measured 0.32, 0.67 and 0.04 s.
Rustc's `items_of_instance` took 32.88 s, including 10.48 s in `check_mono_item`.
Decoding external optimized MIR took just 1.31 s across the glue crate.

The generated crate's check now skips backend optimization. Rustc still computes
403,348 base ABIs and checks all 386,742 instances. It skips 386,769 queries to add
optimization attributes to ABIs, and pointer layout no longer needs `Unpin` and
`UnsafeUnpin` proofs (42,900 and 41,722 queries to zero). The export already sets
MIR optimization and inlining separately. A build of the bindings keeps its own profile.

For a warm comparison, save each recipe's release binary, alternate them five times
on the recipe's `moq-web` command with the same target directory, deleting only
`out` between exports. Summarize each new glue profile separately. Median seconds
(range), including profiling overhead:

| measure | before | after |
|---|---:|---:|
| walk | 17.66 (14.80–63.32) | 11.15 (9.26–72.59) |
| of which mono checks | 4.84 (4.09–19.50) | 2.32 (1.94–15.96) |
| export wall | 48.70 (25.25–101.71) | 40.73 (28.09–160.76) |
| export CPU | 24.20 (20.40–25.20) | 21.22 (20.58–24.61) |

The walk took 36% of the original median export wall time and was faster in four
pairs. The ranges overlap, so the size of the speedup is uncertain, particularly
end to end where Cargo also waited on package cache locks. All ten exports succeeded
and matched the original output tree byte for byte, including IR and bindings.
The `lacks` fixture's `undefined` and `recursion` diagnostics also matched.

### The export's cache

The export wraps only the workspace's own crates, so a compiler cache in cargo's
`RUSTC_WRAPPER` serves the rest ([how](../../ffi/README.md)). mbx caches a compilation
only when it models every flag on its command line, which from 1.31 includes the export's
`-Zalways-encode-mir`, `-Zmir-opt-level=1`, and the web target's `-Zinline-mir=no`
([jdx/mr-boxington#1003](https://github.com/jdx/mr-boxington/issues/1003)), and only when
it can name every path it reads by a root it maps, such as the workspace, the target, a
package's own directory, cargo's registry, or a `/nix/store` path
([jdx/mr-boxington#1028](https://github.com/jdx/mr-boxington/pull/1028), from 1.32), where the
dev shell's MIR sysroot and the toolchain's std sources live.

`bench-run`'s Build table times each export cold, uncached, and warm, through mbx from a
store one export filled. Measured 2026-11-25 on **desktop** at rust2 `79b9ee89` with mbx
1.31.0 and a release rust2-ffi, each export from an emptied target into a fresh mbx store of
its own with no remote, then again from an emptied target, at a load average of 11 to 54;
the warm cells are medians of 4 or 5 rounds, the cold of 1 or 2, and the last column is the
warm run's `mbx explain --last`:

| export | cold wall s | cold CPU s | warm wall s | warm CPU s | warm, mbx |
|---|---|---|---|---|---|
| native | 27.6 | 114.8 | 8.1 | 12.5 | 332 hits; the facade under the wrapper |
| native, the stand-in a member of moq's workspace | 28.2 | 122.5 | 21.4 | 31.3 | 315 hits; the facade and 16 units of its siblings under the wrapper |

The web exports, which mbx 1.31 served only in part (76 of 180 crates over the MIR sysroot,
every crate but std's 13 under `-Zbuild-std`, `/nix/store` paths being unkeyed), measured
again 2026-12-10 on **fedora**, a shared host, at rust2 `03f8cf16bc` with mbx 2.0.0 and a
release rust2-ffi, each from an emptied target into a fresh store of its own, 3 rounds,
medians. The warm run is `just ffi bench-run`'s. The filling one is not: it is the run through
mbx that fills the store, which `bench-run` leaves untimed, so it carries the cost of
storing each crate, where `bench-run`'s uncached cold run, mbx's shim off, does not.
The load average, the mean of the 1-minute values before and after each run, was 33 to 45
over the filling runs and 27 to 48 over the warm ones, so the wall times carry it. The last
column is each warm cargo's own `mbx[cache]` line, the facade's check and then the walk's:

| export | filling wall s | filling CPU s | warm wall s | warm CPU s | warm peak RSS | warm, mbx |
|---|---|---|---|---|---|---|
| web, std from the dev shell's MIR sysroot | 62.8 | 114.7 | 43.0 | 33.6 | 2.3 GiB | 174 hits, 1 bypassed; the walk's 4 hits, 2 bypassed |
| web, `-Zbuild-std` in the export's own target directory (since replaced by the user cache's sysroot) | 76.5 | 135.4 | 28.9 | 25.9 | 2.3 GiB | 205 hits, 1 bypassed; the walk's 4 hits, 2 bypassed |

- **Native**: every crate but the facade is served, and the warm export costs a tenth of
  the cold one's CPU.
- **Web**: mbx serves every dependency crate, std's included under `-Zbuild-std`; the
  facade and the walk's glue still run, and the walk's 4 hits are mbx's too.
  An export without `RUST2_SYSROOT` now checks std once into the user cache's MIR sysroot
  rather than with `-Zbuild-std` in each target directory, so the first row stands for both;
  `bench-run` requires the dev shell's, which the Rust reporter names.
- **The walk**, the glue crate's second check, compiles the glue's build script and library
  under the wrapper, which analyzes the library and so cannot be served; cargo also
  requests 4 more compilations in the facade's target directory, which mbx serves.
- **Inside a larger workspace**, as moq's own `moq-ffi` is, the facade's siblings are
  workspace members, which mbx leaves to the wrapper: they cost the warm export 13 s wall
  and 19 CPU seconds more than the stand-in's 8 and 12, two and a half times its CPU.
  Exporting moq's own `moq-ffi`, a `staticlib` and `cdylib` only, fails ("cargo compiled no
  library of package moq-ffi"), so the stand-in stood in as a member, `rs/moq-standin`.
  Since the wrapper hands each crate it does not analyze back to `RUSTC_WRAPPER`, mbx serves
  the siblings too: measured 2026-11-25 on **desktop** at a load average of 4 to 6, the
  member's warm export took 7.2 s wall and 11.5 CPU seconds, against the stand-in's 6.6 and
  10.6 outside the workspace, both 332 hits (medians of 2 rounds, 1 cold each, 25 and 24 s).
  `mbx explain --last` still counts 17 workspace-wrapper bypasses: each sibling's call to the
  wrapper, before the hit the wrapper's own call makes.

A cache serves a path dependency outside the workspace only at the path it was filled at:
cargo hashes such a package's absolute path into its `-C metadata`, so the same moq at
another path is another crate. The same native export from a copy of moq and the stand-in
elsewhere, into the same store, left moq's 17 units unconsulted, 33 and 45 CPU seconds in
two runs against 12. Spelled through a symlink whose target moved between the runs, it
was served whole, 332 hits in 11.7 CPU seconds. So `just ffi standin` names its checkout as
spelled rather than resolved: CI's `ffi/target` is a link into a store mbx names afresh in
every run, `/home/runner/work/_temp/mbx-github-objects-store-<random>/`, which until then
put moq's crates at a new path in every merge group.

The queue showed it. Over the 23 merge groups from 2026-11-24 on mbx 1.29.2, which modeled
none of the export's flags, the `ffi` module's check and test step took 16.1 to 29.2
minutes, median 20.8, on GitHub's 4-core runners; over the 3 groups on 1.31, 22.8, 22.4, and
16.5, the first reading a bundle 1.29.2 stored. In both, the stand-in's export checked
moq-net for about 12.5 s, compiling it, and took 51 and 49 s, its glue's debug build for
`moq-c` 103 and 97 s.

The fix ([#1050](https://github.com/kixel-ai/rust2/pull/1050): the recipes run the exporter
through a cargo runner that unsets `$CARGO`, so its `cargo check` is mbx's shim) reached the
queue with 6 groups from 2026-11-26 20:49 UTC. Each group's job restores the bundle main's
last push saved, and the first, which restored one saved before the fix, filled it:

| group | merge commit | bundle from main at | stand-in's export | moq-net to moq-congestion | check and test, min |
|---|---|---|---|---|---|
| [45893767294](https://github.com/kixel-ai/rust2/actions/runs/45893767294) | `7f7b80fc2` (#1050) | `173361f35` | 332 not looked up, 53.1 s | 6.8 s | 20.7 |
| [45927940364](https://github.com/kixel-ai/rust2/actions/runs/45927940364) | `43a991ee6` (#1055) | `7f7b80fc2` | 326 hits, 6 misses, 12.5 s | 0.0 s | 18.4 |
| [45942410887](https://github.com/kixel-ai/rust2/actions/runs/45942410887) | `f9d29c9c1` (#1059) | `43a991ee6` | 326 hits, 6 misses, 15.7 s | 0.3 s | 24.6 |
| [45997406986](https://github.com/kixel-ai/rust2/actions/runs/45997406986) | `c4d5fe4f5` | `f9d29c9c1` | 326 hits, 6 misses, 19.9 s | 0.0 s | 25.5 |
| [46020911898](https://github.com/kixel-ai/rust2/actions/runs/46020911898) | `d114c3998` | `c4d5fe4f5` | 326 hits, 6 misses, 17.5 s | 0.0 s | 26.1 |
| [46029400664](https://github.com/kixel-ai/rust2/actions/runs/46029400664) | `4d94df704` (#1068) | `d114c3998` | 326 hits, 6 misses, 12.6 s | 0.0 s | 19.3 |

The stand-in's export prints its own `mbx[cache]` line, with 326 hits, 6 misses, and 1
bypass in every group after the first: its crates come from main's bundle. The export's
`Finished` line fell from 51 s to 12.5 to 19.9, and moq-net's check, `Checking` to
moq-congestion's, from the 12.5 s it compiled for to nothing: every crate prints at once.
The check and test step did not follow. Over the 5 warm groups it took 18.4 to 26.1 minutes,
median 24.6, against the 16.1 to 29.2, median 20.8, of the 23 groups on mbx 1.29.2: the
export's saving of about 40 s is below its spread. The step is mostly its tests: the
`cargo nextest` run of the 3 groups that logged one took 535 to 860 s, and the test build
before it from 4 s to 2.5 minutes by how much of it the bundle served.

Only the last group holds [#1068](https://github.com/kixel-ai/rust2/pull/1068), which sends
the tests' own exports to mbx too. The job's final `mbx[cache]` line counted 1018 hits and
308 not looked up, against 908 to 915 hits and 6 to 13 not looked up in groups 2 to 5, and
its tests ran in 535 s, the shortest of the 3; one group is not a trend.

Measured 2026-11-22 on **desktop**, the stand-in's native export by a dev build of
rust2-ffi, as the merge queue's `cargo run` runs it, from an emptied target through mbx, at
a load average of about 19; the after rounds follow one that stored the host units:

| export | rounds | wall s | CPU s | mbx |
|---|---|---|---|---|
| before (`4cdfa151`) | 4 | 126 to 137 | 201 to 221 | none looked up |
| after | 3 | 118 to 139 | 170 to 198 | 107 hits, 226 bypassed |
| after, flags modeled | 2 | 132 to 142 | 125 to 136 | 332 hits, 1 bypassed |
| after, flags modeled, release rust2-ffi | 2 | 19 to 32 | 23 to 27 | 332 hits, 1 bypassed |

The last two rounds of each stand in for an mbx that models the flags, with only the
modeled `-Coverflow-checks=on` added: every crate but the facade is then served. That
leaves the facade's own check, which a dev build of rust2-ffi takes about two minutes on
one thread to analyze and generate, and a release build under 20 seconds.

After [collection moved to rust2-extract](https://github.com/kixel-ai/rust2/pull/1369),
we measured just the generators' dev `opt-level` on **fedora** (32 logical CPUs, load
2 to 62) on 2026-12-11, at [61a6a76556](https://github.com/kixel-ai/rust2/commit/61a6a76556fd6aade73d12089f0676c82df87048)
with mbx 2.0.1. The driver, extraction, IR and integration tests stayed at 3 throughout.
[`rust2-ffi-tests` now defaults to 0](https://github.com/kixel-ai/rust2/pull/1615).
Each cell gives **CPU seconds / wall seconds**, median (range) of five alternating trials.
Use CPU to compare levels on this shared host.

| rust2-ffi | stand-in export | exporter rebuild | cold phase | warm rebuild + phase |
|---|---|---|---|---|
| 3 | 5.9 (5.8–8.6) / 4.1 (4.0–11.1) | 75.3 (59.6–90.3) / 28.0 (18.3–30.3) | 1262.3 (1187.9–1489.6) / 117.7 (91.7–159.0) | 377.4 (261.0–1238.2) / 116.6 (84.2–122.5) |
| 1 | 8.2 (7.9–9.0) / 5.4 (5.1–6.0) | 42.0 (39.0–52.8) / 17.7 (13.8–22.4) | 1355.1 (1211.5–1532.6) / 176.4 (100.2–384.8) | 256.2 (242.5–333.6) / 90.1 (82.3–168.2) |
| 0 | 9.5 (9.4–10.4) / 6.4 (6.2–7.0) | 11.7 (9.8–51.3) / 11.3 (8.6–15.2) | 1297.8 (1203.6–1473.8) / 123.7 (89.8–301.9) | 249.2 (179.7–275.6) / 99.9 (72.1–146.7) |

Run [opt-level.sh](opt-level.sh) from the root in a dedicated Linux checkout with GNU time,
e.g. `nix develop --command quest gate bench/ffi/opt-level.sh 3 cold`. Alternate 3, 1 and 0
for each mode. Fill mbx once per level before measuring. The script logs each step to
`.tmp/opt-level.tsv` and each output hash to `.tmp/opt-level/`. The table predates the
generator split. The script varies only `rust2-ffi`'s optimization level, so today's runs
leave the separate C, C++, Go, Kotlin, Python and Swift crates at their dev defaults.

- `cold` clears the stable debug build and FFI test scratch, `nightly/target`, and `ffi/target`, retaining the shared mbx store, then runs
  the queue's `just test --only=ffi`.
- `warm` starts with populated targets, edits an unused diagnostic in `ffi/src/go.rs` for
  the recorded trials (`ffi/cli/src/glue.rs` today) and times the exporter build and the same
  phase separately. Sum them per trial. The binary
  contained each trial's unique string and all 53 fixture export stamps changed each time.
- `export` prebuilds the exporter and removes the stand-in's generated `exports.txt` so
  `just ffi moq-write` regenerates the bindings. Count only the `export` step here.
  All 45 trials passed and produced byte-identical stand-in exports.

**Keep the generators unoptimized.** Level 0 cut the median rebuild from 75 to 12 CPU
seconds. That saving alone is 17% of the level 3 warm total. The phase also builds and
runs the tests, so the whole 377 to 249 second difference cannot be attributed to the
exporter rebuild. The ranges overlap, especially with intermittent remote cache errors
(22 mbx misses in the slowest warm phase). Cold results are inconclusive. The stand-in's
fresh export costs 3.6 more CPU seconds at level 0, a trade worth making for the cheaper edit.

### Lending returned bytes

Bytes a call returns are a [`std.Bytes`](../../ffi/README.md#typescript-web): up to 64 B a copy, and
past that, Rust's own buffer, read through the memory on each access and freed on dispose.
Measured before and after it on the same host on 2026-11-16, one build each, a round apart
at a load average of 13 to 30, `frame.payload` in wall ns, copy then lend:

| payload | Node | Chromium | Firefox |
|---|---|---|---|
| 16 B, copied in both | 160 / 220 | 170 / 141 | 154 / 208 |
| 64 B, copied in both | 152 / 202 | 145 / 150 | 145 / 197 |
| 100 B | 527 / 418 | 602 / 254 | 329 / 702 |
| 256 B | 489 / 400 | 1,104 / 242 | 352 / 759 |
| 1 KiB | 1,123 / 381 | 1,122 / 235 | 440 / 780 |
| 4 KiB | 1,433 / 395 | 1,402 / 233 | 724 / 717 |
| 16 KiB | 2,798 / 364 | 3,996 / 236 | 1,586 / 900 |
| 64 KiB | 9,370 / 359 | 15,332 / 232 | 4,432 / 690 |
| 1 MiB | 96,547 / 378 | 210,601 / 225 | 190,762 / 527 |

V8 keeps a typed array of up to 64 B in its own heap, and past it gives the copy a backing
store of its own, so its copy jumps from about 150 ns to 500 at 100 B, where a lend costs
250 to 420 at any length. That is the crossover, and V8 runs Chrome, Edge, Node, Deno, and
Electron. SpiderMonkey's copy stays cheap to 1 KiB and its lend costs it about 750 ns, so
its crossover is near 4 KiB; JavaScriptCore's, measured in Bun 1.4.4, is between 256 and
512 B (a copy of 256 B costs 112 ns against a lend's 123, of 512 B 192 against 126). The
threshold is one constant for every engine: 64 B costs Firefox about 350 to 400 ns a
payload from 100 B to 1 KiB, and any higher one would cost V8 more at each length below it.
The bytes up to it now pay about 50 ns on Node and Firefox for the `std.Bytes` around their
copy, against a bare `Uint8Array` before. Since [the nursery](#the-nursery), a lend disposed
skips its `FinalizationRegistry` entry and costs 205 to 255 ns on all three engines (Node 207
at 100 B against 421, Firefox 246 against 913), so SpiderMonkey's crossover falls from near
4 KiB to between 64 and 100 B, and the one threshold suits V8 and SpiderMonkey alike;
JavaScriptCore's was not remeasured. Moving `std.Bytes` into `@rust2/std` gave each lend a
second object, the `Lender`'s record, which moved Node's `payload[size]` medians for lent
sizes by +0.6% to +7.4%, about 10 ns on 170, within the 13% the medians varied between
rounds (fedora, 5 rounds each against rust2 `c34b2116`); the threshold was not
remeasured.

A lend needs a dispose: the collector cannot see wasm memory, so it never hurries to free
what it lends. In a probe of a million 100 B lends left to the collector on Node, all
million were still held at the loop's end, and each cost 628 ns against a disposed lend's
275. So `std.Bytes` lends only while lent bytes stay under a quarter of the memory, and
while the memory has grown by no more than a third since none were lent, which bounds
a returned slice that keeps a larger buffer whole; it copies past either.

#### Bytes inside a frame

Keep the same 64 B cutoff for fields. With explicit disposal all four targets copy
faster at 64 B and lend faster at 100 B. At 1 MiB a disposed lend takes 0.75–1.09 µs
including the frame conversion, against 154–526 µs for a copy.

[The field cases](../../ffi/moq/bench/export.ts) pass a frame with a lent payload through
the generated frame writer, Rust's buffer clone, and the generated reader, then read one
byte. The source stays live. Constructing it outside the timer excludes the input copy in
the export of `Frame::new`, which takes a slice. Only the staged benchmark runtime changes
the return threshold. The web memory budget stays in effect.

Median wall ns per frame, **copy / lend**, over three fresh processes per target on
2026-12-13 with [moq](https://github.com/moq-dev/moq/commit/ad55afde10fea23363751fe1b1426b4db38b6864),
Node 24.22.2, Chromium 158.0.8127.36 and Firefox 160.0.1.
Its Node-API columns measure the [previous addon](#against-the-previous-addon).
The first table disposes each result immediately.

| Payload | Node (wasm) | Chromium | Firefox | Node-API |
|---|---:|---:|---:|---:|
| 16 B | 822 / 940 | 960 / 1,051 | 1,047 / 1,087 | 756 / 885 |
| 64 B | 759 / 856 | 951 / 1,019 | 1,037 / 1,098 | 635 / 802 |
| 100 B | 1,613 / 845 | 1,522 / 1,015 | 1,440 / 1,075 | 1,537 / 795 |
| 256 B | 1,748 / 867 | 1,538 / 1,014 | 1,519 / 1,100 | 1,684 / 787 |
| 1 KiB | 2,030 / 885 | 2,097 / 1,018 | 1,706 / 1,193 | 1,813 / 781 |
| 4 KiB | 4,654 / 859 | 5,822 / 1,010 | 2,965 / 1,079 | 2,703 / 777 |
| 16 KiB | 6,734 / 866 | 17,197 / 1,007 | 7,983 / 1,079 | 8,105 / 787 |
| 64 KiB | 22,396 / 953 | 58,594 / 981 | 24,863 / 1,074 | 13,277 / 746 |
| 256 KiB | 43,795 / 915 | 147,725 / 995 | 48,380 / 1,080 | 47,898 / 768 |
| 1 MiB | 158,441 / 885 | 526,120 / 1,085 | 508,280 / 1,080 | 154,433 / 754 |

The second leaves each result to the collector. Each policy runs from small to large
in one synchronous loop. On wasm, the first outstanding lends consume the budget and
later rows include copies. The event loop cannot run finalizers between sizes. On Node-API
each outstanding owner counts its length toward V8's external memory even when all
share one allocation. The timing includes any collection work during the loop and
excludes finalizers that run after it. These rows show why callers in a read loop should
dispose the payload promptly. They do not measure an isolated lend at each size.

| Payload | Node (wasm) | Chromium | Firefox | Node-API |
|---|---:|---:|---:|---:|
| 16 B | 803 / 1,389 | 941 / 1,039 | 1,070 / 1,779 | 630 / 1,390 |
| 64 B | 793 / 1,029 | 948 / 1,190 | 1,022 / 1,550 | 661 / 1,242 |
| 100 B | 1,588 / 1,487 | 1,474 / 1,493 | 1,373 / 1,403 | 1,471 / 1,256 |
| 256 B | 1,722 / 1,640 | 1,498 / 1,602 | 1,423 / 1,691 | 1,568 / 1,834 |
| 1 KiB | 1,863 / 1,879 | 2,049 / 2,109 | 1,540 / 1,505 | 1,707 / 2,998 |
| 4 KiB | 2,473 / 5,197 | 6,013 / 5,331 | 2,286 / 3,564 | 2,797 / 7,319 |
| 16 KiB | 5,006 / 13,331 | 15,759 / 22,731 | 6,196 / 7,534 | 5,185 / 19,692 |
| 64 KiB | 24,045 / 32,998 | 60,913 / 55,537 | 16,543 / 18,379 | 21,253 / 106,450 |
| 256 KiB | 35,875 / 90,614 | 141,275 / 137,795 | 53,280 / 89,280 | 43,999 / 338,355 |
| 1 MiB | 124,568 / 336,640 | 511,710 / 486,595 | 511,840 / 713,400 | 146,491 / 805,248 |

To repeat, take the median of the first numeric column of each `field-*` row.
The measurements above ran the field cases alone, omitting the subsequent streaming
workloads that the same programs also run.

```sh
nix develop .#bench --command quest gate bash -ec '
  export RUST2_COUNT_LANGS="ts-node ts-addon ts-chromium ts-firefox"
  just ffi bench-build
  mkdir -p .tmp/fields
  for round in 1 2 3; do
    for lang in $RUST2_COUNT_LANGS; do
      just ffi bench-program "$lang" > ".tmp/fields/$lang-$round.tsv"
    done
  done
'
```

## Node-API

### Against the previous addon

Five alternating trials on 2026-12-22, azure-arm (aarch64), Node 24.22.3,
[MoQ](https://github.com/moq-dev/moq/commit/ad55afde10fea23363751fe1b1426b4db38b6864).
Each trial runs the whole program once per variant, and the variant that goes first
rotates. The host is shared: its load average was 28 to 76 as each run started, so
compare CPU time, not wall time, and nothing here with a table from another host.

- **Previous addon**: [`656f17aab`](https://github.com/kixel-ai/rust2/commit/656f17aab6237a2bdd73eaee6c19634e46b7b954),
  the Web TypeScript over a native library, with an argument area shared between the two.
- **Main addon**: [`40626feee`](https://github.com/kixel-ai/rust2/commit/40626feee), whose
  exports are native functions and whose objects are `napi_wrap`s.
- **This addon**: the same exports, whose objects are ids.
- **Web**: `40626feee`'s wasm32 build on the same Node.

CPU ns per operation, median [range]. Peak RSS is GNU time's maximum over the program.

| Operation | Previous addon | Main addon | This addon | Web |
|---|---:|---:|---:|---:|
| `track.is_closed()` | 292 [260–297] | 201 [195–204] | 207 [207–210] | 356 [348–357] |
| `demand.start()` | 278 [244–279] | 176 [175–179] | 196 [196–199] | 338 [324–344] |
| `track.largest()` | 374 [359–411] | 675 [651–729] | 339 [339–350] | 379 [375–394] |
| `track.info()`, clone and dispose | 778 [755–803] | 5,305 [5,172–5,432] | 899 [893–919] | 1,383 [1,372–1,396] |
| write, reused timestamp | 823 [817–872] | 1,355 [1,323–1,393] | 865 [854–878] | 660 [651–678] |
| write, fresh timestamp | 1,113 [1,077–1,130] | 2,366 [2,322–2,481] | 1,167 [1,165–1,179] | 1,038 [1,030–1,049] |
| write and ready read | 3,247 [3,075–3,361] | 6,354 [6,297–6,724] | 2,349 [2,341–2,391] | 2,886 [2,823–2,910] |
| write and woken read | 8,379 [8,319–8,435] | 30,038 [29,748–64,517] | 3,812 [3,795–3,827] | 7,647 [7,595–7,778] |
| reader and writer handoff | 8,679 [8,576–8,817] | 29,874 [29,437–32,080] | 4,018 [3,986–4,036] | 7,981 [7,851–8,059] |
| read one byte from existing payload | 33.5 [33.4–33.9] | 129 [125–131] | 33.7 [33.5–33.8] | 5.6 [5.5–5.6] |
| frame, 16 B copy | 641 [624–665] | 4,706 [2,885–5,074] | 937 [910–1,004] | 871 [834–880] |
| frame, 64 B copy | 633 [630–659] | 6,532 [6,442–7,850] | 834 [812–838] | 858 [823–864] |
| frame, 100 B loan | 820 [816–847] | 5,504 [4,964–6,174] | 876 [855–896] | 953 [924–978] |
| frame, 1 MiB loan | 825 [819–849] | 3,456 [3,078–40,316] | 897 [873–913] | 949 [916–973] |
| 100 B loan left to GC | 2,707 [2,415–2,747] | 5,391 [3,102–6,135] | 1,584 [1,540–1,758] | 2,265 [1,052–2,492] |
| 1 MiB loan left to GC | 877,961 [773,236–936,510] | 116,639 [105,312–125,597] | 268,595 [151,925–297,718] | 715,114 [678,408–963,188] |
| peak RSS, GiB | 0.90 [0.86–1.51] | 2.14 [2.13–2.15] | 0.50 [0.49–0.50] | 0.90 [0.87–0.95] |

Against the previous addon, a woken read costs 0.45x, a handoff 0.46x and a ready read
0.72x. Every `ready-read` size from 16 B to 1 MiB costs 0.70x to 0.82x. These rows stay
behind it:

- `track.info()` costs 1.16x, or 121 ns. It crosses between JavaScript and Rust seven
  times: three calls, and four back into `@rust2/std` for the private fields Node-API
  cannot reach. The previous addon did those four in generated JavaScript around each
  call, which the direct exports leave out. The maintainer accepted this cost on
  2026-12-22 rather than generate those wrappers again.
- A write alone costs 1.05x here, and 0.97x to 1.03x looped by itself. The read after it
  more than makes it up.
- The field rows cost 1.07x to 1.46x, but time different work. The previous addon and Web
  call internal writers and readers on a lent source. This one calls a benchmark-only
  Rust function with the public frame and `std.Bytes` conversions both ways.

Against main, handle calls cost the same to within 3% and getters 1.11x. A 1 MiB loan left
to the collector costs 2.3x main's and 0.31x the previous addon's.

What closed the gap, by what each replaced:

- `napi_wrap`, its finalizer and `napi_remove_wrap`: an id in a private field of an
  `@rust2/std` class, looked up in the environment's table.
- A `FinalizationRegistry` entry per object: a ring of the latest 64 objects, which
  register only once pushed out or a collection runs. Most are disposed first.
- One Node-API call per record field: one JavaScript call that reads or builds the whole
  record, and reads the receiver before it.
- A wake function, a cancel function and a thread relay per pending read: one waker the
  binding keeps, whose wake only queues a poll.

### Disposal during long synchronous loops

A wrap's finalizer can wait for a whole chain of microtasks, which once took the program to
23 GiB. A disposed object now leaves only its JavaScript object. Resident MiB in three runs
each, before the loop and after each 50,000 disposed handles, in one synchronous turn and
then with the event loop given a turn between batches:

| Variant | One turn | Yields |
|---|---|---|
| Previous addon | 70–72, 80–81, 80–81, 80–81, 80–81 | 82–83, 82–84, 82–84, 83–84, 83–84 |
| Main addon | 69–70, 78–79, 78–79, 78–79, 78–79 | 80–81, 80–81, 80–81, 80–81, 80–81 |
| This addon | 69–70, 76–77, 78–79, 78–79, 78–79 | 79–81, 79–81, 79–81, 79–81, 79–81 |

Run this after `just ffi moq-node`. The previous addon also needs its `index.js` `load`ed first.

```sh
nix develop --command env QUEST_GATE_STAGE=finish quest gate node --expose-gc --input-type=module <<'JS'
import * as TrackInfo from "./ffi/target/moq-node/node/TrackInfo.js";
const mib = () => { gc(); return Math.round(process.memoryUsage.rss() / 1048576); };
for (const yieldBetween of [false, true]) {
  const samples = [mib()];
  for (let i = 0; i < 4; i++) {
    for (let j = 0; j < 50000; j++) TrackInfo.default$()[Symbol.dispose]();
    if (yieldBetween) await new Promise(setImmediate);
    samples.push(mib());
  }
  console.log(yieldBetween, samples);
  await new Promise(setImmediate);
}
JS
```

### Byte ownership

The [Linux control](node-policies.sh) exports a three-field record and reuses the field
loop above, forcing every payload to be copied or lent in a disposable copy of the
runtime. CPU ns per disposed round trip, median of three runs per policy on the host above.

| Payload | Copy | Loan |
|---|---:|---:|
| 16 B | 728 | 765 |
| 64 B | 628 | 638 |
| 100 B | 2,312 | 646 |
| 256 B | 2,319 | 648 |
| 1 KiB | 2,630 | 637 |
| 1 MiB | 137,922 | 636 |

Keep the 64 B cutoff. It is where V8 stops keeping a typed array's bytes inside the object
and allocates a buffer for them.

Build each revision in its own checkout, then alternate the programs. At `656f17aab` first
change `ffi/moq/bench/export.ts` to dispose `TrackInfo.clone(TrackProducer.info(track))`, as
it does now, since `info` returns a reference. Run the control on the current checkout.

```sh
# In each checkout.
nix develop .#bench --command env QUEST_GATE_STAGE=finish RUST2_COUNT_LANGS="ts-node ts-addon" \
  quest gate just ffi bench-build
# From one of them, with the others' paths.
nix develop .#bench --command env QUEST_GATE_STAGE=finish quest gate bash -ec '
  for round in 1 2 3 4 5; do
    for dir in "$@"; do
      (cd "$dir" && mkdir -p .tmp && just ffi bench-program ts-addon > ".tmp/ts-addon-$round.tsv")
    done
  done
' - . /path/to/previous /path/to/main
nix develop .#bench --command env QUEST_GATE_STAGE=finish quest gate bash bench/ffi/node-policies.sh
```

### Historical scratch-memory addon

The following measurements and implementation details describe the former addon.
Its `ts-addon` program used the Web TypeScript over a native library built with
`--features node`. The `ts-node` program used wasm32 on the same Node.

Measured 2026-11-24 on **fedora**, an AMD Ryzen 9 9950X (32 threads), at
[the lowering PR](https://github.com/kixel-ai/rust2/pull/1004), moq `1aa86d5e`, alternating
rounds at a load average of 12 to 33: 8 of the addon, 2 of them slow throughout, and 5 of
wasm32. Node 24.22.2, the export's default
`release` profile. CPU ns per call, medians:

| call | Node, wasm32 | Node, Node-API |
|---|---|---|
| `track.is_closed()`, a handle call | 58 | 40 |
| `demand.start()`, a u64 getter | 52 | 25 |
| `track.largest()`, a record return | 65 | 102 |
| `track.info()`, an object return | 138 | 105 |
| `group.write_frame(at, frame)`, 100 B | 321 | 283 |
| the same, with a new `Timestamp` each | 463 | 436 |
| a 100 B frame written and read, ready | 866 | 914 |
| the same, read after a wake | 1,822 | 2,166 |
| one reader and writer, with their handoff | 1,902 | 2,357 |
| `frame.payload`, 100 B | 171 | 273 |

| frame, MB per CPU second | Node, wasm32 | Node, Node-API |
|---|---|---|
| 100 B | 88 | 87 |
| 1 KiB | 859 | 786 |
| 16 KiB | 7,094 | 6,729 |
| 64 KiB | 12,881 | 11,608 |
| 1 MiB | 15,125 | 9,682 |

Each native function converts its own arguments, holds its handles in the addon's table,
and throws a failed status, so a call of numbers and handles alone is one call in its
TypeScript, and costs 18 to 27 ns less than wasm32's. Before it, in
the same rounds, the addon's handle call cost 86 ns, its getter 71, and its object return
198, each running the web's `rt.enter`, `rt.hold`, status slot, and `rt.leave` around the
call. The crossing itself costs 24 to 30 ns, where V8 compiles a call into wasm inline with
the JavaScript, so a call that still lowers through the scratch memory, as a record return
does, costs that much more than wasm32's: a Node-API object costs more to make or read
than the bytes, 345 ns to return one against 45. A wake calls back into JavaScript through
`napi_call_function`, where the module calls an import, which costs the woken read 0.3 µs
more.

A handle's id carries its slot's generation, so the addon refuses an id read before its
handle closed rather than take it for the object in its slot now. Against the same addon
without it, in 6 alternating rounds at a load average of 12 to 17, the handle call cost 42
ns against 40.5 and the getter 26.4 against 25.6, and every other call but one moved within
the rounds' spread. `frame.payload` cost 10 to 27 ns more at every size, which the same
call on the api fixture does not show: it ran 0.2% more instructions there. Once its slot
was reused, an id passes 2^31, which V8 holds as a heap number, so making a handle there
costs about 16 ns more, most of the 0.85% more instructions the whole run took.

Every number here is a call made while JavaScript holds no token Rust may call through
from another thread, as `export.ts` holds none, nor does moq's script: its session's
`Waiter.new$` takes a waker, which a wake from another thread queues without a token. While
JavaScript holds one, as a pending `clockDrive` does through its closure, every call runs on
the addon's worker thread while JavaScript's serves what Rust queues, each spinning 20 µs
for the other before it parks. moq's `track.is_closed()` then cost 184 to 215 ns of wall
time and 367 to 429 of CPU, from 2,990 to 8,500 ns of wall time and 2,290 to 2,840 of CPU
at origin/main: 3 rounds of 200,000 calls each, at a load average near 25. Dart's binding
waits the same way, without the spin. The spin is the floor: no sound static rule tells
which calls could run on JavaScript's thread instead.

`frame.payload` up to 64 bytes copies through the scratch memory, one native call of
numbers alone; a copy into a new `Uint8Array`, a call reading the array's place, cost about
560 in an earlier run. Past them it lends Rust's buffer at any length, telling V8 of the
bytes held and freed, two calls more.

| bytes | Node, wasm32 | Node, Node-API |
|---|---|---|
| 16 B | 184 | 228 |
| 64 B | 171 | 230 |
| 100 B | 155 | 274 |
| 1 KiB | 159 | 271 |
| 16 KiB | 160 | 264 |
| 64 KiB | 155 | 271 |
| 256 KiB | 161 | 265 |
| 1 MiB | 174 | 286 |

The binding's TypeScript is the web's, 582 modules of 4,953 KiB raw and 1,081 KiB gzipped,
and its Rust glue 3,420 KiB raw and 187 KiB gzipped. In `libmoq.so` it adds 5,412 KiB,
stripped, to the Kotlin and Dart glue's 40,443 KiB: 3.1 MiB of native functions, one for
each of 6,593 C functions, and the call each makes.
`just ffi bench` builds the generated crate, and times its build, with that glue too, which
the build and size rows above predate.

## Consumer release profile

Measured on fedora on 2026-11-12, through `quest gate`, with the same pinned
moq stand-in and three rounds. The exported workspace now carries moq's release
profile: fat LTO, one codegen unit, and `strip = "symbols"`. Its package override,
`strip = "debuginfo"` for moq-ffi, was then carried only onto the facade's rlib, so
these artifacts got `strip = "symbols"`; the export now also gives it to the glue
package that builds them. Panic behavior is unchanged.
A paired build of the generated crate with Kotlin and Dart enabled took 404 s with
this profile and 107 s after removing the profile tables (297 s longer, 3.8 times).
Both used fresh target directories and the warm mbx compiler cache, so these are
elapsed build times on a shared host, not cold compiler timings. The corresponding
static libraries were 95.2 versus 186.7 MiB, and shared libraries 38.7 versus 59.7 MiB.
The Python extension in the table was built separately by the benchmark harness.

The older tables above remain the default-profile baseline; host load and intervening
generator changes prevent attributing every difference to LTO alone.

### Calls (ns per call, CPU time; load average)

| call | Rust | C | C++ | moq-c | Kotlin | Python | Swift | Go | Dart |
|---|---|---|---|---|---|---|---|---|---|
| `track.is_closed()`, a handle call | 7.9 (17) | 15 (17) | 15 (16) |  | 60 (15) | 58 (14) | 24 (13) | 45 (12) | 41 (11) |
| `demand.sequence()`, a u64 getter | 0.2 (17) | 7.6 (17) | 7.6 (16) |  | 40 (15) | 49 (14) | 7.9 (13) | 38 (12) | 25 (11) |
| `track.largest()`, a record return | 16 (17) | 24 (17) | 24 (16) |  | 150 (15) | 104 (14) | 33 (13) | 63 (12) | 49 (11) |
| `track.info()`, an object return | 1.0 (17) | 25 (17) | 25 (16) |  | 190 (15) | 100 (14) | 34 (13) | 184 (12) | 208 (11) |
| `group.write_frame(at, frame)`, 100 B | 141 (17) | 148 (17) | 148 (16) |  | 240 (15) | 201 (14) | 178 (13) | 244 (12) | 213 (11) |
| the same, with a new `Timestamp` each | 140 (17) | 162 (17) | 166 (16) | 199 (15) | 360 (15) | 372 (14) | 209 (13) | 430 (12) | 433 (11) |
| a 100 B frame written and read, ready | 216 (17) | 293 (17) | 308 (16) |  | 590 (15) | 608 (14) | 441 (13) | 642 (12) | 721 (11) |
| the same, read after a wake | 332 (17) | 428 (17) | 447 (16) |  | 1,460 (15) | 7,414 (14) | 10,023 (13) | 3,676 (12) | 1,628 (11) |
| `frame.payload`, 100 B | 14 (17) | 22 (17) | 25 (16) |  | 60 (15) | 176 (14) | 69 (13) | 116 (12) | 60 (11) |

### Throughput (MB per CPU second, write plus ready read; load average)

| frame | Rust | C | C++ | Kotlin | Python | Swift | Go | Dart |
|---|---|---|---|---|---|---|---|---|
| 100 B | 481 (17) | 329 (17) | 308 (16) | 118 (15) | 120 (14) | 209 (13) | 131 (12) | 134 (11) |
| 1 KiB | 3,285 (17) | 2,421 (17) | 2,319 (16) | 1,677 (15) | 1,056 (14) | 1,491 (13) | 899 (12) | 1,107 (11) |
| 16 KiB | 17,210 (17) | 15,604 (17) | 17,081 (16) | 6,554 (15) | 9,508 (14) | 5,074 (13) | 4,205 (12) | 8,353 (11) |
| 64 KiB | 6,562 (17) | 16,278 (17) | 14,699 (16) | 3,277 (15) | 14,664 (14) | 6,035 (13) | 8,951 (12) | 11,329 (11) |
| 1 MiB | 13,758 (17) | 14,106 (17) | 12,541 (16) | 5,243 (15) | 13,183 (14) | 13,543 (13) | 7,577 (12) | 17,641 (11) |

### Calls (ns per call, wall time; load average)

| call | Rust | C | C++ | moq-c | Kotlin | Python | Swift | Go | Dart |
|---|---|---|---|---|---|---|---|---|---|
| `track.is_closed()`, a handle call | 8.0 (17) | 15 (17) | 15 (16) |  | 31 (15) | 58 (14) | 24 (13) | 45 (12) | 38 (11) |
| `demand.sequence()`, a u64 getter | 0.2 (17) | 7.6 (17) | 7.6 (16) |  | 23 (15) | 49 (14) | 7.9 (13) | 38 (12) | 25 (11) |
| `track.largest()`, a record return | 16 (17) | 24 (17) | 24 (16) |  | 74 (15) | 104 (14) | 33 (13) | 61 (12) | 49 (11) |
| `track.info()`, an object return | 1.0 (17) | 25 (17) | 25 (16) |  | 80 (15) | 100 (14) | 34 (13) | 170 (12) | 208 (11) |
| `group.write_frame(at, frame)`, 100 B | 141 (17) | 149 (17) | 149 (16) |  | 233 (15) | 201 (14) | 179 (13) | 242 (12) | 213 (11) |
| the same, with a new `Timestamp` each | 141 (17) | 163 (17) | 167 (16) | 200 (15) | 321 (15) | 373 (14) | 209 (13) | 407 (12) | 431 (11) |
| a 100 B frame written and read, ready | 217 (17) | 294 (17) | 310 (16) |  | 499 (15) | 609 (14) | 442 (13) | 622 (12) | 722 (11) |
| the same, read after a wake | 334 (17) | 430 (17) | 451 (16) |  | 1,442 (15) | 7,436 (14) | 3,218 (13) | 2,980 (12) | 1,629 (11) |
| `frame.payload`, 100 B | 14 (17) | 22 (17) | 25 (16) |  | 61 (15) | 177 (14) | 69 (13) | 98 (12) | 60 (11) |

### Throughput (MB/s, write plus ready read; load average)

| frame | Rust | C | C++ | Kotlin | Python | Swift | Go | Dart |
|---|---|---|---|---|---|---|---|---|
| 100 B | 479 (17) | 328 (17) | 306 (16) | 176 (15) | 120 (14) | 208 (13) | 137 (12) | 134 (11) |
| 1 KiB | 3,276 (17) | 2,412 (17) | 2,306 (16) | 1,560 (15) | 1,053 (14) | 1,486 (13) | 1,068 (12) | 1,122 (11) |
| 16 KiB | 17,154 (17) | 15,558 (17) | 17,048 (16) | 11,063 (15) | 9,451 (14) | 5,045 (13) | 4,596 (12) | 8,346 (11) |
| 64 KiB | 6,544 (17) | 16,232 (17) | 14,568 (16) | 8,295 (15) | 14,643 (14) | 6,015 (13) | 12,256 (12) | 11,776 (11) |
| 1 MiB | 13,719 (17) | 14,061 (17) | 12,458 (16) | 7,168 (15) | 13,156 (14) | 13,517 (13) | 8,328 (12) | 17,742 (11) |

### Size

| binding | files | raw | gzip | Rust glue, raw / gzip |
|---|---|---|---|---|
| C | 1 | 1,633 KiB | 242 KiB | 2,408 KiB / 133 KiB |
| C++ | 1 | 2,865 KiB | 320 KiB | none |
| Kotlin | 2 | 2,472 KiB | 358 KiB | 1,697 KiB / 77 KiB |
| Python | 1 | 1,454 KiB | 225 KiB | 3,756 KiB / 293 KiB |
| Swift | 3 | 2,141 KiB | 300 KiB | none |
| Go | 23 | 3,538 KiB | 432 KiB | none |
| Dart | 1 | 4,019 KiB | 375 KiB | 1,643 KiB / 62 KiB |

| native library | as built | stripped |
|---|---|---|
| `libmoq.a`, the C ABI that C, C++, Swift, and Go link | 98,510 KiB | 58,787 KiB |
| `libmoq.so`, with the Kotlin and Dart glue | 39,847 KiB | 39,847 KiB |
| `python/libmoq.so`, the CPython extension | 35,277 KiB | 35,277 KiB |

## Runtime and async construction, 2026-12-16

Compared d087fa8a7e with e0de6bdd19 on azure-x64, Linux x86_64, using the pinned
MoQ C export. The subsequent publication retry guard and explicit Send eligibility
check are outside this measurement. Run `RUST2_COUNT_LANGS=c nix develop .#bench
--command quest gate just ffi count run`, then `nix develop .#bench --command
quest gate just ffi bench-program c`. Counts cover the entire case. Times are
one warm sample on a shared host, so use the instruction counts for comparisons.

| C case | instructions before | after | wall ns before | after |
|---|---:|---:|---:|---:|
| call | 10,200,025 | 10,200,025 | 30.4 | 25.2 |
| getter | 6,800,027 | 6,800,027 | 19.0 | 15.9 |
| object | 47,200,027 | 44,900,027 | 111.9 | 74.2 |
| stamped | 187,052,398 | 185,807,398 | 424.2 | 401.5 |
| write | 173,013,811 | 171,768,811 | 368.3 | 290.9 |
| ready | 353,281,901 | 352,921,901 | 637.1 | 522.9 |
| woken | 517,291,211 | 516,782,211 | 1011.7 | 679.4 |
| shared:call | — | — | 592.4 | 738.4 |
| own:call | — | — | 397.9 | 746.2 |

The generated `ffi/target/export/moq/src/lib.rs` shrank from 10,235,374 to
10,107,259 bytes. Counting `rt::Future::{new,unsent,lending}(async move` sites
gives 726 → 363. Each pair now constructs the same future type.
With `nm -S -C --defined-only` on the release `libmoq.so`, sum unique
addresses matching the generated constructor names (strip `moq_make_`),
their `_start` entries and the private `moq::moq_make_*` functions themselves.
Those entry bodies plus helpers grew slightly, 269,172 → 269,776 bytes.
The whole library's `.text` (`size -A`) fell 36,363,063 → 35,952,951 bytes
across all changes. The smaller source does not imply smaller entry points.
The object case saved 23 instructions per iteration. The concurrent call
timings went up despite the unchanged single-thread call count. The single
samples cannot isolate contention from host noise.

Two focused controls measure the work directly.

- Count entries to `Derived::reclaim` in a fresh process. Keep 4,097 independent
  `Object<u32>` handles alive, each lending once via `borrow_mut`, `lends_mut(false)`
  and `Ref::new_mut`. Reset the counter after each allocation. Both runs visited
  8,160 nodes, but the busiest allocation visited 4,096 → 32. Scanning one chunk
  every 16 allocations spreads that work across calls. This bounds the scan,
  not the time waiting for the pool lock.
- In the Go API fixture, count ownerless `arena_.bufView` results while lowering
  the four `CheckFields` arguments with the same 1,022-byte Rust subrange in
  each field. Ten → zero ownerless views means 10,220 → zero payload bytes
  copied by `bytes_in` on those paths. Go checks the original subrange address
  before lowering. Rust checks that all 16 pointers from Go match each other,
  so a shared copy could pass. For Swift, Rust checks all 16 pointers against
  the original 128-byte range. Host-owned inputs still require copies.

## Copied string returns, 2026-12-16

On aarch64 Linux, run `nix develop --command quest gate bash bench/ffi/string-alloc.sh`.
The probe builds a generated library in release mode with no binding features, as for
Go and Swift. The control substitutes the retaining constructor in the same build.
Five alternating trials of 1,000 returns per case produced identical Rust allocation
counts per call in every trial, with matching frees, unchanged live bytes and no
content or presence errors.

| Returned value | Retaining | Copy-only |
| --- | ---: | ---: |
| None | 0 | 0 |
| Empty, no capacity | 1 | 0 |
| Empty, capacity 71 | 3 | 1 |
| 海, capacity 3 | 2 | 1 |
| 海, capacity 71 | 3 | 1 |

The remaining allocation belongs to the source string. Copy-only returns skip both
the boxed owner and, for spare capacity, the shared storage metadata in `Bytes`.
These counts cover Rust construction through release and exclude host allocations.
C and mixed builds keep the retaining constructor.

## Systems binding allocations, 2026-12-22

Measured on **fedora** against the same `libmoq.a`, the bindings before and after
alternating in fresh processes, 5 to 11 rounds a row. Each cell is the median (the fastest
to the slowest round), or the median alone, in wall nanoseconds a call unless it says
otherwise. A small program
a language loops over one path; `just ffi bench`'s own programs take few of them, and their
rows moved within their spread.

| C++ path | before | after | allocations |
|---|---:|---:|---:|
| `read_frame().get()`, ready | 123.8 (121.9 to 228.7) | 87.9 (87.1 to 88.9) | 2 → 0 |
| copying 64 bytes for Rust to own | 11.8 | 7.8 | 3 → 1 |
| sharing those bytes again | 10.6 | 11.3 | 1 → 0 |
| lowering a list of 4 | 14.2 | 3.5 | 3 → 1 |
| lowering a list of 64 | 29.2 | 24.9 | 3 → 1 |
| lifting a `[T; 4]` | 3.9 | 0.6 | 1 → 0 |

| Go path | before | after | cgo crossings |
|---|---:|---:|---:|
| a list of 9 strings, `net.ALPNS()` | 509 (465 to 543) | 274 (258 to 296) | 10 → 2 |
| writing a 1,024-byte payload Rust lent | 628 (330 to 915) | 191 (175 to 861) | 3 → 1 |
| writing a 100-byte payload Rust lent | 269 (220 to 547) | 178 (161 to 216), one allocation fewer | |
| reading a 100-byte frame | 239 | 237, one allocation fewer | |

| Swift path | before | after |
|---|---:|---:|
| `==` of two `[u8; 32]` | 36.5 (36.4 to 36.5) | 6.8 (6.4 to 7.3) |
| `==` of two `[u8; 2]` | 0.56 (0.56 to 0.57) | 0.69 (0.65 to 1.07) |
| passing no `u32`s | 89.1 (88.5 to 89.3) | 22.0 (21.9 to 24.3) |
| passing 4 `u32`s | 92.9 (92.5 to 93.3) | 23.8 (23.6 to 24.0) |
| passing 1,024 `u32`s | 151.1 (150.8 to 151.9) | 46.2 (46.1 to 46.3) |
| passing an empty list of tuples | 94.3 (93.8 to 94.9) | 54.7 (54.6 to 55.6) |
| moq's `.swiftmodule` | 33.5 MB | 25.7 MB |
| moq's module, built with `-O` | 103.7 s (103.0 to 123.6) | 100.7 s (95.5 to 102.4) |

- **A future that is ready parks nothing.** `get()` polls once with a waker that does
  nothing, and makes its mutex and condition variable only for one still pending, which it
  polls again with a real waker.
- **Go frees a list's texts with the list.** A list, map, or set holding only text, paths,
  and numbers is copied, then freed in one crossing. An element Rust lent is lent back
  rather than shared and freed.
- **Cutting Swift's inlinable bodies at 12 lines keeps every getter, record, and object
  inline.** At 6 lines the module is 17.6 MB, but a call and a getter cost 3 to 5 ns more;
  at 2 lines, keeping scalar results, it is 15.0 MB, but the record goes from 39.8 to 49.2
  and the object from 27.1 to 42.7. At 12, `track.info()` measured 31.6 against 27.0 in one
  build with the same instructions a call, 645 against 647: where the linker put its code.
- **Tried and dropped.** Trimming `std.hpp`'s includes moved its compile from 0.62 (0.60 to
  0.70) to 0.59 s (0.55 to 0.69). Go freeing small buffers in batches took a ready read from
  618 to 593 but a lone string from 133 to 162, and held buffers its contract frees at once.
- **`#cgo noescape` and `#cgo nocallback` earn no place.** On go1.27.4 (Ryzen 9 9950X, median of
  6 runs of 3M calls) both together took a call passing a Go status pointer from 26.5 to 22.3 ns
  and removed its one allocation, `noescape` alone changed nothing, and `nocallback` alone made
  a plain getter about 1 ns slower. The glue already keeps the status on the C side.
- **Left as they were, too small to show.** The word a Swift class handle allocates for its
  state costs 5.6 ns (5.1 to 6.4) of a 100 ns clone, and storing it inline needs macOS 15's
  `Atomic`. Boxing the waker of each poll of a Swift future costs 13.2 ns (13.0 to 13.2), where
  a woken read takes about 4,900, and reusing the box would need a lock against the task that
  takes it. Go's `Close` still spins while another decides, which no benchmark shows a cost
  for, and a call still frees or shares one buffer in a crossing of its own.

## Glue size levers

Measured on fedora on 2026-11-29, through `quest gate`, at the pinned moq stand-in with
moq's release profile (fat LTO, one codegen unit) on x86_64 Linux, linked by the
nightly's rust-lld. Each library is the export's own build, as `moq-export` makes it;
"stripped" is `strip --strip-all`, gzipped at level 6. Counts are `just ffi count compare`
against the same commit without the change.

| Kotlin's `libmoq.so` | `.text` | stripped | gzip |
|---|---|---|---|
| as exported | 27,943 KiB | 34,585 KiB | 13,921 KiB |
| `-Wl,--icf=safe` | 27,943 KiB | 34,585 KiB | 13,921 KiB |
| `-Wl,--icf=all` | 27,697 KiB (-0.9%) | 34,261 KiB | 13,816 KiB (-0.8%) |
| glue at `opt-level = "s"` | 22,575 KiB (-19.2%) | 29,161 KiB | 11,961 KiB (-14.1%) |
| glue at `opt-level = "z"` | 21,428 KiB (-23.3%) | 28,327 KiB | 11,680 KiB (-16.1%) |

- **Identical code folding finds nothing to fold.** Under fat LTO, rustc's MergeFunctions
  pass has already merged identical functions before the linker runs, so `--icf=safe`
  writes the same bytes. `--icf=all` also folds functions and read-only data whose
  address is taken, ignoring address significance, so it could merge two `static`s that
  Rust promises distinct addresses, for under 1%. The export passes neither. Android's NDK
  links with the same lld after the same LTO; MSVC builds already get `/OPT:ICF` from
  rustc. macOS `ld64` went unmeasured, since it too sees only what MergeFunctions left, and
  the static libraries Swift, Go, and C ship are folded, if at all, by the
  consumer's own link.
- **A glue-only opt level slows moq too.** The glue package is the crate that runs fat LTO,
  and LLVM picks the whole module's inlining threshold from its opt level, so `"s"` on the
  glue inlines less inside moq's own crates as well (moq-mux's code shrinks 15%). Counted,
  with the build script keeping `PROVEN` at `"s"` so Python's getter stays a GIL-kept leaf,
  every binding that crosses the C ABI is slower: C's handle call +11%, getter +19%, and
  100 B throughput +6%; Python's call +20% and getter +32%; Rust's floor, which links no
  glue, is unchanged. The export keeps the consumer's opt level. A crate built without LTO
  would confine the level to the glue, but no binding package ships one.
- **The Python glue's cold paths stay out of line.** Each extension function inlined
  `rt::call`, whose release and restore of the GIL with its thread-local checks was half
  of each function. Its branch that looks up the running event loop, taken only while
  something awaits one, now sits in one cold function: the extension's `.text` falls from
  32,167 KiB to 31,060 KiB (-3.4%), 15,801 KiB to 15,290 KiB gzipped, with every Python
  case's count within 0.1%. Taking the rest of `rt::call` out of line too, as two calls,
  reached 28,122 KiB (-12.6%) and 14,295 KiB gzipped, but cost each call that leaves the
  GIL four instructions, +3.7% on the handle call's count and +1.8% on 100 B throughput,
  and in paired wall time +11% on the object return and +5% on the write, so the export
  keeps those inline. Kotlin's `Java_*` functions and Node's stubs hold no such path:
  their runtimes' slow paths were already apart.

### Package sizes

The moq stand-in's packages end to end, which omit moq's media crates (`moq-video` with
OpenH264, `moq-opus`, `moq-audio`): each nightly's artifact as GitHub stores it zipped, from
nightly [46160797506](https://github.com/kixel-ai/rust2/actions/runs/46160797506) at
`49339b0d` before the size work and
[46549831559](https://github.com/kixel-ai/rust2/actions/runs/46549831559) at `c34b2116`
after it. The after run's `Sizes` step summaries hold the per-library tables; the before run predates them, so its column is GitHub's artifact totals alone.

Before the size work, `jni/x86_64/libmoq.so` held 28.47 MiB of `.text` in 45,038 functions, 8.15 MiB (28.6%) of it generated glue (`moq::*` 5.24 MiB, `Java_*` 1.65 MiB, `moq_*` 1.26 MiB), and exported 13,831 dynamic symbols (6,485 `Java_*` plus about 7,346 unused C ABI exports).

| Artifact | Before | After | Change | Published |
|---|---:|---:|---:|---|
| `moq-ffi-maven` | 214.2 MB | 83.8 MB | -60.9% | 36.91 MiB JAR + 42.67 MiB AAR |
| `moq-ffi-swift` | 284.8 MB | 283.8 MB | -0.3% | 281.03 MiB XCFramework zip |
| `moq-ffi-react-native` | 201.1 MB | 200.5 MB | -0.3% | 94.83 MiB npm tarball, 338.19 MiB unpacked |
| `moq-ffi-pub` | 150.8 MB | 150.5 MB | -0.2% | 10 shared libraries on GitHub Releases |
| `moq-ffi-go` | 123.0 MB | 122.7 MB | -0.2% | 118.44 MiB module zip, 452.72 MiB unpacked |
| `moq-ffi-web` | 15.4 MB | 15.4 MB | +0.1% | 4.54 MiB npm tarball |

- **Maven alone shrank**, from stripping the AAR's Android libraries (their debug symbols
  ship as a 142 MB GitHub Release asset), XZ-compressing the JAR's desktop libraries, and
  omitting the C ABI from Kotlin builds. Its 79.57 MiB (83.4 MB) compares with UniFFI's
  91.4 MB `kotlin-package` on moq nightly `46184281161` and about 84 MB after moq's trim,
  both of which hold the media crates and `libc++_shared` that the stand-in lacks.
- **The other packages are unchanged.** None omits its C ABI, and the shared codegen and
  linker levers failed the throughput gate ([above](#glue-size-levers)). Web's 17 KB rise
  is the owner vtable and ABI number of the `rust2-std` runtime.
- Go's module reached 90.54% of its cap at 452.72 MiB unpacked.

The branch nightly remeasured the published payloads after splitting the Go module.
Each percentage uses the largest
individual package against its registry cap. [Nightly artifacts](https://github.com/kixel-ai/rust2/actions/runs/46681932596/attempts/2)

| Package | Measured payload | Largest share of a cap |
|---|---|---:|
| Maven | 80.11 MiB over three JARs and an AAR | |
| Android debug symbols | 136.87 MiB ZIP | 6.68% |
| Swift | 281.03 MiB XCFramework ZIP | 13.72% |
| Python | Eight wheels up to 16.38 MiB, 8.29 MiB source distribution | 16.38% |
| C | Four archives up to 36.82 MiB | 1.80% |
| React Native | 94.82 MiB npm tarball | 49.39% |
| Dart | 6.55 MiB package, ten GitHub Release libraries up to 43.94 MiB each | 2.15% |
| Go, split | 1.23 MiB binding ZIP, largest archive 16.05 MiB packed and 68.63 MiB unpacked | 13.73% |
| Web npm | 4.54 MiB tarball | 2.36% |

The binding and eight Go archive ZIPs total 118.43 MiB. The npm package's Wasm module
keeps its function names for symbolized debugging.

The moq pin refresh in [kixel-ai/rust2#1284](https://github.com/kixel-ai/rust2/pull/1284), 919 moq commits, grew the stand-in's Wasm module, without its `name` section, from 11.69 MiB to 13.14 MiB.
Each table below measures the module that way, as the JSR copy rust2-ffi then packed held it; `just standin-web-package` now reports the npm module, which keeps the section.
At rust2 `a704207e3`, packaging the stand-in from the old pin (`1aa86d5e`) and the new one (`ad55afde`) gave:

| moq pin | Wasm module |
|---|---:|
| `1aa86d5e` | 11.69 MiB |
| `ad55afde` | 13.14 MiB |

The module still builds at `opt-level = "s"`, so the growth is moq's.
`just standin-web-package`, in the dev shell, packages the stand-in as the nightly does and prints each tarball's size, so a bisect runs it at each commit, comparing its own runs rather than these tables. With crate family packages, the aggregate's tarball holds the JavaScript and every Wasm module, so compare it only across commits that pack the same layout.

With the moq pin unchanged, rust2 alone then grew the module.
Packaging it the same way at each rust2 commit, on the toolchain each built the module with then (the nightly, before [kixel-ai/rust2#1618](https://github.com/kixel-ai/rust2/pull/1618) made the root workspace stable), put the growth in the Wasm module's exported functions, whose TypeScript stayed at 5.23 MiB:

| rust2 | Wasm module |
|---|---:|
| `a704207e3` | 13.14 MiB |
| before [kixel-ai/rust2#1520](https://github.com/kixel-ai/rust2/pull/1520) | 13.20 MiB |
| [kixel-ai/rust2#1520](https://github.com/kixel-ai/rust2/pull/1520), lender nodes | 13.35 MiB |
| [kixel-ai/rust2#1519](https://github.com/kixel-ai/rust2/pull/1519), new types | 13.38 MiB |
| [kixel-ai/rust2#1527](https://github.com/kixel-ai/rust2/pull/1527), borrows over lender nodes | 13.78 MiB |
| `ca8ed97d7`, built on the stable toolchain | 13.90 MiB |
| `ca8ed97d7`, built on the nightly | 13.77 MiB |
| the runtime's borrow kept out of each export, stable toolchain | 13.47 MiB |

Each of about 3,700 exports borrowing a handle grew by 100 to 300 bytes: every shared borrow inlined the loop ending a value's `&mut` loan, a second copy of the borrow's release on its refusal, and each exclusive borrow that changed its value the loop moving the node's epoch.
The runtime now inlines only the load that finds no loan, and calls out of line for the rest, which runs only when a value was lent mutably or changed.
By name, the 14,848 exported functions had grown 609 KiB over those before #1520 at #1527, and 171 KiB with this, built on the stable toolchain.
The stable toolchain adds 0.13 MiB to the module over the nightly.

## BoltFFI comparison

The targets. Before forking UniFFI, moq compared it with [BoltFFI](https://github.com/boltffi/boltffi) 0.31.1 on a slice of moq-ffi bound by each generator, measured from Python and Kotlin with a Rust floor.
Its harness is deleted; [moq-dev/moq@0f986d9](https://github.com/moq-dev/moq/tree/0f986d9fdb7c074b0bd4b34739f7199c3bf2d9e5/bench/ffi-gen) holds it if a decision needs fresh numbers.
BoltFFI's numbers are the targets for rust2-ffi's generators: its speed comes from calling conventions (a CPython extension instead of `ctypes`, JNI instead of JNA, and bulk byte copies), not from its core.

Measured 2026-10-16 on an Intel Core Ultra 7 270K Plus (24 threads), Linux, at moq `b4eab0db1`, on a shared host (load average 8 to 29), so cells are medians of 3 rounds.
Rust 1.98.1, CPython 3.14.7, OpenJDK 17 with Kotlin 2.4.20 and kotlinx-coroutines 1.11.0, JNA 5.19.1.
Gain is how many times better BoltFFI is than UniFFI.

### Calls (ns per call)

| call | Rust | Python UniFFI | Python BoltFFI | gain | Kotlin UniFFI | Kotlin BoltFFI | gain |
|---|---|---|---|---|---|---|---|
| `noop()` | 0.2 | 834 | 21.6 | 39x | 3,200 | 5.6 | 569x |
| `group.sequence()` | 0.4 | 1,920 | 63 | 30x | 7,440 | 5.8 | 1,290x |
| `track.info()`, a record return | 12 | 4,890 | 1,120 | 4.4x | 10,400 | 61 | 171x |
| `write_frame`, a 100 B record argument | 78 | 12,000 | 667 | 18x | 12,800 | 134 | 95x |
| `await noop_async()` | 0.3 | 7,190 | 5,330 | 1.3x | 8,320 | 342 | 24x |
| `await yield_once()`, one wakeup | 44 | 12,600 | 10,000 | 1.3x | 6,510 | 587 | 11x |

In Python, both generators sit at 5 to 13 us per await, which points at asyncio rather than the boundary.

### Throughput (MB/s, write plus async read)

| frame | Rust | Python UniFFI | Python BoltFFI | gain | Kotlin UniFFI | Kotlin BoltFFI | gain |
|---|---|---|---|---|---|---|---|
| 100 B | 473 | 3.8 | 12.1 | 3.2x | 2.9 | 105 | 36x |
| 1 KiB | 3,340 | 36 | 117 | 3.3x | 36 | 954 | 27x |
| 16 KiB | 10,400 | 323 | 1,410 | 4.4x | 286 | 2,730 | 9.6x |
| 64 KiB | 8,930 | 531 | 2,840 | 5.4x | 448 | 2,760 | 6.2x |
| 1 MiB | 6,120 | 605 | 3,220 | 5.3x | 562 | 1,560 | 2.8x |

### CPU (ms per MB)

| frame | Rust | Python UniFFI | Python BoltFFI | gain | Kotlin UniFFI | Kotlin BoltFFI | gain |
|---|---|---|---|---|---|---|---|
| 100 B | 2.1 | 261 | 83 | 3.2x | 1,290 | 15 | 85x |
| 1 KiB | 0.30 | 28 | 8.6 | 3.3x | 76 | 1.2 | 61x |
| 16 KiB | 0.10 | 3.1 | 0.71 | 4.4x | 10 | 0.39 | 27x |
| 64 KiB | 0.11 | 1.9 | 0.35 | 5.4x | 3.8 | 0.37 | 10x |
| 1 MiB | 0.16 | 1.7 | 0.31 | 5.3x | 2.3 | 0.66 | 3.4x |

At 100 B, Kotlin through UniFFI spends about 130 us of CPU per frame written and read, so 1,000 audio frames a second cost 13% of a core; BoltFFI spends 1.5 us.

### Size

Native libraries are `release` (fat LTO, `strip = "debuginfo"`, as moq-ffi ships); "stripped" is `strip --strip-all` on a copy.

| native library | as built | stripped |
|---|---|---|
| slice, UniFFI | 17,571 KiB | 14,553 KiB |
| slice, BoltFFI | 17,472 KiB | 14,482 KiB |
| BoltFFI's Python extension (`_native`), extra | 240 KiB | 64 KiB |
| BoltFFI's Kotlin JNI glue, extra | 52 KiB | 38 KiB |
| moq-ffi, default features | 34,100 KiB | 29,396 KiB |
| moq-ffi, no default features | 30,625 KiB | 26,416 KiB |

| generated bindings | files | raw | gzip |
|---|---|---|---|
| slice, Python: UniFFI / BoltFFI | 1 / 2 | 85 / 36 KiB | 12 / 7 KiB |
| slice, Kotlin: UniFFI / BoltFFI | 1 / 1 | 152 / 57 KiB | 17 / 9 KiB |
| slice, Swift: UniFFI / BoltFFI | 3 / 2 | 101 / 51 KiB | 14 / 8 KiB |
| moq-ffi, UniFFI: Python / Kotlin / Swift | 1 / 1 / 3 | 653 / 914 / 684 KiB | 66 / 73 / 72 KiB |

Browser builds use opt-level z after wasm-bindgen and no wasm-opt, as moq-wasm shipped before moq removed it; the stripped columns drop the `name` section.

| browser module | .wasm as built | .wasm stripped | stripped, gzip | JS glue | JS glue, gzip |
|---|---|---|---|---|---|
| slice, UniFFI | 1,245 KiB | 515 KiB | 174 KiB | not generated | not generated |
| slice, BoltFFI | 1,148 KiB | 456 KiB | 155 KiB | 126 KiB | 25 KiB |
| moq-ffi, UniFFI | 6,218 KiB | 4,403 KiB | 1,575 KiB | not generated | not generated |
| moq-wasm, wasm-bindgen | 2,116 KiB | 2,115 KiB | 691 KiB | 38 KiB | 8 KiB |
