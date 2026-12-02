# [S] Preserve Rust zero semantics in integer-to-float casts

## Goal

An integer zero converts to positive floating-point zero in translated Rust. Floating-point negative zero retains its sign.

## Plan

Follow signed remainder, negation and truncating division through `ts/runtime/rs/int.ts` to the dynamic small-integer casts in `ts/src/lower/float.rs`. Differentially compare sign bits with native Rust for both `f32` and `f64`, including a genuine floating-point negative zero.

## Closes

- [#1182](https://github.com/kixel-ai/rust2/issues/1182)
