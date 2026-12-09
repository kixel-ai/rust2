# m1: consumers waiting

## Goal

The work moq is waiting on: the exporter that replaces the UniFFI generator forks moq
builds its bindings with today, [web](/quest/m1/web/README.md) for the web runtime, Worker proxy, TS/DevTools ergonomics, and WASM spikes, [ts-simplify](/quest/m1/ts-simplify/README.md) for moq's DOM/orchestration layer over `@rust2/std`, [rust2-release](/release/README.md), [vango](/quest/m1/vango/README.md) for fleet build/test speed over stock `rustc` and high-leverage compilation spikes, and the end of CodSpeed in moq, rind, and here.

## Plan

Decided with the maintainer on 2026-10-25, from the
[spike](https://github.com/kixel-ai/rust2/pull/41): the [exporter](/ffi/README.md), which
turns a crate's `pub` API into bindings with no attributes, replaces the UniFFI fork,
whose feature quests were folded into the exporter's.

Decided 2026-11-02 (maintainer, moq's /quest-unblock): the fork is not published to crates.io. moq skips it and switches straight to the exporter ([moq's switch](https://github.com/moq-dev/moq/blob/main/quest/m3/ffi-exporter.md)), so publishing would only commit permanent `rust2-*` names to code already slated for retirement. moq keeps its own pinned generator forks until the exporter is ready.

Decided with the maintainer on 2026-11-09, in the quest audit: ✅ the fork is deleted now,
since moq never builds on it and its only consumers here were the binding benchmark's
baseline and nightly jobs. Rejected: keeping it until moq switches; keeping it as is.

Decided with the maintainer on 2026-11-12, in the quest audit: ✅ exporter work that
changes no generated API is its own epic, so it does not
hold moq's pin open; the epic retired on 2026-11-16 once its children landed. Rejected: keeping it in the exporter's epic.

Decided with the maintainer on 2026-11-18, in the per-language audit of the exporter's
bindings and the translators: ✅ its findings join m1 where moq's switch uses them. Breaking
changes were children of the exporter epic and landed as
soon as possible; the rest are the speed (landed), rule cost (landed), and
packaging (landed) epics, and the fixes and additions at this
milestone's top. Rejected: packaging in m2.

Decided 2026-11-25 (maintainer, `/quest-plan` in rust2): ✅ [removing CodSpeed](/quest/m1/codspeed/README.md),
service, app, and code, joins m1, since moq's and rind's rewrites to `#[bench]` wait on its
paired timing. Rejected: m2 beside the harness epic.

Decided 2026-11-28 (maintainer, `/quest-plan` in rust2): ✅ shrinking rust2-ffi binding packages ([sizes](/bench/ffi/README.md#package-sizes))
joins m1, since moq is waiting on `rust2-ffi` for its binding switch and Maven Central releases
already hit Central's monthly limit (rust2's `moq` stand-in Maven package is ~216 MB and React Native
is 201 MB on nightly `46160797506`). Rejected: Kotlin/Maven only; dropping the work.

Decided 2026-11-29 (maintainer, `/quest-plan` in rust2): ✅ the [rs.* std wrapper and multi-package export spikes](/quest/m1/ffi-rs/README.md)
join m1, with implementation quests gated on the spike reports, so `moq` can decide before cutting its
first `rust2-ffi` public API whether to adopt `rs.*` wrappers (superseding [kixel-ai/rust2#1112](https://github.com/kixel-ai/rust2/pull/1112)'s `future-mut-value`)
and split `moq-ffi` into separate packages (`moq-net`, `moq-video`, `moq-audio`). Rejected: everything in m2; spikes and full implementation both in m1; `rs.*` only; multi-package only; drop.

Decided 2026-12-02 (maintainer, `/quest-plan` in rust2): ✅ [rust2-release](/release/README.md)
joins m1, replacing `release-plz` for `moq` and the rest of the fleet with shared-build `cargo-semver-checks`,
shared-minor/independent-patch groups, OIDC publishing, zero Release PRs for patches (direct App push on `stable`),
one gated Release PR on `stable` for minor/major cuts (with `quest` generating `MIGRATE.md` from `plan --json` and
per-crate `CHANGELOG.md` deleted). Cross-repo adoption is tracked in [kixel-ai/quest#1296](https://github.com/kixel-ai/quest/issues/1296)
and [moq-dev/moq#10400](https://github.com/moq-dev/moq/issues/10400) after `quest`'s `rind` stable-branch spike lands.
Rejected: building in `quest` in TypeScript; keeping stock `release-plz`; blocking `quest`'s `rind` spike; deferring to m3; drop.
Superseded 2026-12-05 (agent, maintainer-authorized `/quest-plan` of release cutting, following [kixel-ai/quest#1376](https://github.com/kixel-ai/quest/pull/1376)): every bump, breaking ones included, publishes by the direct push to `release`, with no Release PR; merging the promotion is the human gate, and `plan --candidate` previews it.
Superseded 2026-12-07 (maintainer, `/quest-plan` in `rust2`): release-flows (now [`rust2-release run` and `verify`](/release/README.md#run)) replaces direct App-bypass pushes with three per-crate PR flows (`fix` auto-merged, `additive` and `breaking`/`new` manual-merge per independent unit) plus per-crate `[workspace.metadata.release].policy` enforcement.

Decided 2026-12-03 (maintainer, `/quest-plan` in rust2): ✅ [runtime-checked references and lazy iterators](/quest/m1/ffi-refs/README.md) join m1 as a spike-first epic replacing `quest/m1/ffi-iterator-laziness.md` (closed [kixel-ai/rust2#1282](https://github.com/kixel-ai/rust2/pull/1282) and [kixel-ai/rust2#1314](https://github.com/kixel-ai/rust2/issues/1314)), alongside [the `borrow_arc` fix](https://github.com/kixel-ai/rust2/pull/1320) in m0 for the pre-existing published `!Sync`-lender data race on `main`. Rejected: keeping PR #1282's pull handles and `collect()`; implementing `Ref<T>`/`RefMut<T>` without a spike; drop.

Decided 2026-12-04 (maintainer, `/quest-plan` in rust2, following the codebase audit): ✅ [split rust2-ffi into stable per-language crates over rust2-ir](/quest/m1/ffi-split/README.md) joins m1 (with short names `rust2-py`, `rust2-kt`, `rust2-cs`, `rust2-cpp`, `rust2-swift`, `rust2-go`, `rust2-dart`, and separate `rust2-wasm`/`rust2-node`/`rust2-rn` over `rust2-js`, deleting the parked `go/` translator so Go FFI takes `rust2-go`), alongside always emitting status on handle-taking functions, ffi agent hardening, kla hardening (breaking `0.x` default deadlock checks), [Nix/toolchain decoupling](/README.md#development), and the `m0` soundness and `rust2-release` planner fixes. Rejected: keeping `ffi/` as a single nightly monolith; keeping `go/` as `rust2-go` or renaming it; one combined `rust2-js` crate; deferring the split until after `ffi-refs`.

Decided 2026-12-04 (maintainer, `/quest-plan` in rust2): ✅ [per-language native surfaces](/quest/m1/ffi-native-surfaces/README.md) join m1 across all eight binding languages (targeting latest stable language features with zero experimental flags while preserving Unity C# 9, C11, and React Native JSI floors, dropping C++17 and C++20 for a C++23 floor, superseding [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s `.as_ref()`/`.as_mut()` rule for owned object handles via single-signature mechanisms while keeping strict value-type `.as_ref()`/`.as_mut()`, adding native/scoped borrows and zero-`as` TypeScript 7.0 safety features plus a `no-floating-disposable` lint rule), and [ts-simplify](/quest/m1/ts-simplify/README.md) moves from m2 to m1 as an explicit exception to the 2026-11-09 gate rule so `moq` can evaluate and adopt the simplified `rust2-ts` DOM/orchestration surface first over `@rust2/std` (while `rust2-wasm` remains `moq`'s browser route for compute/`unsafe` crates and the baseline in [the WASM gate](/quest/m2/wasm/README.md)), alongside a quarterly TypeScript ecosystem watch in [ts-ecosystem-watch](/quest/m3/ts-ecosystem-watch.md) (rejected: deferring per-language surfaces to m2; keeping C++17/C++20 fallbacks; enabling experimental compiler flags; keeping `ts-simplify` in m2).

Decided 2026-12-07 (maintainer, `/quest-plan` in rust2): ✅ [web](/quest/m1/web/README.md) joins m1 (partially superseding [rust2-wasm](/quest/m2/wasm/README.md)'s 2026-11-09 m2 placement for the new web runtime `unload()`, `+simd128`, `@rust2/std` Web Platform ergonomics, static move/alias lint, DevTools diagnostics, COOP/COEP-free `<pkg>/worker` proxy, and 2026 WASM spikes while keeping the WASM gate, `kio-timers`, and the caller-sized relinking decision in m2; rejected: putting only v1-surface TS additions in m1; putting all new web quests in m2; adopting `exnref` unwinding).
