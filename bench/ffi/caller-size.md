# What one caller's Wasm costs

The web binding's module exports all of moq's `pub` API, and a page loads all of it, whatever
it calls. This cuts the module down to what one application names, two ways, and measures the
cut against the package from the same build:

- **metadce**: Binaryen's `wasm-metadce` on the package's module, rooted at the exports the
  caller's minified bundle names. It needs nothing but the module.
- **relinked**: wasm-ld links the module's own LTO object again, the link rustc ran, exporting
  only those names. It needs the object, which a build keeps with `-C save-temps`.

Two callers, in [`ffi/moq/bench/caller`](/ffi/moq/bench/caller):

- **codec**, a browser publisher's audio path: moq-mux reads an OpusHead into hang's catalog
  config and imports Opus packets onto a track it reserves in the broadcast's catalog, which a
  subscriber reads back.
- **subscriber**, a moq-net client session that subscribes to one track, reads its groups,
  cancels a pending receive, and closes. Its publisher is a server in the same module over an
  in-memory session pair, since the binding has no WebTransport session yet. `subscribe` is the
  subscriber's own code, bundled alone with the loader: it does not run, and is measured to
  show what the stand-in publisher adds.

Every module of a caller runs it cold, on a fresh browser profile, in headless Chromium and
Firefox, and must print the same lines as the first run, which include every frame's bytes and
timestamp, the cancelled receive, and the reason each side's session and origin closed. A
module missing an export the caller reaches fails the run, as the call throws.

## Results

Measured 2026-12-03 on an AMD Ryzen 9 5900XT (16 cores, 32 threads) under a load average of
14 to 20, at moq `1aa86d5e`, the stand-in exported by rust2-ffi on rustc 1.102.0-nightly
(2026-11-11) and built at the release builder's `opt-level = "s"`. Chromium 158.0.8127.36,
Firefox 160.0.1, Binaryen 133, Bun 1.4.4. Each module stripped of its custom sections, brotli
at quality 11.

| module | exports kept | functions | in the table | stripped | brotli | of the package's |
|---|---:|---:|---:|---:|---:|---:|
| the package | 6,422 | 21,169 | 2,321 | 11,966 KiB | 2,315 KiB | 100% |
| every export, through Binaryen | 6,422 | 21,169 | 2,321 | 11,187 KiB | 2,269 KiB | 98% |
| codec, metadce | 75 | 12,953 | 2,321 | 7,796 KiB | 1,795 KiB | 78% |
| codec, relinked | 75 | 4,099 | 379 | 2,028 KiB | **498 KiB** | 22% |
| codec, metadce without the table | 75 | 2,990 | 0 | 1,835 KiB | 441 KiB | 19% |
| subscriber, metadce | 117 | 13,009 | 2,321 | 7,820 KiB | 1,800 KiB | 78% |
| subscriber, relinked | 117 | 6,434 | 599 | 4,231 KiB | **1,074 KiB** | 46% |
| subscriber, metadce without the table | 117 | 5,063 | 0 | 3,580 KiB | 906 KiB | 39% |
| subscribe, metadce | 76 | 12,919 | 2,321 | 7,784 KiB | 1,792 KiB | 77% |
| subscribe, relinked | 76 | 6,260 | 582 | 4,145 KiB | 1,053 KiB | 45% |
| subscribe, metadce without the table | 76 | 4,923 | 0 | 3,529 KiB | 895 KiB | 39% |

What a page downloads, the caller's minified bundle and its module, and what each cut adds to
a build, from the bundle on: finding the roots, then metadce or the link.

| caller | bundle, brotli | with the package | with metadce's | with the relinked | bundle time | added: metadce | added: relink |
|---|---:|---:|---:|---:|---:|---:|---:|
| codec | 7 KiB | 2,323 KiB | 1,802 KiB | 506 KiB | 335 ms | 1.2 s | 0.9 s |
| subscriber | 9 KiB | 2,324 KiB | 1,808 KiB | 1,083 KiB | 45 ms | 1.2 s | 0.1 s |
| subscribe | 7 KiB | 2,323 KiB | 1,799 KiB | 1,060 KiB | 13 ms | 1.2 s | 0.1 s |

The first relink read the object cold, which the later ones found in the page cache. The
relink's cost excludes `-C save-temps`, which keeps the object the link already made.

Cold time to the first correct result: from the navigation's start through the page's load,
the module's download from localhost, compile, and instantiation, to the caller's first frame
read back. Each of 9 rounds runs every cell once, interleaved.

| ms, min / median of 9 | Chromium, package | metadce | relinked | Firefox, package | metadce | relinked |
|---|---:|---:|---:|---:|---:|---:|
| codec | 313 / 1,292 | 262 / 974 | 212 / 817 | 575 / 1,133 | 430 / 1,063 | 345 / 917 |
| subscriber | 384 / 1,491 | 327 / 1,065 | 334 / 461 | 521 / 921 | 409 / 1,065 | 392 / 833 |

The medians move by a factor of 2 to 3 between runs on this shared host, so only the order is
firm: the relinked module starts first in both browsers, 13% to 40% sooner than the package at
the minimum. A
browser's first launch on the host is far slower (Chromium's 15 s against 1 s after), so each
browser runs once, unmeasured, before the rounds.

## Why metadce keeps 78%

Binaryen treats every function in the module's table as reachable, and the table holds 2,321
of them: 828 `Debug` and `Display` impls, 370 futures' `poll`, a `drop_box` for each handle
type the binding exports, and the rest of moq's trait objects. Rust reaches them through
vtables, which live in linear memory as data holding table indices, so Binaryen cannot tell
which slots only a removed export's code reached. Binaryen's own passes keep them too:
`--closed-world --remove-unused-module-elements` drops nothing more, and `-Os` grows the codec
module's brotli by 2%.

What the table costs is bounded by the same roots on a copy whose table is empty: the codec
caller's direct calls reach 441 KiB, against metadce's 1,795 KiB. That copy traps at its first
indirect call, so it only bounds the cut.

The relink comes within 13% (codec) and 19% (subscriber) of that bound and runs. wasm-ld places
each function and each static in its own section, so `--gc-sections` drops a vtable no kept
code references, and its functions' slots go with it: 379 and 599 remain. The object was
optimized by LTO with every export alive, so a caller's own LTO might inline more; the relink
is an upper bound on what a per-caller build ships.

## Findings

- The package ships 2.3 MiB of brotli'd Wasm to every caller. A codec caller needs 0.5 MiB of
  it, a subscriber 1.1 MiB, on Rust's own linker, at about a tenth of a second of build time.
- metadce, the cut that needs only the package, saves 22%, the same for every caller, because
  the table pins the same code whatever the roots.
- The stand-in publisher adds 21 KiB to the subscriber's relinked module: what a subscriber
  pays is its session, origin, and track code, about 1 MiB.
- A per-caller module needs the caller's bundle before the module's link, so a package that
  ships it ships the LTO object, or the application builds the module itself.

## Limits

- The subscriber runs over moq-net's in-memory transport, not WebTransport, which the binding
  cannot yet drive. Its server disables its accept deadline: the default arms a kio timer that
  needs a Tokio runtime, which panics in the module.
- Roots come from the names a minified bundle keeps: generated calls name each export as a
  property of the module's exports, which minifiers keep. A bundler that mangles properties
  would hide them, and the replay would fail rather than pass.

## Reproducing

```sh
nix develop .#bench --command just ffi caller-size 9
```

It writes `ffi/target/caller-size/report.md`, and in `out/` each module, bundle, metadce graph,
each caller's printed lines, and every run's time.
