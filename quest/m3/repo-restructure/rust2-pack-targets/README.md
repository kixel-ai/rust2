# Package FFI bindings and their std runtimes in Rust

## Goal

Replace the binding release scripts with `rust2-pack` while preserving package layouts, registry destinations, ABI contracts and reproducibility. C ships C++ too. Swift, Go, Python, Kotlin and Web complete the six entries in `ffi/release/std.json`. Node-API has no separate package job.

## Plan

Keep the eight code generators and their runtime files independent of packaging. Share the host build directly across the Rust modules in `ffi/pack/`. Extend the one `rust2-pack` CLI, which already holds the surface and `rust2-std` freeze checks, with packaging and the remaining std checks. Leave the crate publisher in `std.yml` to [first release cut verification](/quest/m3/verify-first-release-cut.md).

Only unprivileged jobs build the packager. A digest from that build identifies the binary but cannot make it safe to execute under a publishing identity. Pass packages as data checked against protected records, with a minimal pinned `central.sh` for signing and upload in both `std.yml` and the caller's generated `release.yml`.

Each implementation PR moves the matching `test_package.py` cases with its callers. Compare Rust and Python on the same inputs, including refusals, archive contents and metadata. Keep byte-for-byte repeat builds, the current registry limits and installed-consumer comparisons against native Rust.

For each slice, run Nightly on its branch and record the `bindings-test.yml` results for both the API fixture and pinned MoQ stand-in. This read-only workflow exercises `bindings.yml` across Linux, macOS, Windows, Chrome and the Android emulator. Test `std.yml` and the generated publisher separately with local registry fixtures and workflow checks. No release is needed.
