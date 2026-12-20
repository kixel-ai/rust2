//! Partition the solved versions before selecting a batch to edit and package.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::index::{self, Entry};
use crate::solve::{self, Input, Level, Output};
use crate::workspace::PathDependency;

/// How a release unit is gated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Flow {
	Fix,
	Additive,
	New,
	Breaking,
}

impl Flow {
	pub fn label(self) -> &'static str {
		match self {
			Self::Fix => "fix",
			Self::Additive => "additive",
			Self::New => "new",
			Self::Breaking => "breaking",
		}
	}

	fn of(input: &Input, output: &Output) -> Option<Self> {
		Some(match (&input.published, output.level) {
			(None, _) => Self::New,
			(_, Level::None) => return None,
			(_, Level::Fix) => Self::Fix,
			(_, Level::Additive) => Self::Additive,
			(_, Level::Breaking) => Self::Breaking,
		})
	}

	/// Only compatible fixes can merge automatically.
	pub fn auto_merge(self) -> bool {
		self == Self::Fix
	}
}

pub struct Unit {
	pub slug: String,
	pub flow: Flow,
	pub members: Vec<usize>,
}

type Graph = Vec<BTreeSet<usize>>;

fn reachable(graph: &Graph, start: usize) -> BTreeSet<usize> {
	let mut seen = BTreeSet::new();
	let mut stack = vec![start];
	while let Some(i) = stack.pop() {
		for &j in &graph[i] {
			if seen.insert(j) {
				stack.push(j);
			}
		}
	}
	seen.remove(&start);
	seen
}

struct Components(Vec<usize>);

impl Components {
	fn join(&mut self, i: usize, j: usize) -> bool {
		let (from, to) = (self.0[i], self.0[j]);
		if from != to {
			for root in &mut self.0 {
				if *root == from {
					*root = to;
				}
			}
		}
		from != to
	}

	fn members(&self, flows: &[Option<Flow>]) -> BTreeMap<usize, Vec<usize>> {
		let mut members = BTreeMap::<_, Vec<_>>::new();
		for (&root, i) in self.0.iter().zip(0..) {
			if flows[i].is_some() {
				members.entry(root).or_default().push(i);
			}
		}
		members
	}
}

