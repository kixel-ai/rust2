# [XS] Fix Kotlin std_central 429 failures and stale origin/release fetches in sh/dispatch.sh

## Goal

Make `std_central` in `ffi/release/package.py` check Maven Central without failing on `repo1.maven.org` HTTP 429 rate limits, and make `sh/dispatch.sh` refresh `origin/release` whenever the `package` or `kla` test modules run so local `just ci` does not validate freeze rules against a stale ref. Non-goal: removing `ffi/release/release.yml`'s `pin` job check.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1489](https://github.com/kixel-ai/rust2/issues/1489)):

- ✅ Keep `ffi/release/release.yml:75-87`'s shell `pin` check alongside `.github/workflows/bindings.yml:192`'s `package.py release-pin`, and fix only `std_central` and `sh/dispatch.sh` (rejected: removing `release.yml`'s `pin` check, because the current `release` root `250bf78b` lacks `release-pin` in `bindings.yml` and the template check fails fast in 5s before calling `bindings.yml`).

Implementation notes:

- `ffi/release/package.py:2001` (`std_central`) and `.github/workflows/std.yml:330-335`: when Google's mirror (`CENTRAL`) returns 404 on a new Kotlin std version, `std_central()` queries unauthenticated `repo1.maven.org`, which blocks some GitHub runner IPs with HTTP 429 for hours (per `package.py:1899`) and causes `fetch_found` (`package.py:2028-2039`) to exit and stall publishing. Pass `MAVEN_CENTRAL_USERNAME` and `MAVEN_CENTRAL_PASSWORD` (already in `std.yml`'s `release` environment) into the `Check` step and query Central Portal's authenticated `/api/v1/publisher/published?namespace=ai.kixel&name=rust2-std&version=<version>` endpoint (matching `ffi/release/central.sh:56`), keeping explicit exit-on-error behavior when Central Portal itself is unreachable or rate-limited.
- `sh/dispatch.sh:453-456`: attempt `git fetch --quiet origin "+refs/heads/release:refs/remotes/$release"` whenever `package` or `kla` is selected (not only when the ref is missing), without updating unrelated refs. If the fetch fails while a local `origin/release` ref already exists (offline or transient outage), warn that freeze checks are running against a potentially stale ref and proceed; fail only when no local `origin/release` ref exists.
- Tests: update the existing `std_central` tests in `ffi/release/test_package.py:1461` with fake HTTP responses (published, absent, rate-limited/unreachable) and add a stale-ref fixture test in `sh/` confirming `sh/dispatch.sh` refreshes `origin/release` (and warns rather than fails offline when a local ref exists) before running `package`/`kla` freeze checks.

## Closes

- [#1489](https://github.com/kixel-ai/rust2/issues/1489)
