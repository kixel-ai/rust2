# [XS] Recover a skipped std version on re-run

## Goal

Allow re-running a skipped `std.yml` release to publish a missing same-line `rust2-std` patch (verifying `abi.txt` against that ABI line) and publish older `@rust2/std` versions (skipped same-line patches or older-ABI-line backports) under an explicit non-`latest` npm dist-tag without disturbing `latest`. Non-goal: overwriting an already-published version or weakening immutability checks.

## Plan

- [CONTRIBUTING.md](/CONTRIBUTING.md) Releases tells maintainers to re-run a cancelled `std.yml` run to publish its skipped versions, and a GitHub Actions re-run executes the original commit's workflow and script code, so this must land on `main` before the first release cut in `m3`.
- `ffi/release/std.py:219`: `check()` already filters `published()` to the same ABI number (`v[0] == number` at `std.py:215`), so older-ABI-line backports already return `"new"`. For a same-line skipped patch (`current < latest`), instead of exiting immediately, check whether the exact requested `version` exists in `published()` on crates.io (distinguishing absent from an unreachable registry). If present, verify its files match `ours` and return `"published"` (failing on differing bytes). If absent, verify `abi.txt` matches `newest` on that ABI line and return `"new"`.
- `ffi/release/package.py` (`std_npm`) and `.github/workflows/std.yml:299-301`: compare `std_version("web")` against npm's published `dist-tags.latest`. When publishing a `"new"` version that is older than npm's current `latest` (either a skipped same-line patch or a backport on an older ABI line), pass an explicit non-`latest` dist-tag (such as `--tag abi-<N>`) to `npm publish --provenance --access public` so npm neither rejects the upload nor moves `latest` backwards.
- Note in [CONTRIBUTING.md](/CONTRIBUTING.md) Releases that re-running an older workflow run executes that commit's recovery logic.
- Tests: unit tests with fake crates.io and npm registry responses covering missing older patch, identical already-published version, conflicting bytes, ABI mismatch, older-than-latest npm dist-tag selection, and unreachable registry failures.

## Closes

- [#1487](https://github.com/kixel-ai/rust2/issues/1487)
