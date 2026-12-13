//! The resolved package graph of a Cargo workspace, read from its manifests and `Cargo.lock`
//! without Cargo: members as Cargo finds them, each declaration resolved to its lock package, and
//! every package the lock reaches from them on any platform, as `cargo fetch` unpacks them.

use std::{
	collections::{HashMap, HashSet, VecDeque},
	path::{Path, PathBuf},
	rc::Rc,
};

use anyhow::{Context, Result, bail};
use semver::Version;
use toml::{Table, Value};
use url::Url;

use crate::{
	lock::{Entry, Lock},
	manifest::{Manifest, Normalize, Patch, WorkspaceConfig, normalize},
	package::{DeclaredSource, Dependency, DependencyKind, GitReference, Package, PackageId},
	source::{self, GitSource, LockSource, Origin, Sources},
};

/// The manifest a command starts from and the root manifest of its workspace.
struct Location {
	current: PathBuf,
	root: PathBuf,
}

impl Location {
	/// Find `--manifest-path`, or the nearest `Cargo.toml` above `cwd`, and its workspace root.
	fn find(manifest: Option<&Path>, cwd: &Path) -> Result<Self> {
		let current = match manifest {
			Some(path) => normalize(&cwd.join(path)),
			None => cwd
				.ancestors()
				.map(|dir| dir.join("Cargo.toml"))
				.find(|path| path.is_file())
				.with_context(|| format!("no `Cargo.toml` in {} or any parent directory", cwd.display()))?,
		};
		let mut roots = Roots::default();
		let root = roots.find(&current, None)?.unwrap_or_else(|| current.clone());
		Ok(Self { current, root })
	}

	/// The workspace root's directory.
	fn dir(&self) -> &Path {
		self.root.parent().expect("a manifest path has a directory")
	}
}

/// A workspace's packages, lock-resolved dependency edges, and root manifest.
pub struct Workspace {
	pub root: PathBuf,
	pub members: Vec<PackageId>,
	pub default_members: Vec<PackageId>,
	packages: HashMap<PackageId, Package>,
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
	/// Read the workspace of `--manifest-path`, or of the nearest `Cargo.toml` above `cwd`.
	pub fn load(manifest: Option<&Path>, cwd: &Path, sources: &Sources) -> Result<Self> {
		let location = Location::find(manifest, cwd)?;
		let cargo_home = crate::config::cargo_home().context("finding `CARGO_HOME`")?;
		let mut loader = Loader {
			cargo_home,
			sources,
			roots: Roots::default(),
			path_packages: HashMap::new(),
			git: HashMap::new(),
			directories: HashMap::new(),
		};
		loader.load(&location)
	}

	pub fn package(&self, id: &PackageId) -> &Package {
		&self.packages[id]
	}

	pub fn is_member(&self, id: &PackageId) -> bool {
		self.members.contains(id)
	}

	/// A path dependency, which Cargo treats as editable: incremental and uncapped lints.
	pub fn is_local(&self, id: &PackageId) -> bool {
		self.package(id).source.is_none()
	}

	pub fn lints(&self, id: &PackageId) -> &[Lint] {
		self.lints.get(id).map_or(&[], Vec::as_slice)
	}

	pub fn check_cfg(&self, id: &PackageId) -> &[String] {
		self.check_cfg.get(id).map_or(&[], Vec::as_slice)
	}

