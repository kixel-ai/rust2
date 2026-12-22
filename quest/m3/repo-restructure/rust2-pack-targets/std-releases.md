# [L] Port std packaging, data-only publishers and the git-only release freeze to rust2-pack

## Goal

Package and freeze all six std packages through `rust2-pack`, with credentialed jobs only checking and publishing prepared data.

## Plan

Decided 2026-12-19 (maintainer, /quest-run): ✅ Prove the git-only freeze's byte identity with committed archive digests verified against fresh builds. Bump any held version whose bytes cannot be proved identical. Rejected rebuilding historical refs to avoid historical toolchain requirements.

Decided 2026-12-19 (maintainer, /quest-run): ✅ Let publishing credentials see packages only as data checked against protected records, with a minimal pinned `central.sh` for signing and upload. Rejected a compiled publisher so credentialed jobs do not execute downloaded build tools.

The other settled decisions, including the split into four quests, are in [core-and-web](/quest/m3/repo-restructure/rust2-pack-targets/core-and-web.md).

- Port `package.py std` to `rust2-pack std`, beside its existing `crate` and `web` checks, reusing core-and-web's archive writer and staged exporter. Keep only the Python std helpers that unported commands still call, such as `consume-c`, `consume-go` and `consume-swift.sh`, for the quests that port those.
- In `.github/workflows/std.yml`, build the tool once from the release SHA in an unprivileged Linux job. Separate preparation from publication for C/C++, Kotlin, Python, Go and Swift, whose jobs all run `package.py` under `environment: release` today, and preserve Web's existing split. Keep the release environment, OIDC, write permissions and signing secrets confined to publishers. A publisher checks its downloaded package against the digests in its protected checkout and never runs the built tool, so `std --central`, which needs the Portal token, folds into `central.sh`. Preserve registry checks, retries, npm recovery tags and the Central signing step. Leave the `publish` crate job, `std.py`, `test_std.py`, `verify_site.py`, `test_site.py` and `site/` intact.
- Verify the actual npm tarball against the protected checkout's `ffi/release/std/web.{d.ts,json}` inside the `npm` job. A record supplied by the build cannot vouch for its own output. Test rejection of an altered package and check what executable code each credentialed step trusts.
- Migrate the `package.py std` calls in `.github/workflows/bindings.yml` (the Python consumer's wheel, the Maven job's local Kotlin repository, and the tagged builds' `--published` and `--central-published` checks) and `install_package`'s `std --record` in `ffi/tests/fixtures.rs`, which `api_node_package` and `api_web_package` share, including its `UPDATE_EXPECT=1` refresh.
- Replace `package.py std --check --release` in `test_package_std` (`sh/dispatch.sh`), dropping `std_built_at`'s rebuild with `release`'s own builder, and update `CONTRIBUTING.md` and `ffi/release/README.md` to match. Keep the check git-only. Refuse a missing ref, ABI mismatch, rollback or a changed package under a held version. Check the C and Swift archives, Python wheel, Kotlin sources and classes JARs, POM and javadoc, the tagged Go tree and its module/page invariants, and the existing `ffi/release/std/web.{d.ts,json}` records. Pin the Kotlin compiler inputs identically in `just ci` and `std.yml` before recording those protected artifacts. Compute fresh output even when the record is unchanged. A Python-era ref without a record must never exempt a held version. Prove byte identity with committed archive digests verified against fresh builds or bump the affected patch before switching encoders. A new version absent from the ref may change freely.
- On 2026-12-22 `main` holds `0.2.0` (Go `2.0.0`) and `release` holds `0.1.0` (Go `1.0.0`, no Swift), so switching encoders needs no bump unless a cut lands first. Recheck `ffi/release/std.json` on both before starting.
- Move the matching `ffi/release/test_package.py` cases into `ffi/pack/`. Test legacy and Rust release refs, including metadata-only drift, stale or missing records, same-version changes and allowed bumps. Preserve the PyPI wheel digest check. Verify `test_package_std`, the Node and Web package fixtures, local registry fixtures for `std.yml`'s publishers, and both `bindings-test.yml` runs with the remaining Python jobs consuming Rust's outputs.

## Required

- [Shared packaging and Web](/quest/m3/repo-restructure/rust2-pack-targets/core-and-web.md) - supplies the archive writer, staged exporter and `bindings.yml` tool distribution

## Closes

- [#2132](https://github.com/kixel-ai/rust2/issues/2132)
