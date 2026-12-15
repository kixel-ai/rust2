# [M] Add Hub TLS, hot-reloaded tokens, and nextest-class test runner ergonomics

## Goal

Make `vangod --hub` safe for external networks beyond private tailnets (TLS/mTLS and hot-reloaded tokens) and close the key `cargo-nextest` runner gaps in `vango test` (filterset expressions, retries, CI partitioning, and replacing deprecated libtest `--logfile` parsing) so external teams and large suites (`tokio`, `quinn`) can adopt `vango` cleanly.

Non-goals: bundling a reverse proxy or ACME client inside `vangod`, or duplicating `nextest`'s TOML config file format.

## Plan

- **Hub transport & token hygiene (`vango-cache/src/daemon/hub.rs`, `remote/hub.rs`, `vangod`):**
  - Add optional TLS / mTLS (`--hub-cert`, `--hub-key`, `--hub-ca`, client `--remote-ca`) alongside existing tailnet `h2c` so hubs can run safely over untrusted networks.
  - Reload `--hub-tokens` on file change / SIGHUP instead of requiring a daemon restart to rotate or revoke tokens (`vangod/src/main.rs:135`).
- **`nextest`-class test runner capabilities (`vango/src/harness/`):**
  - Replace reliance on deprecated libtest `--logfile` unstructured text parsing (`harness/batch.rs:362, 389-433`) with a durable structured boundary protocol (or libtest JSON where available, falling back cleanly without brittle warning-prefix stripping).
  - Add filterset expressions (`-E`), opt-in `--retries <N>` for flaky external suites, CI partitioning (`--partition count:M/N` and `hash:M/N`), and slow-test warnings distinct from hard `--timeout` termination.
- **Verify:** integration tests covering TLS/mTLS Hub handshake, live token revocation without daemon restart, filterset/retry/partition parity against `cargo nextest`, and clean handling of large multi-target suites.

## Required

- [Harden vangod namespace isolation, OIDC policy, and trace/report soundness](/quest/m0/vango-cache/security-and-namespaces.md) - builds on the hardened OIDC and namespace policy
- [Parallelize vango test targets, fix verdict env keys, and add --host mode](/quest/m1/vango/parallel-tests-and-verdicts.md) - builds on the parallel cross-target scheduler
