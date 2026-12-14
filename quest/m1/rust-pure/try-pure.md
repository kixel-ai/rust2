# [XS] Try and promote rust2-pure

## Goal

Try [rust2-pure](/nightly/driver/pure/README.md) on a consumer crate and share a reproducible example of a purity diagnostic from the [initial release](https://github.com/kixel-ai/rust2/pull/1744).

## Waiting

- Maintainer (action): Run `nix run github:kixel-ai/rust2#pure -- -- -p moq-net --no-default-features --lib` in moq, check the call chain from the re-exported clock, and promote the verifier with an example.
