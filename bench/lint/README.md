# Manifest lint parity and cost

[run.py](run.py) checks `vango lint` (see [vango](../../vango/README.md#lint-manifests)) against cargo-shear and cargo-sort, which it replaced, on scratch copies of rust2 and moq, then times both sides as each repository's lint runs them. [cases.json](cases.json) lists each case: the clean workspaces, then one deliberate failure per kind of declaration (normal, dev, build, target-specific, aliased, optional, feature-named, test-only, unsorted) and the `#[path]`-mounted and transitive-pin cases.

From the dev shell, whose `cargo` both sides run (the harness runs `cargo fetch` after each case's edits, as a developer's next cargo command would lock them):

```bash
git archive <rust2-rev> | tar -x -C <rust2-copy>   # a rev whose manifests still carry cargo-shear's ignores
git -C <moq> archive HEAD | tar -x -C <moq-copy>
nix shell nixpkgs#cargo-shear nixpkgs#cargo-sort --command bash -c \
  'python3 -I bench/lint/run.py "$PWD/target/debug/vango" "$(command -v cargo-shear)" "$(command -v cargo-sort)" "$@"' - <rust2-copy> <moq-copy>
```

On 2026-12-13, on a 24-thread Linux host, with cargo-shear 1.14.1 and cargo-sort 2.1.5 against rust2 1268024d7 and moq 13e3ad8a2b, every case agreed but the one expected to differ: `unicase = "=2.8.1"` in `ffi/ir` pins pulldown-cmark's `unicase`, which `vango lint` reads from `Cargo.lock` and cargo-shear needed an `ignored` entry for. Medians of five warm runs, `vango lint` built as `xtask` builds it:

| | `vango lint` | cargo-shear and cargo-sort |
| --- | --- | --- |
| rust2, all eight workspaces | 0.14 s wall, 0.47 CPU s | 0.81 s wall, 1.40 CPU s |
| moq | 0.52 s wall, 1.69 CPU s | 0.65 s wall, 2.36 CPU s |

Lexing the sources dominates `vango lint`'s time, spread over every core. cargo-shear runs `cargo metadata` and parses with rust-analyzer's syntax crate per workspace, and cargo-sort runs once per manifest list. Built at the dev profile's default `opt-level` 0, rather than the 3 the xtask manifest sets for `vango-graph` and `proc-macro2`, rust2's eight workspaces take 1.3 CPU seconds rather than 0.4 (medians of three `just xtask manifests` runs, which time the lint alone rather than run.py's five).

## Against rustc's `unused_crate_dependencies`

rustc's lint sees only the targets and features a build compiles, so it is the second, independent check on which dependencies are unused. Both repositories ran `cargo check --workspace --all-targets --message-format=json` with `RUSTC_WORKSPACE_WRAPPER` adding `-W unused-crate-dependencies`, taking a dependency as unused where every compiled target of its package reported it:

- rust2's stable workspace: only `unicase` in `ffi/ir`, the pin above.
- moq: every package's `workspace-hack` dependency, which hakari adds deliberately, and twelve dependencies whose only uses sit behind a feature, platform, or test `cfg` the default build leaves out (such as `moq-relay`'s `hex` and `moq-video`'s `linux-raw-sys`). Static scanning keeps those correctly, as cargo-shear does.

Neither found a dependency `vango lint` keeps that no source names.
