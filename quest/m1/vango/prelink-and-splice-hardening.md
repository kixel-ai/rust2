# [M] Harden libvango-3p prelinking and ELF splice classification

## Goal

Close the concurrency, soundness, and robustness bugs in `vango`'s third-party prelinker (`libvango-3p.so`) and ELF splicer (`splice.rs`, `splice/classify.rs`, `splice/elf.rs`), while removing unconditional incremental directory walks when `--explain` is disabled.

Non-goals: removing `libvango-3p` prelinking or changing unified test binaries, or touching hidden-native-symbol prelink fixes already owned by [vango-prelink-hidden-symbols](/quest/m0/vango-prelink-hidden-symbols.md).

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit): ✅ keep `libvango-3p` prelinking on Linux dev links (after hidden-symbol fixes land) and harden its parallel race and flag parsing alongside ELF splice soundness (rejected: making prelinking opt-in; deleting prelinking).

- **Prelink concurrency & flag parsing (`vango/src/link/prelink.rs`):**
  - Coordinate or lock `prelink::decide()` per `libvango-3p-<hash>` key so concurrent binary/test links never race writing/renaming the same `.so` and `.json` files (`prelink.rs:228-245`).
  - Handle combined and `-Xlinker` linker flag spellings (`-L/path`, `-Wl,-Bstatic,-lfoo`, `-Xlinker ...`) instead of exact-token matching (`prelink.rs:354-427`).
- **Splice AST classification & atomic executable patching (`vango/src/splice/`):**
  - Replace leaf-name-only `EXPRESSION_MACROS` matching (`classify.rs:713-715`) so custom macros shadowing `json!`/`info!`/`vec!` cannot bypass classification.
  - Refuse (instead of merely demoting `One -> Archive`) nested items carrying attribute macros inside edited bodies (`classify.rs:502-506, 701-709`), and detect non-literal `include*!(concat!(...))` / `env!(...)` invocations (`classify.rs:294-302`).
  - Replace fragile positional `args.last_mut()` / truncation assumptions (`exec.rs:857-863`, `splice.rs:555-558`) with explicit named arg editing.
  - Patch executables atomically via copy-and-rename (breaking the hard link to uplifted binaries cleanly) instead of mutating `O_RDWR` in place (`splice/elf.rs:87-125`), eliminating `ETXTBSY` on running binaries and partial-write corruption.
- **Avoid unconditional `--explain` walks:** gate `action.record_seed`'s incremental directory walk (`exec.rs:800`, `explain.rs:248-267`) so builds without `--explain` do not walk incremental directories unnecessarily.
- **Verify:** add regression tests for concurrent prelink builds, shadowed expression macros, nested attribute macros, splicing while a hard-linked binary is executing, and `-Xlinker` / combined `-L` flags.

## Required

- [Keep hidden native symbols reachable when Vango prelinks dependencies](/quest/m0/vango-prelink-hidden-symbols.md) - avoids colliding with PR #1869 on `link/prelink.rs`
