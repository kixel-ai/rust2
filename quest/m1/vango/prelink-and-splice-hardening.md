# [M] Harden libvango-3p prelinking and ELF splice classification

## Goal

Close the concurrency, soundness, and robustness bugs in `vango`'s third-party prelinker (`libvango-3p.so`) and ELF splicer (`splice.rs`, `splice/classify.rs`, `splice/elf.rs`), building on merged hidden-symbol support ([PR #1869](https://github.com/kixel-ai/rust2/pull/1869)), and remove unnecessary incremental directory walks during builds without losing saved `vango explain --last` seed evidence.

Non-goals: removing `libvango-3p` prelinking or modifying unified test binaries.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit): ✅ keep `libvango-3p` prelinking on Linux dev links (building on merged [PR #1869](https://github.com/kixel-ai/rust2/pull/1869)) and harden its parallel race and flag parsing alongside ELF splice soundness (rejected: making prelinking opt-in; deleting prelinking).

- **Prelink concurrency & flag parsing (`vango/src/link/prelink.rs`):**
  - Coordinate or lock `prelink::decide()` per `libvango-3p-<hash>` key so concurrent binary/test links never race writing/renaming the same `.so` and `.json` files (`prelink.rs:228-245`).
  - Handle combined and `-Xlinker` linker flag spellings (`-L/path`, `-Wl,-Bstatic,-lfoo`, `-Xlinker ...`) instead of exact-token matching (`prelink.rs:354-427`).
- **Splice AST classification & safe executable patching (`vango/src/splice/`):**
  - Replace leaf-name-only `EXPRESSION_MACROS` matching (`classify.rs:713-715`) so custom macros shadowing `json!`/`info!`/`vec!` cannot bypass classification.
  - Refuse (instead of merely demoting `One -> Archive`) nested items carrying attribute macros inside edited bodies (`classify.rs:502-506, 701-709`), and detect non-literal `include*!(concat!(...))` / `env!(...)` invocations (`classify.rs:294-302`).
  - Replace fragile positional `args.last_mut()` / truncation assumptions (`exec.rs:857-863`, `splice.rs:555-558`) with explicit named arg editing.
  - Handle `ETXTBSY` and partial-write corruption cleanly in `splice/elf.rs:87-125` (preferring reflink copy-and-rename where supported, falling back safely without leaving half-written executables; `exec.rs:273-289, 1402-1408` already re-links the uplifted binary via `uplift()`).
- **Avoid full incremental directory walks for trace metadata:** replace `action.record_seed`'s unconditional full incremental directory walk (`exec.rs:800`, `explain.rs:248-267`) with a cheap seed-availability check from the existing incremental lookup so saved `vango explain --last` traces retain seed evidence without walking the directory on every miss.
- **Verify:** add regression tests for concurrent prelink builds, shadowed expression macros, nested attribute macros, splicing while a hard-linked binary is executing, `-Xlinker` / combined `-L` flags, and `vango explain --last` seed reporting.
