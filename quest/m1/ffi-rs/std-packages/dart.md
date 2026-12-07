# [XS] Publish the Dart rust2_std package

## Goal

pub.dev hosts `rust2_std` 0.1.0, and a merged `std.json` Dart bump publishes its new version through `std.yml`'s `dart` job and `std-pub.yml` once a release carries it, so exports pinning a `release` commit resolve their `rust2_std` dependency.

## Plan

- Decided 2026-12-06 (maintainer, /quest-run): the agent set up GitHub's side. The `pub` environment lets only tags matching `rust2-std-dart-v*` deploy, and no tag ruleset applies, so `GITHUB_TOKEN` may create those tags.
- Decided 2026-12-07 (maintainer, /quest-run): pub.dev hosts `rust2_std` 0.1.0, built by `package.py std --language dart` from `release` commit `250bf78b9b` and published by hand by luke@kixel.us, with kixelated@gmail.com, which uploads `moq` and `moq_ffi`, invited as a second uploader. Its admin page allows GitHub Actions publishing from `kixel-ai/rust2` only on `workflow_dispatch` events (not pushes, as `std-pub.yml` runs only on dispatch), for tags `rust2-std-dart-v{{version}}`, in the `pub` environment.

## Waiting

- kixel-ai/rust2 `release`: a release carrying a `std.json` Dart bump to a version pub.dev does not yet host (`std.yml` skips a hosted one). Check: `std.yml`'s `dart` job on `release` starts a `std-pub.yml` run that succeeds.
