# [M] Go std package

## Goal

A pure-Go `std` package holds `ffi/runtime/rt.go`'s shared types. The cgo calls and the `#cgo LDFLAGS` linking each family's archive stay in that family's module.

## Plan

- Follow the [epic](/quest/m1/ffi-rs/std-packages/README.md): the package holds only what is the same in every export, frees through the value's owner, and follows the epic's `0.<ABI>` + independent patch versioning and dependency-floor rules.
- The family's generated binding imports it instead of writing the runtime under its prefix, and `ffi/release/package.py` publishes it per the epic.
- Each ABI gets its own module path (such as `.../std/abi1`), since `go.mod` sets only a minimum version and `go get -u` or another module's requirement would otherwise move an ABI 1 binding to `v0.2.x`, which the ABI check rejects. Patch updates within one ABI still flow.

