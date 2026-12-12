//! The workspace as `cargo metadata` reports it, and its optional `[workspace.metadata.release]`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use semver::{Version, VersionReq};
use serde::Deserialize;

use crate::solve::Level;

/// `path` resolved, without the `\\?\` prefix Windows adds, since Git and Cargo report and match
/// `C:\` paths: `cargo package` given a `\\?\` manifest finds none of its files in Git. A path
/// past `MAX_PATH` keeps it, since only the prefix reaches it without long-path support.
pub fn canonicalize(path: impl AsRef<Path>) -> std::io::Result<PathBuf> {
	let path = std::fs::canonicalize(path)?;
	#[cfg(windows)]
	if let Some(std::path::Component::Prefix(prefix)) = path.components().next()
		&& let std::path::Prefix::VerbatimDisk(_) = prefix.kind()
		&& let Some(rest) = path.to_str().and_then(|p| p.strip_prefix(r"\\?\"))
		&& rest.encode_utf16().count() < 260
	{
		return Ok(PathBuf::from(rest));
	}
	Ok(path)
}

/// `path` below `base`, like [`Path::strip_prefix`] but reading `\\?\C:\` and `C:\` as one
/// drive, since [`canonicalize`] keeps the verbatim prefix only on a path past `MAX_PATH`, so a
/// root under the limit may hold a member over it.
pub fn strip_prefix<'a>(path: &'a Path, base: &Path) -> Option<&'a Path> {
	let mut rest = path.components();
	for want in base.components() {
		let have = rest.next()?;
		if !same(have, want) {
			return None;
		}
	}
	Some(rest.as_path())
}

fn same(a: std::path::Component, b: std::path::Component) -> bool {
	#[cfg(windows)]
	if let (std::path::Component::Prefix(a), std::path::Component::Prefix(b)) = (a, b) {
		use std::path::Prefix::{Disk, VerbatimDisk};
		let drive = |p: std::path::Prefix| match p {
			Disk(d) | VerbatimDisk(d) => Some(d.to_ascii_uppercase()),
			_ => None,
		};
		if let (Some(x), Some(y)) = (drive(a.kind()), drive(b.kind())) {
			return x == y;
		}
	}
	a == b
}

/// A workspace member.
#[derive(Debug)]
pub struct Crate {
	pub name: String,
	pub version: Version,
	/// Whether this member takes its version from `[workspace.package]`.
	pub inherits_version: bool,
	/// The directory holding its manifest.
	pub dir: PathBuf,
	pub publish: bool,
	/// Ships a `bin`, `cdylib`, or `staticlib`.
	pub artifact: bool,
	pub deps: Vec<Dep>,
	pub features: BTreeMap<String, Vec<String>>,
	pub edition: String,
	pub rust_version: Option<String>,
	pub links: Option<String>,
	/// The library, binaries, and build script it ships, not its tests, benches, or examples.
	pub targets: BTreeSet<Target>,
}

/// A shipped build target, with its source relative to the crate.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Target {
	pub name: String,
	pub kind: Vec<String>,
	pub crate_types: Vec<String>,
	pub src_path: String,
	pub edition: String,
	pub required_features: Vec<String>,
}

/// A dependency as Cargo resolves it from a manifest.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dep {
	/// The package name, not the key it is renamed to.
	pub package: String,
	pub rename: Option<String>,
	pub req: String,
	/// `normal`, `build`, or `dev`.
	pub kind: String,
	pub optional: bool,
	pub default_features: bool,
	pub features: Vec<String>,
	pub target: Option<String>,
	/// Whether it names another crate by path.
	pub path: bool,
}

/// A packaged dependency on a publishable workspace member.
pub struct PathDependency {
	pub package: String,
	/// The key the dependent renames it to.
	pub rename: Option<String>,
	pub req: VersionReq,
	pub features: Vec<String>,
}

