//! The resolved package graph of a Cargo workspace, read from `Cargo.lock` through `cargo metadata`.

use std::{
	collections::{HashMap, HashSet},
	fs,
	path::{Path, PathBuf},
	process::Command,
};

use anyhow::{Context, Result, bail};
use cargo_metadata::{Metadata, Node, Package, PackageId, Target};
use toml::{Table, Value};

/// A workspace's packages, lock-resolved dependency edges, and root manifest.
pub struct Workspace {
	pub root: PathBuf,
	pub metadata: Metadata,
	pub members: Vec<PackageId>,
	pub default_members: Vec<PackageId>,
	packages: HashMap<PackageId, usize>,
	/// Cargo metadata omits the test harness setting.
	custom_harnesses: HashSet<(PackageId, Target)>,
	nodes: HashMap<PackageId, usize>,
	/// `[lints]` per local package, with workspace inheritance applied.
	lints: HashMap<PackageId, Vec<Lint>>,
	/// The root manifest's `[profile]` table.
	pub profiles: Table,
	/// `[lints.rust.unexpected_cfgs] check-cfg` per local package.
	check_cfg: HashMap<PackageId, Vec<String>>,
}

/// One `[lints]` entry as rustc flags take it.
#[derive(Clone, Debug)]
pub struct Lint {
	pub name: String,
	pub level: String,
	pub priority: i64,
}

impl Workspace {
	/// Read the workspace through `cargo metadata --locked`, with every feature so optional edges resolve.
	pub fn load(cargo: &Path, manifest: Option<&Path>) -> Result<Self> {
		let mut command = Command::new(cargo);
		command.args(["metadata", "--locked", "--all-features", "--format-version", "1"]);
		if let Some(manifest) = manifest {
			command.arg("--manifest-path").arg(manifest);
		}
		let output = command.output().context("running `cargo metadata`")?;
		if !output.status.success() {
			bail!("`cargo metadata` failed:\n{}", String::from_utf8_lossy(&output.stderr));
		}
		let metadata: Metadata = serde_json::from_slice(&output.stdout).context("parsing `cargo metadata`")?;
		let resolve = metadata
			.resolve
			.as_ref()
			.context("`cargo metadata` resolved no graph")?;
		let packages = metadata
			.packages
			.iter()
			.enumerate()
			.map(|(index, package)| (package.id.clone(), index))
			.collect();
		let nodes = resolve
			.nodes
			.iter()
			.enumerate()
			.map(|(index, node)| (node.id.clone(), index))
			.collect();
		let root = metadata.workspace_root.clone().into_std_path_buf();
		let root_manifest = read_manifest(&root.join("Cargo.toml"))?;
		let profiles = match root_manifest.get("profile") {
			Some(Value::Table(table)) => table.clone(),
			Some(_) => bail!("`profile` in the root manifest must be a table"),
			None => Table::new(),
		};
		let workspace_lints = root_manifest.get("workspace").and_then(|w| w.get("lints")).cloned();

		let mut workspace = Self {
			root,
			members: metadata.workspace_members.clone(),
			default_members: metadata.workspace_default_members.to_vec(),
			packages,
			nodes,
			custom_harnesses: HashSet::new(),
			lints: HashMap::new(),
			profiles,
			check_cfg: HashMap::new(),
			metadata,
		};
		for package in &workspace.metadata.packages {
			if package.source.is_some() {
				continue;
			}
			let manifest = read_manifest(package.manifest_path.as_std_path())?;
			for target in &package.targets {
				let entry = if crate::unit::is_lib(target) {
					manifest.get("lib")
				} else {
					manifest
						.get(&target.kind[0].to_string())
						.and_then(Value::as_array)
						.and_then(|items| {
							items
								.iter()
								.find(|item| item.get("name").and_then(Value::as_str) == Some(&target.name))
						})
				};
				if entry.and_then(|e| e.get("harness")).and_then(Value::as_bool) == Some(false) {
					workspace.custom_harnesses.insert((package.id.clone(), target.clone()));
				}
			}
			let lints = match manifest.get("lints") {
				Some(Value::Table(table)) if table.get("workspace").and_then(Value::as_bool) == Some(true) => {
					workspace_lints.clone().with_context(|| {
						format!(
							"{} inherits `[workspace.lints]`, which the root does not set",
							package.name
						)
					})?
				}
				Some(value) => value.clone(),
				None => continue,
			};
			let (flags, check_cfg) =
				parse_lints(&lints).with_context(|| format!("reading `[lints]` of {}", package.name))?;
			workspace.lints.insert(package.id.clone(), flags);
			workspace.check_cfg.insert(package.id.clone(), check_cfg);
		}
		Ok(workspace)
	}

