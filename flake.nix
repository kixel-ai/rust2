{
  description = "rust2: Rust to other languages and faster builds";

  nixConfig = {
    extra-substituters = [ "https://nix.kixel.quest" ];
    extra-trusted-public-keys = [ "nix.kixel.quest-2:VxG5pPqlpBKsAoH+pudaBvTehL5DRBbkMtblKZnK8qY=" ];
  };

  inputs = {
    # quest's nixpkgs, so every repository's dev shell gets the same C compiler and mbx
    # shares build scripts, proc-macros, and the crates built on them across repositories.
    nixpkgs.follows = "quest/nixpkgs";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # The quest CLI, which also serves the quest guide and skills the stubs in
    # .claude/skills call. Bumping it upgrades them and moves the nixpkgs above with it.
    quest = {
      url = "github:kixel-ai/quest";
      inputs.flake-utils.follows = "flake-utils";
    };
    # The benchmark runner and harness the binding benchmark counts with, and the Valgrind
    # they count under. Its own nixpkgs, so its lock alone moves that Valgrind.
    swole = {
      url = "github:kixel-ai/swole";
      inputs.flake-utils.follows = "flake-utils";
      inputs.quest.follows = "quest";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
      quest,
      swole,
      ...
    }:
    flake-utils.lib.eachSystem
      [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ]
      (
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [
              (import rust-overlay)
              # This nixpkgs' swift-collections fails on macOS in install_name_tool, which finds
              # no room in its dylibs' load commands for the rpaths it adds. Link with the
              # headerpad that newer nixpkgs sets, which also fixes everything Swift built on it.
              # Drop it once quest's nixpkgs carries that.
              (final: prev: {
                swiftPackages =
                  if prev.stdenv.hostPlatform.isDarwin then
                    prev.swiftPackages.overrideScope (
                      _: swift: {
                        swift-collections = swift.swift-collections.overrideAttrs (old: {
                          env = (old.env or { }) // {
                            NIX_LDFLAGS = "-headerpad_max_install_names";
                          };
                        });
                      }
                    )
                  else
                    prev.swiftPackages;
              })
            ];
          };
          toolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          # Playwright's WPE build of WebKit, headless over Mesa's software EGL, so a host
          # with no GPU or display runs it: `webkit-headless <url>`. Its tip-of-tree engine
          # stands in for Safari, which has no Linux build.
          webkit-headless =
            let
              browsers = pkgs.playwright-driver.browsers;
              webkit = pkgs.lib.findFirst (
                name: pkgs.lib.hasPrefix "webkit-" name
              ) (throw "playwright-driver ships no WebKit") (builtins.attrNames browsers.passthru.entries);
            in
            pkgs.writeShellScriptBin "webkit-headless" ''
              export LIBGL_ALWAYS_SOFTWARE=1
              export __EGL_VENDOR_LIBRARY_DIRS=${pkgs.mesa}/share/glvnd/egl_vendor.d
              exec ${browsers.passthru.entries.${webkit}}/minibrowser-wpe/MiniBrowser --headless "$@"
            '';
          # The benchmark's nightly levers (--jobs-frontend, cranelift, self-profile).
          # Bumping the date is a benchmark corpus change: numbers before and
          # after it do not compare.
          nightly = pkgs.rust-bin.nightly."2026-10-22".minimal.override {
            extensions = [ "rustc-codegen-cranelift-preview" ];
          };
          # The nightly workspace's toolchain, kept off PATH so the stable workspace keeps the
          # stable one. The drivers' justfiles and xtask's toolchain builder put it first for their recipes.
          tsToolchain = pkgs.rust-bin.fromRustupToolchainFile ./nightly/rust-toolchain.toml;
          # A package's source: a workspace's manifest and lockfile, in `root`, every manifest
          # under `members`, which cargo loads to build any one member, and `dirs`, what the
          # package builds. postPatch gives each crate left out an empty crate root, so editing it
          # leaves the package's derivation alone. Without the fixtures, workspaces of their own
          # that no package builds.
          workspaceSrc =
            {
              root,
              members,
              dirs,
            }:
            pkgs.lib.fileset.toSource {
              root = ./.;
              fileset =
                pkgs.lib.fileset.difference
                  (pkgs.lib.fileset.unions (
                    [
                      (root + "/Cargo.toml")
                      (root + "/Cargo.lock")
                    ]
                    ++ map (pkgs.lib.fileset.fileFilter (file: file.name == "Cargo.toml")) members
                    ++ dirs
                  ))
                  (
                    pkgs.lib.fileset.unions [
                      ./ffi/fixtures
                      ./nightly/ts/fixtures
                    ]
                  );
            };
          # The nightly workspace, with rust2-ffi under ffi/ and the stable crates it depends on
          # by path, without the stable workspace's manifest, which they leave alone.
          nightlySrc =
            dirs:
            workspaceSrc {
              root = ./nightly;
              members = [
                ./nightly
                ./ffi
                ./step
                ./wire
              ];
              inherit dirs;
            };
          workspaceStubs = ''
            for manifest in $(find . -name Cargo.toml); do
              dir=''${manifest%/Cargo.toml}
              if [ ! -e "$dir/src/lib.rs" ] && [ ! -e "$dir/src/main.rs" ] && [ ! -e "$dir/lib.rs" ]; then
                mkdir -p "$dir/src" && touch "$dir/src/lib.rs"
              fi
            done
          '';
          # What a driver links beside rustc's own driver, which takes `-lz`, a library
          # nixpkgs' macOS SDK omits.
          driverLibs = pkgs.lib.optional pkgs.stdenv.hostPlatform.isDarwin pkgs.zlib;
          quest-cli = quest.packages.${system}.default;
          # std checked once per toolchain for the TypeScript driver's target, with the
          # profile translation reads its MIR at, as the RUST2_SYSROOT rust2-ts takes instead of
          # the one its launcher builds into the user's cache, and for the web binding's, whose
          # MIR rust2-ffi walks for what the web lacks. Offline, from the crates rust-src vendors.
          rust2-ts-std = pkgs.stdenv.mkDerivation {
            name = "rust2-ts-std";
            dontUnpack = true;
            nativeBuildInputs = [ tsToolchain ];
            buildPhase = ''
              export CARGO_HOME=$TMPDIR/cargo CARGO_UNSTABLE_PROFILE_RUSTFLAGS=true
              mkdir -p sysroot/src && cd sysroot
              printf '[package]\nname = "sysroot"\nversion = "0.0.0"\nedition = "2024"\n' > Cargo.toml
              touch src/lib.rs
              # The crates and profile nightly/driver/launch/src/sysroot.rs builds the user cache's with.
              cargo check --offline --target wasm32-unknown-unknown --target wasm32-wasip1 -Zbuild-std=core,alloc,std,panic_abort \
                --config "source.crates-io.replace-with = 'vendored'" \
                --config "source.vendored.directory = '${tsToolchain}/lib/rustlib/src/rust/library/vendor'" \
                --config ${./nightly/driver/launch/src/profile.toml}
            '';
            installPhase = ''
              for target in wasm32-unknown-unknown wasm32-wasip1; do
                lib=$out/lib/rustlib/$target/lib
                mkdir -p $lib
                find target/$target -name 'lib*.rmeta' ! -name 'libsysroot-*' -exec cp -t $lib {} +
              done
            '';
          };
          # The launcher and the driver beside it, which links its nightly's rustc libraries,
          # whose rpath finds them here. The launcher runs cargo and rustc from the same nightly.
          rust2-ts =
            (pkgs.makeRustPlatform {
              cargo = tsToolchain;
              rustc = tsToolchain;
            }).buildRustPackage
              {
                pname = "rust2-ts";
                version = "0.0.0";
                # With the driver front end it shares, which it depends on by path.
                src = nightlySrc [
                  ./nightly/ts
                  ./nightly/driver
                ];
                postPatch = workspaceStubs;
                cargoRoot = "nightly";
                buildAndTestSubdir = "nightly/ts";
                cargoLock.lockFile = ./nightly/Cargo.lock;
                cargoBuildFlags = [
                  "--package"
                  "rust2-ts"
                ];
                RUSTFLAGS = "-C link-args=-Wl,-rpath,${tsToolchain}/lib";
                nativeBuildInputs = [ pkgs.makeWrapper ];
                buildInputs = driverLibs;
                # The launcher takes the toolchain from here rather than rustup, and the MIR sysroot
                # rather than the user cache's; tsc checks bindings, from the caller's PATH first.
                # wrapProgram renames the launcher, which finds the driver by its own name.
                postInstall = ''
                  wrapProgram $out/bin/rust2-ts --set-default RUST2_TOOLCHAIN ${tsToolchain} \
                    --set-default RUST2_SYSROOT ${rust2-ts-std} \
                    --suffix PATH : ${pkgs.typescript}/bin
                '';
                # The tests need node, tsc, and wasm builds: `just ts test` runs them.
                doCheck = false;
              };
          # Standalone cargo wrappers on the driver's pinned nightly.
          driverPackage =
            name: package: extra:
            (pkgs.makeRustPlatform {
              cargo = tsToolchain;
              rustc = tsToolchain;
            }).buildRustPackage
              {
                pname = "rust2-${name}";
                version = "0.0.0";
                src = nightlySrc ([ ./nightly/driver ] ++ extra);
                postPatch = workspaceStubs;
                cargoRoot = "nightly";
                buildAndTestSubdir = "nightly/driver/${name}";
                cargoLock.lockFile = ./nightly/Cargo.lock;
                cargoBuildFlags = [
                  "--package"
                  package
                ];
                RUSTFLAGS = "-C link-args=-Wl,-rpath,${tsToolchain}/lib";
                nativeBuildInputs = [ pkgs.makeWrapper ];
                buildInputs = driverLibs;
                # It checks with the caller's cargo, so a Cargo shim its dev shell puts first,
                # such as mbx's, caches the dependencies, or else with its own nightly's; build
                # scripts run its nightly's rustc as `$RUSTC`, unless the caller names another.
                postInstall = ''
                  wrapProgram $out/bin/rust2-${name} \
                    --suffix PATH : ${tsToolchain}/bin \
                    --set-default RUSTC ${tsToolchain}/bin/rustc
                '';
                # The tests run cargo on a fixture workspace: `just driver test` runs them.
                doCheck = false;
              };
          # The workspace releaser, on the repo's stable toolchain. It runs the
          # caller's cargo, which matches the workspace it releases, and git and
          # cargo-semver-checks from here if none.
          rust2-release =
            (pkgs.makeRustPlatform {
              cargo = toolchain;
              rustc = toolchain;
            }).buildRustPackage
              {
                pname = "rust2-release";
                version = "0.0.0";
                # The stable workspace, every member's manifest, and its own sources.
                src = workspaceSrc {
                  root = ./.;
                  members = [
                    ./ffi/c
                    ./ffi/cpp
                    ./ffi/go
                    ./ffi/ir
                    ./ffi/pack
                    ./ffi/std
                    ./ffi/swift
                    ./release
                    ./step
                    ./vango
                    ./wire
                    ./xtask
                  ];
                  dirs = [ ./release/src ];
                };
                postPatch = workspaceStubs;
                buildAndTestSubdir = "release";
                cargoLock.lockFile = ./Cargo.lock;
                cargoBuildFlags = [
                  "--package"
                  "rust2-release"
                ];
                nativeBuildInputs = [ pkgs.makeWrapper ];
                postInstall = ''
                  wrapProgram $out/bin/rust2-release \
                    --suffix PATH : ${pkgs.git}/bin:${pkgs.cargo-semver-checks}/bin
                '';
                # The tests build scratch workspaces with git and cargo: `just release test` runs them.
                doCheck = false;
              };
          # The exporter, on the drivers' nightly, run by cargo as rustc under the caller's
          # cargo, whose rustc the glue builds with.
          rust2-ffi =
            (pkgs.makeRustPlatform {
              cargo = tsToolchain;
              rustc = tsToolchain;
            }).buildRustPackage
              {
                pname = "rust2-ffi";
                version = "0.0.0";
                # With the front end it shares, and the licenses `--std` packs.
                src = nightlySrc [
                  ./ffi
                  ./nightly/driver
                  ./nightly/extract
                  ./LICENSE-MIT
                  ./LICENSE-APACHE
                ];
                postPatch = workspaceStubs;
                cargoRoot = "nightly";
                buildAndTestSubdir = "ffi";
                cargoLock.lockFile = ./nightly/Cargo.lock;
                cargoBuildFlags = [
                  "--package"
                  "rust2-ffi"
                ];
                RUSTFLAGS = "-C link-args=-Wl,-rpath,${tsToolchain}/lib";
                nativeBuildInputs = [ pkgs.makeWrapper ];
                buildInputs = driverLibs;
                # A wasm32-wasip1 export checks std's MIR from the sysroot, which a stable
                # cargo could not build with -Zbuild-std.
                postInstall = ''
                  wrapProgram $out/bin/rust2-ffi --set-default RUST2_SYSROOT ${rust2-ts-std}
                '';
                # The tests build every language's binding: `just ffi test` runs them.
                doCheck = false;
              };
          # The benchmark runner and the Valgrind it counts under.
          swole-pkgs = swole.packages.${system};
          # The Android SDK the Kotlin binding's classes compile against, which
          # ffi/release/package.py's ANDROID_COMPILE_SDK names: a bump there misses
          # android-jar's hash until it follows.
          androidCompileSdk =
            let
              lines = pkgs.lib.splitString "\n" (builtins.readFile ./ffi/release/package.py);
              sdk = builtins.filter (match: match != null) (
                map (builtins.match "ANDROID_COMPILE_SDK = ([0-9]+)") lines
              );
            in
            assert pkgs.lib.assertMsg (
              builtins.length sdk == 1
            ) "ffi/release/package.py sets ANDROID_COMPILE_SDK once";
            builtins.head (builtins.head sdk);
          # The fetched inputs' versions, which toolVersions reports.
          fetched = {
            kotlinx-coroutines = "1.10.2";
            xz-java = "1.12";
            android-platform = "${androidCompileSdk}_r02";
          };
          # rust2-ffi's generated async Kotlin needs coroutines on the
          # classpath; nixpkgs has no jar.
          kotlinx-coroutines = pkgs.fetchurl {
            url = "https://repo1.maven.org/maven2/org/jetbrains/kotlinx/kotlinx-coroutines-core-jvm/${fetched.kotlinx-coroutines}/kotlinx-coroutines-core-jvm-${fetched.kotlinx-coroutines}.jar";
            hash = "sha256-XKF1s43zMf1kFVs1zYyuElH6nuNpcJs21C4KKIzM4/0=";
          };
          # XZ for Java, which decompresses the libraries a release's desktop jar bundles, at
          # the release's own pin (ffi/release/package.py's XZ_JAVA).
          xz-java = pkgs.fetchurl {
            url = "https://repo1.maven.org/maven2/org/tukaani/xz/${fetched.xz-java}/xz-${fetched.xz-java}.jar";
            hash = "sha256-PhWKh71z2K+0tugjnAE7fQScSFY/RYYM6ZzS5EjPSms=";
          };
          # The android.jar of that SDK, alone of Google's platform archive, which the gate's
          # Kotlin compiles against as an Android build does (package.py's android_jar).
          android-jar = pkgs.fetchurl {
            name = "android-${androidCompileSdk}.jar";
            url = "https://dl.google.com/android/repository/platform-${fetched.android-platform}.zip";
            downloadToTemp = true;
            postFetch = ''
              ${pkgs.unzip}/bin/unzip -p "$downloadedFile" android-${androidCompileSdk}/android.jar > "$out"
            '';
            hash = "sha256-RWZmPDh24CK0+kztjIaXxKsWiCZ/CQEU/ZLQJ7MuYZs=";
          };
          # mise's own release, which `just fix-mise` refreshes mise.windows.lock with: nixpkgs'
          # mise predates the lockfile version the Windows pins use.
          mise =
            let
              version = "2026.12.4";
              release =
                {
                  x86_64-linux = [
                    "linux-x64-musl"
                    "sha256-1BNNJ9N8PY3/ajZqTdsOq+DhUoxEJt2BWOIxU6/4hGc="
                  ];
                  aarch64-linux = [
                    "linux-arm64-musl"
                    "sha256-gVRwbYMMEzpxN1+vpptZ/2iGBNMhBq1KoaGILwLOmaE="
                  ];
                  x86_64-darwin = [
                    "macos-x64"
                    "sha256-sdBwkDQdatws1Ds3iM1xgfp3bNDGvvAnipX4rVfMFaM="
                  ];
                  aarch64-darwin = [
                    "macos-arm64"
                    "sha256-0r0s6TppQZ1OfvYiFUnl2nzejMsaPXfc73UiUKkoO2Q="
                  ];
                }
                .${system};
            in
            pkgs.stdenvNoCC.mkDerivation {
              pname = "mise";
              inherit version;
              src = pkgs.fetchurl {
                url = "https://github.com/jdx/mise/releases/download/v${version}/mise-v${version}-${builtins.elemAt release 0}.tar.gz";
                hash = builtins.elemAt release 1;
              };
              installPhase = "install -Dm755 bin/mise $out/bin/mise";
              # Upstream's binaries as released: static on Linux, signed on macOS.
              dontFixup = true;
            };
          # What every shell but the benchmark's carries.
          basePackages = with pkgs; [
            toolchain
            just
            git
            jq
            cargo-nextest
            cargo-shear
            cargo-sort
          ];
          # stdenv's setup otherwise prepends `-rpath <checkout>/outputs/out/lib` to NIX_LDFLAGS, a
          # directory no build installs to, which puts the checkout's path in every binary and makes
          # each worktree's links differ.
          NIX_NO_SELF_RPATH = "1";
          # Every dev and test build skips debuginfo, as on a maintainer's host, so a build's speed
          # and size measured on one holds on the other. The environment reaches the fixtures, the
          # glue, and the corpus, each a workspace of its own, and wins over a user's
          # ~/.cargo/config.toml. Workflows that skip the dev shell set it in their env.
          CARGO_PROFILE_DEV_DEBUG = "false";
          shell =
            {
              tools ? [ ],
              drivers ? false,
            }:
            pkgs.mkShell (
              pkgs.lib.mergeAttrsList (map (group: group.env or { }) tools)
              // pkgs.lib.optionalAttrs drivers {
                RUST2_TOOLCHAIN = tsToolchain;
                RUST2_SYSROOT = rust2-ts-std;
              }
              // {
                inherit NIX_NO_SELF_RPATH CARGO_PROFILE_DEV_DEBUG;
                packages = pkgs.lib.unique (
                  basePackages ++ pkgs.lib.concatMap (group: group.packages or [ ]) tools
                );
                nativeBuildInputs = pkgs.lib.optionals drivers driverLibs;
                # The pinned toolchain goes on PATH ahead of everything the host had, which
                # shadows the Cargo shim `mbx setup` installs. Put it back in front, as moq's dev
                # shell does, so cargo builds through mbx's cache wherever the host set one up,
                # the land gate included. The nightly projects' recipes keep it ahead of their
                # toolchain through RUST2_CARGO_SHIM. `setup --status` names the shim on its first
                # line even when it is missing, and its exit code also fails over unrelated setup,
                # so only the shim existing decides.
                shellHook = (
                  ''
                    # An outer shell's shim must not outlive a host without one: the recipes
                    # would still put its directory ahead of the toolchain.
                    unset RUST2_CARGO_SHIM
                    shim=$(mbx setup --status 2>/dev/null | sed -n '1s/.*: //p' || true)
                    if [ -x "$shim" ]; then
                      export RUST2_CARGO_SHIM=''${shim%/*}
                      export PATH="$RUST2_CARGO_SHIM:$PATH"
                    fi
                    unset shim
                  ''
                  + pkgs.lib.optionalString drivers ''
                    # Each driver's recipes write scratch into a plain target/ beside them, which no
                    # cargo build owns since the nightly workspace's is nightly/target. A link there is
                    # mbx's, from a build of that directory as a workspace of its own, which mbx
                    # evicts as abandoned: drop it, so the scratch lands in the checkout.
                    root=$(git rev-parse --show-toplevel 2>/dev/null || true)
                    for dir in nightly/driver ffi nightly/ts; do
                      if [ -n "$root" ] && [ -L "$root/$dir/target" ]; then
                        rm "$root/$dir/target"
                      fi
                    done
                    unset root dir
                  ''
                );
              }
            );
          jsTools.packages = with pkgs; [
            nodejs
            typescript
            bun
            esbuild
          ];
          denoTools.packages = jsTools.packages ++ [ pkgs.deno ];
          # The CLI's JS glue must match the TS fixture's locked wasm-bindgen.
          tsTools = [
            jsTools
            { packages = [ pkgs.wasm-bindgen-cli_0_2_129 ]; }
          ];
          ffiTools = {
            cpp.env.RUST2_CLANG = "${pkgs.llvmPackages_23.clang}/bin/clang++";
            kotlin = {
              packages = with pkgs; [
                kotlin
                python3
              ];
              env = {
                KOTLINX_COROUTINES = "${kotlinx-coroutines}";
                XZ_JAVA = "${xz-java}";
                ANDROID_JAR = "${android-jar}";
              };
            };
            python = {
              packages = with pkgs; [
                python3
                mypy
                pyright
              ];
            };
            # The swift wrapper doesn't copy swiftc's broken flag.
            swift.packages = pkgs.lib.optional (!pkgs.swift.swiftc.meta.broken) pkgs.swift;
            go.packages = [ pkgs.go ];
            web.packages = denoTools.packages ++ [ pkgs.python3 ];
          };
          # rust2-release's API checks run it.
          releaseTools.packages = [ pkgs.cargo-semver-checks ];
          driverShell =
            tools:
            shell {
              inherit tools;
              drivers = true;
            };
          # The default shell's, which `just ci` runs in.
          defaultTools = [
            {
              packages = with pkgs; [
                quest-cli
                gh
                cargo-deny
                actionlint
                shellcheck
                shfmt
                taplo
                nixfmt
              ];
            }
            releaseTools
          ]
          ++ tsTools
          ++ builtins.attrValues ffiTools;
          # Each tool the default shell gives `just ci`, with its version, which
          # sh/check-mise.py holds mise.windows.toml's pins to. Evaluation fails when the default
          # shell gains a package this map lacks.
          toolVersions =
            let
              packages = {
                inherit toolchain quest-cli;
                inherit (pkgs)
                  just
                  git
                  jq
                  cargo-nextest
                  cargo-shear
                  cargo-sort
                  gh
                  cargo-deny
                  actionlint
                  shellcheck
                  shfmt
                  taplo
                  nixfmt
                  cargo-semver-checks
                  nodejs
                  typescript
                  bun
                  esbuild
                  deno
                  kotlin
                  python3
                  mypy
                  pyright
                  swift
                  go
                  ;
                wasm-bindgen-cli = pkgs.wasm-bindgen-cli_0_2_129;
                # Kotlin's, which puts its java on PATH.
                jdk = pkgs.jre;
                clang = pkgs.llvmPackages_23.clang;
              };
              # By name, which a broken package such as swift on some systems still has.
              names = map (package: package.name) (builtins.attrValues packages);
              missing = builtins.filter (package: !builtins.elem package.name names) (
                basePackages ++ pkgs.lib.concatMap (group: group.packages or [ ]) defaultTools
              );
            in
            assert pkgs.lib.assertMsg (missing == [ ])
              "toolVersions lacks ${pkgs.lib.concatMapStringsSep ", " (package: package.name) missing}";
            builtins.mapAttrs (_: pkgs.lib.getVersion) packages
            // fetched
            // {
              # quest reports a short commit as its version; the full one is what a release tag names.
              quest-cli = quest.rev;
            };
        in
        {
          packages = {
            quest = quest-cli;
            ts = rust2-ts;
            lite = driverPackage "lite" "rust2-lite" [ ];
            wire = driverPackage "wire" "rust2-wire-driver" [ ./wire ];
            ffi = rust2-ffi;
            release = rust2-release;
            # Built only when a recipe running on it asks: it compiles from source.
            inherit mise;
          }
          // pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
            # sh/coverage.py's tracer. strace 7.3 takes a tracee that left its signal-delivery-stop,
            # as one whose thread called exit_group does, for a group-stop, and aborts the trace
            # when the PTRACE_LISTEN that follows fails. The fix is on strace's master, so the
            # first release after 7.3 holds it.
            strace = pkgs.strace.overrideAttrs (old: {
              patches =
                (old.patches or [ ])
                ++ pkgs.lib.optional (pkgs.lib.versionOlder old.version "7.4") (
                  pkgs.fetchpatch {
                    url = "https://github.com/strace/strace/commit/3a4f0c7c3969ec6e25e729ed6b36a0391764a375.patch";
                    includes = [ "src/strace.c" ];
                    hash = "sha256-M++KfCz3XC5U74X8PASzL2vYU57TDXZNbfp5fBw3bRA=";
                  }
                );
            });
          };
          # `just bench` enters this shell; the nightly toolchain stays off PATH
          # so stable remains the default. It holds only what the benchmark runs.
          devShells.build-bench = pkgs.mkShell {
            packages =
              with pkgs;
              [
                toolchain
                just
                jq
                git
                taplo
                hyperfine
                cargo-nextest
                measureme
                # vango.sh hashes the hub token it grants.
                b3sum
                # proc-macros.sh's report reads moq's lockfiles.
                python3
              ]
              # The alternative linkers the stable variants measure are ELF-only.
              ++ lib.optionals stdenv.hostPlatform.isLinux [
                mold
                wild
                # proc-macros.sh counts each compile's instructions.
                perf
              ];
            RUST2_BENCH_NIGHTLY = "${nightly}/bin";
            # vango-opt.sh's rust2-ffi corpus builds the exporter, which links rustc's internals.
            RUST2_TOOLCHAIN = tsToolchain;
            inherit NIX_NO_SELF_RPATH;
          };
          devShells.default = driverShell defaultTools;
          # `nix eval --json .#toolVersions`, which sh/check-mise.py reads.
          legacyPackages = { inherit toolVersions; };
          devShells.release = shell { tools = [ releaseTools ]; };
          devShells.driver = driverShell [ ];
          devShells.ts = driverShell tsTools;
          devShells.ffi = driverShell (builtins.attrValues ffiTools);
          devShells.ffi-c = self.devShells.${system}.driver;
          devShells.ffi-cpp = driverShell [ ffiTools.cpp ];
          devShells.ffi-go = driverShell [ ffiTools.go ];
          devShells.ffi-kotlin = driverShell [ ffiTools.kotlin ];
          devShells.ffi-node = driverShell [ denoTools ];
          devShells.ffi-python = driverShell [ ffiTools.python ];
          devShells.ffi-swift = driverShell [ ffiTools.swift ];
          devShells.ffi-web = driverShell [ ffiTools.web ];
          # `just ts bench` adds Chrome and Firefox as engines, and `just ffi browsers` runs the
          # web binding's test in them, and in WebKit on Linux, which stands in for Safari. Apart for
          # their size. Binaryen's wasm2js lowers the bench's wasm32 build to JavaScript for its
          # wasm2js route, and bench/ffi/simd128.sh compresses modules with brotli.
          devShells.bench = self.devShells.${system}.default.overrideAttrs (
            old:
            {
              nativeBuildInputs =
                old.nativeBuildInputs
                ++ [
                  pkgs.chromium
                  pkgs.firefox
                  pkgs.binaryen
                  pkgs.brotli
                ]
                ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [ webkit-headless ]
                # `just ffi count` counts the programs' instructions with swole, on x86_64 Linux only.
                ++ pkgs.lib.optionals (pkgs.stdenv.hostPlatform.isLinux && pkgs.stdenv.hostPlatform.isx86_64) [
                  swole-pkgs.default
                ];
              # `just ffi bench` builds moq's rs/libmoq, whose VAAPI bindings run bindgen.
              LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";
            }
            # The programs' hooks build over the header of the Valgrind swole counts under, so a bump
            # moves both. swole pins it on Linux alone, the one place it counts.
            // pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
              RUST2_VALGRIND_INCLUDE = "${swole-pkgs.valgrind.dev}/include";
            }
          );
          # Clang beside the default shell's GCC, which the nightly builds the exporter's C++ with.
          devShells.clang = self.devShells.${system}.default.overrideAttrs (old: {
            nativeBuildInputs = old.nativeBuildInputs ++ [ pkgs.clang ];
          });
          # `just ffi sanitize` builds the glue with the nightly's sanitizers, linked by clang,
          # runs it under the nightly's Miri and Valgrind, and runs the Python on a debug build of
          # the newest CPython, which nothing caches. llvm-symbolizer names a report's frames.
          devShells.sanitize = self.devShells.${system}.clang.overrideAttrs (old: {
            nativeBuildInputs = old.nativeBuildInputs ++ [
              pkgs.llvm
              pkgs.valgrind
            ];
            RUST2_PYTHON_DEBUG = "${pkgs.python315.override { enableDebug = true; }}/bin/python3";
            # The sanitizers' and Valgrind's reports name their frames' lines from the debuginfo.
            CARGO_PROFILE_DEV_DEBUG = "true";
            RUST2_TOOLCHAIN = tsToolchain.override {
              extensions =
                (builtins.fromTOML (builtins.readFile ./nightly/rust-toolchain.toml)).toolchain.components
                ++ [
                  "miri"
                ];
            };
          });
          # `just ffi android` builds the Kotlin's library for an Android device, with the NDK
          # cargo-ndk finds through ANDROID_NDK_HOME, and `just ffi moq-api` stages moq's API on
          # each Android ABI moq ships, and the x86 emulator runs the 32-bit test: the SDK and
          # NDK are the caller's, as moq's Android build takes the GitHub runner image's.
          devShells.android = self.devShells.${system}.default.overrideAttrs (old: {
            nativeBuildInputs = old.nativeBuildInputs ++ [ pkgs.cargo-ndk ];
            RUST2_TOOLCHAIN = tsToolchain.override {
              targets =
                (builtins.fromTOML (builtins.readFile ./nightly/rust-toolchain.toml)).toolchain.targets
                ++ [
                  "aarch64-linux-android"
                  "armv7-linux-androideabi"
                  "x86_64-linux-android"
                ];
            };
          });
          formatter = pkgs.nixfmt;
        }
      );
}