	/// The lock package a declaration resolves to and the crate name its dependent sees.
	pub fn resolve(&self, owner: &PackageId, dep: &Dependency) -> Result<(PackageId, String)> {
		let id = dep.resolved.clone().with_context(|| {
			format!(
				"{owner} depends on `{}`, which `Cargo.lock` does not resolve; run `cargo update`",
				dep.toml_name()
			)
		})?;
		let name = match &dep.rename {
			Some(rename) => rename.replace('-', "_"),
			None => self
				.package(&id)
				.targets
				.iter()
				.find(|t| crate::unit::is_lib(t))
				.with_context(|| format!("{owner} depends on `{}`, which has no library", dep.name))?
				.name
				.clone(),
		};
		Ok((id, name))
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

	/// The graph in the shape of `cargo metadata`'s packages and resolve.
	pub fn metadata(&self) -> serde_json::Value {
		let mut ids: Vec<&PackageId> = self.packages.keys().collect();
		ids.sort();
		let packages: Vec<serde_json::Value> = ids
			.iter()
			.map(|id| {
				let package = &self.packages[*id];
				let dependencies: Vec<serde_json::Value> = package
					.dependencies
					.iter()
					.map(|dep| {
						let (source, path) = match &dep.source {
							DeclaredSource::Registry(id) => (Some(id.lock_string()), None),
							DeclaredSource::Path(path) => (None, Some(path.clone())),
							DeclaredSource::Git {
								url,
								reference,
								precise,
							} => {
								let mut source = format!("git+{url}");
								if let Some(reference) = reference {
									source += &format!("?{reference}");
								}
								if let Some(precise) = precise {
									source += &format!("#{precise}");
								}
								(Some(source), None)
							}
						};
						serde_json::json!({
							"name": dep.name,
							"source": source,
							"req": dep.req.to_string(),
							"kind": kind_name(dep.kind),
							"rename": dep.rename,
							"optional": dep.optional,
							"uses_default_features": dep.uses_default_features,
							"features": dep.features,
							"target": dep.target.as_ref().map(ToString::to_string),
							"path": path,
						})
					})
					.collect();
				serde_json::json!({
					"name": package.name,
					"version": package.version.to_string(),
					"id": package.id,
					"source": package.source,
					"manifest_path": package.manifest_path,
					"targets": package.targets,
					"features": package.features,
					"dependencies": dependencies,
					"links": package.links,
					"rust_version": package.rust_version,
					"readme": package.readme,
					"license_file": package.license_file,
				})
			})
			.collect();
		let nodes: Vec<serde_json::Value> = ids
			.iter()
			.map(|id| {
				let package = &self.packages[*id];
				let mut deps: Vec<(PackageId, serde_json::Value)> = Vec::new();
				for dep in &package.dependencies {
					let Some(target) = &dep.resolved else { continue };
					if deps.iter().any(|(seen, _)| seen == target) || !self.packages.contains_key(target) {
						continue;
					}
					let same: Vec<&Dependency> = package
						.dependencies
						.iter()
						.filter(|d| d.resolved.as_ref() == Some(target))
						.collect();
					let Ok((_, name)) = self.resolve(id, dep) else { continue };
					let kinds: Vec<serde_json::Value> = same
						.iter()
						.map(|d| {
							serde_json::json!({
								"kind": kind_name(d.kind),
								"target": d.target.as_ref().map(ToString::to_string),
							})
						})
						.collect();
					deps.push((
						target.clone(),
						serde_json::json!({ "pkg": target, "name": name, "dep_kinds": kinds }),
					));
				}
				serde_json::json!({ "id": id, "deps": deps.into_iter().map(|(_, d)| d).collect::<Vec<_>>() })
			})
			.collect();
		serde_json::json!({
			"packages": packages,
			"workspace_members": self.members,
			"workspace_default_members": self.default_members,
			"workspace_root": self.root,
			"resolve": { "nodes": nodes },
		})
	}
}

fn kind_name(kind: DependencyKind) -> Option<&'static str> {
	match kind {
		DependencyKind::Normal => None,
		DependencyKind::Development => Some("dev"),
		DependencyKind::Build => Some("build"),
	}
}

/// Manifests by path, and the workspace root each belongs to, as Cargo finds it.
#[derive(Default)]
struct Roots {
	manifests: HashMap<PathBuf, Rc<Manifest>>,
	roots: HashMap<PathBuf, Option<PathBuf>>,
}

impl Roots {
	fn manifest(&mut self, path: &Path) -> Result<Rc<Manifest>> {
		if let Some(manifest) = self.manifests.get(path) {
			return Ok(manifest.clone());
		}
		let manifest = Rc::new(Manifest::read(path)?);
		self.manifests.insert(path.to_owned(), manifest.clone());
		Ok(manifest)
	}

