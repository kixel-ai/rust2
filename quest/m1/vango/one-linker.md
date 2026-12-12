# [S] Resolve vango's linker once per platform

## Goal

`vango` has one linker resolver per platform (the last `-C linker` in that platform's rustflags, else `[target] linker`, else the target's default as `vango-shim`'s `default_linker` picks it, found through the sysroot's tools and `PATH`), and a relative linker path resolves from the workspace root, where rustc runs, rather than from vango's working directory. The link keys, the trampoline's name and `VANGO_LINKER`, the `cc_like` capture decision, and the unified test link's program all read that one value.

## Plan

Found by `quest review` on [PR #1678](https://github.com/kixel-ai/rust2/pull/1678), which keys links by `link::identity` (its own rustflags scan) while `real_linker` still picks the configured linker for `route`, `plan`, `install`, and the unified `link`. A rustflags `-C linker` bypasses the trampoline, so the two never pick different programs for the same link today; the cost is two resolvers to keep in step and the relative-path case.

- Fold `identity`'s rustflags scan into `real_linker`, returning a `Linker { name, path: Option<PathBuf>, digest: Option<Digest> }` per platform, and build `link::Linkers` from it.
- Resolve a relative linker against the workspace root.
- Share `vango-shim`'s per-triple default and executable lookup instead of the blanket `cc`: a `--target x86_64-pc-windows-gnu` link with no configured linker runs `x86_64-w64-mingw32-gcc` but keys the host's `cc` without `PATH`. Key `PATH` for a triple whose default is unknown.
- Keep each platform's resolved linker on `Platform`, replacing the `Linkers` pair, and resolve it only when a unit of that platform links, so a `vango check --target` doesn't hash a configured cross-linker that is missing on this host.
- Extend `links_key_the_linker_by_content_not_path` to a relative `-C linker` run from a member directory.
