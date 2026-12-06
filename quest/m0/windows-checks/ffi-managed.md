# [M] rust2-ffi's C#, Kotlin, Dart, and Go fixtures pass on Windows

## Goal

`api_csharp`, `api_csharp_protocol`, `api_kotlin`, `api_dart`, `api_go`, `api_go_protocol`, `shapes::gate`'s Go case, and the `go_module_resolves_missing_parent` unit test in `ffi/src/glue.rs` pass in `just ffi test` on Windows under `mise.windows.toml`'s pinned .NET SDK, JDK with Kotlin, Dart, and Go.

## Plan

- The nightly's Windows binding-package jobs (`jvm`, `dart-consumer`, `go-consumer`) already pass on hosted Windows. Reuse what they prove about library naming (`.dll` without the `lib` prefix, import libraries) instead of rediscovering it.
- **Go needs a GNU-targeted library.** The Go backend writes Windows `#cgo` linker directives only for `-gnu` targets (`ffi/src/go.rs`), and the shared fixture exports only the MSVC host target and `wasm32-wasip1`. On Windows, the Go fixtures and the Go shapes test (whose separate export also targets only the MSVC host and WASI) export and build an `x86_64-pc-windows-gnu` library, reusing the release builder's MinGW setup from the `bindings.yml` Windows GNU leg, which cgo also compiles with. The other fixtures stay on MSVC.
- `api_go_checked` belongs to `just ffi sanitize`, outside this epic.
- Kotlin's two jars come from the same pins as `ffiTools.kotlin`. The test reads them by the same env vars.
- Kotlin ships only `kotlinc.bat` and `kotlin.bat` on Windows, and Rust's `Command` finds only an `.exe` by a bare name, so the fixtures' `Command::new("kotlinc")` and `Command::new("kotlin")` don't start there. Run them through `cmd /c`, or name the `.bat` on Windows.
- These four languages share fixture plumbing in `ffi/tests/fixtures.rs`, so they go in one PR. Split a language out if it needs exporter changes of its own.

## Hosts

- windows - the Windows managed-language lanes.

## Required

- [ffi-harness](/quest/m0/windows-checks/ffi-harness.md) - the C toolchain choice, and failed shared builds failing their waiters
