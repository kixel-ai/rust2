# rust2-pure static checks

## Goal

Extend [rust2-pure](/nightly/driver/pure/README.md) with low-friction, stock-Rust static checks inspired by `anthropics/rattle` that directly serve `moq-net`, `kuic`, and `rind` without requiring a new language, proof assistant, or `rustc` fork: type-level linear ("must-consume") enforcement and a measured default LLVM-O3 `no_panic` pilot on `moq-net`, `kuic`, and `rind` decoders before committing to precondition machinery.

Non-goals: deductive theorem proving or inline assembly refinement (already handled in `kixel-ai/rind`), a committed audit lockfile (dropped—rely on explicit `allow(rust_pure::..., reason = "...")` lines in Git diffs/grep and `rust2-pure --verbose`), static lock-ordering checks (dropped for high MIR dataflow complexity without a concrete consumer bug; `klaw` covers concurrency models), or changing `rustc`.

## Plan

Decided 2026-12-18 (maintainer, `/quest-plan`, round-1 review, and `quest advise`):
- ✅ Keep each extension as an independent, parallelizable quest on stock `rust2-pure` without adding solver dependencies (rejected: bundling into one PR; adding static lock-level deadlock checking; introducing Z3/SMT over MIR).
- ✅ Drop the trusted-boundary audit lockfile (`audit-lock.md`): reached `allow(rust_pure::...)` boundaries vary across the full `(target, features, cfgs, profile, packages, effect-flags)` matrix, while explicit `allow(rust_pure::..., reason = "...")` annotations are already loud in source diffs and `rust2-pure --verbose` (rejected: per-target-triple lockfile; full cfg-matrix lockfile; cfg-agnostic AST mirror).
- ✅ Keep `#[cfg_attr(rust_pure, ...)]` + `check-cfg = ["cfg(rust_pure)"]` as the long-term attribute API on stock stable Rust: stable `rustc` hard-errors on unregistered tool attributes (`register_tool` is nightly-only) and warns/errors on `#[allow(rust_pure::...)]`, whereas a proc-macro crate would force a Cargo dependency, host proc-macro compile CPU on consumers, and custom `allow` syntax for minimal agent ergonomics gain (rejected: no-op proc-macro attribute crate).
- ✅ Replace the speculative `rust_pure::requires` build quest with an `[S]` default LLVM-O3 decoder pilot first, since the existing pilot in [nightly/driver/pure/README.md](/nightly/driver/pure/README.md#L203-L209) ran with `--no-llvm-proof` (rejected: building `requires` before measuring surviving LLVM-O3 traps; dropping precondition investigation entirely).
