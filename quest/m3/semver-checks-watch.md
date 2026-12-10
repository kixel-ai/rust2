# [XS] Watch upstream cargo-semver-checks for new minor and additive lints

## Goal

Periodically review new upstream `cargo-semver-checks` releases for newly added `minor`/additive API lints so [rust2-release](/release/README.md) can adopt upstream coverage and retire any local rustdoc addition checks that upstream fully subsumes.

Non-goals: forking `cargo-semver-checks`, or deleting a local rustdoc addition check before fixture tests prove upstream parity.

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`): ✅ keep `cargo-semver-checks` unforked and schedule a recurring quarterly watch in `m3` so `rust2-release` adopts new upstream `minor` lints as they ship and trims redundant local checks (rejected: forking `cargo-semver-checks`; one-off check with no follow-up).

- **Baseline (2026-12-07):** `cargo-semver-checks 0.51.0` ships 58 `minor` lints (`--release-type patch`), missing free `pub fn`, `pub trait`, `pub type`, `pub mod`, declarative/proc macros, non-auto trait impls, new variants/fields on `#[non_exhaustive]` types, and new public Cargo features.
- **What each run checks:**
  - Upstream `cargo-semver-checks` release notes and `cargo semver-checks --list` since the last checked version, focusing on newly added `minor` lints and rustdoc JSON / feature-check capabilities.
  - Compare new upstream lints against [`release/src/surface.rs`](/release/src/surface.rs)'s rustdoc public-API surface diff and `release/src/api.rs`'s Cargo feature-addition check. `rust2-release` passes rustdoc JSON alone, so upstream reads no lint configuration and its allow-level minor lints (`function_added`, `inherent_method_added`, `function_now_const`, ...) never fire: an upstream lint retires a local check only once it fires at its default level.
- **What each run delivers and carries forward:**
  - When upstream covers a gap cleanly (once the Nix dev shell/package ships that version), either adopt it and delete the subsumed local check (with fixture tests proving parity) or file a follow-up issue if adopting it needs a separate PR; record the checked `cargo-semver-checks` version and date in the PR body.
  - **Next run & gating:** create the next run in `quest/m3/semver-checks-watch.md` in the same PR with `## Scheduled` set 3 months forward from the completion date, carrying forward the last-checked `cargo-semver-checks` version in `## Plan`.
  - **When recurrence ends:** stop rescheduling once upstream `cargo-semver-checks` covers the full public Rust API addition surface (letting `rust2-release` delete its local rustdoc addition diff) or if `rust2-release` replaces `cargo-semver-checks` outright.

## Scheduled

- 2027-03-07 - first quarterly check, 3 months after the 2026-12-07 baseline (`cargo-semver-checks 0.51.0`)