	/// The root manifest `manifest` belongs to, searching no higher than `ceiling`.
	fn find(&mut self, manifest: &Path, ceiling: Option<&Path>) -> Result<Option<PathBuf>> {
		if let Some(root) = self.roots.get(manifest) {
			return Ok(root.clone());
		}
		let own = self.manifest(manifest)?;
		let root = if own.workspace().is_some() {
			Some(manifest.to_owned())
		} else if let Some(pointer) = own.workspace_pointer() {
			Some(pointer)
		} else {
			let mut found = None;
			for dir in manifest.ancestors().skip(2) {
				if ceiling.is_some_and(|c| !dir.starts_with(c)) {
					break;
				}
				let candidate = dir.join("Cargo.toml");
				if !candidate.is_file() {
					continue;
				}
				let ancestor = self.manifest(&candidate)?;
				if let Some(config) = ancestor.workspace() {
					if !config.is_excluded(manifest) {
						found = Some(candidate);
						break;
					}
				} else if let Some(pointer) = ancestor.workspace_pointer() {
					found = Some(pointer);
					break;
				}
			}
			found
		};
		self.roots.insert(manifest.to_owned(), root.clone());
		Ok(root)
	}
}

/// A path package found while discovering members and following path dependencies.
struct PathPackage {
	manifest: Rc<Manifest>,
	/// The root manifest it inherits from.
	workspace: Option<Rc<Manifest>>,
	version: Version,
	name: String,
}

struct Loader<'a> {
	cargo_home: PathBuf,
	sources: &'a Sources,
	roots: Roots,
	/// Path packages by manifest path.
	path_packages: HashMap<PathBuf, PathPackage>,
	/// Packages in each git checkout, by name.
	git: HashMap<PathBuf, HashMap<String, Vec<PathBuf>>>,
	/// Packages in each `directory` source.
	directories: HashMap<PathBuf, source::Directory>,
}

