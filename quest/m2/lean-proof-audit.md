# [M] Add an automated Lean proof-boundary auditor to rust2-lean

## Goal

Add a first-class `--audit` mode to `rust2-lean` that mechanically verifies Lean proof modules against a freshly compiled translation directory (enforcing kernel replay regardless of source options, standard axioms only, zero `sorry`, zero `native_decide`, zero `@[implemented_by]`/`@[extern]`/`@[csimp]` overrides, zero `Lean.*`/`Lake.*` imports, no shadowing of translated symbols, and pure override-free local statement-cone definitions), wire `kio.sh` and `moq.sh` to run it, and cover every rejected loophole with negative tests. Non-goals: mandatory spec/proof file splitting, OS sandboxing (`bwrap`/Landlock), external Lean kernel replay (`nanoda`/`con-ron`), Receipt v3 provenance manifests, or deep MIR embedding.

## Plan

Decided 2026-12-08 (maintainer, `/quest-plan` adapting ideas from `google/anneal`):

- ✅ Add automated Lean proof-boundary auditing alongside admitted-subset differential fuzzing ([lean-diff-fuzz](/quest/m2/lean-diff-fuzz.md)) in `m2`, dropping Anneal's deep MIR embedding, OS sandboxing, external kernel replay, Rust-syntax spec lowering (`anneal-spec`), reflective arithmetic certificates (`LinCert`), manual TOML guard-mutation shards (`driver/lean/tests/fixture/census.txt` already pins refusal spans), bundled skills, and custom Lean LSP (`lean-lsp-mcp` exists upstream) (rejected: proof auditor only; differential fuzzer only; drop).
- ✅ Expose proof auditing as a first-class CLI mode on `rust2-lean` so `kio.sh`, `moq.sh`, and downstream `kio`/`moq` CI share one built-in check instead of duplicating scripts (rejected: internal script under `driver/lean/compare/` only).
- ✅ Keep single-file proofs like `Ranked.lean` and audit their statement cone and translated-symbol shadowing instead of forcing a mandatory `*Spec.lean` / `*Proof.lean` split (rejected: mandatory spec/proof file split).

Implementation:

- **CLI (`driver/lean/src/cli.rs`)**:
  - Add `--audit <proof.lean> --in <dir> [--theorem <name>...]` as a third mutually exclusive mode beside `--out` and `--census` (no `cargo`/`rustc` invocation or `--start-from` needed; requires `lean` on `PATH`).
  - When `--theorem` is omitted, audit every non-private `theorem` declared in `<proof.lean>` and fail if there are none. When `--theorem` is passed, require every named theorem to exist in `<proof.lean>`.
  - Compile `Rust.lean`, the translated crate `.lean` modules from `--in <dir>`, and `<proof.lean>` (with `-DwarningAsError=true`) on an isolated module search path in a temporary directory, ignoring ambient `LEAN_PATH` and any pre-existing `.olean` files in `--in <dir>` (or reusing cached `.olean`s only when validated against the exact `.lean` source and import hashes) so stale `.olean` files can never certify a modified translation. Run the embedded auditor (`driver/lean/lean/Audit.lean`, embedded via `include_str!` like `Rust.lean`) over the freshly compiled environment.
- **Auditor (`driver/lean/lean/Audit.lean`)**:
  - **Pre-elaboration header check**: parse `<proof.lean>` (and any local helper modules it imports outside `Init`, `Std`, `Rust`, and `--in <dir>`'s translated modules) via `Lean.Parser.parseHeader` before compiling or loading `.olean`s. Reject `Lean.*`, `Lake.*`, and `Std.Lean.*` imports, `import all`, and `meta import` (except Lean's implicit prelude if present).
  - **Kernel replay**: replay every declaration added by `<proof.lean>` and its local helper modules through Lean's kernel (`Environment.replay`), so source options such as `set_option debug.skipKernelTC true` can never smuggle an unchecked declaration past `-DwarningAsError=true` and `Lean.collectAxioms`.
  - **Axiom closure**: for every audited theorem, verify `Lean.collectAxioms` is a subset of `{propext, Classical.choice, Quot.sound}` (rejecting `sorryAx`, custom `axiom`, and `native_decide`'s `Lean.ofReduceBool`/`Lean.trustCompiler`).
  - **Overrides and unsafe/partial defs**: reject any declaration in `<proof.lean>` or its local helper modules tagged with `@[implemented_by]`, `@[extern]`, or `@[csimp]`, or any `unsafe`/`partial` declaration reachable in an audited theorem's statement cone.
  - **Translated-symbol shadowing**: collect declarations exported by `Rust` and the translated crate modules in `--in <dir>`. Opening a translated namespace to define new helper names (as `Ranked.lean` opens `kio_pure_machine.warm_settle` and `DeadHop.lean` opens `moq_net.route.relay`) is allowed; reject any declaration in `<proof.lean>` or its local helper modules that shares an exact name or a short-name collision inside the same namespace with a translated declaration, or defines a top-level declaration with the same name as a translated crate root (such as `def kio_pure_machine`), and verify every translated symbol in each audited theorem's statement resolves to its translated module.
  - **Statement-cone reporting**: walk each audited theorem's type to collect local non-sysroot, non-`Rust`, non-translated definitions it references (such as `Numbered` and `Routed` in `Ranked.lean`), verify each is total and override-free, and print the audited theorems and their local statement-cone definitions on stdout.
- **Comparison scripts, tests, and docs**:
  - Wire `driver/lean/compare/kio.sh` (`Ranked.lean`) and `driver/lean/compare/moq.sh` (`DeadHop.lean`) to run `rust2-lean --audit`, replacing the manual `#guard_msgs in #print axioms` tail checks once `--audit` enforces them.
  - Add negative-control tests (run in `driver/lean/compare/fixture.sh` under the Lean shell, plus CLI argument tests in `driver/lean/tests/translate.rs`) confirming `--audit` rejects `sorry`, custom `axiom`, `native_decide`, `set_option debug.skipKernelTC true` with an unchecked proof, `@[implemented_by]`, `@[extern]`, `@[csimp]`, `import Lean`, stale `.olean` files left beside a modified `.lean` in `--in`, translated-symbol shadowing, empty theorem lists, and missing `--theorem` names.
  - Document `--audit` in `driver/lean/README.md`.

Public API: adds `rust2-lean --audit <proof.lean> --in <dir> [--theorem <name>...]` CLI mode. Wire: none.

## Related

- [Fuzz rust2-lean's admitted subset differentially against native rustc](/quest/m2/lean-diff-fuzz.md) - sibling soundness quest from the same `google/anneal` review