	pub fn package(&self, id: &PackageId) -> &Package {
		&self.metadata.packages[self.packages[id]]
	}

	pub fn node(&self, id: &PackageId) -> Result<&Node> {
		let index = self
			.nodes
			.get(id)
			.with_context(|| format!("{id} is missing from the resolve"))?;
		Ok(&self.metadata.resolve.as_ref().expect("checked on load").nodes[*index])
	}

	pub fn is_member(&self, id: &PackageId) -> bool {
		self.members.contains(id)
	}

	/// A path dependency, which Cargo treats as editable: incremental and uncapped lints.
	pub fn is_local(&self, id: &PackageId) -> bool {
		self.package(id).source.is_none()
	}

	pub fn custom_harness(&self, id: &PackageId, target: &Target) -> bool {
		self.custom_harnesses.contains(&(id.clone(), target.clone()))
	}

	pub fn lints(&self, id: &PackageId) -> &[Lint] {
		self.lints.get(id).map_or(&[], Vec::as_slice)
	}

	pub fn check_cfg(&self, id: &PackageId) -> &[String] {
		self.check_cfg.get(id).map_or(&[], Vec::as_slice)
	}

	/// Find packages by `-p` spec: a name, or `name@version`.
	pub fn select(&self, specs: &[String]) -> Result<Vec<PackageId>> {
		specs
			.iter()
			.map(|spec| {
				let (name, version) = spec
					.split_once('@')
					.map_or((spec.as_str(), None), |(n, v)| (n, Some(v)));
				let found: Vec<_> = self
					.members
					.iter()
					.filter(|id| {
						let package = self.package(id);
						package.name.as_str() == name && version.is_none_or(|v| package.version.to_string() == v)
					})
					.cloned()
					.collect();
				match found.as_slice() {
					[id] => Ok(id.clone()),
					[] => bail!("no workspace member matches `{spec}`"),
					_ => bail!("`{spec}` matches several workspace members"),
				}
			})
			.collect()
	}
}

fn read_manifest(path: &Path) -> Result<Table> {
	let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
	toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

/// Order `[lints]` as Cargo passes them: by priority, then name.
fn parse_lints(lints: &Value) -> Result<(Vec<Lint>, Vec<String>)> {
	let Value::Table(tools) = lints else {
		bail!("`[lints]` must be a table");
	};
	let mut flags = Vec::new();
	let mut check_cfg = Vec::new();
	for (tool, table) in tools {
		if tool == "cargo" {
			continue;
		}
		if tool == "workspace" {
			bail!("`lints.workspace` cannot be combined with other lint tables");
		}
		let Value::Table(table) = table else {
			bail!("`lints.{tool}` must be a table");
		};
		for (name, value) in table {
			let (level, priority, config) = match value {
				Value::String(level) => (level.clone(), 0, None),
				Value::Table(entry) => {
					let level = entry
						.get("level")
						.and_then(Value::as_str)
						.with_context(|| format!("`lints.{tool}.{name}` needs a level"))?;
					let priority = entry.get("priority").and_then(Value::as_integer).unwrap_or(0);
					(level.to_owned(), priority, Some(entry))
				}
				_ => bail!("`lints.{tool}.{name}` must be a level or a table"),
			};
			if !matches!(level.as_str(), "forbid" | "deny" | "warn" | "allow") {
				bail!("`lints.{tool}.{name}` has unknown level `{level}`");
			}
			if let Some(config) = config {
				for key in config.keys() {
					match (tool.as_str(), name.as_str(), key.as_str()) {
						(_, _, "level" | "priority") => {}
						("rust", "unexpected_cfgs", "check-cfg") => {
							let values = config[key].as_array().context("`check-cfg` must be an array")?;
							for value in values {
								check_cfg.push(value.as_str().context("`check-cfg` entries are strings")?.to_owned());
							}
						}
						_ => bail!("vango does not support `lints.{tool}.{name}.{key}`"),
					}
				}
			}
			let name = if tool == "rust" {
				name.clone()
			} else {
				format!("{tool}::{name}")
			};
			flags.push(Lint { name, level, priority });
		}
	}
	flags.sort_by(|a, b| {
		a.priority
			.cmp(&b.priority)
			.then_with(|| b.name.rsplit("::").next().cmp(&a.name.rsplit("::").next()))
	});
	Ok((flags, check_cfg))
}
