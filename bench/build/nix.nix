# moq's Nix release packages, as its flake builds them, and what cargo-mbx
# needs to build the same thing. Evaluated with --impure, since the checkout is
# a path the run edits.
{
  # moq's checkout, as an absolute path string: a path literal would copy it to
  # the store first. Its nix/crates.nix reads rs/Cargo.nix beside the crates.
  src,
}:
let
  system = builtins.currentSystem;
  # moq's own nixpkgs and rust-overlay, from its lockfile, following `follows`.
  lock = builtins.fromJSON (builtins.readFile "${src}/flake.lock");
  resolve =
    ref:
    if builtins.isList ref then
      builtins.foldl' (node: input: resolve lock.nodes.${node}.inputs.${input}) "root" ref
    else
      ref;
  locked = name: lock.nodes.${resolve lock.nodes.root.inputs.${name}}.locked;
  pkgs = import (builtins.fetchTree (locked "nixpkgs")) {
    inherit system;
    overlays = [
      (import (builtins.fetchTree (locked "rust-overlay")))
      (import "${src}/nix/overlay.nix")
    ];
  };

  # The toolchain nix/overlay.nix builds with, which rust-toolchain.toml pins.
  channel = (pkgs.lib.importTOML "${src}/rust-toolchain.toml").toolchain.channel;
in
{
  # moq's per-crate builds (nix/crates.nix), keyed by cargo package.
  crate2nix = {
    inherit (pkgs) moq-relay moq-cli;
  };
  toolchain = pkgs.rust-bin.stable.${channel}.minimal;
  # What nix/overlay.nix passes each package, for cargo to build the same.
  packages = {
    moq-relay = [ "jemalloc" ];
    moq-cli = [ "jemalloc" ];
  };
  rustflags = [
    "-C"
    "force-frame-pointers=yes"
  ];
  # The crate2nix `just rs cargo-nix` regenerates rs/Cargo.nix with: its nixpkgs'.
  generator = pkgs.crate2nix;
  # mbx at the release the hosts' shared caches run (dotfiles' nix/mbx.nix),
  # from its musl tarball, so no run compiles it. Bumping it is a corpus change.
  mbx =
    let
      version = "2.0.1";
      asset =
        {
          x86_64-linux = {
            target = "x86_64-unknown-linux-musl";
            sha256 = "e05794a84b9c8d7a246733ff3af49e51217a6b2f7ef50eb5685620d416e65047";
          };
          aarch64-linux = {
            target = "aarch64-unknown-linux-musl";
            sha256 = "37cfb4310d8b9d7cd72e013c8ac6489e2983818f30e9b35ac8158723d833b2b7";
          };
        }
        .${system} or (throw "bench-nix has no mbx release pinned for ${system}");
    in
    pkgs.runCommand "mbx-${version}"
      {
        src = pkgs.fetchurl {
          url = "https://github.com/jdx/mr-boxington/releases/download/v${version}/mbx-${asset.target}.tar.gz";
          inherit (asset) sha256;
        };
      }
      ''
        mkdir -p $out/bin
        tar -xzf $src -C $out/bin mbx
      '';
}
