{
  pkgs,
  system,
  swole,
  tools,
  rust2-ts-std,
}:
let
  inherit (tools)
    toolchain
    webkit-headless
    bundlers
    nightly
    tsToolchain
    driverLibs
    basePackages
    denoTools
    tsTools
    ffiTools
    releaseTools
    defaultTools
    ;
  # The benchmark runner and the Valgrind it counts under.
  swole-pkgs = swole.packages.${system};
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
  driverShell =
    tools:
    shell {
      inherit tools;
      drivers = true;
    };

in
rec {
  # `just bench` enters this shell; the nightly toolchain stays off PATH
  # so stable remains the default. It holds only what the benchmark runs.
  build-bench = pkgs.mkShell {
    packages =
      with pkgs;
      [
        toolchain
        just
        git
        hyperfine
        cargo-nextest
        measureme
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
  # Standalone Vango and compiler experiments parse their own JSON traces.
  build-experiments = build-bench.overrideAttrs (old: {
    RUST2_BENCH_EXPERIMENTS = "1";
    nativeBuildInputs =
      old.nativeBuildInputs
      ++ (with pkgs; [
        jq
        taplo
        b3sum
        python3
      ]);
  });
  default = driverShell defaultTools;
  release = shell { tools = [ releaseTools ]; };
  driver = driverShell [ ];
  ts = driverShell tsTools;
  ffi = driverShell (builtins.attrValues ffiTools);
  ffi-c = driver;
  ffi-cpp = driverShell [ ffiTools.cpp ];
  ffi-go = driverShell [ ffiTools.go ];
  ffi-kotlin = driverShell [ ffiTools.kotlin ];
  ffi-node = driverShell [ denoTools ];
  ffi-python = driverShell [ ffiTools.python ];
  ffi-swift = driverShell [ ffiTools.swift ];
  ffi-web = driverShell [ ffiTools.web ];
  # Linux supplies the browsers for the full TS and FFI runs, including WebKit for
  # `just ffi browsers`. Smoke runs need only Binaryen's wasm2js and the default tools.
  # bench/ffi/simd128.sh compresses modules with brotli.
  bench = default.overrideAttrs (
    old:
    {
      nativeBuildInputs =
        old.nativeBuildInputs
        ++ [
          pkgs.binaryen
          pkgs.brotli
        ]
        ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
          pkgs.chromium
          (pkgs.runCommandCC "opus-compare" { } ''
            mkdir -p $out/bin
            $CC -O2 ${pkgs.libopus.src}/src/opus_compare.c -lm -o $out/bin/opus_compare
          '')
          pkgs.firefox
          webkit-headless
          bundlers
          pkgs.ffmpeg
          (pkgs.python3.withPackages (p: [
            p.aiohttp
            p.aioquic
            p.psutil
          ]))
        ]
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
  clang = default.overrideAttrs (old: {
    nativeBuildInputs = old.nativeBuildInputs ++ [ pkgs.clang ];
  });
  # `just ffi sanitize` builds the glue with the nightly's sanitizers, linked by clang,
  # runs it under the nightly's Miri and Valgrind, and runs the Python on a debug build of
  # the newest CPython, which nothing caches. llvm-symbolizer names a report's frames.
  sanitize = clang.overrideAttrs (old: {
    nativeBuildInputs = old.nativeBuildInputs ++ [
      pkgs.llvm
      pkgs.valgrind
    ];
    RUST2_PYTHON_DEBUG = "${pkgs.python315.override { enableDebug = true; }}/bin/python3";
    # The sanitizers' and Valgrind's reports name their frames' lines from the debuginfo.
    CARGO_PROFILE_DEV_DEBUG = "true";
    RUST2_TOOLCHAIN = tsToolchain.override {
      extensions =
        (builtins.fromTOML (builtins.readFile ../nightly/rust-toolchain.toml)).toolchain.components
        ++ [
          "miri"
        ];
    };
  });
  # `just ffi android` builds the Kotlin's library for an Android device, with the NDK
  # cargo-ndk finds through ANDROID_NDK_HOME, and `just ffi moq-api` stages moq's API on
  # each Android ABI moq ships, and the x86 emulator runs the 32-bit test: the SDK and
  # NDK are the caller's, as moq's Android build takes the GitHub runner image's.
  android = default.overrideAttrs (old: {
    nativeBuildInputs = old.nativeBuildInputs ++ [ pkgs.cargo-ndk ];
    RUST2_TOOLCHAIN = tsToolchain.override {
      targets =
        (builtins.fromTOML (builtins.readFile ../nightly/rust-toolchain.toml)).toolchain.targets
        ++ [
          "aarch64-linux-android"
          "armv7-linux-androideabi"
          "x86_64-linux-android"
        ];
    };
  });
}
