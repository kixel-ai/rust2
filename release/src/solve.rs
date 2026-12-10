//! The version solver: one fixed point over change levels, shared versions, version groups,
//! dependency requirements, and artifact cascades, so no rule ever undoes another's bump.

use std::collections::{BTreeMap, BTreeSet};

use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};

/// How far a crate's next version must move from its published one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
	None,
	/// A compatible change that adds no API: a patch.
	Fix,
	/// A compatible API addition: a minor from `1.0`, a patch on `0.x`, whose minor is breaking.
	Additive,
	/// An incompatible change.
	Breaking,
}

/// One publishable crate as the solver sees it.
#[derive(Clone, Debug)]
pub struct Input {
	pub name: String,
	/// The manifest's version, which may sit above `published` when bumped by hand.
	pub current: Version,
	/// The latest non-yanked stable version on crates.io.
	pub published: Option<Version>,
	/// Shares the full version from `[workspace.package]`.
	pub inherits_version: bool,
	pub group: Option<String>,
	/// Ships a `bin`, `cdylib`, or `staticlib`, so it rebuilds with its dependencies' fixes.
	pub artifact: bool,
	/// Normal and build dependencies on other publishable workspace crates, with their requirements.
	pub deps: Vec<(String, VersionReq)>,
	/// Packaged code or manifest changed since `published`.
	pub changed: bool,
	/// A commit since `published` carries a conventional-commit breaking marker.
	pub breaking: bool,
	/// Levels an API check found, each with its reason.
	pub floors: Vec<(Level, String)>,
	/// Workspace dependencies whose items the published public API exposes, with the published
	/// requirement on each: moving one outside it breaks this crate's callers.
	pub exposes: Vec<(String, VersionReq)>,
}

/// A dependency requirement that rejects the dependency's planned version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
	pub dependency: String,
	pub req: VersionReq,
	pub version: Version,
}

/// The solver's verdict for one crate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
	pub next: Version,
	pub reasons: Vec<String>,
	/// Requirements the bumper must raise before publishing.
	pub updates: Vec<Update>,
	/// A dependency moved out of a requirement, so the crate's public API needs re-checking.
	pub recheck: bool,
	/// How far `next` moves from the published version, as the rules required it: an additive
	/// `0.x` change stays additive though it takes a patch. `None` for a first release.
	pub level: Level,
}

/// Whether moving from `from` to `to` crosses Cargo's caret compatibility boundary.
pub fn incompatible(from: &Version, to: &Version) -> bool {
	from.major != to.major
		|| (from.major == 0 && (from.minor != to.minor || (from.minor == 0 && from.patch != to.patch)))
}

/// The level a move from `published` to `next` reaches: a compatible minor from `1.0` is additive.
pub fn level_between(published: &Version, next: &Version) -> Level {
	if published == next {
		Level::None
	} else if incompatible(published, next) {
		Level::Breaking
	} else if published.minor != next.minor {
		Level::Additive
	} else {
		Level::Fix
	}
}

fn breaking_from(v: &Version) -> Version {
	match (v.major, v.minor) {
		(0, 0) => Version::new(0, 0, v.patch + 1),
		(0, minor) => Version::new(0, minor + 1, 0),
		(major, _) => Version::new(major + 1, 0, 0),
	}
}

fn required(published: &Version, level: Level) -> Version {
	match level {
		Level::None => published.clone(),
		Level::Breaking => breaking_from(published),
		_ if line(published) == (0, 0) => breaking_from(published),
		Level::Additive if published.major > 0 => Version::new(published.major, published.minor + 1, 0),
		Level::Fix | Level::Additive => Version::new(published.major, published.minor, published.patch + 1),
	}
}

fn line(v: &Version) -> (u64, u64) {
	(v.major, v.minor)
}

/// Whether a group's members are all `0.0.x`, which share no minor: each bump breaks alone.
fn tiny(inputs: &[Input], group: &str) -> bool {
	inputs
		.iter()
		.filter(|m| m.group.as_deref() == Some(group))
		.all(|m| line(&m.current) == (0, 0))
}

/// The highest `MAJOR.MINOR` any member of `group` reaches in `next`.
fn group_line(inputs: &[Input], next: &[Version], group: &str) -> (u64, u64) {
	inputs
		.iter()
		.zip(next)
		.filter(|(m, _)| m.group.as_deref() == Some(group))
		.map(|(_, v)| line(v))
		.max()
		.expect("a group has members")
}

