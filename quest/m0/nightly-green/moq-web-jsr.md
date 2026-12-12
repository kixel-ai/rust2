# [M] Stop checking the moq stand-in's JSR package

## Goal

The nightly's `Binding packages / moq stand-in / web` job stops building and size-checking a JSR package for moq. That package failed the job over its 95% alert of JSR's 20 MiB cap from 2026-12-08 through 2026-12-11 (95.14%, [run 48132413417](https://github.com/kixel-ai/rust2/actions/runs/48132413417); 95.18% on 2026-12-11), [#1641](https://github.com/kixel-ai/rust2/pull/1641) cut it to 93.69%, and the next moq pin refresh is expected to push it past the cap again ([moq-packages](/quest/m1/ffi-rs/moq-packages.md)). moq's npm web package keeps being built, run, and size-checked. Non-goals: splitting moq's bindings per crate ([moq-packages](/quest/m1/ffi-rs/moq-packages.md)), and changing the npm package.

## Plan

Decided 2026-12-12 (maintainer): moq drops JSR, as nobody uses it.

Facts as of `0ce329a0a`:

- No moq-only JSR path exists to delete. `ffi/release/package.py web` writes an npm and a JSR package for every web binding (`web_package`, `jsr_imports`, `JSR_LIMIT`, the `jsr` registry in `SIZE_LIMITS`, and `consume_web`'s `Deno (JSR)` run and `deno publish --dry-run`), and `ffi/release/release.yml`'s `jsr` job publishes it for every consumer. The api fixture's web package takes the same path.
- rust2 publishes nothing of its own to JSR: `@rust2/std` goes to npm only, and the JSR scope `kixel-ai` does not exist.
- moq publishes nothing to JSR either: its release workflows have no JSR step, and its JSR scope holds no package. The stand-in's JSR package only previews what moq would publish through `release.yml`.
- So stopping it for moq alone takes a consumer config key, which the configless rule (root `AGENTS.md`) counts as a gap, or else JSR leaves rust2-ffi for everyone (the Waiting decision).

Work, given the recommended option:

- Delete the JSR package from `package.py` (its writer, imports rewrite, license fallback, `jsr` size registry, Deno JSR run, and `deno publish --dry-run`), its tests in `test_package.py`, `release.yml`'s `jsr` job and `jsr` environment, and JSR from `bindings.yml`'s input descriptions and comments.
- Delete `wasm_without_names` and its test too: only the JSR copy strips the Wasm `name` section, and the npm copy keeps it for symbolized debugging (`bench/ffi/README.md`).
- Drop `moq-size-limit-percent` from `nightly.yml` and `bindings-test.yml`, restoring the moq stand-in's 90% alert, since its comment names the JSR package as the only reason; in the `standin-web-package` recipe, drop JSR and set `--size-limit-percent 90` to match the nightly in `justfile` ([#1663](https://github.com/kixel-ai/rust2/pull/1663)).
- Remove JSR from `ffi/release/README.md`, `ffi/README.md`, `ffi/src/js.rs`, `ffi/runtime/std.ts`, `ffi/release/std/web.d.ts`, `ffi/tests/fixtures.rs`, `bench/ffi/README.md`'s size tables and its line that the stand-in's alert sits at 95%, and the JSR and `moq-size-limit-percent` bullets of [moq-packages](/quest/m1/ffi-rs/moq-packages.md) and [ffi-baseline-signatures](/quest/m1/ffi-baseline-signatures.md).
- Verify with `just standin-web-package` and the nightly's `moq stand-in / web` job on a manual Check.

## Waiting

- Maintainer: moq drops JSR, but rust2-ffi writes one JSR package for every web binding, the api fixture's and each consumer's alike, and no consumer, rust2 included, publishes to JSR today. How should moq's stand-in stop building one?
  - Drop JSR from rust2-ffi (Recommended) - configless, deletes code and a Deno check from every web build, and no consumer publishes to JSR; a future consumer wanting JSR would bring it back
  - Add a web input that skips JSR, unset for moq's stand-in - keeps JSR for other consumers, but adds the config key the configless rule counts as a gap, for a registry nobody uses
  - Stop building moq's web package in the nightly - no rust2-ffi change, but loses the moq stand-in's npm web coverage too
