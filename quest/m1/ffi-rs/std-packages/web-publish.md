# [S] Publish @rust2/std's first version to npm

## Goal

`@rust2/std` at its version in [`std.json`](/ffi/release/std.json) is on npm, and [`std.yml`](/.github/workflows/std.yml) publishes each later version from main with no long-lived token: npm trusts `std.yml` from the `release` environment. A binding's release waits on this, since its packages take `@rust2/std` as a peer, their JSR packages import it from npm, and its `npm` job refuses to publish one until npm serves it.

## Plan

- npm configures a trusted publisher only for a package it holds, as the web binding's own first release does ([release README](/ffi/release/README.md#adopting-it)), so the first version goes up with a token: `python3 -I ffi/release/package.py std --web std` at main, then `npm publish --access public std/*.tgz`.
- Then register `std.yml` and its `release` environment, which [#1145](https://github.com/kixel-ai/rust2/pull/1145) creates for rust2-std's crates.io publishing, as the package's trusted publisher on npmjs.com, and rerun `std.yml`, which must find that version published with the same files.

## Waiting

- Maintainer (action): create the npm organization `rust2`, which `@rust2/std` is published under; check with `npm org ls rust2`.
- Maintainer (action): publish `@rust2/std`'s version to npm once by hand, with a token of the `rust2` organization, as the Plan says, then register the trusted publisher; or put an npm token with publish rights in Bitwarden Secrets Manager for an agent to do both.
