//! `rust2-release plan`: every publishable crate's next version, and why.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result, bail};
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::api::{self, Finding, Source};
use crate::archive;
use crate::detect::{Changes, Commit, Repo};
use crate::external::{self, Bump};
use crate::git;
use crate::index::{self, Index};
use crate::solve::{self, Input, Level};
use crate::units::{self, Flow};
use crate::workspace::{Ceiling, Crate, Workspace};

/// The release plan, as `plan --json` prints it.
#[derive(Debug, Serialize, Deserialize)]
pub struct Plan {
	pub crates: Vec<CratePlan>,
	pub units: Vec<ReleaseUnit>,
	pub blocked: Vec<BlockedCrate>,
	/// Crates the registry lacks entirely, whose first upload needs a token because Trusted
	/// Publishing can be configured only for an existing crate. A crate with only prereleases
	/// published is `new` but already exists.
	#[serde(skip)]
	pub bootstrap: Vec<String>,
	#[serde(skip)]
	pub entries: BTreeMap<String, Vec<index::Entry>>,
}

/// A batch that can release independently.
#[derive(Debug, Serialize, Deserialize)]
pub struct ReleaseUnit {
	pub slug: String,
	pub flow: Flow,
	pub auto_merge: bool,
	pub crates: Vec<CratePlan>,
	pub commits: Vec<Commit>,
	pub additions: Vec<Finding>,
	pub breaks: Vec<Finding>,
}

