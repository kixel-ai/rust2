# [M] Explain vango cache misses and critical-path build costs

## Goal

Add `vango explain --last` (with `--json` and an inline `--explain` switch on `build`/`check`/`test`) so agents and developers can immediately see why every rebuilt action missed cache (invocation diff, specific changed input/env, dependency trigger, `Busy`, `Corrupt`, or `--no-cache`) and which actions dominated critical-path wall and CPU time.

Non-goals: uploading private workspace paths, CLI arguments, or env values into `vangod` (traces stay local in `<target-dir>/vango/`), duplicating `rust2-lite --profile`'s monomorphization bloat analysis ([lite-mono-bloat](/quest/m2/lite-mono-bloat.md)), or implementing Bazel-style Build-without-the-Bytes virtual trees.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Layer `vango explain` over the [typed action outcomes](/vango/crates/vango-cache/src/telemetry.rs), storing local structured build traces in `<target-dir>/vango/` to diff invocations and inputs cleanly without leaking private paths into `vangod`, and keep monomorphization attribution separate in [lite-mono-bloat](/quest/m2/lite-mono-bloat.md) (rejected: shipping only `#1692` counts without `vango explain`; dropping both).

Implementation:
- **Local per-build trace (`<target-dir>/vango/.explain/`):**
  - Record one compact local trace per `vango` invocation (stored under `<target-dir>/vango/.explain/`, outside the profile-directory namespace so it never collides with `--profile explain`, keeping the current and previous trace per profile/command so consecutive builds can diff against each other) containing each unit's resolved identity, structured invocation fields (program, flags, normalized env, `--extern` dep digests), observed input digests, typed cache outcome from the build summary, dependency edges, wall start/end timestamps, and CPU time.
  - Add no new paths, CLI arguments, or env values to `vangod` beyond its existing `Observation` input names; keep full structured invocation traces local in `<target-dir>/vango/.explain/`.
- **Miss-cause attribution:**
  - When an action misses on `input_mismatch`, report the exact changed/missing/added `file:`, `tree:`, `package:`, or `env:` entries between the closest prior observation in `vangod` and the current worktree.
  - When an action misses on `no_observation`, diff its structured invocation fields against the previous local trace for that unit (when present) to pinpoint the exact changed rustc flag, feature/cfg, env var, toolchain, linker, or upstream `--extern` dependency digest—and walk upstream edges to name the root workspace edit or feature change that triggered the rebuild cascade.
  - Report every remaining typed disposition from the build summary verbatim (`result_unavailable` when an observation matched but the action/blob was gone or expired, `busy`, `corrupt`, `disabled`, `bypassed`, `failed`, and `incomplete` coverage, plus whether a local incremental seed was reused or absent) instead of collapsing them.
- **Critical-path and test-cost summary:**
  - Compute the DAG critical path (longest wall-time dependency chain) and top CPU-consuming compile/link/test actions, printing a concise agent-first summary by default and full structured data with `--json`.
- **Verification:**
  - Integration tests exercising: clean cold build, no-op hit, single-file edit (pinpointing the edited file and downstream cascade), flag/env change (pinpointing the exact flag/env), upstream dependency change, and `--no-cache` / simulated `Busy` miss, asserting both human output and `--json` schema.

## Waiting

- Maintainer: How should vango measure CPU time for mounted tests and doctests? The public `vango_cache::Mounts::status` reaps the child and returns only its exit status. The harness is its only in-tree caller. `Mounts::spawn` runs from the workspace root, while tests must start in their package directory.
  - Return status and CPU duration from `Mounts::status` (Recommended) - call the existing `vango_cache::wait` inside the mount helper and update both harness calls. This changes the public return type and keeps child ownership inside the helper.
  - Expose a package-directory spawn method - let the harness call `vango_cache::wait` itself. This preserves the status API and adds a public child-handle API.

## Related

- [Add --profile monomorphization bloat report to rust2-lite](/quest/m2/lite-mono-bloat.md) - complementary intra-crate generic/async compile-CPU profiler