/// Find the ready units and, for each held crate, the slugs that hold it back.
pub fn partition(
	inputs: &[Input],
	outputs: &[Output],
	dependencies: &[Vec<PathDependency>],
	entries: &[&[Entry]],
) -> (Vec<Unit>, Vec<(usize, Vec<String>)>) {
	let n = inputs.len();
	let names: BTreeMap<_, _> = inputs.iter().enumerate().map(|(i, c)| (c.name.as_str(), i)).collect();
	let flows: Vec<_> = inputs.iter().zip(outputs).map(|(i, o)| Flow::of(i, o)).collect();
	let mut components = Components((0..n).collect());
	let mut groups = BTreeMap::<_, Vec<_>>::new();
	let mut inheritor = None;
	for (i, input) in inputs.iter().enumerate().filter(|(i, _)| flows[*i].is_some()) {
		if input.inherits_version {
			components.join(i, *inheritor.get_or_insert(i));
		}
		if let Some(group) = &input.group {
			groups.entry(group).or_default().push(i);
		}
		for (name, req) in input.deps.iter().chain(&input.exposes) {
			let j = names[name.as_str()];
			if flows[j].is_some() && !req.matches(&outputs[j].next) {
				components.join(i, j);
			}
		}
	}
	let line = |v: &semver::Version| (v.major, v.minor);
	for members in groups.values() {
		let moves_together = members
			.iter()
			.any(|&i| line(&outputs[i].next) != line(&inputs[i].current))
			|| members.iter().all(|&i| line(&inputs[i].current) == (0, 0))
				&& members.iter().any(|&i| flows[i] == Some(Flow::Breaking));
		let aligned: Vec<_> = members
			.iter()
			.copied()
			.filter(|&i| {
				moves_together
					|| inputs[i]
						.published
						.as_ref()
						.is_some_and(|p| line(p) != line(&outputs[i].next))
			})
			.collect();
		if let Some((&first, rest)) = aligned.split_first() {
			for &i in rest {
				components.join(i, first);
			}
		}
	}

	let mut unavailable = vec![BTreeSet::new(); n];
	let mut waits_for_version = vec![BTreeSet::new(); n];
	for (i, deps) in dependencies.iter().enumerate().filter(|(i, _)| flows[*i].is_some()) {
		for dep in deps {
			let j = names[dep.package.as_str()];
			if flows[j].is_none() {
				continue;
			}
			if index::matching(entries[j], &dep.req, &dep.features).is_none() {
				waits_for_version[i].insert(j);
			}
			// A versioned dev edge that cannot use a published version after the edit can
			// close a cycle. Such crates have to be considered together by the packager.
			let next = &outputs[j].next;
			let adjusted;
			let req = if dep.req.matches(next) || next == &inputs[j].current {
				&dep.req
			} else {
				adjusted = crate::bump::raise(&dep.req, "", next)
					.parse()
					.expect("a generated requirement");
				&adjusted
			};
			if index::matching(entries[j], req, &dep.features).is_none() {
				unavailable[i].insert(j);
			}
		}
	}
	merge_cycles(&mut components, &unavailable);

	let normal = solve::closure(inputs);
	// A 0.0.x artifact can take a breaking bump solely because it needs a rebuild. It can
	// still travel with the unit that triggered it, whose final flow also accounts for that break.
	let rebuild = |i: usize| {
		inputs[i].artifact
			&& (flows[i] == Some(Flow::Fix)
				|| (flows[i] == Some(Flow::Breaking)
					&& !outputs[i].reasons.is_empty()
					&& outputs[i].reasons.iter().all(|r| r.starts_with("artifact of "))))
	};
	let (members, severity, waits, reachable_waits) = loop {
		let members = components.members(&flows);
		let severity: BTreeMap<_, _> = members
			.iter()
			.map(|(&root, m)| {
				(
					root,
					m.iter().filter_map(|&i| flows[i]).max().expect("a changed member"),
				)
			})
			.collect();
		let waits = wait_graph(&normal, &waits_for_version, &components, &members, &severity);
		// A mandatory component can span both ends of an otherwise acyclic dependency
		// chain. Splitting that chain across units would leave neither unit able to go first.
		if merge_cycles(&mut components, &waits) {
			continue;
		}
		let gated: BTreeSet<_> = members
			.iter()
			.filter(|(_, m)| m.iter().any(|&i| flows[i] > Some(Flow::Fix) && !rebuild(i)))
			.map(|(&root, _)| root)
			.collect();
		let mut attachments = Vec::new();
		for (&root, m) in &members {
			if gated.contains(&root) || !m.iter().any(|&i| rebuild(i)) {
				continue;
			}
			let upstream: BTreeSet<_> = m
				.iter()
				.flat_map(|&i| &normal[i])
				.filter(|&&j| flows[j].is_some())
				.map(|&j| components.0[j])
				.filter(|&j| j != root)
				.collect();
			let gates: Vec<_> = upstream.iter().copied().filter(|j| gated.contains(j)).collect();
			match gates.as_slice() {
				[only] => attachments.push((root, *only)),
				// A rebuild can be a breaking version move on 0.0.x. Its upstream fixes
				// must ship with it so the artifact actually builds with their new code.
				[] if severity[&root] == Flow::Breaking => attachments.extend(
					upstream
						.into_iter()
						.filter(|j| severity[j] == Flow::Fix)
						.map(|j| (j, root)),
				),
				_ => {}
			}
		}
		let mut changed = false;
		for (from, to) in attachments {
			changed |= components.join(from, to);
		}
		if !changed {
			let reachable_waits: Vec<_> = (0..n).map(|i| reachable(&waits, i)).collect();
			break (members, severity, waits, reachable_waits);
		}
	};
	let slugs = slugs(inputs, &flows, &members, &severity, rebuild);
	let mut ready = Vec::new();
	let mut fixes = Vec::new();
	let mut blocked = Vec::new();
	for (root, members) in members {
		let flow = severity[&root];
		let mut held: BTreeSet<_> = reachable_waits[root]
			.iter()
			.filter(|j| severity[j] > Flow::Fix)
			.map(|j| slugs[j].clone())
			.collect();
		if flow != Flow::Fix {
			for j in waits[root].iter().filter(|j| severity[j] == Flow::Fix) {
				let gates = reachable_waits[*j].iter().filter(|k| severity[k] > Flow::Fix);
				held.extend(gates.map(|k| slugs[k].clone()));
				if !reachable_waits[*j].iter().any(|k| severity[k] > Flow::Fix) {
					held.insert("fix".to_string());
				}
			}
		}
		if held.is_empty() {
			if flow == Flow::Fix {
				fixes.extend(members);
			} else {
				ready.push(Unit {
					slug: slugs[&root].clone(),
					flow,
					members,
				});
			}
		} else {
			let held: Vec<_> = held.into_iter().collect();
			blocked.extend(members.into_iter().map(|i| (i, held.clone())));
		}
	}
	if !fixes.is_empty() {
		fixes.sort_unstable();
		ready.push(Unit {
			slug: "fix".into(),
			flow: Flow::Fix,
			members: fixes,
		});
	}
	ready.sort_by(|a, b| a.slug.cmp(&b.slug));
	blocked.sort_by_key(|(i, _)| *i);
	(ready, blocked)
}

