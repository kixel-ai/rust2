# [M] Canonical-mount seeded incremental across worktrees and Tailscale seed sync

## Goal

`vango` executes Linux `rustc` actions inside an unprivileged canonical mount namespace (`CLONE_NEWUSER | CLONE_NEWNS`, binding the checkout to `/vango/ws` and output directory to `/vango/out`) and seeds every fresh agent worktree's `-C incremental` directory via copy-on-write reflink (`cp --reflink=always` / `FICLONE`) from the host's pre-warmed `main` incremental snapshot, eliminating both the fresh-worktree first-edit rebuild cliff (`1,157G -> ~170G` on `moq`) and `env!("CARGO_MANIFEST_DIR")` cross-worktree cache misses (`469G` across 5 `moq` targets) on stock stable `rustc 1.98.1`, plus spiking compressed `main` incremental seed sync across hosts over Tailscale.

Non-goals: forking `rustc`; modifying `mbx` remote action keys for non-incremental artifacts; requiring root privileges or persistent FUSE mounts.

## Plan

Grounded in the 2026-12-09 live prototype on `kla` (stock stable `rustc 1.98.1`, XFS on Ryzen 9 9950X):

- **Why `mbx 2.0`'s `shared_incremental = true` missed (0% hits on 2026-12-04):** `rustc` hashes both the current working directory (`cwd`) and `--out-dir` (plus `CARGO_MANIFEST_DIR`) into its incremental session and dep-graph fingerprints, so copying an incremental directory across two worktree paths without canonicalizing those paths invalidates every query and CGU.
- **Live prototype result on stock stable `rustc 1.98.1` (`kla --test`, 2026-12-09):**
  - Cold non-incremental build: `2.453s` wall / `4.425s` CPU.
  - Seed incremental build in `wt1` inside `unshare -rm` binding `wt1 -> /vango/ws`, `out1 -> /vango/out`, `CARGO_MANIFEST_DIR=/vango/ws`: `2.623s` wall / `5.020s` CPU.
  - XFS reflink copy of `wt1`'s incremental dir into brand-new `wt2`: `17.3 ms`.
  - **First edit in brand-new `wt2`** (1-line body edit in `src/liveness.rs`): **`0.569s` wall / `0.699s` CPU (6.33x less CPU than cold)**, verified with `-Z incremental-info` and `-Z time-passes` on nightly to reuse unchanged queries and CGUs cleanly across worktree paths.
- **Canonical mount execution in `vango` (Linux):**
  - Spawn `rustc` (and build scripts whose output paths must stay worktree-independent) inside an unprivileged user+mount namespace (`unshare(CLONE_NEWUSER | CLONE_NEWNS)`, ~0.2 ms, zero root) with `<worktree>` bind-mounted at `/vango/ws` and each build unit's output directory bind-mounted at a distinct canonical path derived from a **stable build-unit identity** `(package_id, host_or_target, target_kind, target_name, resolved_profile_settings, resolved_features, cfg, emit, driver)` where `package_id` is Cargo's resolved `(name, version, source)` using workspace-relative paths for local path packages (`/vango/out/<unit-id>`, distinguishing dual-version deps like `nom` 7/8 or `oxc_sourcemap` 9/10 and host vs target builds, while remaining independent of source file contents so `--out-dir` never changes on a source edit and preserves incremental query reuse; source digests remain in `vango`'s artifact cache key). Bind every dependency and build-script `OUT_DIR` the action reads under its own `/vango/out/<unit-id>` so `include!(concat!(env!("OUT_DIR"), ...))` and `cargo:rustc-link-search=native=$OUT_DIR` never collide across units. Set `cwd` and `CARGO_MANIFEST_DIR` under `/vango/ws`.
  - **Runtime path contract for tests and standalone binaries:** because `env!("CARGO_MANIFEST_DIR")` and `CARGO_TARGET_TMPDIR` embed `/vango/ws/...` inside binaries compiled in the namespace, `vango test` ([test-runner](/quest/m1/vango/test-runner.md)) and `vango run` must execute those binaries (and their child processes, such as Node in `ts/tests/runtime.rs`) inside the matching user+mount namespace binding `<worktree> -> /vango/ws` and the matching `/vango/out/<unit-id>` mounts. For standalone `vango build` / `--release` artifacts intended to execute outside `vango`, retain real host paths (skipping `/vango/ws` canonicalization) so shipped binaries never embed `/vango/ws`.
  - Fall back cleanly (skipping mount canonicalization and seeded incremental) on platforms or restricted containers where unprivileged `CLONE_NEWUSER | CLONE_NEWNS` is unavailable (macOS, Windows, nested sandboxes).
  - Remap diagnostic paths from `/vango/ws/...` back to the caller's real worktree path in stderr and JSON diagnostics before printing so editors and agents receive exact clickable local paths.
- **Per-base-commit incremental seed store (local CoW + Tailscale sync spike):**
  - Maintain a bounded LRU of pre-warmed incremental seed directories keyed by `(repo, base_commit, toolchain, profile, target, features, emit, driver, tracked_flags, cfg)` under `vango`'s cache root (matching [graph-and-cache](/quest/m1/vango/graph-and-cache.md)'s `(emit, driver)` incremental-dir separation so `vango build` and `vango test` with `clippy-driver` never cross-seed incompatible sessions), refreshed automatically whenever a clean `main` build finishes.
  - On a fresh worktree's first build, detect its `merge-base` against `main` (or the nearest cached seed commit) and clone matching crate incremental dirs into the worktree's private incremental dir via `FICLONE` / reflink (falling back to skipping seeding on non-reflink filesystems if copy cost exceeds threshold).
  - **Cross-host Tailscale seed sync spike:** cross-host incremental seeds only hit if `CARGO_HOME` and toolchain sysroot paths are also canonicalized inside the mount namespace (or hosts share identical Nix store paths via `quest/nixpkgs`). Measure zstd-compressed size, transfer time over Tailscale (via `mbx-cache` or an object endpoint), and whether cold hosts actually edit often enough to justify multi-GB transfers compared to local `17 ms` `main` reflink seeds; gate remote seed sync on positive end-to-end CPU + wall time savings.
- **Verification:**
  - Verify bit-for-bit test parity (including `env!("CARGO_MANIFEST_DIR")` fixture tests and child processes like `ts/tests/runtime.rs`) across two distinct worktree paths on stock stable `1.98.1` (`kla` and `moq-net`), plus a separate pinned-nightly verification pass with `-Z incremental-verify-ich` confirming zero incremental hash mismatches.
  - Measure fresh-worktree first-edit retired instructions and CPU seconds on `moq` (`moq-net` body edit) in [the build-speed benchmark](/bench/build/README.md) against stock Cargo + `mbx` (`1,157G` baseline).

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - provides the `vango` DAG scheduler and local cache store

## Related

- [ELF CGU and surgical overlay splicing and early cutoff in vango](/quest/m1/vango/elf-splicing.md) - pairs seeded incremental on the edited crate with 2 ms ELF splicing to skip downstream crates and linking
- [Waiting: a rustc fork](/quest/m4/fork.md) - records stock-`rustc` cross-worktree incremental reuse without a compiler fork
