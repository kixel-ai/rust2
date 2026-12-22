# Multi-package rust2-ffi exports

How to split a monolithic [rust2-ffi](/ffi/README.md) facade such as moq-ffi into packages
(`moq-net`, `moq-mux`, `moq-video`, `moq-audio`) that share one `rs` runtime and pass each
other's handles, measured on a prototype that splits moq's stand-in facade into `moq-net` and
the `moq-mux` that depends on it.

Measured 2026-11-29 on **desktop** (Intel Core Ultra 7 270K Plus, 24 threads, Linux x86_64)
at rust2 `00889f4d` and moq `1aa86d5e`, at a 1-minute load average of 28 to 60. The exporter
ran on its nightly (1.102.0, 2026-11-11), and the native libraries built with the dev shell's
Rust 1.98.1 and GCC 16.2.0. Wasm modules built on the nightly. Sizes don't depend on load;
the load-time column does, so read it as ratios.

"Full" below means net plus mux: moq-video and moq-audio aren't in the stand-in. The
[Apple experiment](#apple-codecs) measures those separately.

## Summary

| design call | answer the measurements support |
|---|---|
| 1. Linking strategy | Neither A's dylib split nor B's independent cdylibs. Ship **one unified native library per family** on every target and split only the **binding packages**, one per crate, over a shared `rs` package. A unified library is the smallest and fastest to load of the three. Strategy A's dylibs cost +22% for net+mux, +32% for net only, and 3.3 to 4.6 times the load time. Strategy B can't pass moq-net's live handles into moq-mux at all. |
| 2. Optional crates on static and WASM targets | **Static targets (iOS XCFramework, Go, C):** ship one full archive, and let each app's linker dead-strip what its imported binding packages don't name. A net-only program linked from the net+mux archive comes out within 0.6% of one linked from a net-only archive. Go's cgo link only dead-strips when the consumer passes `-extldflags=-Wl,--gc-sections` on ELF targets (and Windows MinGW GNU ld, unmeasured); Apple's ld64 takes `-Wl,-dead_strip` instead, measured below. **WASM:** a wasm module keeps everything it exports, so the web needs a net-only module variant beside the full one: 1,642 KiB brotli'd against 2,951. |
| 3. `rs` contract and versioning | One `rs` Rust runtime per native library, compiled in once and never vendored per crate. Prefix-free `rs` binding packages, versioned by an `rs` ABI number that the library reports and each binding checks once at load. Each type exports in exactly one package. Crates of one family ship in lockstep. An owned buffer always returns to the library that allocated it, through an owner vtable. |

Strategy A is still the only option that lets a package manager compose separately installed
crates with no variant selection. If the maintainer weighs that above size and load time, it's
the alternative. Strategy B isn't viable for moq.

## The prototype

The measured revision's `just ffi standin "" web` wrote moq-ffi's stand-in without moq-tokio.
The prototype used three facades.

- **mono**: the stand-in at that pin, re-exporting kio's waiter and clock, moq-net, moq-pattern,
  hang, and moq-mux under the prefix `moq`.
- **net**: kio's items, moq-net, and moq-pattern alone, under `moqnet`.
- **mux**: hang and moq-mux alone, under `moqmux`.

Each was exported with `--out` for the host. For Strategy A, the net export's glue crate was
rebuilt as a Rust `dylib`, and the mux export's glue as a `cdylib` that depends on it, both in
one Cargo workspace ([Reproducing](#reproducing)).

### What the split exports

| export | types | C functions (C ABI only) | all C functions, every binding feature |
|---|---|---|---|
| mono | 487 | 6,325 | 17,992 |
| net | 188 | 2,075 | 5,807 |
| mux | 400 | 5,418 | 15,458 |

Exported alone, mux reaches moq-net's types through its signatures and exports them again by
their own crates' paths: 98 of them, 90 from `moq_net`, 4 from `kio`, and 4 from
`moq_pattern`. That's 3,273 C functions net already exports (5,807 + 15,458 − 17,992).
Of mux's and hang's 2,885 functions and methods, **1,101 take or return one of those types**:
1,072 name a `moq_net` type, led by `track::Producer` (285), `moq_net::Error` (242),
`track::Subscriber` (86), `track::Demand` (61), and `track::Info` (55). Two of mux's records
hold one in a field. So mux's API is about moq-net handles, not beside them. Any split has to
let a handle net made cross into mux's Rust code as the same Rust value.

### Feature unification

A net-only facade doesn't build the moq-net that mono does. moq-mux turns on `moq-net/async`,
and without it moq-net keeps `auth` private, so the net-only export refused three methods with
`type not reachable from the crate root moq_net::auth::Credential`. Every package of a family
has to build each shared crate with the union of the features any of them turn on, which is
what one Cargo resolution of the whole family gives. Independently built packages (Strategy B)
resolve features apart, so even at one version their moq-net is a different API.

## Strategy A: co-versioned Rust dylibs

rustc refuses the obvious layout. A Rust `dylib` links std statically unless told otherwise, so
the mux cdylib that depends on it fails with `cannot satisfy dependencies so std only shows up
once`, for every crate of std. It builds only with `-C prefer-dynamic`, which links the
toolchain's `libstd-<hash>.so`, and that has to ship beside the libraries. `-C prefer-dynamic`
also refuses LTO (`cannot prefer dynamic linking when performing LTO`), so the family builds
with `lto = false`. Without LTO the mono library comes out 3.6% larger
(24,141 KiB against 23,301), so LTO is the smaller of A's costs.

The dylib also carries rustc's crate metadata in a `.rustc` section: 2,331 KiB of net's
14,109. Only a downstream compile needs it, so a release would strip it with
`objcopy --remove-section=.rustc`. The stripped library still loads and links mux.

### Size

Native libraries, `strip --strip-all`, each gzipped alone at level 6:

| layout | net-only app | net + mux app | net + mux, gzip |
|---|---|---|---|
| mono, fat LTO (today) | 23,301 KiB | 23,301 KiB | 9,219 KiB |
| net-only unified library, fat LTO | **9,971 KiB** | | |
| mono, no LTO | | 24,141 KiB | 9,044 KiB |
| A: `libmoqnet.so` (no `.rustc`) + `libmoqmux.so` + `libstd.so` | 13,163 KiB | 28,333 KiB | 10,314 KiB |
| B: `libmoqnet.so` + `libmoqmux.so`, each fat LTO | 9,971 KiB | 27,892 KiB | 11,212 KiB |

A's net-only app ships 32% more than a unified net-only library (13,163 against 9,971 KiB):
`libstd.so` is 1,385 KiB of it. The rest is what a dylib keeps for any dependent, which is
every Rust item reachable from another crate, with no LTO to drop the unused ones. A's net+mux
app ships 22% more than mono (28,333 against 23,301 KiB). Of that, 541 KiB is mux's glue for
the 98 net types it exports again, which an `--import <net>/api.json` would remove. The
remaining `.text` is 1,104 KiB larger than mono's without LTO (20,681 against 19,577 KiB), since
each library instantiates the generics it uses for itself, and stable Rust can't share them
across a dylib in a release build.

### Load and symbols

Time to `dlopen` the libraries with `RTLD_NOW` from a C program, median of 101 runs at a load
average of 28 to 30, with the page cache warm:

| layout | net-only | net + mux | relocations | dynamic symbols defined |
|---|---|---|---|---|
| mono, fat LTO | | 261 us | 5,079 | 6,325 |
| B, fat LTO | 130 us | 327 us | 2,890 + 3,737 | 2,075 + 5,418 |
| A, no LTO | 605 us | 862 us | 9,070 + 7,096 + 2,129 (std) | 5,546 + 5,418 + 1,796 (std) |

A's net dylib exports 3,471 mangled Rust symbols beside its 2,075 C functions, and binds them
through the GOT. Its net-only load costs 4.6 times what a unified net library's does, and
net+mux 3.3 times mono's. Both are under a millisecond, once per process.

### What A asks of each platform

A is also a second linking model, beside the unified one that iOS, Go, and wasm need anyway.
Each dynamic target's packaging has to learn it. These points follow from each tool's documented
behavior; only Linux was built here:

- **All:** `libstd-<hash>.so` (`std-<hash>.dll` on Windows) names the exact rustc build, so
  every library of a family, on every target, must come from one toolchain and one Cargo
  resolution, and pin the others exactly. A rustc bump re-releases the whole family.
- **Android:** each AAR holds its own `.so`s, so `libstd` and `libmoqnet.so` must live in the
  lowest AAR alone, or Gradle fails on two files at one `lib/<abi>/` path. API 24's linker
  resolves `DT_NEEDED` from the app's own library directory, so the load order needs nothing
  more.
- **Python:** `auditwheel`, `delocate`, and `delvewheel` each graft a renamed private copy of
  every external library into the wheel being repaired. A `moq-mux` wheel would then load its
  own `libmoqnet` and `libstd`, which is a second copy of each. Each repair would need
  `--exclude` (`--no-dll` in delvewheel), and a loader that finds the `moq-net` wheel's
  library by path, or preloads it with `RTLD_GLOBAL`.
- **Node:** needs a dependent library resolved from another package's directory: an
  `$ORIGIN`-relative rpath into the sibling npm package.
- **Windows:** a DLL exports at most 65,535 symbols. The prototype's 5,546 is far below that,
  but A's export count grows with every crate a family adds, which no unified library has to
  watch.

## Strategy B: independent C-ABI cdylibs

### Duplicated code

B's net+mux app ships 4,591 KiB more than mono (27,892 against 23,301 KiB, +20%). That's
std, moq-net, kio, and their dependencies, compiled into both libraries. Each further package
adds its own copy.

### What breaks

- **mux's API can't take net's handles.** The 1,101 mux and hang functions above take or
  return moq-net's types, and moq-mux's code calls their Rust methods directly. A
  `track::Producer` that net made is net's moq-net value; mux's code can only operate on its
  own copy's. Importing net's types as opaque C handles (`--import net/api.json`) works for a
  binding calling mux, but not for moq-mux itself. That would mean rewriting moq-mux, hang,
  moq-video, and moq-audio against a C-ABI moq-net, and [AGENTS.md](/AGENTS.md) takes stock
  crates as they are.
- **Process-global state forks.** kio hands out waiter ids from one `static NEXT`, keys the
  clocks it installs by tokio runtime id in a global map, and keeps its coop budget and
  deadlines in thread locals. Two copies hand out colliding waiter ids and don't see each
  other's clocks. rust2's own `rt` does the same with its borrow table, thread ids, and
  nurseries: an exclusive borrow taken through mux's `rt` is invisible to net's.
- **Raw static archives can't link together.** A C program linking Cargo's own `libmoqnet.a`
  and `libmoqmux.a` fails with `multiple definition of rust_eh_personality`,
  `std::panicking::EMPTY_PANIC`, and `std::sys::args::unix::imp::ARGV_INIT_ARRAY`. The release
  packager's `hide` in `ffi/release/package.py` renames every non-ABI global of an Apple or ELF
  archive, so released archives with distinct C symbols do link side by side there. Windows
  archives keep every symbol, so they still collide (`ffi/release/README.md`). Each still carries its own std, moq-net, and kio state,
  which is the reason above, and wasm can't share memory between modules.
- **Each crossing becomes a C call.** Each mux operation on a net value would cost a C call
  where Rust inlines it today. In [the binding benchmark](README.md#calls-ns-per-call-cpu-time-load-average),
  a `u64` getter costs C 10 ns against Rust's 0.4, and a handle call 18 against 9.

B's owner vtables (a `free` on `rs.Buf`, opaque foreign `rs.Vec`s) are still the right way for
a buffer to cross between libraries that share no allocator. That case comes back below,
between unrelated rust2 families in one process.

## The unified library on static and WASM targets

A unified library, net-only or full, is one Rust compile of the crates it holds, so the
question is only how an app that needs net alone avoids shipping codecs.

**Static archives dead-strip.** The rust2 glue builds with one codegen unit and fat LTO, and
rustc emits a section per function. So a linker that drops unreferenced sections keeps only
what the program names. Linking C programs that take the address of each listed C function,
stripped:

| program | functions named | linked against | `--gc-sections` | size |
|---|---|---|---|---|
| all of mono's | 6,325 | `libmoq.a`, full | yes | 23,013 KiB |
| net's alone | 2,075 | `libmoq.a`, full | yes | **9,953 KiB** |
| net's alone | 2,075 | `libmoqnet.a`, net-only | yes | 9,897 KiB |
| net's alone | 2,075 | `libmoq.a`, full | no | 22,885 KiB |

So the net+mux archive costs a net-only program 0.6%, provided its binding names only net's
functions. Go already writes a package per crate. Xcode and SwiftPM dead-strip release
links by default (`-dead_strip`).

**Go doesn't, by default.** A Go program importing only the mono export's `net` package links
24,782 KiB with plain `go build -ldflags="-s -w"`, and one importing `net` and `mux` 25,554 KiB.
With `-ldflags="-s -w -extldflags=-Wl,--gc-sections"`, they're 11,353 and 24,222 KiB. cgo
refuses `-Wl,--gc-sections` in a package's `#cgo LDFLAGS` (`invalid flag`, under its flag
allowlist), so the export can't set it. The flag is for GNU/ELF linkers (Linux ELF targets
and Windows MinGW's GNU ld, unmeasured): Apple's ld64 rejects it, so a macOS or iOS Go build
needs `-extldflags=-Wl,-dead_strip` instead.

### Apple codecs

On Apple Silicon, run `just ffi standin`, then `quest gate bash bench/ffi/apple-size.sh`
and repeat with arguments `fat` and `thin` in the dev shell. Set `IOS_STD` to the matching iOS
rust-std prefix if the toolchain lacks that target. The probe exports three C functions
that open a moq-net origin and the moq-video and moq-audio encoders. It measures the
codec dependencies in isolation from generated binding overhead. Both configurations
enable `moq-net/async`. The video build enables vendored OpenH264. Audio uses the pinned
Rust kodecs-opus implementation. This does not measure libvpx or C libopus.

On mini with Rust 1.98.1 the stripped arm64 macOS dylib with fat LTO was 914,512 bytes
for net, 1,569,024 with video, 1,327,888 with audio and 1,965,696 with both. Omit the
optional crates from the default dynamic build. Their entry points keep both codecs live.

The iOS link takes the device archive out of an XCFramework. The macOS Go link uses
`-ldflags="-s -w -extldflags=-Wl,-dead_strip"`. Both use ld64. Sizes in bytes:

| Caller and archive | iOS, fat LTO | Go, fat LTO | iOS, LTO off | Go, LTO off |
|---|---:|---:|---:|---:|
| Net from net | 940,088 | 2,110,338 | 1,236,376 | 2,505,730 |
| Net from all | 993,832 | 2,171,186 | 1,236,392 | 2,505,698 |
| Both encoders from all | 1,979,200 | 3,243,154 | 2,401,944 | 3,783,538 |

With fat LTO and one codegen unit, both net-only links dropped the encoder entry
points but kept 66 Wels symbols and four Opus data arrays. With LTO off, 16 codegen
units, neither net-only link retained any Wels or kodecs-opus
symbols in the live portion of its link map. The media controls retained both encoder
entry points. Without the linker flag, Go linked 3,341,282 bytes from the fat archive
and 12,767,938 bytes from the split one. Check the maps as well as size when changing
the archive layout.

ThinLTO with 16 codegen units also removed every measured codec symbol. The
net-only iOS executable was 1,140,872 bytes from net and 1,140,944 from all.
On Go the corresponding sizes were 2,386,306 and 2,386,642. The full macOS
Go archive before linking shrank from 65 MiB without LTO to 6.9 MiB with
ThinLTO. The release builder uses ThinLTO for feature-split Apple archives
and leaves a single-variant consumer's LTO setting alone.

Run `quest gate bash bench/ffi/media.sh` in the dev shell after `just ffi standin`
to check the generated Python packages independently of the small C size probe.
This facade selects the pinned crates' bandwidth, timing, rate policy and encoder
configuration APIs. Under the same binding, the default build runs net without
codec dependencies and the full build passes net values into mux and both media
crates. The audio conversion also exercises borrowed and owned sample buffers.
This checks those APIs, not a glob export of every media item.

### Generated release archives

The four-crate single-module control on mini produced 92,065,173 bytes zipped
and 417,973,419 bytes unpacked (398.6 MiB). The zip included all eight archives,
the generated packages and the runtime. Current releases emit one binding module
and one archive module per target. Run the release builder on each triple in
`GO_TARGETS`, then `go_modules` on their combined output. Measure the zip length
and the sum of `ZipInfo.file_size` for every returned module separately. The control used Rust 1.98.1, except
for Windows GNU, which used the extractor's pinned nightly with GNU dlltool to
match the staged link flags. The non-Apple targets were cross-compiled on macOS.

Check the external definitions with `llvm-nm -g --no-llvm-bc -P` after
`go_library`. All eight retained the 610 C symbols. On the seven targets that
isolate symbols every other external definition had the private digest prefix.
The Windows GNU archive retains its import names. `consume_go` vetted the module
and ran a macOS arm64 consumer calling `net.RateFromKbps(96).AsBps()`.

The three-function probe misses a dependency in the full generated bindings.
On Apple Silicon, run these commands in the dev shell after `just ffi standin`,
with Xcode, both Rust targets and [the release tools](release-lto.md) available.
As in `apple-size.sh`, set `IOS_STD` to the stable iOS standard library prefix
when it lives outside the toolchain. Extraction also needs the nightly iOS std.

```sh
quest gate bash bench/ffi/media.sh --target aarch64-apple-darwin --target aarch64-apple-ios
quest gate python3 bench/ffi/apple_media.py
```

The probe takes the macOS arm64 static library from `c_archive` and the iOS
device library from `staticlib` after symbol isolation. Both use ThinLTO with
16 codegen units. It links two C callers per archive with `-Wl,-dead_strip`,
counts live symbols and bytes before the dead-stripped rows in each map, and
runs both callers on macOS. One checks that 96 kbps converts to 96,000 bps.
The other encodes a gray frame with OpenH264 and PCM with kodecs-opus and
compares both encoded packets with native Rust.

On mini (Rust 1.98.1, Xcode 27.2), five alternating links of the same archive
before and after marking the assembly gave these stripped net-only sizes in
bytes. Both links wrote `sizes` because the macOS signature includes the name.

| Target | Before | After | Saved |
|---|---:|---:|---:|
| macOS arm64 | 57,240 | 16,840 | 40,400 |
| iOS arm64 | 73,168 | 33,000 | 40,168 |

On both targets the original maps had 66 live Wels symbols (17,068 bytes)
and 42,756 bytes across their NEON members including local labels. Both
counts fell to zero. Opus and media entry points stayed at zero. Both media
callers kept all 42,756 assembly bytes and both entry points. The macOS
caller matched the native 270-byte H.264 and 422-byte Opus packets. The iOS
caller was link-tested only.

On the original macOS link, add `-Wl,-why_load,-why_live,_WelsCopy8x8_AArch64_neon`
before symbol isolation. `moq_net_Rate_as_bps` pulls in a codegen unit that
also contains video configuration code. Relocations in dead functions pull in
the encoder and eventually a reference to `_WelsCopy16x16NotAligned_AArch64_neon`
extracts `copy_mb_aarch64_neon.o`. The linker reports `dont-dead-strip` at the
assembly itself. The NEON members in openh264-sys2 0.9.10 have no
`MH_SUBSECTIONS_VIA_SYMBOLS`. The packager sets it and marks later text labels
with `N_ALT_ENTRY` so that the linker can drop a whole member but cannot move
a label away from its assembler-resolved branches or constants.

**WASM modules keep what they export.** `wasm-ld` collects garbage, but every C function is a
module export, and the web binding loads the module whole. A net-only module is the only way a
net-only page ships less. The stand-ins for `wasm32-wasip1`, release profile (fat LTO,
`opt-level = 3`), custom sections stripped:

| module | stripped | gzip | brotli |
|---|---|---|---|
| mono's `moq.wasm` | 19,330 KiB | 5,407 KiB | 2,951 KiB |
| net's `moqnet.wasm` | 7,927 KiB | 2,539 KiB | **1,642 KiB** |

So the web package needs at least two module variants, net-only and full. The TypeScript
binding is already a module per type, so a bundler drops the TypeScript of unused crates by
itself.

### Two-variant Go archives

The [mixed MoQ run](https://github.com/kixel-ai/rust2/actions/runs/50251848756)
kept networking, Tokio and hang in both variants and made mux optional.
It exported 8,313 `moq_` definitions per target against the four-crate
control's 610. Both [control](https://github.com/kixel-ai/rust2/blob/7da31dc604616fd3c6458027106bb5e609df57cf/ffi/release/package.py)
and [mixed](https://github.com/kixel-ai/rust2/blob/8ba7a71fa1f863d342317082832c5e883c67d771/ffi/release/package.py)
ran the same private-name compaction except on Windows GNU.

| Target | Archive bytes | Text bytes | Compacted definitions | Compacted name bytes |
| --- | ---: | ---: | ---: | ---: |
| android_amd64 | 79,377,900 | 31,740,415 | 825 | 17,019 |
| android_arm64 | 76,348,068 | 25,942,228 | 823 | 16,971 |
| darwin_amd64 | 75,872,912 | 40,127,976 | 75,912 | 1,676,072 |
| darwin_arm64 | 74,447,416 | 32,907,488 | 75,600 | 1,668,896 |
| ios_arm64 | 75,234,656 | 33,511,616 | 76,168 | 1,681,960 |
| linux_amd64 | 79,032,088 | 31,771,262 | 823 | 16,977 |
| linux_arm64 | 77,521,954 | 25,759,004 | 923 | 19,071 |
| windows_amd64 | 53,802,154 | 31,847,475 | 0 | 0 |

From each build artifact's `go/libmoq_*.a`, sum sections starting with
`.text` or `__text` in `llvm-size -A -d`. In
`llvm-nm -g --defined-only --no-llvm-bc -P`, count names matching
`^[.][0-9a-f]{16}[.][0-9a-f]+$` and sum their lengths. These lengths
exclude repeated references and archive indexes. Ignore leading underscores
when counting `moq_` definitions.

The eight compacted-build archives alone total 591,637,148 bytes, over the
471,859,200-byte nightly budget even without the bindings. The whole module
grew from 417,973,419 to 609,005,903 bytes. The different exports prevent
attributing the increase to LTO alone. Splitting puts each archive under
its own cap. These pre-split numbers do not measure the vendor tree after
removing compaction.

### Split Go modules

The [two-variant MoQ run](https://github.com/kixel-ai/rust2/actions/runs/51010413081) of 2026-12-22 made mux optional, as in the
[mixed LTO runs](release-lto.md#after-the-lf-fix-2026-12-18), and enforced the
450 MiB limit on each module. Packed is the length of each module's
`@v/v0.0.0.zip` and unpacked is the sum of its entries' `ZipInfo.file_size`.

| module | packed | unpacked |
|---|---:|---:|
| `moq.dev/moq-ffi` | 2,041,546 B (1.95 MiB) | 19,816,546 B (18.90 MiB) |
| `moq.dev/moq-ffi/internal/android_amd64` | 20,653,570 B (19.70 MiB) | 93,791,040 B (89.45 MiB) |
| `moq.dev/moq-ffi/internal/android_arm64` | 19,628,126 B (18.72 MiB) | 91,386,566 B (87.15 MiB) |
| `moq.dev/moq-ffi/internal/darwin_amd64` | 26,748,896 B (25.51 MiB) | 123,924,974 B (118.18 MiB) |
| `moq.dev/moq-ffi/internal/darwin_arm64` | 27,005,318 B (25.75 MiB) | 122,877,078 B (117.18 MiB) |
| `moq.dev/moq-ffi/internal/ios_arm64` | 27,199,750 B (25.94 MiB) | 124,027,278 B (118.28 MiB) |
| `moq.dev/moq-ffi/internal/linux_amd64` | 20,556,220 B (19.60 MiB) | 94,127,920 B (89.77 MiB) |
| `moq.dev/moq-ffi/internal/linux_arm64` | 19,927,918 B (19.00 MiB) | 93,667,742 B (89.33 MiB) |
| `moq.dev/moq-ffi/internal/windows_amd64` | 18,096,345 B (17.26 MiB) | 62,193,034 B (59.31 MiB) |

The largest is 118.28 MiB, about a quarter of the limit. Together the nine unpack
to 825,812,178 bytes (787.56 MiB), which a vendor tree holds whole. The
[single-variant nightly](https://github.com/kixel-ai/rust2/actions/runs/50624991699)
of 2026-12-20 unpacked to 620,507,908 bytes. Its three Apple modules were 55 to
57 MiB, as only a feature-split family's Apple archives use ThinLTO with 16 codegen units.

Every Go consumer printed the 40 lines its host's native Rust printed, first
built from the proxy and then from the vendor tree. The lines cover tracks,
origins, catalogs, configs, error text and a QUIC session.

| target | runner | job |
|---|---|---:|
| `linux-x64` | `ubuntu-24.04` | [157550301304](https://github.com/kixel-ai/rust2/actions/runs/51010413081/job/157550301304) |
| `linux-arm64` | `ubuntu-24.04-arm` | [157550301043](https://github.com/kixel-ai/rust2/actions/runs/51010413081/job/157550301043) |
| `apple-darwin` | `macos-26` | [157550301034](https://github.com/kixel-ai/rust2/actions/runs/51010413081/job/157550301034) |
| `darwin-x64` | `macos-15-intel` | [157550301093](https://github.com/kixel-ai/rust2/actions/runs/51010413081/job/157550301093) |
| `windows` | `windows-latest` | [157550300980](https://github.com/kixel-ai/rust2/actions/runs/51010413081/job/157550300980) |

To repeat it, rebase the [benchmark commit](https://github.com/kixel-ai/rust2/commit/11cac6c92ed12c7a0f1737e5de0535840196d857) onto `main`, push it to a
`bench/` ref and run `gh workflow run nightly.yml --ref BRANCH`. It adds the native
transcript, prints the same lines from `ffi/moq/moq.go`, and drops the Kotlin
and Web packages and the other languages' checks. That run is red because its Linux C
and Swift consumers hit bugs since fixed in
[#2110](https://github.com/kixel-ai/rust2/pull/2110) and
[#2121](https://github.com/kixel-ai/rust2/pull/2121). In the 2026-12-21 nightly
the API fixture's nine Go modules, 36 proxy files, were
[rebuilt byte for byte](https://github.com/kixel-ai/rust2/actions/runs/50835384612/job/156917392215).

## The shared `rs` package

Today each export writes its runtime into each binding under its own prefix (`moq.Bytes`,
`moqnet.Bytes`). Two exports in one app have two `Bytes` types, and in a raw-source Kotlin
build outside Maven, two `FastNative.kt` files that D8 rejects as duplicate classes. The
runtime is small next to a binding: `rt.kt` is 43 KB of net's 1,137 KB `moqnet.kt`, and
`rt.swift` 49 KB of 889 KB. So what sharing it buys is type identity, not size.

### Packages

| language | package | holds |
|---|---|---|
| web, Node | `@rust2/rs` | `rt.ts`'s `Bytes`, `Duration`, `U128`, `NonZero`, status and future helpers; the Node loader stays per family |
| Kotlin | Maven `ai.kixel:rust2-std`, package `rust2.std` | `types.kt`, `Bytes`, `Waker`, `Mut`, and `Unsigned`, whose natives each family's library registers; the borrows and handles, each calling the library that made it; `FastNative.kt` only in raw-source builds, as `ffi/release/package.py` already leaves it out of the AAR built against `android.jar`. The codec and loader of `rt.kt` stay per family |
| Swift | SwiftPM `Rust2RS` | `rt.swift`, over a C module of `std.h`'s types alone |
| Python | `rust2_rs` | `rt.py` and `native.py`'s types; the CPython extension stays per family |
| Go | `rt` | `rt.go`'s pure Go types; the cgo calls and the `#cgo LDFLAGS` linking the archive stay in the family's module |
| C, C++ | `rust2_std` (`rust2/std.h`, `rust2/std.hpp`) | the `std_*` C types (`std_buf`, `std_duration`, ...) and `std.hpp`, the C++ runtime in the namespace `rs`; functions stay family-prefixed |

Each package holds what is the same in every export. It names no family's C symbol, and today's
runtimes call their family's (`moq_buf_free`). So the contract has to say how a shared type
reaches the library that owns a value.

### Contract

1. **One `rs` Rust runtime per native library.** `rt.rs` becomes a crate that each family's
   glue depends on, not a file it vendors, so its borrow table, thread ids, nurseries, and
   future executor exist once per library. With vendored copies, A's prototype would carry two
   borrow tables for one moq-net value, and exclusivity checks would miss each other.
2. **One native library per family per process, with one ABI in every variant.** A family is
   the crates that release together: moq's. Its binding packages share that library's C
   symbols, named per crate (`moq_net_*`, `moq_mux_*`). A crate's C names and items depend on
   the whole family's API and features, not just its own: a C name depends on every item
   exported, and features unify across the family. Its `status` parameters no longer do,
   since every call taking a handle takes one. So
   each crate's ABI and its contract hash come from the full family export, and every variant
   holding that crate reuses them unchanged. A net-only variant is the full family's ABI with
   the other crates' functions left out, never net exported alone.
3. **Each type exports in exactly one package.** std's and core's types go in `rs`. A crate's
   own types go in that crate's package. A third-party crate's types (`url::Url`,
   `serde_json::Value`) go in the lowest package of the family whose API reaches them. The
   exporter learns what a lower package owns from its `api.json` (`--import`), and names
   those types instead of exporting them again.
4. **Versions.** `rs` carries an ABI number, bumped on any layout or contract change. Each
   family's library exports it, and each binding checks it once at load, failing loudly. A
   family's packages and its native library release in lockstep, pinned exactly, since
   handles cross between them by layout. A family depends on `rs` by ABI number, so two
   families built on the same rust2 share it.
5. **An owned value returns to the library that allocated it.** Within a family there's one
   library, so nothing changes. Between two families in one process, such as moq and another
   rust2 export sharing `rs.Bytes`, a family's library must never take another's owner as its
   own. `Buf.owner` can point at a header whose first field is the owning library's vtable,
   as Strategy B proposes. A library takes its own owner as today, after one pointer
   comparison, and wraps a foreign one in a `Bytes` whose drop calls that vtable's `free`.
   That keeps the crossing zero-copy, with no change to `Buf`'s 24-byte layout. A foreign
   `rs.Vec` stays opaque, and its growth, reallocation, and drop dispatch through the same
   vtable. This works only within one address space. On the web, each family is its own
   WebAssembly instance, so a buffer's pointer and owner address another instance's linear
   memory, and its vtable indexes another function table. There the binding keeps the source
   instance on each value, copies into the destination's memory when the instances differ,
   and leaves the drop to the source.

### Variant selection

A unified library with optional crates leaves each package manager one question: when an app
has the `moq-net` and `moq-mux` binding packages, how does exactly one library, the full one,
arrive? Gradle can choose by version alone. Give the native package one name in two
versions per release `V`: `V.0` holding net and `V.1` holding everything (`1.0.1.0` and
`1.0.1.1` for a stable release, `1.0.2-rc.1.0` and `1.0.2-rc.1.1` for a prerelease, so the
variant digit stays less significant than the prerelease tag). `moq-net` asks for at least
`.0`, and `moq-mux` for at least `.1`. Gradle resolves the highest version requested, so it
picks `.1` exactly when some package needs mux. That holds within a release. Across releases, an app could require net's
`1.1.0.0` and a mux still at `1.0.1.1`, and get a net-only `1.1.0.0`. Gradle fails that mix
when the family's packages pin each other `strictly`.

pip, npm, and pub install the newest version a range allows, so a net-only app would get the
full library too. They need two package names and a loader that prefers the fuller library of
those installed. On pip that means an extra download, not a shipped one.
Go can't do that. Its `require` sets only minimum versions, so neither the variant nor
lockstep between separately versioned `net` and `mux` modules survives an app upgrading one of
them. Two module paths would link both archives, and a second `net` package would make its
handles distinct Go types. So Go keeps every crate's package and the full archive in one
module, whose single version keeps lockstep, and a net-only app dead-strips with the
consumer's per-linker flag.
SwiftPM and C use the one full archive and dead-stripping, as above. The web takes the
module variant its highest package names. This is one of the open picks in the follow-up.

## Follow-ups

- Per-language std packages (all six packages are now in the tree over the `rust2-std` runtime crate, with first cut verification in [verify-first-release-cut](/quest/m3/verify-first-release-cut.md)).

## Reproducing

Use rust2 `00889f4d` and its moq pin `1aa86d5e`. Run these commands from `ffi/` in that
revision's dev shell.

```sh
just standin "" web
# Three facades in target/split/{mono,net,mux}: Cargo.toml copies .work/moq-ffi-web's, with
# the package named moq-ffi, moq-net-ffi, or moq-mux-ffi, and [lib] name moq, moqnet, or moqmux.
# net keeps the kio, moq-net (features = ["async"]), and moq-pattern dependencies; mux keeps
# hang and moq-mux. net's src/lib.rs is the stand-in's first three lines, mux's the hang and
# mux modules. Each copies .work/moq-ffi-web/Cargo.lock.
for d in mono net mux; do just run --manifest-path target/split/$d/Cargo.toml --out target/split/$d-out; done
for d in mono net mux; do cargo build --locked --release --manifest-path target/split/$d-out/Cargo.toml; done
# Strategy A: copy net-out and mux-out into one workspace (drop each [workspace] and profile),
# make net's crate-type ["dylib"] and mux's ["cdylib"], give mux a path dependency on net and
# `extern crate moqnet;` after its inner attributes, and build with lto = false:
RUSTFLAGS="-C prefer-dynamic" cargo build --release --target x86_64-unknown-linux-gnu
# Wasm: on the exporter's nightly.
for d in mono net; do just run --manifest-path target/split/$d/Cargo.toml --target wasm32-wasip1 --out target/split/$d-web; done
for d in mono net; do cargo build --locked --release --manifest-path target/split/$d-web/Cargo.toml --target wasm32-wasip1 --features web; done
```

Sizes are `strip --strip-all` (or `wasm-tools strip -a`) on a copy, then `gzip -6` and
`brotli -q 11`. Load times come from a C program that `dlopen`s each library with
`RTLD_NOW | RTLD_GLOBAL` between two `CLOCK_MONOTONIC` reads. The dead-strip programs hold
the address of each C function from an export's `exports.txt` (the lines with no feature) in
one `volatile` array.
