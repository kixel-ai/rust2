//! Cargo unifies features across independently selected workspace members. An edit is safe
//! if the owner alone still enables `default` with no features selected, or every remaining
//! way to build the dependency enables it directly.

use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

use super::Member;
use crate::{
	lock::Lock,
	package::{DependencyKind, Package, TargetKind},
	source::CRATES_IO,
	workspace::{Loader, Resolver},
};
use anyhow::{Context, Result};

/// Stop at the member: a dev cycle through it is not another path to the candidate.
pub(super) fn ancestors(lock: &Lock, owner: usize, target: usize) -> HashSet<usize> {
	let mut reverse = vec![Vec::new(); lock.entries.len()];
	for (i, entry) in lock.entries.iter().enumerate() {
		if i != owner {
			for &child in &entry.dependencies {
				reverse[child].push(i);
			}
		}
	}
	let mut seen = HashSet::new();
	let mut stack = vec![target];
	while let Some(i) = stack.pop() {
		if seen.insert(i) {
			stack.extend(&reverse[i]);
		}
	}
	seen
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Side {
	Host,
	Target,
}

impl Side {
	fn platform(self, kind: DependencyKind) -> Self {
		if kind == DependencyKind::Build {
			Self::Host
		} else {
			self
		}
	}
}

fn host(package: &Package) -> bool {
	package.targets.iter().any(|t| t.is_proc_macro())
}

fn has_build_script(package: &Package) -> bool {
	package
		.targets
		.iter()
		.any(|t| t.kind.contains(&TargetKind::CustomBuild))
}

/// Features and dependency requests active in one Cargo feature domain.
#[derive(Default, Clone)]
struct Active {
	values: HashSet<String>,
}

impl Active {
	fn enable(&mut self, package: &Package, feature: &str) -> bool {
		let mut changed = false;
		let mut pending = vec![feature];
		while let Some(value) = pending.pop() {
			if !self.values.insert(value.to_owned()) {
				continue;
			}
			changed = true;
			if let Some(implied) = package.features.get(value) {
				pending.extend(implied.iter().map(String::as_str));
			} else if let Some((name, _)) = value.split_once('/')
				&& !name.ends_with('?')
				&& package
					.dependencies
					.iter()
					.any(|dep| dep.optional && dep.toml_name() == name)
			{
				self.values.insert(format!("dep:{name}"));
				if package.features.contains_key(name) {
					pending.push(name);
				}
			}
		}
		changed
	}
}

/// The lock entries on paths to a candidate that declares a default feature.
pub(super) struct Defaults {
	pub target: usize,
	pub ancestors: HashSet<usize>,
}

/// The part of a locked graph needed to check proposed edits.
pub(super) struct Graph<'a, 's> {
	resolver: &'a Resolver,
	loader: &'a mut Loader<'s>,
	edits: &'a HashSet<(usize, usize)>,
	members: &'a [Member],
	packages: HashMap<usize, Rc<Package>>,
}

impl<'a, 's> Graph<'a, 's> {
	pub(super) fn new(
		resolver: &'a Resolver,
		loader: &'a mut Loader<'s>,
		edits: &'a HashSet<(usize, usize)>,
		members: &'a [Member],
	) -> Self {
		Self {
			resolver,
			loader,
			edits,
			members,
			packages: HashMap::new(),
		}
	}

	fn package(&mut self, index: usize) -> Result<Rc<Package>> {
		if let Some(package) = self.packages.get(&index) {
			return Ok(package.clone());
		}
		let id = self.resolver.id(index)?;
		let entry = &self.resolver.lock.entries[index];
		let (manifest, workspace) = self.loader.manifest_for(entry, &id)?;
		let package = Rc::new(self.loader.package(entry, id, &manifest, workspace.as_deref())?);
		self.packages.insert(index, package.clone());
		Ok(package)
	}

	pub(super) fn loses_default(&mut self, owner: &Package, edge: (usize, usize), defaults: Defaults) -> Result<bool> {
		let (own, position) = edge;
		let candidate = &owner.dependencies[position];
		let Defaults { target, ancestors } = defaults;
		let pinned = self.package(target)?;
		let cfg_side = Side::Target.platform(candidate.kind);
		let side = if host(&pinned) { Side::Host } else { cfg_side };

		// More owner features can only add to the requests made by this minimal build.
		// Presence in the map also schedules a package with no active features once.
		let root = (own, Side::Target);
		let mut active = HashMap::from([(root, Active::default())]);
		let mut queue = VecDeque::from([root]);
		while let Some(unit @ (index, domain)) = queue.pop_front() {
			let loaded;
			let package = if index == own {
				owner
			} else {
				loaded = self.package(index)?;
				&loaded
			};
			let state = active[&unit].clone();
			for (number, dep) in package.dependencies.iter().enumerate() {
				let platform = domain.platform(dep.kind);
				if self.edits.contains(&(index, number))
					|| (dep.kind == DependencyKind::Development && (index != own || candidate.kind != dep.kind))
					|| (dep.kind == DependencyKind::Build && !has_build_script(package))
					|| (side == Side::Target && platform == Side::Host)
					|| (dep.target.is_some() && (platform != cfg_side || dep.target != candidate.target))
					|| (dep.optional && !state.values.contains(&format!("dep:{}", dep.toml_name())))
				{
					continue;
				}
				if !self.resolver.lock.entries[index]
					.dependencies
					.iter()
					.any(|i| ancestors.contains(i) && self.resolver.lock.entries[*i].name == dep.name)
				{
					continue;
				}
				let child = self
					.resolver
					.resolve(index, dep, true)?
					.with_context(|| format!("Cargo.lock does not resolve {} of {}", dep.name, package.name))?;
				if !ancestors.contains(&child) {
					continue;
				}
				let next = self.package(child)?;
				let key = (child, if host(&next) { Side::Host } else { platform });
				let mut changed = !active.contains_key(&key);
				let downstream = active.entry(key).or_default();
				if dep.uses_default_features && next.features.contains_key("default") {
					changed |= downstream.enable(&next, "default");
				}
				for feature in &dep.features {
					changed |= downstream.enable(&next, feature);
				}
				// Forward weak requests only once the optional edge is active.
				for value in &state.values {
					if let Some((name, feature)) = value.split_once('/')
						&& name.trim_end_matches('?') == dep.toml_name()
					{
						changed |= downstream.enable(&next, feature);
					}
				}
				if key == (target, side) && downstream.values.contains("default") {
					return Ok(false);
				}
				if changed && child != target && !queue.contains(&key) {
					queue.push_back(key);
				}
			}
		}

		// A member can be selected directly with --no-default-features. Otherwise
		// Cargo must have entered through a locked predecessor, possibly one that
		// only becomes active when a different member is selected.
		let members = self.members;
		let member = |pkg: &Package| members.iter().any(|m| m.package.manifest_path == pkg.manifest_path);
		if member(&pinned) {
			return Ok(true);
		}
		for (index, entry) in self.resolver.lock.entries.iter().enumerate() {
			if !entry.dependencies.contains(&target) {
				continue;
			}
			let package = self.package(index)?;
			if side == Side::Target && entry.source.as_deref() == Some(CRATES_IO) && host(&package) {
				continue;
			}
			for (number, dep) in package.dependencies.iter().enumerate() {
				if (index, number) == edge
					|| dep.name != pinned.name
					|| (dep.kind == DependencyKind::Development && !member(&package))
					|| (dep.kind == DependencyKind::Build && (side == Side::Target || !has_build_script(&package)))
				{
					continue;
				}
				if !dep.uses_default_features
					&& !dep.features.iter().any(|f| f == "default")
					&& self.resolver.resolve(index, dep, false)? == Some(target)
				{
					return Ok(true);
				}
			}
		}
		Ok(false)
	}
}
