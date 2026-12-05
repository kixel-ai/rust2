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
          toolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain-stable.toml;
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
          # Hermes at the tag React Native 0.88.1 pins, built for the host, which nixpkgs
          # doesn't package: the engine the React Native binding runs on off a device, in its
          # test, moq run, and benchmark column. Laid out as a checkout built into its
          # `build`, as RUST2_HERMES names one.
          hermes = pkgs.stdenv.mkDerivation {
            pname = "hermes";
            version = "260318099.0.5";
            src = pkgs.fetchFromGitHub {
              owner = "facebook";
              repo = "hermes";
              tag = "hermes-v260318099.0.5";
              hash = "sha256-OJb3UDHxvoN9euDgpsWb+OO8VSLzxq6CLZw4Vr942hk=";
            };
            nativeBuildInputs = with pkgs; [
              cmake
              ninja
              python3
            ];
            buildInputs = [ pkgs.icu ];
            cmakeFlags = [
              "-DCMAKE_BUILD_TYPE=Release"
              "-DHERMES_ENABLE_TEST_SUITE=OFF"
            ];
            ninjaFlags = [
              "hermesvm"
              "jsi"
            ];
            installPhase = ''
              mkdir -p $out/build/lib $out/build/jsi
              cp -r ../API ../public ../include $out/
              cp -r lib/config $out/build/lib/
              cp lib/libhermesvm${pkgs.stdenv.hostPlatform.extensions.sharedLibrary} $out/build/lib/
              cp jsi/libjsi.a $out/build/jsi/
            '';
          };
          # The benchmark's nightly levers (--jobs-frontend, cranelift, self-profile).
          # Bumping the date is a benchmark corpus change: numbers before and
          # after it do not compare.
          nightly = pkgs.rust-bin.nightly."2026-10-22".minimal.override {
            extensions = [ "rustc-codegen-cranelift-preview" ];
          };
          # The nightly workspace's toolchain, kept off PATH so kla and rust2-std keep the
          # stable one. The drivers' justfiles put it first for their recipes.
          tsToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          # A driver's source: the nightly workspace's manifest and lockfile, every member's
          # manifest, which cargo loads to build any one member, and `dirs`, what the driver
          # builds. postPatch gives each member left out an empty crate root, so editing it
          # leaves the package's derivation alone.
          workspaceSrc =
            dirs:
            pkgs.lib.fileset.toSource {
              root = ./.;
              fileset = pkgs.lib.fileset.unions (
                [
                  ./Cargo.toml
                  ./Cargo.lock
                ]
                ++ map (pkgs.lib.fileset.fileFilter (file: file.name == "Cargo.toml")) [
                  ./driver
                  ./ffi
                  ./go
                  ./ts
                ]
                ++ dirs
              );
            };
          workspaceStubs = ''
            for manifest in $(find driver ffi go ts -name Cargo.toml); do
              dir=''${manifest%/Cargo.toml}
              if [ ! -e "$dir/src/lib.rs" ] && [ ! -e "$dir/src/main.rs" ]; then
                mkdir -p "$dir/src" && touch "$dir/src/lib.rs"
              fi
            done
          '';
          # What a driver links beside rustc's own driver, which takes `-lz`, a library
          # nixpkgs' macOS SDK omits.
          driverLibs = pkgs.lib.optional pkgs.stdenv.hostPlatform.isDarwin pkgs.zlib;
          quest-cli = quest.packages.${system}.default;
          # std checked once per toolchain for the TypeScript driver's target, with the
          # profile translation reads its MIR at, as the sysroot rust2-ts takes instead of
          # checking std with -Zbuild-std in every target directory, and for the web
          # binding's, whose MIR rust2-ffi walks for what the web lacks. Offline, from the
          # crates rust-src vendors.
          rust2-ts-std = pkgs.stdenv.mkDerivation {
            name = "rust2-ts-std";
            dontUnpack = true;
            nativeBuildInputs = [ tsToolchain ];
            buildPhase = ''
              export CARGO_HOME=$TMPDIR/cargo CARGO_UNSTABLE_PROFILE_RUSTFLAGS=true
              mkdir -p sysroot/src && cd sysroot
              printf '[package]\nname = "sysroot"\nversion = "0.0.0"\nedition = "2024"\n' > Cargo.toml
              touch src/lib.rs
              # The crates ts/src/cli.rs's STD names.
              cargo check --offline --target wasm32-unknown-unknown --target wasm32-wasip1 -Zbuild-std=core,alloc,std,panic_abort \
                --config "source.crates-io.replace-with = 'vendored'" \
                --config "source.vendored.directory = '${tsToolchain}/lib/rustlib/src/rust/library/vendor'" \
                --config ${./ts/src/profile.toml}
            '';
            installPhase = ''
              for target in wasm32-unknown-unknown wasm32-wasip1; do
                lib=$out/lib/rustlib/$target/lib
                mkdir -p $lib
                find target/$target -name 'lib*.rmeta' ! -name 'libsysroot-*' -exec cp -t $lib {} +
              done
            '';
          };
          # The driver links its nightly's rustc libraries, and runs cargo from it too.
          rust2-ts =
            (pkgs.makeRustPlatform {
              cargo = tsToolchain;
              rustc = tsToolchain;
            }).buildRustPackage
              {
                pname = "rust2-ts";
                version = "0.0.0";
                # With the driver front end it shares, which it depends on by path.
                src = workspaceSrc [
                  ./ts
                  ./driver
                ];
                postPatch = workspaceStubs;
                buildAndTestSubdir = "ts";
                cargoLock.lockFile = ./Cargo.lock;
                cargoBuildFlags = [
                  "--package"
                  "rust2-ts"
                ];
                RUSTFLAGS = "-C link-args=-Wl,-rpath,${tsToolchain}/lib";
                nativeBuildInputs = [ pkgs.makeWrapper ];
                buildInputs = driverLibs;
                # tsc checks bindings, from the caller's PATH first.
                postInstall = ''
                  wrapProgram $out/bin/rust2-ts --set-default CARGO ${tsToolchain}/bin/cargo \
                    --set-default RUST2_TS_SYSROOT ${rust2-ts-std} \
                    --suffix PATH : ${pkgs.typescript}/bin
                '';
                # The tests need node, tsc, and wasm builds: `just ts test` runs them.
                doCheck = false;
              };
          # The public-visibility audit, on the same nightly, run by cargo as rustc.
          rust2-pub =
            (pkgs.makeRustPlatform {
              cargo = tsToolchain;
              rustc = tsToolchain;
            }).buildRustPackage
              {
                pname = "rust2-pub";
                version = "0.0.0";
                src = workspaceSrc [ ./driver ];
                postPatch = workspaceStubs;
                buildAndTestSubdir = "driver/pub";
                cargoLock.lockFile = ./Cargo.lock;
                cargoBuildFlags = [
                  "--package"
                  "rust2-pub"
                ];
                RUSTFLAGS = "-C link-args=-Wl,-rpath,${tsToolchain}/lib";
                nativeBuildInputs = [ pkgs.makeWrapper ];
                buildInputs = driverLibs;
                # It checks with its own nightly's cargo and rustc, which build scripts run
                # as `$RUSTC`, unless the caller names others.
                postInstall = ''
                  wrapProgram $out/bin/rust2-pub \
                    --set-default CARGO ${tsToolchain}/bin/cargo \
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
                src = pkgs.lib.fileset.toSource {
                  root = ./release;
                  fileset = pkgs.lib.fileset.unions [
                    ./release/Cargo.toml
                    ./release/Cargo.lock
                    ./release/src
                  ];
                };
                cargoLock.lockFile = ./release/Cargo.lock;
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
                src = workspaceSrc [
                  ./ffi
                  ./driver
                  ./LICENSE-MIT
                  ./LICENSE-APACHE
                ];
                postPatch = workspaceStubs;
                buildAndTestSubdir = "ffi";
                cargoLock.lockFile = ./Cargo.lock;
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
                  wrapProgram $out/bin/rust2-ffi --set-default RUST2_TS_SYSROOT ${rust2-ts-std}
                '';
                # The tests build every language's binding: `just ffi test` runs them.
                doCheck = false;
              };
          # The benchmark runner and the Valgrind it counts under.
          swole-pkgs = swole.packages.${system};
          # rust2-ffi's generated async Kotlin needs coroutines on the
          # classpath; nixpkgs has no jar.
          kotlinx-coroutines = pkgs.fetchurl {
            url = "https://repo1.maven.org/maven2/org/jetbrains/kotlinx/kotlinx-coroutines-core-jvm/1.10.2/kotlinx-coroutines-core-jvm-1.10.2.jar";
            hash = "sha256-XKF1s43zMf1kFVs1zYyuElH6nuNpcJs21C4KKIzM4/0=";
          };
          # XZ for Java, which decompresses the libraries a release's desktop jar bundles, at
          # the release's own pin (ffi/release/package.py's XZ_JAVA).
          xz-java = pkgs.fetchurl {
            url = "https://repo1.maven.org/maven2/org/tukaani/xz/1.12/xz-1.12.jar";
            hash = "sha256-PhWKh71z2K+0tugjnAE7fQScSFY/RYYM6ZzS5EjPSms=";
          };
          # .NET Standard 2.1's reference assemblies, the API Unity's scripts compile
          # against, which rust2-ffi's generated C# also builds for; the SDK has none.
          netstandard-ref = pkgs.fetchzip {
            url = "https://www.nuget.org/api/v2/package/NETStandard.Library.Ref/2.1.0";
            extension = "zip";
            stripRoot = false;
            hash = "sha256-YD1IlzeVfK3aHwO9IyiCGnlh/yNIgfoEeezPBLOWV6M=";
          };
          shell =
            {
              tools ? [ ],
              drivers ? false,
            }:
            pkgs.mkShell (
              pkgs.lib.mergeAttrsList (map (group: group.env or { }) tools)
              // pkgs.lib.optionalAttrs drivers {
                RUST2_TS_TOOLCHAIN = tsToolchain;
                RUST2_TS_SYSROOT = rust2-ts-std;
              }
              // {
                packages = pkgs.lib.unique (
                  (with pkgs; [
                    toolchain
                    just
                    git
                    jq
                    cargo-nextest
                    cargo-shear
                    cargo-sort
                  ])
                  ++ pkgs.lib.concatMap (group: group.packages or [ ]) tools
                );
                nativeBuildInputs = pkgs.lib.optionals drivers driverLibs;
                # The pinned toolchain goes on PATH ahead of everything the host had, which
                # shadows the Cargo shim `mbx setup` installs. Put it back in front, as moq's dev
                # shell does, so cargo builds through mbx's cache wherever the host set one up,
                # the land gate included. The nightly projects' justfiles keep it ahead of their
                # toolchain through RUST2_CARGO_SHIM. `setup --status` names the shim on its first
                # line even when it is missing, and its exit code also fails over unrelated setup,
                # so only the shim existing decides.
                shellHook = (
                  ''
                    # An outer shell's shim must not outlive a host without one: the justfiles
                    # would still put its directory ahead of the toolchain.
                    unset RUST2_CARGO_SHIM
                    shim=$(mbx setup --status 2>/dev/null | sed -n '1s/.*: //p' || true)
                    if [ -x "$shim" ]; then
                      export RUST2_CARGO_SHIM=''${shim%/*}
                      export PATH="$RUST2_CARGO_SHIM:$PATH"
                    fi
                    unset shim
                    # A clone-local core.hooksPath of .githooks runs the checked-out branch's hooks
                    # and overrides the hooks a global config sets for the org's clones. Clear only
                    # that value, leaving any other a clone chose.
                    if [ "$(git config --local core.hooksPath 2>/dev/null || true)" = .githooks ]; then
                      git config --local --unset core.hooksPath
                    fi
                  ''
                  + pkgs.lib.optionalString drivers ''
                    # Each driver's recipes write scratch into a plain target/ beside them, which no
                    # cargo build owns since the nightly workspace's is the root's. A link there is
                    # mbx's, from a build of that directory as a workspace of its own, which mbx
                    # evicts as abandoned: drop it, so the scratch lands in the checkout.
                    root=$(git rev-parse --show-toplevel 2>/dev/null || true)
                    for dir in driver ffi go ts; do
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
              };
            };
            python = {
              packages = with pkgs; [
                python3
                mypy
                pyright
              ];
              # By path, so the ABI test interpreters leave the default python3 on PATH.
              env = {
                PYTHON_314T = "${pkgs.python314FreeThreading}/bin/python3.14t";
                PYTHON_315T = "${pkgs.python315FreeThreading}/bin/python3.15t";
                PYTHON_315 = "${pkgs.python315}/bin/python3.15";
              };
            };
            # The swift wrapper doesn't copy swiftc's broken flag.
            swift.packages = pkgs.lib.optional (!pkgs.swift.swiftc.meta.broken) pkgs.swift;
            go.packages = [ pkgs.go ];
            dart.packages = [ pkgs.dart ];
            csharp = {
              packages = with pkgs; [
                dotnet-sdk_10
                python3
              ];
              env = {
                NETSTANDARD_REF = "${netstandard-ref}/ref/netstandard2.1";
                DOTNET_CLI_TELEMETRY_OPTOUT = "1";
                DOTNET_NOLOGO = "1";
              };
            };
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
        in
        {
          packages = {
            quest = quest-cli;
            ts = rust2-ts;
            pub = rust2-pub;
            ffi = rust2-ffi;
            release = rust2-release;
            # Built only when a recipe running on it asks: it compiles from source.
            inherit hermes;
          };
          # `just bench` enters this shell; the nightly toolchain stays off PATH
          # so stable remains the default. It holds only what the benchmark runs:
          # a PR runs bench.yml only when this shell changes derivation.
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
              ]
              # The alternative linkers the stable variants measure are ELF-only.
              ++ lib.optionals stdenv.hostPlatform.isLinux [
                mold
                wild
              ];
            RUST2_BENCH_NIGHTLY = "${nightly}/bin";
          };
          devShells.default = driverShell (
            [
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
            ]
            ++ [ releaseTools ]
            ++ tsTools
            ++ builtins.attrValues ffiTools
          );
          devShells.kla = shell { };
          devShells.release = shell { tools = [ releaseTools ]; };
          devShells.driver = driverShell [ ];
          devShells.ts = driverShell tsTools;
          devShells.ffi = driverShell (builtins.attrValues ffiTools);
          devShells.ffi-c = self.devShells.${system}.driver;
          devShells.ffi-cpp = driverShell [ ffiTools.cpp ];
          devShells.ffi-csharp = driverShell [ ffiTools.csharp ];
          devShells.ffi-dart = driverShell [ ffiTools.dart ];
          devShells.ffi-go = driverShell [ ffiTools.go ];
          devShells.ffi-kotlin = driverShell [ ffiTools.kotlin ];
          devShells.ffi-node = driverShell [ denoTools ];
          devShells.ffi-python = driverShell [ ffiTools.python ];
          devShells.ffi-react-native = driverShell [ jsTools ];
          devShells.ffi-swift = driverShell [ ffiTools.swift ];
          devShells.ffi-web = driverShell [ ffiTools.web ];
          # `just ts bench` adds Chrome and Firefox as engines, and `just ffi browsers` runs the
          # web binding's test in them, and in WebKit on Linux, which stands in for Safari. Apart for
          # their size. Binaryen's wasm2js lowers the bench's wasm32 build to JavaScript for its
          # wasm2js route.
          devShells.bench = self.devShells.${system}.default.overrideAttrs (
            old:
            {
              nativeBuildInputs =
                old.nativeBuildInputs
                ++ [
                  pkgs.chromium
                  pkgs.firefox
                  pkgs.binaryen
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
          # Lean 4 for rust2-lean's kio comparison (`just driver lean-kio`), apart for its size.
          devShells.lean = self.devShells.${system}.default.overrideAttrs (old: {
            nativeBuildInputs = old.nativeBuildInputs ++ [ pkgs.lean4 ];
          });
          # Clang beside the default shell's GCC, which the nightly builds the exporter's C++ with.
          devShells.clang = self.devShells.${system}.default.overrideAttrs (old: {
            nativeBuildInputs = old.nativeBuildInputs ++ [ pkgs.clang ];
          });
          # `just ffi sanitize` builds the glue with the nightly's sanitizers, linked by clang,
          # runs it under the nightly's Miri and Valgrind, and runs the Python on a debug build of
          # the newest CPython and on a free-threaded one under ThreadSanitizer, which nothing
          # caches. llvm-symbolizer names a report's frames.
          devShells.sanitize = self.devShells.${system}.clang.overrideAttrs (old: {
            nativeBuildInputs = old.nativeBuildInputs ++ [
              pkgs.llvm
              pkgs.valgrind
            ];
            RUST2_PYTHON_DEBUG = "${pkgs.python315.override { enableDebug = true; }}/bin/python3";
            # Built by clang, whose ThreadSanitizer runtime the interpreter links and exports for
            # the extension it loads; its own reports during the build fail nothing.
            RUST2_PYTHON_TSAN = "${
              (pkgs.python315FreeThreading.override { stdenv = pkgs.clangStdenv; }).overrideAttrs (old: {
                configureFlags = old.configureFlags ++ [ "--with-thread-sanitizer" ];
                TSAN_OPTIONS = "exitcode=0:report_bugs=0";
              })
            }/bin/python3.15t";
            RUST2_TS_TOOLCHAIN = tsToolchain.override {
              extensions = (builtins.fromTOML (builtins.readFile ./rust-toolchain.toml)).toolchain.components ++ [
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
            RUST2_TS_TOOLCHAIN = tsToolchain.override {
              targets = (builtins.fromTOML (builtins.readFile ./rust-toolchain.toml)).toolchain.targets ++ [
                "aarch64-linux-android"
                "armv7-linux-androideabi"
                "i686-linux-android"
                "x86_64-linux-android"
              ];
            };
          });
          formatter = pkgs.nixfmt;
          checks.quest-tree = pkgs.runCommand "quest-tree" { nativeBuildInputs = [ quest-cli ]; } ''
            quest --root ${self} check
            touch "$out"
          '';
        }
      );
}
