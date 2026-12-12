# [S] Queue remote restores in the daemon instead of bounding lookups in vango

## Goal

Two `vango` builds sharing one daemon restore every action its remote holds, instead of the lookups past the daemon's eight remote restore slots waiting 5 s and compiling locally. `vango`'s `Cache.lookups` semaphore today mirrors the daemon's slot count as a client constant (`vango/crates/vango/src/cache.rs`), which holds only for one client per daemon.

Non-goals: changing the `vango-cache` wire format.

## Plan

- `Daemon::import` (`vango/crates/vango-cache/src/daemon.rs`) waits for a remote restore slot in arrival order, as committed uploads wait for a pool slot, rather than timing out after `QUEUE`. A closed link gate still answers a miss at once.
- Delete `Cache.lookups` and its constant; keep only a connection bound under the daemon's per-socket cap.
- Test two concurrent `vango` builds on one cold daemon with a remote: both restore with nothing compiled.

## Waiting

- Maintainer: should a slow but still progressing remote make lookups queue rather than fall back to compiling locally after 5 s?
  - Queue in the daemon (Recommended) - every shared-daemon build restores what the remote holds, and a faulting remote still closes the gate
  - Keep the 5 s fallback - a lookup waits at most 5 s for a restore slot before compiling locally, though a slow transfer it starts can still delay the build, and builds sharing a daemon compile what the remote already holds

Found in [PR #1658](https://github.com/kixel-ai/rust2/pull/1658).
