# [S] Retire unsupported Intel macOS Nix outputs

## Goal

The flake advertises only supported build hosts while Intel macOS targets, release artifacts and the Go consumer remain covered.

## Plan

Decided 2026-12-18 (maintainer, [PR #1978](https://github.com/kixel-ai/rust2/pull/1978#issuecomment-7833766733)): Retire Intel macOS Nix host/dev-shell outputs and metadata because nixpkgs dropped the host. Keeping a second pin would add ongoing maintenance. Consumers selecting those outputs must migrate. Keep Intel target artifacts and release consumers.

Reproduce the nixpkgs refusal with `nix eval --raw .#devShells.x86_64-darwin.bench.drvPath`. Remove `x86_64-darwin` from the system list in `flake.nix`, the unused mise host download in `nix/packages.nix`, and any corresponding host claims. [The SwoleSim change](https://github.com/kixel-ai/rust2/pull/1872) leaves this separate.

Confirm the removed system is absent across generated flake outputs and evaluate the remaining shells and packages, including the Apple Silicon bench shell. Preserve `x86_64-apple-darwin` targets, the Intel rustup job and Intel Go consumer in `.github/workflows/bindings.yml`. Document the migration to supported Nix hosts or the existing non-Nix Intel toolchain and mark the implementation PR breaking.

## Hosts

- nix - evaluate all host outputs

## Closes

- [#1873](https://github.com/kixel-ai/rust2/issues/1873)
