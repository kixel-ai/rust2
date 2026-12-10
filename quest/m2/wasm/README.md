# rust2-wasm: a crate's pub API in the browser

## Goal

[rust2-ffi](/ffi/README.md) exports a crate's `pub` API to WebAssembly with a generated
TypeScript binding, by the rules its other languages follow: no attributes, no config, no
wasm-bindgen, and no step after `cargo build`. The same package loads in browsers, Node,
Bun, and Deno. It is moq's browser route, and the baseline
[rust2-ts](/ts/README.md) has to beat.

What stays here once every child has merged, the gate: moq-net runs in a browser through
rust2-wasm, and one report compares the same `pub` API through rust2-wasm, through
simplified rust2-ts, and hand-written (`@moq/net`), led by the realistic DOM/Web-API
boundary pipeline in [dom-boundary-bench](/quest/m1/ts-simplify/dom-boundary-bench.md)
(with the existing codec routes as supporting measurements, and `bench/ffi`'s model cases
tracked separately in [routes](/quest/m3/ts-model/routes.md) once
[translate.md](/quest/m3/ts-model/translate.md) lands), on end-to-end latency, CPU time,
shipped bytes, and startup, in Chrome and Firefox. The maintainer decides from it whether
translation continues, and for which crates.

## Plan

The [per-item crossing spike](https://github.com/kixel-ai/rust2/pull/760) finds no clear
varint lead in Chrome, with frames and async still favoring wasm and Firefox medians
favoring wasm throughout; it recommends no backend design or priority change, since
the hand-written byte boundary and per-call task setup do not measure generated bindings.

Decided with the maintainer on 2026-11-09, in the quest audit:

- ✅ WASM ships, and TypeScript must beat it: rust2-ts is "an experiment to see if it can be
  an improvement over WASM", and wasm-bindgen "is kind of annoying to work with". This
  supersedes moq's 2026-10-12 "WASM is transitional and JS-only is the final goal"
  ([moq's quest](https://github.com/moq-dev/moq/blob/main/quest/m5/rs2ts-js.md)) and
  [the model epic](/quest/m3/ts-model/README.md)'s 2026-11-01 "the translated model is
  moq's browser route". Rejected: JS-only staying the goal, with rust2-wasm only a
  baseline; pausing rust2-ts until rust2-wasm is measured.
- ✅ Web and WASI are separate targets. [The web target](/ffi/README.md#typescript-web) calls
  web APIs directly, `performance.now` for its clock; the WASI target would serve hosts
  with no JavaScript, and [m3](/quest/m3/README.md#plan) records why none is planned.
  Rejected: one module for both.
- ✅ m2, with per-target export in m1, which landed in
  [#689](https://github.com/kixel-ai/rust2/pull/689) and
  [#700](https://github.com/kixel-ai/rust2/pull/700). Rejected: all of it in m1; all of it
  in m2. (Partially superseded 2026-12-07 by [quest/m1/web](/quest/m1/web/README.md), which
  places the new web runtime `unload()`, `+simd128`, `@rust2/std` Web Platform ergonomics,
  DevTools diagnostics, COOP/COEP-free `<pkg>/worker` proxy, and 2026 WASM feature spikes
  in `m1` while keeping this gate, `kio-timers`, and the caller-sized relinking decision in
  `m2`.)
- ✅ Until the gate reports, translator work is only what the gate needs.
  [m3](/quest/m3/README.md#plan) records what waits. (Originally this kept the model's
  remaining refusals and `routes.md` inside the gate and rejected freezing the model's work;
  the 2026-12-07 decision in [ts-model](/quest/m3/ts-model/README.md) supersedes that by
  moving both `ts-model` and `routes.md` into `m3` behind the gate, so the gate runs on
  [dom-boundary-bench](/quest/m1/ts-simplify/dom-boundary-bench.md) and the codec routes.
  Other exceptions: 2026-12-03
  [prebuilt rust2-ts releases and shared driver packaging](/quest/m2/ts-release/README.md)
  ship in m2 regardless of the gate; 2026-12-04 [ts-simplify](/quest/m1/ts-simplify/README.md)
  moves to m1 so `moq` can evaluate and adopt the simplified `rust2-ts` DOM/orchestration
  layer first over `@rust2/std`, while `rust2-wasm` remains moq's browser route for
  compute/`unsafe` crates and the gate baseline.)
  Rejected: continuing every translator quest in parallel.

Decided with the maintainer on 2026-11-12, in the quest audit:

- ✅ The gate measures what it names. The audit found the benchmark could not: every
  route was one `run(&[u8]) -> Vec<u8>` call per sample, so no handle, record, or future
  crossed and the boundary was paid once; startup was timed nowhere; and the wasm route
  was built release at `opt-level = "z"` while the translation came from the dev profile,
  with overflow checks and debug assertions on. So
  [#851](https://github.com/kixel-ai/rust2/pull/851) added a TypeScript column to
  [the binding benchmark](/bench/ffi/README.md), whose cases cross handles, records,
  objects, reads, and payloads, and [the supporting model port](/quest/m3/ts-model/routes.md)
  tracks translating those cases once `translate.md` lands (2026-12-04's
  [dom-boundary-bench](/quest/m1/ts-simplify/dom-boundary-bench.md) reframe and 2026-12-07's
  move of `routes.md` into `m3/ts-model/` supersede making `routes.md` a gate prerequisite).
  Rejected: startup and profiles only, with compute-only workloads; rewording the gate to
  what the benchmark measured.
- ✅ One TypeScript API for both routes, the translator's: a module of functions per type,
  called as `Decoder.slice(dec, 4)`, plain objects for records, an object with
  `[Symbol.dispose]` only for what drops, which in wasm is the handle, and a `Promise`
  from a root async function. `ts/README.md`'s design measured free functions, classes,
  and a class facade within noise of each other on speed, and free functions 13 to 21%
  smaller gzipped than classes on its two callers (8.3 and 7.5 KB against 9.5), since no
  bundler drops a class's unused methods; the facade was the largest. A consumer then swaps routes per
  crate with no source change. Rejected: the binding's classes for both, as the other
  languages' bindings have; a surface per route.
- Open, with no owner yet: the gate's own deliverable, moq-net running in a browser
  through rust2-wasm, needs a transport adapter over WebTransport, and the export
  [refuses](/ffi/README.md#typescript-web) a crate that calls browser APIs through
  wasm-bindgen, whose imports on `wasm32-wasip1` compile to stubs that panic rather than
  to `__wbindgen_placeholder__` imports. moq's tree plans none of it. Plan it with moq's tree before the gate's
  last child lands.

Decided with the maintainer on 2026-11-16, on
[#851](https://github.com/kixel-ai/rust2/pull/851)'s findings:

- ✅ The web target stays on `wasm32-wasip1`'s std, its WASI imports implemented in `rt.ts`
  with web APIs. This reverses the 2026-11-09 goal of a web module with nothing of WASI:
  off it, std's `Instant::now`, `SystemTime::now`, and randomness panic and its output is
  discarded, with no hook to give it any, and moq does not build, since getrandom 0.4 has
  no backend there without wasm-bindgen. Rejected: answering std's WASI calls inside the
  module, whose randomness import sits behind a toolchain-mangled symbol; moving to
  `wasm32-unknown-unknown` and refusing every clock call at export; waiting for an upstream
  std hook.
- ✅ The web binding's test runs on Node and Deno in the gate, and in headless Chromium
  and Firefox nightly through `just ffi browsers`, in the bench shell that carries them.
  Rejected: both browsers in `just ffi test`.

The gate sets no threshold, as the other benchmarks set none. It compares every workload
all routes run (the DOM/Web-API boundary pipeline and the codec's today), without waiting
on [ts-model](/quest/m3/ts-model/README.md).

Why this shape, from the audit's survey of 2026's tools:

- wasm-bindgen is maintained (0.2.130 on 2026-10-30), so the case against it is its
  design: an attribute on every export, a CLI locked to the crate's version, and glue per
  value. Diplomat already runs a C ABI over `wasm32-unknown-unknown` with generated JS.
- Not the Component Model: it is phase 1 with no browser engine behind it, runs in
  browsers only through `jco transpile`, and its sync calls cost about 3.5 times a plain
  one today. The exporter's IR could emit WIT later; nothing plans it.
- This is also how [m3's unsafe policy](/quest/m3/README.md) compiles an `unsafe`-heavy
  crate behind its public API (rule 4).

Decided with the maintainer on 2026-12-04, in /quest-import: ✅ the gate's report shows
shipped bytes three ways: the stock package, per-crate modules where available, and a
caller-sized relink exporting only the names a bundle uses
([caller size](/bench/ffi/caller-size.md): 2,315 KiB of Brotli down to 498 to 1,074 KiB).
Each uses matched profiles and correct cold starts. The maintainer picks from the report
whether the relink ships, as an opt-in build mode or otherwise.

Decided with the maintainer on 2026-12-04, in `/quest-plan`: ✅ reframe the gate's primary
performance comparison around realistic browser DOM/Web-API boundary pipelines
(WebTransport -> MoQ framing/state machine -> WebCodecs -> WebGPU, tracked in
[dom-boundary-bench](/quest/m1/ts-simplify/dom-boundary-bench.md)) rather than CPU integer
parsing, and keep `rust2-ts` and `rust2-wasm` strictly as separate binaries sharing
`@rust2/std` at crate boundaries with no automatic WASM fallback (rejected: judging
`rust2-ts` on integer parsing; adding `--wasm` fallback inside `rust2-ts`).

Decided with the maintainer on 2026-12-07, in `/quest-plan` (full record in
[ts-model](/quest/m3/ts-model/README.md)): ✅ ship `moq-net` (`kio::log`, `frame::Segment`,
`Path`) to browsers WASM-first without sacrificing native hot paths, and move
[routes](/quest/m3/ts-model/routes.md) into `m3/ts-model/` so this gate does not wait on
`ts-model`.

## Required

- [Reframe the rust2-ts vs rust2-wasm gate around DOM and Web-API boundary pipelines](/quest/m1/ts-simplify/dom-boundary-bench.md) - supplies the primary DOM/Web-API boundary measurement the gate evaluates

## Closes

- [#1280](https://github.com/kixel-ai/rust2/issues/1280)
