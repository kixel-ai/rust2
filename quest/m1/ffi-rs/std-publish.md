# [M] Publish rust2-std to crates.io once per ABI number

## Goal

Every glue crate one native library links depends on the same `rust2-std` package, so the library holds one borrow table, one set of thread ids, one set of nurseries, and one future executor, even when a family's crates' glue compiles apart ([moq-packages](/quest/m1/ffi-rs/moq-packages.md)). rust2 publishes `rust2-std` to crates.io with one major version line per `rust2_std::ABI` number: the major version is the ABI, and a change to the crate's code that keeps the ABI publishes a new minor or patch release on that line. An export's glue then depends on the line of its ABI instead of writing its own `std/` crate.

## Plan

- Today an export writes `ffi/runtime/std/` as `std/` beside its glue. The crate's version hashes the export's sources, so two exports' glue gets two runtimes. Switch the glue's dependency to the published `rust2-std` whose major version is the ABI. Keep a path override for rust2's own tests, so the exporter's checkout tests the runtime it ships.
- Release automation: a workflow publishes `rust2-std` whenever `ABI` or the crate's code changes. This is a public repository, so it may use crates.io trusted publishing from a GitHub-hosted job. Bump the version in lockstep with the ABI, and refuse to publish a changed layout without an ABI bump: the owner header's `Vtable` and every `#[repr(C)]` type it shares.
- The glue's `bytes` floor (1.9, for `Bytes::from_owner`) moves into the published crate's manifest, and the export's check of the resolved version stays.
- A facade whose lockfile pins another `rust2-std` fails the export loudly, as a moved dependency does today.

Decided 2026-11-30 (maintainer, /quest-run):

- ✅ Name the runtime crate `rust2-std`, and name its binding packages and namespace after it (`@rust2/std`, `Rust2Std`, `std.Bytes`), keeping `rs.` only as a short alias where `std` clashes, such as C++'s `std` namespace (rejected: `rust2-code`; keep `rust2-rs`; rename the Rust crate only).
- ✅ Share one runtime across a family's glue crates by publishing the runtime crate to crates.io once per ABI number (rejected: one generated `std/` per exporter run).
- ✅ Publish the first `rust2-std` with Bitwarden Secrets Manager's `cargo-ci-credential`, a crates.io token with publish-new scope, since crates.io enables trusted publishing only for a crate already published; then an agent adds this repository's release workflow as the crate's trusted publisher on crates.io (crate Settings, Trusted Publishing) by driving Chrome, so later releases need no token (rejected: a maintainer sets up publishing by hand).

## Related

- [Split moq's bindings per crate](/quest/m1/ffi-rs/moq-packages.md) - needs one runtime across its crates' glue
