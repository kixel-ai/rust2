# [XS] Publish @rust2/ts-flate's first version and trust std.yml with it

## Goal

npm serves `@rust2/ts-flate` 0.1.0, the zlib-rs WASM module a `rust2-ts` translation reaching
flate2's streams imports, and trusts `std.yml`'s `flate-npm` job in the `release` environment
to publish its later versions, so the first release cut carrying it publishes or skips it
rather than failing.

## Plan

[PR #1764](https://github.com/kixel-ai/rust2/pull/1764) packs the package with the release
builder (`just ts flate` writes `nightly/ts/target/flate/rust2-ts-flate-0.1.0.tgz`) and adds
`std.yml`'s `flate` and `flate-npm` jobs, which publish with provenance through npm's trusted
publishing. npm configures a trusted publisher only for a package it holds, so the first
version is published by hand, as `@rust2/std`'s was.

## Waiting

- Maintainer (action): before the first release cut carrying PR #1764, run `just ts flate` on
  `release`'s tree, `npm publish --access public nightly/ts/target/flate/rust2-ts-flate-0.1.0.tgz`
  as the `@rust2` scope's owner, then register `kixel-ai/rust2`'s `std.yml` and the `release`
  environment as `@rust2/ts-flate`'s trusted publisher; verify with
  `npm view @rust2/ts-flate@0.1.0 version`. Only the scope's owner can publish a new package
  under it or configure its trusted publisher.

## Related

- [First release cut](/quest/m3/verify-first-release-cut.md) - the cut whose `std.yml` run first publishes it
