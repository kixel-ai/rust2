# m4: long-term research and additive stretch goals

## Goal

Ideas and additive stretch goals that no consumer needs before earlier milestones ship, each kept as a quest so its blockers, design, and evidence are not lost:
- [rust2-ts](/nightly/ts/README.md) and the work it requires ([dom-boundary-bench](/quest/m4/wasm/dom-boundary-bench.md), [ts-simplify](/quest/m4/ts-simplify/README.md), [ts-release](/quest/m4/ts-release/README.md), [ts-model](/quest/m4/ts-model/README.md), [web-types](/quest/m4/web-types/README.md), [ts-configless](/quest/m4/ts-configless.md), [ts-slice-try-into-array](/quest/m4/ts-slice-try-into-array.md), [ts-tsrs](/quest/m4/ts-tsrs.md), [ts-fma-allowance](/quest/m4/ts-fma-allowance.md)), deprioritized so `moq` ships in browsers with `rust2-wasm` first.
- [The rustc fork ledger](/quest/m4/fork.md).

## Plan

Decided with the maintainer on 2026-10-25 (amended 2026-12-12): m4 holds long-term research and additive stretch goals, and opens only when the work before it leaves room or new evidence revives an idea. On 2026-12-12, all `rust2-ts` feature work (and the benchmark/`web-types` tracks gating or gated on it) moved here so `moq` ships on `rust2-wasm` first while [ts-decouple-ffi-ci](/quest/m0/ts-decouple-ffi-ci.md) and [ts-fixture-build-timeouts](/quest/m0/ts-fixture-build-timeouts.md) stay in `m0` so FFI/WASM PRs stop paying for full `rust2-ts` CI and `just ci` / [nightly-bump](/quest/m0/nightly-bump.md) keep existing `rust2-ts` tests green without timeout flakes.

Standing `rust2-ts` policy (decided 2026-11-07, updated 2026-12-04):
- `rust2-ts` targets browsers (correctness, then speed, then tree-shaken minified size; solid `@rust2/std` boundary types). Native JS runtimes (Node, Bun, Deno) use `rust2-ffi`'s Node-API addon and serve only as V8/JSC proxies for browser measurements.
1. ✅ Safe Rust is the contract, and where translation effort goes. A consumer's own crate with an `unsafe` hot path gates it behind a Cargo feature with a native-tested safe implementation ([AGENTS.md](/AGENTS.md)); items 2 and 4 are the exemptions.
2. ✅ `unsafe` inside `std` and common crates is wrapped at their safe API (`std`, `hashbrown`, `bytes`, [tokio's channels](/nightly/ts/src/lower/tokio.rs), [smallvec](/nightly/ts/src/lower/smallvec.rs)) rather than translated.
3. ✅ Rust-to-TypeScript translation refuses raw-pointer dereferences and arithmetic, unions, and explicit `std::alloc` operations at the source span. Raw-pointer equality requires both operands to be made in the comparing body from live references, `Arc::as_ptr`, `Rc::as_ptr`, `Weak::as_ptr`, or null.
4. ✅ An `unsafe`-heavy or compute crate a browser consumer needs compiles to WASM behind its public API through `rust2-wasm`, interoperating with `rust2-ts` crates over `@rust2/std`.

Declined on 2026-10-25: a drop-in build-cache wrapper with an early cutoff.
The cutoff is unsound on stock rustc (a stale SVH gives E0460, and DefIndex
shifts), mbx and cargo already cover caching and GC, and a sound cutoff holds on
only 7% of moq-net edits
([kixel-ai/rust2#62](https://github.com/kixel-ai/rust2/pull/62),
[kixel-ai/rust2#70](https://github.com/kixel-ai/rust2/pull/70)).
[The rustc fork ledger](/quest/m4/fork.md) collects the reasons to change `rustc` itself;
Cargo replacement moved to [vango](/quest/m1/vango/README.md) and crate-boundary erasure
to the [rust2-lite](/nightly/driver/lite/README.md) linter after the 2026-12-09 CPU spike.

Closed on 2026-11-06: a compiler for a stricter Rust subset
([kixel-ai/rust2#615](https://github.com/kixel-ai/rust2/pull/615)). 61% of the
LLVM IR moq's own crates emit is std's and dependencies' generics instantiated
at moq's types, closures included, so it would have to compile std too. Levers
that need no new frontend reach its best case: Blaze (named ra-jit then) already
applies the moq-net body edits it serves in under half a second, and Cranelift cuts a clean
build's retired instructions by 16%.
