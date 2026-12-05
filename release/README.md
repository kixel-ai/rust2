# rust2-release

A releaser for Rust workspaces, replacing release-plz ([epic](/quest/m1/release/README.md)).
`rust2-release plan` reads git history, crates.io's sparse index, and each crate's published
`.crate`, and prints each publishable crate's next version and why, without writing anything.
[`bump`](#bump) applies that plan to the manifests and `Cargo.lock`, and [`publish`](#publish)
uploads, tags, and releases a release commit's crates.

```bash
rust2-release plan [--json] [--manifest-path PATH] [--index URL|DIR]
rust2-release bump [--json] [--manifest-path PATH] [--index URL|DIR]
rust2-release publish [--commit REV] [--notes FILE] [--manifest-path PATH] [--index URL] [NAME@VERSION...]
```

`--index` reads published versions and archives from another sparse index, or a directory in its
layout with its own `config.json`. Planning never writes to the repository or its `.git/config`.

## What it plans

- **Baseline**: each publishable crate's latest non-yanked stable version on crates.io, its
  `.crate` archive, and the `<crate>-v<version>` tag it was published from. The archive downloads
  through the index's `config.json` `dl` template, is verified against the index's `cksum`, and is
  cached in `<target-dir>/rust2-release/crates`; every archive unpacks (refusing links and paths
  outside it) into one scratch workspace that a single offline `cargo metadata` reads, so Cargo
  itself parses what shipped. A published version without its tag is an error. Unpublished crates
  and first releases need no archive.
- **Change**: a code file that differs from the archive's copy, is missing, ships now when the
  archive lacks it, or no longer ships though the archive holds it, skipping docs (`README*`,
  `CHANGELOG*`, `MIGRATE*`, `*.md`), `tests/`, `benches/`, `examples/`, `Cargo.lock`, and
  `.rust2-release.json`. A Markdown file a shipped source compiles in as data, with
  `include_str!` or `include_bytes!` outside a `doc = ...` attribute, is code. `cargo package
  --list` runs only when a new file, a manifest edit, an edit to a `.gitignore` in or above the
  crate, or a root edit to an `include` or `exclude` the crate inherits could change
  what ships. Or a published manifest field differs, as `cargo
  metadata` reads both sides: a normal or build dependency, a feature, the edition,
  `rust-version`, `links`, or a packaged target. The working tree counts, uncommitted and
  untracked files included. A change is a patch.
- **Breaking floor**: a commit since the tag with a conventional `type!:` subject or a
  `BREAKING CHANGE:` footer moves the crate past its compatible range (a minor on `0.x`, a major
  from `1.0`; on `0.0.x` every bump is breaking, as Cargo's caret is) when it touched a shipped
  file that still differs, the crate's `Cargo.toml` while its manifest or listing differs, or a
  `.gitignore` in or above it while the listing differs. Every commit since the tag counts, those
  merged from a topic branch included, and a merge counts for what it changed against its first
  parent. A root `Cargo.toml` commit counts when it changed a
  `[workspace.package]` key (`include` and `exclude` when the listing differs) or a
  `[workspace.dependencies]` entry that still differs in the crate's comparison and that the crate
  inherited at that commit or inherits now. Root keys compare as Cargo reads them: `_` and `-`
  alike, omitted `default-features` as `true`, requirements accepting the same versions equal (`0.1`
  and `^0.1.0`; one naming a prerelease compares by its sorted comparators, so a respelling of it
  counts as a change, and a breaking marker on that commit floors the crate as usual), `path`
  ignored. A crate moved since its release maps each commit from its current directory when that
  commit's manifest there names it, and otherwise from the directory its archive's
  `.cargo_vcs_info.json` names, against that directory's nested packages and inherited fields at
  that commit; whatever stays at the old path is never read.
  One known edge: a package with the crate's name outside the workspace, sitting at the crate's
  future directory before the move (such as an excluded fixture), is read as the crate at those
  commits, so a breaking commit to the real crate there can be missed.
- **Conservative attribution**: an unchanged crate never takes a breaking floor, and a clean
  revert plans nothing. Attribution is by key, not value, so a breaking edit, its revert, and a
  different surviving edit to the same file, listing, manifest, or inherited key in one window
  still count the breaking commit: one human-reviewed Release PR rather than a missed one.
- **Hand bumps**: a manifest version above the published one is kept unless a rule needs more.
  A group's members are bumped together, since their manifests must share one `MAJOR.MINOR`.
- **Groups**: a member below the highest line any member reaches moves to that line's `.0`, so a
  breaking member lifts the rest, and a member catching up to a line its siblings already
  published moves alone. A compatible patch moves only its own member. In a `0.0.x` group, any
  member's bump moves every member.
- **Requirements**: a workspace requirement that rejects its dependency's next version (a
  `0.0.x` caret, `=` or `~` pins) bumps the dependent at least a patch, lists the requirement for
  the bumper to raise, and flags the dependent for a semver re-check.
- **Artifacts**: a crate shipping a `bin`, `cdylib`, or `staticlib` takes a patch when any
  workspace crate it depends on, transitively, moves. A library whose requirements still accept its
  dependencies' next versions does not.

All rules run in one fixed-point solver, so planning the plan's own result again changes nothing.
A Release PR is needed (`requires_gate`) when any crate's next version is a minor, major, or
incompatible jump over its published one, or a first release (`new`): crates.io Trusted
Publishing can be configured only for a crate that already exists, so a new crate's first version
publishes with a token, after which its trusted publisher is registered and OIDC publishing
resumes. Otherwise the release is patch-only. Prereleases are
not planned: a next version already on crates.io, yanked or a prerelease, is an error.

## Configuration

None is needed. A workspace may add, in its root `Cargo.toml`:

```toml
[workspace.metadata.release]
# Crates sharing one MAJOR.MINOR, each with its own patch.
groups = { kuic = ["kuic", "kuic-sock", "kongest"], kio = ["kio", "kio-macros"] }
# Run by the bumper after it edits manifests.
post-bump = ["just", "rs", "cargo-nix"]
# Gates a direct patch push and every publish.
pre-release = ["quest", "check", "--release"]
# An external semver checker.
check = ["just", "api-diff", "--json"]
```

An unknown key, a group naming a crate that is not a published member or is in two groups, or a
group whose members' manifests differ in `MAJOR.MINOR` is an error.

## `plan --json`

```json
{
  "requires_gate": false,
  "crates": [{
    "name": "moq-relay", "group": null,
    "published": "0.17.18", "current": "0.17.18", "next": "0.17.19",
    "kind": "patch", "breaking": false,
    "reasons": ["code change"],
    "changed_files": ["src/web.rs"],
    "manifest_changes": [],
    "requirement_updates": [],
    "recheck": false,
    "commits": [{"sha": "...", "subject": "fix(relay): ... (#6986)", "pr": 6986, "breaking": false}]
  }]
}
```

`kind` is `none`, `patch`, `minor`, `major`, or `new` (never published: the manifest's version
publishes as is). `requirement_updates` lists `{dependency, req, version}`. Each commit's `pr` is
the pull request its subject names as `(#N)`. Planning stays offline and credential-free, so it
never reads a pull request: the step that writes release notes or `MIGRATE.md` fetches each
`pr`'s description for its `## Impact` section, or reads the commit's own body by `sha` when `pr`
is null, as for a direct push or a cherry-pick.

## `bump`

`bump` refuses a working tree with anything to commit, untracked files included (ignored ones are
fine), a pending merge, cherry-pick, revert, or rebase (an unfinished cherry-pick or revert
sequence included), and a workspace without a committed `Cargo.lock`. It then plans, edits the
tree to match, and prints the plan as `plan` does:

- Each crate whose next version differs from its manifest's takes it in `[package] version`, or in
  `[workspace.package] version` when every publishable crate inheriting it moves to the same
  version (otherwise an error: give each its own).
- Each path requirement on a bumped crate, in `[workspace.dependencies]` or any crate's normal,
  dev, build, or target dependencies, published or not, moves to the new version only when it
  rejects it, keeping its `=`, `~`, or `^`. A requirement still accepting it is left alone.
- Manifest edits go through `toml_edit`, keeping formatting, comments, and table order.
- `cargo update --workspace` then refreshes `Cargo.lock` for the members alone, in the exact form
  `--locked` expects (Cargo may reorder same-named entries), and `bump` refuses the result if any
  package outside the workspace changed its version, source, or checksum.
- The `post-bump` hook, when manifests changed, runs from the workspace root.
- `cargo package --locked --allow-dirty` then packages every crate to publish together, so an
  unpublished sibling resolves from Cargo's local overlay rather than crates.io, and builds each.

If any step fails, `bump` stops and leaves the tree as it is for inspection. Once anything worth
keeping is saved (a hook may have moved local files), `git reset --hard && git clean -fd` in the
repository's root restores it.
`bump` never commits, and never writes a `CHANGELOG.md`.

## `publish`

`publish` releases the crates of one commit (`--commit`, default `HEAD`), checked out in a
temporary worktree unless it is a clean `HEAD`. The batch is each `NAME@VERSION` given, as a
release record lists it, each of which must be that crate's version at the commit; or else each
publishable crate whose version there is not on the index, or whose archive on the index was
packaged from that commit (its `.cargo_vcs_info.json`), or names none but is tagged there. Any
other published version is another batch's. Crates go in dependency order (normal and build), each through three steps that
a rerun resumes from:

1. **Upload**: `cargo publish --locked`, then poll the index (backing off, up to 10 minutes) until
   it lists the version. The token comes from crates.io Trusted Publishing: GitHub Actions' OIDC
   token (`permissions: id-token: write`) for the registry's host, exchanged at
   `/api/v1/trusted_publishing/tokens` and revoked after the upload. `CARGO_REGISTRY_TOKEN` is used
   only for a crate's first version, before a trusted publisher can be configured for it.
2. **Tag**: push `<crate>-v<version>` at the commit to `origin`, only once the index lists the
   version, so tag-triggered workflows never ship a version that failed to publish.
3. **Release**: create the tag's GitHub Release (`GITHUB_REPOSITORY`, `GITHUB_TOKEN`, and
   `GITHUB_API_URL` when not github.com) unless it exists, its notes the `--notes` file's text, then
   GitHub's generated notes since the crate's previous tag. A prerelease version makes a
   prerelease, and no crate's release becomes the repository's Latest.

Before the first upload it checks every credential, and refuses a member whose tag (on `origin`
or local) or archive names another commit, a tag on the commit for a version published elsewhere,
and an untagged version published from an earlier commit in its history: that batch resumes with
`--commit` at its own commit, never by tagging a newer one. An untagged version published from a
commit outside that history, or one the repository lacks, is skipped with a warning. Publishing needs an http(s) index whose `config.json` names its
`api`; a non-crates.io one is passed to Cargo as the registry `rust2-release`.
