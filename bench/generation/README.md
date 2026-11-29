# Generation benchmark

How long a Rust edit takes to reach a working consumer on each of rust2's routes:
a C caller of [rust2-ffi](../../ffi/README.md)'s export of the moq stand-in, a TypeScript
caller of [rust2-ts](../../ts/README.md)'s translation of moq-net's codec, and a Lean caller
of [rust2-lean](../../driver/lean/README.md)'s translation of moq-net's route algebra.

```bash
python3 -I bench/generation/run.py                                   # every route, 3 warm rounds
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
it prints what native Rust computes: `active_broadcasts` of 5 started and 2 ended is 3, and 4
after the body edit; `zigzag(-2)` is 3, and 2 after it flips the low bit; `debounce` of one
second is 32 hops of it, and 33 after it adds one. After `sig`, a caller of the old
signature must fail to compile or check. Every edit but `null` also appends a comment no
earlier run wrote to the edited file, so no compiler cache serves a state an earlier round
built. The runs use mbx's local store alone, with its remote unset.

`--incremental` sets `CARGO_INCREMENTAL=1`, cargo's own default for the workspace and path
crates an edit touches, which a host's cargo config may turn off, as the maintainer's
dotfiles do (`build.incremental = false`, for mbx). `--lean-reuse` checks only the Lean modules
whose source or imports changed, as `lake` would. `--verify` fails a warm run of a translator
whose output differs from a translation from an emptied target directory.

## Stages

- **ffi**: `standin` writes the facade; `export` runs rust2-ffi, a `cargo check` of the
  facade and the moq crates it reaches, then every language's binding and the glue crate;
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
load average of 10 to 35, so a gap under about 30% is noise; medians of 3 warm rounds (FFI's
of 2), in wall seconds.

Every driver ran `cargo clean -p` on the analyzed package before its check, so cargo
recompiled it from nothing on every run, and a clean deletes its incremental state. Now the
driver checks first and cleans only when cargo found the package fresh and never ran the
wrapper (`driver/src/cargo.rs`), so an edit recompiles the package from its incremental
state. Before (rust2 `d93f9199`) and after, both with `--incremental`, and after with
`--lean-reuse`:

| route | edit | before | after | translate before | translate after |
|---|---|---|---|---|---|
| ts | body | 9.7 | 6.3 | 9.3 | 5.5 |
| ts | sig | 9.5 | 5.9 | 9.1 | 5.3 |
| lean | body | 11.6 | 2.6 | 7.2 | 1.8 |
| lean | sig | 15.7 | 2.5 | 10.1 | 1.7 |

- **lean**: 4.4 times sooner, and its translation equals a clean one's after every edit. Of
  the 2.6 s, translation is 1.8 and checking `MoqNet.lean` 0.6. Without `--lean-reuse`, every
  run checks `Rust.lean`, the runtime, which no edit changes, for 2 to 4 s more.
- **ts**: 1.5 times sooner. Of the 6.3 s, translation is 5.5 and `tsc` and Node under 1.
  A plain `cargo check` of moq-net after the body edit takes 1.4 s incrementally and 5.2 s
  without, so rust2-ts's own work, lowering, writing, and its `tsc` check of the output,
  is about 4 s of the translation and what sets the time now.
- **Without incremental compilation**, as on a host whose cargo config turns it off, the
  change saves only the clean's own process: the package recompiles from nothing either way.
- **Cold**: 14 to 26 s for the translators, most of it compiling moq-net's dependencies, which
  mbx serves.

The FFI route in the dev profile with `--incremental`, its second round, where the first
round's builds waited for minutes at a fraction of their CPU time on the shared host:

| edit | standin | export | build | link | total |
|---|---|---|---|---|---|
| null | 0.1 | 9.4 | 0.3 | 3.8 | 13.6 |
| body | 0.2 | 14.1 | 11.3 | 6.3 | 31.8 |
| sig | 0.1 | 12.4 | 12.9 | 3.6 | 29.0 |

- **export**: a null export takes 9.6 s, of which a `--api` run, the same check writing only
  the API, takes 4.1: about 5.5 s writes every language's binding and the glue crate, which a
  C caller does not read, on every export. An edit adds moq-net's and its dependents' check.
- **build**: the glue's dev build recompiles moq-net and every moq crate above it, a second
  compilation of the same sources the export checked, with other flags.
- **link**: linking the C caller against the dev `libmoq.a` takes 3.6 s on every edit.
- The driver change does not move it: its analyzed package is the facade, which an edit
  recompiles anyway.

Not measured: `ffi-release`, whose glue build is fat LTO in one codegen unit (417 s cold in
[the binding benchmark](../ffi/README.md#build-median-from-an-emptied-target)); and the
replay of native outcomes `just driver lean-moq` adds, a `cargo test` of moq-net.
