# [S] Publish @rust2/std's first version to npm and JSR

## Goal

`@rust2/std` 1.0.0 is on npm and JSR, and [`std.yml`](/.github/workflows/std.yml) publishes each later version from main with no long-lived token: npm trusts `std.yml` from the `npm` environment, and JSR's `@rust2/std` is linked to this repository. A binding's release waits on this, since its packages take `@rust2/std` as a peer, and its `npm` job refuses to publish one until a registry serves it.

## Plan

- npm configures a trusted publisher only for a package it holds, as the web binding's own first release does ([release README](/ffi/release/README.md#adopting-it)), so the first version goes up with a token: `python3 -I ffi/release/package.py std --out std` at main, then `npm publish --access public std/*.tgz`.
- Then register `std.yml` and its `npm` environment as the package's trusted publisher on npmjs.com, and rerun `std.yml`, which must find 1.0.0 published with the same files.
- JSR publishes through GitHub's OIDC once the package is linked to kixel-ai/rust2, with no first upload by hand: create `@rust2/std` in the scope, link it, and rerun `std.yml`.

## Waiting

- Maintainer (action): create the npm organization `rust2` and the JSR scope `@rust2`, which `@rust2/std` is published under; check with `npm org ls rust2` and `curl -s https://api.jsr.io/scopes/rust2`.
- Maintainer (action): create the `npm` and `jsr` environments in kixel-ai/rust2, each of which only main may deploy to, holding no secret; check with `gh api repos/kixel-ai/rust2/environments --jq '.environments[].name'`.
- Maintainer (action): publish 1.0.0 to npm once by hand, with a token of the `rust2` organization, as the Plan says, then register the trusted publisher; or put an npm token with publish rights in Bitwarden Secrets Manager for an agent to do both.