/// How an error names it: its key and package, requirement, and requested features.
impl std::fmt::Display for PathDependency {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		if let Some(key) = &self.rename {
			write!(f, "{key} ({}) ", self.package)?;
		} else {
			write!(f, "{} ", self.package)?;
		}
		write!(f, "{}", self.req)?;
		if !self.features.is_empty() {
			write!(f, " with features {}", self.features.join(", "))?;
		}
		Ok(())
	}
}

/// The optional `[workspace.metadata.release]` table.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Config {
	/// Named sets of crates sharing one `MAJOR.MINOR`, each with its own patch.
	#[serde(default)]
	pub groups: BTreeMap<String, Vec<String>>,
	/// Run after the bumper edits manifests.
	pub post_bump: Option<Vec<String>>,
	/// An external semver checker.
	pub check: Option<Vec<String>>,
	/// The highest level each crate or group may release at, and `default` for the rest, which
	/// `plan --check` enforces.
	#[serde(default)]
	pub policy: BTreeMap<String, Ceiling>,
}

/// The highest level a crate may release at, in a policy or `plan --max`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ceiling {
	Fix,
	Additive,
	Breaking,
}

impl Ceiling {
	pub fn level(self) -> Level {
		match self {
			Ceiling::Fix => Level::Fix,
			Ceiling::Additive => Level::Additive,
			Ceiling::Breaking => Level::Breaking,
		}
	}
}

impl std::fmt::Display for Ceiling {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		f.write_str(match self {
			Ceiling::Fix => "fix",
			Ceiling::Additive => "additive",
			Ceiling::Breaking => "breaking",
		})
	}
}

impl std::str::FromStr for Ceiling {
	type Err = anyhow::Error;

	fn from_str(s: &str) -> Result<Self> {
		Ceiling::deserialize(serde::de::value::StrDeserializer::<serde::de::value::Error>::new(s))
			.map_err(|_| anyhow::anyhow!("{s} is not fix, additive, or breaking"))
	}
}

#[derive(Debug)]
pub struct Workspace {
	pub root: PathBuf,
	/// Cargo's target directory, where planning caches downloaded baselines.
	pub target_dir: PathBuf,
	pub crates: Vec<Crate>,
	pub config: Config,
}

