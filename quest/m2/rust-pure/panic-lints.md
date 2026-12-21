# [L] Make rust2-pure's panic check real lints

## Goal

`deny(rust_pure::panic)` on a crate, module, item or expression guarantees that the code it covers cannot panic. Each problem is reported once, at the nearest line the crate owns, and `expect` or `allow` with a reason accepts one there. It replaces `rust_pure::no_panic`.

Non-goals: converting `pure`, `no_alloc` and `no_lock`, and value analysis.

## Plan

```rust
#![cfg_attr(rust_pure, deny(rust_pure::panic))]
#![cfg_attr(rust_pure, allow(rust_pure::capacity, reason = "inputs are bounded by the frame limit"))]

fn lookup(table: &[u8], tag: u8) -> u8 {
    #[cfg_attr(rust_pure, expect(rust_pure::bounds, reason = "every table has 256 entries"))]
    let kind = table[tag as usize];
    kind
}
```

- **Lints:** `bounds`, `slice`, `overflow`, `division`, `unwrap`, `explicit`, `capacity`, and `unproven` for a call the driver cannot follow (`dyn`, a function pointer, an import). Declare them with `declare_tool_lint!` and the `panic` group with `register_group`, as [rust2-lite](/nightly/driver/lite/README.md) declares its own. They replace `Trap` in `proof.rs`.
- **What a site is:** an assertion in the crate's own MIR, or a call or drop there that can reach a panic outside the crate. A call to a local function that promises nothing is also a site. If that function is denied too, its own sites report instead.
- **Levels:** take each site's level from its MIR source scope's `lint_root`, which reaches statements and expressions. By default every lint denies whatever the public API reaches, as today. `--annotated-only` checks only code under an explicit `deny` or `forbid`.
- **Accepting a site:** `allow` and `expect` need a reason, as audits do now, and callers then trust the site. `--verbose` lists them. An `expect` that nothing matches fails, as in rustc. For that, emit from a late lint pass: rustc checks expectations before `after_analysis`, where the driver reports today.
- **Dependencies:** rustc drops lint levels from metadata. Record accepted sites per body in a sidecar, as the linear check does (`nightly/driver/pure/src/linear.rs:579`).
- **LLVM:** keep the `-O3` pass. When it finds no surviving panic in a function, it clears that function's sites before any lint fires, so an `expect` there is then unfulfilled. `--verbose` says which proof cleared each.
- **Output:** one diagnostic per site, with the shortest chain and a fix where one exists (`get`, `checked_add`, `try_reserve`). This bounds output by sites rather than by public functions times paths, which wrote 106 GiB on moq-net. Have the CLI read lint codes rather than match message text (`nightly/driver/pure/src/lib.rs:187`).
- **Breaking:** `no_panic` is removed. Only this repository's fixtures use it.
- **Verify** with fixtures for each lint at crate, module, function, statement and expression level, nested `allow` under `deny`, an unfulfilled `expect`, an accepted site in a dependency, and a denied caller of an unpromising local function. Then run all of moq-net with `--allow-impure` and record the output size, the time and the count of each lint.

## Closes

- [#2075](https://github.com/kixel-ai/rust2/issues/2075)

## Related

- [rust2-pure trusts definitions, not names](/quest/m2/rust-pure/trusted-names.md) - removes false reports for every freed `Vec`
