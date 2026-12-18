# [XL] Represent nested Result with one active union arm

## Goal

A nested `Result<T, E>` crosses the C ABI and every binding with a boolean discriminant and one union payload. Keep top-level status returns, ownership and cleanup unchanged.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Migrate all producers and consumers in a single breaking change. Reuse tagged enum lowering and the existing ABI lock and contract checks. Keep this independent of the string and async runtime work.

`ffi/c/src/header.rs` and `glue.rs` currently describe both fields and zero the inactive one. Generate matching C and `repr(C)` layouts from one ABI description, with the union’s maximum member alignment and padded size and no empty C union for unit payloads. Use the tag before initializing, lifting, moving or dropping an arm. Handle partial conversions, callbacks, errors, cancellation and nested containers without reading inactive bytes or duplicating ownership.

Update layout calculations, C++ and Swift projections, Go’s cgo union access, Kotlin/JNI, Python, Web/Wasm and Node in both directions, including direct glue where applicable. Compare native Rust values, moves and drop order with each binding for both tags, either or both unit arms, nested results, owned buffers and handles. Check C and Rust sizes, alignment and offsets across target widths and compare native layout, bytes copied and previous sizes. Do not assume Rust’s native enum layout is C-compatible.

Advance `rust2_c::abi::RULES` and make the lock report the break for affected older baselines, including transitive uses, without flagging unaffected signatures. As [the binding contract](/ffi/README.md#every-binding) requires, verify old and new combinations reject mismatched library and binding contracts before the first payload call. Keep the shared `rust2-std` ABI tied to its own layout and vtable snapshot. Refresh affected release versions, generated surfaces and docs. Regenerate consumers with the matching exporter and library together.

## Closes

- [#1953](https://github.com/kixel-ai/rust2/issues/1953)