#[derive(Deserialize)]
struct Metadata {
	packages: Vec<Package>,
	workspace_root: PathBuf,
	target_directory: PathBuf,
	metadata: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct Package {
	name: String,
	version: Version,
	manifest_path: PathBuf,
	publish: Option<Vec<String>>,
	targets: Vec<MetaTarget>,
	dependencies: Vec<MetaDep>,
	features: BTreeMap<String, Vec<String>>,
	edition: String,
	rust_version: Option<String>,
	links: Option<String>,
}

#[derive(Deserialize)]
struct MetaTarget {
	name: String,
	kind: Vec<String>,
	crate_types: Vec<String>,
	src_path: PathBuf,
	edition: String,
	#[serde(default, rename = "required-features")]
	required_features: Vec<String>,
}

/// Run `cargo metadata --no-deps` with `args` from `dir`, and read every package it lists.
///
/// `dir` picks the `.cargo/config.toml` and rustup toolchain override that apply, so it is the
/// workspace's own directory even when the manifest lives elsewhere.
pub fn metadata(
	dir: &Path,
	args: &[&std::ffi::OsStr],
) -> Result<(Vec<Crate>, PathBuf, PathBuf, Option<serde_json::Value>)> {
	let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
	cargo.current_dir(dir);
	let output = cargo
		.args(["metadata", "--no-deps", "--format-version", "1"])
		.args(args)
		.output()
		.context("running cargo metadata")?;
	ensure!(
		output.status.success(),
		"cargo metadata failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	let meta: Metadata = serde_json::from_slice(&output.stdout).context("parsing cargo metadata")?;
	Ok((
		crates(meta.packages),
		meta.workspace_root,
		meta.target_directory,
		meta.metadata,
	))
}

fn crates(packages: Vec<Package>) -> Vec<Crate> {
	let mut crates: Vec<Crate> = packages
		.into_iter()
		.map(|p| {
			let dir = p
				.manifest_path
				.parent()
				.expect("a manifest has a directory")
				.to_path_buf();
			let artifact = p
				.targets
				.iter()
				.flat_map(|t| &t.kind)
				.any(|k| matches!(k.as_str(), "bin" | "cdylib" | "staticlib"));
			let targets = p
				.targets
				.into_iter()
				.filter(|t| {
					!t.kind
						.iter()
						.any(|k| matches!(k.as_str(), "test" | "bench" | "example"))
				})
				.map(|t| Target {
					src_path: t
						.src_path
						.strip_prefix(&dir)
						.map_or_else(|_| t.src_path.display().to_string(), |p| p.display().to_string()),
					name: t.name,
					kind: t.kind,
					crate_types: t.crate_types,
					edition: t.edition,
					required_features: t.required_features,
				})
				.collect();
			Crate {
				name: p.name,
				version: p.version,
				// Cargo metadata flattens inheritance. Workspace::load reads the manifests.
				inherits_version: false,
				dir,
				// `publish = false` lists no registry; any list without crates.io skips it too.
				publish: p.publish.is_none_or(|r| r.iter().any(|r| r == "crates-io")),
				artifact,
				deps: p
					.dependencies
					.into_iter()
					.map(|d| Dep {
						package: d.name,
						rename: d.rename,
						req: d.req,
						kind: d.kind.unwrap_or_else(|| "normal".into()),
						optional: d.optional,
						default_features: d.uses_default_features,
						features: d.features,
						target: d.target,
						path: d.path.is_some(),
					})
					.collect(),
				features: p.features,
				edition: p.edition,
				rust_version: p.rust_version,
				links: p.links,
				targets,
			}
		})
		.collect();
	crates.sort_by(|a, b| a.name.cmp(&b.name));
	crates
}

#[derive(Deserialize)]
struct MetaDep {
	name: String,
	rename: Option<String>,
	req: String,
	kind: Option<String>,
	optional: bool,
	uses_default_features: bool,
	features: Vec<String>,
	target: Option<String>,
	path: Option<PathBuf>,
}

impl Workspace {
	/// Read the workspace at `manifest`, or the one around the current directory.
	pub fn load(manifest: Option<&Path>) -> Result<Self> {
		let manifest = manifest
			.map(|m| canonicalize(m).with_context(|| format!("reading {}", m.display())))
			.transpose()?;
		let mut args: Vec<&std::ffi::OsStr> = vec!["--locked".as_ref()];
		if let Some(manifest) = &manifest {
			args.extend(["--manifest-path".as_ref(), manifest.as_os_str()]);
		}
		let dir = match manifest.as_deref().and_then(Path::parent) {
			Some(dir) => dir.to_path_buf(),
			None => std::env::current_dir()?,
		};
		let (mut crates, root, target_dir, meta) = metadata(&dir, &args)?;
		// Git and cargo report resolved paths, so compare against resolved ones.
		for krate in &mut crates {
			krate.dir = canonicalize(&krate.dir)?;
			let path = krate.dir.join("Cargo.toml");
			let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
			let doc: toml::Table = text.parse().with_context(|| format!("parsing {}", path.display()))?;
			krate.inherits_version = doc
				.get("package")
				.and_then(|p| p.get("version"))
				.and_then(|v| v.get("workspace"))
				.and_then(toml::Value::as_bool)
				== Some(true);
		}
		Self::new(canonicalize(root)?, target_dir, crates, meta)
	}

	fn new(root: PathBuf, target_dir: PathBuf, crates: Vec<Crate>, meta: Option<serde_json::Value>) -> Result<Self> {
		let config = match meta.as_ref().and_then(|m| m.get("release")) {
			None => Config::default(),
			Some(value) => Config::deserialize(value).context("invalid [workspace.metadata.release]")?,
		};
		let workspace = Workspace {
			root,
			target_dir,
			crates,
			config,
		};
		workspace.validate()?;
		Ok(workspace)
	}

	pub fn get(&self, name: &str) -> Option<&Crate> {
		self.crates.iter().find(|c| c.name == name)
	}

	/// The policy ceiling on `name`: its own entry, its group's, or the `default`, if any.
	pub fn ceiling(&self, name: &str) -> Option<Ceiling> {
		let policy = &self.config.policy;
		policy
			.get(name)
			.or_else(|| self.group_of(name).and_then(|g| policy.get(g)))
			.or_else(|| policy.get("default"))
			.copied()
	}

	/// The group each crate belongs to.
	pub fn group_of(&self, name: &str) -> Option<&str> {
		self.config
			.groups
			.iter()
			.find(|(_, members)| members.iter().any(|m| m == name))
			.map(|(g, _)| g.as_str())
	}

	fn validate(&self) -> Result<()> {
		let config = &self.config;
		for (key, command) in [("post-bump", &config.post_bump), ("check", &config.check)] {
			if let Some(command) = command {
				ensure!(
					command.first().is_some_and(|program| !program.is_empty()),
					"[workspace.metadata.release] {key} must name a program as its first element"
				);
			}
		}
		let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
		for (group, members) in &config.groups {
			ensure!(
				!members.is_empty(),
				"[workspace.metadata.release] group {group} has no members"
			);
			let mut lines = BTreeSet::new();
			for member in members {
				if let Some(other) = seen.insert(member, group) {
					ensure!(
						other != group,
						"[workspace.metadata.release] group {group} lists {member} twice"
					);
					bail!("[workspace.metadata.release] {member} is in both group {other} and group {group}");
				}
				let Some(krate) = self.get(member) else {
					bail!("[workspace.metadata.release] group {group} names {member}, which is not a workspace member");
				};
				ensure!(
					krate.publish,
					"[workspace.metadata.release] group {group} names {member}, which is not published"
				);
				lines.insert((krate.version.major, krate.version.minor));
			}
			if lines.len() > 1 {
				let versions: Vec<String> = members
					.iter()
					.map(|m| format!("{m} {}", self.get(m).unwrap().version))
					.collect();
				bail!(
					"[workspace.metadata.release] group {group} must share one MAJOR.MINOR, but has {}",
					versions.join(", ")
				);
			}
		}
		for (name, ceiling) in &config.policy {
			if name == "default" {
				continue;
			}
			let group = config.groups.get(name);
			let Some(krate) = self.get(name) else {
				ensure!(
					group.is_some(),
					"[workspace.metadata.release] policy names {name}, which is neither a group nor a workspace member"
				);
				continue;
			};
			if let Some(members) = group {
				ensure!(
					members.contains(name),
					"[workspace.metadata.release] policy names {name}, both a group and a crate outside it"
				);
			}
			ensure!(
				krate.publish,
				"[workspace.metadata.release] policy names {name}, which is not published"
			);
			if let Some(group) = self.group_of(name)
				&& let Some(theirs) = config.policy.get(group)
			{
				ensure!(
					theirs == ceiling,
					"[workspace.metadata.release] policy gives {name} {ceiling} but its group {group} {theirs}"
				);
			}
		}
		Ok(())
	}

	/// Each publishable crate's normal and build dependencies on other publishable members.
	pub fn edges(&self, krate: &Crate) -> Result<Vec<PathDependency>> {
		self.path_edges(krate, false)
	}

	/// The versioned dev-dependencies that Cargo keeps when packaging.
	pub fn dev_edges(&self, krate: &Crate) -> Result<Vec<PathDependency>> {
		self.path_edges(krate, true)
	}

	fn path_edges(&self, krate: &Crate, dev: bool) -> Result<Vec<PathDependency>> {
		let mut edges = Vec::new();
		for dep in &krate.deps {
			if !dep.path || (dep.kind == "dev") != dev || dev && (dep.req == "*" || dep.package == krate.name) {
				continue;
			}
			let Some(target) = self.get(&dep.package).filter(|t| t.publish) else {
				continue;
			};
			let req = VersionReq::parse(&dep.req)
				.with_context(|| format!("{}'s requirement on {}", krate.name, dep.package))?;
			edges.push(PathDependency {
				package: target.name.clone(),
				rename: dep.rename.clone(),
				req,
				features: effective_features(krate, dep),
			});
		}
		Ok(edges)
	}
}

/// The features a dependency is asked for: its own `features`, plus each the crate's `[features]`
/// forward to it as `key/feature` or `key?/feature`, `key` being its rename or package name.
fn effective_features(krate: &Crate, dep: &Dep) -> Vec<String> {
	let key = dep.rename.as_deref().unwrap_or(&dep.package);
	let forwarded = krate.features.values().flatten().filter_map(|item| {
		let (name, feature) = item.split_once('/')?;
		(name.strip_suffix('?').unwrap_or(name) == key).then_some(feature)
	});
	let mut features = dep.features.clone();
	features.extend(forwarded.map(str::to_string));
	features.sort();
	features.dedup();
	features
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn forwarded_features_reach_only_the_dependency_they_name() {
		let dep = |package: &str, rename: Option<&str>, features: &[&str]| Dep {
			package: package.into(),
			rename: rename.map(Into::into),
			req: "0.1".into(),
			kind: "dev".into(),
			optional: false,
			default_features: true,
			features: features.iter().map(|f| f.to_string()).collect(),
			target: None,
			path: true,
		};
		let krate = Crate {
			name: "a".into(),
			version: Version::new(0, 1, 0),
			inherits_version: false,
			dir: PathBuf::new(),
			publish: true,
			artifact: false,
			deps: Vec::new(),
			features: [
				("x", vec!["b/one", "dep:b", "c/other"]),
				("y", vec!["b?/two", "b/one", "bb/three"]),
				("z", vec!["b"]),
			]
			.into_iter()
			.map(|(k, v)| (k.to_string(), v.into_iter().map(String::from).collect()))
			.collect(),
			edition: "2024".into(),
			rust_version: None,
			links: None,
			targets: BTreeSet::new(),
		};
		assert_eq!(
			effective_features(&krate, &dep("b", None, &["own"])),
			["one", "own", "two"]
		);
		assert_eq!(effective_features(&krate, &dep("beta", Some("bb"), &[])), ["three"]);
		assert_eq!(effective_features(&krate, &dep("bb", None, &[])), ["three"]);
	}

	#[test]
	fn strip_prefix_matches_whole_components() {
		let p = |s: &str| PathBuf::from(s);
		assert_eq!(strip_prefix(&p("/w/a/b"), &p("/w")), Some(Path::new("a/b")));
		assert_eq!(strip_prefix(&p("/w/a"), &p("/w/a")), Some(Path::new("")));
		assert_eq!(strip_prefix(&p("/wx/a"), &p("/w")), None);
		assert_eq!(strip_prefix(&p("/w"), &p("/w/a")), None);
	}

	#[cfg(windows)]
	#[test]
	fn strip_prefix_reads_verbatim_and_plain_drives_as_one() {
		let p = |s: &str| PathBuf::from(s);
		assert_eq!(strip_prefix(&p(r"\\?\C:\w\a\b"), &p(r"C:\w")), Some(Path::new(r"a\b")));
		assert_eq!(strip_prefix(&p(r"C:\w\a"), &p(r"\\?\c:\w")), Some(Path::new("a")));
		assert_eq!(strip_prefix(&p(r"\\?\D:\w\a"), &p(r"C:\w")), None);
	}

	fn workspace(release: serde_json::Value) -> Result<Workspace> {
		let package = |name: &str, version: &str, publish: serde_json::Value| {
			serde_json::json!({
				"name": name, "version": version, "manifest_path": format!("/w/{name}/Cargo.toml"),
				"publish": publish, "dependencies": [], "features": {}, "edition": "2024",
				"targets": [{"name": name, "kind": ["lib"], "crate_types": ["lib"], "src_path": format!("/w/{name}/src/lib.rs"), "edition": "2024"}],
			})
		};
		let meta = serde_json::json!({
			"packages": [
				package("kuic", "0.1.4", serde_json::Value::Null),
				package("kongest", "0.1.0", serde_json::Value::Null),
				package("kio", "0.7.0", serde_json::Value::Null),
				package("internal", "0.0.0", serde_json::json!([])),
			],
			"workspace_root": "/w",
			"target_directory": "/w/target",
			"metadata": {"release": release, "other-tool": {"anything": true}},
		});
		let meta: Metadata = serde_json::from_value(meta).unwrap();
		Workspace::new(
			meta.workspace_root,
			meta.target_directory,
			crates(meta.packages),
			meta.metadata,
		)
	}

	fn refused(release: serde_json::Value) -> String {
		format!("{:#}", workspace(release).unwrap_err())
	}

	#[test]
	fn accepts_groups_and_commands() {
		let w = workspace(serde_json::json!({
			"groups": {"kuic": ["kuic", "kongest"]},
			"post-bump": ["just", "rs", "cargo-nix"],
			"check": ["just", "api-diff", "--json"],
		}))
		.unwrap();
		assert_eq!(w.group_of("kongest"), Some("kuic"));
		assert_eq!(w.group_of("kio"), None);
		assert!(!w.get("internal").unwrap().publish);
	}

	#[test]
	fn refuses_invalid_config() {
		assert!(refused(serde_json::json!({"group": {}})).contains("unknown field `group`"));
		// `run` lands every release through a pull request and its merge queue, which gate it.
		assert!(refused(serde_json::json!({"pre-release": ["true"]})).contains("unknown field `pre-release`"));
		assert!(
			refused(serde_json::json!({"groups": {"g": ["nope"]}})).contains("nope, which is not a workspace member")
		);
		assert!(
			refused(serde_json::json!({"groups": {"a": ["kuic"], "b": ["kuic"]}})).contains("both group a and group b")
		);
		assert!(refused(serde_json::json!({"groups": {"g": ["internal"]}})).contains("not published"));
		assert!(refused(serde_json::json!({"groups": {"g": ["kuic", "kio"]}})).contains("must share one MAJOR.MINOR"));
		assert!(refused(serde_json::json!({"groups": {"g": ["kuic", "kuic"]}})).contains("lists kuic twice"));
		assert!(refused(serde_json::json!({"groups": {"g": []}})).contains("no members"));
		assert!(refused(serde_json::json!({"post-bump": []})).contains("post-bump must name a program"));
		assert!(refused(serde_json::json!({"check": "just api-diff"})).contains("invalid type"));
		assert!(refused(serde_json::json!(["groups"])).contains("invalid [workspace.metadata.release]"));
		assert!(refused(serde_json::json!({"policy": {"nope": "fix"}})).contains("neither a group nor"));
		assert!(refused(serde_json::json!({"policy": {"internal": "fix"}})).contains("not published"));
		assert!(refused(serde_json::json!({"policy": {"kio": "minor"}})).contains("unknown variant `minor`"));
		assert!(
			refused(
				serde_json::json!({"groups": {"g": ["kuic", "kongest"]}, "policy": {"g": "fix", "kuic": "breaking"}})
			)
			.contains("policy gives kuic breaking but its group g fix")
		);
		assert!(
			refused(serde_json::json!({"groups": {"kio": ["kuic"]}, "policy": {"kio": "fix"}}))
				.contains("both a group and a crate outside it")
		);
	}

	#[test]
	fn policy_resolves_crate_then_group_then_default() {
		let w = workspace(serde_json::json!({
			"groups": {"g": ["kuic", "kongest"]},
			"policy": {"default": "additive", "g": "fix", "kongest": "fix"},
		}))
		.unwrap();
		assert_eq!(w.ceiling("kuic"), Some(Ceiling::Fix));
		assert_eq!(w.ceiling("kio"), Some(Ceiling::Additive));
		assert_eq!(workspace(serde_json::json!({})).unwrap().ceiling("kio"), None);
		assert_eq!("additive".parse::<Ceiling>().unwrap(), Ceiling::Additive);
		assert!("none".parse::<Ceiling>().is_err());
	}
}
