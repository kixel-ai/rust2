# [XS] Enforce declared release policy by default in rust2-release plan

## Goal

Make `rust2-release plan` fail by default whenever any crate's planned level exceeds its declared `[workspace.metadata.release] policy` ceiling (opt-out via `--no-check`, removing opt-in `--check`), so release plans never silently print a policy violation with exit code 0.

Non-goals: adding a policy requirement to workspaces that declare no `policy` table (crates with no applicable crate, group, or `default` policy ceiling still have no ceiling), or changing `--max <LEVEL>` or `rust2-release run`/`verify` behavior.

## Plan

Decided 2026-12-15 (maintainer, `/quest-plan` opt-in audit): ✅ enforce declared `[workspace.metadata.release] policy` ceilings by default in `rust2-release plan`, replacing opt-in `--check` with opt-out `--no-check` (rejected: keeping `--check` opt-in).

- **CLI (`release/src/main.rs`):**
  - Remove `--check` from `rust2-release plan` and add `--no-check`.
  - Default `plan` (including `plan --candidate` and `plan --json`) to checking each crate's planned level against `[workspace.metadata.release] policy` after printing the plan, exiting non-zero on violations unless `--no-check` is passed.
  - Keep `--max <LEVEL>` enforcing a branch-wide ceiling alongside policy (or alone when `--no-check` is passed).
- **Docs, workflows, and tests (`release/README.md`, `release/src/`, `.github/`, `justfile`):**
  - Update [release/README.md](/release/README.md), any repo scripts/workflows invoking `rust2-release plan --check`, and CLI tests in `release/` to cover default policy enforcement, `--no-check` opt-out, `--max`, and workspaces without a `policy` table.
