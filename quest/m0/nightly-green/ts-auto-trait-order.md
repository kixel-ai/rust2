# [M] Name a trait object's auto traits in an order std's build cannot change

## Goal

The translator names every type identically whether std comes from the flake's MIR sysroot
or from the toolchain, so Nightly's "Packages" step "Fixtures without the sysroot" matches
the snapshots the sysroot wrote.

## Plan

Failing since 2026-11-14, every run
([job 142115466922](https://github.com/kixel-ai/rust2/actions/runs/46494457546/job/142115466922)):

```
lang/dyns: core/result.ts differs from its snapshot; rerun with UPDATE_EXPECT=1
- import { drop$Result_sync_Arc_u32_sync_Arc_dyn_Any_marker_Sync_marker_Send, ... }
+ import { drop$Result_sync_Arc_u32_sync_Arc_dyn_Any_marker_Send_marker_Sync, ... }
- export function ok$1oks8md(...)
+ export function ok$14dj9nd(...)
```

Earlier runs also failed `lang/errors` and `task` the same way. The step runs the fixtures
with `RUST2_TS_SYSROOT=` so they check std in their own target directories, as outside Nix.
The likely cause: rustc sorts a trait object's auto traits by their `DefPathHash`, which hashes std's crate
identity and so differs between the sysroot's std and the toolchain's; the name (and the hash
suffix derived from it) follows that order. It began on 2026-11-14, right after
[#729](https://github.com/kixel-ai/rust2/pull/729) bumped the nightly to 2026-11-12 and
regenerated the snapshots under the sysroot; no translator change in that range touches
naming. Confirm the hash dependence before fixing.

The fix orders auto traits (and anything else the name or its hash reads) by a key both
builds share, such as the trait's path, and regenerates the snapshots once under each std to
prove they agree. Grep the naming code for other `DefId`- or hash-ordered iteration while
there. Reproduce with `nix develop --command env RUST2_TS_SYSROOT= just ts test --test
fixtures` and validate with it and the plain `just ts test`.

Culprit: [#729](https://github.com/kixel-ai/rust2/pull/729), the nightly bump whose
snapshots baked in the sysroot's order (found by check).

## Related

- [Nightly bump](/quest/m0/nightly-bump.md) - the next bump regenerates these snapshots, so
  it must not undo this
