# [XS] Run vango-cache's privileged system tests in a hosted nightly job

## Goal

Run `vango-cache`'s two privileged `#[ignore]`d system tests (`daemon::test::system::system_sockets_enforce_peer_roles` and `daemon::test::system::nix_sandbox_clients_trust_the_mounted_socket` in `vango/crates/vango-cache/src/daemon/test/system.rs`) automatically in a dedicated GitHub-hosted `ubuntu-24.04` job in `.github/workflows/nightly.yml`, wired into the `report` job so regressions in Linux peer-role isolation or Nix sandbox socket trust fail loudly and open the nightly failure issue with the tested commit SHA.

Non-goals: running candidate-built binaries with `sudo` on the self-hosted merge-queue runners, giving the nightly job secrets or remote cache write credentials, or replacing the unprivileged role-matrix unit tests that already run in `just ci`.

## Plan

Added by [PR #1571](https://github.com/kixel-ai/rust2/pull/1571), which landed the tests as `#[ignore]` because they need `root` (and the second needs a sandboxed multi-user Nix daemon with a `nixbld` group).

Decided 2026-12-11 (maintainer triage of [#1590](https://github.com/kixel-ai/rust2/issues/1590)):
- ✅ Run both tests in a dedicated GitHub-hosted `ubuntu-24.04` job in `.github/workflows/nightly.yml` (disposable VM, `permissions: contents: read`, no secrets, no `setup-mbx` or cache writes, real multi-user Nix daemon via `./.github/actions/nix`) (rejected: running a PR-built test binary under `sudo` on the shared self-hosted merge-queue runner, because a narrow test-name argument list is not a trust boundary for untrusted build output).

Implementation:
- Add a dedicated job (e.g. `vango-system`) to `.github/workflows/nightly.yml` running on `ubuntu-24.04` with `permissions: contents: read`, `actions/checkout` (`persist-credentials: false`, pinned SHA matching sibling jobs), `./.github/actions/nix` (which installs multi-user Nix with `determinate: false` and the `nixbld` group), and no `id-token`, secrets, or `setup-mbx` step.
- Verify prerequisites fail loudly rather than skipping silently: confirm `/etc/group` contains `nixbld`, multi-user `nix-daemon` with sandboxing is active, and the built test executable exists.
- Build the `vango-cache` library test binary unprivileged inside `nix develop` (`cargo test --manifest-path vango/Cargo.toml --locked -p vango-cache --lib --no-run --message-format=json`), extract its executable path, and run only the two exact tests under `sudo` with `PATH` preserved (so `nix` and `ldd` resolve inside the test):
  - `sudo env PATH="$PATH" "$BIN" --exact daemon::test::system::system_sockets_enforce_peer_roles --ignored --nocapture`
  - `sudo env PATH="$PATH" "$BIN" --exact daemon::test::system::nix_sandbox_clients_trust_the_mounted_socket --ignored --nocapture`
- Assert each invocation actually executes and passes 1 test (`1 passed; 0 failed; 0 ignored`), so a test rename cannot turn the job vacuously green. Both tests already assert both positive reads and denied-role controls (`system_peer`'s cross-namespace/cross-role refusals and `nix_sandbox_peer`'s `Error::Refused(_)` on `commit()`).
- Add the new job to `report`'s `needs` list in `.github/workflows/nightly.yml` so scheduled failures report the failing commit SHA and run URL automatically.
- Verify `.github/workflows/nightly.yml` passes `actionlint` (`just check`) and run a `workflow_dispatch` test run (or local root + Nix sandbox verification if available) confirming both tests execute and pass on `ubuntu-24.04`.

## Closes

- [#1590](https://github.com/kixel-ai/rust2/issues/1590)
