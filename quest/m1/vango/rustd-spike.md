# [S] Spike DioxusLabs/rustd on moq-relay, kla, and rust2

## Goal

Evaluate [DioxusLabs/rustd](https://github.com/DioxusLabs/rustd) (MIT/Apache-2.0 open-source persistent cross-worktree `rust-analyzer` compiler daemon with per-function Cranelift/LLVM compilation, S3/disk function store, and ELF/Mach-O/PE binary splicing) directly on `moq-relay`, `kla`, and `rust2`, measure edit-to-run and edit-to-test-verdict CPU/wall time against warm Cargo, and audit `crates/rustd/src/splice.rs` for direct MIT/Apache-2.0 reuse inside `vango`.

Non-goals: adopting a toolchain fork permanently before measuring parity and maintenance cost; replacing `rustc` for CI merge gates (`rustd` has no borrow checker).

## Plan

- **Why spike `rustd` now (zero `Required` blockers, can start immediately):**
  - Closed-source Blaze stopped shipping Linux x86-64 archives and failed on `moq-relay` with 183 errors ([bench/build/README.md](/bench/build/README.md#blaze-before-its-rename)); its superseded warm-edit quest was retired on 2026-12-10 in favor of this spike and `vango`.
  - `DioxusLabs/rustd` is open-source (MIT/Apache-2.0), ships Linux x86-64 and AArch64 binaries, already builds and tests real large Rust projects (`ripgrep`, `fd`, `nushell`, `ruff`, OpenAI Codex CLI), supports `cargo rustd test`, shares one database across Git worktrees, and reports `0.05s` daemon edit-to-linked `ripgrep` and `10.6x` speedup on 200-crate workspace hub edits (`6.33s -> 0.60s`).
- **Empirical benchmark on our real corpora:**
  - Install or build `rustd` in `.tmp/` (at its pinned Rust `1.99.0` toolchain via Nix or rustup in `.tmp/`) and test three targets:
    1. `kla` (4,457 LOC, stable workspace): measure first build, warm edit-to-test-verdict, cross-worktree reuse across 2 worktrees, and exact pass/fail parity against `cargo test`.
    2. `moq-relay` / `moq-net` (at `bench/build/corpus.toml`'s pinned `moq` revision): test `cargo rustd build -p moq-relay` and `edit-sync` / `edit-async` body edits through `bench/build/moq-relay.sh`. Record exact refusal reasons if any macro, trait, or ABI construct fails (note `rustd` refuses visibly rather than falling back silently).
    3. `rust2-ir` / `rust2-ffi` (if compatible with `1.99.0` or on stable crates like `rust2-release`): measure build/test parity and warm edit CPU (including daemon CPU).
- **Code audit for `vango` reuse (`crates/rustd/src/splice.rs` and `outline.rs`):**
  - Audit `crates/rustd/src/splice.rs` (ELF x86-64/AArch64, Mach-O arm64, PE x86-64, DWARF 4 rewriting, `.eh_frame_hdr` unwind search table extension) and `outline.rs` (body-only edit classifier) for clean MIT/Apache-2.0 reuse or adaptation inside [elf-splicing](/quest/m2/vango-elf-splicing.md).
  - Audit `rustd`'s persistent cross-worktree Salsa database + per-function store (`store.rs`, `fragment.rs`, `home.rs`) to inform [mir-vm's persistent frontend spike](/quest/m2/mir-vm/persistent-frontend.md) so we do not duplicate a `ra_ap_*` daemon spike from scratch.
- **Deliverable:** record all measured numbers, refusal lists, and a concrete adopt / borrow-splicer-only / drop recommendation in [bench/build/README.md](/bench/build/README.md), and update [vango-elf-splicing.md](/quest/m2/vango-elf-splicing.md) and [persistent-frontend.md](/quest/m2/mir-vm/persistent-frontend.md) with the verdict.

## Hosts

- linux - `cargo rustd` has never been built or run on Windows, and [the build-speed benchmark](/bench/build/README.md) runs in a Linux Nix dev shell that reads perf counters.

## Related

- [ELF CGU and surgical overlay splicing and early cutoff in vango](/quest/m2/vango-elf-splicing.md) - primary consumer of `rustd`'s `splice.rs` / `outline.rs` audit
- [Spike persistent frontend daemon to break cold rustc floor](/quest/m2/mir-vm/persistent-frontend.md) - consumes `rustd`'s cross-worktree Salsa daemon measurements
