# [L] Compile a single edited function for Vango splicing

## Goal

On Linux with a matching `rustc-dev`, compile an eligible body edit to a free function or inherent method in a large crate such as `moq-net` in about 30–60 ms. Compile the edited item against the baseline library with [Vango's driver](/nightly/driver/vango/src/lib.rs) and [splice its object into the executable](/vango/README.md#splice-body-only-edits). Report total edit-to-run time separately. Preserve stock Rust behavior, diagnostics, visibility, panic locations and backtraces.

Stable workspaces keep the existing stock-`rustc` path. No compiler fork is required.

## Plan

Decided 2026-12-13 (maintainer, /quest-run)

- ✅ Target 30–60 ms for compilation and measure the full path separately. The prototype compiled one function against `libkla.rlib` in 28.9 ms. In [the moq-relay benchmark](/bench/build/README.md#spliced-by-vango), moq-net finished compiling 3.4 s into the build and patching the 929 MB binary alone took 0.5 s. Rejected expanding this quest to optimize startup and patching for a 50–100× end-to-end target.
- ✅ Accelerate free functions and inherent methods first. Keep ordinary rebuilds for trait and async edits and verify them against Cargo. Rejected including trait implementations or requiring both trait and async acceleration in the first implementation. A second trait implementation can violate coherence, and callers can embed a coroutine's layout.

### Implementation

- Have [the classifier](/vango/crates/vango/src/splice/classify.rs) identify the edited item and its module. Retain the guards for downstream code generation, generics, inlining and line shifts. Keep the real source spans, enclosing `impl`, applicable imports, macros and `cfg` along the module path so `self`, `Self`, recursion, `file!()` and `line!()` keep their meaning.
- Reuse the driver's `reachable_set` and [privacy queries](/nightly/driver/vango/src/privacy.rs). Resolve the replacement in the defining module with the original item, field and constructor visibility. Hide the replaced method from duplicate lookup. Map each replacement to its exact baseline symbol using rustc's instance information. On ambiguity, unsupported edits or a failed overlay compile, use the existing build path so stock rustc supplies diagnostics.
- Reconcile [driver eligibility](/vango/crates/vango/src/dedup.rs) with [splicing](/vango/crates/vango/src/splice.rs), which currently excludes driver-built units. Patch only the unit that owns the symbol. For an `Overlay::Test` linked to `Overlay::Lib`, verify which code and inputs the test shares before reusing it. Rebuild independent `--test` units with their own configuration and dependencies. Use the existing archive-producing path when doctests or a root library need an updated `.rlib`.
- Retain baseline link provenance, static resolution and architecture-specific trampoline checks. Record applied object digests in `applied_patch_digests`. Verify subsequent edits, unchanged builds and invalidation against the baseline.

### Verification

Compare `cargo build` and `cargo test` with Vango on local fixtures, `kla` and `moq-net` → `moq-relay`. Cover output, private-access errors, panic and unwind behavior, backtraces, doctests and use of the exported library. Show which path ran for each edit, including an accelerated inherent method in `edit-sync` and ordinary rebuilds for a trait method and `edit-async`. Use [the benchmark scenarios](/bench/build/README.md#scenarios) to report compiler time, splice time and total time to the first marker against the stock path.

## Hosts

- linux - ELF64 splicing and `bench/build` perf counters require Linux
