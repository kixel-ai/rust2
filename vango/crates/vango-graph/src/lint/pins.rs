//! Cargo.lock combines every kind, platform, and feature into one graph. To decide if dropping
//! an edge can turn off `default`, follow only paths back to that package, keeping each reason
//! a feature is enabled. A path that needs more flags cannot cover one that needs fewer.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::rc::Rc;

use crate::{
	lock::Lock,
	package::{DependencyKind, Package, TargetKind},
	workspace::{Loader, Resolver},
};
use anyhow::{Context, Result};
use cargo_platform::{Cfg, CfgExpr, Platform};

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

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
enum Side {
	Host,
	Target,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Guard {
	Dev,
	Feature(String),
	Kept(usize, usize),
	Platform(Side, Platform),
}
type When = BTreeSet<Guard>;

fn disjoint(a: &Platform, b: &Platform) -> bool {
	match (a, b) {
		(Platform::Name(a), Platform::Name(b)) => a != b,
		(Platform::Cfg(a), Platform::Cfg(b)) => match (a, b) {
			(CfgExpr::Not(x), y) | (y, CfgExpr::Not(x)) => **x == *y,
			(CfgExpr::Value(Cfg::Name(a)), CfgExpr::Value(Cfg::Name(b))) => matches!(
				(a.name.as_str(), b.name.as_str()),
				("unix", "windows") | ("windows", "unix")
			),
			(CfgExpr::Value(Cfg::KeyPair(k, a)), CfgExpr::Value(Cfg::KeyPair(l, b))) => {
				k == l
					&& matches!(
						k.name.as_str(),
						"target_os"
							| "target_arch" | "target_env"
							| "target_endian" | "target_pointer_width"
							| "target_vendor"
					) && a != b
			}
			_ => false,
		},
		_ => false,
	}
}

/// One package in one of Cargo's feature unification domains.
#[derive(Default, Clone)]
struct Active {
	present: Vec<When>,
	values: HashMap<String, Vec<When>>,
}

/// Keep the minimal conditions. This also bounds repeated paths through feature cycles.
fn insert(ways: &mut Vec<When>, when: &When) -> bool {
	if ways.iter().any(|old| old.is_subset(when)) {
		return false;
	}
	ways.retain(|old| !when.is_subset(old));
	ways.push(when.clone());
	true
}

impl Active {
	fn enable(&mut self, package: &Package, feature: &str, when: &When) -> bool {
		let mut changed = false;
		let mut pending = vec![feature];
		while let Some(value) = pending.pop() {
			if !insert(self.values.entry(value.to_owned()).or_default(), when) {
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
				insert(self.values.entry(format!("dep:{name}")).or_default(), when);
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
	packages: HashMap<usize, Rc<Package>>,
}

impl<'a, 's> Graph<'a, 's> {
	pub(super) fn new(resolver: &'a Resolver, loader: &'a mut Loader<'s>, edits: &'a HashSet<(usize, usize)>) -> Self {
		Self {
			resolver,
			loader,
			edits,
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

	pub(super) fn loses_default(
		&mut self,
		owner: &Package,
		edge: (usize, usize),
		defaults: Defaults,
		moving: bool,
	) -> Result<bool> {
		let (own, position) = edge;
		let candidate = &owner.dependencies[position];
		let Defaults { target, ancestors } = defaults;
		let host = |package: &Package| package.targets.iter().any(|t| t.is_proc_macro());
		let side = if candidate.kind == DependencyKind::Build || host(self.package(target)?.as_ref()) {
			Side::Host
		} else {
			Side::Target
		};
		let mut initial = Active {
			present: vec![When::new()],
			..Active::default()
		};
		// Any member feature (including default) can be independently selected or omitted.
		for feature in owner.features.keys() {
			initial.enable(owner, feature, &When::from([Guard::Feature(feature.clone())]));
		}
		let root = (own, Side::Target);
		let mut active = HashMap::from([(root, initial)]);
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
				if (index, number) == edge
					|| (dep.kind == DependencyKind::Development && (moving || index != own))
					|| (dep.kind == DependencyKind::Build
						&& !package
							.targets
							.iter()
							.any(|t| t.kind.contains(&TargetKind::CustomBuild)))
				{
					continue;
				}
				let platform = if dep.kind == DependencyKind::Build {
					Side::Host
				} else {
					domain
				};
				if side == Side::Target && platform == Side::Host {
					continue;
				}
				let ways = if dep.optional {
					let Some(ways) = state.values.get(&format!("dep:{}", dep.toml_name())) else {
						continue;
					};
					ways
				} else {
					&state.present
				};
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
				let downstream = active.entry(key).or_default();
				let mut changed = false;
				for when in ways {
					let mut when = when.clone();
					if self.edits.contains(&(index, number)) {
						when.insert(Guard::Kept(index, number));
					}
					if let Some(cfg) = &dep.target {
						when.insert(Guard::Platform(platform, cfg.clone()));
					}
					if dep.kind == DependencyKind::Development {
						when.insert(Guard::Dev);
					}
					changed |= insert(&mut downstream.present, &when);
					if dep.uses_default_features && next.features.contains_key("default") {
						changed |= downstream.enable(&next, "default", &when);
					}
					for feature in &dep.features {
						changed |= downstream.enable(&next, feature, &when);
					}
					// Weak forwarding requests a feature only where another edge enabled the dependency.
					for (value, conditions) in &state.values {
						if let Some((name, feature)) = value.split_once('/')
							&& name.trim_end_matches('?') == dep.toml_name()
						{
							for condition in conditions {
								changed |= downstream.enable(&next, feature, &when.union(condition).cloned().collect());
							}
						}
					}
				}
				if changed && child != target && !queue.contains(&key) {
					queue.push_back(key);
				}
			}
		}
		let Some(reached) = active.get(&(target, side)) else {
			return Ok(false);
		};
		for path in &reached.present {
			let mut when = path.clone();
			if candidate.kind == DependencyKind::Development {
				when.insert(Guard::Dev);
			}
			if let Some(cfg) = &candidate.target {
				let platform = if candidate.kind == DependencyKind::Build {
					Side::Host
				} else {
					Side::Target
				};
				if path
					.iter()
					.any(|guard| matches!(guard, Guard::Platform(s, other) if *s == platform && disjoint(cfg, other)))
				{
					continue;
				}
				when.insert(Guard::Platform(platform, cfg.clone()));
			}
			if !reached
				.values
				.get("default")
				.is_some_and(|ways| ways.iter().any(|way| way.is_subset(&when)))
			{
				return Ok(true);
			}
		}
		Ok(false)
	}
}
