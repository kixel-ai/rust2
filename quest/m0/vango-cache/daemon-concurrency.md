# [M] Measure and fix vangod lock contention, I/O stalls, and remote pipelining

## Goal

Profile and eliminate the measured concurrency and I/O bottlenecks in `vangod` and `vango-cache` before fleet and CI traffic lands on `nixos` and shared hosts: keep lock contention and `Error::Busy` rates bounded under high `-j` builds, batch hit-path LRU writes, move lock-independent filesystem I/O off the SQLite mutex while preserving GC/commit exclusion, and coalesce/pipeline remote restores and uploads.

Non-goals: replacing SQLite with an external database, changing the on-disk CAS digest format, or adding Hub TLS (tracked in [Hub TLS and hot-reloaded tokens](/quest/m2/vango-ecosystem/hub-tls.md)).

## Plan

- **Measure contention first:** reproduce realistic fleet and CI load (`bench/build/vango-shim.sh` plus concurrent `cargo -j 32` warm/cold builds and concurrent Hub restores) and attribute daemon CPU, SQLite lock wait, `Error::Busy` counts, and p99 restore latency before changing reactor or retention defaults.
- **SQLite lock discipline (`vango-cache/src/store.rs`, `daemon.rs`, `daemon/hub.rs`):**
  - Batch LRU `actions.used` updates in memory and flush periodically instead of running an `UPDATE` SQLite transaction on every `Store::pin` hit.
  - Move lock-independent filesystem I/O (`open_blob`, `fs::read` of inline outputs, staging copies) off `Store::state`'s SQLite mutex while preserving the GC/commit exclusion invariants documented in `store.rs:793-797`, and make Hub `get_action` honor the daemon work-pool slots instead of piling onto the SQLite mutex from 32 concurrent stream tasks.
  - Only switch `vangod` off `current_thread` Tokio or separate `RECENT_SETS` storage retention from per-lookup candidate caps (`store.rs:565-567` vs `client.rs:264-266`) where the profile shows reactor saturation or multi-branch observation eviction.
- **IPC and local transfer overhead (`vango-cache/src/{client,daemon,restore}.rs`):**
  - Fetch all observations for `Request::Inputs` in one DB query instead of up to 5 separate lock acquisitions, reuse client connections across RPCs where beneficial, and tune `BUFFERS_PER_SOCKET` / backpressure so `cargo -j 32` via `vango-shim` does not trip `Error::Busy`.
  - Pre-check existing local CAS blob digests before streaming 64 KiB chunks over IPC, and avoid spawning a `spawn_blocking` task per 64 KiB chunk.
  - Memoize per-mount reflink capability in `restore.rs` instead of creating a `TempDir` and failing `ioctl_ficlone` on every restored file on ext4/NTFS.
- **Remote Hub/S3 latency (`vango-cache/src/{daemon,remote}.rs`, `remote/{hub,s3}.rs`):**
  - Coalesce concurrent remote imports for the same `(scope, key)` via singleflight so parallel misses do not fetch the same manifest and blobs redundantly.
  - Pipeline/parallelize blob fetches and uploads within an action, fire Hub `DELETE /lease` asynchronously off the hit critical path, and cache `--remote-token` in memory (reloading on mtime change) instead of reading the file from disk on every HTTP request.
- **Measure before and after:** record before/after `vangod` CPU, p99 local/Hub restore latency, `Error::Busy` count, and peak RSS (`<256 MiB`) under `bench/build/vango-shim.sh` and the concurrent `-j 32` restore workload in [bench/build/README.md](/bench/build/README.md).
