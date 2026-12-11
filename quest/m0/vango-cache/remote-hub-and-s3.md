# [M] HTTP/2 tailnet hub in vangod and immutable S3/R2/B2 CI backend

## Goal

Extend `vangod` to serve its own local ActionResult-rooted CAS as a lightweight HTTP/2 remote cache hub (targeting `nixos` as Tier 1 for our tailnet hosts, with zero PostgreSQL, zero co-located blob duplication, per-namespace trust isolation, pinned remote restore transfers, and <256 MiB RAM) and add a direct immutable S3/R2/B2 Tier 2 client backend for hosted GitHub Actions runners (with explicit `vangod flush` before ephemeral runner teardown), streaming idle-progress timeouts, fast circuit breaking, and a clean read-only CAS trait boundary so `kixel-fs` ([kixel-ai/kixel.ai#594](https://github.com/kixel-ai/kixel.ai/issues/594)) can slot underneath Tier 1 later.

Non-goals: peer-to-peer bloom-filter mesh discovery in v1 (deferred until `kixel-fs` lands), `mbx-cache` v1 wire compatibility, or deploying host services in `kixel-ai/dotfiles` (deferred until [parity-and-cutover](/quest/m0/vango-cache/parity-and-cutover.md) proves parity).

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Target a single lightweight HTTP/2 `vangod` hub on `nixos` (Tier 1) + direct immutable S3/R2/B2 for hosted GitHub Actions (Tier 2), designed with a read-only CAS boundary so `kixel-fs` ([kixel-ai/kixel.ai#594](https://github.com/kixel-ai/kixel.ai/issues/594)) peer mesh can slot underneath later (rejected: peer-to-peer mesh from day one; S3/R2/B2 only).

Implementation:
- **Same binary, shared store, per-namespace trust isolation, zero Postgres (`vangod --serve`):**
  - Serve the immutable CAS, per-action input-set index, atomic ActionResult commit, batch blob existence checks, and optional in-flight cold-dep claims over HTTP/2 directly from the same `/var/cache/vango` store that local builds on `nixos` use (eliminating the 93 GiB co-located duplication and PostgreSQL's 29.7 GiB RSS).
  - Authenticate with static bearer tokens and GitHub Actions OIDC JWTs scoped to per-namespace read/write grants (read-only on untrusted PRs and tags; trusted write opt-in for agents and protected branches). Local commits uploaded by `vangod`'s background queue always publish strictly under the submitter's namespace and credential grant from [daemon-cas](/quest/m0/vango-cache/daemon-cas.md) so untrusted local or Nix sandbox writes can never leak into trusted merge-queue or release namespaces.
  - **Pinned two-step remote restores:** when `get_action` (or batch lookup) returns an `ActionResult`, issue a short-lived server-side pin/lease (e.g., 60s, renewable during transfer) keeping that action and its referenced blobs exempt from GC while the client fetches blobs, and treat any unexpected remote 404 (such as an expired lease or S3 object expiry) cleanly as a cache miss rather than a fatal error.
- **Resilient streaming transport, budgets, and ephemeral runner flush:**
  - Stream blobs directly from disk with **LZ4** compression on LAN/Tailscale links and **zstd** on WAN/S3 links, avoiding whole-blob RAM buffering.
  - Enforce an **idle-progress timeout** (abort only when 0 bytes move for a configured window such as 10s, never killing a healthy slow stream at a fixed wall-clock deadline).
  - Run uploads on a daemon-owned background queue so persistent hosts exit CLI commands immediately and drain asynchronously; provide an explicit blocking `vangod flush` subcommand (for ephemeral GitHub-hosted runner post-job steps) that waits until all pending remote uploads commit before runner teardown.
  - Separate on-demand restore budgets from speculative prefetch budgets so prefetch can never starve real restores; fail fast on an unreachable peer with a built-in circuit breaker (1 connect failure -> 30s backoff + background probe, eliminating the nginx forwarder workaround).
- **Tier 2 immutable S3/R2/B2 backend:**
  - Support direct `s3://` (AWS S3, Cloudflare R2, Backblaze B2) with `HEAD` or batch-existence checks before `PUT` so recompiled identical outputs never trigger billed 412 re-uploads, distinguishing `429`/`503 SlowDown` throttling from outage in `vangod status --json`.
- **Clean read-only CAS trait boundary:**
  - Keep remote reads behind a small `RemoteCas` (`get_blob`, `get_action`, `get_input_sets`) trait so `kixel-fs` ([kixel-ai/kixel.ai#594](https://github.com/kixel-ai/kixel.ai/issues/594)) gossiped bloom-filter mesh reads can replace or front the single `nixos` hub without changing local storage or ActionResult schemas.
- **Verification:**
  - End-to-end integration tests with a live local `vangod` client against a `vangod --serve` HTTP/2 server and a mock S3 server covering: slow-link streaming uploads past 30s without timeout, `vangod flush` guaranteeing a subsequent cold hosted run hits S3/HTTP, server-down circuit breaker (<1s fallback), concurrent two-step remote restore + aggressive GC maintaining zero 404s under active leases (and clean miss fallback on expired lease), OIDC/bearer namespace isolation across trust tiers, `HEAD`-before-`PUT` deduplication, and bounded server RSS under concurrent blob streams.

## Required

- [Persistent vangod local daemon, refcounted CAS, and in-flight dedup](/quest/m0/vango-cache/daemon-cas.md) - provides the refcounted ActionResult/blob CAS, trust-tier namespaces, and daemon runtime
