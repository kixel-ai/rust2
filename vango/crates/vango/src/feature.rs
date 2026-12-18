//! Cargo's version 2 feature resolver: features unify per package separately for target and host
//! (build scripts, proc macros, and their dependencies), and dev-dependencies join only for test builds.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use anyhow::{Context, Result, bail};

use crate::{
	package::{Dependency, DependencyKind, Package, PackageId, Target, TargetKind},
	toolchain::Platform,
	workspace::Workspace,
};

/// Whether a unit runs on the target or as part of the build on the host.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum For {
	Target,
	Host,
}

/// One activated dependency edge.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Edge {
	pub kind: Kind,
	pub package: PackageId,
	manifest_name: String,
	pub extern_name: String,
	pub for_: For,
}

/// The dependency table an edge came from.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Kind {
	Normal,
	Dev,
	Build,
}

/// The features and dependency edges activated for each `(package, For)`.
#[derive(Debug, Default)]
pub struct Resolved {
	features: HashMap<(PackageId, For), BTreeSet<String>>,
	edges: HashMap<(PackageId, For), BTreeSet<Edge>>,
}

impl Resolved {
	pub fn features(&self, package: &PackageId, for_: For) -> Option<&BTreeSet<String>> {
		self.features.get(&(package.clone(), for_))
	}

	/// Dependency-qualified requirements use the manifest key, before rustc crate-name normalization.
	pub fn enabled(&self, id: &PackageId, for_: For, target: &Target) -> bool {
		target
			.required_features
			.iter()
			.all(|required| match required.split_once('/') {
				Some((name, feature)) => self.edges(id, for_).any(|edge| {
					edge.manifest_name == name
						&& self
							.features(&edge.package, edge.for_)
							.expect("resolved dependency")
							.contains(feature)
				}),
				None => self.features(id, for_).expect("resolved root").contains(required),
			})
	}

	pub fn edges(&self, package: &PackageId, for_: For) -> impl Iterator<Item = &Edge> {
		self.edges.get(&(package.clone(), for_)).into_iter().flatten()
	}
}

/// The features requested on the command line.
#[derive(Clone, Debug, Default)]
pub struct Request {
	pub features: Vec<String>,
	pub all_features: bool,
	pub no_default_features: bool,
}

/// Resolve features for `roots`, enabling the roots' dev-dependencies when `dev` is set.
pub fn resolve(
	workspace: &Workspace,
	host: &Platform,
	target: &Platform,
	roots: &[PackageId],
	request: &Request,
	dev: bool,
) -> Result<Resolved> {
	let mut resolver = Resolver {
		workspace,
		host,
		target,
		dev: if dev {
			roots.iter().cloned().collect()
		} else {
			HashSet::new()
		},
		resolved: Resolved::default(),
		active: HashSet::new(),
		weak: HashMap::new(),
		member_features: HashMap::new(),
	};
	let mut requested: BTreeMap<&PackageId, Vec<String>> = BTreeMap::new();
	for root in roots {
		let package = workspace.package(root);
		let features = requested.entry(root).or_default();
		if request.all_features {
			features.extend(package.features.keys().cloned());
		} else if !request.no_default_features && package.features.contains_key("default") {
			features.push("default".into());
		}
	}
	for feature in request
		.features
		.iter()
		.flat_map(|f| f.split([',', ' ']))
		.filter(|f| !f.is_empty())
	{
		if let Some((name, value)) = feature.split_once('/')
			&& let Some(root) = roots.iter().find(|id| workspace.package(id).name.as_str() == name)
		{
			requested.entry(root).or_default().push(value.into());
			continue;
		}
		let mut matched = false;
		for (root, features) in &mut requested {
			let package = workspace.package(root);
			let accepts = match feature.split_once('/') {
				Some((dep, _)) => package
					.dependencies
					.iter()
					.any(|d| toml_name(d) == dep.trim_end_matches('?')),
				None => package.features.contains_key(feature),
			};
			if accepts {
				features.push(feature.into());
				matched = true;
			}
		}
		// Prefer dependency edges: they activate optional dependencies and choose the host
		// graph for build dependencies. An unrelated member must not become a build root.
		if !matched
			&& let Some((name, value)) = feature.split_once('/')
			&& let Some(member) = workspace.members.iter().find(|id| workspace.package(id).name == name)
		{
			anyhow::ensure!(
				workspace.package(member).features.contains_key(value),
				"no feature named `{value}` on {name}"
			);
			resolver
				.member_features
				.entry(member.clone())
				.or_default()
				.push(value.into());
			continue;
		}
		if !matched {
			bail!("no selected package has feature '{feature}'");
		}
	}
	for (root, features) in requested {
		// A proc macro's library runs on the host, its other targets link target dependencies.
		resolver.package(root, For::Target, &features)?;
		if is_proc_macro(workspace.package(root)) {
			resolver.package(root, For::Host, &features)?;
		}
	}
	Ok(resolver.resolved)
}

struct Resolver<'a> {
	workspace: &'a Workspace,
	host: &'a Platform,
	target: &'a Platform,
	/// The selected packages, whose dev-dependencies a test build uses.
	dev: HashSet<PackageId>,
	resolved: Resolved,
	/// Apply member-qualified features only where the dependency graph reaches that member.
	member_features: HashMap<PackageId, Vec<String>>,
	/// Optional dependencies enabled by name, per `(package, For)`.
	active: HashSet<(PackageId, For, String)>,
	/// `dep?/feature` values waiting for `dep` to be enabled.
	weak: HashMap<(PackageId, For, String), BTreeSet<String>>,
}

