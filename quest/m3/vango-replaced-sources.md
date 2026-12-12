# [S] vango reads replaced sources and alternate registries

## Goal

`vango`'s native workspace reader reads packages from `[replace]`, alternate registries (`registry = "<name>"` and `registry-index`), and source replacement (`[source.<name>] replace-with`, vendored `directory` sources, local registries) exactly as Cargo does, proven against `cargo metadata` like the reader's other sources. Until then each is a refusal naming the file and span.

## Plan

[PR #1667](https://github.com/kixel-ai/rust2/pull/1667) replaced `cargo metadata` with a native reader covering crates.io, path, and git packages, including path and git `[patch]` entries, which is everything `moq-dev/moq` and this repository use. None of these sources has a consumer yet.

- Alternate registries: read `[registries.<name>] index` from configuration, name each registry's `registry/src/<host>-<hash>` directory with the same stable hash `source.rs` computes for crates.io, and render their package ids.
- Source replacement: follow `replace-with` chains, read vendored `directory` sources by each package's `Cargo.toml`, and keep package ids naming the original source, as Cargo does.
- `[replace]`: deprecated in Cargo; support it only if a consumer still needs it.

