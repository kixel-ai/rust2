# [XS] Publish the Dart rust2_std package

## Goal

pub.dev hosts `rust2_std` 0.1.0, and a merged `std.json` Dart bump publishes its new version through `std.yml`'s `dart` job and `std-pub.yml` once a release carries it, so exports pinning a `release` commit resolve their `rust2_std` dependency.

## Waiting

- Maintainer (action): Do the first publish of `rust2_std` and enable automated publishing. pub.dev publishes a new package's first version only by hand. Run `python3 -I ffi/release/package.py std --language dart --out <dir>` on a checkout of `release` commit `250bf78b9bf9c4354c8f1fb9f9783c0d9ba19709`, whose frozen `std.json` holds Dart 0.1.0, the version ABI 1 exports require (not a later `release` tip or `main`, which may hold ABI 2's 0.2.0), then `dart pub publish` in `<dir>/dart/rust2_std` under the publisher that holds the export packages. On pub.dev's admin page, enable automated publishing from `kixel-ai/rust2` with tag pattern `rust2-std-dart-v{{version}}`, environment `pub`, and publishing from `workflow_dispatch` events. Verify: https://pub.dev/packages/rust2_std lists 0.1.0.
- Maintainer (action): In `kixel-ai/rust2`, create a `pub` environment that tags matching `rust2-std-dart-v*` may deploy to, and allow `GITHUB_TOKEN` to create those tags if a tag ruleset applies. Verify: after a release carrying a `std.json` Dart bump, `std.yml`'s `dart` job on `release` starts a `std-pub.yml` run that succeeds.
