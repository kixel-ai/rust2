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
          tools = import ./nix/tools.nix {
            inherit
              pkgs
              system
              quest
              nixpkgs
              ;
          };
          builds = import ./nix/packages.nix { inherit pkgs system tools; };
        in
        {
          inherit (builds) packages;
          devShells = import ./nix/shells.nix {
            inherit
              pkgs
              system
              swole
              tools
              ;
            inherit (builds) rust2-ts-std;
          };
          legacyPackages = { inherit (tools) toolVersions; };
          formatter = pkgs.nixfmt;
        }
      );
}
