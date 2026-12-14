# rust2-lite

Lints a workspace's crates for the patterns that multiply their compile CPU, as rustc lints with source spans, so a crate keeps the cost out once it has cut it.

```bash
nix run github:kixel-ai/rust2#lite                                      # in the workspace, from its own dev shell
just driver lite -- -p moq-relay                                        # the packages to lint, as for cargo check
just driver lite --deny-async -- -p moq-net --no-default-features      # a poll-first core crate
just driver lite --profile -- -p moq-relay                              # rank what multiplies its codegen
```

It runs `cargo check` (`cargo build` for `--profile`) on the workspace (`--workspace` unless cargo args after `--` select packages), with `$CARGO` or else the first `cargo` on `PATH` (its own nightly's if none) and its own nightly as rustc, as its own pass apart from the workspace's builds, in `target/rust2-lite`.
It lints the selected packages' crates, if they are workspace members, but not their test targets.
Dependencies outside the workspace, build scripts, and test targets compile as rustc would, through the compiler cache in `RUSTC_WRAPPER`, if any, such as the one a Cargo shim like mbx's sets.
Unselected workspace members compile unlinted and uncached, recording the selection, so a later run that selects them lints them.
Each violation prints as a warning, so every crate that depends on one still checks, then on stdout as `<file>:<line>:<column>: rust_lite::<lint>`, and the run fails on any.
Cargo replays a crate's reports from its last check while the crate, the mode, the manifest path and cargo args, and rust2-lite's own build are unchanged.

## Lints

All are deny-level `rust_lite::` tool lints.

| Lint | Reports | Instead |
| --- | --- | --- |
| `unboxed_spawn` | A `tokio` `spawn`, `spawn_local`, or `JoinSet`/`Handle`/`LocalSet` spawn of a future that is not `Pin<Box<dyn Future>>` or `Box<dyn Future>`: tokio's task machinery compiles once per future type. | Spawn through one non-generic helper taking `Pin<Box<dyn Future<Output = T> + Send>>`. |
| `unboxed_async_boundary` | An exported `async fn` or `-> impl Future`, whose state machine each crate awaiting it compiles again. | Return `Pin<Box<dyn Future<Output = T> + Send + '_>>`. |
| `generic_boundary` | An exported function with type or const parameters of its own that it does not erase, or an exported generic struct, enum, or union. | Take a `dyn`, coerce the parameter into one in the body, or only convert the arguments and forward them to one call no own parameter instantiates. |
| `async_code` | With `--deny-async`: `async fn`, `async {}`, and `async \|\|`. | `poll_*` functions, or a `Future` with its own state. |
| `impl_future` | With `--deny-async`: a hand-written `-> impl Future`. | A named `Future` type. |

Exported means another crate can name it: a library's (rlib or dylib) item public from its root.
A trait impl's methods answer to their trait, so only the trait's own declaration reports.

## Profile

`--profile` lints nothing.
It runs `cargo build` rather than `cargo check`, in the same target directory, and reports what the selected crates monomorphize as rustc collects it for their codegen, so a cut targets what costs the most:

- profiled crates (a binary as `<name> (bin)`), by MIR statements, with those of generic and async code apart;
- the crates defining that generic and async code, such as `tokio` or `serde`;
- the top generic functions and async state machines, each with its MIR statements over every instance (a proxy for the LLVM IR it emits and the CPU optimizing it costs), instances, largest state in bytes for an async body, definition as `file:line:col`, the crates instantiating it, and its call sites in workspace code with the instances each compiles. Drop glue is charged to the type dropped.
- where its rule reports it, the `rust_lite` lint whose fix removes the cost: `generic_boundary` or `unboxed_async_boundary` for a function, or the async body of one, that a profiled library exports and another crate instantiates, and `unboxed_spawn` for tokio's spawns.

`--json` prints every row instead, for scripts and `bench/build`.
Cargo replays a fresh crate's profile, as it does lint reports.
The counts are a debug build's, which shares a dependency's instances, as `-Zshare-generics` does by default without optimization, while a release build compiles them again.
Test targets are not profiled.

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
A spawn is tokio's by its crate's name.
