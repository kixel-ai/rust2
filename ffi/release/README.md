# Binding releases

A crate's [rust2-ffi](/ffi/README.md) export, released as Python wheels and an sdist, a Swift package,
C and C++ archives, a Go module, a Kotlin library for desktop JVMs and Android on Maven
Central, a Dart package on pub.dev, a web package on npm and JSR, and a React Native package
on npm. Two halves, split where Cargo's knowledge ends:

- **The builder**, [`bindings.yml`](/.github/workflows/bindings.yml) over `package.py`,
  shared and read-only. It derives everything from Cargo metadata and the export: package
  name, version, description, license and its files, URLs, and the module names the
  exporter gives the crate's library. It builds, repairs, and checks the packages in clean
  consumers, and publishes nothing.
- **The release workflow**, the caller's own file, which `package.py init` writes once.
  It holds what Cargo cannot establish: who may publish to PyPI, pub.dev, npm, JSR, and
  Maven Central, the scope the web and React Native packages are named under, the Kotlin library's groupId,
  where the XCFramework and the Dart libraries are hosted, which repository SwiftPM resolves
  the package from, the Go module's path, and which tag releases.

## Adopting it

From a rust2 checkout of `release`, the commit to pin, in the repository holding the crate:

```sh
python3 <rust2>/ffi/release/package.py init --manifest-path rs/moq-ffi/Cargo.toml --swift-mirror moq-dev/moq-swift-ffi --go-module moq.dev/moq-ffi --scope moq --maven-group dev.moq
```

It writes `.github/workflows/release-<crate>.yml`, calling the builder at that commit, and
refuses to overwrite a different file. A tag releases only a build pinned to a cut on rust2's
`release` branch, a commit on its first-parent history, whose std versions are exactly what
rust2 published: both the workflow's `pin` job and the builder's `facts` refuse any other. An
untagged build takes any commit, so `init` from a `main` checkout pins one to try unreleased
work, such as a new ABI. Move a pin forward by replacing the SHA in the `pin` job's `BUILDER`,
which `build` calls, with a newer `release` commit. `--scope` ships the crate's web package as
`@<scope>/<crate>` and its React Native package as `@<scope>/<crate>-rn`, since one npm name
cannot hold both a wasm32 module and a TurboModule, and `--maven-group` its Kotlin library as
`<group>:<crate>`; without
either, the lines that would are written commented out. Then, outside the repository:

- register the workflow and the `pypi` environment as the PyPI project's trusted publisher;
- create the mirror repository, install a GitHub App on it with contents write, and put its
  `APP_CLIENT_ID` and `APP_PRIVATE_KEY` in a `swift-mirror` environment that only release
  tags may deploy to;
- serve the build's `<crate>-go` artifact, the binding and archive modules laid out as a GOPROXY serves them, from a
  module proxy: on a host you control, a `go-import` tag of type `mod` names it, but Go
  resolves a `github.com` path by git alone, so its consumers set `GOPROXY` to the proxy, then
  Go's default, `https://proxy.golang.org,direct`, which serves rust2-std's Go module. No
  job publishes it: a git mirror holds no library over GitHub's 100 MiB, and a proxy is the
  caller's to run.
- for the Dart package, publish its first version by hand, the `<crate>-pub` artifact's
  `package/` after its libraries are on the release, as pub.dev configures automated
  publishing only for a package it holds; then, on its admin page, enable publishing from
  GitHub Actions for this repository, with the tag pattern `<crate>-v{{version}}` and the
  `pub` environment required, and make that environment one only release tags may deploy to;
- for the web package, publish its first version by hand, as npm configures a trusted
  publisher only for a package it holds, then register the workflow and the `npm`
  environment as its trusted publisher; and create the package in the JSR scope and link
  it to the repository, which JSR's publishing from GitHub Actions trusts. Make `npm` and
  `jsr` environments that only release tags may deploy to. npm's provenance needs Cargo's
  `repository` to be the publishing repository, which the release checks before any
  registry takes it.
- for the React Native package, likewise publish its first version by hand, the
  `<crate>-react-native` artifact's tarball, then register the same workflow and `npm`
  environment as its trusted publisher.
