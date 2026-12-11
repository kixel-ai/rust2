# [M] Intern 'static strings and bytes explicitly through std.StaticStr and std.StaticBytes

## Goal

A binding takes a Rust `&'static str` or `&'static [u8]` parameter as `std.StaticStr` or `std.StaticBytes`, whose construction interns the value once, so the caller sees the permanent allocation at the conversion and reuses the value across calls that stay infallible.

Non-goals: refusing `&'static str` / `&'static [u8]` parameters at export, or capping interning inside generated calls, which would make infallible Rust signatures such as `Name::borrowed` fail dynamically.

## Plan

Decided 2026-12-05 (maintainer, [PR #1403](https://github.com/kixel-ai/rust2/pull/1403#issuecomment-7442325016)): ✅ split out of `m1/ffi-agent-hardening`. All seven per-language `std` packages are now in the tree (`std-packages` retired 2026-12-10); see `## Waiting` for the replan this Plan needs first.

- Today `rt::intern` / `rt::intern_bytes` (`ffi/runtime/std/lib.rs`) deduplicate by content behind a global `Mutex<BTreeSet>`, growing without bound on distinct dynamic inputs while exposing the parameter as `&str` / `&[u8]`. Keep exporting `&'static str` / `&'static [u8]` (preserving `ffi/fixtures/api/src/lib.rs`'s use) and add the wrappers to every language's `std` package, matching [AGENTS.md](/AGENTS.md)'s check-once explicit conversion rule.
- Switch every existing `&'static str` / `&'static [u8]` signature (such as `Name::borrowed`) to the wrappers directly, with no compatibility overload, since the maintainer encourages breaking binding changes while nobody depends on them: make `--baseline` report the change against pre-wrapper baselines. Signatures that take a shorter lifetime, such as `CertificateDer::from_slice(&'a [u8])`, are not `'static`: leave them to [runtime-checked references](/quest/m1/ffi-refs/README.md) rather than interning their input forever.
- Cover it with an interning behavior test in each binding.

## Waiting

- Maintainer (action): replan this quest's Goal and Plan with `/quest-plan` before anyone starts it. A 2026-12-11 pre-start advisor found that the per-language `std` packages link no Rust and that each web export has its own wasm memory, so construction alone cannot intern. It also found that `Der::from_slice` and `CertificateDer::from_slice` are already interned, and that the quest should follow `check-once`. The findings are in [#1606](https://github.com/kixel-ai/rust2/issues/1606). Delete this item once the Plan names where interning happens.

## Closes

- [#1606](https://github.com/kixel-ai/rust2/issues/1606)
