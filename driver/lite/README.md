# rust2-lite

Lints a workspace's crates for the patterns that multiply their compile CPU, as rustc lints with source spans, so a crate keeps the cost out once it has cut it.

```bash
nix run github:kixel-ai/rust2#lite                                      # in the workspace, from its own dev shell
just driver lite -- -p moq-relay                                        # the packages to lint, as for cargo check
just driver lite --deny-async -- -p moq-net --no-default-features      # a poll-first core crate
```

It runs `cargo check` on the workspace (`--workspace` unless cargo args after `--` select packages), with `$CARGO` or else the first `cargo` on `PATH` (its own nightly's if none) and its own nightly as rustc, as its own pass apart from the workspace's builds, in `target/rust2-lite`.
It lints the selected packages' crates, if they are workspace members, but not their test targets, and the rest compile as rustc would, through the compiler cache in `RUSTC_WRAPPER`, if any, such as the one a Cargo shim like mbx's sets.
Each violation prints as a warning, so every crate that depends on one still checks, then on stdout as `<file>:<line>:<column>: rust_lite::<lint>`, and the run fails on any.
Cargo replays a crate's reports from its last check while the crate, the mode, the manifest path and cargo args, and rust2-lite's own build are unchanged.

## Lints

All are deny-level `rust_lite::` tool lints.

| Lint | Reports | Instead |
| --- | --- | --- |
| `unboxed_spawn` | A `tokio` `spawn`, `spawn_local`, or `JoinSet`/`Handle`/`LocalSet` spawn of a future that is not `Pin<Box<dyn Future>>` or `Box<dyn Future>`: tokio's task machinery compiles once per future type. | Spawn through one non-generic helper taking `Pin<Box<dyn Future<Output = T> + Send>>`. |
| `unboxed_async_boundary` | An exported `async fn` or `-> impl Future`, whose state machine each crate awaiting it compiles again. | Return `Pin<Box<dyn Future<Output = T> + Send + '_>>`. |
| `generic_boundary` | An exported function with type or const parameters of its own that it does not erase, or an exported generic struct, enum, or union. | Take a `dyn`, coerce the parameter into one in the body, or only convert the arguments and forward them to one call no own parameter instantiates. |
| `serde_boundary` | A `serde` `Serialize` or `Deserialize` derive on an exported type, whose generic impl each serializer instantiates in every crate that uses it. | Keep serde on a crate-private wire type. |
| `collection_instantiations` | Each distinct concrete `HashMap`, `HashSet`, `BTreeMap`, or `BTreeSet` a crate names past its fourth of that kind, at its first appearance. | Reuse an instantiation, or erase the collection. |
| `async_code` | With `--deny-async`: `async fn`, `async {}`, and `async \|\|`. | `poll_*` functions, or a `Future` with its own state. |
| `impl_future` | With `--deny-async`: a hand-written `-> impl Future`. | A named `Future` type. |

Exported means another crate can name it: a library's (rlib or dylib) item public from its root.
A trait impl's methods answer to their trait, so only the trait's own declaration reports.

## Allowing a violation

Allow a justified one where it is, as stock rustc reads it too: the lints exist only under rust2-lite, which also sets the `rust_lite_lint` cfg.

```rust
#[cfg_attr(rust_lite_lint, allow(rust_lite::generic_boundary, reason = "a builder's thin conversion"))]
pub fn with_name(self, name: impl Into<String>) -> Self { ... }
```

Declare the cfg in the crate's `Cargo.toml`, so a stable build warns of nothing:

```toml
[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ["cfg(rust_lite_lint)"] }
```

## Limits

Only the selected targets, features, and host platform are checked, as with `cargo check`.
A spawn is tokio's by its crate's name, and a derive serde's by its trait's crate, `serde` or `serde_core`.
`collection_instantiations` counts the types a crate names in its bodies and fields, not those its dependencies instantiate on its behalf.
