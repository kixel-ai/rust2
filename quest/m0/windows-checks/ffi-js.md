# [M] rust2-ffi's Node, Deno, Bun, and web fixtures pass on Windows

## Goal

`api_node`, `api_node_protocol`, `api_web`, `api_web_package` and `api_web_protocol` pass in `just ffi test` on Windows under the [pinned](/quest/m0/windows-checks/tools.md) Node, Deno, Bun, TypeScript and esbuild. `api_react_native_host` (Hermes) is out of scope: the default run ignores it, and only the `react-native-host` recipe selects it.

## Plan

- The Node addon is a `.node` DLL on Windows. Fix its build and load path, and the addon's import library, at their root in the exporter's Node backend.
- Deno and Bun load the same addon or the wasm module. Fix `file://` URLs, drive letters and `\` in the generated loaders by building URLs with the language's own APIs (`pathToFileURL`), never by joining strings.
- Find which of these lanes `just ffi test` runs by default and which only the nightly runs, and cover exactly the default set here.

## Hosts

- windows - the Windows JavaScript lanes.

## Required

- [ffi-harness](/quest/m0/windows-checks/ffi-harness.md) - a failed shared build must fail its waiters instead of hanging the run
