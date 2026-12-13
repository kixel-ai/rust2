# [S] Refuse vango's mount-namespace tests on hosts that restrict user namespaces

## Goal

On a Linux host with `kernel.apparmor_restrict_unprivileged_userns = 1` (Ubuntu's default since 24.04), `just ci` fails rather than refusing the tests that need an unprivileged user and mount namespace: `vango-cache` `trace::test::mounted_reads_and_directory_descriptors_name_the_host`, `vango-shim` `compile::test::artifact_notices_translate_before_eof_even_across_reads` (both `EPERM` from `Mounts::probe`/spawn), and `vango-shim` `incremental_seeds_survive_edits_and_keep_runtime_paths`, found in [PR #1751](https://github.com/kixel-ai/rust2/pull/1751). Such a host should refuse them by name with exit 3, as `sh/dispatch.sh` refuses other tests a host can't run, so the PR's other checks still run there and the merge queue runs these.

## Plan

- Declare the tests beside the `vango` lane with a `needs` whose probe is an unprivileged user namespace (`unshare -Ur true`), extending `needs` with a probe kind if a command on `PATH` or a variable cannot express it, and leave them out of the nextest run where it fails.
