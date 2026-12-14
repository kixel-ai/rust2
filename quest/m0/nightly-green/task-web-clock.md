# [M] Distinguish the task benchmark's kio stand-in from the real clock provider

## Goal

Run the task benchmark's WebAssembly export in `just ts bench` and keep the real kio timers working. [Nightly on main](https://github.com/kixel-ai/rust2/actions/runs/49168141962/job/151252380911) and [the nightly recipe port](https://github.com/kixel-ai/rust2/pull/1808) both failed to build `task-web-ffi` with an unresolved import of `kio::clock`.

## Plan

[The task fixture](/nightly/ts/fixtures/task/kio/Cargo.toml) deliberately gives `task-kio` the library name `kio`. [The clock selection](/ffi/c/src/glue.rs) checks only the library name and includes [the real clock adapter](/ffi/runtime/clock.rs) for this stand-in.

Use the resolved Cargo package identity when selecting the adapter, including when the facade itself is named kio. Exercise the benchmark's actual `wasm32-wasip1` export and a real kio export with the clock tests. Keep the fixture's library name and the native comparison.
