# [L] Split moq's bindings per crate

## Goal

rust2-ffi exports crates under `--all-features` by default (honoring per-target feature limits where a target requires them, through a per-target exclusion the release builder gains, since today it passes one `features` input to every target) and, on targets that cannot dead-strip (dynamic registries and WASM), automatically publishes two native library variants (`default` and `all`) whenever a crate's `default` features are a strict subset of the full feature set, over per-crate binding packages and one native library per app. Static targets ship a single `all` archive and dead-strip. moq is the first consumer: it ships binding packages per crate (`moq-net`, `moq-mux`, `moq-video`, `moq-audio`) in every language, a default (net-only) app ships no codec, a full media app passes `moq-net` handles straight into `moq-mux`, `moq-video`, and `moq-audio`, and each type exports in exactly one package.

## Plan

[The multi-package report](/bench/ffi/multi-package.md) measured three layouts on a moq-net / moq-mux split of the stand-in.

- **One unified native library per app (selected).** It was the smallest and fastest to load: net+mux 23,301 KiB, loading in 261 us.
- **Co-versioned Rust dylibs:** 28,333 KiB for net+mux, +32% for net alone, and 3.3 to 4.6 times the load time. They need `-C prefer-dynamic`, a shipped `libstd-<hash>.so`, and no LTO.
- **Independent cdylibs:** +20% size. They can't work at all, since 1,101 of moq-mux's and hang's 2,885 callables take moq-net's live handles.

All three compare net against net plus mux. moq-video and moq-audio weren't in the stand-in, so verify their size and whether their C codecs dead-strip cleanly (and whether the `default` native build must omit optional codec crates rather than relying on linker dead-stripping alone, while preserving unified shared-crate features like `moq-net/async`).

Work, given the decided layout:

- Export under `--all-features` by default (honoring a per-target feature exclusion, a new release-builder input layered over `features`, where a target requires it, such as Android API 24 excluding `moq-video`'s API-26 `mediacodec` feature) so Cargo resolves features once per target and every crate in the family shares one unified ABI and contract hash. When a crate's `default` features equal that full set (or it has no optional features), ship a single native library. When `default` is a strict subset (for moq, `default` = net-only and `all` = full), ship both `default` and `all` native variants on targets that cannot dead-strip (dynamic registries and WASM), both reusing the full ABI unchanged. A crate's exported items depend on the whole family's features: net exported alone omits `Client` and `Server` when `moq-net/async` is off, whereas the full export includes both. So the `default` variant keeps every unified feature needed for the retained crates' full ABI (leaving only non-default crates' functions out), and packaging allows a binding to select `default` (`[V.0, V.1]` or the `default` package) only when the built `default` native library supplies that binding's entire required ABI (every item of that binding's contract the variant's build compiles, read from its `api.json`, not the library's symbol table, since Kotlin, Python, and Node builds export no C symbols); otherwise that binding requires `all` (`[V.1]`). Test it by checking that contract completeness and swapping `default` and `all` variants under one binding.
- The exporter writes each crate's binding as its own package or module: a Swift module, Go package, Kotlin package, Python module, and C/C++ header per crate. Each crate's C functions are named per crate (`moq_net_*`, `moq_mux_*`).
- The exporter learns which package owns a type from a lower package's `api.json` (`--import`), and names that type instead of exporting it again. Exported alone, mux re-exported 98 of net's types and 3,273 of its C functions.
- Static targets ship one `all` archive. A program naming only net's functions, linked from the net+mux archive with `--gc-sections`, came out within 0.6% of one linked from a net-only archive. Verify ld64's `-dead_strip` does the same for an iOS app from the XCFramework, and for a net-only Go program on macOS built with `-ldflags=-extldflags=-Wl,-dead_strip`, before documenting that flag.
- The web ships a `default` module beside the `all` one (for moq: 1,642 KiB brotli'd against 2,951).
- Per-language packagers publish per-crate packages over the in-tree shared `std` packages, plus automatic `default` and `all` native variants on targets that cannot dead-strip (dynamic registries and WASM) when `default` is a strict subset of the full feature set (while static targets publish one `all` archive).
- A family's packages build from one Cargo resolution per target, so each shared crate has the features the full feature set turns on: moq-mux turns on `moq-net/async`.
- The unsplit stand-in's JSR package is 18.74 MiB (93.69% of JSR's 20 MiB cap) after [kixel-ai/rust2#1641](https://github.com/kixel-ai/rust2/pull/1641), 1.26 MiB under it, while the last moq pin refresh added 2.3 MiB: the next refresh is expected to fail to publish until this split lands.
- Once the stand-in splits, drop `moq-size-limit-percent: 95` from `.github/workflows/nightly.yml` and the input from `bindings-test.yml`, restoring its 90% alert.

Decided 2026-11-29 (maintainer, [kixel-ai/rust2#1123](https://github.com/kixel-ai/rust2/pull/1123) pick and follow-up `/quest-plan`):

- ✅ Linking layout: one unified native library per app, with binding packages split per crate (rejected: co-versioned Rust dylibs on dynamic targets; one full library everywhere).
- ✅ General feature-driven variants (generalizing moq's net-only and full): rust2-ffi exports under `--all-features` by default (Cargo requires additive features; crates that fail under `--all-features` violate Cargo's contract), while honoring existing target-specific release feature limits where a target cannot link a feature (such as Android API 24 excluding API-26 `mediacodec`). Whenever a crate's `default` features are a strict subset of that full feature set, publish two native variants (`default` and `all`) sharing the unified ABI on targets that cannot dead-strip (dynamic registries and WASM), and one native package on static targets or when `default` equals the full set (rejected: hardcoding project-specific variant names; three variants such as net-only, net+mux, and full; defaulting stock crates to `default-features` only).
- ✅ Variant selection: Gradle chooses by version alone, with `V.0` for `default` and `V.1` for `all` (`1.0.1.0`/`1.0.1.1` for stable, `1.0.2-rc.1.0`/`1.0.2-rc.1.1` for prereleases, keeping the variant suffix after any prerelease tag), failing cross-release mixes at resolution via Gradle `strictly` pins (bindings whose full required ABI is supplied by `default` ask for `[V.0, V.1]`, bindings needing optional-feature symbols such as `moq-mux` ask for `[V.1]`). On pip and npm, ship two package names (`default` and `all`) and a loader preferring the fuller installed library (rejected: one package name with an extra or feature the app configures).
- ✅ Go: one module holding every crate's package and the `all` archive, plus a documented per-linker dead-strip flag (`-ldflags=-extldflags=-Wl,--gc-sections` on ELF and Windows MinGW GNU ld targets, `-ldflags=-extldflags=-Wl,-dead_strip` on Apple ones, verified on macOS before documenting) (rejected: a separate `default`/net-only Go module path).

Decided 2026-11-30 (maintainer, /quest-run):

- ✅ Share one runtime across a family's glue crates by publishing the runtime crate, `rust2-std`, to crates.io once per ABI number (rejected: one generated `std/` per exporter run).

Decided 2026-12-03 (maintainer, in the post-merge re-review):

- ✅ A target that cannot link a feature drops it through a per-target exclusion input to the release builder, layered over its one `features` input, so stock crates stay as they are (rejected: the facade owning a feature per platform floor; deciding when the quest starts).

## Required

- [Split rust2-ffi into stable per-language crates](/quest/m1/ffi-split/README.md) - avoids rebasing multi-package generator and packager changes across the monolith split

## Related

- [Binding package sizes](/bench/ffi/README.md#package-sizes) - a net-only variant is the largest single cut to a net-only package
