# rust2-release

A release planner for Rust workspaces, replacing release-plz. `rust2-release plan` reads git
history and crates.io's sparse index and prints each publishable crate's next version and why.
It never edits a manifest, runs a semver checker, or publishes; the bumper and publisher build on
its plan ([epic](/quest/m1/release/README.md)).

```bash
rust2-release plan [--json] [--manifest-path PATH] [--index URL|DIR]
```

`--index` reads published versions from another sparse index, or a directory in its layout.

## What it plans

- **Baseline**: each publishable crate's latest non-yanked stable version on crates.io, and the
  `<crate>-v<version>` tag it was published from. A published version without its tag is an error.
- **Change**: a file `cargo package --list` ships changed since that tag, skipping docs
  (`README*`, `CHANGELOG*`, `MIGRATE*`, `*.md`), `tests/`, `benches/`, `examples/`, `Cargo.lock`,
  and `.rust2-release.json`; or a published manifest field changed: a normal or build dependency or
  a feature, against the index entry (so a `[workspace.dependencies]` edit counts), or the edition,
  targets, `links`, build script, or `include`/`exclude`, against the tagged `Cargo.toml` with
  `[workspace.package]` inheritance resolved. The working tree counts, uncommitted and untracked files included. A
  change is a patch.
- **Breaking floor**: a commit since the tag that touches the crate's code with a conventional
  `type!:` subject or a `BREAKING CHANGE:` footer moves it past its compatible range: a minor on
  `0.x`, a major from `1.0`, when a file it touched still differs from the tag. A root manifest
  commit counts for a crate whose published manifest fields changed. On `0.0.x` every
  bump is breaking, as Cargo's caret is.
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
incompatible jump over its published one; otherwise the release is patch-only. Prereleases are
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