/// The level a member of a group must take to reach the group's `target` line: a compatible
/// minor within one major from `1.0`, and otherwise a breaking move.
fn joining(input: &Input, target: (u64, u64)) -> Level {
	match &input.published {
		Some(p) if p.major > 0 && p.major == target.0 => Level::Additive,
		_ => Level::Breaking,
	}
}

/// Move each group member whose level lets it reach the highest line any member reaches up to
/// that line's `.0`.
fn align_groups(inputs: &[Input], levels: &[Level], next: &mut [Version]) {
	for (i, input) in inputs.iter().enumerate() {
		let Some(group) = &input.group else { continue };
		if levels[i] < Level::Additive || tiny(inputs, group) {
			continue;
		}
		let target = group_line(inputs, next, group);
		if line(&next[i]) < target && levels[i] >= joining(input, target) {
			next[i] = Version::new(target.0, target.1, 0);
		}
	}
}

/// Each crate's next version for the current levels and workspace constraints.
fn versions(inputs: &[Input], levels: &[Level], reasons: &mut [BTreeSet<String>]) -> Vec<Version> {
	let mut next: Vec<Version> = inputs
		.iter()
		.zip(levels)
		.map(|(input, &level)| match &input.published {
			None => input.current.clone(),
			Some(published) => input.current.clone().max(required(published, level)),
		})
		.collect();
	align_groups(inputs, levels, &mut next);
	let shared = inputs
		.iter()
		.zip(&next)
		.filter_map(|(input, version)| input.inherits_version.then_some(version))
		.max()
		.cloned();
	if let Some(shared) = shared {
		for (i, input) in inputs.iter().enumerate() {
			if input.inherits_version && next[i] < shared {
				next[i] = shared.clone();
				reasons[i].insert("inherits workspace version".into());
			}
		}
		// An inheritor lifted by another group can bring its own group to the new line.
		align_groups(inputs, levels, &mut next);
	}
	next
}

/// Each crate's workspace dependencies, transitively, by index.
pub fn closure(inputs: &[Input]) -> Vec<BTreeSet<usize>> {
	let index: BTreeMap<&str, usize> = inputs
		.iter()
		.enumerate()
		.map(|(i, input)| (input.name.as_str(), i))
		.collect();
	(0..inputs.len())
		.map(|start| {
			let mut seen = BTreeSet::new();
			let mut stack = vec![start];
			while let Some(i) = stack.pop() {
				for (dep, _) in &inputs[i].deps {
					let j = index[dep.as_str()];
					if seen.insert(j) {
						stack.push(j);
					}
				}
			}
			seen.remove(&start);
			seen
		})
		.collect()
}

