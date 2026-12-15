# [M] Fix vangod lock contention, single-thread reactor, and remote pipelining

## Goal

Eliminate the concurrency and I/O bottlenecks in `vangod` and `vango-cache` before fleet and CI traffic lands on `nixos` and shared hosts: run a multi-threaded Tokio reactor, stop writing SQLite on every cache hit, move filesystem I/O and checkpoints off the index lock, coalesce and pipeline remote restores/uploads, and prevent `Error::Busy` storms under high `-j` Cargo builds.

Non-goals: replacing SQLite with an external database, changing the on-disk CAS digest format, or adding Hub TLS (tracked in [Hub TLS and nextest runner](/quest/m2/vango-ecosystem/hub-tls-and-nextest.md)).

## Plan

- **Daemon reactor and SQLite lock discipline (`vangod`, `vango-cache/src/store.rs`):**
  - Switch `vangod` from `#[tokio::main(flavor = "current_thread")]` to a bounded multi-threaded Tokio runtime.
  - Batch LRU `actions.used` updates in memory and flush periodically instead of running an `UPDATE` SQLite transaction on every `Store::pin` hit.
  - Move `open_blob`, `fs::read` of inline outputs, `create_dir_all`/`rename`, GC blob `unlink`s, and synchronous `wal_checkpoint(TRUNCATE)` outside `Store::state`'s SQLite mutex, and make Hub `get_action` honor the daemon work-pool slots instead of piling onto the SQLite mutex from 32 concurrent stream tasks.
  - Raise `RECENT_SETS` (e.g., 16–32) so multi-branch agent fleets sharing one invocation key do not evict active input observations.
- **IPC and local transfer overhead (`vango-cache/src/{client,daemon,restore}.rs`):**
  - Fetch all observations for `Request::Inputs` in one DB query instead of up to 5 separate lock acquisitions, reuse client connections across RPCs where possible, and raise or decouple `BUFFERS_PER_SOCKET` so `cargo -j 32` via `vango-shim` does not hit `Error::Busy`.
  - Pre-check existing local CAS blob digests before streaming 64 KiB chunks over IPC, and avoid spawning a `spawn_blocking` task per 64 KiB chunk.
  - Memoize per-mount reflink capability in `restore.rs` instead of creating a `TempDir` and failing `ioctl_ficlone` on every restored file on ext4/NTFS.
- **Remote Hub/S3 latency (`vango-cache/src/{daemon,remote}.rs`, `remote/{hub,s3}.rs`):**
  - Coalesce concurrent remote imports for the same `(scope, key)` via singleflight so parallel misses do not fetch the same manifest and blobs redundantly.
  - Pipeline/parallelize blob fetches and uploads within an action, fire Hub `DELETE /lease` asynchronously off the hit critical path, and cache `--remote-token` in memory (reloading on mtime change) instead of reading the file from disk on every HTTP request.
- **Measure before and after:** record before/after `vangod` CPU, p99 local/Hub restore latency, `Error::Busy` count, and peak RSS (`<256 MiB`) under `bench/build/vango-shim.sh` and a concurrent `-j 32` warm restore workload in [bench/build/README.md](/bench/build/README.md).
