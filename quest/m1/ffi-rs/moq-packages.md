# [L] Split moq's bindings per crate

## Goal

rust2-ffi exports crates under `--all-features` by default and automatically publishes two native library variants (`default` and `all`) whenever a crate's `default` features are a strict subset of `--all-features`, over per-crate binding packages and one native library per app. moq is the first consumer: it ships binding packages per crate (`moq-net`, `moq-mux`, `moq-video`, `moq-audio`) in every language, a default (net-only) app ships no codec, a full media app passes `moq-net` handles straight into `moq-mux`, `moq-video`, and `moq-audio`, and each type exports in exactly one package.

## Plan

[The multi-package report](/bench/ffi/multi-package.md) measured three layouts on a moq-net / moq-mux split of the stand-in.

- **One unified native library per app (selected).** It was the smallest and fastest to load: net+mux 23,301 KiB, loading in 261 us.
- **Co-versioned Rust dylibs:** 28,333 KiB for net+mux, +32% for net alone, and 3.3 to 4.6 times the load time. They need `-C prefer-dynamic`, a shipped `libstd-<hash>.so`, and no LTO.
- **Independent cdylibs:** +20% size. They can't work at all, since 1,101 of moq-mux's and hang's 2,885 callables take moq-net's live handles.

All three compare net against net plus mux. moq-video and moq-audio weren't in the stand-in, so verify their size and whether their C codecs dead-strip cleanly (and whether the `default` native build must omit optional codec crates rather than relying on linker dead-stripping alone, while preserving unified shared-crate features like `moq-net/async`).

Work, given the decided layout:

- Export under `--all-features` by default so Cargo resolves features once and every crate in the family shares one unified ABI and contract hash. When a crate's `default` features equal `--all-features` (or it has no optional features), ship a single native library. When `default` is a strict subset of `--all-features` (for moq, `default` = net-only and `all` = full), ship both `default` and `all` native variants on targets that cannot dead-strip (dynamic registries and WASM), both reusing the `--all-features` ABI unchanged. A crate's signatures depend on the whole family: net exported alone declares `moqnet_broadcast_Consumer_is_closed(self)`, but the family export adds a `status` pointer because mux's API makes the handle a checked one. So the `default` variant leaves non-default crates' functions out of the `--all-features` ABI rather than exporting `default` alone. Test it by swapping `default` and `all` variants under one binding.
- The exporter writes each crate's binding as its own package or module: a Swift module, Go package, Kotlin package, Python module, Dart library, C# namespace, and C/C++ header per crate. Each crate's C functions are named per crate (`moq_net_*`, `moq_mux_*`).
- The exporter learns which package owns a type from a lower package's `api.json` (`--import`), and names that type instead of exporting it again. Exported alone, mux re-exported 98 of net's types and 3,273 of its C functions.
- Static targets ship one `all` archive. A program naming only net's functions, linked from the net+mux archive with `--gc-sections`, came out within 0.6% of one linked from a net-only archive. Verify ld64's `-dead_strip` does the same for an iOS app from the XCFramework, and for a net-only Go program on macOS built with `-ldflags=-extldflags=-Wl,-dead_strip`, before documenting that flag.
- The web ships a `default` module beside the `all` one (for moq: 1,642 KiB brotli'd against 2,951).
- `ffi/release/package.py` publishes per-crate packages over the [shared rs package](/quest/m1/ffi-rs/shared-rs.md), plus automatic `default` and `all` native variants when `default` is a strict subset of `--all-features`.
- A family's packages build from one Cargo resolution, so each shared crate has the features `--all-features` turns on: moq-mux turns on `moq-net/async`.

Decided 2026-11-29 (maintainer, [kixel-ai/rust2#1123](https://github.com/kixel-ai/rust2/pull/1123) pick and follow-up `/quest-plan`):

- ✅ Linking layout: one unified native library per app, with binding packages split per crate (rejected: co-versioned Rust dylibs on dynamic targets; one full library everywhere).
- ✅ General feature-driven variants (generalizing moq's net-only and full): rust2-ffi exports under `--all-features` by default (Cargo requires additive features; crates that fail under `--all-features` violate Cargo's contract). Whenever a crate's `default` features are a strict subset of `--all-features`, publish two native variants (`default` and `all`) sharing the unified `--all-features` ABI on registries that cannot dead-strip; when `default` equals `--all-features`, publish one native package (rejected: hardcoding project-specific variant names; three variants such as net-only, net+mux, and full; defaulting stock crates to `default-features` only).
- ✅ Variant selection: Gradle and NuGet choose by version alone, with `V.0` for `default` and `V.1` for `all` (`1.0.1.0`/`1.0.1.1` for stable, `1.0.2-rc.1.0`/`1.0.2-rc.1.1` for prereleases, keeping the variant suffix after any prerelease tag), failing cross-release mixes at resolution via Gradle `strictly` pins and NuGet closed ranges (`default`-level bindings ask for `[V.0, V.1]`, optional-feature bindings such as `moq-mux` ask for `[V.1]`). On pip, npm, and pub, ship two package names (`default` and `all`) and a loader preferring the fuller installed library (rejected: one package name with an extra or feature the app configures).
- ✅ Go: one module holding every crate's package and the `all` archive, plus a documented per-linker dead-strip flag (`-ldflags=-extldflags=-Wl,--gc-sections` on ELF and Windows MinGW GNU ld targets, `-ldflags=-extldflags=-Wl,-dead_strip` on Apple ones, verified on macOS before documenting) (rejected: a separate `default`/net-only Go module path).

## Required

- [Shared rs runtime package](/quest/m1/ffi-rs/shared-rs.md) - per-crate packages share `rs` types and one runtime

## Related

- [Shrink rust2-ffi binding packages](/quest/m1/ffi-size/README.md) - a net-only variant is the largest single cut to a net-only package
