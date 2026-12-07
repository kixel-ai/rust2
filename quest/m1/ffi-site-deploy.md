# [XS] Deploy ffi/release/site to rust2.kixel.ai on main pushes

## Goal

Automatically deploy `ffi/release/site` to `rust2.kixel.ai` whenever it changes on `main`, fix the live 404 on `https://rust2.kixel.ai/std/v2?go-get=1`, and verify `?go-get=1` metadata on the custom domain for v1 and v2. Non-goal: switching the Cloudflare Pages project from direct upload to Git integration.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1498](https://github.com/kixel-ai/rust2/issues/1498)):

- ✅ Deploy `ffi/release/site` via a GitHub Actions workflow (`.github/workflows/site.yml`) on pushes to `main` touching `ffi/release/site/**` (plus `workflow_dispatch`) using a Pages-scoped Cloudflare API token in a protected environment (rejected: connecting the Cloudflare Pages project directly to Git, which lacks post-deploy custom-domain `go-get=1` verification and breaks the direct-upload ownership from [PR #1497](https://github.com/kixel-ai/rust2/pull/1497)).

Implementation notes:

- Verified on 2026-12-07: `https://rust2.kixel.ai/std?go-get=1` returns HTTP 200 and `https://rust2-kixel-ai.pages.dev/std/v2?go-get=1` returns HTTP 200, while `https://rust2.kixel.ai/std/v2?go-get=1` (and `/std/v2.html`) returns HTTP 404. Diagnose and fix the custom-domain routing/caching mismatch so `rust2.kixel.ai` serves the `rust2-kixel-ai` Pages deployment cleanly.
- Add `.github/workflows/site.yml` running on GitHub's hosted `ubuntu-24.04` runner (public repo deployment; no PR or merge waits on it) on `push` to `main` touching `ffi/release/site/**` and on `workflow_dispatch` on `main`, bound to the protected `site` environment (admitting only `main`, never PRs).
- Deploy `ffi/release/site` with `wrangler pages deploy ffi/release/site --project-name rust2-kixel-ai --branch main` using `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` from the `site` environment.
- Add a post-deploy verification step checking every page under `ffi/release/site` on `https://rust2.kixel.ai` (`https://rust2.kixel.ai/std?go-get=1` and `https://rust2.kixel.ai/std/v2?go-get=1`, plus any future `std/v*.html`) returns HTTP 200 with the expected `<meta name="go-import" content="rust2.kixel.ai/std git https://github.com/kixel-ai/rust2 ffi/runtime/go/std">` tag (with bounded retry for edge cache revalidation).
- Document the automated deployment workflow in [ffi/release/README.md](/ffi/release/README.md).

## Waiting

- Maintainer (action): create a Pages-scoped Cloudflare API token and add `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` to a protected GitHub Actions `site` environment restricted to `main`, and fix why the custom domain `rust2.kixel.ai` returns 404 on `/std/v2` while `rust2-kixel-ai.pages.dev/std/v2` returns 200 (requires Cloudflare dashboard and GitHub environment secret access, which agents lack). Verify with `curl -sfI "https://rust2.kixel.ai/std/v2?go-get=1"` returning 200 and `gh api repos/kixel-ai/rust2/environments/site` showing the environment exists.

## Closes

- [#1498](https://github.com/kixel-ai/rust2/issues/1498)
