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

- oxc-project/tsrs: [tsrs](https://github.com/oxc-project/tsrs) publishes a stable release
  as a crate (checked 2026-12-11: newest is the prerelease `tsrs_core` 7.1.0-rc.3 / release v7.1.0-rc.3 from 2026-12-10, targeting TypeScript 7.1).
  Check its latest releases and `cargo info tsrs_core`.

## Related

- [Config-optional rust2-ts CLI, --version, and optional tsc without [bind]](/quest/m2/ts-release/cli-ergonomics.md) - makes `tsc` optional when `[bind]` is empty; `tsrs` removes the remaining external `tsc` dependency for `[bind]` and `--check` once stable
