# [S] Bring moq stand-in JSR web package below nightly size gate

## Goal

Bisect the `moq` stand-in JSR web package's recent growth past 90% of JSR's 20 MiB cap and restore nightly `Binding packages / moq stand-in / web` to green with headroom below the hard cap. Non-goal: splitting `moq-ffi` into separate packages, which [moq-packages](/quest/m1/ffi-rs/moq-packages.md) owns.

## Plan

Decided 2026-12-06 (maintainer, `/quest-import` on [#1454](https://github.com/kixel-ai/rust2/issues/1454)):

- ✅ Bisect `becbdcd4..b4b17edb` and fix any unintended regression; if the growth is organic, shrink Wasm/TS output only if needed or raise the stand-in's nightly alert threshold to 95% while [moq-packages](/quest/m1/ffi-rs/moq-packages.md) is open (rejected: always shrinking Wasm/TS back below 90% even on organic growth; skipping bisect and raising the alert threshold to 100%).

Implementation notes:

- Measure `ffi/release/package.py`'s `out/jsr` file breakdown (Wasm vs generated TS/d.ts vs runtime) across `becbdcd4` and `b4b17edb` (and `HEAD`) to see what drove the ~3.15 MiB growth since the 16.04 MiB baseline in `bench/ffi/README.md`.
- Check whether `CARGO_PROFILE_RELEASE_OPT_LEVEL=s` in `ffi/release/package.py:5031-5036` is being shadowed by `moq`'s workspace `profile.release`, or whether recent glue/std changes inflated Wasm or TS output.
- Validate with the nightly `Binding packages / moq stand-in / web` packaging command (`size-limit-percent: 90`, or `95` if growth is purely organic and headroom below JSR's 20 MiB hard cap is safe).

## Related

- [Split moq-ffi into per-crate packages](/quest/m1/ffi-rs/moq-packages.md) - splits the monolithic `moq-ffi` stand-in into smaller packages

## Closes

- [#1454](https://github.com/kixel-ai/rust2/issues/1454)