impl Loader<'_> {
	fn load(&mut self, location: &Location) -> Result<Workspace> {
		let root_manifest = self.roots.manifest(&location.root)?;
		root_manifest.check_resolver()?;
		let root_dir = location.dir().to_owned();
		let config = root_manifest.workspace();
		let mut members: Vec<PathBuf> = Vec::new();
		match &config {
			Some(config) => {
				for path in expand(&config.root, &config.members)? {
					self.find_members(&path.join("Cargo.toml"), &location.root, config, false, &mut members)
						.with_context(|| format!("loading workspace member {}", path.display()))?;
				}
				self.find_members(&location.root, &location.root, config, false, &mut members)?;
			}
			None => members.push(location.current.clone()),
		}
		if !members.contains(&location.current) && self.roots.manifest(&location.current)?.package_name().is_some() {
			bail!(
				"{} believes it is in the workspace at {}, which does not list it as a member",
				location.current.display(),
				location.root.display()
			);
		}
		let defaults: Vec<PathBuf> = match config.as_ref().and_then(|c| c.default_members.as_ref()) {
			Some(defaults) if location.current == location.root => {
				let config = config.as_ref().expect("matched");
				let mut out = Vec::new();
				for path in expand(&config.root, defaults)? {
					let manifest = normalize(&path.join("Cargo.toml"));
					if members.contains(&manifest) {
						out.push(manifest);
					} else if !config.is_excluded(&manifest) {
						bail!("default member {} is not a workspace member", path.display());
					}
				}
				out
			}
			// Cargo asks whether the manifest the command started from is a package.
			_ if self.roots.manifest(&location.current)?.package_name().is_none() => members.clone(),
			_ => vec![location.current.clone()],
		};

		// Every path package: members, their path dependencies, and `[patch]` paths.
		let patches = root_manifest.patches(self.sources)?;
		let member_set: HashSet<&PathBuf> = members.iter().collect();
		let mut queue: Vec<(PathBuf, bool)> = members.iter().map(|m| (m.clone(), true)).collect();
		for patch in &patches {
			if let DeclaredSource::Path(dir) = &patch.replacement {
				queue.push((dir.join("Cargo.toml"), false));
			}
		}
		while let Some((path, member)) = queue.pop() {
			if self.path_packages.contains_key(&path) {
				continue;
			}
			let manifest = self.roots.manifest(&path)?;
			let workspace = if member {
				Some(root_manifest.clone())
			} else {
				match self.roots.find(&path, None)? {
					Some(root) => Some(self.roots.manifest(&root)?),
					None => None,
				}
			};
			// Cargo resolves dev-dependencies for members only.
			for dep in manifest.path_dependencies(workspace.as_deref(), member) {
				let dep = dep.join("Cargo.toml");
				queue.push((dep.clone(), member_set.contains(&dep)));
			}
			let Some(name) = manifest.package_name() else { continue };
			self.path_packages.insert(
				path,
				PathPackage {
					name: name.to_owned(),
					version: manifest.version(workspace.as_deref())?,
					workspace,
					manifest,
				},
			);
		}
		let mut path_index: HashMap<(String, Version), PathBuf> = HashMap::new();
		for (path, package) in &self.path_packages {
			if let Some(other) = path_index.insert((package.name.clone(), package.version.clone()), path.clone()) {
				bail!(
					"{} and {} are both {} v{}",
					other.display(),
					path.display(),
					package.name,
					package.version
				);
			}
		}

		let lock = Lock::read(&root_dir.join("Cargo.lock"))?;
		let mut resolver = Resolver {
			lock: &lock,
			path_index: &path_index,
			patches: &patches,
			root: &root_manifest,
		};
		let mut packages: HashMap<PackageId, Package> = HashMap::new();
		let mut lints = HashMap::new();
		let mut check_cfg = HashMap::new();
		let mut member_ids = Vec::new();
		let mut queue = VecDeque::new();
		for member in &members {
			let Some(path_package) = self.path_packages.get(member) else {
				continue;
			};
			let entry = lock
				.get(&path_package.name, &path_package.version, None)
				.with_context(|| {
					format!(
						"`Cargo.lock` does not list workspace member {} v{}; run `cargo update`",
						path_package.name, path_package.version
					)
				})?;
			let id = path_id(member, &path_package.name, &path_package.version)?;
			member_ids.push(id.clone());
			queue.push_back((id, entry, true));
		}
		let default_ids = defaults
			.iter()
			.filter_map(|path| {
				let package = self.path_packages.get(path)?;
				Some(path_id(path, &package.name, &package.version))
			})
			.collect::<Result<Vec<_>>>()?;
		let mut seen: HashSet<PackageId> = queue.iter().map(|(id, _, _)| id.clone()).collect();
		while let Some((id, entry, member)) = queue.pop_front() {
			let (manifest, workspace) = self.manifest_for(&lock.entries[entry], &id)?;
			let mut package = manifest.package(Normalize {
				id: id.clone(),
				source: lock.entries[entry].source.clone(),
				workspace: workspace.as_deref(),
				sources: self.sources,
			})?;
			if package.name != lock.entries[entry].name || package.version != lock.entries[entry].version {
				bail!(
					"{} is {} v{}, but `Cargo.lock` locks {} v{} there",
					manifest.path.display(),
					package.name,
					package.version,
					lock.entries[entry].name,
					lock.entries[entry].version
				);
			}
			// Inside a git package, a path dependency is another package of the same checkout.
			if let Some(source) = &package.source
				&& let LockSource::Git(git) = LockSource::parse(source)?
			{
				for dep in &mut package.dependencies {
					if matches!(dep.source, DeclaredSource::Path(_)) {
						dep.source = DeclaredSource::Git {
							url: git.url.to_string(),
							reference: git.reference.as_ref().map(|(key, value)| match key.as_str() {
								"branch" => GitReference::Branch(value.clone()),
								"tag" => GitReference::Tag(value.clone()),
								_ => GitReference::Rev(value.clone()),
							}),
							precise: Some(git.commit.clone()),
						};
					}
				}
			}
			for dep in &mut package.dependencies {
				let required = member || !(dep.optional || dep.kind == DependencyKind::Development);
				if dep.kind == DependencyKind::Development && !member {
					continue;
				}
				let Some(found) = resolver.resolve(entry, dep, required)? else {
					if required {
						bail!(
							"{}: `{}` is not in `Cargo.lock` as {} declares it; run `cargo update`",
							manifest.path.display(),
							dep.toml_name(),
							package.name
						);
					}
					continue;
				};
				let target_id = resolver.id(found)?;
				dep.resolved = Some(target_id.clone());
				if seen.insert(target_id.clone()) {
					queue.push_back((target_id, found, false));
				}
			}
			if package.source.is_none() {
				let own = manifest.lints().cloned();
				let lint_table = match own {
					Some(Value::Table(table)) if table.get("workspace").and_then(Value::as_bool) == Some(true) => Some(
						workspace
							.as_ref()
							.and_then(|w| w.workspace_lints().cloned())
							.with_context(|| {
								format!(
									"{} inherits `[workspace.lints]`, which its root does not set",
									package.name
								)
							})?,
					),
					other => other,
				};
				if let Some(table) = lint_table {
					let (flags, cfgs) =
						parse_lints(&table).with_context(|| format!("reading `[lints]` of {}", package.name))?;
					lints.insert(id.clone(), flags);
					check_cfg.insert(id.clone(), cfgs);
				}
			}
			packages.insert(id, package);
		}
		Ok(Workspace {
			root: root_dir,
			members: member_ids,
			default_members: default_ids,
			packages,
			lints,
			profiles: root_manifest.profiles(),
			check_cfg,
		})
	}

	/// Cargo's `find_path_deps`: a member and, transitively, its path dependencies inside the root.
	fn find_members(
		&mut self,
		manifest: &Path,
		root: &Path,
		config: &WorkspaceConfig,
		is_path_dep: bool,
		members: &mut Vec<PathBuf>,
	) -> Result<()> {
		let manifest = normalize(manifest);
		if members.contains(&manifest) {
			return Ok(());
		}
		let inside = manifest.parent().is_some_and(|dir| dir.starts_with(&config.root));
		if is_path_dep && !inside && self.roots.find(&manifest, None)?.as_deref() != Some(root) {
			return Ok(());
		}
		if config.is_excluded(&manifest) {
			return Ok(());
		}
		members.push(manifest.clone());
		let own = self.roots.manifest(&manifest)?;
		if own.package_name().is_none() {
			return Ok(());
		}
		let root_manifest = self.roots.manifest(root)?;
		for dep in own.path_dependencies(Some(&root_manifest), true) {
			self.find_members(&dep.join("Cargo.toml"), root, config, true, members)?;
		}
		Ok(())
	}

	/// The manifest behind a lock entry, and the root it inherits from.
	fn manifest_for(&mut self, entry: &Entry, id: &PackageId) -> Result<(Rc<Manifest>, Option<Rc<Manifest>>)> {
		let Some(source) = &entry.source else {
			let package = self
				.path_packages
				.values()
				.find(|p| p.name == entry.name && p.version == entry.version)
				.with_context(|| format!("no path package is {id}"))?;
			return Ok((package.manifest.clone(), package.workspace.clone()));
		};
		match self.sources.origin(&self.cargo_home, source)? {
			Origin::Unpacked(registry) => {
				let dir = registry.join(format!("{}-{}", entry.name, entry.version));
				if !dir.join(".cargo-ok").is_file() {
					bail!(
						"{} v{} is not unpacked in {}; run `cargo fetch --locked`",
						entry.name,
						entry.version,
						registry.display()
					);
				}
				Ok((self.roots.manifest(&dir.join("Cargo.toml"))?, None))
			}
			Origin::Directory(dir) => {
				if !self.directories.contains_key(&dir) {
					let found = source::Directory::read(&dir)?;
					self.directories.insert(dir.clone(), found);
				}
				let path = self.directories[&dir].manifest(&entry.name, &entry.version, entry.checksum.as_deref())?;
				Ok((self.roots.manifest(&path)?, None))
			}
			Origin::Git(git) => self.git_manifest(&git, entry),
		}
	}

	fn git_manifest(&mut self, git: &GitSource, entry: &Entry) -> Result<(Rc<Manifest>, Option<Rc<Manifest>>)> {
		let checkout = source::git_checkout(&self.cargo_home, git)?;
		if !self.git.contains_key(&checkout) {
			let found = source::git_packages(&checkout)?;
			self.git.insert(checkout.clone(), found);
		}
		let candidates = self.git[&checkout].get(&entry.name).cloned().unwrap_or_default();
		for path in candidates {
			let workspace = match self.roots.find(&path, Some(&checkout))? {
				Some(root) => Some(self.roots.manifest(&root)?),
				None => None,
			};
			let manifest = self.roots.manifest(&path)?;
			// Cargo takes the first package of that name and version in its walk.
			if manifest.version(workspace.as_deref())? == entry.version {
				return Ok((manifest, workspace));
			}
		}
		bail!(
			"{} v{} is not in {}'s checkout at {}",
			entry.name,
			entry.version,
			git.url,
			checkout.display()
		)
	}
}

