# [XS] Publish @rust2/std's first version to npm and register trusted publisher

## Goal

Publish `@rust2/std`'s initial package to npm from the `release` branch and register `.github/workflows/std.yml` (`release` environment) as its npm trusted publisher, unblocking tagged consumer web and React Native releases (`ffi/release/release.yml:134-147`). Non-goal: changing `std.yml`'s publishing workflow.

## Plan

- PR [#1147](https://github.com/kixel-ai/rust2/pull/1147) landed `@rust2/std` and `std.yml`'s npm publish job, and the `rust2` npm organization already exists, but `https://registry.npmjs.org/@rust2/std` still returns 404.
- Note updated details relative to [#1345](https://github.com/kixel-ai/rust2/issues/1345)'s original checklist: `.github/workflows/std.yml:26-29` now publishes from the `release` branch (never `main`), and `ffi/release/std.json:8` is `0.2.0` on `main`.
- Ensure the manually published package is built from the exact `release` commit (`python3 -I ffi/release/package.py std --only web --out <dir>`), because `ffi/release/package.py:1419-1428` (`std_npm()`) fails if npm holds that version with different digests than `ffi/release/std/web.{d.ts,json}`.
- After publishing the first version, register `kixel-ai/rust2`, workflow `std.yml`, environment `release` as an npm Trusted Publisher on npmjs.com, then delete this quest once verified.

## Waiting

- Maintainer (action): build and `npm publish --access public` `@rust2/std`'s first version matching the `release` branch's `ffi/release/std.json` and `ffi/release/std/web.{d.ts,json}`, then register `std.yml` (`release` environment) as its npm Trusted Publisher on npmjs.com (cannot be automated without maintainer npm login and 2FA; verify via `npm view @rust2/std version`).

## Closes

- [#1345](https://github.com/kixel-ai/rust2/issues/1345)
