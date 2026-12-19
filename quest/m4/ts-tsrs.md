# [S] Waiting: type-check in process with tsrs

## Goal

Once [tsrs](https://blog.cloudflare.com/typescript-rust-port/), the Rust port of
TypeScript, is a stable Rust library, rust2-ts
type-checks its output and bindings in process through it, with no `tsc` on `PATH`,
failing at the Rust span as today, and measures the translation's time against running `tsc`.

## Plan

Decided with the maintainer on 2026-10-27, on
[the bindings PR](https://github.com/kixel-ai/rust2/pull/127): translation runs the
flake's `tsc` 7 for now. tsrs was experimental then, and its reported speed over
TypeScript 7 is the vendor's own.

- Its checks must agree with `tsc`'s on every fixture, or the switch waits.

Public API: none, unless the translator drops its `tsc` requirement.

## Waiting

- Maintainer: `tsrs_core` 7.1.0 is published, but its declared MSRV is Rust 1.100 while this repository pins Rust 1.98.1. Decide whether to raise the repository toolchain before integrating tsrs.
  - Raise the pinned toolchain to Rust 1.100, then integrate tsrs (Recommended) - uses the stable release as intended and keeps the quest moving
  - Keep Rust 1.98.1 and wait for a tsrs release supporting it - avoids a repository-wide toolchain change but leaves in-process type-checking blocked

## Related

- [Config-optional rust2-ts CLI, --version, and optional tsc without [bind]](/quest/m4/ts-release/cli-ergonomics.md) - makes `tsc` optional when `[bind]` is empty; `tsrs` removes the remaining external `tsc` dependency for `[bind]` and `--check` once stable
