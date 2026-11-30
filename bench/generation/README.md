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

Run it in the dev shell after `mbx setup`, under `quest gate` on a shared host; the Lean route
takes `lean` from `nix develop .#lean` itself. Each route works on its own moq worktree in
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

Each consumer prints the edited function's result for fixed inputs, and the run fails unless
it prints the value worked out by hand from the edited Rust: `active_broadcasts` of 5 started and 2 ended is 3, and 4
after the body edit; `zigzag(-2)` is 3, and 2 after it flips the low bit; `debounce` of one
second is 32 hops of it, and 33 after it adds one. After `sig`, a caller of the old
signature must fail to compile or check. Every edit but `null` also appends a comment no
earlier run wrote to the edited file, so no compiler cache serves a state an earlier round
built. The runs use mbx's local store alone, with its remote unset.

`--incremental` sets `CARGO_INCREMENTAL=1`, cargo's own default for the workspace and path
crates an edit touches, which a host's cargo config may turn off, as the maintainer's
dotfiles do (`build.incremental = false`, for mbx). rust2-ts and rust2-lean set it for their
own check unless the caller did, so it changes only the FFI route and the translators'
before rows. `--lean-reuse` checks only the Lean modules
whose source or imports changed, as `lake` would. `--verify` fails a warm run of a translator
whose output differs from a translation from an emptied target directory, or on the FFI
routes, a warm export whose files, the glue's build aside, differ from a fresh export's into an
empty directory, from an emptied target directory.

## Stages

- **ffi**: `standin` writes the facade; `export` runs rust2-ffi, a `cargo check` of the
  facade and the moq crates it reaches, then every language's binding and the glue crate,
  unless the last export's are still those of the same inputs;
  `build` builds the glue in the route's profile (`ffi-dev` or `ffi-release`); `link` links
  [base.c](consumers/base.c) against its `libmoq.a`; `run` runs it.
- **ts**: `translate` runs rust2-ts, a `cargo check` of moq-net that translates its codec
  and type-checks the output with `tsc` itself; `tsc` checks the output with the caller
  [base.ts](consumers/base.ts); `run` runs the caller on Node.
- **lean**: `translate` runs rust2-lean, a `cargo check` of moq-net that translates the route
  algebra and what it reaches; `check <module>` compiles each module to its `.olean`;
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
`--lean-reuse`, which a consumer's `lake` build would do and `just driver lean-moq` does not:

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

Not measured: the replay of native outcomes `just driver lean-moq` adds, a `cargo test` of
moq-net.
