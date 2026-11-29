# [L] Split moq's bindings per crate

## Goal

moq ships a binding package per crate (`moq-net`, `moq-mux`, `moq-video`, `moq-audio`) in every language, over one native library per app. A net-only app ships no codec, a media app passes `moq-net` handles straight into `moq-mux`, `moq-video`, and `moq-audio`, and each type exports in exactly one package.

## Plan

[The multi-package report](/bench/ffi/multi-package.md) measured three layouts on a moq-net / moq-mux split of the stand-in.

- **Recommended: one unified native library per app.** It was the smallest and fastest to load: net+mux 23,301 KiB, loading in 261 us.

All three compare net against net plus mux. moq-video and moq-audio weren't in the stand-in, so measure their size and whether their C codecs dead-strip before choosing the variants.
- **Co-versioned Rust dylibs:** 28,333 KiB for net+mux, +32% for net alone, and 3.3 to 4.6 times the load time. They need `-C prefer-dynamic`, a shipped `libstd-<hash>.so`, and no LTO.
- **Independent cdylibs:** +20% size. They can't work at all, since 1,101 of moq-mux's and hang's 2,885 callables take moq-net's live handles.

Work, given the recommended layout:

- The exporter writes each crate's binding as its own package or module: a Swift module, Go package, Kotlin package, Python module, Dart library, C# namespace, and C/C++ header per crate. Each crate's C functions are named per crate (`moq_net_*`, `moq_mux_*`). Each crate's ABI and contract hash come from the full family export, and every variant holding that crate reuses them unchanged. A crate's signatures depend on the whole family: net exported alone declares `moqnet_broadcast_Consumer_is_closed(self)`, but the family export adds a `status` pointer because mux's API makes the handle a checked one. So a net-only variant leaves the other crates' functions out of the family ABI, rather than exporting net alone. Test it by swapping variants under one binding.
- The exporter learns which package owns a type from a lower package's `api.json` (`--import`), and names that type instead of exporting it again. Exported alone, mux re-exported 98 of net's types and 3,273 of its C functions.
- Static targets ship one full archive. A program naming only net's functions, linked from the net+mux archive with `--gc-sections`, came out within 0.6% of one linked from a net-only archive. Verify ld64's `-dead_strip` does the same for an iOS app from the XCFramework, and for a net-only Go program on macOS built with `-ldflags=-extldflags=-Wl,-dead_strip`, before documenting that flag.
- The web ships a net-only module beside the full one: 1,642 KiB brotli'd against 2,951.
- `ffi/release/package.py` publishes per-crate packages over the [shared rs package](/quest/m1/ffi-rs/shared-rs.md), plus native variants.
- A family's packages build from one Cargo resolution, so each shared crate has the features every package turns on: moq-mux turns on `moq-net/async`.

Decided 2026-11-29 (maintainer, [kixel-ai/rust2#1123](https://github.com/kixel-ai/rust2/pull/1123) pick):

- ✅ Linking layout: one unified native library per app, with binding packages split per crate (rejected: co-versioned Rust dylibs on dynamic targets; one full library everywhere).
- ✅ Native variants (for registries that need one): net-only and full (rejected: net-only, net+mux, and full).
- ✅ Variant selection: Gradle and NuGet choose by version alone, with `V.0` net-only and `V.1` full (`1.0.1.0`/`1.0.1.1` for stable, `1.0.2-rc.1.0`/`1.0.2-rc.1.1` for prereleases, keeping the variant suffix after any prerelease tag), failing cross-release mixes at resolution via Gradle `strictly` pins and NuGet closed ranges (`moq-net` asks for `[V.0, V.1]`, `moq-mux` for `[V.1]`). On pip, npm, and pub, ship two package names and a loader preferring the fuller installed library (rejected: one package name with an extra or feature the app configures).
- ✅ Go: one module holding every crate's package and the full archive, plus a documented per-linker dead-strip flag (`-ldflags=-extldflags=-Wl,--gc-sections` on ELF and Windows MinGW GNU ld targets, `-ldflags=-extldflags=-Wl,-dead_strip` on Apple ones, verified on macOS before documenting) (rejected: a separate net-only Go module path).

## Required

- [Shared rs runtime package](/quest/m1/ffi-rs/shared-rs.md) - per-crate packages share `rs` types and one runtime

## Related

- [Shrink rust2-ffi binding packages](/quest/m1/ffi-size/README.md) - a net-only variant is the largest single cut to a net-only package
