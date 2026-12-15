# [M] Harden vangod namespace isolation, OIDC policy, and trace/report soundness

## Goal

Close the trust-boundary and soundness holes in `vangod`, `vango-cache`, and `vango-shim` before deploying the shared Hub onto `nixos`: keep `agent/<uid>` writes strictly local-only while allowing agents and single-user workstations to read `public`/`private` CI caches, require explicit repo/workflow scoping for GitHub OIDC writes, treat `O_RDWR` external opens and metadata mutations as uncacheable in seccomp tracing, and lock concurrent report appends in `vango-shim`.

Non-goals: adding TLS/mTLS or hot-reloaded Hub tokens (tracked in [Hub TLS and nextest runner](/quest/m2/vango-ecosystem/hub-tls-and-nextest.md)), or deploying `vangod` to fleet hosts in `kixel-ai/dotfiles`.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit): ✅ keep `agent/<uid>` writes local-only and let agents read `public`/`private` from the Hub (rejected: per-principal remote `agent/<principal>` namespace; keeping one shared remote `agent` namespace and dropping local per-UID isolation).

- **Local-only `agent/<uid>` writes:** stop enqueuing `Namespace::Agent` commits to remote Hub/S3 and stop fetching `Namespace::Agent` from remotes (`vango-cache/src/daemon.rs`, `daemon/hub.rs`), so local per-UID isolation (`agent/<uid>` in `store.rs`) can never be bypassed through a shared remote `agent` namespace. Agents continue reading `public` and `private` from the Hub.
- **Single-user remote read namespaces:** let single-user daemons on Linux, macOS, and Windows read configured remote namespaces (`public`, `private`, release namespaces) alongside `local` instead of hardcoding `Namespace::Local` in `vango/src/cache.rs` and `vango-shim/src/cache.rs`.
- **Repo/workflow-scoped GitHub OIDC writes:** tighten `vango-cache/src/daemon/hub/oidc.rs` so `--hub-oidc-owner` alone never grants org-wide write to every repo under that owner; require explicit repo/workflow allowlisting (or pinned workflow ref matching) before granting write on `public`/`private` namespaces.
- **Seccomp `O_RDWR` and metadata mutation soundness:** in `vango-cache/src/trace/seccomp.rs`, classify existing external files opened `O_RDWR` (even without `O_TRUNC`) as external mutations rather than plain reads, and intercept `chmod`/`fchmodat`/`ftruncate`/`utimensat` so mutating build scripts cannot slip past `Mutation::External`.
- **Atomic report appends:** serialize or lock appends to `$VANGO_SHIM_LINK_REPORT` / C-compile report files (`vango-shim/src/cc.rs`, `link.rs`) so concurrent children writing JSON lines larger than `PIPE_BUF` (4 KiB) or on Windows cannot interleave.
- **Verify:** add adversarial unit/integration tests proving (1) an agent UID cannot read or overwrite another UID's builds locally or via a Hub, (2) a single-user workstation daemon reads `public`/`private` hits from a Hub without writing to them, (3) an unlisted repo under an allowed GitHub owner is denied OIDC write, (4) an `O_RDWR` in-place mutation marks a traced build script uncacheable, and (5) concurrent >4 KiB report lines parse cleanly.