/// A crate held back until its upstream release units publish.
#[derive(Debug, Serialize, Deserialize)]
pub struct BlockedCrate {
	pub name: String,
	pub blocked_by: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CratePlan {
	pub name: String,
	pub group: Option<String>,
	/// The latest non-yanked stable version on crates.io, if any.
	pub published: Option<String>,
	/// The manifest's version.
	pub current: String,
	pub next: String,
	pub kind: Kind,
	/// `next` is SemVer-incompatible with `published`.
	pub breaking: bool,
	/// How far the release moves the API: `fix`, `additive` (a compatible addition, a patch on
	/// `0.x`), or `breaking`. A first release is `additive`, and an unchanged crate `none`.
	pub level: Level,
	pub reasons: Vec<String>,
	/// Packaged code files changed since `published`, relative to the crate.
	pub changed_files: Vec<String>,
	/// Published manifest fields changed since `published`.
	pub manifest_changes: Vec<String>,
	/// Workspace requirements that reject the dependency's next version, for the bumper to raise.
	pub requirement_updates: Vec<RequirementUpdate>,
	/// A workspace dependency left this crate's requirement, so its public API needs a semver re-check.
	pub recheck: bool,
	/// Its library API was checked against the published one, as a changed library or a
	/// dependent of a breaking one.
	pub api_checked: bool,
	/// Each way `next` breaks callers of `published`, from the API checks and the check command.
	pub breaks: Vec<Finding>,
	/// Each compatible addition `next` makes to `published`'s API, from the same sources.
	pub additions: Vec<Finding>,
	/// Commits touching the crate since `published`, newest first.
	pub commits: Vec<Commit>,
	/// The `[workspace.metadata.release] policy` ceiling on it, for `plan --check`.
	#[serde(skip)]
	pub policy: Option<Ceiling>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RequirementUpdate {
	pub dependency: String,
	pub req: String,
	pub version: String,
}

/// Which part of the version moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
	None,
	Patch,
	Minor,
	Major,
	/// Never published: no bump is required beyond the workspace's version constraints.
	New,
}

fn kind(published: Option<&Version>, next: &Version) -> Kind {
	match published {
		None => Kind::New,
		Some(p) if p.major != next.major => Kind::Major,
		Some(p) if p.minor != next.minor => Kind::Minor,
		Some(p) if p != next => Kind::Patch,
		Some(_) => Kind::None,
	}
}

/// A crate's published entries, and its changes since the latest.
type Found = (Vec<index::Entry>, Changes);

/// Plan the workspace at `manifest` against `index`.
pub fn plan(manifest: Option<&Path>, index: &Index) -> Result<Plan> {
	plan_workspace(&Workspace::load(manifest)?, index, None)
}

/// Plan the workspace at `manifest` as promoting `rev` would leave it: a trial merge of `rev`
/// into `HEAD`, checked out in a scratch worktree, so the history scan sees `rev`'s commits.
/// The merge itself is no commit a release could cite, so no crate lists it.
pub fn candidate(manifest: Option<&Path>, index: &Index, rev: &str) -> Result<Plan> {
	let here = Workspace::load(manifest)?;
	let root = git::toplevel(&here.root)?;
	let relative =
		crate::workspace::strip_prefix(&here.root, &root).context("the workspace is outside its repository")?;
	let merge = git::trial_merge(&root, "HEAD", rev)?;
	let checkout = git::Checkout::worktree(&root, &merge)?;
	let mut workspace = Workspace::load(Some(&checkout.dir().join(relative).join("Cargo.toml")))?;
	// The worktree builds and caches into the workspace's own target directory, warm.
	workspace.target_dir = here.target_dir.clone();
	let mut plan = plan_workspace(&workspace, index, Some(&merge))?;
	for krate in &mut plan.crates {
		// The branch being promoted into sets the ceilings, not the promotion's own policy.
		krate.policy = here.ceiling(&krate.name);
	}
	Ok(plan)
}

/// Plan against the same workspace snapshot that the bumper will edit.
pub fn plan_workspace(workspace: &Workspace, index: &Index, trial: Option<&str>) -> Result<Plan> {
	let toplevel = std::process::Command::new("git")
		.arg("-C")
		.arg(&workspace.root)
		.args(["rev-parse", "--show-toplevel"])
		.output()?;
	if !toplevel.status.success() {
		bail!("{} is not in a git repository", workspace.root.display());
	}
	let git_root = crate::workspace::canonicalize(String::from_utf8(toplevel.stdout)?.trim())?;
	let crates: Vec<_> = workspace.crates.iter().filter(|c| c.publish).collect();
	let repo = Repo {
		root: &git_root,
		workspace: &workspace.root,
	};

	// Each crate's index lookup is independent, so they run at once.
	let entries: Vec<Vec<index::Entry>> = std::thread::scope(|scope| {
		let handles: Vec<_> = crates
			.iter()
			.map(|krate| {
				scope.spawn(move || {
					index
						.versions(&krate.name)
						.with_context(|| format!("looking up {} in the index", krate.name))
				})
			})
			.collect();
		handles
			.into_iter()
			.map(|h| h.join().expect("an index thread panicked"))
			.collect::<Result<_>>()
	})?;
	let published: Vec<(String, index::Entry)> = crates
		.iter()
		.zip(&entries)
		.filter_map(|(krate, entries)| Some((krate.name.clone(), index::latest(entries)?.clone())))
		.collect();
	let baselines = archive::load(
		index,
		&workspace.root,
		&workspace.target_dir.join("rust2-release/crates"),
		&published,
	)?;

	// The git reads every crate's comparison shares, made once for them all.
	let compared: Vec<(&Crate, &Version)> = crates
		.iter()
		.zip(&entries)
		.filter(|(krate, _)| baselines.crates.contains_key(&krate.name))
		.filter_map(|(krate, entries)| Some((*krate, &index::latest(entries)?.vers)))
		.collect();
	let history = repo.history(&compared)?;

	// Each crate's comparison is independent too.
	let found: Vec<Result<Found>> = std::thread::scope(|scope| {
		let handles: Vec<_> = crates
			.iter()
			.zip(entries)
			.map(|(krate, entries)| {
				let (repo, baselines, history) = (&repo, &baselines, &history);
				scope.spawn(move || -> Result<_> {
					let (Some(latest), Some(baseline)) = (index::latest(&entries), baselines.crates.get(&krate.name))
					else {
						return Ok((entries, Changes::default()));
					};
					let nested: Vec<&Path> = workspace
						.crates
						.iter()
						.filter(|c| c.dir != krate.dir && crate::workspace::strip_prefix(&c.dir, &krate.dir).is_some())
						.map(|c| c.dir.as_path())
						.collect();
					let changes = repo
						.changes(history, krate, &nested, &latest.vers, baseline)
						.with_context(|| format!("detecting changes in {}", krate.name))?;
					Ok((entries, changes))
				})
			})
			.collect();
		handles
			.into_iter()
			.map(|h| h.join().expect("a detection thread panicked"))
			.collect()
	});

	let mut inputs = Vec::new();
	let mut details = Vec::new();
	let normal = crates.iter().map(|c| workspace.edges(c)).collect::<Result<Vec<_>>>()?;
	for ((krate, found), deps) in crates.iter().zip(found).zip(&normal) {
		let (entries, changes) = found?;
		let published = index::latest(&entries).map(|e| e.vers.clone());
		if let Some(p) = &published
			&& krate.version < *p
		{
			bail!(
				"{} is at {} in its manifest, behind {p} on crates.io",
				krate.name,
				krate.version
			);
		}
		inputs.push(Input {
			name: krate.name.clone(),
			current: krate.version.clone(),
			published: published.clone(),
			inherits_version: krate.inherits_version,
			group: workspace.group_of(&krate.name).map(str::to_string),
			artifact: krate.artifact,
			deps: deps.iter().map(|d| (d.package.clone(), d.req.clone())).collect(),
			changed: changes.changed(),
			breaking: changes.breaking(),
			floors: Vec::new(),
			exposes: Vec::new(),
		});
		details.push((entries, changes));
	}

	let mut breaks: Vec<Vec<Finding>> = vec![Vec::new(); inputs.len()];
	let mut additions: Vec<Vec<Finding>> = vec![Vec::new(); inputs.len()];
	let external = |message| Finding {
		source: Source::External,
		id: None,
		message,
		items: Vec::new(),
	};
	if let Some(command) = &workspace.config.check {
		for (package, finding) in external::run(command, &workspace.root, &workspace.target_dir)? {
			let Some(i) = inputs.iter().position(|input| input.name == package) else {
				bail!("the check command names {package}, which is not a published workspace crate");
			};
			let (level, bump) = match finding.bump {
				Bump::None => continue,
				Bump::Patch => (Level::Fix, "patch"),
				Bump::Minor => (Level::Additive, "minor"),
				Bump::Major => (Level::Breaking, "major"),
			};
			inputs[i].floors.push((level, format!("check: {bump}")));
			breaks[i].extend(finding.breaks.into_iter().map(external));
			additions[i].extend(finding.additions.into_iter().map(external));
		}
	}

	// A crate on a nightly other than its release's, as a `rustc_private` crate after a nightly
	// bump, may have a baseline that no longer builds.
	let nightly = repo.nightly()?;
	let nightly_moved: Vec<bool> = crates
		.iter()
		.zip(&inputs)
		.map(|(krate, input)| match (&nightly, &input.published) {
			(Some(nightly), Some(published)) if baselines.crates.contains_key(&krate.name) => {
				repo.nightly_moved(nightly, &history, &krate.name, published)
			}
			_ => Ok(false),
		})
		.collect::<Result<_>>()?;

	// Check each changed library's API, then each library depending on one that breaks, until
	// no break reaches a crate not yet checked. A crate already releasing as `breaking` on a
	// nightly other than its release's skips them: they cannot raise its level, and its
	// published archive may not build on the new toolchain.
	let deps = solve::closure(&inputs);
	let mut checked = vec![false; inputs.len()];
	let has_api = |krate: &crate::workspace::Crate| krate.targets.iter().any(|t| api::has_api(&t.kind));
	// A library dropped since its release breaks every caller; one added breaks none, and adds API.
	for (i, krate) in crates.iter().enumerate() {
		let Some(base) = baselines.crates.get(&krate.name) else {
			continue;
		};
		// A package without a library still has features `cargo install --features` selects;
		// a library's are checked with its API.
		if !has_api(&base.krate) && !has_api(krate) {
			let feature = |message| Finding {
				source: Source::Feature,
				id: None,
				message,
				items: Vec::new(),
			};
			let (lost, gained) = api::features(&base.krate.features, &krate.features);
			if !lost.is_empty() {
				inputs[i].floors.push((Level::Breaking, "feature compatibility".into()));
			}
			if !gained.is_empty() {
				inputs[i].floors.push((Level::Additive, "feature added".into()));
			}
			breaks[i].extend(lost.into_iter().map(feature));
			additions[i].extend(gained.into_iter().map(feature));
		}
		let (level, why, found, list) = match (has_api(&base.krate), has_api(krate)) {
			(true, false) => (Level::Breaking, "library removed", "removed", &mut breaks),
			(false, true) => (Level::Additive, "library added", "added", &mut additions),
			_ => continue,
		};
		inputs[i].floors.push((level, why.into()));
		list[i].push(Finding {
			source: Source::Library,
			id: None,
			message: format!("the library target was {found}"),
			items: Vec::new(),
		});
	}
	let mut outputs = loop {
		let outputs = solve::solve(&inputs);
		let breaking: Vec<bool> = inputs
			.iter()
			.zip(&outputs)
			.map(|(input, output)| {
				input
					.published
					.as_ref()
					.is_some_and(|p| solve::incompatible(p, &output.next))
			})
			.collect();
		let todo: Vec<usize> = (0..inputs.len())
			.filter(|&i| {
				!checked[i]
					&& !(nightly_moved[i] && outputs[i].level == Level::Breaking)
					&& baselines.crates.get(&crates[i].name).is_some_and(|b| has_api(&b.krate))
					&& has_api(crates[i])
					&& (details[i].1.changed() || outputs[i].recheck || deps[i].iter().any(|&j| breaking[j]))
			})
			.collect();
		if todo.is_empty() {
			break outputs;
		}
		let selected: Vec<_> = todo.iter().map(|&i| crates[i]).collect();
		let mut reports = api::check(workspace, &baselines, &selected)?;
		for i in todo {
			checked[i] = true;
			let report = reports.remove(&crates[i].name).expect("every checked crate reports");
			for found in &report.breaks {
				let why = match found.source {
					Source::CargoSemverChecks => format!("API: {}", found.id.as_deref().unwrap_or_default()),
					Source::Feature => "feature compatibility".into(),
					Source::PublicDependency => "public dependency moved".into(),
					Source::External | Source::Library | Source::Rustdoc => {
						unreachable!("the API checks report no {:?} break", found.source)
					}
				};
				inputs[i].floors.push((Level::Breaking, why));
			}
			for found in &report.additions {
				let why = match found.source {
					Source::CargoSemverChecks => format!("API: {}", found.id.as_deref().unwrap_or_default()),
					Source::Rustdoc => "API added".into(),
					Source::Feature => "feature added".into(),
					Source::PublicDependency | Source::External | Source::Library => {
						unreachable!("the API checks report no {:?} addition", found.source)
					}
				};
				inputs[i].floors.push((Level::Additive, why));
			}
			breaks[i].extend(report.breaks);
			additions[i].extend(report.additions);
			inputs[i].exposes = report.exposes;
		}
	};
	for (i, output) in outputs.iter_mut().enumerate() {
		if nightly_moved[i] && !checked[i] && output.level == Level::Breaking && has_api(crates[i]) {
			output
				.reasons
				.push("API checks skipped: nightly changed since release".into());
		}
	}
	for (input, crate_breaks) in inputs.iter().zip(&mut breaks) {
		for (dep, req) in &input.exposes {
			let next = &outputs[inputs.iter().position(|i| &i.name == dep).expect("a workspace crate")].next;
			if !req.matches(next) {
				crate_breaks.push(Finding {
					source: Source::PublicDependency,
					id: None,
					message: format!(
						"public API exposes {dep}, whose next version {next} is outside the published API's {req}"
					),
					items: Vec::new(),
				});
			}
		}
	}

	let dev = crates
		.iter()
		.map(|c| workspace.dev_edges(c))
		.collect::<Result<Vec<_>>>()?;
	let entries: Vec<_> = details.iter().map(|(entries, _)| entries.as_slice()).collect();
	let dependencies: Vec<_> = normal
		.into_iter()
		.zip(dev)
		.map(|(mut normal, dev)| {
			normal.extend(dev);
			normal
		})
		.collect();
	let (units, blocked) = units::partition(&inputs, &outputs, &dependencies, &entries);
	let mut plans = Vec::new();
	let mut bootstrap = Vec::new();
	let mut published_entries = BTreeMap::new();
	for (((((input, output), (entries, mut changes)), breaks), additions), api_checked) in inputs
		.into_iter()
		.zip(outputs)
		.zip(details)
		.zip(breaks)
		.zip(additions)
		.zip(checked)
	{
		if entries.is_empty() {
			bootstrap.push(input.name.clone());
		}
		let published = input.published.as_ref();
		if published != Some(&output.next)
			&& let Some(taken) = entries.iter().find(|e| e.vers == output.next)
		{
			// The stable line is planned; a prerelease already published, or a yanked version,
			// cannot publish again.
			let state = if taken.yanked {
				"yanked"
			} else {
				"a prerelease no plan covers"
			};
			bail!(
				"{} {} is already on crates.io ({state}); bump its manifest past it",
				input.name,
				output.next
			);
		}
		let breaking = published.is_some_and(|p| solve::incompatible(p, &output.next));
		if let Some(trial) = trial {
			changes.commits.retain(|c| c.sha != trial);
		}
		published_entries.insert(input.name.clone(), entries);
		plans.push(CratePlan {
			kind: kind(published, &output.next),
			breaking,
			// A first release breaks no one but adds its whole API.
			level: if published.is_some() {
				output.level
			} else {
				Level::Additive
			},
			policy: workspace.ceiling(&input.name),
			published: published.map(Version::to_string),
			current: input.current.to_string(),
			next: output.next.to_string(),
			name: input.name,
			group: input.group,
			reasons: output.reasons,
			changed_files: changes.files,
			manifest_changes: changes.manifest,
			requirement_updates: output
				.updates
				.into_iter()
				.map(|u| RequirementUpdate {
					dependency: u.dependency,
					req: u.req.to_string(),
					version: u.version.to_string(),
				})
				.collect(),
			recheck: output.recheck,
			api_checked,
			breaks,
			additions,
			commits: changes.commits,
		});
	}
	let units = units
		.into_iter()
		.map(|unit| {
			let crates: Vec<_> = unit.members.iter().map(|&i| plans[i].clone()).collect();
			let mut pulls = BTreeSet::new();
			let mut shas = BTreeSet::new();
			let commits = crates
				.iter()
				.flat_map(|c| &c.commits)
				.filter(|c| match c.pr {
					Some(pr) => pulls.insert(pr),
					None => shas.insert(c.sha.as_str()),
				})
				.cloned()
				.collect();
			ReleaseUnit {
				slug: unit.slug,
				flow: unit.flow,
				auto_merge: unit.flow.auto_merge(),
				commits,
				additions: crates.iter().flat_map(|c| c.additions.iter().cloned()).collect(),
				breaks: crates.iter().flat_map(|c| c.breaks.iter().cloned()).collect(),
				crates,
			}
		})
		.collect();
	Ok(Plan {
		crates: plans,
		units,
		blocked: blocked
			.into_iter()
			.map(|(i, blocked_by)| BlockedCrate {
				name: crates[i].name.clone(),
				blocked_by,
			})
			.collect(),
		bootstrap,
		entries: published_entries,
	})
}

impl Plan {
	/// A table of every crate, then the crates whose bump breaks and those released first.
	pub fn summary(&self) -> String {
		let rows: Vec<[String; 8]> = self
			.crates
			.iter()
			.map(|c| {
				let name = |v: serde_json::Value| v.as_str().unwrap_or_default().to_string();
				let kind = name(serde_json::to_value(c.kind).expect("a kind serializes"));
				let level = name(serde_json::to_value(c.level).expect("a level serializes"));
				[
					c.name.clone(),
					c.published.clone().unwrap_or_else(|| "-".into()),
					c.current.clone(),
					c.next.clone(),
					kind,
					level,
					c.group.clone().unwrap_or_else(|| "-".into()),
					if c.reasons.is_empty() {
						"-".into()
					} else {
						c.reasons.join("; ")
					},
				]
			})
			.collect();
		let header = [
			"crate",
			"published",
			"current",
			"next",
			"kind",
			"level",
			"group",
			"reason",
		]
		.map(String::from);
		let mut widths = header.clone().map(|h| h.len());
		for row in &rows {
			for (width, cell) in widths.iter_mut().zip(row) {
				*width = (*width).max(cell.len());
			}
		}
		let mut out = String::new();
		for row in std::iter::once(&header).chain(&rows) {
			let line: Vec<String> = row
				.iter()
				.zip(widths)
				.map(|(cell, width)| format!("{cell:width$}"))
				.collect();
			writeln!(out, "{}", line.join("  ").trim_end()).unwrap();
		}
		let breaking: Vec<&str> = self
			.crates
			.iter()
			.filter(|c| c.breaking)
			.map(|c| c.name.as_str())
			.collect();
		if !breaking.is_empty() {
			writeln!(out, "\nbreaking: {}", breaking.join(", ")).unwrap();
		}
		if !self.bootstrap.is_empty() {
			writeln!(
				out,
				"\nfirst publish, with a token and then a Trusted Publishing registration: {}",
				self.bootstrap.join(", ")
			)
			.unwrap();
		}
		for unit in &self.units {
			let names: Vec<_> = unit.crates.iter().map(|c| c.name.as_str()).collect();
			writeln!(out, "\n{}: {}", unit.slug, names.join(", ")).unwrap();
		}
		for held in &self.blocked {
			writeln!(out, "\n{} waits for {}", held.name, held.blocked_by.join(", ")).unwrap();
		}
		out
	}