- for the Kotlin library, verify the group's namespace on the
  [Central Portal](https://central.sonatype.com), and make a `publish` environment that only
  release tags may deploy to, holding a Portal user token as `MAVEN_CENTRAL_USERNAME` and
  `MAVEN_CENTRAL_PASSWORD`, and an ASCII-armored private OpenPGP key whose public half a key
  server holds as `SIGNING_KEY`, with its passphrase, if any, as `SIGNING_PASSWORD`. Central
  has no trusted publishing, so these are long-lived. Before the first tag,
  `<rust2>/ffi/release/central.sh validate <repository>`, given the build's `<crate>-maven` artifact
  and the same secrets, the Portal token as `USERNAME` and `PASSWORD`, has the Portal
  validate the signed bundle and drops it unpublished.

The web and React Native packages take `@rust2/std` as a peer dependency, which rust2 publishes
itself ([std packages](#std-packages)): the caller publishes its own packages alone, and the
`tag` job refuses a release whose `@rust2/std` npm does not serve yet.

Releasing is pushing `<crate>-v<version>`, the crate's version. The generated workflow
passes the tag as the builder's optional `tag` input, checked in `facts` before any target builds.
Called without a tag, such as from a nightly, it runs everything up to publication.
A release that failed while publishing is recovered with **Re-run failed jobs**, which keeps
the run's successful build and its artifacts: each publishing job then finishes what the
first attempt left, uploading only what is missing. A rebuild makes the same bytes
([Reproducible builds](#reproducible-builds)), so **Re-run all jobs** works as well.
A Cargo prerelease, such as `1.0.0-rc.1`, is a GitHub prerelease too.

The builder takes the crate's `Cargo.toml`, the `go-module` path, which without it is the
export's own `<prefix>` that no proxy serves, and optional inputs the caller's tests own:
`features` to ship, an `example` whose stdout is native Rust's transcript, and the
`python-check`, `swift-check`, `c-check`, `go-check`, `kotlin-check`, `dart-check`, and
`react-native-check` programs that must print it through the installed packages, `reproduce`, which builds
everything twice, from two checkouts, and `checkout-std`, which builds the glue with the
checkout's own `ffi/runtime/std` rather than the published `rust2-std`, as rust2's own tests
do, since a branch that bumps it publishes only once it merges. Without a check, a consumer only imports the module,
links a function of each C and C++ header, or loads the Kotlin library. A `c-check` is C
or C++ by its extension. A `dart-check` prints through `print`, which a Flutter app on
Android passes to its log, not through `stdout`. The Kotlin library takes `maven-group`,
its groupId, which no Cargo fact proves the publisher holds; without it, the builder makes
none. A `kotlin-check` is a Kotlin file whose top-level `main` prints the transcript,
importing the binding's package; each consumer runs the class the compiler made that `main`
a member of, whatever its package or `@file:JvmName`. The web package takes `web-manifest-path`, the package exported for
`wasm32-wasip1`, often the crate's own, which no Cargo fact says builds for the web, and
`scope`; and an optional `web-check`, a
TypeScript module importing the binding as `./web/<module>.ts` does beside an export,
whose imports the consumer rewrites to the package's name. The check runs on Node, Deno,
Bun, and in Chrome's browser environment without a Node `process` global. To match a
native transcript, pass each formatted line as one string to `console.log`. The web crate's
version must match the release's. When `web-manifest-path` matches `manifest-path`, the web
crate uses `features` and `example`. A separate crate takes `web-features` and `web-example`.
The React Native package takes `scope` alone, and a `react-native-check` is a TypeScript
module importing the binding as `./react-native/<module>.ts` does beside an export, whose
top-level await the consumer runs, and which prints through `console.log` and may end through
`process.exit`.
Every check may instead name a directory holding the program as `check.py`, `check.c` or
`check.cpp`, `check.kt`, `check.ts`, `check.swift`, `check.go`, or `check.dart`, beside the files it
reads, which each consumer places beside it: a check that imports a module, includes a header, or
calls a function of files of its own. A Dart check's `main` takes no arguments or a list of
them, a Go check's directory is its package, built beside the consumer's own `go.mod`, and a
Kotlin check's directory holds Kotlin sources alone, as the Android app it runs in reads no file
beside it.
A check its tests generate comes through `checks-artifact`, an artifact of the caller's run
the builder unpacks over its checkout before reading the checks.

## What the builder does

1. Finds the earlier releases among the `<crate>-v<version>` GitHub releases, and their
   `api.json` assets: the newest below the crate's version, which the changelog follows,
   and the newest below it Cargo treats as compatible (the same leftmost nonzero part,
   neither a prerelease), which each export passes as `--baseline`, so a release that
   breaks its API without a breaking version fails
   ([The API lock](/ffi/README.md#the-api-lock)). A release without the asset fails the
   build.
2. Stages each target's API on the host whose C toolchain its build scripts need: each
   package's below, and those the sdist builds on, `x86_64-unknown-linux-musl`,
   `aarch64-unknown-linux-musl`, `x86_64-apple-darwin`, and `aarch64-pc-windows-msvc`, since
   the generated crate builds for no target it was not exported for.
3. On each build host, exports the binding of every target, merging the others' staged
   APIs, so an item only some targets have fails there at run time instead of being
   missing ([Targets](/ffi/README.md#targets)). A job checks that every host generated the
   same binding.
4. Builds each target with the crate's own toolchain, as rustup resolves it from the
   crate's directory; only the export runs on rust2's nightly. Android's targets build, and
   stage their APIs, on Linux through the NDK Flutter defaults to, r28: with a `scope`,
   React Native's fourth, x86 (`i686-linux-android`), too.
5. Python: two wheels per target, built without asking a CPython (`PYO3_NO_PYTHON`): a
   `cp311-abi3` one, the oldest CPython the generated extension's stable ABI loads in, and
   a `cp315-abi3t` one for free-threaded CPython 3.15 and later (PEP 803), which leaves the
   GIL off. The `abi3t` one is tagged for free-threaded builds alone, where `abi3.abi3t`
   would move GIL builds from 3.15 onto it, whose Windows library links the free-threaded
   build's `python3t.dll`.
   Both carry the same metadata, `Requires-Python: >=3.11` and `Requires-Dist` on
   `rust2-std`, the [std package](#std-packages), within its ABI's line, as a resolver reads
   one wheel's for all. Each holds the module as `<lib>/__init__.py` beside its library and
   PEP 561's `py.typed`, so mypy and pyright check a caller against it, with PEP 639 license
   metadata and a complete hashed RECORD. Each is repaired by its platform's
   standard tool, which claims the portable tag or fails: auditwheel for
   `manylinux_2_28` on x86_64 and aarch64 (built by cargo-zigbuild against glibc 2.28, as
   [crabx's pipeline](https://github.com/kixel-ai/crabx/blob/main/pipeline/README.md) builds), delocate for `macosx_11_0_arm64`, and delvewheel for
   `win_amd64`.

   And an sdist, `<name>-<version>.tar.gz`, from which pip builds the same wheel on a native
   desktop target the export names, such as musllinux, Intel macOS, and Windows on arm64, with Rust
   and no Python package: its `pyproject.toml` names `rust2/backend.py`
   ([`backend.py`](backend.py), which writes the prebuilt wheels too) as its PEP 517
   backend, which runs `cargo rustc --locked --release` on the generated crate in
   `binding/`. The crate's own path dependencies lie in `sources/`, each as `cargo package`
   lists it, at the places they hold relative to each other, so their relative paths still
   resolve and their absolute ones are rewritten; a workspace root they inherit from keeps
   its `[workspace]` table alone. A `rust-toolchain.toml` pins the channel rustup resolves
   from the crate's directory, without its components. `rust2/executables` lists the paths
   the sdist marks executable, by cargo's rule of the owner's exec bit, read on Windows from
   Git's index through any symlink, which its rebuild reads on any host, since a Windows file
   system keeps no such bit. The backend builds for
   `CARGO_BUILD_TARGET`, or else rustc's host, passed as `--target` over a cargo config's
   `build.target`; builds the `abi3t` extension on a free-threaded CPython, refusing one
   before 3.15, and the `abi3` one otherwise; requires the target to match Python's OS,
   ABI, architecture, and pointer width before running Cargo; tags the wheel as pip names
   its platform, macOS's at the deployment target it builds for, by default the target's oldest; and builds musl's
   library against a dynamic C runtime, as CPython links one, adding the flag to cargo's
   target rustflags, which cargo then reads in place of a config's `build.rustflags`.
6. Swift: static libraries for macOS arm64 at macOS 13 and Mac Catalyst arm64 at iOS 16,
   the floors of the generated Swift's `Swift.Duration`, and iOS arm64 and its simulator at
   React Native's 15.1, below the package's 16, as React Native's package takes them too,
   each checked against every object's declared minimum OS and hidden as the C archive's
   static library is; one XCFramework of the four, zipped by the builder itself,
   its SHA-256 checked against `swift package compute-checksum`; and a `Package.swift`
   naming it at `https://github.com/<repo>/releases/download/<crate>-v<version>/<Module>FFI.xcframework.zip`.
   The package depends on swift-collections by the release tag at the exporter's pinned
   revision, since a package resolved by version cannot depend on a revision, and on the
   [std package](#std-packages) `Rust2Std`, whose C module holds the `rust2/std.h` the
   XCFramework's header includes. Rust's
   native link libraries become linker settings, per platform where they differ; any
   other flag fails the build.

   Each slice is linked as an app links it, keeping only what the C ABI reaches, and
   `nm` lists the [required-reason APIs](https://developer.apple.com/documentation/bundleresources/describing-use-of-required-reason-api)
   that link imports, which the App Store's upload scan refuses undeclared (ITMS-91053).
   The package's `PrivacyInfo.xcprivacy` declares them, a resource of its own
   `<Module>Privacy` target, which SwiftPM bundles into the app, since a static library holds
   none: file metadata (`stat` and its kin, and Foundation's date keys such as
   `NSURLCreationDateKey`) of the app's containers, `C617.1`, and of files
   the user granted it, `3B52.1`; and the boot clock
   (`mach_absolute_time`) for elapsed time, `35F9.1`. Disk space (`statfs` and its kin, and
   keys such as `NSFileSystemFreeSize`), `getattrlist`, user defaults, and active keyboards have no reason
   that fits every library, so a library reaching them fails the build. An Objective-C call
   by selector, or to a class looked up at run time, imports no symbol, and the scan misses it.
   A sandboxed macOS app may also stat a world-readable system path, such as `/etc/localtime`,
   which no reason Apple defines covers, so neither these two nor a hand-written manifest
   can declare it.

   The slices carry line tables, `debug = "line-tables-only"` unless the crate's release
   profile sets a level holding them: a static library has no dSYM of its own, and the app's dSYM is made
   from the debug info of what it links, so a crash in Rust symbolicates to its source
   line, which the build checks by `atos` on a dSYM of each slice's link.
7. C and C++: an archive per wheel target, `<crate>-<version>-<target>.tar.gz`, or `.zip`
   on Windows, built like the wheels, Linux's against glibc 2.28 and macOS's at 11.0. It
   holds `include/` with both headers, the static and shared libraries, the shared one its only
   executable member on every host, and three ways to
   find them, each naming the native libraries the static library needs, from rustc's
   `--print native-static-libs`, and requiring `rust2_std`, the [std package](#std-packages)
   holding `rust2/std.h` and `rust2/std.hpp`, which the headers include, from its version
   in the builder's checkout to the end of its ABI's line:
   - `lib/cmake/<lib>/<lib>-config.cmake`, whose `find_package(<lib>)` gives `<lib>::<lib>`,
     the static library, and `<lib>::<lib>_shared`;
   - `lib/cps/<lib>.cps`, the [Common Package Specification](https://cps-org.github.io/cps/)
     of the same two components, which CMake 4.3 and newer prefers;
   - `lib/pkgconfig/<lib>.pc`, which links the shared library, as the linker prefers it to
     the static one beside it; `--static` adds the native libraries, for a prefix that holds
     only the static library. None on Windows, whose MSVC has no pkg-config convention.

   The shared library's SONAME, or `@rpath` install name on macOS, holds the whole version,
   `lib<lib>.so.0.4.12` or `lib<lib>.0.4.12.dylib`: every binding checks at load that the
   library's [contract](/ffi/README.md#the-c-abi) is its header's, so no two releases'
   libraries can stand in for each other. A build-time request is another matter, as header
   and library come together: the CMake and CPS versions accept one within Cargo's
   compatible line, 0.4 for 0.4.12, and a prerelease only by a request naming no version.
   Both targets require C11 and C++17 of what links them, the headers' floor.
   On Windows it is `bin/<lib>.dll` with `lib/<lib>.dll.lib`, beside the static `lib/<lib>.lib`.

   The static library is hidden, as every static library the builder ships but Windows'
   is: `llvm-objcopy` renames every global symbol it defines but the C ABI's, the
   functions the export's `exports.txt` lists for a build with no binding feature, to
   `<name>.<lib>.<digest>`, the digest
   of the archive's bytes, a suffix Rust's and C++'s demanglers skip, and on ELF each
   section group's signature with them, which a linker keeps one group of by name; on ELF
   the renamed symbols are hidden too, so a shared library linking it exports only the C ABI.
   The shared library must export every listed function, and may export more: a C
   function the facade or a dependency defines itself, such as moq-ffi's
   `moq_ffi_shutdown`, which every static library renames, so two packages never clash on it:
   a C program calling one links the shared library.
   So its std and compiler-builtins, with unmangled symbols such as `rust_eh_personality`
   and `__addvdi3`, cannot clash with another Rust static library in the same program,
   built by any toolchain, nor with another version of its own. Each object keeps its
   sections whole: a relocatable link would drop Mach-O's DWARF, and with `--gc-sections`
   lld drops ELF's unwind tables. Each build checks it by linking one beside it, built by
   a released stable toolchain two releases older (three from a nightly) without the
   crate's compiler flags, in either order, and running the program where the host can:
   one the same toolchain built would link even unhidden, since the linker takes std's
   members from the first archive alone. A Windows static library keeps every symbol:
   COFF has no visibility, and the members `dlltool` makes for raw-dylib imports must keep
   their names. A C program with two Rust static libraries there links the DLL instead.
8. Go: the export's packages at the module path and `v<version>`, with the major
   version's `/vN` suffix checked. For each target the runtime imports an archive
   module under the target's build constraint. Its `#cgo` line links
   `lib<prefix>_<goos>_<goarch>.a` for `linux/amd64` and `linux/arm64` (built against
   glibc 2.28), `darwin/amd64`, `darwin/arm64` and `ios/arm64` (the latter two the Swift
   package's macOS and iOS device libraries; no consumer here runs iOS), `android/arm64` and
   `android/amd64` (at the Dart package's and the AAR's API 24; no consumer here runs Go on
   Android), and `windows/amd64` (an
   `x86_64-pc-windows-gnu` library, for Go's MinGW linker), and the license files. Each
   library must need exactly the system libraries the export's line names, as rustc prints
   them building it, is hidden as the C archive's static library is, and loses its debug
   info and the LLVM bitcode Go refuses. The Windows library is not hidden, so a Go program
   on Windows cannot also link a Rust static library another toolchain built. Each archive
   module has the binding's version, under `internal/v<version>/<goos>_<goarch>` before any
   `/vN` suffix: a module per release, so a binding requires exactly its own archives, and
   `go get` of an older binding links that release's, never the newer ones minimum version
   selection would keep for a module the two releases share.
   The binding also requires rust2-std's Go module ([std packages](#std-packages)), which a
   tagged build checks std.yml has tagged (`package.py std --published <rust2> --language go`),
   and which the consumer check takes from the builder's checkout.
   Each module's
   `.info`, `.mod`, and `.zip`, and a version `list` naming this release alone, which a proxy
   serving earlier releases appends to the binding's own, are laid out as a GOPROXY serves them, under Go's 500 MiB
   limit on the zip and on its files, whose sizes the run's summary reports ([Sizes](#sizes)).
   A build links only its target's archive. [`go get`](https://github.com/golang/go/blob/go1.27.3/src/cmd/go/testdata/script/mod_get_tags.txt)
   and [`go mod tidy`](https://go.dev/ref/mod#go-mod-tidy) resolve imports across build constraints
   and can download every archive module.
9. Dart: the export's `dart/`, a package `package:<lib>/<lib>.dart` names, whose
   `hook/build.dart` bundles its library as the native asset its `@Native` functions find
   ([Dart](/ffi/README.md#dart)). Each target's library, the C ABI with its Dart glue,
   `<crate>-<version>-dart-<target>.so`, `.dylib`, or `.dll`: Linux x64 and arm64 (against
   glibc 2.28), macOS arm64 and x64 (at 10.15), iOS arm64 and its arm64 simulator (at 13.0),
   Windows x64, and Android arm64, armv7, and x86_64 (at API 24), Flutter's floors. The
   package adds `hook/release.json`, naming each at
   `https://github.com/<repo>/releases/download/<crate>-v<version>/` by size and SHA-256,
   and the oldest system it loads on, where an app could target an older one; the hook
   downloads its target's into the build's shared cache, refusing other bytes, and refuses
   an app targeting an older system. Its pubspec takes Cargo's description, repository,
   and homepage; `LICENSE` holds each license file's text, or else Cargo's SPDX expression,
   as pub reads no other name; `README.md` is the crate's readme, or else a line naming
   the crate; and `CHANGELOG.md` is `changes.md` under the version. `PrivacyInfo.xcprivacy`
   declares the required-reason APIs each Apple library imports, as step 6 finds them for
   the Swift package, failing on the same categories; an app on Apple's stores merges it
   into its own manifest, as Flutter wraps a code asset in a framework it generates, which
   carries none. `dart pub publish --dry-run` must find no warning, and the analyzer no
   issue with the lints pub.dev scores by.
10. Kotlin, with a `maven-group`: a library per desktop target, the wheels', built with
    `--features kotlin` as the wheels are, and a library per ABI the AAR holds, `arm64-v8a`,
    `armeabi-v7a`, and `x86_64`, built with `--features kotlin` by the NDK for API 24, moq's floor, each checked to align
    its segments to the 16 KB pages Google Play requires of a 64-bit library from 2027-02-01,
    and to need no library an Android 24 device lacks, the NDK's `libc++_shared.so` included,
    which an AAR cannot ship, as an app holding another AAR's copy packs only one. Each builds once
    with line tables, `debug = "line-tables-only"` unless the crate's release profile or the
    environment sets a level holding them, over any level or `strip` a `.cargo/config.toml` or
    the profile sets, and with the GNU build ID the NDK's own builds stamp; the AAR's copy is
    stripped by the NDK's `llvm-strip --strip-all` of its debug info and symbol table, keeping
    the dynamic symbols JNI binds by, and must hold no `.debug_*` section, while the
    unstripped copy, which must hold `.debug_line` under the same build ID, goes to
    `<crate>-<version>-android-symbols.zip`. That ZIP holds each ABI's as `<abi>/lib<lib>.so`,
    the native debug symbols layout Play Console takes, so an app uploads it with its own
    libraries' for Play to symbolicate a crash in Rust to its source line, as `ndk-stack`
    does from the same directory. The caller's release hosts it beside the C archives.

    The generated Kotlin is compiled once, against API 35's `android.jar`, whose `@FastNative`
    serves, and kotlinx-coroutines, for Kotlin 2.2 and JVM 1.8, so a consumer's Kotlin 2.1
    reads its metadata. A desktop JVM runs the same classes, which name no Android API, and
    never loads `@FastNative`, an annotation only ART reads.
    The jar, `<crate>-<version>.jar`, holds the classes and each wheel target's desktop library
    (glibc Linux on x86_64 and aarch64, macOS on arm64, Windows on x86_64) at
    `<lib>/native/<target>/<file>.xz`, beside the index `<lib>/<lib>.natives` naming them, from which
    the binding loads its host's ([Kotlin](/ffi/README.md#kotlin)). Each is XZ-compressed by
    Python's liblzma at preset 9e, behind the x86 branch filter on x86_64, with a dictionary no
    larger than the library, which the header rounds up to the next 2^n or 3·2^(n-1) bytes, what
    its decoder allocates, and stored uncompressed in the jar; XZ is about 38% smaller than the deflate an
    AAR's libraries take, and the JVM, which loads only a file, copies one out before loading
    it anyway, so decompressing costs only that one copy. The AAR,
    `<crate>-<version>.aar`, holds the Android libraries in `jni/`, the classes as
    `classes.jar`, the generated R8 rules as `proguard.txt`, which each app that
    shrinks it applies, and a manifest naming the floor and the namespace `<group>.<lib>`,
    spelled as the Java package the Android Gradle Plugin requires (`io.7mind` as `io._7mind`).
    Beside them in a Maven repository, `<crate>-maven`, as Central requires: one POM, whose
    packaging is the jar, so Maven, which reads no Gradle metadata, resolves the jar; Gradle
    module metadata (`.module`) choosing the AAR for Android and the jar for the JVM, by the
    attributes Kotlin Multiplatform publishes them with, so an app names one dependency
    either way; the POM with the crate's name, Cargo's description, homepage or else repository, each of its license's
    alternatives, its authors or else its repository's owner, and source control, each a
    field whose absence fails the build, and the Kotlin standard library,
    kotlinx-coroutines, and the [Kotlin std package](#std-packages) as dependencies, with XZ for Java (`org.tukaani:xz`) at run time,
    which the module metadata gives the JVM's runtime variant alone, so Android never pulls it; a sources jar, a javadoc jar pointing at it, as the
    KDoc an IDE shows is the sources'; a CycloneDX SBOM of the JNI build's crates; and each
    file's MD5 and SHA-1. The caller's release signs each and uploads the bundle.
11. The release's `api.json`, and `changes.md`, the items removed, changed, and added since
   the previous release's, by kind and Rust path; the caller's release publishes the first
   as an asset and the second as its notes.
12. Consumers, with no checkout, Rust, or source path: each wheel installed with
    `--no-index` beside the Python std package rust2's checkout writes, which its requirement
    must take, into a fresh environment on its oldest CPython, run with `-I`
    from an empty directory, and on Linux x64 checked by `mypy --strict` as installed; the
    sdist installed the same way, built by pip with rustup's Rust, in Alpine's musllinux, on
    Windows on arm64, and on Intel macOS; and the Swift package built by its own scheme for macOS, iOS,
    the iOS Simulator, and Mac Catalyst, then consumed by a new executable package that runs
    the check, whose bundled privacy manifest must declare what the executable imports;
    and each C archive unpacked alone, built by a new CMake project through its CPS file and
    through its config package, and on Linux and macOS by pkg-config, linking each library,
    where a shared consumer must record the versioned name; and the Go module, unpacked from
    its zip into a new module that requires it, vetted, built with the newest Go and no
    `CGO_LDFLAGS`, and run on Linux x64 and arm64, macOS on arm64 and x86_64, and Windows;
    and the Dart package, its libraries served from the loopback, in a new Dart app by
    `dart run` and from `dart build cli`'s bundle on Linux x64 and arm64, macOS on arm64
    and x86_64, and Windows, on the newest Dart and on Linux on 3.10, the oldest the package takes, after a
    hook served a library of other bytes refused it; and in a new Flutter app on an Android
    emulator at API 24, run in debug, then again after a hot restart, which keeps the library
    and Rust's statics but not the isolate;
    and a new Gradle JVM app, Kotlin's Gradle plugin compiling the check, depending on the
    library through its Maven repository as on Central, which must resolve the jar and XZ
    for Java, run with the classpath Gradle resolved on Linux x64 and arm64, macOS on arm64,
    and Windows;
    and a new Gradle app, its Android Gradle Plugin's Kotlin compiling the check, depending
    on the library through its Maven repository as on Central, which resolves the AAR and no XZ for Java, shrunk by R8 with the AAR's rules,
    after the symbols ZIP must hold exactly the AAR's libraries, each under its build ID,
    mapping one of its JNI functions to a line of Rust by the NDK's `llvm-addr2line`, run on an x86_64 emulator at
    API 35: an instrumentation in the app's own process and class loader runs the check, or
    loads the library, and reports its output and how the process ended, as a check may end
    it with `exitProcess`.
    With an `example`, each must print native Rust's stdout byte for byte, the Android app
    the example's built for the emulator and run there, which is built only for a
    `kotlin-check` to match.
    Beside them, on Linux x64, a new Dart app on the export's own package, whose hook builds
    the crate with Cargo, as in a checkout.
13. Web: `web-manifest-path` exported for `wasm32-wasip1` alone, whose `web/` holds the
    TypeScript, its JavaScript and declarations, and a `package.json`
    ([TypeScript (web)](/ffi/README.md#typescript-web)), and its module built at
    `opt-level = "s"` unless the crate's release profile sets a level, as a page downloads
    it. The npm package is the JavaScript, declarations, and module, named
    `@<scope>/<crate>` with Cargo's description, license, and URLs, packed by `npm pack`;
    the JSR package is the TypeScript and module with a `jsr.json` exporting each module by
    name, refused past JSR's 20 MiB. The JSR copy drops the Wasm custom `name` section.
    The same artifact's npm copy retains it for symbolized debugging. The npm package takes
    `@rust2/std` as a peer by the range the export's `package.json` names, so an app holds one
    copy, and the JSR package's modules import it from npm, as `npm:@rust2/std@<range>`, the
    same module a Deno app's npm bindings import; beside them, `std/` holds the `@rust2/std`
    this rust2 holds, packed ([std packages](#std-packages)). The example runs for
    `wasm32-wasip1` under Node's WASI, native Rust on the binding's target. A new npm project
    installs the tarball, as an app would, with that `@rust2/std`, and the `web-check`, or else
    a `load()`, runs on Node, Deno, and Bun, and in Vite and webpack production bundles served
    to headless Chrome over HTTP under a subdirectory. Each bundle loads the Wasm from its
    default URL and reports that URL if the asset is missing. Deno also runs the check against
    the JSR package. `deno publish --dry-run` checks the package against Deno's included
    types, in a workspace whose `node_modules` holds that `@rust2/std`, which Deno reads an
    `npm:` import from.
14. React Native, with a `scope`: the export's `react-native/`
    ([React Native](/ffi/README.md#react-native)), with the libraries its app builds link:
    a static library of the C ABI for each ABI React Native's template builds, `arm64-v8a`,
    `armeabi-v7a`, `x86`, and `x86_64`, at API 24, its floor, hidden as the C archive's
    static library is, and an XCFramework of the
    Swift package's iOS device and simulator libraries, at its iOS floor, 15.1. Each is
    stripped of debug info and LTO bitcode, as the Go module's: an unlinked library's DWARF
    is most of its bytes, and with it moq's tarball would be about 400 MB, twice what npm
    takes, so a crash in Rust symbolicates to the function. `android/CMakeLists.txt`
    links the system libraries rustc names beside the module's own, and the podspec links
    its frameworks and libraries and bundles `ios/PrivacyInfo.xcprivacy`, which declares
    the required-reason APIs a link of the iOS libraries imports, as step 6 finds them,
    failing on the same categories, since a static library holds no resources. The slices
    of each platform must link the same libraries. The XCFramework is made twice, which
    must be the same bytes. The npm package, `@<scope>/<crate>-rn`, takes Cargo's
    description, license, and URLs, takes `@rust2/std` as a peer as the web's does, with
    `std/` beside it, which the Android build host packed, as the macOS job has no exporter, and is packed by `npm pack`; its SBOM is the C ABI's
    crates'. A new app at React Native 0.88.1, the package's floor, made by the community
    CLI's `init`, installs the tarball, as an app would, with that `@rust2/std`; esbuild bundles the
    `react-native-check`, or else a `load()`, leaving its imports of React Native, the
    package, and `@rust2/std` to Metro, so the two share one copy, and it runs as the app starts, logging what it printed. It is built
    for release for each of the four ABIs and run on an x86_64 emulator at API 35, and
    built for release for an iOS device and for the simulator and run on a simulator. With
    an `example`, each must print native Rust's stdout byte for byte, the example's built
    for the emulator and the simulator and run there.

rust2 runs it on every manual Check and nightly through
[`bindings-test.yml`](/.github/workflows/bindings-test.yml): on the api fixture, whose
wheels, C++ consumers, web package, Go module, Swift package, and Dart package must print
its native transcript through the checks `just ffi transcripts` writes, each test beside the
script generated from it, and on moq's
stand-in facade at the exporter's moq pin, through `moq/moq.py`, `moq/moq.swift`,
`moq/moq.cpp`, `moq/moq.go`, `moq/moq.kt`, `moq/moq.dart`, and through React Native's
package `moq/moq.ts`, with its wasm32 stand-in as the web package.

## std packages

What every export's binding shares, rust2-std's types and runtime, is a package of its own in
each language, published once by rust2, so two exports in one program share it: one
`std_buf`, one `rs::buf`. Each export's package depends on it rather than carrying it.

- **Versions.** Each language's std package has its own version, `0.<ABI>.<patch>`, in
  [`std.json`](std.json). It shares only the line, `0.<ABI>`, with the
  [`rust2-std`](../runtime/std/Cargo.toml) crate, whose 0.x minor is `rust2_std::ABI` too, and
  advances its patch for its own fixes, with no crate release. Go's is `<ABI>.<patch>.0`
  instead: its major version is the ABI, as Go's semantic import versioning bounds a
  requirement by its major alone. `package.py std --check`, which
  `just ci` runs with `--release origin/release` on both `main`'s and `release`'s merge
  queues, refuses a version off the ABI's line that `std.h` declares, one older than
  `release`'s, and, at the version `release` holds, a package other than the one `release`'s
  own builder writes: a change to what a release ships, its files, licenses, or metadata,
  needs its next patch, so a version `release` holds never changes. It reads `release` from
  git, never a registry or tag, so no publish in flight races it; it refreshes `origin/release` on each run (`sh/dispatch.sh`), and if the fetch fails warns and checks the ref the checkout holds, or fails if it holds none. A version `release` lacks changes freely. A package's public names are part of the ABI, as is what each
  export's binding reads from it, such as Python's `Waker._node`, its node's `std_waker()`, and
  that capsule's name and layout: removing, renaming, or narrowing one, such as
  `rust2_std.register_node`, bumps the ABI, since an export's package takes any version on its
  line.
- **Publishing.** [`std.yml`](/.github/workflows/std.yml), in the `release` environment,
  which only the `release` branch may deploy to, runs on each push to `release`, never from
  `main`: it publishes each language's package if `release` holds a version of it not yet
  published, with
  `package.py std`, which writes each package from the checkout's runtime. A
  language's package goes where its exports' packages are found, but Go's: an export's Go
  modules are on a proxy its caller runs, while the std module is this public repository's
  directory [`ffi/runtime/go/std`](../runtime/go/std/std.go), tagged, which Go's module mirror
  serves, so a consumer's `GOPROXY` lists the caller's proxy before Go's default. Its path is
  `rust2.kixel.ai/std`, which rust2.kixel.ai names with a `go-import` meta tag carrying that
  subdirectory (Go 1.25), from [`site/`](site): one page per module path, the path below the
  host with `.html`, which `package.py std --check` holds to the module, so a new ABI's
  `std/v<N>.html` lands with it. The Cloudflare Pages project `rust2-kixel-ai`, in the
  account holding kixel.ai, serves `site/`; nothing deploys it yet, so after a change to
  `site/` lands, deploy main's copy with `nix shell nixpkgs#wrangler -c wrangler pages deploy
  ffi/release/site --project-name rust2-kixel-ai --branch main`. A go
  command older than 1.25 cannot read that field, so it fetches the module only through a
  proxy such as Go's default, not directly (`GOPROXY=direct`, or `rust2.kixel.ai` in
  `GOPRIVATE`). The Kotlin package's classes, which a newer kotlinc
  compiles to other bytes, are compiled and published only for a version Central does not
  publish yet (`package.py std --central`, asking Google's mirror, then the Portal with the token), so its sources stand for it in `--check`. Central
  has no trusted publishing, so rust2's `release` environment, not an export's `publish`,
  holds the `ai.kixel` namespace's Portal user token and signing key, under the names the
  Kotlin library's setup above gives them.
  Swift's goes to a repository of its own, since SwiftPM resolves a package from a
  repository's root, pushed by a GitHub App installed on it, whose `STD_SWIFT_APP_CLIENT_ID`
  and `STD_SWIFT_APP_PRIVATE_KEY` the `release` environment holds.
- **Depending.** An export's package requires at least the version of its language's std
  package the builder's checkout holds, up to the next ABI's first version, which Gradle's
  module metadata makes strict, so two exports on different ABIs fail to resolve rather than
  at run time. A tagged build checks that rust2 has released a version in that range
  (`package.py std --published`, before anything is uploaded, and for Swift also the release's
  `swift-resolve`, which resolves the package by URL before the mirror points anyone at it, and
  `--central-published` for the Kotlin package beside the Maven repository), since `main` may
  hold a version no std release has published yet. It checks the version, not its contents,
  and `main` may change a version `release` lacks, so a release pins a `release` commit,
  whose std versions `just ci` freezes. Go's
  requirement is exactly the checkout's version, which Go's module mirror must serve, since Go
  reads a required version's `go.mod` even where it selects a newer one; `package.py go` refuses an
  export's `go.mod` pinning a newer one: bump the rust2 pin instead.
- **Testing.** The builder's consumers, and rust2's own tests, take the std package as the
  checkout makes it, never a published one: the C and Python consumers install the package
  `package.py std` writes beside the export's, the Swift consumer's package depends on the
  Swift one unpacked by path, the Dart consumers override `rust2_std` with the
  package `package.py std` writes, the JVM and Android consumers resolve the Kotlin package from
  the Maven repository `package.py std --maven --local` writes, rust2's own Dart tests import it
  from [`runtime/rust2_std/`](../runtime/rust2_std/rust2_std.dart), the Go consumer replaces the
  Go module with the checkout's directory, and the export writes the runtime's headers under
  `include/rust2/`, with std.h's module map for Swift, for rust2's tests and for the packages
  that carry them until their language has a std package (React Native), or whose cgo includes them (Go), writes the
  `rust2.std` sources under `kotlin/rust2/std/` for rust2's tests and a build from source, and
  writes `rust2_std` beside its Python module for rust2's tests. rust2's C# tests compile
  `runtime/std.cs` as the package builds it, and the nightly's NativeAOT test restores the
  package `package.py std --language csharp` writes. C# has no export package yet, so the generated
  file's header names the `Rust2.Std` versions it takes, for its consumer's `PackageReference`.
  No test needs the Go module published.

`@rust2/std`, which the web, Node, and React Native bindings import, their JSR packages through
`npm:` ([TypeScript (web)](/ffi/README.md#typescript-web)), differs where the exporter
compiles it:

- **Writing it.** `rust2-ffi --std <dir>` writes it from [`std.ts`](../runtime/std.ts) and
  its manifest, [`runtime/std.json`](../runtime/std.json), and `package.py std --web <dir>`
  packs that with npm, apart from `std --out`, which needs no exporter.
- **Checking it.** Only the base's exporter could write the base's package again, so
  [`std/`](std) records what npm packs instead: its declarations, `web.d.ts`, and the SHA-256
  of each other file, `web.json`, which the `api_web_package` fixture holds to the checkout's
  build (`UPDATE_EXPECT=1 just ffi test api_web_package` refreshes them). `std --check`
  compares that record with `release`'s, refusing a change under the version `release` holds,
  and type-checks each use of `release`'s declarations on the ABI's line against the new ones
  ([`web_abi.mjs`](web_abi.mjs)), so a removed export or an incompatible signature needs the
  next ABI, while one `release` lacks may still change. It parses them with the `@babel/parser`
  that `BABEL_PARSER` names, which the dev shell and `mise.windows.toml` pin, so the check
  stays offline.
- **Depending on it.** A binding takes `^<version>` as a peer, which asks for the app's one
  copy, and the app adds it as its own dependency to pin that copy, since npm may resolve a
  conflicting peer out of range, pnpm may install a copy per parent, and Yarn installs no
  peer. The builder packs it beside each package that depends on it, as `std/`, for the
  consumers to install. A binding release's `tag` job fails until npm serves a version in
  that range, before any registry takes the release.
- **Publishing it.** `std.yml` packs it in a job without the release identity, and its `npm`
  job publishes it with provenance, skipping a version npm holds with the same files and
  failing on one it holds with others.

| Language | Package | Where |
| --- | --- | --- |
| C and C++ | `rust2_std` for CMake, CPS, and pkg-config: `include/rust2/std.h` and `std.hpp` | `rust2-std-<version>.tar.gz`, a release of this repository, `rust2-std-c-v<version>` |
| C# | `Rust2.Std`: the assembly of `std.cs` for .NET 10 and for .NET Standard 2.1, Unity's | `Rust2.Std.<version>.nupkg` on nuget.org, by trusted publishing |
| Dart | `rust2_std`: `package:rust2_std/rust2_std.dart`, the types an app uses, and `ffi.dart`, the C layouts and conversions a binding uses | pub.dev, from the tag `rust2-std-dart-v<version>`, which `std.yml` pushes and [`std-pub.yml`](/.github/workflows/std-pub.yml) publishes from, as pub.dev takes a package by OIDC only from a run on a tag |
| Go | `rust2.kixel.ai/std`, the pure-Go package `std`, `/v<ABI>` past ABI 1 | this repository's directory `ffi/runtime/go/std`, at the tag `ffi/runtime/go/std/v<version>`, which Go's module mirror serves through its page in `site/`, `std.html`, or `std/v<ABI>.html` past ABI 1; `package.py std --check` also holds its `go.mod`, its `ABI`, its license copies, and that page to what the tag must publish |
| Kotlin | the package `rust2.std`: `Bytes`, `Waker`, `Mut`, `Unsigned`, and the std values, whose native methods each export's library registers | `ai.kixel:rust2-std` on Maven Central, a jar for the JVM and Android, with sources and javadoc jars |
| TypeScript (web, Node, React Native) | `@rust2/std`: `std.js` and `std.d.ts` | npm |
| Python | `rust2_std`, a typed pure package of `Duration`, `Waker`, `Mut`, `ForeignReader`, and a record's base, which each export's extension takes and returns | the PyPI project `rust2-std`, as `rust2_std-<version>-py3-none-any.whl` |
| Swift | SwiftPM's `Rust2Std`, over std.h's clang module `CRust2Std` | the repository [kixel-ai/rust2-std-swift](https://github.com/kixel-ai/rust2-std-swift), tagged `<version>`, from `rust2-std-swift-<version>.tar.gz` |

## Sizes

Each job that writes a package adds a table to the run's summary, through `package.py
sizes`: the package's size, the total where it writes several, and each native library it
holds, raw and compressed, as its ZIP stores it, or deflated alone in a tarball or on its own.
A package over its registry's limit fails the job after the table. The nightly fails above
90% of the cap, or 95% for the moq stand-in until it splits per crate. The table reports each package's share, using the larger of the packed
and unpacked sizes when Go caps both. npm caps tarballs at about 192 MiB
of tarball, as its registry refuses a publish body over 256 MiB, which carries the tarball
in base64. PyPI caps each file at 100 MiB, GitHub caps a release asset at 2 GiB, Go caps
each module at 500 MiB, and JSR caps a package version at 20 MiB. Maven Central takes any size, so its table
totals the jars and the AAR, nearly all of what its monthly quota counts. The binding benchmark's report sizes the Node-API addon as well,
which no binding job packages.

## Reproducible builds

A rebuild of a commit makes the same bytes, so **Re-run all jobs** finds each registry
holding exactly the files it would upload, and anyone with the commit can check them.

- **Time.** Every file takes `SOURCE_DATE_EPOCH`, or else the commit's time, whatever its
  archive format: the builder writes each ZIP itself, with sorted entries, fixed modes, and
  no host, umask, or time of its own, and rewrites each repaired wheel the same way, its
  RECORD rebuilt. Zlib's own output, and liblzma's for the jar's XZ-compressed libraries,
  are the one thing a host could still change: a rebuild on another runner image may differ.
- **Paths.** A checkout at any path builds the same bytes, as long as the export keeps its
  place beside the crate: the exporter writes the crate's facade, and the patches and crates
  it resolves with, relative to the export, and `build` and `web` run cargo through
  `/tmp/rust2-ffi` (`C:\rust2-ffi` on Windows), a link to the deepest directory holding the
  export, those crates, and their workspaces. Cargo hashes a path crate outside the
  generated crate's workspace, the facade, by its absolute path into every symbol, and
  dlltool names a Windows GNU library's import symbols after its target directory, so each
  sees one path wherever the checkout is. One build at a time holds the link: a second fails
  while it exists, and one a killed build left must be removed. An export at another depth
  from the crate writes another relative path, so other symbols; one whose own path holds a
  symlink, or on another drive from the crate, keeps the absolute path, so builds the same
  only at the same path, as does a crate whose manifest names any path absolutely, or a
  build whose `.cargo/config.toml` names a path package (a path `[patch]` or `paths`), which
  cargo joins from the config's real directory: cargo would read it through the link as a
  second package, so such a build runs without the link. The crate's workspace, the exported crate, and `CARGO_HOME`, by
  each spelling, are remapped to fixed names for rustc and the C compilers, so panic
  messages and debug info name no checkout. This takes `RUSTFLAGS` over a
  `.cargo/config.toml`'s `rustflags`, so a config that sets any fails the build: export them
  as `RUSTFLAGS`, which the builder keeps. Apple builds also stamp no archive time
  (`ZERO_AR_DATE`), and Windows links with `/Brepro`. rustc's random temporary directory in
  a Windows GNU import symbol's name is replaced by zeros.
- **Checked.** The Swift job builds the XCFramework twice and fails unless both ZIPs match.
  With `reproduce: true`, every build host builds a second time, from a second checkout and
  export a level deeper, and `package.py same` fails unless each wheel, static library, C
  archive, Dart library, and Kotlin library, the Go module's included, matches byte for
  byte; the Maven job builds its repository and its Android symbols ZIP a second time from a copy of the export a level
  deeper, which must match too, the web job builds its npm tarball from the second checkout,
  and the React Native job packs its tarball again; rust2
  turns it on for its api fixture. It doubles the build and shares the same 120-minute
  build-job cap as ordinary runs, including in nightlies. Use it only when both builds
  fit that cap; slow legs of a large crate can be cancelled before comparison.

**Attestations and SBOM.** `package.py build` writes `sbom.cdx.json`, a CycloneDX SBOM of
the crates the binding links (normal dependencies, platform-neutral, with each registry
crate's checksum from `Cargo.lock`), which every wheel also carries in
`.dist-info/sboms/` (PEP 770) and the build hosts must agree on. The caller's `attest` job
runs on a tag, before anything is published, and gives every wheel, the XCFramework, the Go
module's `.zip` and `.mod`, each C archive, each Dart library, the jar, the AAR, their POM and Gradle metadata, the
AAR's native debug symbols ZIP, and the npm tarballs a build provenance attestation and an SBOM attestation (each tarball's from its
own `sbom.cdx.json`, the Kotlin library's from its CycloneDX file), which
`gh attestation verify <file> --repo <owner>/<repo>` checks. Only that job holds `id-token` and `attestations`
write; the builder stays read-only. PyPI's trusted publishing uploads its own PEP 740
attestations for the wheels as well.

## Other registries

The same boundary holds for each destination: the builder makes and checks the artifact
from Cargo facts, the caller's workflow names the identity and credential. A language whose
generator rust2-ffi lacks is unsupported, not a package without its binding; C# has its
generator and its std package, `Rust2.Std`, and lacks only an export's package.

| Destination | Builder work | What only the caller can say |
| --- | --- | --- |
| NuGet | An export's managed assembly, referencing `Rust2.Std`, and its RID-specific native assets | Package ID ownership, credentials, and target frameworks |

Cargo's `repository` can suggest a Go module path or a Maven namespace but cannot prove
either is the publisher's; a Cargo name need not be the existing PyPI or npm name. Where
a registry requires a field Cargo leaves optional, such as a license, its absence fails
the build.

Prior art: [maturin](https://www.maturin.rs/distribution.html) and
[cibuildwheel](https://cibuildwheel.pypa.io) own Python wheel matrices, and
[BoltFFI](https://github.com/boltffi/boltffi) packages annotated crates locally; none
establishes registry ownership, which is why publication stays in the caller.
