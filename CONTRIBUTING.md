# Commits

PRs into `main` land as squash commits through Kixel Quest's queue (`quest-queue/main/candidate`), so the PR title becomes the commit subject.
PRs into `release` land as merge commits through GitHub's merge queue (see Releases).

- Use conventional-commit subjects (`feat(ts): ...`, `fix: ...`, `chore: ...`, `docs: ...`).
- Never commit binaries or build artifacts.

# PRs

Keep the body short and structured, not narrated.
Have at least these sections:

- **Problem**: a summary of the problem and why this PR is needed.
- **Approach**: a summary of the approach taken to solve the problem.
- **Impact**: a bullet point for every public API change.
- **Alternatives**: any alternative approaches considered.
- **Follow-ups**: any issues encountered or quests created.

# Landing

Queue the reviewed head with `quest merge <pr> --land <sha>`.
The queue's build is `.github/workflows/queue-build.yml` on the self-hosted `public` runners, which `queue.yml` calls from `main` for `main` candidates and `release` merge groups, so a PR's edit to it runs only after the PR lands. Pull requests run no CI.
A PR the queue drops for a failed build or a conflict gets a Codex fixer, which requeues it or hands it back with a diagnosis.
The admin bypass of `main`'s ruleset is for emergencies.
Run `just ci` before every push, through `quest gate` when `quest` is installed. It selects what the diff touches by `sh/dispatch.sh`'s map; `just gate` runs the full suite; nightly, `sh/coverage.py` runs every module, failing where a module reads a path whose diff the map does not select it for.
Where Nix is, run it in the dev shell: `nix develop --command quest gate just ci`.
Nix dev shells support Linux and Apple Silicon macOS hosts. Intel macOS users should use `rustup` with host-installed tools (matching the `x86_64-apple-darwin` job in `.github/workflows/bindings.yml`) or a supported Linux or Apple Silicon Nix host; Intel Apple targets remain available to the release workflows and do not require an Intel macOS Nix shell.
On Windows, which has no Nix, run `mise exec -- quest gate just ci`. The root `.miserc.toml` loads `mise.windows.toml` there alone.
On a Nix host, `just xtask mise --check` compares that generated file with the flake's `toolVersions` and [Windows overrides](nix/windows-overrides.toml). After changing either input, run `just fix-mise` to regenerate the config and refresh and verify the Windows lockfiles with the pinned mise and uv. Update Temurin's build in the overrides when the queue's JDK update changes, and remove expired version exceptions. Quest's pinned commit must have exactly one release tag.
The host needs Developer Mode on (Settings, System, For developers), since rust2-ts's tests make symbolic links, which Windows otherwise lets only an administrator make.
A step, lane, or test the host can't run, such as `nixfmt` or the Swift tests on Windows, is declared beside it in `sh/dispatch.sh` with what it needs, and refused rather than run or skipped. The run's last lines name each refusal with its reason, after a failure too. Exit 3 means every runnable item passed, and the merge queue covers the named ones: record them under the PR's `## Validation` and push, since it isn't a failure to retry. No failure exits 3: a step or lane's own 3 becomes 1. `quest gate` passes the status through. `just <project> test` reads the same declarations, leaving out and naming the tests the host can't run.

# Releases

Releases are cut into the protected `release` branch, which changes only through its merge queue.
Each push to `release` runs `std.yml`, which publishes every version `release` holds that its registry or tag lacks; the `release` environment its publishers trust admits only the `release` branch, so a merge to `main` releases nothing.
If a publish fails, re-run its failed jobs. A run cancelled while waiting, because a later push to `release` replaced it in the workflow's concurrency group, is re-run with **Re-run all jobs**, as its versions may be gone from the newer commit. A re-run executes that commit's workflow and scripts, so recovery logic that landed later is absent from it. `std.yml` publishes a `rust2-std` patch or `@rust2/std` version below the newest of its line that its registry lacks, `@rust2/std` older than npm's `latest` under an `abi-<ABI>` dist-tag (`recovered` when that tag points at a newer one), so `latest` and that tag stay.

