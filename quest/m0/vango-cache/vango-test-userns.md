# [S] Refuse vango's mount-namespace tests on hosts without user namespaces

## Goal

On a Linux host that forbids unprivileged user namespaces (such as Ubuntu's AppArmor
`kernel.apparmor_restrict_unprivileged_userns=1`, where `unshare -Ur true` fails with `EPERM`),
`just ci` runs every other `vango` test and refuses the ones that need `vango_cache::Mounts`,
naming them last and exiting 3, rather than failing with exit 100. Hosts that allow the namespaces
still run them.

## Plan

- The tests: `vango-cache` `trace::test::mounted_reads_and_directory_descriptors_name_the_host`,
  `vango-shim` `compile::test::artifact_notices_translate_before_eof_even_across_reads` (both
  unwrap `Mounts::probe`), and `vango-shim` `incremental_seeds_survive_edits_and_keep_runtime_paths`
  (its seeds silently skip when `probe` fails in `compile/seed.rs`).
- Add a `userns` kind to `sh/dispatch.sh`'s `needs`/`refusal`, probed once, declare the three tests
  under `test_vango`, and have `sh/dispatch.sh refused LANE` print the ready nextest filterset that
  `ffi/justfile`'s `test` recipe now builds inline in bash, so it and xtask's `vango test`
  (`xtask/src/project.rs`, which calls nextest directly) both pass it through instead of each
  building one.

Found in [PR #1709](https://github.com/kixel-ai/rust2/pull/1709).
