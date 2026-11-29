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

## Waiting

- Maintainer: which native linking layout should moq's split use?
  - One unified native library per app, binding packages per crate (Recommended) - smallest and fastest everywhere measured, one linking model on every target; needs a variant choice on each registry
  - Co-versioned Rust dylibs on dynamic targets, unified elsewhere - each registry composes separately installed crates with no variant choice, at +22% size, 3.3 to 4.6 times the load time, a shipped `libstd`, and two linking models
  - One full library everywhere, binding packages per crate - no variants at all, but a net-only app on Android, desktop, Node, Dart, or C# ships every codec; the codec-bearing size is unmeasured, and on Linux the net+mux library was 23,301 KiB against net-only's 9,971
- Maintainer: which native variants does moq publish for the registries that need one?
  - Net-only and full (Recommended) - covers net-only apps and media apps with two builds per target
  - Net-only, net+mux, and full - also serves apps that mux without codecs, at a third build per target
- Maintainer: how does a registry that installs the newest allowed version (pip, npm, pub) choose the variant? Gradle and NuGet choose by version alone, with `V.0` net-only and `V.1` full (`1.0.1.0`/`1.0.1.1` for stable, `1.0.2-rc.1.0`/`1.0.2-rc.1.1` for prereleases, keeping the variant suffix after any prerelease tag). A cross-release mix fails at resolution: on Gradle because the family's packages pin each other `strictly`, and on NuGet because each binding bounds the native package with closed ranges naming only its own release's variants (`moq-net` asks for `[V.0, V.1]`, `moq-mux` for `[V.1]`), since an app's direct reference overrides an exact `[V]` pin between bindings with only warning NU1608 and a half-open upper bound admits the next release's prereleases.
  - Two package names and a loader preferring the fuller installed library (Recommended) - configless; a media app on React Native ships both libraries, and on pip downloads both
  - One package name and an extra or feature the app names - one library shipped, but a config choice every media app makes, which AGENTS.md counts as a gap
- Maintainer: how does a net-only Go app avoid linking codecs, given that cgo refuses `-Wl,--gc-sections` in `#cgo LDFLAGS`? With the flag a net-only program linked 11,353 KiB on Linux; without it, 24,782. The flag is for GNU/ELF linkers (Linux ELF targets and Windows MinGW's GNU ld, unmeasured); Apple's ld64 rejects it, so macOS and iOS take `-Wl,-dead_strip`, whose size effect is unmeasured. Go's `require` sets only minimum versions, so neither a variant chosen by version nor lockstep between separately versioned `net` and `mux` modules survives an app upgrading one of them.
  - One module holding every crate's package and the full archive, plus a documented per-linker flag: `-ldflags=-extldflags=-Wl,--gc-sections` on ELF and Windows MinGW GNU ld targets, `-ldflags=-extldflags=-Wl,-dead_strip` on Apple ones (Recommended) - one version, so lockstep and one archive hold across releases; a net-only consumer must know its platform's flag
  - A separate net-only module path - configless for net-only apps, but its `net` handles are distinct Go types from the full module's, so a library typed against one can't serve the other

## Required

- [Shared rs runtime package](/quest/m1/ffi-rs/shared-rs.md) - per-crate packages share `rs` types and one runtime

## Related

- [Shrink rust2-ffi binding packages](/quest/m1/ffi-size/README.md) - a net-only variant is the largest single cut to a net-only package
