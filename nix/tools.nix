{
  pkgs,
  system,
  quest,
  nixpkgs,
}:
let
  toolchain = pkgs.rust-bin.fromRustupToolchainFile ../rust-toolchain.toml;
  # Playwright's WPE build of WebKit, headless over Mesa's software EGL, so a host
  # with no GPU or display runs it: `webkit-headless <url>`. Its tip-of-tree engine
  # stands in for Safari, which has no Linux build.
  webkit-headless =
    let
      browsers = pkgs.playwright-driver.browsers;
      webkit = pkgs.lib.findFirst (
        name: pkgs.lib.hasPrefix "webkit-" name
      ) (throw "playwright-driver ships no WebKit") (builtins.attrNames browsers.passthru.entries);
      # WebKit finds no VP8 decoder without a Matroska demuxer, and each encoder needs the core
      # elements' capsfilter.
      gstPlugins = pkgs.linkFarm "rust2-webkit-gstreamer" (
        pkgs.lib.concatLists (
          pkgs.lib.mapAttrsToList
            (
              package: plugins:
              map (plugin: rec {
                name = "lib/gstreamer-1.0/libgst${plugin}.so";
                path = "${pkgs.lib.getLib pkgs.gst_all_1.${package}}/${name}";
              }) plugins
            )
            {
              gstreamer = [ "coreelements" ];
              gst-plugins-base = [
                "app"
                "audioconvert"
                "audioresample"
                "opus"
                "videoconvertscale"
              ];
              gst-plugins-good = [
                "matroska"
                "vpx"
              ];
            }
        )
      );
    in
    pkgs.writeShellScriptBin "webkit-headless" ''
      export LIBGL_ALWAYS_SOFTWARE=1
      export __EGL_VENDOR_LIBRARY_DIRS=${pkgs.mesa}/share/glvnd/egl_vendor.d
      export GST_PLUGIN_SYSTEM_PATH_1_0=${gstPlugins}/lib/gstreamer-1.0
      export GST_REGISTRY_1_0=''${XDG_CACHE_HOME:-''${TMPDIR:-/tmp}}/rust2-webkit-gstreamer.bin
      exec ${browsers.passthru.entries.${webkit}}/minibrowser-wpe/MiniBrowser --headless "$@"
    '';
  # Vite and webpack, as ffi/tests/bundlers locks them, which `family_bundles` builds a crate
  # family's web packages with: `vite` and `webpack` on PATH.
  bundlers =
    let
      modules = pkgs.importNpmLock.buildNodeModules {
        npmRoot = ../ffi/tests/bundlers;
        inherit (pkgs) nodejs;
      };
    in
    pkgs.runCommand "rust2-bundlers" { } ''
      mkdir -p $out/bin
      for tool in vite webpack; do
        ln -s ${modules}/node_modules/.bin/$tool $out/bin/$tool
      done
    '';
  # The benchmark's nightly levers (--jobs-frontend, cranelift, self-profile).
  # Bumping the date is a benchmark corpus change: numbers before and
  # after it do not compare.
  nightly = pkgs.rust-bin.nightly."2026-10-22".minimal.override {
    extensions = [ "rustc-codegen-cranelift-preview" ];
  };
  # The nightly workspace's toolchain, kept off PATH so the stable workspace keeps the
  # stable one. The drivers' justfiles and xtask's toolchain builder put it first for their recipes.
  tsToolchain = pkgs.rust-bin.fromRustupToolchainFile ../nightly/rust-toolchain.toml;
  # What a driver links beside rustc's own driver, which takes `-lz`, a library
  # nixpkgs' macOS SDK omits.
  driverLibs = pkgs.lib.optional pkgs.stdenv.hostPlatform.isDarwin pkgs.zlib;
  quest-cli = quest.packages.${system}.default;
  # The Android SDK the Kotlin binding's classes compile against, which
  # ffi/release/package.py's ANDROID_COMPILE_SDK names: a bump there misses
  # android-jar's hash until it follows.
  androidCompileSdk =
    let
      lines = pkgs.lib.splitString "\n" (builtins.readFile ../ffi/release/package.py);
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
  # What every shell but the benchmark's carries.
  basePackages =
    with pkgs;
    [
      toolchain
      just
      git
      jq
      cargo-nextest
    ]
    ++ lib.optional stdenv.hostPlatform.isLinux python3; # os.unshare for vango tests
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
    cpp.env = {
      RUST2_CLANG = "${pkgs.llvmPackages_23.clang}/bin/clang++";
    }
    # The oldest GCC the C++ header supports, Ubuntu 24.04's.
    // pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
      RUST2_GCC13 = "${pkgs.gcc13}/bin/g++";
    };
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
  # The default shell's, which `just ci` runs in.
  defaultTools = [
    {
      packages = with pkgs; [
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
  # xtask mise holds mise.windows.toml's pins to. Evaluation fails when the default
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
        # Pin Windows to the queue's Kotlin JRE. Darwin ships a different update.
        jdk = nixpkgs.legacyPackages.x86_64-linux.jre;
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
  inherit
    toolchain
    webkit-headless
    bundlers
    nightly
    tsToolchain
    driverLibs
    quest-cli
    basePackages
    denoTools
    tsTools
    ffiTools
    releaseTools
    defaultTools
    toolVersions
    ;
}
