# [S] C# Rust2.Std package

## Goal

NuGet `Rust2.Std` holds `ffi/runtime/std.cs`'s shared types, and each family's binding references it.

## Plan

- The runtime, the generator's use of it, the package `ffi/release/package.py std --language csharp` writes, and `std.yml`'s `csharp` job are in place; what remains is nuget.org's side, below, and checking the first publish.

## Waiting

- Maintainer (action): on nuget.org, reserve the package ID `Rust2.Std` (or the `Rust2.*` prefix) and add a trusted publishing policy for repository `kixel-ai/rust2`, workflow `std.yml`, environment `release`, owned by the account the repository variable `NUGET_USER` names (set it too); verify with the next `std.yml` run on `release` (a push there, or a `workflow_dispatch` on it), whose `Publish rust2-std for C#` job pushes `Rust2.Std` at the C# version in that commit's `ffi/release/std.json`, and `https://www.nuget.org/packages/Rust2.Std/<version>` resolves.
