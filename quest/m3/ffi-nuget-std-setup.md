# [S] C# Rust2.Std package

## Goal

NuGet `Rust2.Std` holds `ffi/runtime/std.cs`'s shared types, and each family's binding references it.

## Plan

- The runtime, the generator's use of it, the package `ffi/release/package.py std --language csharp` writes, and `std.yml`'s `csharp` job are in place; this quest finishes nuget.org's pre-cut registration so [verify-first-release-cut](/quest/m3/verify-first-release-cut.md) can publish and verify `Rust2.Std` on the first `release` cut.

## Waiting

- Maintainer (action): on nuget.org, reserve the package ID `Rust2.Std` (or the `Rust2.*` prefix), add a trusted publishing policy for repository `kixel-ai/rust2`, workflow `std.yml`, environment `release` owned by the account `NUGET_USER` names, and set repository variable `NUGET_USER`; verify via `gh variable get NUGET_USER` and the nuget.org package/policy settings (actual publish verification happens in [verify-first-release-cut](/quest/m3/verify-first-release-cut.md)).
