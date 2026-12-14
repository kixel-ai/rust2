# [S] Drop the tracer mode from a build-script run's cache key

## Goal

A build-script run's invocation key in `vango-shim`'s `script.rs` no longer includes whether the run is traced, and `Trace::probe` runs only on a miss, not on every lookup. Untraced environments (off Linux, or under another tracer) then reuse results stored by traced ones, and the reverse, for scripts that print `rerun-if-changed`.

## Plan

[kixel-ai/rust2#1698](https://github.com/kixel-ai/rust2/pull/1698) put the mode (`traced`/`untraced`) in the key so an untraced result never serves a traced run. Its round-2 review tiebreaker showed the split is unneeded: an untraced run never stores an entry keyed on traced reads, since a run that prints no `rerun-if-changed` line stays uncached when untraced, and a run that prints one keys only on its declared paths either way. The [maintainer split this change out](https://github.com/kixel-ai/rust2/pull/1698#issuecomment-7679550499) because it overrides that PR's plan line and deserves its own review.

- Drop the mode field from `invocation`, bump `VERSION`, and move `Trace::probe()` after the lookup so a hit pays no probe.
- Add a test that a result stored by an untraced run (filter unavailable) hits a traced lookup for a script that names its paths, and that a traced-read entry is never stored by an untraced run. See the test fail with the mode still in the key.
- Preserve the probe error on a miss. When a failed probe leaves an undeclared-input run uncached, report why in telemetry instead of counting it as an ordinary cache miss. Verify that a hit never probes and a declared-input run can still store when tracing is unavailable.