/// Matches declarations to the lock entries their package's entry depends on.
struct Resolver<'a> {
	lock: &'a Lock,
	path_index: &'a HashMap<(String, Version), PathBuf>,
	patches: &'a [Patch],
	/// The manifest `patches` come from.
	root: &'a Manifest,
}

impl Resolver<'_> {
	/// The entry `dep` of the package at `owner` resolves to, if the lock lists one.
	fn resolve(&mut self, owner: usize, dep: &Dependency, required: bool) -> Result<Option<usize>> {
		// A `[patch]` whose replacement satisfies the declaration replaces its source outright.
		let patch = self.patch_for(dep);
		let candidates: Vec<usize> = self.lock.entries[owner]
			.dependencies
			.iter()
			.copied()
			.filter(|&index| {
				let entry = &self.lock.entries[index];
				let source = patch.map_or(&dep.source, |p| &p.replacement);
				entry.name == dep.name && self.provides(source, entry) && self.req_matches(dep, &entry.version)
			})
			.collect();
		match candidates.as_slice() {
			// `cargo --locked` refuses a lock that predates the patch rather than build the unpatched
			// crate. An optional declaration the lock links from neither source is inactive, but one
			// it still links from its declared, unpatched source is active and just as stale.
			[] if let Some(patch) = patch
				&& (required || self.links_unpatched(owner, dep)) =>
			{
				Err(self.root.error(
					patch.span.clone(),
					format_args!(
						"`Cargo.lock` does not lock this `[patch]` for {}'s `{}`; run `cargo update`",
						self.lock.entries[owner].name,
						dep.toml_name()
					),
				))
			}
			[] => Ok(None),
			[one] => Ok(Some(*one)),
			_ => bail!(
				"`{}` of {} matches several `Cargo.lock` packages",
				dep.toml_name(),
				self.lock.entries[owner].name
			),
		}
	}

	/// Whether the lock links `owner` to a package `dep` names from its declared, unpatched source.
	fn links_unpatched(&self, owner: usize, dep: &Dependency) -> bool {
		self.lock.entries[owner].dependencies.iter().any(|&index| {
			let entry = &self.lock.entries[index];
			entry.name == dep.name && self.provides(&dep.source, entry) && self.req_matches(dep, &entry.version)
		})
	}

	/// The `[patch]` that applies to `dep`: one for its name and source whose replacement's
	/// version satisfies it. A path replacement's version is its manifest's. A git replacement's
	/// is whatever the lock records from that source; one the lock records nowhere, not even as
	/// unused, postdates the lock and applies, so that the stale lock is refused. A replacement the
	/// lock records as unused does not apply: Cargo kept the declaration's locked package.
	fn patch_for(&self, dep: &Dependency) -> Option<&Patch> {
		self.patches.iter().find(|patch| {
			patch.name == dep.name
				&& same_patched(&patch.patched, &dep.source)
				&& match &patch.replacement {
					DeclaredSource::Path(dir) => self.path_index.iter().any(|((name, version), path)| {
						*name == dep.name
							&& path.parent() == Some(dir.as_path())
							&& self.req_matches(dep, version)
							&& !self.lock.unused_patches.iter().any(|unused| {
								unused.name == *name && unused.version == *version && unused.source.is_none()
							})
					}),
					replacement => {
						let mut locked = self
							.lock
							.entries
							.iter()
							.filter(|entry| entry.name == dep.name && self.provides(replacement, entry))
							.peekable();
						if locked.peek().is_some() {
							locked.any(|entry| self.req_matches(dep, &entry.version))
						} else {
							!self.lock.unused_patches.iter().any(|unused| {
								unused.name == dep.name
									&& unused
										.source
										.as_deref()
										.is_some_and(|source| from_git(replacement, source))
							})
						}
					}
				}
		})
	}

	fn req_matches(&self, dep: &Dependency, version: &Version) -> bool {
		// A path or git declaration with no `version` accepts any version, prereleases included.
		let unversioned = !matches!(dep.source, DeclaredSource::Registry(_)) && dep.req == semver::VersionReq::STAR;
		unversioned || dep.req.matches(version)
	}

	/// Whether `entry` comes from `source`.
	fn provides(&self, declared: &DeclaredSource, entry: &Entry) -> bool {
		match (declared, &entry.source) {
			(DeclaredSource::Path(dir), None) => self
				.path_index
				.get(&(entry.name.clone(), entry.version.clone()))
				.is_some_and(|path| path.parent() == Some(dir.as_path())),
			(DeclaredSource::Registry(id), Some(source)) => {
				matches!(LockSource::parse(source), Ok(LockSource::Registry(locked)) if locked == *id)
			}
			(DeclaredSource::Git { .. }, Some(source)) => from_git(declared, source),
			_ => false,
		}
	}

	/// The package id of a lock entry, as Cargo renders it.
	fn id(&self, entry: usize) -> Result<PackageId> {
		let entry = &self.lock.entries[entry];
		match &entry.source {
			None => {
				let path = self
					.path_index
					.get(&(entry.name.clone(), entry.version.clone()))
					.with_context(|| {
						format!(
							"`Cargo.lock` locks {} v{} as a path package no manifest declares",
							entry.name, entry.version
						)
					})?;
				path_id(path, &entry.name, &entry.version)
			}
			Some(source) => {
				let base = source.split_once('#').map_or(source.as_str(), |(base, _)| base);
				let url = base.split_once('+').map_or(base, |(_, url)| url);
				let url = Url::parse(url).with_context(|| format!("parsing source `{source}`"))?;
				Ok(spec(base, &url, &entry.name, &entry.version))
			}
		}
	}
}

