# [M] Load Fedora trust roots in isolated Vango tests

## Goal

An isolated Fedora test constructs the same verified TLS client as Cargo while unrelated files remain inaccessible and trust changes invalidate the verdict.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Discover the actual trust-store read on Fedora before changing the sandbox. Admit only required read-only inputs and track their identity in replay.

Reproduce the client-construction failure before any network request via the parity stage of `bench/build/vango.sh` and reduce it to a local test. Compare Cargo and Vango environment, file reads, failed lookups and symlink targets. Check how the provider uses `/etc/ssl/certs` and `/etc/pki/tls/certs`, already listed in `harness/sandbox.rs`. Fix the missing path, resolution or environment input at its owner without exposing broad system directories or host secrets.

Verify the trusted and untrusted certificate cases, an unrelated denied read and a warm hit. Change or retarget a controlled bundle and prove the verdict misses, including when a previously absent input appears. Disable reuse for incomplete observations. Repeat the original parity check with verification and isolation enabled.

## Hosts

- linux - run on Fedora with its real trust store

## Closes

- [#1900](https://github.com/kixel-ai/rust2/issues/1900)
