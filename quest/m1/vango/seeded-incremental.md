# [M] Canonical-mount seeded incremental across local worktrees in vango

## Goal

`vango` executes Linux `rustc` actions inside an unprivileged canonical mount namespace (`CLONE_NEWUSER | CLONE_NEWNS`, binding the checkout to `/vango/ws` and the shared layout root to `/vango/target`) and seeds every fresh agent worktree's `-C incremental` directory via copy-on-write reflink (`cp --reflink=always` / `FICLONE`) from the host's own seed of the recent observation sharing the most inputs (the action-keyed seeds `vango-shim` stores), eliminating both the fresh-worktree first-edit rebuild cliff (`1,157G -> ~170G` on `moq`) and `env!("CARGO_MANIFEST_DIR")` cross-worktree cache misses (`469G` across 5 `moq` targets) on stock stable `rustc 1.98.1`.

Non-goals: cross-host Tailscale seed sync (split to [vango-tailscale-seeds](/quest/m2/vango-tailscale-seeds.md)), forking `rustc`, changing `vangod`'s non-incremental action-key schema, or requiring root privileges or persistent FUSE mounts.

## Plan

Decided 2026-12-13 (maintainer, `/quest-run`) to adopt the pre-start advisor’s redesign in full.

- Probe one unprivileged `vango-cache::Mounts` plan per build, binding the checkout at `/vango/ws` and the entire Vango layout root at `/vango/target`. Keep the existing unit metadata and profile-relative `deps`, script and incremental layout that captured links require. Skip an existing `/vango` when nesting. Where the probe fails, retain host compilation and local incremental state without seeds.
- Mount incremental workspace compiles for build, check and test. Keep host environment paths for Build and Check units so standalone binaries work. Only Test units embed canonical Cargo paths. Record `mounted` in the launch table and recreate those mounts, package cwd and library search paths for the tests and their children.
- Map generated compiler path arguments including native search directories, remap both working directory spellings, translate dep-info before observing inputs and render diagnostics for the current checkout.
- Derive each session directory and seed invocation from the compile command including the driver, toolchain and configuration, before adding the directory itself or dependency content hashes. Keep dependencies in action keys and add them to seed observations to score overlap. Isolate stock test fallback from the overlay.
- Share the shim’s local-only seed selection and staged reflink restore. Publish the first successful fresh session. Release the job token after rustc, start streaming each accepted offer immediately, and drain uploads before releasing the layout lock.
- The 2026-12-09 stock stable prototype on kla reduced the first edit from 4.425 to 0.699 CPU-s by stabilizing the cwd, output and manifest paths across checkouts.

- **Verification:**
  - Verify bit-for-bit test parity (including `env!("CARGO_MANIFEST_DIR")` fixture tests and child processes like `nightly/ts/tests/runtime.rs`) across two distinct worktree paths on stock stable `1.98.1` (`kla` and `moq-net`), plus a separate pinned-nightly verification pass with `-Z incremental-verify-ich` confirming zero incremental hash mismatches.
  - Measure fresh-worktree first-edit retired instructions and CPU seconds on `moq` (`moq-net` body edit) in [the build-speed benchmark](/bench/build/README.md) against stock Cargo + `mbx` (`1,157G` baseline).

## Hosts

- linux - requires Linux unprivileged user/mount namespaces (`CLONE_NEWUSER | CLONE_NEWNS`), XFS/CoW `FICLONE` reflink, and `bench/build` perf counters

## Related

- [ELF CGU and surgical overlay splicing and early cutoff in vango](/quest/m3/vango-elf-splicing.md) - pairs seeded incremental on the edited crate with 2 ms ELF splicing to skip downstream crates and linking
- [Waiting: a rustc fork](/quest/m4/fork.md) - records stock-`rustc` cross-worktree incremental reuse without a compiler fork
