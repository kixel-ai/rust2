# [S] Resolve vango's linker once and run the file it keys

## Goal

`vango` resolves the linker rustc runs once per session (the last `-C linker` in rustflags, else `[target] linker`, else the target's default, found through the sysroot's tools and `PATH`, with a relative path taken from the workspace root), and every use reads that one value: the link keys, the trampoline's name and `VANGO_LINKER`, the `cc_like` capture decision, and the unified test link's program. A link never runs a different file from the one its key hashed.

## Plan

Found by `quest review` on [PR #1678](https://github.com/kixel-ai/rust2/pull/1678), which keyed links by `link::identity` while `real_linker` still picks the program in `link.rs` (`route`, `plan`, `install`, and the unified `link`): with a rustflags `-C linker`, the unified link is keyed by one program and runs `cc`, the trampoline re-resolves a bare name from `PATH` at exec time, and a relative rustflags linker resolves against vango's working directory rather than rustc's.

- Compute a `Linker { name, path: Option<PathBuf>, digest: Option<Digest> }` beside `toolchain` in `exec::run`, as `vango-shim` resolves its own (`vango-shim/src/compile.rs`), and delete `real_linker`.
- Pass the resolved `path` as `VANGO_LINKER` and as the unified link's program; keep `PATH` keying where `path` is `None` (MSVC, or not found).
- Extend `links_key_the_linker_by_content_not_path` to a rustflags linker under `vango test`'s unified link, and to a relative `-C linker` run from a member directory.
