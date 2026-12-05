# Generation benchmark

How long a Rust edit takes to reach a working consumer on each of rust2's routes:
a C caller of [rust2-ffi](../../ffi/README.md)'s export of the moq stand-in, a TypeScript
caller of [rust2-ts](../../ts/README.md)'s translation of moq-net's codec, and a Lean caller
of [rust2-lean](../../driver/lean/README.md)'s translation of moq-net's route algebra.

```bash
python3 -I bench/generation/run.py                                   # every route but ffi-release, 3 warm rounds
python3 -I bench/generation/run.py --route ts --rounds 1 --incremental --verify
python3 -I bench/generation/run.py --report target/generation/results.tsv
```

Run it in the dev shell after `mbx setup`, under `quest gate` on a shared host, on Linux or
macOS; the Lean route takes `lean` from `nix develop .#lean` itself. Each route works on its own moq worktree in
`.work/generation/`, at the revision its recipes pin: `ffi/justfile`'s `moq_rev`, the
model fixture's for rust2-ts, and `driver/lean/compare/moq.sh`'s for rust2-lean.

A run cleans the route's target directories and output, generates once cold, then replays,
each warm round:

| scenario | edit |
|---|---|
| `null` | none: the last run again |
| `body` | [a private body edit](edits) that changes what the consumer prints |
| `unbody` | back to the pinned source |
| `sig` | [a public signature change](edits), with a caller of the new signature |
| `unsig` | back again |
| `dep`, `undep` (Lean) | change and restore `kio::clock::Instant::duration_since` in a path checkout of the revision moq pins, keeping moq-net's source fixed |

Each consumer prints the edited function's result for fixed inputs. After each timed run,
a native binary built from the same moq-net sources makes the same calls. Its crate root
includes moq-net's modules to reach the crate-private functions. Its target directory is
separate from the timed build. A difference fails the run, including a stale result after
editing or restoring kio. After `sig`, a caller of the old
signature must fail to compile or check. Every edit but `null` also appends a comment no
earlier run wrote to the edited file, so no compiler cache serves a state an earlier round
built. The runs use mbx's local store alone, with its remote unset.

`--incremental` sets `CARGO_INCREMENTAL=1`, cargo's own default for the workspace and path
crates an edit touches, which a host's cargo config may turn off, as the maintainer's
dotfiles do (`build.incremental = false`, for mbx). rust2-ts and rust2-lean set it for their
own check unless the caller did, so it changes only the FFI route and the translators'
before rows. Lake checks the Lean modules and reuses unchanged imports. Use
`--no-lean-reuse` to measure a full module check on every edit. `--verify` fails a warm run of a translator
whose output differs from a translation from an emptied target directory, or on the FFI
routes, a warm export whose files, the glue's build aside, differ from a fresh export's into an
empty directory, from an emptied target directory.

## Stages

Before timing, a run builds rust2-ffi and rust2-ts in the release profile, as consumers run
them, and the ffi route's `export` and the ts route's `translate` run the built binary
directly, apart from cargo. The lean route's `translate` runs `just driver lean`.

- **ffi**: `standin` writes the facade; `export` runs rust2-ffi, a `cargo check` of the
  facade and the moq crates it reaches, then every language's binding and the glue crate,
  unless the last export's are still those of the same inputs;
  `build` builds the static glue archive in the route's profile (`ffi-dev` or `ffi-release`).
  `link` links [base.c](consumers/base.c) against `libmoq.a`, using rustc's bundled LLD on Linux.
  `run` runs the caller.
- **ts**: `translate` runs rust2-ts, a `cargo check` of moq-net that translates its codec
  and type-checks the output with `tsc` itself; `tsc` checks the output with the caller
  [base.ts](consumers/base.ts); `run` runs the caller on Node.
- **lean**: `translate` runs rust2-lean, a `cargo check` of moq-net that translates the route
  algebra and what it reaches. `check modules` builds the translated Lean library with Lake.
  `run` runs [Base.lean](consumers/Base.lean).