/// Whether the lock source string `locked` is the git source `declared` names.
fn from_git(declared: &DeclaredSource, locked: &str) -> bool {
	let DeclaredSource::Git { url, reference, .. } = declared else {
		return false;
	};
	let Ok(LockSource::Git(git)) = LockSource::parse(locked) else {
		return false;
	};
	let reference = reference.as_ref().map(|r| {
		let text = r.to_string();
		let (key, value) = text.split_once('=').expect("a reference renders `key=value`");
		(key.to_owned(), value.to_owned())
	});
	same_git(url, &git.url) && reference == git.reference
}

/// Whether a `[patch]` of the source at canonical URL `patched` applies to `declared`.
fn same_patched(patched: &Url, declared: &DeclaredSource) -> bool {
	match declared {
		DeclaredSource::Registry(id) => id.canonical() == patched,
		DeclaredSource::Git { url, .. } => {
			Url::parse(url).is_ok_and(|url| source::canonical_url(&url).is_ok_and(|url| url == *patched))
		}
		DeclaredSource::Path(_) => false,
	}
}

fn same_git(declared: &str, locked: &Url) -> bool {
	let Ok(declared) = Url::parse(declared) else {
		return false;
	};
	match (source::canonical_url(&declared), source::canonical_url(locked)) {
		(Ok(a), Ok(b)) => a == b,
		_ => false,
	}
}

