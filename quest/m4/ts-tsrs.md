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
- Maintainer: ✅ raise the pinned stable Rust toolchain to 1.100 so `tsrs_core` 7.1.0 can be integrated (rejected: wait for a compatible tsrs release).

Public API: none, unless the translator drops its `tsc` requirement.

### Measurement

On aarch64 Linux, the debug launcher translating `nightly/ts/fixtures/bind` averaged
682 ± 33 ms with the base branch's external TypeScript and 2,588 ± 11 ms with tsrs
7.1.0. These are development builds. The external compiler is distributed optimized,
while the embedded compiler shares the driver's debug profile. This does not measure
release performance. With both debug builds on the same host, use the same warm
Cargo target directory for both and run from the repository root in the dev shell:

```sh
hyperfine --warmup 1 --runs 5 --env "CARGO_TARGET_DIR=$PWD/.tmp/bench-target" \
  -L driver "$base/nightly/target/debug,nightly/target/debug" \
  '{driver}/rust2-ts --manifest-path nightly/ts/fixtures/bind/Cargo.toml --config nightly/ts/fixtures/bind/ts.toml --out .tmp/bench-out'
```

## Waiting

- oxc-project/tsrs: 7.1.0 still disagrees with TypeScript on generated constructors.
  For example, in the codec fixture's `coding/version.Versions.ts`, TypeScript accepts
  `new rs.Range(0, count, rs.u64Step)` as `Range<u64>` while tsrs infers `Range<0>`.
  Verify all fixtures agree before switching.

## Related

- [Config-optional rust2-ts CLI, --version, and optional tsc without [bind]](/quest/m4/ts-release/cli-ergonomics.md) - makes `tsc` optional when `[bind]` is empty; `tsrs` removes the remaining external `tsc` dependency for `[bind]` and `--check` once stable