fn merge_cycles(components: &mut Components, graph: &Graph) -> bool {
	let reach: Vec<_> = (0..graph.len()).map(|i| reachable(graph, i)).collect();
	let mut changed = false;
	for (i, deps) in reach.iter().enumerate() {
		for &j in deps {
			if reach[j].contains(&i) {
				changed |= components.join(i, j);
			}
		}
	}
	changed
}

fn wait_graph(
	normal: &Graph,
	unavailable: &Graph,
	components: &Components,
	members: &BTreeMap<usize, Vec<usize>>,
	severity: &BTreeMap<usize, Flow>,
) -> Graph {
	let mut waits = vec![BTreeSet::new(); normal.len()];
	for (&root, members) in members {
		for &i in members {
			for &j in &normal[i] {
				let other = components.0[j];
				if other != root
					&& severity
						.get(&other)
						.is_some_and(|&flow| flow > Flow::Fix || severity[&root] == Flow::Fix)
				{
					waits[root].insert(other);
				}
			}
			waits[root].extend(unavailable[i].iter().map(|&j| components.0[j]).filter(|&j| j != root));
		}
	}
	waits
}

fn slugs(
	inputs: &[Input],
	flows: &[Option<Flow>],
	members: &BTreeMap<usize, Vec<usize>>,
	severity: &BTreeMap<usize, Flow>,
	rebuild: impl Fn(usize) -> bool,
) -> BTreeMap<usize, String> {
	let roots: Vec<_> = members
		.iter()
		.filter(|(root, _)| severity[root] > Flow::Fix)
		.map(|(&root, members)| {
			let representative = members
				.iter()
				.copied()
				.filter(|&i| flows[i] > Some(Flow::Fix))
				.min_by_key(|&i| {
					let input = &inputs[i];
					let own = input.published.is_none()
						|| input.breaking
						|| input.floors.iter().any(|(level, _)| *level >= Level::Additive)
						|| input
							.published
							.as_ref()
							.is_some_and(|p| solve::level_between(p, &input.current) >= Level::Additive);
					(rebuild(i), !own, &input.name)
				})
				.expect("a gated member");
			(root, &inputs[representative], severity[&root])
		})
		.collect();
	roots
		.iter()
		.map(|&(root, input, flow)| {
			let group = input.group.as_deref().filter(|group| {
				!group.is_empty()
					&& group
						.bytes()
						.all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
					&& !roots.iter().any(|&(other, member, kind)| {
						root != other
							&& flow == kind
							&& (member.name == *group || member.group.as_deref() == Some(*group))
					})
			});
			let name = group.unwrap_or(&input.name);
			(root, format!("{}-{name}", flow.label()))
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;
	use semver::{Version, VersionReq};

	fn version(s: &str) -> Version {
		s.parse().unwrap()
	}

	fn krate(name: &str, level: Level) -> Input {
		Input {
			name: name.into(),
			current: version("1.0.0"),
			published: Some(version("1.0.0")),
			inherits_version: false,
			group: None,
			artifact: false,
			deps: Vec::new(),
			changed: false,
			breaking: false,
			floors: vec![(level, "test change".into())],
			exposes: Vec::new(),
		}
	}

	fn on(input: &mut Input, dep: &str, req: &str) {
		input.deps.push((dep.to_string(), req.parse().unwrap()));
	}

	type Partition = (BTreeMap<String, (Flow, Vec<String>)>, BTreeMap<String, Vec<String>>);

	fn split(inputs: &[Input]) -> Partition {
		split_with_dev(inputs, &vec![Vec::new(); inputs.len()])
	}

	fn split_with_dev(inputs: &[Input], dev: &[Vec<(String, VersionReq)>]) -> Partition {
		let outputs = solve::solve(inputs);
		let entries: Vec<Vec<_>> = inputs
			.iter()
			.map(|i| {
				i.published
					.iter()
					.map(|v| Entry {
						vers: v.clone(),
						yanked: false,
						cksum: String::new(),
						deps: Vec::new(),
						features: BTreeMap::new(),
						features2: BTreeMap::new(),
					})
					.collect()
			})
			.collect();
		let dependencies: Vec<Vec<_>> = inputs
			.iter()
			.zip(dev)
			.map(|(input, dev)| {
				input
					.deps
					.iter()
					.chain(dev)
					.map(|(package, req)| PathDependency {
						package: package.clone(),
						rename: None,
						req: req.clone(),
						features: Vec::new(),
					})
					.collect()
			})
			.collect();
		let (ready, blocked) = partition(
			inputs,
			&outputs,
			&dependencies,
			&entries.iter().map(Vec::as_slice).collect::<Vec<_>>(),
		);
		let name = |i: usize| inputs[i].name.clone();
		(
			ready
				.into_iter()
				.map(|u| {
					let mut names: Vec<_> = u.members.into_iter().map(name).collect();
					names.sort();
					(u.slug, (u.flow, names))
				})
				.collect(),
			blocked.into_iter().map(|(i, holds)| (name(i), holds)).collect(),
		)
	}

	#[test]
	fn independent_flows_and_first_releases() {
		let mut fresh = krate("delta", Level::None);
		fresh.published = None;
		let (ready, blocked) = split(&[
			krate("alpha", Level::Breaking),
			krate("beta", Level::Breaking),
			krate("gamma", Level::Fix),
			fresh,
			krate("epsilon", Level::Fix),
			krate("zeta", Level::Additive),
		]);
		assert!(blocked.is_empty());
		for (slug, flow, members) in [
			("breaking-alpha", Flow::Breaking, &["alpha"][..]),
			("breaking-beta", Flow::Breaking, &["beta"]),
			("fix", Flow::Fix, &["epsilon", "gamma"]),
			("new-delta", Flow::New, &["delta"]),
			("additive-zeta", Flow::Additive, &["zeta"]),
		] {
			assert_eq!(ready[slug].0, flow);
			assert_eq!(ready[slug].1, members);
			assert_eq!(flow.auto_merge(), slug == "fix");
		}
		assert_eq!(ready.len(), 5);
	}

	#[test]
	fn mandatory_edges_merge_roots_and_their_dependents() {
		let mut cases = Vec::new();
		let root = || [krate("alpha", Level::Breaking), krate("beta", Level::Breaking)];
		let mut grouped = root();
		for input in &mut grouped {
			input.group = Some("core".into());
		}
		cases.push((grouped.to_vec(), "breaking-core", vec!["alpha", "beta"]));

		let mut inherited = root();
		for input in &mut inherited {
			input.inherits_version = true;
		}
		cases.push((inherited.to_vec(), "breaking-alpha", vec!["alpha", "beta"]));

		let mut uses_both = krate("client", Level::None);
		on(&mut uses_both, "alpha", "1");
		uses_both.exposes.push(("beta".into(), "1".parse().unwrap()));
		on(&mut uses_both, "beta", "*");
		cases.push((
			[root().to_vec(), vec![uses_both]].concat(),
			"breaking-alpha",
			vec!["alpha", "beta", "client"],
		));

		for (inputs, slug, names) in cases {
			let (ready, blocked) = split(&inputs);
			assert_eq!(ready.len(), 1);
			assert!(blocked.is_empty());
			assert_eq!(
				ready[slug],
				(Flow::Breaking, names.into_iter().map(String::from).collect())
			);
		}
	}

	#[test]
	fn a_dependency_chain_between_coupled_members_ships_together() {
		let core = krate("core", Level::Breaking);
		let mut adapter = krate("adapter", Level::Additive);
		on(&mut adapter, "core", "*");
		let mut app = krate("app", Level::Fix);
		on(&mut app, "core", "=1.0.0");
		on(&mut app, "adapter", "1");
		let (ready, blocked) = split(&[adapter, app, core]);
		assert!(blocked.is_empty());
		assert_eq!(ready.len(), 1);
		assert_eq!(ready.values().next().unwrap().1, ["adapter", "app", "core"]);
	}

	#[test]
	fn a_breaking_artifact_rebuild_keeps_the_fixes_it_rebuilds_for() {
		let core = krate("core", Level::Fix);
		let independent = krate("other", Level::Fix);
		let mut tool = krate("tool", Level::None);
		tool.floors.clear();
		tool.current = version("0.0.3");
		tool.published = Some(tool.current.clone());
		tool.artifact = true;
		on(&mut tool, "core", "1");
		let (ready, blocked) = split(&[core, independent, tool]);
		assert!(blocked.is_empty());
		assert_eq!(ready["breaking-tool"].1, ["core", "tool"]);
		assert_eq!(ready["fix"].1, ["other"]);
	}

	#[test]
	fn artifacts_wait_for_the_last_gate_and_other_dependents_wait_for_the_artifact() {
		let alpha = krate("alpha", Level::Additive);
		let beta = krate("beta", Level::Breaking);
		let mut artifact = krate("tool", Level::None);
		artifact.artifact = true;
		on(&mut artifact, "alpha", "*");
		on(&mut artifact, "beta", "*");
		let mut client = krate("client", Level::Fix);
		on(&mut client, "tool", "*");
		let (ready, blocked) = split(&[alpha.clone(), beta, artifact.clone(), client.clone()]);
		assert_eq!(ready.len(), 2);
		for name in ["tool", "client"] {
			assert_eq!(blocked[name], ["additive-alpha", "breaking-beta"]);
		}

		let beta = krate("beta", Level::None);
		let (ready, blocked) = split(&[alpha.clone(), beta.clone(), artifact.clone(), client]);
		assert_eq!(ready.len(), 1);
		assert_eq!(ready["additive-alpha"].1, ["alpha", "tool"]);
		assert_eq!(blocked["client"], ["additive-alpha"]);

		artifact.floors.push((Level::Additive, "new flag".into()));
		let (ready, blocked) = split(&[alpha, beta, artifact]);
		assert_eq!(ready["additive-alpha"].1, ["alpha"]);
		assert_eq!(blocked["tool"], ["additive-alpha"]);
	}

	#[test]
	fn waits_through_unchanged_libraries_and_unsatisfied_dev_requirements() {
		let mut alpha = krate("alpha", Level::None);
		alpha.published = None;
		let mut mid = krate("middle", Level::None);
		on(&mut mid, "alpha", "*");
		let mut fix = krate("fixer", Level::Fix);
		on(&mut fix, "middle", "*");
		let mut gated = krate("other", Level::Additive);
		on(&mut gated, "middle", "*");
		let tests = krate("tests", Level::Fix);
		let dev = [
			vec![],
			vec![],
			vec![],
			vec![],
			vec![("alpha".into(), "1".parse().unwrap())],
		];
		let (ready, blocked) = split_with_dev(&[alpha, mid, fix, gated, tests], &dev);
		assert_eq!(ready["new-alpha"].1, ["alpha"]);
		assert_eq!(ready.len(), 1);
		for name in ["fixer", "other", "tests"] {
			assert_eq!(blocked[name], ["new-alpha"]);
		}
		assert!(!blocked.contains_key("middle"));
	}

	#[test]
	fn dev_cycles_without_a_published_satisfier_join_but_one_way_pins_do_not() {
		let inputs = [krate("alpha", Level::Breaking), krate("beta", Level::Breaking)];
		let (ready, blocked) = split_with_dev(&inputs, &[vec![("beta".into(), "1".parse().unwrap())], vec![]]);
		assert_eq!(ready.len(), 2);
		assert!(blocked.is_empty());
		let (ready, blocked) = split_with_dev(
			&inputs,
			&[
				vec![("beta".into(), "1".parse().unwrap())],
				vec![("alpha".into(), "1".parse().unwrap())],
			],
		);
		assert_eq!(ready["breaking-alpha"].1, ["alpha", "beta"]);
		assert_eq!(ready.len(), 1);
		assert!(blocked.is_empty());
	}

	#[test]
	fn random_ungrouped_dags_match_an_independent_hold_back_model() {
		// Broad requirements mean there are no forced edges. Compute expected blockers
		// inductively in dependency order, then require the result to ignore input order.
		let mut seed = 37_u64;
		let mut random = |max| {
			seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
			(seed >> 32) % max
		};
		for _ in 0..150 {
			let mut inputs: Vec<Input> = Vec::new();
			let mut expected = BTreeMap::<_, BTreeSet<_>>::new();
			for i in 0..12 {
				let level = [Level::None, Level::Fix, Level::Additive, Level::Breaking][random(4) as usize];
				let mut input = krate(&format!("lib{i}"), level);
				let mut waiting = BTreeSet::new();
				for dep in &inputs {
					if random(4) == 0 {
						on(&mut input, &dep.name, "*");
						waiting.extend(expected[&dep.name].iter().cloned());
						let flow = match dep.floors[0].0 {
							Level::Additive => "additive",
							Level::Breaking => "breaking",
							_ => continue,
						};
						waiting.insert(format!("{flow}-{}", dep.name));
					}
				}
				expected.insert(input.name.clone(), waiting);
				inputs.push(input);
			}
			let partition = split(&inputs);
			for input in &inputs {
				let n = &input.name;
				let changed = input.floors[0].0 != Level::None;
				let count = partition.0.values().filter(|(_, members)| members.contains(n)).count();
				let waiting = &expected[n];
				if changed && !waiting.is_empty() {
					assert_eq!(&partition.1[n].iter().cloned().collect::<BTreeSet<_>>(), waiting);
					assert_eq!(count, 0);
				} else {
					assert!(!partition.1.contains_key(n));
					assert_eq!(count, usize::from(changed));
				}
			}
			inputs.reverse();
			assert_eq!(partition, split(&inputs));
		}
	}
}