## Results

Measured 2026-11-28 and 29 on a 24-thread x86_64 Linux host shared with other agents, at a
load average of 10 to 35, so a gap under about 30% is noise. The runs before and after were
sequential, not interleaved, at different loads; each cell is a median over the warm rounds
(3 before, 2 or 3 after), in wall seconds.

Every driver ran `cargo clean -p` on the analyzed package before its check, so cargo
recompiled it from nothing on every run, and a clean deletes its incremental state. Now the
driver checks first and cleans only when cargo found the package fresh and never ran the
wrapper (`driver/src/cargo.rs`), so an edit recompiles the package from its incremental
state. Before (rust2 `d93f9199`) and after, both with `--incremental`; the last column adds
`--lean-reuse`, which at the time modeled a consumer's `lake` build:

| route | edit | translate before | translate after | total before | total after | total after, reused |
|---|---|---|---|---|---|---|
| ts | body | 9.3 | 5.5 | 9.7 | 6.3 | |
| ts | sig | 9.1 | 5.3 | 9.5 | 5.9 | |
| lean | body | 7.2 | 1.7 | 11.6 | 6.3 | 2.6 |
| lean | sig | 10.1 | 1.6 | 15.7 | 5.2 | 2.5 |

CPU time follows the wall time within a second in every cell but the cold ones.

- **lean**: translation is 4 times sooner and equals a clean one's after every edit. The
  rest is Lean: every run checks `Rust.lean`, the runtime, which no edit changes, for 2 to 4 s,
  and the three translated modules for about 1.2 s; checking only what changed leaves
  `MoqNet.lean`'s 0.6 s.
- **ts**: 1.5 times sooner. Of the 6.3 s, translation is 5.5 and `tsc` and Node under 1.
  A plain `cargo check` of moq-net after the body edit takes 1.4 s incrementally and 5.2 s
  without, so rust2-ts's own work, lowering, writing, and its `tsc` check of the output,
  is about 4 s of the translation and what sets the time now.
- **On a host whose cargo config turns incremental compilation off**, before rust2-ts and
  rust2-lean set `CARGO_INCREMENTAL=1` themselves, nothing changed: a body edit's translation
  took 10.2 s (ts) and 4.8 s (lean), in one round. Now, without `--incremental` on that host,
  2 rounds verified against a clean translation: ts's body edit takes 4.1 s, translation 3.7,
  and lean's translation 1.7.
- **null**: a rerun with nothing changed costs what it did, as cargo finds the package fresh,
  so the driver cleans it and checks again: 6.2 s of translation for lean.
- **Cold**: 13 to 26 s for the translators, most of it compiling moq-net's dependencies. Both
  run as every crate's `RUSTC_WRAPPER`, so mbx serves none of them.

The FFI route in the dev profile with `--incremental`, its second round alone, before the
export reused its bindings:

| edit | standin | export | build | link | total |
|---|---|---|---|---|---|
| null | 0.1 | 9.4 | 0.3 | 3.8 | 13.6 |
| body | 0.2 | 14.1 | 11.3 | 6.3 | 31.8 |
| sig | 0.1 | 12.4 | 12.9 | 3.6 | 29.0 |

- **export**: rust2-ffi wrote every language's binding and the glue crate on every export, which
  a C caller does not read. On a null export, under load, collecting the API took 3.3 s, then
  laying out the C ABI 1.2 s, generating the bindings 4.3 s (Node 1.2, Dart 1.0, React Native
  0.9, the rest under 0.4 each), and writing them 0.4. A body edit changes none of what they
  are generated from but spans, so an export whose inputs are the last one's now checks the files
  it recorded and writes only `api.json` ([rust2-ffi](../../ffi/README.md)). Interleaved over
  4 rounds of the body edit, the facade's compile, which collects and writes, fell from 6.5 to
  7.2 s to 2.2 to 3.1 s, and the export's CPU time from 16.0 to 10.6 s (medians). A signature
  edit still generates every binding. `--verify` held for 2 rounds of every edit.
