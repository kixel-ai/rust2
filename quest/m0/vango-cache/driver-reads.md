# [L] Trace compiler configuration for script probes and preprocessing

## Goal

A changed compiler configuration invalidates a script replay even with explicit Cargo input directives. Unchanged, completely observed inputs still hit.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Fix correctness now in shared `vango-exec` independently of the cold-build work. Keep probes local.

Reproduce both `CC --version` and `CC -E probe.c` with a wrapper reading `config`, an include-free source, explicit `rerun-if-changed=probe.c` and a cleared `OUT_DIR`. In `cc.rs` distinguish these invocations from a complete dependency list. In `script.rs` retain driver reads and failed lookups from the trace even when the script declares inputs. Preserve mutation checks. Incomplete, unsupported or untraceable observations must prevent publication and replay.

Invalidate previous unsafe script discoveries and results in both the shim and Vango, including remote restores. Compare generated values with uncached builds on cold, unchanged, changed, missing and newly created configuration. Seed an old entry and prove it cannot hit. Keep the independent optimization’s compiler broker out of this change.

## Closes

- [#1911](https://github.com/kixel-ai/rust2/issues/1911)

## Related

- [Cold build overhead](/quest/m0/vango-cache/cold-overhead.md) - optimizes the same executor independently
