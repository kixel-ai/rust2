# [L] Preserve a single owner of unbundled native state

## Goal

A Vango dev link and Cargo share the same native state across library and executable calls, including after edits and cache restores.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Treat an unproven `static:-bundle` owner and its dependents as static. A successful stub link cannot establish single ownership.

Extend `native_link::hidden_bundled` in `vango/crates/vango/tests/build.rs` to also link the hidden incrementing function through an external archive. Reproduce the split state (2 instead of Cargo’s 3) before the fix. [The original prelink optimization](https://github.com/kixel-ai/rust2/pull/1730) can extract members twice. [The bundled-symbol fix](https://github.com/kixel-ai/rust2/pull/1869) inspects the rlib alone.

Trace native ownership from dependency metadata and build-script directives to the actual `-L` and `-l` inputs. Exclude uncertain owners and propagate the exclusion through `link/prelink.rs` before forming the group. Refuse an ambiguous group. Invalidate previous group decisions and any enclosing cached link that could restore them. Compare cold, warm, edited and restored executables and tests with Cargo, including a known-safe group that must still prelink with LLD. Document both exclusions in `vango/README.md`.

## Hosts

- linux - GNU ELF prelink with LLD

## Closes

- [#1870](https://github.com/kixel-ai/rust2/issues/1870)