	/// Fail naming every crate whose level exceeds its ceiling: its `policy` entry when `policy`
	/// is set, `max` when given, and the stricter of the two when both apply.
	pub fn check(&self, policy: bool, max: Option<Ceiling>) -> Result<()> {
		let mut offenders = Vec::new();
		for c in &self.crates {
			let ceiling = [policy.then_some(c.policy).flatten(), max].into_iter().flatten().min();
			let Some(ceiling) = ceiling.filter(|ceiling| c.level > ceiling.level()) else {
				continue;
			};
			let level = serde_json::to_value(c.level).expect("a level serializes");
			let mut why: Vec<String> = Vec::new();
			let list = |findings: &[Finding]| -> Vec<String> {
				findings
					.iter()
					.map(|f| match f.items.as_slice() {
						[] => f.message.clone(),
						items => format!("{} ({})", f.message, items.join(", ")),
					})
					.collect()
			};
			if c.kind == Kind::New {
				why.push("first release".into());
			}
			if !c.breaks.is_empty() {
				why.push(format!("breaks: {}", list(&c.breaks).join("; ")));
			}
			if c.level < Level::Breaking && !c.additions.is_empty() {
				why.push(format!("additions: {}", list(&c.additions).join("; ")));
			}
			if why.is_empty() {
				why.push(format!("reasons: {}", c.reasons.join("; ")));
			}
			offenders.push(format!(
				"{} {} -> {} is {}, above its {ceiling} ceiling: {}",
				c.name,
				c.published.as_deref().unwrap_or("-"),
				c.next,
				level.as_str().unwrap_or_default(),
				why.join("; ")
			));
		}
		if !offenders.is_empty() {
			bail!("the plan exceeds its ceilings:\n  {}", offenders.join("\n  "));
		}
		Ok(())
	}
}
