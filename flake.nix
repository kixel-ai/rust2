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
              # Without the fixtures, workspaces of their own that no package builds.
              fileset =
                pkgs.lib.fileset.difference
                  (pkgs.lib.fileset.unions (
                    [
                      ./Cargo.toml
                      ./Cargo.lock
                    ]
                    ++ map (pkgs.lib.fileset.fileFilter (file: file.name == "Cargo.toml")) [
                      ./driver
                      ./ffi
                      ./ts
                    ]
                    ++ dirs
                  ))
                  (
                    pkgs.lib.fileset.unions [
                      ./ffi/fixtures
                      ./ts/fixtures
                    ]
                  );
            };
          workspaceStubs = ''
            for manifest in $(find driver ffi ts -name Cargo.toml); do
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
          # rust-lite's compile-CPU linter, on the same nightly, run by cargo as rustc.
          rust2-lite =
            (pkgs.makeRustPlatform {
              cargo = tsToolchain;
              rustc = tsToolchain;
            }).buildRustPackage
              {
                pname = "rust2-lite";
                version = "0.0.0";
                src = workspaceSrc [ ./driver ];
                postPatch = workspaceStubs;
                buildAndTestSubdir = "driver/lite";
                cargoLock.lockFile = ./Cargo.lock;
                cargoBuildFlags = [
                  "--package"
                  "rust2-lite"
                ];
                RUSTFLAGS = "-C link-args=-Wl,-rpath,${tsToolchain}/lib";
                nativeBuildInputs = [ pkgs.makeWrapper ];
                buildInputs = driverLibs;
                # It checks with the caller's cargo, so a Cargo shim its dev shell puts first,
                # such as mbx's, caches the dependencies, or else with its own nightly's; build
                # scripts run its nightly's rustc as `$RUSTC`, unless the caller names another.
                postInstall = ''
                  wrapProgram $out/bin/rust2-lite \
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
          # The fetched inputs' versions, which toolVersions reports.
          fetched = {
            kotlinx-coroutines = "1.10.2";
            xz-java = "1.12";
            netstandard-ref = "2.1.0";
            babel-parser = "8.1.3";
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
          # .NET Standard 2.1's reference assemblies, the API Unity's scripts compile
          # against, which rust2-ffi's generated C# also builds for; the SDK has none.
          netstandard-ref = pkgs.fetchzip {
            url = "https://www.nuget.org/api/v2/package/NETStandard.Library.Ref/${fetched.netstandard-ref}";
            extension = "zip";
            stripRoot = false;
            hash = "sha256-YD1IlzeVfK3aHwO9IyiCGnlh/yNIgfoEeezPBLOWV6M=";
          };
          # The TypeScript parser ffi/release/web_abi.mjs reads an old web std package's
          # declarations with. It imports nothing, so Deno loads it by path, offline, rather
          # than resolving npm's registry on every run.
          babel-parser = pkgs.fetchzip {
            url = "https://registry.npmjs.org/@babel/parser/-/parser-${fetched.babel-parser}.tgz";
            hash = "sha256-7SaCIk9DdN/ZqfZu7x47ms+WtMqpssH2e4kmgKPf2nU=";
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
                  basePackages ++ pkgs.lib.concatMap (group: group.packages or [ ]) tools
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
                  ''
                  + pkgs.lib.optionalString drivers ''
                    # Each driver's recipes write scratch into a plain target/ beside them, which no
                    # cargo build owns since the nightly workspace's is the root's. A link there is
                    # mbx's, from a build of that directory as a workspace of its own, which mbx
                    # evicts as abandoned: drop it, so the scratch lands in the checkout.
                    root=$(git rev-parse --show-toplevel 2>/dev/null || true)
                    for dir in driver ffi ts; do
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
            web = {
              packages = denoTools.packages ++ [ pkgs.python3 ];
              env.BABEL_PARSER = "${babel-parser}/lib/index.js";
            };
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
          # Each tool the default and Lean shells give `just ci`, with its version, which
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
                  dart
                  lean4
                  ;
                wasm-bindgen-cli = pkgs.wasm-bindgen-cli_0_2_129;
                dotnet-sdk = pkgs.dotnet-sdk_10;
                # Kotlin's, which puts its java on PATH.
                jdk = pkgs.jre;
                clang = pkgs.llvmPackages_23.clang;
                python314t = pkgs.python314FreeThreading;
                python315t = pkgs.python315FreeThreading;
                python315 = pkgs.python315;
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
            pub = rust2-pub;
            lite = rust2-lite;
            ffi = rust2-ffi;
            release = rust2-release;
            # Built only when a recipe running on it asks: it compiles from source.
            inherit hermes mise;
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
              ]
              # The alternative linkers the stable variants measure are ELF-only.
              ++ lib.optionals stdenv.hostPlatform.isLinux [
                mold
                wild
              ];
            RUST2_BENCH_NIGHTLY = "${nightly}/bin";
          };
          devShells.default = driverShell defaultTools;
          # `nix eval --json .#toolVersions`, which sh/check-mise.py reads.
          legacyPackages = { inherit toolVersions; };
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
          # `just ffi react-native-ios` builds the api fixture's library for the iOS simulator of
          # the host's architecture and installs its app's pods with CocoaPods. Xcode and the
          # simulator runtime are the host's, as nixpkgs ships neither.
          devShells.ios = self.devShells.${system}.default.overrideAttrs (old: {
            nativeBuildInputs = old.nativeBuildInputs ++ [ pkgs.cocoapods ];
            # CocoaPods refuses a locale that isn't UTF-8.
            LANG = "en_US.UTF-8";
            # xcodebuild takes the environment as build settings, so the stdenv's compiler, tools,
            # and macOS SDK would replace Xcode's own for the app: drop them, and put Xcode's xcrun
            # back ahead of xcbuild's stand-in. Cargo still finds the stdenv's cc on PATH for the
            # host, and links the simulator's targets with Xcode's clang.
            shellHook = old.shellHook + ''
              unset CC CXX LD AR AS NM RANLIB STRIP OBJCOPY OBJDUMP SIZE STRINGS
              unset SDKROOT DEVELOPER_DIR
              PATH=$(printf %s "$PATH" | tr : '\n' | grep -v -- '-xcbuild-' | paste -sd: -)
              export CARGO_TARGET_AARCH64_APPLE_IOS_SIM_LINKER=/usr/bin/clang
              export CARGO_TARGET_X86_64_APPLE_IOS_LINKER=/usr/bin/clang
              export CC_aarch64_apple_ios_sim=/usr/bin/clang CC_x86_64_apple_ios=/usr/bin/clang
            '';
            RUST2_TS_TOOLCHAIN = tsToolchain.override {
              targets = (builtins.fromTOML (builtins.readFile ./rust-toolchain.toml)).toolchain.targets ++ [
                "aarch64-apple-ios-sim"
                "x86_64-apple-ios"
              ];
            };
          });
          formatter = pkgs.nixfmt;
        }
      );
}
