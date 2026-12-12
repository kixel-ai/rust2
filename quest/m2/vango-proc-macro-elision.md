# [L] Token-stream proc-macro expansion cache in vango

## Goal

On a build for a host triple whose proc-macro subtree is not in the cache, `vango` skips compiling proc-macro crates and the `syn`/`quote`/`proc-macro2` subtree under them by replaying expansions another triple recorded. Every consumer's `.rlib`, `.rmeta`, and diagnostics stay byte-identical to a build that ran the macros. Derive, attribute, and function-like macros are all covered.

## Plan

The maintainer decided on 2026-12-12 to build the cache, overriding the spike's recommendation to drop it (rejected: drop it). The spike, [PR #1678](https://github.com/kixel-ai/rust2/pull/1678), measured the problem ([evidence](/bench/build/README.md#proc-macro-subtree)). On `moq-relay` the subtree is 19.2% of a clean build (132.9G instructions). The remote cache already elides it for hosts of the same triple. What is left is the cold rebuild on each other triple after a change to the subtree. Over the six months to 2026-12-12 that was at most about 710 CPU-s across the fleet's three triples, for moq-relay alone. [WASM proc macros](/quest/m2/vango-wasm-proc-macros.md) stays planned alongside this quest.

Design:

- **Substitution: a `rustc_private` driver, `vango-expand`.** It replays recorded expansions inside rustc's own expander. A consumer compile that misses the action cache runs through this driver instead of plain `rustc`. The driver keeps the default callbacks, so it compiles exactly as `rustc` does. It makes two changes:
  - It loads each elided macro crate from its recorded crate metadata instead of the `.so`.
  - It registers each of the macro's names as a `SyntaxExtension` that returns the recorded output.
  On a miss, the same driver loads the real `.so` and records. Rejected alternatives:
  - A stub proc-macro dylib. A consumer's metadata records its dependency's SVH, and the stub's would differ. The stable `proc_macro` API also cannot record a span's provenance or build `def_site` spans.
  - Source rewriting. Spans would point at a generated file, and hygiene would be lost.
- **Spans and hygiene: recorded by provenance, never by position.** The recorder records each output token's span as a reference: an input token, a sub-range or join of input tokens, `call_site`, `mixed_site`, or `def_site`, with any `resolved_at`/`located_at` split. Replay maps each reference onto the live expansion's spans, so a replayed expansion gets its fresh `ExpnId` exactly as a real one does. An expansion whose spans have no such provenance is left unrecorded and always runs for real. One example is a span carried from an earlier invocation in a static.
- **Determinism.** The recorder runs each invocation twice in a row and stores it only if both outputs match. That excludes macros that keep a counter or other state across invocations. Env and file reads the macro tracks reach the record key through dep-info, as the action cache keys them today. An untracked `std::env` read is the hazard the action cache already accepts (`vango/crates/vango/src/exec.rs`, the `embedded` check). A macro that panics or emits `compile_error!` fails the consumer's compile, which is never cached, so nothing is recorded.
- **Expansion identity replaces the `.so` digest in consumer keys.** A consumer's key today folds in each dependency's output digest. For an elided macro dependency, it folds in the macro's expansion identity instead. That identity is the macro unit's key without its host properties (host triple, linker identity, host rustflags), together with:
  - the identities of the macro's dependency closure;
  - the build-script directives of every package in that closure;
  - the value of every `cfg` the closure's compiles evaluated.
  The driver collects those `cfg` names while compiling the subtree on the recording triple. A macro whose code branches on the host's `target_os` therefore splits by triple, as its output does. An expansion record is keyed by the macro's identity, the macro name and kind, and the input token streams (attribute arguments and item), with spans encoded by provenance.
- **Scheduler miss path: subtree units start on demand.** The graph keeps every subtree unit, and each one starts only when something demands it. A consumer is checked against the action cache first, under its identity-based key, and most builds restore it there. If it misses, it runs through the driver in replay mode. A missing record makes the driver exit with a typed miss status. The miss path then works in this order:
  1. Expansion happens before type checking, so the aborted compile has cost only parsing.
  2. The scheduler demands that macro's subtree.
  3. The consumer reruns with the real `.so` and records.
  A subtree unit that anything other than a macro depends on is always built. For example, `syn` used by a build script. Build scripts in the closure still run on every triple, because their directives are part of the identity. Measure how much of the subtree that keeps.
- **Attribute macros are in scope**, `tokio::main`/`tokio::test` included, since excluding them keeps `syn` in the graph. Derive helper attributes come from the recorded metadata.
- **Byte-identical invariant, proven differentially.** A `vango` integration test builds a fixture workspace twice: once with stock `rustc` running the real macros, and once with replay from records written by another build. It compares every consumer's `.rlib`, `.rmeta`, and stderr byte for byte. The fixture covers:
  - derive, attribute, and function-like macros;
  - `quote_spanned!` and `mixed_site` hygiene;
  - `compile_error!` diagnostics;
  - a stateful macro, which must stay unrecorded;
  - a macro branching on host `cfg`.
  Recording on one target triple and replaying on another stands in for two host triples. `bench/build/proc-macros.sh` gains a mode that does the same comparison for every moq-relay consumer and reports the subtree's cold cost on a second triple before and after.

## Waiting

- Maintainer: How does `vango-expand` match the build's toolchain? A `rustc_private` driver must link against the exact `rustc` it replaces, and consumers like moq build on stable while rust2's drivers build only on their pinned nightly.
  - Build the driver per toolchain (Recommended) - vango builds `vango-expand` once per toolchain against that toolchain's `rustc-dev` component, with `RUSTC_BOOTSTRAP=1` scoped to the driver build, and caches it under the toolchain's key, so every consumer gets elision with no configuration
  - Elide only on rust2's pinned nightly - no `rustc-dev` per toolchain, but moq's stable builds never benefit, which drops the measured saving

## Related

- [WASM proc macros](/quest/m2/vango-wasm-proc-macros.md) - removes the same cross-triple cost portably once rustc supports it
