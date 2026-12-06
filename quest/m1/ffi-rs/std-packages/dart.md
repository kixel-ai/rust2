# [XS] Publish the Dart rust2_std package

## Goal

pub.dev hosts `rust2_std` at the Dart version `release` holds, and a merged `std.json` Dart bump publishes its new version through `std.yml`'s `dart` job and `std-pub.yml` once a release carries it, so exports pinning a `release` commit resolve their `rust2_std` dependency.

## Waiting

- Maintainer (action): Do the first publish of `rust2_std` and enable automated publishing. pub.dev publishes a new package's first version only by hand. Run `python3 -I ffi/release/package.py std --language dart --out <dir>` on a checkout of `release`, whose Dart version `just ci` freezes (never `main`, which may hold an unreleased ABI), then `dart pub publish` in `<dir>/dart/rust2_std` under the publisher that holds the export packages. On pub.dev's admin page, enable automated publishing from `kixel-ai/rust2` with tag pattern `rust2-std-dart-v{{version}}`, environment `pub`, and publishing from `workflow_dispatch` events. Verify: https://pub.dev/packages/rust2_std lists the Dart version in `release`'s `ffi/release/std.json`.
- Maintainer (action): In `kixel-ai/rust2`, create a `pub` environment that tags matching `rust2-std-dart-v*` may deploy to, and allow `GITHUB_TOKEN` to create those tags if a tag ruleset applies. Verify: after a release carrying a `std.json` Dart bump, `std.yml`'s `dart` job on `release` starts a `std-pub.yml` run that succeeds.