- **build**: the glue's dev build recompiles moq-net and every moq crate above it, a second
  compilation of the same sources the export checked, with other flags, so no artifact is
  shared: the check emits metadata alone, under the release profile, with
  `-Zalways-encode-mir -Coverflow-checks=on -Zmir-opt-level=1`, which its leaf proofs need and
  only the exporter's nightly takes, while the glue builds code with the rustc cargo resolved,
  in the caller's profile, where a release build must not take overflow checks. Each
  build writes a 417 MB `libmoq.a` and links a 137 MB `libmoq.so`.
- **link**: linking the C caller against the dev `libmoq.a`, full debug info, takes 3.6 s on
  every edit, and 0.7 s against `ffi-release`'s.
- **The 150 s builds**: a glue build that took minutes of wall time on 15 to 50 CPU seconds,
  in this and earlier runs, waited in mbx's scheduler, which every cargo on the host shares:
  it logged 89.8 s of waiting before admitting one body edit's moq-net, and in the hour of these
  runs gated compiles 38 times on the host's memory pressure, 616 s in all, and 4 times on
  available memory. On a shared host the export's wall time waits there too, so CPU time is the
  measure. Even CPU time moved between those sequential runs: the signature edit's export, which
  reuses nothing, took about 10 CPU s less after the change than before, so only the
  interleaved comparison above isolates it.
- The driver change does not move it: its analyzed package is the facade, which an edit
  recompiles anyway.

`ffi-release`, one round at rust2 `b748552b`, at a load of 14 to 38: the glue's build, fat LTO
in one codegen unit, takes 260 to 420 s wall on 316 to 354 CPU s after every edit, and 253 s
cold with mbx's cache warm; the export 75 to 170 s wall on 28 to 31 CPU s, its wait in mbx's
scheduler; the link 0.7 s. The build sets the time to a release caller.

### The export's generation

Measured 2026-11-30 on a 15-core arm64 macOS host shared with other agents, timing each step
inside the facade's compile from a replay of its rustc invocation, so mbx's scheduler and
cargo are out of it. An export that reuses nothing, as after a signature edit, before (rust2
`c34b2116`, 5 runs) and after (8 runs, the fastest 2 under `quest gate`), in wall seconds,
the ranges as wide as the host's load moved them:

| step | before | after |
|---|---|---|
| collecting the API | 2.7 to 9.2 | 1.9 to 7.2 |
| laying out the C ABI | 3.1 to 5.5 | 0.02 to 0.1 |
| generating the bindings | 4.9 to 7.8 | 0.7 to 1.8 |
| hashing and writing them | 0.2 to 0.7 | 0.1 to 0.7 |

- **The C ABI**: each round of renaming clashes looked an owner up by name by making every
  type's C name afresh, thousands of times. A round now makes each name once. moq's export
  writes the same files.
- **Generating**: each language's binding is generated on a thread of its own, a share of the
  web modules' JavaScript a thread, and the index of what a doc link names once an ABI rather
  than once a file. Node and React Native fell from 0.9 to 4.2 s each to 0.1 to 0.3 s. Dart's
  binding, which then set the step at 0.7 to 0.9 s, removed each unused constructor with a
  `str::replace` over all of its types' code, 64% of its time; it now marks each and removes
  them in one pass, 0.3 to 0.4 s. moq's export writes the same files.
- **Collecting** sets the export's own time on every edit now, a body edit included: most of
  it is the trait solver, under `Collector::define`, `methods`, and `infer`.

The glue's dev build after a body edit, one round each on that host: 12.6 CPU s, and 9.0 CPU s
built as the archive alone (`cargo rustc --crate-type staticlib`), which a C caller links;
with `CARGO_PROFILE_DEV_DEBUG=line-tables-only` the archive grew from 312 to 542 MB and the
build took no less. One round is within this host's noise.

### rust2-ts's translation