impl Resolver<'_> {
	fn package(&mut self, id: &PackageId, for_: For, features: &[String]) -> Result<()> {
		if let std::collections::hash_map::Entry::Vacant(entry) = self.resolved.features.entry((id.clone(), for_)) {
			entry.insert(BTreeSet::new());
			if let Some(values) = self.member_features.get(id).cloned() {
				for value in values {
					self.value(id, for_, &value)?;
				}
			}
			for index in self.applicable(id, for_) {
				if !self.workspace.package(id).dependencies[index].optional {
					self.dependency(id, for_, index, &[])?;
				}
			}
		}
		for feature in features {
			self.value(id, for_, feature)
				.with_context(|| format!("enabling `{feature}` on {}", self.workspace.package(id).name))?;
		}
		Ok(())
	}

	/// Indices of the dependency declarations this build uses. Build dependencies and everything a
	/// host unit depends on match the host platform, the rest the target.
	fn applicable(&self, id: &PackageId, for_: For) -> Vec<usize> {
		let package = self.workspace.package(id);
		let dev = self.dev.contains(id);
		package
			.dependencies
			.iter()
			.enumerate()
			.filter(|(_, dep)| match dep.kind {
				DependencyKind::Development => dev,
				_ => true,
			})
			.filter(|(_, dep)| {
				let platform = if for_ == For::Host || dep.kind == DependencyKind::Build {
					self.host
				} else {
					self.target
				};
				dep.target
					.as_ref()
					.is_none_or(|p| p.matches(&platform.triple, &platform.cfg))
			})
			.map(|(index, _)| index)
			.collect()
	}

	fn value(&mut self, id: &PackageId, for_: For, value: &str) -> Result<()> {
		let package = self.workspace.package(id);
		if let Some(name) = value.strip_prefix("dep:") {
			return self.optional(id, for_, name);
		}
		if let Some((name, feature)) = value.split_once('/') {
			let (name, weak) = name.strip_suffix('?').map_or((name, false), |name| (name, true));
			for index in self.applicable(id, for_) {
				let dep = &package.dependencies[index];
				if toml_name(dep) != name {
					continue;
				}
				if dep.optional {
					if weak && !self.active.contains(&(id.clone(), for_, name.to_owned())) {
						continue;
					}
					if !weak {
						self.optional(id, for_, name)?;
						// Without `dep:` syntax, the optional dependency is also a feature of that name.
						if package.features.contains_key(name) {
							self.value(id, for_, name)?;
						}
					}
				}
				self.dependency(id, for_, index, &[feature.to_owned()])?;
			}
			if weak {
				self.weak
					.entry((id.clone(), for_, name.to_owned()))
					.or_default()
					.insert(feature.to_owned());
			} else if !package.dependencies.iter().any(|d| toml_name(d) == name) {
				bail!("no dependency named `{name}`");
			}
			return Ok(());
		}
		let key = (id.clone(), for_);
		if !self
			.resolved
			.features
			.get_mut(&key)
			.expect("activated")
			.insert(value.to_owned())
		{
			return Ok(());
		}
		// Normalization already adds implicit features unless suppressed by `dep:`.
		let values = package
			.features
			.get(value)
			.with_context(|| format!("no feature named `{value}`"))?;
		for value in values {
			self.value(id, for_, value)?;
		}
		Ok(())
	}

	fn optional(&mut self, id: &PackageId, for_: For, name: &str) -> Result<()> {
		if !self.active.insert((id.clone(), for_, name.to_owned())) {
			return Ok(());
		}
		let package = self.workspace.package(id);
		let weak: Vec<String> = self
			.weak
			.get(&(id.clone(), for_, name.to_owned()))
			.map(|set| set.iter().cloned().collect())
			.unwrap_or_default();
		let mut found = false;
		for index in self.applicable(id, for_) {
			let dep = &package.dependencies[index];
			if dep.optional && toml_name(dep) == name {
				found = true;
				self.dependency(id, for_, index, &weak)?;
			}
		}
		if !found && !optional_named(package, name) {
			bail!("no optional dependency named `{name}`");
		}
		Ok(())
	}

	fn dependency(&mut self, id: &PackageId, for_: For, index: usize, extra: &[String]) -> Result<()> {
		let package = self.workspace.package(id);
		let dep = &package.dependencies[index];
		let (target, extern_name) = self.workspace.resolve(id, dep)?;
		let target_package = self.workspace.package(&target);
		let kind = match dep.kind {
			DependencyKind::Build => Kind::Build,
			DependencyKind::Development => Kind::Dev,
			DependencyKind::Normal => Kind::Normal,
		};
		let dep_for = if kind == Kind::Build || is_proc_macro(target_package) {
			For::Host
		} else {
			for_
		};
		self.resolved.edges.entry((id.clone(), for_)).or_default().insert(Edge {
			kind,
			package: target.clone(),
			manifest_name: dep.toml_name().to_owned(),
			extern_name,
			for_: dep_for,
		});
		let mut features: Vec<String> = dep.features.clone();
		features.extend_from_slice(extra);
		if dep.uses_default_features && target_package.features.contains_key("default") {
			features.push("default".into());
		}
		if let Some(weak) = self.weak.get(&(id.clone(), for_, toml_name(dep).to_owned())) {
			features.extend(weak.iter().cloned());
		}
		self.package(&target, dep_for, &features)
	}
}

fn toml_name(dep: &Dependency) -> &str {
	dep.toml_name()
}

fn optional_named(package: &Package, name: &str) -> bool {
	package
		.dependencies
		.iter()
		.any(|dep| dep.optional && toml_name(dep) == name)
}

pub fn is_proc_macro(package: &Package) -> bool {
	package
		.targets
		.iter()
		.any(|target| target.kind.contains(&TargetKind::ProcMacro))
}
