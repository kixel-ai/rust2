# [S] Refuse vango's mount-namespace tests where the host denies user namespaces

## Goal

`just ci` on a Linux host that denies unprivileged user namespaces (Ubuntu's default `kernel.apparmor_restrict_unprivileged_userns = 1`, where `unshare -Ur true` fails writing `uid_map`) refuses the tests that need them and exits 3 naming them, rather than failing with exit 100. On a host that allows them, they still run and fail loud as today. Found in [#1705](https://github.com/kixel-ai/rust2/pull/1705): on such a host, `vango-cache trace::test::mounted_reads_and_directory_descriptors_name_the_host` and `vango-shim compile::test::artifact_notices_translate_before_eof_even_across_reads` fail with `PermissionDenied`, and `vango-shim::shim incremental_seeds_survive_edits_and_keep_runtime_paths` counts 1 action rather than 2, on `main` as well.

## Plan

- Add a `userns` need to `sh/dispatch.sh`'s `needs` kinds, probed once by `unshare -Ur true`, and declare it on each test that spawns through `vango_cache::Mounts`, so the `vango` lane's recipe leaves them out via `refused`.
- Keep the merge queue's hosts running them: verify the queue's Linux runner allows user namespaces, so the refusal never hides them everywhere.

## Hosts

- linux - needs a host with the AppArmor restriction on to reproduce and one without to verify
