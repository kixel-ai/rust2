# [M] rust2-ffi's C#, Kotlin, Dart, and Go fixtures pass on Windows

## Goal

`api_csharp`, `api_csharp_protocol`, `api_kotlin`, `api_dart`, `api_go`, `api_go_protocol` and `api_go_checked` pass in `just ffi test` on Windows under the [pinned](/quest/m0/windows-checks/tools.md) .NET SDK, JDK with Kotlin, Dart, and Go.

## Plan

- The nightly's Windows binding-package jobs (`jvm`, `dart-consumer`, `go-consumer`) already pass on hosted Windows. Reuse what they prove about library naming (`.dll` without the `lib` prefix, import libraries) instead of rediscovering it.
- Go's cgo needs a C toolchain on Windows. Use the one [ffi-harness](/quest/m0/windows-checks/ffi-harness.md) selects for C, at setup.
- Kotlin's two jars come from the same pins as `ffiTools.kotlin`. The test reads them by the same env vars.
- These four languages share fixture plumbing in `ffi/tests/fixtures.rs`, so they go in one PR. Split a language out if it needs exporter changes of its own.

## Hosts

- windows - the Windows managed-language lanes.

## Required

- [ffi-harness](/quest/m0/windows-checks/ffi-harness.md) - the C toolchain choice, and failed shared builds failing their waiters
