# [M] Persistent vangod local daemon, refcounted CAS, and in-flight dedup

## Goal

Ship `vango/crates/vango-cache` and the persistent per-host `vangod` daemon binary providing an ActionResult-rooted, refcounted local CAS (<256 MiB bounded RAM, zero Postgres, zero local orphaned-blob 404s by invariant), trust-isolated namespaces per client role (so Nix sandbox or agent writes can never poison trusted merge-queue/release caches), raw JSON diagnostic storage and warn-to-deny replay helpers, zero-copy reflink/hardlink restore without `./target` symlinks, per-action dynamic input-set records, and validated in-flight cold-dependency deduplication with no host CPU/memory/test scheduler or PSI gates.

Non-goals: Cargo/rustc/cc shim wrapping (split to [shim-and-tracing](/quest/m0/vango-cache/shim-and-tracing.md)), remote HTTP/2 or S3 replication (split to [remote-hub-and-s3](/quest/m0/vango-cache/remote-hub-and-s3.md)), or `mbx-cache` wire/storage compatibility.

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Place the cache crates and binaries under `vango/` (`vango-cache`, `vangod`, `vango-shim`) in `m0` ahead of `m1` consumer work so fleet-wide `mbx` retirement starts paying off immediately and `m1/vango/` reuses the same store directly (rejected: `m1` only; promoting `vango`'s full Cargo replacement to `m0`; separate top-level `cache/` project directory).
- ✅ Keep host CPU/memory/test admission out of the cache (`quest gate` and OS cgroups own admission) and never replace `./target` with managed symlinks (rejected: reproducing `mbx`'s host scheduler, PSI gates, or symlinked managed targets).

Implementation:
- **Persistent per-host daemon (`vangod`), local IPC, and trust-tier isolation:**
  - For shared multi-user Linux hosts, listen on fixed short system Unix sockets under `/run/vango/` (never `$XDG_RUNTIME_DIR`, which is `0700` per-user and absent for `nixbld*`; allow `$XDG_RUNTIME_DIR/vango.sock` only as a single-user local fallback, and a local named pipe on Windows).
  - Bind each client's trust tier via `SO_PEERCRED` (UID/GID) and/or dedicated sockets (e.g., `/run/vango/nix.sock`, `/run/vango/agent.sock`, `/run/vango/ci-public.sock`, `/run/vango/ci-private.sock`) so every commit is scoped to its submitter's namespace and remote write grant. Untrusted Nix sandbox builds (`nixbld*`) and agent sessions can read trusted namespaces but cannot write action mappings into merge-queue or release namespaces; `nixbld*` gets read-only access to trusted namespaces plus an isolated scratch namespace if local reuse is enabled.
  - Provide a clean library client in `vango-cache` (used by `vango-shim`, `vango`, and `vango test`), including the shared raw JSON diagnostic format and post-compile warn-to-deny replay evaluator, plus `vangod status`, `vangod stats --json`, and `vangod gc` commands reporting local vs. remote hits separately alongside measured user+sys compile CPU time saved.
- **ActionResult-rooted CAS with refcounted blobs and pinned restores:**
  - Store large output blobs (`>= 128 KiB`) as immutable read-only (`0444`) BLAKE3 files under `cas/ab/cd/<digest>`, and inline small payloads (`< 128 KiB`: stdout, stderr, raw JSON compiler diagnostics, `build.rs` directives, depfiles) directly in the `ActionResult` record.
  - Maintain the local index in embedded SQLite (WAL mode) or `redb` (`actions(namespace, key, last_used, size, blob_digests)` and `blobs(digest, refcount, size)`), bounding daemon RSS under 256 MiB via streaming I/O and bounded page cache.
  - Commit an `ActionResult` in one atomic transaction only after verifying every referenced blob exists locally and incrementing its `refcount`. Evict strictly by oldest `ActionResult` LRU, decrementing blob refcounts and unlinking a blob only when `refcount == 0` and no active read lease pins the action.
  - Pin every resolved `ActionResult` and its blobs behind a short-lived read lease (local restore or remote transfer snapshot) until transfer completes so concurrent GC can never unlink a blob mid-restore.
- **Per-action dynamic input-set index (no mutable `Cargo.lock` megablobs):**
  - Store dynamic dependency observations (`(namespace, static_invocation_key) -> [recent_input_sets]`, ~1 to 4 KiB each, capped per key) individually rather than aggregating a workspace into one mutable `Cargo.lock` JSON manifest, eliminating size-limit deadlocks, `cargo install` inheritance poisoning, and concurrent lost updates.
- **Zero-copy restore and validated in-flight deduplication:**
  - Restore outputs by staging beside the destination and atomically renaming: reflink (`FICLONE` on Linux XFS/btrfs, `clonefile` on macOS APFS, `FSCTL_DUPLICATE_EXTENTS_TO_FILE` on Windows ReFS) -> read-only hardlink (non-Windows, eligible non-mutable artifacts only) -> copy.
  - Deduplicate identical cold non-workspace compilations in flight by using the pre-discovery invocation digest (scoped by namespace) only to elect a single producer; once the producer publishes its discovered input set and result, every waiting worktree validates the producer's discovered input digests against its own local files before accepting the result, compiling locally immediately if any input differs (preventing cross-worktree corruption on non-member path dependencies). No CPU/memory permit pool or PSI throttling.
- **Verification:**
  - Unit, concurrency, crash-recovery, and randomized eviction property tests proving: the refcount + read-lease invariant under concurrent commits/restores/GC sweeps, `SO_PEERCRED`/socket namespace isolation (verifying `nixbld`/agent clients cannot write trusted namespaces), multi-user `/run/vango/` socket access, in-flight dedup rejection when two worktrees have differing path-dependency sources, post-compile warn-to-deny diagnostic replay, reflink/hardlink/copy restore parity, and bounded daemon RSS under large blob churn.