The same host, a replay of moq-net's check after the body edit under `quest gate`: rustc's
analysis takes 0.2 to 0.9 s, lowering 1.4 s, writing under 0.1 s, and the `tsc` check 0.2 to
0.4 s. Before write reuse, both rounds read every body of moq-net for what it writes,
0.4 to 0.5 s a round, 60% of lowering. Reaching and lowering what the roots reach takes
0.1 s a round. Most of the read time went to tracing what each write fills (`Trace::fresh`)
and repeatedly finding each written type's inline parts (`BodyWrites::parts`).

On 2026-12-01, the translator kept the write facts across rounds, scanned only newly
reached bodies, and cached each written type's inline parts within its body. New bodies
or generic arguments clear the cached answers about which types are written.

`--route ts --rounds 3 --incremental` before (`7d8cecd1`) and after, on a shared 15-core
arm64 macOS host with mbx 1.31.0. Both runs used the local cache and `scheduler.tests = false`,
with the scheduler and pressure admission enabled and priority `low`. Median seconds:

| edit | translate wall before → after | translate CPU before → after | total wall before → after | total CPU before → after |
|---|---|---|---|---|
| body | 9.56 → 3.75 | 4.84 → 3.41 | 10.10 → 4.28 | 5.73 → 4.40 |
| sig | 9.00 → 4.12 | 4.75 → 3.79 | 9.55 → 4.57 | 5.61 → 4.69 |

The runs were sequential, with median translation load about 18 to 19 before and 12
after. The wall-time differences include host contention. Translation still sets the
time, with the caller's type check and run together taking about half a wall second.

Replaying each edit's captured moq-net rustc invocation directly took cargo and mbx
admission out of the measurement. Over three paired replays in alternating order, median
CPU seconds fell from 3.72 to 3.41 for the body edit and from 3.72 to 3.42 for the signature
edit, about 8% each. Both translators wrote byte-identical TypeScript and source maps for
both edits.

### Lean module checks and native replay

Measured on a shared x86_64 Linux host on 2026-12-02, one warm round with
`--incremental`. The baseline checked all four modules after every edit. Lake rebuilt
only MoqNet for the body and signature edits, and only Kio for the dependency edit.
The measurements were sequential and host contention varied. Seconds from edit to caller:

| Edit | Before | With Lake | Translation with Lake | Module check with Lake |
|---|---:|---:|---:|---:|
| Body | 10.45 | 3.37 | 2.13 | 1.00 |
| Signature | 10.35 | 3.30 | 2.07 | 1.04 |
| Dependency | | 2.81 | 2.09 | 0.54 |

The warm outputs matched clean translations for all seven scenarios, including reversing
each edit. Native Rust and Lean agreed for every call. Translation now sets the time.

The table predates the benchmark's Cargo path override for the pinned Git kio. With that
override, Cargo treats kio as a local crate throughout the run. A separate verified run
took 4.49 s for the body edit, 7.46 s for the signature edit and 2.89 s for the dependency
edit. When moq already includes kio in its workspace, the benchmark edits it in place.

On the same host, the warm `just driver lean-moq` comparison took 43.53 s before and
14.70 s with Lake. Checking the four Lean modules took 16 s before. Lake reused the
modules and the native replay executable in 1 s. Replaying the 100,000 native cases and
4,317 recorded algebra calls fell from 15 s to 1 s, with zero mismatches. Generating the
native outcomes in moq-net's tests took 2 s on both warm runs, and translation took
10 s on both. With an empty Lake build directory, building the executable took 21 s.

### TypeScript after write reuse

On the same Linux host, elapsed times inside moq-net's rustc callback for one body and
one signature edit were 1.66 and 1.60 s in rustc analysis, 2.74 and 2.93 s in lowering,
0.06 and 0.04 s writing output, and 0.65 and 0.37 s checking it with `tsc`. Lowering
was the largest measured stage inside the callback. The whole translation took 15.38
and 16.02 s wall (9.50 and 6.94 CPU), including Cargo, rustc outside the callback,
and time waiting on the shared host. Both edits matched clean output and native Rust.

