# [L] Compile a single edited function for Vango splicing

## Goal

On Linux with a matching `rustc-dev` and an x86-64 or AArch64 target, compile an eligible body edit to a free function or inherent method against the baseline library with [Vango's driver](/nightly/driver/vango/src/lib.rs) and [splice its object into the executable](/vango/README.md#splice-body-only-edits). Target 30–60 ms of compiler time on `moq-net`. Report total edit-to-run time separately. Preserve stock Rust behavior, diagnostics, visibility, panic locations and backtraces.

Stable workspaces keep the existing stock-`rustc` path. No compiler fork is required.

## Plan

Decided 2026-12-13 (maintainer, /quest-run)

- ✅ Target 30–60 ms for compilation and measure the full path separately. The prototype compiled one function against `libkla.rlib` in 28.9 ms. In [the moq-relay benchmark](/bench/build/README.md#spliced-by-vango), moq-net finished compiling 3.4 s into the build and patching the 929 MB binary alone took 0.5 s. Rejected expanding this quest to optimize startup and patching for a 50–100× end-to-end target.
- ✅ Accelerate free functions and inherent methods first. Keep the existing build path for trait and async edits and verify it against Cargo. This includes stock splicing for eligible trait methods and a full rebuild for async edits. Rejected compiling either in the new overlay. A second trait implementation can violate coherence, and callers can embed a coroutine's layout.

### Implementation

- Have [the classifier](/vango/crates/vango/src/splice/classify.rs) identify the edited item and its module. Retain the guards for downstream code generation, generics, inlining and line shifts. Keep the real source spans, enclosing `impl`, applicable imports, macros and `cfg` along the module path so `self`, `Self`, recursion, `file!()` and `line!()` keep their meaning.
- Reuse the driver's `reachable_set` and [privacy queries](/nightly/driver/vango/src/privacy.rs). Resolve the replacement in the defining module with the original item, field and constructor visibility. Map each replacement to its exact baseline symbol using rustc's instance information. On ambiguity, unsupported edits or a failed overlay compile, use the existing build path so stock rustc supplies diagnostics.
- Rust [rejects a new inherent impl on an imported type](/nightly/driver/vango/tests/overlay.rs) with E0116. In the splice driver only, override the inherent-impl locality check for a verified replacement of an existing method on the baseline crate's own type. Match the original impl, receiver and signature before admitting it. Hide only the replaced method from duplicate lookup. Keep the rejection for new methods, unrelated types and test-only impls.
- Reconcile [driver eligibility](/vango/crates/vango/src/dedup.rs) with [splicing](/vango/crates/vango/src/splice.rs), which currently excludes driver-built units. Patch only the unit that owns the symbol. For an `Overlay::Test` linked to `Overlay::Lib`, verify which code and inputs the test shares before reusing it. Rebuild independent `--test` units with their own configuration and dependencies. Use the existing archive-producing path when doctests or a root library need an updated `.rlib`.
- Retain baseline link provenance, static resolution and architecture-specific trampoline checks. Record applied object digests in `applied_patch_digests`. Verify subsequent edits, unchanged builds and invalidation against the baseline.

### Verification

Compare `cargo build` and `cargo test` with Vango on local fixtures, `kla` and `moq-net` → `moq-relay`. Cover output, private-access errors, panic and unwind behavior, backtraces, doctests and use of the exported library. Prove the new overlay compiles `goaway::Producer::send` in `edit-sync`, rejects an added method and leaves the existing test overlay's foreign-impl refusal intact. Verify ordinary rebuilds for an ineligible trait method and `edit-async`, and retain stock splicing for eligible trait edits. Use [the benchmark scenarios](/bench/build/README.md#scenarios) to report compiler time including metadata loading, splice time and total time to the first marker against the stock path.

## Hosts

- linux - ELF64 splicing and `bench/build` perf counters require Linux
