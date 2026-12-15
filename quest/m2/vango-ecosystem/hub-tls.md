# [S] Add Hub TLS/mTLS and hot-reloaded tokens to vangod

## Goal

Make `vangod --hub` safe for external networks beyond private tailnets by adding optional TLS/mTLS transport and live token reloading without restarting the daemon.

Non-goals: bundling a reverse proxy or ACME client inside `vangod`, or removing existing tailnet `h2c` support.

## Plan

- **Hub transport (`vango-cache/src/daemon/hub.rs`, `remote/hub.rs`, `vangod`):**
  - Add optional TLS / mTLS (`--hub-cert`, `--hub-key`, `--hub-ca`, client `--remote-ca`) alongside existing private-network `h2c` so hubs can run safely over untrusted networks.
- **Live token rotation (`vangod/src/main.rs:135`, `daemon/hub.rs`):**
  - Reload `--hub-tokens` on file change / SIGHUP instead of loading only at startup so operators can rotate or revoke tokens without restarting the Hub and dropping active leases or upload queues.
- **Verify:** integration tests covering TLS/mTLS Hub handshake (including untrusted client rejection) and live token revocation/addition without daemon restart.

## Required

- [Harden vangod namespace isolation, OIDC policy, and trace/report soundness](/quest/m0/vango-cache/security-and-namespaces.md) - builds on the hardened OIDC and namespace policy
