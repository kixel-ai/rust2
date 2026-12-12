# [S] Resolve vango's linker once per platform

## Goal

`vango` has one linker resolver per platform (the last `-C linker` in that platform's rustflags, else `[target] linker`, else the default `cc`, found through the sysroot's tools and `PATH`), and a relative linker path resolves from the workspace root, where rustc runs, rather than from vango's working directory. The link keys, the trampoline's name and `VANGO_LINKER`, the `cc_like` capture decision, and the unified test link's program all read that one value.

## Plan

Found by `quest review` on [PR #1678](https://github.com/kixel-ai/rust2/pull/1678), which keys links by `link::identity` (its own rustflags scan) while `real_linker` still picks the configured linker for `route`, `plan`, `install`, and the unified `link`. A rustflags `-C linker` bypasses the trampoline, so the two never pick different programs for the same link today; the cost is two resolvers to keep in step and the relative-path case.

- Fold `identity`'s rustflags scan into `real_linker`, returning a `Linker { name, path: Option<PathBuf>, digest: Option<Digest> }` per platform, and build `link::Linkers` from it.
- Resolve a relative linker against the workspace root.
- Extend `links_key_the_linker_by_content_not_path` to a relative `-C linker` run from a member directory.
