# [S] Account for every audited crate on Windows

## Goal

The rust2-pub audit fixture completes on native Windows and still rejects incomplete collection.

## Plan

Trace Cargo’s local compilation records alongside the wrapper invocations and per-crate reports checked in `driver/pub/src/validate.rs`. Identify the first divergence in the reported 16-to-13 count and correct collection or accounting there. Verify the full fixture under MSVC with mbx and verify that an actually missing report still fails.

## Hosts

- windows - verify the native Windows behavior.

## Closes

- [#1241](https://github.com/kixel-ai/rust2/issues/1241)