### What an edit recompiles, and the translator's own build

On 2026-12-03, on the shared x86_64 Linux host at a load of 11 to 36, one round each:

- **The dev glue build after a body edit** recompiled moq-net and every crate above it,
  qmux, moq-tokio, hang, moq-json, moq-loc, moq-mux, the facade and the glue, each for 15
  to 35 s of overlapping wall time. `mbx explain --last` names moq-net's new `.rmeta` as
  every dependent's only changed input. A private body edit still changes that metadata,
  as it holds each source file's hash and the spans in it, and rustc recompiles a crate's
  dependents whenever it changes. Upstream work on relinking without rebuilding is
  [rust-lang/rust#151265](https://github.com/rust-lang/rust/issues/151265).
- **The TypeScript translation after a body edit**, sampled with `perf` (no call graphs on
  this host): rustc's own work was 44% of the samples, rust2-ts's 17%, `tsc` 16%, cargo 10%
  and libc 7%. The benchmark then ran rust2-ts through `just ts run`, an unoptimized dev
  build, while the flake's package, which consumers run, builds it for release. Over three
  body edits and their reversals each, sequentially, both run through `cargo run`, the translation's median CPU time fell
  from 5.97 to 4.60 s after the body edit and from 6.53 to 5.31 s after the reversal with
  a release build, which the benchmark now times. Lowering's 2.74 s above was measured on
  the unoptimized build.

### The static C caller

On the same Linux host, linking the same 394 MiB debug archive and running the same C
caller in GNU ld, LLD, LLD, GNU ld order took 7.59, 0.57, 0.55 and 7.37 s for the link.
All four executables printed 3. The C route selects `staticlib` with `cargo rustc` and
uses the LLD shipped in the native Linux Rust toolchain.

Before these changes the dev body and signature routes took 62.92 and 68.96 s. The
largest stage in both was the glue build at 28.85 and 38.15 s, followed by the export at
26.13 and 23.04 s. The C link took 7.64 s in each. In the release body edit the total fell
from 321.88 to 306.50 s. Building the glue took 296.71 and 284.41 s respectively and
linking the caller took 3.22 and 0.20 s. These are single rounds on a shared host. Fat LTO
still determines release latency.

With mbx 1.31.0 learned incremental compilation enabled, strict verification found stale
source lengths in `api.json` after a dev null edit and a release body reversal. rustc
copies a crate's last metadata when the queries it encodes are unchanged, but reads the
source files its spans point into without tracking them. An edit that keeps every item's
line and column, such as a comment, therefore keeps the old file's length, hash and byte
offsets. Each benchmark edit appends a comment, so a compile whose previous session had
the same tokens meets it. Every rust2
driver now records the local sources beside each crate's incremental session, and stops
a compile that would reuse metadata from different sources. It then discards that
session and compiles the crate again ([`driver/src/metadata.rs`](../../driver/src/metadata.rs)).
On the same Linux host, an export after growing and then shortening a trailing comment in
`moq-net/src/stats.rs` recorded the previous length, 125273 bytes for a 125229-byte file,
before the change, and matched the clean export after it. In one round each, the repeated
compile made that export about 17 CPU seconds slower than the stale one. [Reproduction and controls](https://github.com/kixel-ai/rust2/issues/1248)

### Incremental checks under mbx, and the release glue

On 2026-12-03, on the shared x86_64 Linux host, mbx 1.31.0.

- **TypeScript.** mbx's Cargo shim forces `CARGO_INCREMENTAL=0` and keeps incremental state
  itself, only for the compiles it caches, and rust2-ts runs every crate as cargo's
  `RUSTC_WRAPPER`, which mbx does not cache. Its own `CARGO_INCREMENTAL=1` therefore did
  nothing on a host with mbx: moq-net's incremental directory stayed empty and its self-profile
  ran every `typeck` and `mir_borrowck` afresh after each edit. A check that wraps every crate
  now also sets `MBX_INCREMENTAL=1` unless the caller did, which hands the choice back to
  cargo ([`driver/src/cargo.rs`](../../driver/src/cargo.rs)). `--route ts --rounds 3 --verify`
  before, at loads of 23 to 37, and after, at 10 to 18, medians:

  | edit | translate CPU before → after | translate wall before → after | total wall before → after |
  |---|---|---|---|
  | body | 9.24 → 4.43 | 10.96 → 3.73 | 11.66 → 4.44 |
  | sig | 13.05 → 5.17 | 20.79 → 4.00 | 22.73 → 4.75 |

  A self-profile of moq-net's compile after a signature edit, after the change: lowering took
  0.76 s, 0.49 s of it rust2-ts's own work. Macro expansion, HIR lowering, name resolution
  and metadata, which rustc's incremental compilation does not skip, took about 1.6 s, and
  loading and saving the dependency graph 0.3 s. `tsc` and Node take under a second.
- **The dev C route.** mbx gives a crate outside the consumer's workspace its own incremental
  state after three consecutive misses with changed sources, so a benchmark round's first
  edits compile moq-net and its dependents from nothing in both the export's check and the
  glue build. One `--route ffi-dev` round, at loads of 7 to 44, took 29.9 CPU s to export and
  51.2 to build after the body edit. Once mbx had switched, both stages counted seven and nine
  `incremental` compiles, and four edits in a row took 11 to 21 CPU s to export and 11 to 24
  to build. Handing incremental compilation to cargo in the export's check, with
  `MBX_INCREMENTAL=1` and `CARGO_PROFILE_RELEASE_INCREMENTAL=true`, turned mbx's switch off
  and cargo's never on, and the export took 27 to 35 CPU s. The glue build still recompiles
  moq-net and every crate above it, as above.
- **The release glue.** A self-profile of the glue crate's fat-LTO build, the last crate every
  edit recompiles: 76 s optimizing its own codegen unit,
  108 s optimizing the merged module and 133 s generating its code, each on one thread, for
  367 s wall and 340 CPU s. The glue with 16 codegen units took 397 s wall and 351 CPU s, as
  fat LTO still optimizes and generates one merged module, and grew `libmoq.a` from 87.5 to
  91.6 MB. A cold release build, moq's dependencies from mbx's local cache, took 540 s.
- The benchmark copies each translator it builds out of its target directory, which mbx
  collected during one run here when its disk ran short, removing `rust2-ffi` mid-run.

### The export's collection

On 2026-12-03, on the same host, timing each step of the facade's compile after a body edit,
with mbx's learned incremental already on: the export took 10.9 CPU s. The facade's own
compile was about a third of its samples, collection 3.8 s of it, and checking moq-net
and the crates above it most of the rest. Collection runs 9 passes, each from nothing: the
walk reached 42 more types after the first, then 62, 73, 77, 79 and 81 in all, and the last
two passes followed 52 and 53 objects no export returns. The first pass took 1.4 s, 0.65 s
of it declaring the types and 0.57 s defining them; each later pass took 0.25 to 0.37 s,
0.14 to 0.17 s inferring instances and 0.1 to 0.2 s defining. Rustc's trait solver was about
a quarter of the facade's samples and rust2-ffi's own code another quarter, spread over many
functions; `perf` records no call graphs on this host.

### Collection's trait answers, and what an edit still recompiles

On 2026-12-04, on the same host.

- **Collection.** Every pass asks the trait solver the same questions of the same API: about
  90,000 `type_implements_trait` and 164,000 `predicate_must_hold_modulo_regions` calls each.
  Collection now keeps each answer, keyed by its typing environment and trait reference or
  clause, none of which holds an inference variable, across passes
  ([`ffi/extract/src/collect.rs`](../../ffi/extract/src/collect.rs)). Collection went from 4.1 to 4.6 s down
  to 3.35 to 3.7 s, and each later pass from about 0.34 to 0.24 s. The first pass, which asks
  every question, stays at about 1.5 s. Exporting moq with the same sources, alternating the
  two exporters four times each after one settling run: 6.9 to 8.5 CPU s before and 5.4 to
  5.9 after, medians 7.5 and 5.9. The export of moq is byte-identical, across all 3906 files.
- **The dev C route.** `--route ffi-dev --rounds 3 --verify`, at loads of 4 to 35: the
  third round, with mbx's learned incremental compiles on, took 14.0 CPU s to export, 15.2
  to build and 2.3 to link after a body edit. Before the change, its third round took 13.6,
  16.4 and 2.3. The first two rounds still carry mbx's switch to incremental compiles, so
  their medians move by more than the change does.
- **The glue build.** `-Ztime-passes` of the glue crate after a body edit: 8.0 s of the
  build's 24.4 CPU s, spread over codegen (1.9 s), linking (1.1 s), the monomorphization
  walk (1.0 s), macro expansion (0.9 s), saving the dependency graph (0.8 s) and partitioning
  symbols (0.8 s). The rest is moq-net and every crate above it. Each source edit changes
  moq-net's SVH, which this nightly hashes from the encoded metadata, its source files
  included, and the crate's HIR. Every crate above it then rebuilds, in the export's check as well as the glue
  ([rust-lang/rust#151265](https://github.com/rust-lang/rust/issues/151265)).
- **Stale metadata before the session loads.** After a comment-only edit, the export took 31
  to 35 CPU s, of which the stale first compile that the late check discards took 2.3 to
  4.9 s. That first compile is all that checking before the session loads could save. Rustc
  1.102's `load_dep_graph` reads the newest finalized session in place, and any missing work
  product discards the whole session, so an early check can only throw the session away, as
  the late check does. An early check also cannot tell from the sources alone whether rustc
  would reuse the metadata. Retrying incrementally after the late check, instead of from
  nothing, took 23 to 29 CPU s, but its metadata's SVH, bytes 24 to 39, differed from a clean
  compile's, because the SVH also hashes the HIR.

### Collection's passes, and what a no-change export spends

On 2026-12-04, on the same host, exporting moq with unchanged sources, so only the facade
recompiles.

- **Collection's passes.** Timing each step of each of collection's 9 passes: the first took
  1.5 to 1.6 s, about 1.2 s of it the trait solver's first answers to some 13,100
  questions. Of the 14,700 that collection asks in all, about 11,900 stay distinct apart
  from their typing environments, against those 13,100 first answers. Most ask whether a type is a `Future` (2,640), an `Iterator` (1,740), `Send`,
  `Clone`, or `Copy`, or implements each trait an export derives. Each later pass took about
  0.21 s: 0.12 s inferring instances, 0.07 s defining, mostly mapping methods, and 0.015 s
  declaring. Of inference's 0.12 s, 0.055 s went to the types each signature spells, which
  compared every type a signature names, and each type inside it, to the foreign future,
  payload future, and payload types, building and interning all three anew at each
  comparison. Collection now builds them once ([`ffi/extract/src/collect.rs`](../../ffi/extract/src/collect.rs)),
  and inference takes about 0.07 s of each later pass, 0.17 s of the first (was 0.24 s): about 0.5 s
  less per export. The export of moq is byte-identical, across all 3908 files. Alternating
  the two exporters five times each, at loads of 15 to 37: medians of 6.3 CPU s before and
  5.0 after, too noisy to state more than the steps' timings do.
- **What folding the later passes could save.** Six of the 8 later passes each walk a few
  more types a signature named that the root does not reach (42, 20, 11, 4, 2, and 2), and
  the last two leave out objects no export returns. Folding the reached types into the
  running pass could save at most those six passes, about 1 CPU s now. The order the passes
  reach types in is the order the export lists them in.
- **The rest of the export.** A `perf` profile of one such export, about 7.5 CPU s: rustc,
  the facade's check with collection, 63% of the samples; cargo 20%, about 1.5 s; and mbx
  15%, about 1.1 s, with every dependency already fresh.
