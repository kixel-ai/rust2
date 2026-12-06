# [M] rust2-ts's lint, moq translation, and tests pass on Windows

## Goal

`just ts lint`, `just ts moq` and `just ts test` pass on Windows under the [pinned tools](/quest/m0/windows-checks/tools.md), so the ts module's `just ci` lanes give the queue's verdict there. The generated TypeScript and its source maps are byte-identical to Linux's.

## Plan

- **Tests compile.** `ts/tests/fixtures.rs` calls `std::os::unix::fs::symlink` (around line 1036) and `PermissionsExt::from_mode` on a stub `tsc` (around line 934). Use `std::os::windows::fs::symlink_dir` and `symlink_file`, and a runnable stub form on Windows. Where the host can't create symlinks, fail the test with a message naming Developer Mode, and document that host requirement in `CONTRIBUTING.md`. Under `build.warnings=deny`, `scratch` in `ts/src/program.rs` is dead code on Windows; gate or move it to where its only caller lives.
- **Paths.** This takes over the cross-platform spike's rust2-ts path fixes. Normalize separators in `ts/src/check.rs`: `real_dir`, the `../<file>` entries of the generated `tsconfig.json`, and matching `tsc`'s forward-slash diagnostics against the `written` keys. Do the same for `--remap-path-prefix` in `ts/src/browser.rs`, so the output never carries a host separator. Then do the same at the printer boundary for nested import specifiers and for the relative source paths in `.ts.map` files.
- **Snapshots.** Prove the paths with the existing snapshots, which must match unchanged. Extend the snapshot comparison from `.ts` files to the emitted maps, which it skips today.
- **Lint.** `tsc -p runtime` and `tsc -p bench` need the pinned TypeScript.
- **moq.** `just ts moq` fetches moq at the pin and type-checks the translation. Fix any Windows-only failure at its root.
- Record `just ts test`'s wall time on Windows next to Linux's 182 s warm, so a large gap gets its own issue.

## Hosts

- windows - the failures exist only there.

## Required

- [tools](/quest/m0/windows-checks/tools.md) - tsc, node, bun, deno, esbuild and wasm-bindgen
- [dispatch](/quest/m0/windows-checks/dispatch.md) - the jq `--binary` selector fix in `ts/justfile`

## Related

- [Cross-platform rust2-ts spike](/quest/m2/ts-release/cross-platform-spike.md) - keeps the launcher, DLL and `crabx` checks
