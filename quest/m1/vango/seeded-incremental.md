# [M] Canonical-mount seeded incremental across local worktrees in vango

## Goal

On Linux with stock stable `rustc 1.98.1`, let a fresh local worktree reuse `vango`'s incremental
sessions by reflinking the most similar recent local seed into its private `-C incremental` directory.
Bring the first `moq` edit down from 1,157G retired instructions toward the ~170G of later edits,
and eliminate the 469G of cross-worktree misses from five test targets embedding
`env!("CARGO_MANIFEST_DIR")`. Standalone binaries must still run outside the namespace.

Non-goals: cross-host Tailscale seed sync (split to [vango-tailscale-seeds](/quest/m2/vango-tailscale-seeds.md)), forking `rustc`, changing `vangod`'s non-incremental action-key schema, or requiring root privileges or persistent FUSE mounts.

## Plan

Decided 2026-12-13 (maintainer, /quest-run): Extract the shim's seed and path translation logic
(`compile/seed.rs` and `compile/translate.rs`) into `vango-cache`. Reuse the mechanism with
`vango`'s own local-only `vangod` observations, eviction and role isolation. The shim's stored entries
describe different invocations.

- Keep `deps[*].built.digest` in the exact compile key. Derive a separate `seed_invocation`
  without those digests for the seed's `Observation.invocation`. Put the digests under stable
  dependency names in `Observation.inputs` alongside the observed files and environment.
  Keying seed discovery on the exact compile invocation loses every downstream seed on a hub edit.
- After an exact miss with no local session, rank `input_sets_local(seed_invocation)` by inputs
  still matching, newest first on ties. Reconstruct each candidate's key from
  `(seed_invocation, &set)` using **that stored set**, then `lookup_local` and reflink the best
  available session via `CacheHit::restore` (`FICLONE`). Publish under the same rule with the new set.
- Derive the digest before substituting the concrete incremental directory. Use
  `<profile>/incremental/<seed_invocation>` with distinct identities for `rustc`, `clippy-driver`,
  `vango-driver-lib`, `vango-driver-test` and the stock fallback after a failed overlay.
  Neither directories nor published seeds may cross drivers.
- Release the jobserver token before committing. Start seed uploads with `Client::begin`,
  stream accepted commits asynchronously on `Cache`'s Tokio runtime so dependents can proceed,
  and join them before `exec::run` exits.

Decided 2026-12-13 (maintainer, /quest-run): Probe one shared `vango_cache::Mounts` plan per run
(`CLONE_NEWUSER | CLONE_NEWNS`). Bind the checkout to `/vango/ws` and `<target-dir>/vango` to
`/vango/target`. Reject per-unit mounts and a new ID tuple. `metas()` and `Layout` already separate
units independently of source edits and preserve `<profile>/deps` for `link::capture`, build-script
`build/<pkg>-<meta>/out`, `tmp` and `.vango-link`. Stable paths matter because rustc fingerprints
`cwd` and `--out-dir`. With canonical paths the 2026-12-09 `kla --test` prototype on XFS took
0.699 CPU-s on the first edit in a new worktree against 4.425 CPU-s cold.

- Mount all eligible local compiles in `build`, `check` and `test`. Translate `cwd`, `--out-dir`,
  `--extern`, `-L`, `-C incremental` and the generated `--remap-path-prefix` to guest paths.
  Preserve each build script's `OUT_DIR` and `cargo:rustc-link-search` paths in that layout.
- Choose host paths without seeding at setup if namespaces are unavailable, for `-C rpath`
  or for user `--remap-path-*` flags. Key mount mode and canonical environment state in
  `Inputs::invocation` so those hosts cannot restore a test requiring mounts.
- Translate guest paths back to the consuming host before `Inputs::dep_info`, rendering or
  storing diagnostics, and host-side linking. Rebase cached diagnostics and non-profile
  `Arg::Literal` paths from `link::capture` on replay in another checkout (`link::load`).

Decided 2026-12-13 (maintainer, /quest-run): Skipping mounts for `vango build` would lose dev
seeding and split the cache. Share identical `Mode::Build` actions and seeds across build and test,
keeping host environment paths so standalone binaries (including release builds) never depend on `/vango/ws`.
Canonicalize `CARGO_MANIFEST_DIR`, `CARGO_MANIFEST_PATH`, `CARGO_TARGET_TMPDIR` and `CARGO_BIN_EXE_*`
only for mounted `Mode::Test` and `Mode::Doctest`, even when `CARGO_INCREMENTAL=0` disables seeding.

Record whether each executable needs mounts and which host roots to bind in `link::Launch`
(`vango-tests.json`, including `--no-run`). Mirror them in `harness.rs` and the
[test runner](/quest/m1/vango/test-runner.md) for tests and their children. Apply the same
contract to rustdoc when it builds and runs doctests in the harness.

Verify bit-for-bit test parity across two worktrees on stable `1.98.1` with `kla` and `moq-net`,
including embedded manifest paths, child processes, doctests, unified links and standalone
execution. Check build/test sharing and isolation across drivers and mount modes. Run pinned
nightly with `-Z incremental-verify-ich` for zero hash mismatches. In [the build benchmark](/bench/build/README.md),
measure first-edit CPU and instructions against Cargo + `mbx` and confirm downstream seed hits
after a `moq-net` body edit. The shim's 283G marker edit with 38 hits is a separate reference.

## Hosts

- linux - requires Linux unprivileged user/mount namespaces (`CLONE_NEWUSER | CLONE_NEWNS`), XFS/CoW `FICLONE` reflink, and `bench/build` perf counters

## Related

- [ELF CGU and surgical overlay splicing and early cutoff in vango](/quest/m3/vango-elf-splicing.md) - pairs seeded incremental on the edited crate with 2 ms ELF splicing to skip downstream crates and linking
- [Waiting: a rustc fork](/quest/m4/fork.md) - records stock-`rustc` cross-worktree incremental reuse without a compiler fork