/// Solve every crate's next version; the result is a fixed point, so solving it again changes nothing.
pub fn solve(inputs: &[Input]) -> Vec<Output> {
	let index: BTreeMap<&str, usize> = inputs
		.iter()
		.enumerate()
		.map(|(i, input)| (input.name.as_str(), i))
		.collect();
	let mut levels = vec![Level::None; inputs.len()];
	let mut reasons: Vec<BTreeSet<String>> = vec![BTreeSet::new(); inputs.len()];
	let mut recheck = vec![false; inputs.len()];
	let raise = |levels: &mut [Level], reasons: &mut [BTreeSet<String>], i: usize, level: Level, why: String| {
		reasons[i].insert(why);
		if level > levels[i] {
			levels[i] = level;
			true
		} else {
			false
		}
	};
	for (i, input) in inputs.iter().enumerate() {
		if input.published.is_none() {
			reasons[i].insert("first release".into());
			continue;
		}
		if input.changed {
			raise(&mut levels, &mut reasons, i, Level::Fix, "code change".into());
		}
		if input.breaking {
			raise(&mut levels, &mut reasons, i, Level::Breaking, "breaking commit".into());
		}
		for (level, why) in &input.floors {
			raise(&mut levels, &mut reasons, i, *level, why.clone());
		}
	}
	// Each crate's workspace dependencies, transitively, for the artifact cascade.
	let closure = closure(inputs);

	loop {
		let next = versions(inputs, &levels, &mut reasons);
		let mut moved = false;
		for (i, input) in inputs.iter().enumerate() {
			for (dep, req) in &input.deps {
				let j = index[dep.as_str()];
				if !req.matches(&next[j]) {
					recheck[i] = true;
					moved |= raise(
						&mut levels,
						&mut reasons,
						i,
						Level::Fix,
						format!("requirement on {dep}"),
					);
				}
			}
			for (dep, req) in &input.exposes {
				let j = index[dep.as_str()];
				if !req.matches(&next[j]) && levels[i] < Level::Breaking {
					moved |= raise(
						&mut levels,
						&mut reasons,
						i,
						Level::Breaking,
						format!("exposes {dep} {}", next[j]),
					);
				}
			}
			if input.artifact {
				for &j in &closure[i] {
					let bumped = inputs[j].published.as_ref() != Some(&next[j]);
					if bumped && levels[i] < Level::Fix {
						moved |= raise(
							&mut levels,
							&mut reasons,
							i,
							Level::Fix,
							format!("artifact of {}", inputs[j].name),
						);
					}
				}
			}
			// A member below the group's line moves to join it: a compatible minor within one major
			// from 1.0, and otherwise a break, a first release included. In a 0.0.x group, any
			// member's bump breaks every member.
			if let Some(group) = &input.group {
				let join = if tiny(inputs, group) {
					inputs
						.iter()
						.zip(&levels)
						.any(|(m, &l)| m.group.as_ref() == Some(group) && l == Level::Breaking)
						.then_some(Level::Breaking)
				} else {
					let target = group_line(inputs, &next, group);
					(line(&next[i]) < target).then(|| joining(input, target))
				};
				if let Some(level) = join
					&& levels[i] < level
				{
					let why = match level {
						Level::Breaking => format!("group {group} breaks"),
						_ => format!("group {group} moves its minor"),
					};
					moved |= raise(&mut levels, &mut reasons, i, level, why);
				}
			}
			let Some(published) = &input.published else { continue };
			// A hand bump in the manifest counts as the level it reaches.
			let level = level_between(published, &input.current);
			if level > levels[i] {
				moved |= raise(
					&mut levels,
					&mut reasons,
					i,
					level,
					format!("manifest already at {}", input.current),
				);
			}
			// A 0.0.x patch already breaks, which the group lift below must see.
			let reached = level_between(published, &next[i]);
			if reached > levels[i] {
				levels[i] = reached;
				moved = true;
			}
		}
		if !moved {
			return inputs
				.iter()
				.enumerate()
				.map(|(i, input)| Output {
					next: next[i].clone(),
					reasons: if input.published.as_ref() == Some(&next[i]) {
						Vec::new()
					} else {
						reasons[i].iter().cloned().collect()
					},
					updates: input
						.deps
						.iter()
						.filter_map(|(dep, req)| {
							let version = &next[index[dep.as_str()]];
							(!req.matches(version)).then(|| Update {
								dependency: dep.clone(),
								req: req.clone(),
								version: version.clone(),
							})
						})
						.collect(),
					recheck: recheck[i],
					level: if input.published.is_some() {
						levels[i]
					} else {
						Level::None
					},
				})
				.collect();
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn v(s: &str) -> Version {
		Version::parse(s).unwrap()
	}

	fn lib(name: &str, version: &str) -> Input {
		Input {
			name: name.into(),
			current: v(version),
			published: Some(v(version)),
			inherits_version: false,
			group: None,
			artifact: false,
			deps: Vec::new(),
			changed: false,
			breaking: false,
			floors: Vec::new(),
			exposes: Vec::new(),
		}
	}

	fn dep(mut input: Input, on: &str, req: &str) -> Input {
		input.deps.push((on.into(), VersionReq::parse(req).unwrap()));
		input
	}

	fn grouped(mut input: Input, group: &str) -> Input {
		input.group = Some(group.into());
		input
	}

	fn next(inputs: &[Input]) -> BTreeMap<String, String> {
		inputs
			.iter()
			.zip(solve(inputs))
			.map(|(i, o)| (i.name.clone(), o.next.to_string()))
			.collect()
	}

	fn expect(inputs: &[Input], want: &[(&str, &str)]) {
		let got = next(inputs);
		let want: BTreeMap<String, String> = want.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect();
		assert_eq!(got, want);
	}

	/// Publish a plan: every crate's published and current versions move to its next, its
	/// requirements rise to what the plan asked, and no code has changed since.
	fn release(inputs: &[Input]) -> Vec<Input> {
		let outputs = solve(inputs);
		let next: BTreeMap<&str, &Version> = inputs
			.iter()
			.zip(&outputs)
			.map(|(i, o)| (i.name.as_str(), &o.next))
			.collect();
		inputs
			.iter()
			.zip(&outputs)
			.map(|(input, output)| Input {
				current: output.next.clone(),
				published: Some(output.next.clone()),
				changed: false,
				breaking: false,
				floors: Vec::new(),
				exposes: input
					.exposes
					.iter()
					.map(|(d, req)| {
						let version = next[d.as_str()];
						let req = if req.matches(version) {
							req.clone()
						} else {
							VersionReq::parse(&version.to_string()).unwrap()
						};
						(d.clone(), req)
					})
					.collect(),
				deps: input
					.deps
					.iter()
					.map(|(d, req)| {
						let version = next[d.as_str()];
						// The bumper raises a rejected requirement to the new version's caret.
						let req = if req.matches(version) {
							req.clone()
						} else {
							VersionReq::parse(&version.to_string()).unwrap()
						};
						(d.clone(), req)
					})
					.collect(),
				..input.clone()
			})
			.collect()
	}

	/// moq-dev/moq#10377: kuic depends on moq-crypto, which its group siblings lack. A
	/// moq-crypto release must patch only kuic, and every following no-op run must stay put.
	fn kuic(crypto_req: &str) -> Vec<Input> {
		vec![
			lib("moq-crypto", "0.0.11"),
			grouped(dep(lib("kuic", "0.1.0"), "moq-crypto", crypto_req), "kuic"),
			grouped(dep(lib("kuic-sock", "0.1.0"), "kuic", "0.1.0"), "kuic"),
			grouped(lib("kongest", "0.1.0"), "kuic"),
			grouped(lib("kio", "0.7.0"), "kio"),
			grouped(dep(lib("kio-macros", "0.7.0"), "kio", "0.7.0"), "kio"),
		]
	}

	#[test]
	fn group_dependency_converges_without_ping_pong() {
		let mut inputs = kuic("0.0.11");
		inputs[0].changed = true;
		let outputs = solve(&inputs);
		expect(
			&inputs,
			&[
				("moq-crypto", "0.0.12"),
				("kuic", "0.1.1"),
				("kuic-sock", "0.1.0"),
				("kongest", "0.1.0"),
				("kio", "0.7.0"),
				("kio-macros", "0.7.0"),
			],
		);
		assert!(outputs[1].recheck);
		assert_eq!(
			outputs[1].updates,
			vec![Update {
				dependency: "moq-crypto".into(),
				req: VersionReq::parse("0.0.11").unwrap(),
				version: v("0.0.12")
			}]
		);
		assert!(!outputs[2].recheck && outputs[2].updates.is_empty());

		let mut released = release(&inputs);
		for _ in 0..3 {
			let outputs = solve(&released);
			for (input, output) in released.iter().zip(&outputs) {
				assert_eq!(
					Some(&output.next),
					input.published.as_ref(),
					"{} moved on a no-op run",
					input.name
				);
				assert!(output.reasons.is_empty() && output.updates.is_empty());
			}
			released = release(&released);
		}
	}

	#[test]
	fn solving_is_deterministic_and_idempotent() {
		let mut inputs = kuic("0.0.11");
		inputs[0].changed = true;
		inputs[5].breaking = true;
		let first = solve(&inputs);
		assert_eq!(first, solve(&inputs));
		// Feeding the plan back as hand bumps reproduces it exactly.
		let bumped: Vec<Input> = inputs
			.iter()
			.zip(&first)
			.map(|(i, o)| Input {
				current: o.next.clone(),
				..i.clone()
			})
			.collect();
		assert_eq!(
			first.iter().map(|o| &o.next).collect::<Vec<_>>(),
			solve(&bumped).iter().map(|o| &o.next).collect::<Vec<_>>()
		);
	}

	#[test]
	fn compatible_library_fix_cascades_only_to_artifacts() {
		let mut core = lib("moq-lite", "0.10.3");
		core.changed = true;
		let mut relay = dep(lib("moq-relay", "0.17.19"), "moq-native", "0.10");
		relay.artifact = true;
		let mut ffi = dep(lib("moq-ffi", "0.2.0"), "moq-lite", "0.10.0");
		ffi.artifact = true;
		let inputs = vec![
			core,
			dep(lib("moq-native", "0.10.1"), "moq-lite", "0.10.0"),
			relay,
			ffi,
			lib("unrelated", "1.0.0"),
		];
		expect(
			&inputs,
			&[
				("moq-lite", "0.10.4"),
				("moq-native", "0.10.1"),
				("moq-relay", "0.17.20"),
				("moq-ffi", "0.2.1"),
				("unrelated", "1.0.0"),
			],
		);
		assert!(solve(&inputs).iter().all(|o| !o.recheck));
	}

	#[test]
	fn rejected_requirements_schedule_dependents() {
		let mut crypto = lib("moq-crypto", "0.0.11");
		crypto.changed = true;
		let mut exact = lib("exact", "1.2.3");
		exact.changed = true;
		let mut tilde = lib("tilde", "2.0.0");
		tilde.breaking = true;
		let inputs = vec![
			crypto,
			exact,
			tilde,
			dep(lib("caret", "0.3.0"), "moq-crypto", "0.0.11"),
			dep(lib("pinned", "0.3.0"), "exact", "=1.2.3"),
			dep(lib("tilded", "0.3.0"), "tilde", "~2.0"),
			dep(lib("loose", "0.3.0"), "exact", "1.2"),
		];
		expect(
			&inputs,
			&[
				("moq-crypto", "0.0.12"),
				("exact", "1.2.4"),
				("tilde", "3.0.0"),
				("caret", "0.3.1"),
				("pinned", "0.3.1"),
				("tilded", "0.3.1"),
				("loose", "0.3.0"),
			],
		);
		let outputs = solve(&inputs);
		assert_eq!(
			outputs.iter().map(|o| o.recheck).collect::<Vec<_>>(),
			[false, false, false, true, true, true, false]
		);
	}

	#[test]
	fn breaking_member_lifts_its_group() {
		let mut quic = grouped(lib("kuic", "0.1.4"), "kuic");
		quic.breaking = true;
		let mut sock = grouped(lib("kuic-sock", "0.1.2"), "kuic");
		sock.changed = true;
		let tiny = |name: &str, patch| grouped(lib(name, &format!("0.0.{patch}")), "tiny");
		let mut first = tiny("tiny-a", 3);
		first.changed = true;
		let inputs = vec![
			quic,
			sock,
			grouped(lib("kongest", "0.1.9"), "kuic"),
			first,
			tiny("tiny-b", 7),
			lib("solo", "0.1.0"),
		];
		expect(
			&inputs,
			&[
				("kuic", "0.2.0"),
				("kuic-sock", "0.2.0"),
				("kongest", "0.2.0"),
				("tiny-a", "0.0.4"),
				("tiny-b", "0.0.8"),
				("solo", "0.1.0"),
			],
		);
	}

	#[test]
	fn compatible_member_bump_leaves_siblings() {
		let mut quic = grouped(lib("kuic", "0.1.4"), "kuic");
		quic.changed = true;
		expect(
			&[quic, grouped(lib("kongest", "0.1.9"), "kuic")],
			&[("kuic", "0.1.5"), ("kongest", "0.1.9")],
		);
	}

	#[test]
	fn workspace_version_links_groups_and_dependent_requirements() {
		let inheritor = |name| Input {
			inherits_version: true,
			..lib(name, "0.3.3")
		};
		let mut first = inheritor("first");
		first.published = None;
		let mut trigger = grouped(lib("trigger", "0.3.1"), "source");
		trigger.breaking = true;
		let mut peer = grouped(lib("peer", "0.3.7"), "peer");
		// Catching up to 0.3 already satisfies its own breaking floor.
		peer.published = Some(v("0.2.7"));
		let mut dependent = dep(lib("dependent", "1.2.0"), "right", "0.3");
		dependent.exposes = dependent.deps.clone();
		let inputs = [
			first,
			trigger,
			grouped(inheritor("left"), "source"),
			grouped(inheritor("right"), "peer"),
			peer,
			dependent,
		];
		expect(
			&inputs,
			&[
				("first", "0.4.0"),
				("trigger", "0.4.0"),
				("left", "0.4.0"),
				("right", "0.4.0"),
				("peer", "0.4.0"),
				("dependent", "2.0.0"),
			],
		);
		let outputs = solve(&inputs);
		let dependent = &outputs[5];
		assert!(dependent.recheck);
		assert_eq!(
			dependent.updates,
			[Update {
				dependency: "right".into(),
				req: VersionReq::parse("0.3").unwrap(),
				version: v("0.4.0"),
			}]
		);
		assert!(dependent.reasons.contains(&"exposes right 0.4.0".to_string()));
	}

	#[test]
	fn hand_bumps_are_kept_and_gate() {
		// The kuic group was bumped to 0.2.0 by hand and never published: keep it.
		let mut quic = grouped(lib("kuic", "0.2.0"), "kuic");
		quic.published = Some(v("0.1.4"));
		quic.changed = true;
		let mut gest = grouped(lib("kongest", "0.2.0"), "kuic");
		gest.published = Some(v("0.1.9"));
		let mut patched = lib("patched", "1.4.2");
		patched.published = Some(v("1.4.1"));
		let inputs = vec![quic, gest, patched];
		expect(
			&inputs,
			&[("kuic", "0.2.0"), ("kongest", "0.2.0"), ("patched", "1.4.2")],
		);
		// A member catching up to a line its sibling already published moves alone.
		let mut behind = grouped(lib("kongest", "0.2.0"), "kuic");
		behind.published = Some(v("0.1.9"));
		expect(
			&[grouped(lib("kuic", "0.2.0"), "kuic"), behind],
			&[("kuic", "0.2.0"), ("kongest", "0.2.0")],
		);
		// A breaking floor above a hand-bumped patch still wins.
		let mut floor = lib("floor", "1.4.2");
		floor.published = Some(v("1.4.1"));
		floor.breaking = true;
		expect(&[floor], &[("floor", "2.0.0")]);
	}

	#[test]
	fn exposed_dependency_break_breaks_the_dependent() {
		let mut core = lib("core", "0.1.3");
		core.floors.push((Level::Breaking, "API break".into()));
		let mut exposing = dep(lib("exposing", "1.2.0"), "core", "0.1");
		exposing
			.exposes
			.push(("core".into(), VersionReq::parse("0.1").unwrap()));
		let internal = dep(lib("internal", "1.2.0"), "core", "0.1");
		let outputs = solve(&[core.clone(), exposing, internal]);
		assert_eq!(outputs[0].next, v("0.2.0"));
		assert_eq!(outputs[1].next, v("2.0.0"));
		assert!(outputs[1].reasons.contains(&"exposes core 0.2.0".to_string()));
		// Its requirement still needs raising and a re-check, but its API exposes nothing of core.
		assert_eq!(outputs[2].next, v("1.2.1"));
		assert!(outputs[2].recheck);
		// A compatible move of an exposed dependency is no break.
		let mut patched = lib("core", "0.1.3");
		patched.changed = true;
		let mut exposing = dep(lib("exposing", "1.2.0"), "core", "0.1");
		exposing
			.exposes
			.push(("core".into(), VersionReq::parse("0.1").unwrap()));
		expect(&[patched, exposing], &[("core", "0.1.4"), ("exposing", "1.2.0")]);
	}

	/// A tiny deterministic generator, so a failing seed reproduces.
	struct Rng(u64);

	impl Rng {
		fn below(&mut self, n: u64) -> u64 {
			self.0 ^= self.0 << 13;
			self.0 ^= self.0 >> 7;
			self.0 ^= self.0 << 17;
			self.0 % n
		}
	}

	fn random(rng: &mut Rng) -> Vec<Input> {
		let count = 2 + rng.below(6) as usize;
		let lines = [(0, 0), (0, 3), (1, 2)];
		let group_line = lines[rng.below(3) as usize];
		let shared = Version::new(group_line.0, group_line.1, 3 + rng.below(3));
		let mut inputs: Vec<Input> = Vec::new();
		for i in 0..count {
			let grouped = rng.below(3) == 0;
			let inherits_version = rng.below(3) == 0;
			let (major, minor) = if grouped || inherits_version {
				group_line
			} else {
				lines[rng.below(3) as usize]
			};
			let published = Version::new(major, minor, rng.below(4));
			let mut input = lib(&format!("c{i}"), &published.to_string());
			match rng.below(6) {
				0 => input.current = Version::new(major, minor, published.patch + 1),
				1 => input.current = breaking_from(&published),
				2 => input.published = None,
				_ => {}
			}
			if grouped {
				input.group = Some("g".into());
				// Groups share the manifest's MAJOR.MINOR, as configuration validation enforces.
				input.current = Version::new(major, minor, input.current.patch.max(published.patch));
				// Some members still catch up from the previous line.
				if minor > 0 && input.published.is_some() && rng.below(4) == 0 {
					input.published = Some(Version::new(major, minor - 1, published.patch));
				}
			}
			if inherits_version {
				input.inherits_version = true;
				input.current = shared.clone();
			}
			input.artifact = rng.below(3) == 0;
			input.changed = rng.below(3) == 0;
			input.breaking = rng.below(8) == 0;
			for (j, dep) in inputs.iter().enumerate() {
				if rng.below(3) == 0 {
					let current = &dep.current;
					let req = match rng.below(3) {
						0 => format!("={current}"),
						1 => format!("~{current}"),
						_ => current.to_string(),
					};
					input.deps.push((format!("c{j}"), VersionReq::parse(&req).unwrap()));
					// Its published API may expose the dependency at the line it was published against.
					if let Some(published) = &dep.published
						&& rng.below(2) == 0
					{
						input
							.exposes
							.push((format!("c{j}"), VersionReq::parse(&published.to_string()).unwrap()));
					}
				}
			}
			if rng.below(8) == 0 {
				input.floors.push((Level::Breaking, "API break".into()));
			}
			if rng.below(4) == 0 {
				input.floors.push((Level::Additive, "API added".into()));
			}
			inputs.push(input);
		}
		inputs
	}

	#[test]
	fn invariants_hold_on_random_workspaces() {
		let mut rng = Rng(0x2545_f491_4f6c_dd1d);
		for _ in 0..2000 {
			let inputs = random(&mut rng);
			let outputs = solve(&inputs);
			let inherited: BTreeSet<_> = inputs
				.iter()
				.zip(&outputs)
				.filter(|(input, _)| input.inherits_version)
				.map(|(_, output)| &output.next)
				.collect();
			assert!(inherited.len() <= 1, "{inputs:#?}");
			let next: BTreeMap<&str, &Version> = inputs
				.iter()
				.zip(&outputs)
				.map(|(i, o)| (i.name.as_str(), &o.next))
				.collect();
			let moved = |i: &Input| i.published.as_ref() != Some(next[i.name.as_str()]);
			for (input, output) in inputs.iter().zip(&outputs) {
				assert!(output.next >= input.current, "{input:?} -> {output:?}");
				if let Some(published) = &input.published {
					assert!(output.next >= *published);
					let floored = input.floors.iter().any(|(l, _)| *l == Level::Breaking);
					let added = input.floors.iter().any(|(l, _)| *l == Level::Additive);
					let exposed = input.exposes.iter().any(|(dep, req)| !req.matches(next[dep.as_str()]));
					if input.breaking || floored || exposed {
						assert!(incompatible(published, &output.next), "{input:?} -> {output:?}");
						assert_eq!(output.level, Level::Breaking);
					} else if added && published.major > 0 {
						// From 1.0 an addition takes at least the next minor.
						assert!(
							output.next >= Version::new(published.major, published.minor + 1, 0),
							"{input:?} -> {output:?}"
						);
						assert!(output.level >= Level::Additive);
					} else if input.changed || added {
						assert!(output.next > *published);
						assert!(output.level >= Level::Fix);
					}
					// The level always covers the move it planned.
					assert!(
						output.level >= level_between(published, &output.next),
						"{input:?} -> {output:?}"
					);
				}
				for (dep, req) in &input.deps {
					if !req.matches(next[dep.as_str()]) {
						assert!(moved(input) && output.recheck, "{inputs:#?}");
					}
				}
				let deps_moved = input
					.deps
					.iter()
					.any(|(dep, _)| moved(inputs.iter().find(|i| &i.name == dep).unwrap()));
				if input.artifact && deps_moved {
					assert!(moved(input), "{inputs:#?}");
				}
			}
			// A group's members always share one line; in a 0.0.x group, one break moves every member.
			let members: Vec<_> = inputs.iter().zip(&outputs).filter(|(i, _)| i.group.is_some()).collect();
			let lines: BTreeSet<_> = members.iter().map(|(_, o)| line(&o.next)).collect();
			assert!(lines.len() <= 1, "{inputs:#?}");
			let breaks = members
				.iter()
				.any(|(i, o)| i.published.as_ref().is_some_and(|p| incompatible(p, &o.next)));
			if breaks && lines.contains(&(0, 0)) {
				for (input, output) in &members {
					if let Some(published) = &input.published {
						assert!(incompatible(published, &output.next), "{inputs:#?}");
					}
				}
			}
			// The plan is a fixed point: a hand bump to it changes nothing, and once released, nothing moves.
			let bumped: Vec<Input> = inputs
				.iter()
				.zip(&outputs)
				.map(|(i, o)| Input {
					current: o.next.clone(),
					..i.clone()
				})
				.collect();
			assert_eq!(
				outputs.iter().map(|o| &o.next).collect::<Vec<_>>(),
				solve(&bumped).iter().map(|o| &o.next).collect::<Vec<_>>()
			);
			let released = release(&inputs);
			for (input, output) in released.iter().zip(solve(&released)) {
				assert_eq!(input.published.as_ref(), Some(&output.next), "{inputs:#?}");
			}
		}
	}

	#[test]
	fn additions_take_a_minor_from_1_and_a_patch_on_0() {
		let added = |name: &str, version: &str| {
			let mut input = lib(name, version);
			input.changed = true;
			input.floors.push((Level::Additive, "API added".into()));
			input
		};
		let mut fixed = lib("fixed", "1.2.3");
		fixed.changed = true;
		let inputs = [
			added("stable", "1.2.3"),
			added("zero", "0.10.3"),
			added("tiny", "0.0.3"),
			fixed,
		];
		expect(
			&inputs,
			&[
				("stable", "1.3.0"),
				("zero", "0.10.4"),
				("tiny", "0.0.4"),
				("fixed", "1.2.4"),
			],
		);
		let levels: Vec<Level> = solve(&inputs).iter().map(|o| o.level).collect();
		// 0.x keeps its addition's level though it takes a patch; 0.0.x breaks, as every bump there does.
		assert_eq!(levels, [Level::Additive, Level::Additive, Level::Breaking, Level::Fix]);
		// A hand bump to the next minor counts as an addition, not a break.
		let mut hand = lib("hand", "1.3.0");
		hand.published = Some(v("1.2.3"));
		let outputs = solve(&[hand]);
		assert_eq!(
			(outputs[0].next.to_string(), outputs[0].level),
			("1.3.0".into(), Level::Additive)
		);
	}

	#[test]
	fn additive_member_moves_its_1x_group_compatibly() {
		let mut adder = grouped(lib("a", "1.2.3"), "g");
		adder.changed = true;
		adder.floors.push((Level::Additive, "API added".into()));
		let mut fixer = grouped(lib("c", "1.2.0"), "g");
		fixer.changed = true;
		let inputs = [adder, grouped(lib("b", "1.2.5"), "g"), fixer, lib("solo", "1.0.0")];
		expect(
			&inputs,
			&[("a", "1.3.0"), ("b", "1.3.0"), ("c", "1.3.0"), ("solo", "1.0.0")],
		);
		let outputs = solve(&inputs);
		assert_eq!(
			outputs.iter().map(|o| o.level).collect::<Vec<_>>(),
			[Level::Additive, Level::Additive, Level::Additive, Level::None]
		);
		assert!(outputs[1].reasons.contains(&"group g moves its minor".to_string()));
		// A member catching up from an older line in the same major joins compatibly too.
		let mut lagging = grouped(lib("b", "1.3.0"), "g");
		lagging.published = Some(v("1.1.4"));
		lagging.changed = true;
		let outputs = solve(&[grouped(lib("a", "1.3.0"), "g"), lagging]);
		assert_eq!(
			(outputs[1].next.to_string(), outputs[1].level),
			("1.3.0".into(), Level::Additive)
		);
		// On 0.x an addition is a patch, so its siblings stay.
		let mut zero = grouped(lib("z", "0.3.1"), "z");
		zero.floors.push((Level::Additive, "API added".into()));
		expect(
			&[zero, grouped(lib("y", "0.3.7"), "z")],
			&[("z", "0.3.2"), ("y", "0.3.7")],
		);
	}

	#[test]
	fn incompatibility_follows_cargo_caret() {
		assert!(incompatible(&v("0.0.1"), &v("0.0.2")));
		assert!(incompatible(&v("0.1.9"), &v("0.2.0")));
		assert!(!incompatible(&v("0.1.9"), &v("0.1.10")));
		assert!(!incompatible(&v("1.2.3"), &v("1.9.0")));
		assert!(incompatible(&v("1.2.3"), &v("2.0.0")));
	}
}