- **Cut**: `just cut [<main-sha>]` pushes `promote/<sha>` (default: `origin/main`'s tip), a merge of that commit into `release` holding `main`'s tree, and opens its PR into `release`.
  The body lists each package version the cut changes from what `release` holds (every std package in `ffi/release/std.json` the `rust2-std` and `rust2-zlib` crates, and the private `rust2-zlib-core` source version), marking a new ABI line; `just cut --dry-run` prints it without pushing.
  The cut fails if the preview can't be computed, such as for a version older than `release`'s.
  Queue it like any PR (`quest merge <pr> --land <sha>`): `release`'s queue runs `just ci` against `release`'s tip and lands the promotion as a merge commit, so `release`'s first-parent history is its cuts and backports.
  `release`'s queue also refuses a promotion whose group tree is not the cut main commit's (`sh/promotion.py`, main's copy run by `queue-build.yml`), as when a backport landed after the cut: it lists the differing paths, and the fix is to close the PR, delete `promote/<sha>` on `origin`, and run `just cut <sha>` again.
- **Freeze**: a version `release` holds never changes. `just ci`, on both queues, refuses a change under it to what `rust2-std` packages (`rust2-pack-std crate`), to a std package (`package.py std --check --release`, and `rust2-pack-std web` for the web one), or to `rust2-std`'s `abi.txt` within its ABI number, and refuses a newer `rust2-std` patch on that line whose Rust API breaks `release`'s, as `cargo-semver-checks` finds (`rust2-pack-std crate`), reading `origin/release` from git, fetched afresh when it runs (a failed fetch warns and checks the held ref, or fails if there is none); bump the version first.
- **Backport**: branch from `origin/release`, `git cherry-pick -x` the `main` commit, bump the patch version of each package whose contents it changes, and open the PR into `release`.
  When `main` still holds the version the backport moves past, first land a `main` PR bumping it beyond the backport's, so `main`'s queue keeps passing.
- **Crates**: [rust2-release](release/README.md) plans the root workspace's publishable crates (`rust2-std` and `rust2-zlib`), with `rust2-pack-std crate --json` as its `check` hook for `rust2-std`'s ABI and every cfg class's Rust API. Versions are owned on `main`: the PR making a change bumps each crate the change needs bumped, as `rust2-release plan` shows (a breaking `rust2-std` change bumps `ABI` in `lib.rs` with the minor version), so a release pull request on `release` only records what `main` already holds. A bump a release pull request makes anyway lands on `main` before the next cut, which the freeze otherwise refuses. Every published version keeps its `<crate>-v<version>` tag at the commit it was published from. `release.yml` runs `rust2-release run` only as a manual dry run, and `release`'s queue runs `rust2-release verify`, until `quest/m3/verify-first-release-cut.md` moves `rust2-std` off `std.yml`'s crate job; the nightly workspace joins once its crates first publish.
- **Zlib** stays in dry run until the std cutover. Change the one public version for changes to either backend or the private core lockfile. From a clean checkout, `nix develop --command python3 -I web/zlib/package.py` builds the ignored WASM and verifies the Cargo archive. For unprivileged planning and verification run `bash web/zlib/release.sh <command...>` in the dev shell. Its process-local Git setup supplies the ignored asset to scratch worktrees. At cutover, gate the archive job on the landed zlib release record and finish it before `run` so Cargo never republishes it. Switch `package.py verify` to `package.py publish` for the live job only. Use the downloaded archive and the build job’s digest in `release.yml`, a prebuilt releaser, the release App for tags and GitHub Releases, and OIDC only in the publishing job. Provide the first-publish token with trusted-publisher registration scope once. Retry the same artifact at its original commit.
- `release` takes only promotions of `main` and cherry-picks of `main` commits, so a promotion takes `main`'s side of any conflict, such as a version a backport bumped, and nothing syncs `release` back.

# Imported code

Each imported component keeps its own license and records its upstream source and revision.
