{
  pkgs,
  system,
  tools,
}:
let
  inherit (tools)
    toolchain
    tsToolchain
    driverLibs
    quest-cli
    ;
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
      root = ../.;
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
              ../ffi/fixtures
              ../nightly/ts/fixtures
              ../nightly/driver/pure/tests/fixture
            ]
          );
    };
  # Cargo loads every member manifest and the stable launch library across workspaces.
  stableSrc =
    dirs:
    workspaceSrc {
      root = ../.;
      members = [
        ../cancel
        ../ffi
        ../release
        ../step
        ../vango
        ../web
        ../nightly/driver/launch
      ];
      inherit dirs;
    };
  # The nightly workspace also resolves stable path dependencies.
  nightlySrc =
    dirs:
    workspaceSrc {
      root = ../nightly;
      members = [
        ../nightly
        ../ffi/ir
        ../step
        ../web
      ];
      dirs = dirs ++ [ ../Cargo.toml ];
    };
  workspaceStubs = ''
    for manifest in $(find . -name Cargo.toml); do
      dir=''${manifest%/Cargo.toml}
      if [ ! -e "$dir/src/lib.rs" ] && [ ! -e "$dir/src/main.rs" ] && [ ! -e "$dir/lib.rs" ]; then
        mkdir -p "$dir/src" && touch "$dir/src/lib.rs"
      fi
    done
  '';
  # The host target serves rust2-pure.
  host = pkgs.stdenv.hostPlatform.rust.rustcTarget;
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
      cargo check --offline --target ${host} -Zbuild-std=core,alloc,std,panic_abort \
        --config "source.crates-io.replace-with = 'vendored'" \
        --config "source.vendored.directory = '${tsToolchain}/lib/rustlib/src/rust/library/vendor'" \
        --config ${../nightly/driver/launch/src/pure.toml}
      cargo check --offline --target wasm32-unknown-unknown --target wasm32-wasip1 -Zbuild-std=core,alloc,std,panic_abort \
        --config "source.crates-io.replace-with = 'vendored'" \
        --config "source.vendored.directory = '${tsToolchain}/lib/rustlib/src/rust/library/vendor'" \
        --config ${../nightly/driver/launch/src/profile.toml}
    '';
    installPhase = ''
      for target in ${host} wasm32-unknown-unknown wasm32-wasip1; do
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
          ../nightly/ts
          ../nightly/driver
        ];
        postPatch = workspaceStubs;
        cargoRoot = "nightly";
        buildAndTestSubdir = "nightly/ts";
        cargoLock.lockFile = ../nightly/Cargo.lock;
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
        src = nightlySrc ([ ../nightly/driver ] ++ extra);
        postPatch = workspaceStubs;
        cargoRoot = "nightly";
        buildAndTestSubdir = "nightly/driver/${name}";
        cargoLock.lockFile = ../nightly/Cargo.lock;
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
            ${
              pkgs.lib.optionalString (
                name == "pure"
              ) "--set-default RUST2_SYSROOT ${rust2-ts-std} --set-default RUST2_TOOLCHAIN ${tsToolchain}"
            } \
            ${pkgs.lib.optionalString (name == "vm") "--set RUST2_TOOLCHAIN ${tsToolchain}"} \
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
        src = stableSrc [ ../release/src ];
        postPatch = workspaceStubs;
        buildAndTestSubdir = "release";
        cargoLock.lockFile = ../Cargo.lock;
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
  rust2-extract =
    (pkgs.makeRustPlatform {
      cargo = tsToolchain;
      rustc = tsToolchain;
    }).buildRustPackage
      {
        pname = "rust2-extract";
        version = "0.0.0";
        src = nightlySrc [
          ../nightly/driver
          ../nightly/extract
          ../ffi/ir
        ];
        postPatch = workspaceStubs;
        cargoRoot = "nightly";
        buildAndTestSubdir = "nightly/extract";
        cargoLock.lockFile = ../nightly/Cargo.lock;
        cargoBuildFlags = [
          "--bin"
          "rust2-extract"
        ];
        buildInputs = driverLibs;
        doCheck = false;
      };
  vm = driverPackage "vm" "rust2-vm" [ ];
  vango =
    (pkgs.makeRustPlatform {
      cargo = toolchain;
      rustc = toolchain;
    }).buildRustPackage
      {
        pname = "vango";
        version = "0.1.0";
        src = stableSrc [ ../vango ];
        postPatch = workspaceStubs;
        buildAndTestSubdir = "vango/crates/vango";
        cargoLock.lockFile = ../Cargo.lock;
        cargoBuildFlags = [
          "--package"
          "vango"
        ];
        nativeBuildInputs = [ pkgs.pkg-config ];
        buildInputs = [
          pkgs.aws-lc
          pkgs.sqlite
          pkgs.zstd
        ];
        # std's panic locations name the toolchain's rust-src, which would keep the whole
        # toolchain in the closure.
        RUSTFLAGS = "--remap-path-prefix=${toolchain}=/rust";
        disallowedRequisites = [ toolchain ];
        doCheck = false;
      };
  rust2-ffi =
    (pkgs.makeRustPlatform {
      cargo = toolchain;
      rustc = toolchain;
    }).buildRustPackage
      {
        pname = "rust2-ffi";
        version = "0.0.0";
        src = stableSrc [
          ../ffi
          ../nightly/driver/launch
          ../LICENSE-MIT
          ../LICENSE-APACHE
        ];
        postPatch = workspaceStubs;
        buildAndTestSubdir = "ffi/cli";
        cargoLock.lockFile = ../Cargo.lock;
        cargoBuildFlags = [
          "--bin"
          "rust2-ffi"
        ];
        nativeBuildInputs = [ pkgs.makeWrapper ];
        postInstall = ''
          ln -s ${rust2-extract}/bin/rust2-extract $out/bin/rust2-extract
          wrapProgram $out/bin/rust2-ffi --set-default RUST2_TOOLCHAIN ${tsToolchain} \
            --set-default RUST2_SYSROOT ${rust2-ts-std}
        '';
        doCheck = false;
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

in
{
  inherit rust2-ts-std;
  packages = {
    quest = quest-cli;
    ts = rust2-ts;
    lite = driverPackage "lite" "rust2-lite" [ ];
    pure = driverPackage "pure" "rust2-pure" [ ];
    ffi = rust2-ffi;
    inherit vm vango;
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
}
