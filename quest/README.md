# rust2 questline

## Goal

Keep the repository's living work organized as visible, versioned quests,
grouped into milestones ordered by priority.

## Plan

m0 holds urgent fixes and what every run pays for. m1 is the work with a consumer
waiting on it now: the exporter moq switches its bindings to,
[web](/quest/m1/web/README.md) (promoted to m1 on 2026-12-07 for the web runtime, Worker proxy, TypeScript ergonomics, DevTools DX, and 2026 WASM feature spikes),
[ts-simplify](/quest/m1/ts-simplify/README.md) (promoted from m2 on 2026-12-04 so moq can evaluate the simplified DOM/orchestration translator first over `@rust2/std`),
[removing CodSpeed](/quest/m1/codspeed/README.md) from moq, rind, and here,
[rust2-release](/release/README.md), the fast Rust workspace releaser replacing `release-plz`, and
[vango](/quest/m1/vango/README.md) (promoted from m2 on 2026-12-09: Cargo replacement over stock `rustc` with canonical-mount seeded incremental, ELF CGU/overlay splicing, unified test linking, affected-test selection, and a `DioxusLabs/rustd` spike). m2 is research with a named
consumer: the [rust2-wasm gate](/quest/m2/wasm/README.md) (moq's browser baseline, `kio-timers`, and caller-sized relinking decision), the TypeScript translator gate that has to beat it, [rust2-lean](/driver/lean/README.md), [mir-vm](/quest/m2/mir-vm/README.md) (direct MIR VM, safe no-borrowck tier, and hybrid native/JIT spike for `vango`), and [rust-lite](/quest/m2/rust-lite/README.md) (dev-erased collections, zero-`syn` reflection, and boundary linting). m3 holds work that waits on evidence or has no consumer yet:
upstream's build-speed levers, which the [build-speed benchmark](/bench/build/README.md)
measures, the translator's features that wait on [the gate](/quest/m2/wasm/README.md),
the binding targets planned ahead of a consumer, and what waits on moq. m4 holds long-term
research.

crabx, prebuilt Rust CLIs without a toolchain, lives in [kixel-ai/crabx](https://github.com/kixel-ai/crabx), with its quests,
and swole, the benchmark runner and harness, moved to [kixel-ai/swole](https://github.com/kixel-ai/swole) with its own.

Decided with the maintainer on 2026-11-09, in the quest audit, the goal: one Rust code
base callable from any language or framework, with no manual wrappers or annotations.
Speed ranks above API ergonomics, Rust's correctness is kept wherever the target can hold
it, and what is unsupported fails the export, not the run. The
[exporter](/ffi/README.md) is the product, WebAssembly its browser
target, the translator an experiment against that, and build speed a side track that
keeps only what costs nothing, except for the four performance quests decided below and
the 2026-12-09 build-CPU exceptions ([vango](/quest/m1/vango/README.md) and
[rust-lite](/quest/m2/rust-lite/README.md), added after profiling showed proc-macro
compilation at 15.6% of clean `moq-relay` CPU and monomorphization/unwinding dominating
fleet agentic CPU, plus [mir-vm](/quest/m2/mir-vm/README.md) for edit-to-test-verdict CPU).

Decided with the maintainer on 2026-11-30: rust2 also holds new Rust projects until each
earns its own repository, as swole and crabx did. The first is [kla](/kla/README.md), moq's
model checker for pure state machines, moved out of kio's unreleased `model` feature
(rejected: keeping it in kio; its own crate in moq).

Decided with the maintainer on 2026-11-28 for the 100× performance work:

- ✅ Cover all four workflows: [warm Rust edits](/quest/m2/warm-edit.md),
  [test verdicts](https://github.com/kixel-ai/rust2/pull/1238), [generating usable output](/quest/m2/generation-time.md),
  and [generated-code runtime](/quest/m2/frame-delivery.md). Each has a different
  consumer-visible result and its own baseline (rejected: picking just one or dropping the work).
- On a shared Linux host the six FFI fixture tests changed in the last test-verdict
  round took 1.1 s warm, down from 6.7 s. A warm driver edit still spent 182 s
  in TypeScript's tests. The other three workflows are m2 experiments with moq
  as their first consumer.
- ✅ Aim for 100× on each. Ship worthwhile smaller gains and record the measured
  remaining limit, since a common edit falling from 10 s to 0.5 s is worth delivering
  (rejected: holding every quest open until it reaches 100×).
- ✅ Prototype across compiler, cache, API, and moq boundaries where measurements justify
  it. Weigh the end-to-end gain against migration and upkeep before adopting the change
  (rejected: restricting experiments to today's toolchains and APIs). This opens build
  experiments beyond cost-free settings. A maintained compiler fork still needs the
  evidence and decision in [the fork ledger](/quest/m4/fork.md).

Decided with the maintainer on 2026-11-23, in kixel-ai/kixel.quest's `/quest-plan`
([kixel-ai/kixel.quest#113](https://github.com/kixel-ai/kixel.quest/pull/113)): benchmarking
joins the charter. rust2-bench counts benchmarks' instructions
under stock Valgrind for moq, rind, and here, replacing CodSpeed, and
a harness replaces Criterion for instruction counts,
though not yet for wall-clock timing. Decided 2026-11-25 (maintainer,
[kixel-ai/rust2#1041](https://github.com/kixel-ai/rust2/pull/1041)): both move, as swole, to
[kixel-ai/swole](https://github.com/kixel-ai/swole), which now holds their plan.

Decided with the maintainer on 2026-10-23, when rust2 was planned from moq
([moq-dev/moq#6578](https://github.com/moq-dev/moq/pull/6578)):

- One repository with three projects and one setup, copied from moq's reusable
  parts: the nix flake and direnv, just, the quest tree, and agent docs and
  hooks.
- moq is the first consumer of each project, and pins rust2 as a flake input.
- The first quest that adds a crate also adds the Cargo workspace (moq's
  workspace lints, including a reason on every suppression) and the cargo
  steps of `just check`.
