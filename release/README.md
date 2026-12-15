# rust2-release

A releaser for Rust workspaces, replacing release-plz.
`rust2-release plan` reads git history, crates.io's sparse index, and each crate's published
`.crate`, checks each changed library's API against the published one, and prints each publishable
crate's next version and why, without writing anything. [`bump`](#bump) applies that plan to the
manifests and `Cargo.lock`, [`publish`](#publish) uploads, tags, and releases a release commit's
crates, [`run`](#run) drives all three through release pull requests as a release branch's one CI
step, and [`verify`](#verify) holds each release pull request to a fresh plan in the merge queue.

```bash
rust2-release plan [--json] [--check] [--max LEVEL] [--candidate REV] [--manifest-path PATH] [--index URL|DIR]
rust2-release bump [--unit SLUG] [--json] [--manifest-path PATH] [--index URL|DIR]
rust2-release publish [--archive FILE] [--commit REV] [--notes FILE] [--manifest-path PATH] [--index URL] [NAME@VERSION...]
rust2-release run --bot LOGIN [--dry-run] [--json] [--manifest-path PATH] [--index URL]
rust2-release verify [--manifest-path PATH] [--index URL|DIR]
```

`--index` reads published versions and archives from another sparse index, or a directory in its
layout with its own `config.json`. Planning never writes to the repository or its `.git/config`,
but for [`--candidate`](#plan---candidate)'s trial merge.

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
  the [release records](#run) in `.rust2-release/`. A Markdown file a shipped source compiles in as data, with
  `include_str!` or `include_bytes!` outside a `doc = ...` attribute, is code. `cargo package
  --list` runs only when a new file, a manifest edit, an edit to a `.gitignore` in or above the
  crate, or a root edit to an `include` or `exclude` the crate inherits could change
  what ships. Or a published manifest field differs, as `cargo
  metadata` reads both sides: a normal or build dependency, a feature, the edition,
  `rust-version`, `links`, or a packaged target. The working tree counts, uncommitted and
  untracked files included. A change is a `fix`: a patch.
- **Levels**: each crate releases at one of `fix`, `additive`, or `breaking`. `additive`, a
  compatible addition to the public API, is decided by the API checks alone (a conventional `feat:`
  subject counts for nothing): it takes the next minor from `1.0` (`1.2.3 -> 1.3.0`) and stays a
  patch on `0.x` (`0.10.3 -> 0.10.4`), where Cargo reads a minor as breaking.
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
  still count the breaking commit: an over-reported break rather than a missed one.
- **Hand bumps**: a manifest version above the published one is kept unless a rule needs more,
  and counts as the level it reaches (a minor from `1.0` is `additive`).
  A group's members are bumped together, since their manifests must share one `MAJOR.MINOR`.
- **Groups**: a member below the highest line any member reaches moves to that line's `.0`, so a
  breaking member lifts the rest, and a member catching up to a line its siblings already
  published moves alone. Within one major from `1.0` that move is `additive`, so an additive
  member's minor carries its siblings compatibly; across a major or on `0.x` it is `breaking`. A compatible patch leaves its siblings' versions alone unless they
  share a workspace version. In a `0.0.x` group, any member's bump moves every member.
- Publishable crates using `version.workspace = true` share the highest full version any of
  them needs. This includes crates preparing their first release.
- **Requirements**: a workspace requirement that rejects its dependency's next version (a
  `0.0.x` caret, `=` or `~` pins) bumps the dependent at least a patch, lists the requirement for
  the bumper to raise, and flags the dependent for a semver re-check.
- **Artifacts**: a crate shipping a `bin`, `cdylib`, or `staticlib` takes a patch when any
  workspace crate it depends on, transitively, moves. A library whose requirements still accept its
  dependencies' next versions does not.

- **API checks**: a publishable library that changed, needs a requirement raised, or depends
  (transitively) on a workspace crate taking an incompatible bump is checked against its published
  baseline: any break floors it at an incompatible bump, and any addition at `additive`. A library
  dropped since its release is a break; one added since is an addition. The checks run on rustdoc JSON from one `cargo doc` per
  side, both run from the workspace root so they share its toolchain: the workspace's
  (`--locked`, into its target directory), and the unpacked archives', whose members resolve each
  other through `[patch.crates-io]` and whose lints are capped (into
  `<target-dir>/rust2-release/baseline-target`; it resolves their dependencies from crates.io,
  the one step that needs the network beyond the index). Each baseline's JSON and artifact
  map are cached in `<target-dir>/rust2-release/rustdoc` by crate, version, archive checksum,
  `rustc -vV`, and feature set, so the published side builds once per release. Both sides build
  with every feature, except that a crate defining a private `_` feature builds alone with every
  other feature, so neither its own private items nor feature unification with its siblings
  reach the API.
  - `cargo-semver-checks` (on `PATH`; the dev shell and the Nix package provide it) runs on the
    checked crates, one per core at a time, as if the release were a patch, so each lint needing
    more fails: a `major` lint (by its type in `cargo semver-checks --list`) is a break, and a
    `minor` one, such as `function_marked_deprecated`, an addition.
  - **Surface**: reading rustdoc JSON alone, `cargo-semver-checks` takes no lint configuration, so
    its allow-level minor lints (`function_added`, `inherent_method_added`, `function_now_const`,
    and most others) never fire. Each side's public API is so also read as a set of items, each
    keyed by its shortest import path and its normalized signature (kind, API attributes such as
    `#[non_exhaustive]` or `#[must_use]`, whether it is deprecated, generics, types, and an
    inherent item's impl bounds; no parameter names, bodies, constant values, codegen attributes
    such as `#[inline]`, or deprecation notes): modules, functions, traits and their items, type
    aliases, constants, statics, macros, re-exports (an import path is an item, globs of modules
    and enums included), public fields (a tuple struct's by position), variants, inherent items,
    and trait impls, auto traits included. `#[doc(hidden)]` items, private fields, and impls of a
    trait or for a type callers cannot name are left out, as `cargo-semver-checks` leaves them. An item
    only the current side has is an addition, so a loosened signature or a removed
    `#[non_exhaustive]` counts, and so does a respelled one (a renamed generic, or an external type
    whose defining module moved): an over-reported addition rather than a missed one. Members of a
    type callers reach but cannot name are not read.
  - **Features**, from each side's manifest, since rustdoc built with every feature cannot see
    them: removing a public feature, or a public feature (`default` included) no longer enabling,
    transitively, a public feature, dependency, or dependency feature it did, is a break. `x/f`
    counts as enabling both `dep:x` and `x?/f`, so respelling an activation is no break. A new
    public feature, or one that newly enables a public atom, is an addition. A package without a
    library is held to the same feature rules whenever it has a baseline, since `cargo install
    --features` selects them.
  - **Public dependencies**: each public item (reachable from the crate root through public items,
    their signatures, fields, variants, and non-blanket impls), at each position of its signature,
    maps the external crates it names to the exact package instance that built the artifact rustdoc
    read, from `cargo doc`'s artifact messages, so renames, re-exports, features, and duplicate
    versions need no inference. A version the published API exposed at a position stays when the
    current API exposes a registry instance on its line there (a position that went, or no longer
    names the package, is matched anywhere in the API). When the workspace's own member supplies the
    item instead, the crate breaks once that member's next version leaves the line; when nothing
    does, the crate breaks now, even if every type keeps its shape and path. Positions inside an
    unordered list, a trait bound or a `where` predicate, are keyed by the trait's path and its
    arguments (using each resolved type's defining crate and module path), or by the generic they
    bound. Reordering bounds or respelling a type through an alias keeps the same position. When a
    type moves to another defining module, unmatched positions can pair by the last segments of
    their arguments' written paths if the match is unique in both signatures.
    Each direct requirement on an exposed registry package is paired across the sides by name,
    rename, and target. Dropping a SemVer line breaks the crate even before that line has a release.
    When an unconditional declaration splits across target tables, each new target requirement must
    cover the old lines on its own. A declaration that moves to the unconditional table is compared
    with its new requirement. When the unconditional declaration already existed, removing an
    additional target declaration leaves only the unconditional comparison. Other unmatched target
    declarations are compared with the union of the remaining requirements of the same rename,
    if any. This covers moves between target tables without solving `cfg` overlap. A surviving
    declaration can cover a line lost on another target, and removing a private target declaration
    can still report a break when only target-specific declarations remain. A narrowed private
    alias can also report a break, which the promotion preview shows.
  - The baseline build caps its members' lints through a `RUSTC_WORKSPACE_WRAPPER` (this binary,
    chaining the workspace wrapper the environment or Cargo configuration sets), so no rustflags
    configuration can fail published code.
  - **Nightly moves**: a crate already releasing at `breaking` on a nightly toolchain other than
    its release's skips the checks, listing `API checks skipped: nightly changed since release`
    among its reasons: they cannot raise its level, and a `rustc_private` crate's published
    archive no longer builds on the next nightly. The toolchain is the nearest `rust-toolchain` or
    `rust-toolchain.toml` at or above the workspace root within the repository, as rustup reads
    it: its `channel`, when it starts with `nightly`, differs from the one at the crate's tag (a
    stable toolchain keeps building what an older one did). A crate below
    `breaking` is still checked, so a nightly bump of a `rustc_private` crate needs a breaking
    (`!:`) commit, or its baseline fails to build and the plan fails.

All rules run in one fixed-point solver, so planning the plan's own result again changes nothing.
[`run`](#run) releases fixes through a pull request that merges itself and additions, breaks,
and first releases through pull requests a maintainer merges; [`plan --candidate`](#plan---candidate)
shows a promotion's bumps before it lands. A first release (`new`) publishes with a token, since crates.io Trusted
Publishing can be configured only for a crate that already exists; its trusted publisher is then
registered and OIDC publishing resumes. Prereleases are not planned: a next version already on
crates.io, yanked or a prerelease, is an error.

## Configuration

None is needed. A workspace may add, in its root `Cargo.toml`:

```toml
[workspace.metadata.release]
# Crates sharing one MAJOR.MINOR, each with its own patch.
groups = { kuic = ["kuic", "kuic-sock", "kongest"], kio = ["kio", "kio-macros"] }
# Run by the bumper after it edits manifests.
post-bump = ["just", "rs", "cargo-nix"]
# An external API checker, for what rustdoc cannot see.
check = ["just", "api-diff", "--json"]
# The highest level each crate or group may release at, which `plan --check` enforces.
policy = { default = "breaking", kuic = "fix", moq-relay = "additive" }
```

`check` runs once per plan from the workspace root, its stdin empty and its stderr passed through.
It exits `0` whenever its analysis finished, breaks found included, and prints on stdout:

```json
[{"package": "moq-ffi", "bump": "major", "breaks": ["removed moq_session_close from the C API"]},
 {"package": "moq-relay", "bump": "minor", "additions": ["added the /announced route"]}]
```

`bump` is `none`, `patch`, `minor` (a compatible addition), or `major` (an incompatible change).
`breaks`, allowed only with `major`, lists what broke, and `additions`, allowed only with `minor`,
what was added, for the release notes. A `patch` is a `fix`, a `minor` is `additive`, and a
`major` is `breaking`. Any other exit, output that is not this
JSON, or a package that is not a publishable workspace member fails the plan: a checker that exits
nonzero on a break, as `just api-diff --deny` and `rust2-ffi --baseline` do, needs a mode or a
wrapper that reports the break this way instead, so the break raises the bump rather than
aborting the release.

`policy` maps a crate, a group (covering its members), or `default` (every other crate) to
`fix`, `additive`, or `breaking`; a crate it covers nowhere has no ceiling. A first release is
`additive`: it breaks no one but adds its API, so `fix` refuses it.

An unknown key, a group naming a crate that is not a published member or is in two groups, a
group whose members' manifests differ in `MAJOR.MINOR`, a policy naming neither a group nor a
published member (or a group and a crate outside it), a policy level other than the three, or a
policy giving a crate a different level than its group is an error.

## Several workspaces

A repository may hold several workspaces, such as a stable one and a nightly one with its own
`rust-toolchain.toml`. Each releases on its own: run each command with its `--manifest-path`, from
any directory. Cargo runs from the workspace root. When its pinned channel differs from the
caller's, `rust2-release` clears `CARGO` and `RUSTUP_TOOLCHAIN` and runs `cargo` from `PATH`,
so put the rustup proxy or an equivalent workspace-aware launcher there. Otherwise it keeps
the caller's Cargo (`CARGO` when set, else `cargo` on `PATH`).

Each workspace keeps its own configuration, its records in
its own `.rust2-release/`, and its release pull requests on `release-pr/<branch>/<workspace>/`,
whose `run` never closes another workspace's; tags share the repository's namespace, which
crates.io's unique names keep apart. Run `run` and `verify` once per workspace.

## `plan --json`

```json
{
  "crates": [{
    "name": "moq-relay", "group": null,
    "published": "0.17.18", "current": "0.17.18", "next": "0.17.19",
    "kind": "patch", "breaking": false, "level": "fix",
    "reasons": ["code change"],
    "changed_files": ["src/web.rs"],
    "manifest_changes": [],
    "requirement_updates": [],
    "recheck": false,
    "api_checked": true,
    "breaks": [],
    "additions": [],
    "commits": [{"sha": "...", "subject": "fix(relay): ... (#6986)", "pr": 6986, "breaking": false}]
  }],
  "units": [{
    "slug": "fix", "flow": "fix", "auto_merge": true,
    "crates": [{
      "name": "moq-relay", "group": null,
      "published": "0.17.18", "current": "0.17.18", "next": "0.17.19",
      "kind": "patch", "breaking": false, "level": "fix",
      "reasons": ["code change"],
      "changed_files": ["src/web.rs"],
      "manifest_changes": [],
      "requirement_updates": [],
      "recheck": false,
      "api_checked": true,
      "breaks": [],
      "additions": [],
      "commits": [{"sha": "...", "subject": "fix(relay): ... (#6986)", "pr": 6986, "breaking": false}]
    }],
    "commits": [{"sha": "...", "subject": "fix(relay): ... (#6986)", "pr": 6986, "breaking": false}],
    "additions": [],
    "breaks": []
  }],
  "blocked": []
}
```

`kind` is `none`, `patch`, `minor`, `major`, or `new` (never published).
`breaking` says `next` is SemVer-incompatible with `published` (on `0.x` a
minor is), so its callers need migration notes; a first release breaks no one.
`level` is `none` (unchanged), `fix`, `additive`, or `breaking`, as the rules required it (an
additive `0.x` crate stays `additive` though it takes a patch); a first release is `additive`.
`requirement_updates` lists `{dependency, req, version}`. `api_checked` says the API checks ran
on the crate, and `breaks` lists each break they or `check` found as
`{source, id, message, items}`: `source` is `cargo-semver-checks` (with the lint's `id`, its
title as `message`, and each `items` entry naming an item and its file and line, relative to the
crate), `feature`, `public-dependency`, `library` (the library target was removed), or
`external`. `additions` lists each addition in the same shape, from `cargo-semver-checks`'s minor
lints, `rustdoc` (the surface diff, with the item kind as `id` and each item as `kind path`),
`feature`, `library` (a library target was added), or `external`. Each commit's `pr` is
the pull request its subject names as `(#N)`. Planning stays credential-free, so it never reads a
pull request: the step that writes release notes or `MIGRATE.md` fetches each
`pr`'s description for its `## Impact` section, or reads the commit's own body by `sha` when `pr`
is null, as for a direct push or a cherry-pick.

### Release units

The top-level `crates` list gives the full workspace plan. `units` lists the batches available
to `bump --unit`. Each unit repeats its member crates with their versions, requirement updates,
and commit lines. The unit's `commits` deduplicates by PR number, or by commit SHA for a line with
no PR number. Its `additions` and `breaks` gather those findings from its members.

- One `fix` unit combines eligible fixes and reports `auto_merge: true`.
- First releases, additions, and breaks are gated (`auto_merge: false`). Independent roots
  have separate units. A shared version, a group moving together, a path requirement that needs
  an update, a dependency exposed by a breaking public API, or a dev-dependency cycle with no
  published satisfier can couple roots. Units that would have to wait on each other ship as one
  batch. Breaking takes precedence over new and additive, and
  new takes precedence over additive. The slug is the flow followed by the root's group name or its
  crate name. When multiple roots qualify, their crate names break ties. A group name shared by
  competing slugs or unsuitable for a branch name falls back to the crate name.
- `blocked` names each held crate and its `blocked_by` unit slugs. A crate waits for gated
  units reachable through normal or build dependencies, including through unchanged workspace
  libraries. It also waits if a packaged dependency outside its unit has no published version
  that meets its requirement and provides its requested features.
- An artifact with no gated change of its own joins its sole upstream gated unit for the
  rebuild. If it has several upstream gated units, it waits until one remains. An artifact with
  a gated change of its own waits for upstream units before releasing its own unit. A rebuild
  that needs a breaking bump on `0.0.x` and depends only on fixes ships with those fixes in a
  gated unit. Cargo constraints that require crates to move together still apply.

## `plan --check` and `--max`

`--check` fails the plan when any crate's `level` exceeds its `policy` ceiling, and `--max
<fix|additive|breaking>` when any exceeds that branch-wide ceiling; with both, each crate is held
to the stricter. They work with `--candidate` too, so a promotion's PR can be held to its target
branch's ceiling before it lands: the ceilings and groups `--check` reads come from the branch
checked out at `HEAD`, not from the promotion, so it cannot loosen its own policy. The plan prints first, then the run exits nonzero naming each
offending crate, its move and level, and its breaks or additions (its reasons when it lists
neither, such as a breaking commit or a group lift).

## `plan --candidate`

`plan --candidate <rev>` plans what promoting `<rev>` (such as `origin/main`) into the release
branch checked out at `HEAD` would release, before anyone merges it: a trial merge of the two,
`git merge-tree --write-tree` for the tree and `git commit-tree` for an unreferenced merge commit
with `HEAD` and `<rev>` as parents, checked out in a scratch worktree that builds into the
workspace's own target directory. The history scan so sees `<rev>`'s commits, `!:` subjects
included, and the API checks see the merged tree. A conflicting merge is an error naming the
conflicted paths. Only committed changes count, and no crate lists the trial merge among its
`commits`, since nothing could cite it. It writes only the merge's objects, which nothing
references, and the worktree, which it removes.

## `bump`

`bump` refuses a working tree with anything to commit, untracked files included (ignored ones are
fine), a pending merge, cherry-pick, revert, or rebase (an unfinished cherry-pick or revert
sequence included), and a workspace without a committed `Cargo.lock`. It then plans, edits the
tree to match, and prints the plan as `plan` does:

By default, `bump` applies the full workspace plan, including crates listed under `blocked`
for partial release. `bump --unit <slug>` applies and prints only the selected ready unit.
An unknown or held slug fails before editing manifests. The selected crates take their planned
versions and form the entire packaging batch. Path requirements throughout the workspace are
still repaired when a selected version moves, since Cargo must resolve the whole workspace.
After a partial bump, commit it and give `publish` the explicit `NAME@VERSION` list printed
on stderr. An implicit batch is workspace-wide and can include other unpublished versions.

- Each crate whose next version differs from its manifest's takes it in `[package] version`, or in
  `[workspace.package] version` for crates inheriting it. That edit also moves private inheritors
  in `Cargo.lock` and in path requirements that reject the new version.
- Each path requirement on a bumped crate, in `[workspace.dependencies]` or any crate's normal,
  dev, build, or target dependencies, published or not, moves to the new version only when it
  rejects it, keeping its `=`, `~`, or `^`. A requirement still accepting it is left alone.
- Manifest edits go through `toml_edit`, keeping formatting, comments, and table order.
- `cargo update --workspace` then refreshes `Cargo.lock` for the members alone, in the exact form
  `--locked` expects (Cargo may reorder same-named entries), and `bump` refuses the result if any
  package outside the workspace changed its version, source, or checksum.
- The `post-bump` hook, when manifests changed, runs from the workspace root.
  When the caller leaves `CARGO_TARGET_DIR` unset, `bump` sets it to the workspace's target
  directory for the hook and the Cargo commands that update the lockfile and package crates.
- `cargo package --locked --allow-dirty` then packages and builds every crate to publish against a
  staged registry, `<target-dir>/package/rust2-release-staged`: a directory source replacing
  crates.io (and the `--index` registry) that holds `Cargo.lock`'s registry packages from
  `cargo fetch`'s cache (checked against the lockfile's checksums, git packages left out), each
  crate's latest published version, other published workspace versions needed by the packaged
  dependency requirements, and the batch, packaged one crate at a time after its
  dependencies. `<target-dir>/package/.cargo/config.toml` names it while `bump` runs, so a build
  script's own Cargo, such as cbindgen's `cargo metadata`, resolves the batch's unpublished
  versions too, with the same registry identity and checksums as the outer build, whether it
  builds a packaged crate or a staged dependency. A `bump` sharing the target directory with
  another waits on `<target-dir>/rust2-release/bump.lock` until the other finishes packaging.
  If a published workspace archive needs a registry dependency outside the current lockfile,
  Cargo resolves and fetches dependencies for the archived manifests in a separate workspace.

The stage supports three layouts no consumer has yet only by accident, and otherwise fails the
run before anything is published:

- A registry dependency under `[patch.crates-io]`: `Cargo.lock` records the patch's source, which
  the stage leaves out, so packaging fails unless another staged version satisfies the packaged
  manifest's registry requirement.
- One package name and version from two registries: both stage to one directory, so differing
  checksums fail with "vendored as ... but staged as ...".
- A workspace building from vendored sources (`cargo vendor`): `cargo fetch` caches no `.crate`
  for them, so staging fails with "holds no ... with Cargo.lock's checksum" unless Cargo's cache
  already holds the matching archives.

If any step fails, `bump` stops and leaves the tree as it is for inspection. Once anything worth
keeping is saved (a hook may have moved local files), `git reset --hard && git clean -fd` in the
repository's root restores it.
`bump` never commits, and never writes a `CHANGELOG.md`.

## `publish`

Use `publish --archive FILE NAME@VERSION` for one prebuilt crate. In an unprivileged
job, package and verify the crate, including any generated files. Check the artifact's
SHA-256 against that job's output before invoking the publisher. It accepts Cargo's
dirty marker for ignored inputs, checks the archive's commit and normalized package
identity, and sends the original bytes directly to the registry. Both a fresh upload
and a retry must match the index checksum before tagging. Keep the artifact for retries.

`publish` releases the crates of one commit (`--commit`, default `HEAD`), checked out in a
temporary worktree unless it is a clean `HEAD`. The batch is each `NAME@VERSION` given, as a
release record lists it, each of which must be that crate's version at the commit; or else each
publishable crate whose version there is not on the index, or whose archive on the index was
packaged from that commit (its `.cargo_vcs_info.json`), or names none but is tagged there. Any
other published version is another batch's. Crates go in dependency order: each one still to upload waits for the others still to upload that it depends on (normal and build) or names as a versioned dev-dependency, which `cargo publish` keeps and resolves on the registry. A dev-dependency stops waiting only when nothing else can go and a non-yanked published version satisfies its requirement and requested features (its own `features` and those the crate's `[features]` forward to it as `dep/feature` or `dep?/feature`, `dep` being its key), preferring a crate on the cycle. Mutual dev-dependencies that no published version meets have no order and fail `bump` (make one path-only). Each crate goes through three steps that
a rerun resumes from:

1. **Upload**: `cargo publish --locked`, then poll the index (backing off, up to 10 minutes) until
   it lists the version. The token comes from crates.io Trusted Publishing: GitHub Actions' OIDC
   token (`permissions: id-token: write`) for the registry's host, exchanged at
   `/api/v1/trusted_publishing/tokens` and revoked after the upload. `CARGO_REGISTRY_TOKEN` is used
   only for a crate's first version, before a trusted publisher can be configured for it.
2. **Tag**: push `<crate>-v<version>` at the commit to `origin`, only once the index lists the
   version, so tag-triggered workflows never ship a version that failed to publish.
3. **Release**: for a crate whose only version on the index is this one, first register its crates.io
   Trusted Publishing, unless an identical registration exists: this repository's workflow
   (`GITHUB_REPOSITORY`, `GITHUB_WORKFLOW_REF`) in the job's GitHub environment, read from the
   `environment` claim of its OIDC token (none when the job has no environment), with
   `CARGO_REGISTRY_TOKEN`, which needs crates.io's `trusted-publishing` scope. A released crate so
   always trusts the workflow, however the release ran, and a finished release needs no token once
   it is revoked. A first release, or recreating its lost GitHub Release, so has to run in the
   release workflow with `CARGO_REGISTRY_TOKEN`. Then create the tag's GitHub Release (`GITHUB_REPOSITORY`, `GITHUB_TOKEN`, and
   `GITHUB_API_URL` when not github.com) unless it exists, its notes the `--notes` file's text, then
   GitHub's generated notes since the crate's previous tag (`run` gives each crate its recorded
   notes alone instead, since generated notes would list every pull request since that tag, other
   crates' included). A prerelease version makes a
   prerelease, and no crate's release becomes the repository's Latest.

Before the first upload it checks every credential, and refuses a member whose tag (on `origin`
or local) or archive names another commit, a tag on the commit for a version published elsewhere,
and an untagged version published from an earlier commit in its history: that batch resumes with
`--commit` at its own commit, never by tagging a newer one. An untagged version published from a
commit outside that history, or one the repository lacks, is skipped with a warning. Publishing needs an http(s) index whose `config.json` names its
`api`; a non-crates.io one is passed to Cargo as the registry `rust2-release`.

## `run`

`run` is a release branch's one entry point, run by CI on each push to it. It never pushes to the
branch: every release lands as a pull request through the branch's own checks and merge queue,
with no ruleset bypass. It works on whichever branch is checked out, such as `main` or `stable`,
under a squash or merge-commit queue, in two steps:

1. **Publish merged releases.** Each release commit carries its unit's record at
   `.rust2-release/<slug>.json` in the workspace root, the authoritative list of its batch and each
   crate's GitHub Release notes. Each unit has its own file, so release pull requests for
   different units never edit the same record:

   ```json
   {"flow": "fix",
    "crates": [{"name": "moq-relay", "version": "0.17.19",
                "notes": "- fix(relay): drop stale routes (#6986)\n"}]}
   ```

   `run` walks the branch's first-parent commits that add or change a record, newest first, and
   trusts a record only when GitHub lists a merged pull request into the branch whose merge,
   squash, or rebase commit is that commit, opened by `--bot` from its own
   `release-pr/<branch>/<slug>` branch (in this repository, the slug the record's file names and
   its `flow` allows), and a fresh [plan](#what-it-plans) at that commit releases each member at
   its recorded version (or the batch already began publishing). A direct push, a promotion or
   back-merge carrying another branch's record, someone else's pull request, or a record a fresh
   plan disagrees with is skipped with a warning; the plan from `HEAD` covers its changes. Each
   trusted batch missing an upload, its tag at its own commit, or its GitHub Release is finished
   oldest first by [`publish`](#publish) at that commit, each crate's GitHub Release holding its
   recorded notes, and the fresh plan of each runs only once every older batch is finished, so an
   older batch's missing tag never stops a newer one. The walk stops at the newest trusted batch
   already finished, so a batch that fails to publish holds back every newer one until a rerun
   finishes it.
2. **Open or refresh release pull requests.** `run` plans `HEAD` once. For each ready
   [release unit](#release-units), it applies that plan and packages the unit in a scratch worktree
   (building into the workspace's own target directory), writes the unit's record, and commits
   both as `--bot` (its `noreply` email) on `HEAD`. Its pull request comes from
   `release-pr/<branch>/<slug>`, or
   `release-pr/<branch>/<workspace>/<slug>` for a workspace below the repository root, so the
   bot's branches never collide with a branch such as `release`. Titled
   `chore(release): <crate> <version>, ...`, its description lists each pull request (or commit
   naming none) in the unit as one line, then the unit's additions and breaks: under a
   merge-commit queue, a first-parent `Merge pull request #N` merge stands for the commits it
   merged, as `<its pull request's title> (#N)`. Each crate's
   record notes hold the same, filtered to that crate's own commits and findings, so a combined
   `fix` release never leaks one crate's lines into another's GitHub Release; a crate with no
   change of its own, moved by its group or a dependency, lists why it was released instead.
   - An open pull request for the unit whose branch, merged into `HEAD`, already makes the same
     tree is left alone, so its approvals stay; one that conflicts or whose release changed
     (another commit touched the unit, or its versions or lockfile moved) is force-pushed and
     retitled. Only the bot writes these branches; a push by anyone else is replaced.
   - The `fix` unit's pull request is set to land: auto-merge while its checks run, or, once it
     can merge now (which auto-merge refuses), straight into the merge queue, or merged where the
     branch has none. It uses the branch's merge queue method, or else the one merge method both
     its rules and the repository allow (more than one is an error). One already queued or set to
     auto-merge is left. `additive`, `breaking`, and `new` pull requests wait for a maintainer to
     merge them.
   - A unit whose crates a merged batch has yet to publish waits for it.
   - Closing a release pull request does not decline its release: the next run opens it again,
     so leave a gated one open, unmerged, until it should ship.
   - An open release pull request of the workspace whose unit is gone, published, emptied, or
     renamed, is closed and its branch deleted.

A crate held back by an upstream gated unit gets no pull request until that unit publishes. A
merged release publishes on the next run, which the merge's own push starts. A unit that fails
stops no other: the run finishes the rest, then fails naming each. A run whose `HEAD` is
behind the branch on `origin`, as a rerun of an older push's job is, publishes but leaves the
pull requests to the newer run, so it never pushes a stale release over a fresh one.
`--dry-run` reads GitHub and builds each release commit, but pushes, publishes, and changes
nothing on GitHub, reporting what it would do. `--json` prints the plan from `HEAD` on stdout, or nothing when
`HEAD` is behind the branch.

`run` needs a branch checked out (not a detached `HEAD`) with its full history and tags, `origin`
pushable by the bot for its `release-pr/` branches and tags, `GITHUB_REPOSITORY` and
`GITHUB_TOKEN` (the bot's, able to read rules and write pull requests; `GITHUB_GRAPHQL_URL` when
not github.com), `CARGO_REGISTRY_TOKEN` for a first release, and what [`publish`](#publish)
needs. A minimal workflow:

```yaml
name: release
on:
  push:
    branches: [main]
concurrency: release-main
jobs:
  release:
    runs-on: ubuntu-latest
    permissions:
      id-token: write
    steps:
      - id: app
        uses: actions/create-github-app-token@v2
        with:
          app-id: ${{ vars.RELEASE_APP_ID }}
          private-key: ${{ secrets.RELEASE_APP_KEY }}
      - uses: actions/checkout@v5
        with:
          fetch-depth: 0
          token: ${{ steps.app.outputs.token }}
      - uses: dtolnay/rust-toolchain@stable
      - uses: cachix/install-nix-action@v31
      - run: nix run github:kixel-ai/rust2#release -- run --bot '${{ steps.app.outputs.app-slug }}[bot]'
        env:
          GITHUB_TOKEN: ${{ steps.app.outputs.token }}
          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}
```

`concurrency` serializes runs so two never publish one batch. The App needs no bypass of the
branch's ruleset; it needs contents and pull request write access. Pull requests the App opens
start the branch's `pull_request` workflows, which a `GITHUB_TOKEN`-opened one would not.

## `verify`

`verify` is a required check for the merge queue (or pull request CI) of a branch `run` releases.
It reads `HEAD`, the queue's or pull request's merge commit, against its first parent, the branch
tip. A merge that adds or changes no record, or whose changed records list only published
versions (as a back-merge of another branch's release does), releases nothing and passes, so
`verify` can run on every queued pull request. Otherwise exactly one record may release, and
`verify` runs [`bump --unit`](#bump) for its unit on the first parent and writes its record as
`run` does: `HEAD`'s tree must equal that fresh release, byte for byte. A stale release pull request
(the branch moved past a crate in its unit, or its dependencies) or a forged or under-bumped one
fails, naming the paths that differ; the next `run` refreshes a stale one. The fresh bump packages
every crate it releases, so `verify` also checks that the batch builds against the staged registry.

`verify` reads the index but needs no GitHub credentials, so it fits read-only pull request
workflows:

```yaml
on:
  merge_group:
  pull_request:
jobs:
  verify:
    runs-on: ubuntu-latest
    permissions:
      contents: read
    steps:
      - uses: actions/checkout@v5
        with:
          fetch-depth: 0
      - uses: dtolnay/rust-toolchain@stable
      - uses: cachix/install-nix-action@v31
      - run: nix run github:kixel-ai/rust2#release -- verify
```