/// A path package's id: `path+file://<dir>`, then its name unless the directory carries it.
fn path_id(manifest: &Path, name: &str, version: &Version) -> Result<PackageId> {
	let dir = manifest.parent().expect("a manifest path has a directory");
	let url = Url::from_file_path(dir).map_err(|()| anyhow::anyhow!("{} is not an absolute path", dir.display()))?;
	Ok(spec(&format!("path+{url}"), &url, name, version))
}

/// Cargo's package-id spec: the source, then `#version` when the URL's last path segment is the
/// package's name, else `#name@version`.
fn spec(base: &str, url: &Url, name: &str, version: &Version) -> PackageId {
	let last = url.path_segments().and_then(|mut s| s.next_back()).unwrap_or_default();
	let repr = if last == name {
		format!("{base}#{version}")
	} else {
		format!("{base}#{name}@{version}")
	};
	PackageId { repr }
}

/// Expand `members`-style globs relative to `root` into directories, as Cargo does: a glob
/// matching nothing stands for itself.
fn expand(root: &Path, patterns: &[String]) -> Result<Vec<PathBuf>> {
	let mut out = Vec::new();
	for pattern in patterns {
		let path = root.join(pattern);
		let text = path
			.to_str()
			.with_context(|| format!("{} is not UTF-8", path.display()))?;
		let matches = glob::glob(text)
			.with_context(|| format!("invalid member pattern `{pattern}`"))?
			.collect::<Result<Vec<_>, _>>()?;
		if matches.is_empty() {
			out.push(normalize(&path));
		} else {
			out.extend(matches.into_iter().filter(|p| p.is_dir()).map(|p| normalize(&p)));
		}
	}
	Ok(out)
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
