# [M] Persistent vangod local daemon, refcounted CAS, and in-flight dedup

## Goal

Ship `vango/crates/vango-cache` and the persistent per-host `vangod` daemon binary providing an ActionResult-rooted, refcounted local CAS (<256 MiB bounded RAM, zero Postgres, zero orphaned-blob 404s by invariant), zero-copy reflink/hardlink restore without `./target` symlinks, multi-user Nix sandbox socket access, per-action dynamic input-set records, and in-flight cold-dependency deduplication with no host CPU/memory/test scheduler or PSI gates.

Non-goals: Cargo/rustc/cc shim wrapping (split to [shim-and-tracing](/quest/m0/vango-cache/shim-and-tracing.md)), remote HTTP/2 or S3 replication (split to [remote-hub-and-s3](/quest/m0/vango-cache/remote-hub-and-s3.md)), or `mbx-cache` wire/storage compatibility.

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Place the cache crates and binaries under `vango/` (`vango-cache`, `vangod`, `vango-shim`) in `m0` ahead of `m1` consumer work so fleet-wide `mbx` retirement starts paying off immediately and `m1/vango/` reuses the same store directly (rejected: `m1` only; promoting `vango`'s full Cargo replacement to `m0`; separate top-level `cache/` project directory).
- ✅ Keep host CPU/memory/test admission out of the cache (`quest gate` and OS cgroups own admission) and never replace `./target` with managed symlinks (rejected: reproducing `mbx`'s host scheduler, PSI gates, or symlinked managed targets).

Implementation:
- **Persistent per-host daemon (`vangod`) and local IPC:**
  - Listen on a fixed short Unix domain socket (e.g., `/run/vango/cache.sock` or `$XDG_RUNTIME_DIR/vango.sock`, avoiding `TMPDIR` 72-byte socket-path limits) with configurable group permissions so Nix build pool users (`nixbld1..N`) share one local store without `0600` permission errors. On Windows, listen on a local named pipe.
  - Provide a clean library client in `vango-cache` (used by `vango-shim`, `vango`, and `vango test`), plus `vangod status`, `vangod stats --json`, and `vangod gc` commands reporting local vs. remote hits separately alongside measured user+sys compile CPU time saved.
- **ActionResult-rooted CAS with refcounted blobs (zero 404s by invariant):**
  - Store large output blobs (`>= 128 KiB`) as immutable read-only (`0444`) BLAKE3 files under `cas/ab/cd/<digest>`, and inline small payloads (`< 128 KiB`: stdout, stderr, raw JSON compiler diagnostics, `build.rs` directives, depfiles) directly in the `ActionResult` record.
  - Maintain the local index in embedded SQLite (WAL mode) or `redb` (`actions(key, last_used, size, blob_digests)` and `blobs(digest, refcount, size)`), bounding daemon RSS under 256 MiB via streaming I/O and bounded page cache.
  - Commit an `ActionResult` in one atomic transaction only after verifying every referenced blob exists locally and incrementing its `refcount`. Evict strictly by oldest `ActionResult` LRU, decrementing blob refcounts and unlinking a blob only when `refcount == 0` so a live `ActionResult` can never reference a missing blob.
- **Per-action dynamic input-set index (no mutable `Cargo.lock` megablobs):**
  - Store dynamic dependency observations (`static_invocation_key -> [recent_input_sets]`, ~1 to 4 KiB each, capped per key) individually rather than aggregating a workspace into one mutable `Cargo.lock` JSON manifest, eliminating size-limit deadlocks, `cargo install` inheritance poisoning, and concurrent lost updates.
- **Zero-copy restore and in-flight deduplication:**
  - Restore outputs by staging beside the destination and atomically renaming: reflink (`FICLONE` on Linux XFS/btrfs, `clonefile` on macOS APFS, `FSCTL_DUPLICATE_EXTENTS_TO_FILE` on Windows ReFS) -> read-only hardlink (non-Windows, eligible non-mutable artifacts only) -> copy.
  - Deduplicate identical cold non-workspace compilations in flight by pre-discovery invocation digest (lease-backed with automatic release on client exit), with no CPU/memory permit pool or PSI throttling.
- **Verification:**
  - Unit, concurrency, crash-recovery, and randomized eviction property tests proving the 0-404 refcount invariant under concurrent commits and GC sweeps, multi-user Unix socket access, reflink/hardlink/copy restore parity, and bounded daemon RSS under large blob churn.
