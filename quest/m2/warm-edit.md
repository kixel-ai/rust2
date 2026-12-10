# [S] Run a changed moq function sooner

## Goal

Measure from a warm moq-net body edit until moq-relay exercises the changed
behavior. Aim for 100× over warm Cargo for both sync and async edits under the
[performance plan](/quest/README.md#plan).
Finish at 100× or after shipping the worthwhile gain and recording what
still sets the edit-to-run time for each kind of edit.

## Plan

The [build benchmark](/bench/build/README.md#edit-to-run) times each body edit until
moq-relay runs it and counts wrong results. Measured on 2026-11-29: warm Cargo takes
5.2 s for the sync edit and 6.0 s for the async one, 31 ms of it moq-relay reaching the
edit, so 100× leaves about 25 ms to compile it. Compiling and linking set the rest: an
early cutoff of the dependents saves at most 2.4× ([fork ledger](/quest/m4/fork.md)),
so only compiling the changed functions alone, as Blaze does, can get there.
It does not on moq today: Blaze at `d4f6027`, named ra-jit until its 2026-10-24 rename,
hands every async edit to cargo and links a relay that never runs the sync edit,
and current Blaze builds no moq-relay at all.

Decided 2026-11-29 by the `/quest-run` coordinator while the maintainer was away, open to
the maintainer at review: wait on Blaze, the one candidate that compiles only the changed
functions, with no daemon (rejected: prototyping function-level patching on stock rustc in
rust2, an XL compiler project; closing the quest at the measured baseline). (Superseded
2026-12-09 by the maintainer in [vango](/quest/m1/vango/README.md): active `m1` work now
evaluates open-source [DioxusLabs/rustd](/quest/m1/vango/rustd-spike.md) and prototypes
stock-`rustc` dirty-CGU and 1-function overlay ELF splicing in
[elf-splicing](/quest/m1/vango/elf-splicing.md), while this quest remains the Blaze wait.)

Decided 2026-11-29 (maintainer, /quest-run): ✅ file nothing at indexable-inc/blaze for now
(rejected: file the moq-relay build blockers and the hang; file only the build blockers).
The hang was seen on pre-rename `d4f6027` and cannot be checked on current Blaze, which
builds no moq-relay; recheck both once a release does.

What remains, once a Blaze release builds moq-relay on x86-64 Linux: add it as a benchmark
variant against Cargo on Blaze's own rustc, with the sync and async body edits and their
exercise, and record the result beside the measurements above. Append any new `rustc`-fork
evidence to [the rustc fork ledger](/quest/m4/fork.md)'s `Reasons to fork rustc`.
The [relink quest](/quest/m3/relink.md) owns testing the upstream flags when they land.

## Waiting

- indexable-inc/blaze: a release builds moq-relay on x86-64 Linux, the benchmark runner's platform, at the benchmark's moq pin. Check that the newest [release](https://github.com/indexable-inc/blaze/releases) ships an `x86_64-unknown-linux-gnu` archive, then run its `blaze build -p moq-relay` in the pinned moq checkout and see it exit 0.

## Related

- [Spike DioxusLabs/rustd on moq-relay, kla, and rust2](/quest/m1/vango/rustd-spike.md) - active m1 evaluation of an open-source MIT/Apache-2.0 per-function daemon + binary splicer shipping Linux x86-64 builds while Blaze remains waited on
- [ELF CGU and surgical overlay splicing and early cutoff in vango](/quest/m1/vango/elf-splicing.md) - active m1 stock-`rustc` CGU and 1-function surgical overlay ELF splicer targeting 60x to 100x edit-to-run on `moq-relay` with full `rustc` parity
- [mir-vm epic](/quest/m2/mir-vm/README.md) - complementary m2 direct MIR VM and safe no-borrowck tier plugging into `vango` for agentic edit-to-test-verdict CPU on pure/sync crates and hub edits
