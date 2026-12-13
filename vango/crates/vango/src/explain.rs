//! Local action history. Only the cache's existing key and observation cross the socket.
use std::{
	collections::{BTreeMap, BTreeSet},
	fs, io,
	path::{Path, PathBuf},
	sync::Mutex,
	time::{Duration, Instant},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use vango_cache::{
	Digest, InputSet, Source,
	telemetry::{Miss, Outcome},
};

use crate::{Session, exec, unit::Command};

#[derive(Default, Serialize, Deserialize)]
pub struct Invocation {
	pub program: PathBuf,
	pub args: Vec<String>,
	pub rustflags: Vec<String>,
	pub env: BTreeMap<String, String>,
	pub ambient: BTreeMap<String, String>,
	pub toolchain: String,
	pub sysroot: PathBuf,
	pub target: String,
	pub linker: Option<Digest>,
	pub driver: Vec<Digest>,
	pub dependencies: BTreeMap<String, Digest>,
	pub features: Vec<String>,
	pub cwd: PathBuf,
}

#[derive(Serialize, Deserialize)]
pub struct Action {
	id: usize,
	identity: String,
	name: String,
	kind: String,
	deps: Vec<usize>,
	pub invocation: Invocation,
	pub inputs: Option<InputSet>,
	pub seed: Option<bool>,
	outcome: String,
	pub changes: Vec<String>,
	roots: BTreeSet<String>,
	start_ns: u64,
	end_ns: u64,
	cpu_ns: u64,
	#[serde(skip)]
	pub closest: Option<InputSet>,
}

impl Action {
	pub fn new(session: &Session, id: usize, unit: usize, kind: &str) -> Self {
		let u = &session.graph.units[unit];
		let name = if kind == "compile" || kind == "script" {
			exec::describe(session, u)
		} else {
			format!(
				"{kind} {} ({})",
				u.target.name,
				session.workspace.package(&u.package).name
			)
		};
		Self {
			id,
			identity: format!(
				"{kind} {} {:?} {} {:?} {:?}",
				u.package, u.target.kind, u.target.name, u.mode, u.kind
			),
			name,
			kind: kind.into(),
			deps: u.deps.iter().map(|d| d.unit).collect(),
			invocation: Invocation {
				toolchain: session.toolchain.version.clone(),
				sysroot: session.toolchain.sysroot.clone(),
				target: session.toolchain.platform(u.kind).triple.clone(),
				rustflags: session.toolchain.platform(u.kind).rustflags.clone(),
				features: u.features.clone(),
				..Default::default()
			},
			inputs: None,
			seed: None,
			outcome: "failed".into(),
			changes: Vec::new(),
			roots: BTreeSet::new(),
			start_ns: nanos(session.trace.start.elapsed()),
			end_ns: 0,
			cpu_ns: 0,
			closest: None,
		}
	}

	pub fn link(session: &Session, index: usize, members: Vec<usize>) -> Self {
		let mut action = Self::new(session, session.graph.units.len() + index, members[0], "link");
		action.deps = members;
		action
	}

	pub fn test(session: &Session, root: usize, doc: bool) -> Self {
		let actions = session.trace.actions.lock().expect("trace");
		let mut action = Self::new(
			session,
			session.graph.units.len() + actions.len(),
			root,
			if doc { "doctest" } else { "test" },
		);
		if !doc {
			let link = actions.iter().find(|a| a.kind == "link" && a.deps.contains(&root));
			action.deps = vec![link.map_or(root, |a| a.id)];
		}
		action
	}

	pub fn command(
		&mut self,
		command: &crate::rustc::Invocation,
		ambient: Vec<(String, String)>,
		deps: &[crate::rustc::DepView],
		inputs: Option<&crate::cache::Inputs>,
	) -> Result<()> {
		let invocation = &mut self.invocation;
		invocation.program.clone_from(&command.program);
		invocation.args.clone_from(&command.args);
		invocation.cwd.clone_from(&command.cwd);
		for (key, value) in &command.env {
			let value = match inputs {
				Some(inputs) => inputs.env_value(key, value)?.into_owned(),
				None => value.clone(),
			};
			invocation.env.insert(key.clone(), value);
		}
		invocation.ambient = ambient.into_iter().collect();
		for dep in deps {
			let label = dep
				.extern_name
				.map_or_else(|| dep.unit.target.name.clone(), |name| format!("--extern {name}"));
			invocation.dependencies.insert(
				format!("{label} ({}, {:?})", dep.unit.package, dep.unit.mode),
				dep.built.digest,
			);
		}
		Ok(())
	}

	fn compare(&mut self, old: &Self, roots: &BTreeMap<usize, BTreeSet<String>>) {
		let before = &old.invocation;
		let now = &self.invocation;
		for (name, digest) in &now.dependencies {
			if before.dependencies.get(name) != Some(digest) {
				self.changes.push(match before.dependencies.get(name) {
					Some(previous) => format!("dependency {name} {previous} -> {digest}"),
					None => format!("added dependency {name} {digest}"),
				});
			}
		}
		for name in before
			.dependencies
			.keys()
			.filter(|k| !now.dependencies.contains_key(*k))
		{
			self.changes.push(format!("removed dependency {name}"));
		}
		if before.dependencies != now.dependencies {
			for id in &self.deps {
				if let Some(upstream) = roots.get(id) {
					self.roots.extend(upstream.iter().cloned());
				}
			}
		}
		for (name, a, b) in [
			("env", &before.env, &now.env),
			("ambient", &before.ambient, &now.ambient),
		] {
			for key in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
				if a.get(key) != b.get(key) {
					self.changes.push(format!("{name}:{key}"));
				}
			}
		}
		for (name, a, b) in [
			("rustflags", &before.rustflags, &now.rustflags),
			("flag", &before.args, &now.args),
			("feature", &before.features, &now.features),
		] {
			if name == "flag" && (before.rustflags != now.rustflags || before.features != now.features) {
				// The generated output names also change with flags and features.
				continue;
			}
			if a != b {
				let prefix = a.iter().zip(b).take_while(|(x, y)| x == y).count();
				let suffix = a[prefix..]
					.iter()
					.rev()
					.zip(b[prefix..].iter().rev())
					.take_while(|(x, y)| x == y)
					.count();
				self.changes.push(format!(
					"{name} {:?} -> {:?}",
					&a[prefix..a.len() - suffix],
					&b[prefix..b.len() - suffix]
				));
			}
		}
		for (name, changed) in [
			("program", before.program != now.program),
			("cwd", before.cwd != now.cwd),
			(
				"toolchain",
				before.toolchain != now.toolchain || before.sysroot != now.sysroot,
			),
			("target", before.target != now.target),
			("linker", before.linker != now.linker),
			("driver", before.driver != now.driver),
		] {
			if changed {
				self.changes.push(name.into());
			}
		}
	}

	pub fn add_cpu(&mut self, cpu: Duration) {
		self.cpu_ns += nanos(cpu);
	}

	pub fn cpu(&mut self, cpu: Duration) {
		self.cpu_ns = nanos(cpu);
	}

	pub fn finish(mut self, session: &Session, outcome: Outcome) {
		self.outcome = match outcome {
			Outcome::Hit(Some(Source::Local)) => "local_hit".into(),
			Outcome::Hit(Some(Source::Remote)) => "remote_hit".into(),
			Outcome::Hit(None) | Outcome::Compiled(None) => "incomplete".into(),
			Outcome::Compiled(Some(reason)) => {
				if reason == Miss::InputMismatch
					&& let (Some(old), Some(new)) = (&self.closest, &self.inputs)
				{
					for key in new.0.keys().filter(|k| !old.0.contains_key(*k)) {
						self.changes.push(format!("added {key}"));
					}
					for key in old.0.keys().filter(|k| !new.0.contains_key(*k)) {
						self.changes.push(format!("removed {key}"));
					}
				}
				serde_json::to_value(reason)
					.expect("miss")
					.as_str()
					.expect("miss name")
					.to_owned()
			}
			Outcome::Bypassed => "bypassed".into(),
			Outcome::Failed => "failed".into(),
		};
		self.end_ns = nanos(session.trace.start.elapsed());
		session.trace.actions.lock().expect("trace").push(self);
	}
}

fn nanos(duration: Duration) -> u64 {
	duration.as_nanos() as u64
}

pub struct Trace {
	start: Instant,
	actions: Mutex<Vec<Action>>,
}

impl Trace {
	pub fn new() -> Self {
		Self {
			start: Instant::now(),
			actions: Mutex::default(),
		}
	}

	pub fn reset(&self) {
		self.actions.lock().expect("trace").clear();
	}

	pub fn publish(&self, session: &Session, command: Command, failed: bool, inline: bool) -> Result<()> {
		let dir = directory(&session.config, &session.workspace.root);
		fs::create_dir_all(&dir)?;
		// Serialize rotation and the last pointer across profiles, including failed builds.
		let lock = fs::File::options()
			.create(true)
			.read(true)
			.append(true)
			.open(dir.join(".lock"))?;
		lock.lock()?;
		let command = format!("{command:?}").to_lowercase();
		let profile = session
			.graph
			.units
			.first()
			.map_or("dev", |u| &u.profile.name)
			.to_owned();
		let key = format!("{command}-{profile}");
		let current = dir.join(format!("{key}.json"));
		let previous = match fs::read(&current) {
			Ok(bytes) => {
				let report = serde_json::from_slice::<Report>(&bytes)?;
				write(&dir, &format!("{key}.previous.json"), &bytes)?;
				Some(report)
			}
			Err(e) if e.kind() == io::ErrorKind::NotFound => None,
			Err(e) => return Err(e.into()),
		};
		let actions = std::mem::take(&mut *self.actions.lock().expect("trace"));
		let mut report = Report {
			command,
			profile,
			incomplete: failed || actions.iter().any(|a| a.outcome == "incomplete"),
			actions,
			critical_path: vec![],
			wall_ns: 0,
			top_cpu: vec![],
		};
		report.analyze(previous.as_ref());
		write(&dir, &format!("{key}.json"), &serde_json::to_vec(&report)?)?;
		write(&dir, "last", key.as_bytes())?;
		if inline {
			eprint!("{}", report.human());
		}
		Ok(())
	}
}

fn write(dir: &Path, name: &str, bytes: &[u8]) -> Result<()> {
	use io::Write;
	let mut file = tempfile::NamedTempFile::new_in(dir)?;
	file.write_all(bytes)?;
	file.persist(dir.join(name))?;
	Ok(())
}

fn directory(config: &crate::Config, root: &Path) -> PathBuf {
	config
		.target_dir
		.clone()
		.unwrap_or_else(|| root.join("target"))
		.join("vango/.explain")
}

pub fn last(manifest: Option<PathBuf>, json: bool) -> Result<()> {
	let cwd = std::env::current_dir()?;
	let config = crate::Config::load(&cwd)?;
	let workspace = crate::Workspace::load(manifest.as_deref(), &cwd, &config.sources)?;
	let dir = directory(&config, &workspace.root);
	let key = fs::read_to_string(dir.join("last")).context("no local vango build trace")?;
	anyhow::ensure!(
		key.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_')),
		"invalid trace name"
	);
	let bytes = fs::read(dir.join(format!("{key}.json")))?;
	let report: Report = serde_json::from_slice(&bytes)?;
	if json {
		println!("{}", std::str::from_utf8(&bytes)?);
	} else {
		print!("{}", report.human());
	}
	Ok(())
}

#[derive(Serialize, Deserialize)]
struct Report {
	command: String,
	profile: String,
	incomplete: bool,
	actions: Vec<Action>,
	critical_path: Vec<usize>,
	wall_ns: u64,
	top_cpu: Vec<usize>,
}

impl Report {
	fn analyze(&mut self, previous: Option<&Self>) {
		let prior: BTreeMap<_, _> = previous
			.into_iter()
			.flat_map(|r| &r.actions)
			.map(|a| (&a.identity, a))
			.collect();
		// Completion order is topological, even when several workers finish in parallel.
		let mut paths: BTreeMap<usize, (u64, Option<usize>)> = BTreeMap::new();
		let mut roots: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
		let mut tail = None;
		for action in &mut self.actions {
			let (cost, parent) = action
				.deps
				.iter()
				.filter_map(|id| {
					let &(cost, _) = paths.get(id)?;
					Some((cost, Some(*id)))
				})
				.max()
				.unwrap_or_default();
			let cost = cost + (action.end_ns - action.start_ns);
			paths.insert(action.id, (cost, parent));
			if tail.is_none() || cost > self.wall_ns {
				self.wall_ns = cost;
				tail = Some(action.id);
			}
			if action.cpu_ns > 0 {
				self.top_cpu.push(action.id);
			}
			if action.outcome == "no_observation"
				&& let Some(old) = prior.get(&action.identity)
			{
				action.compare(old, &roots);
			}
			if action.roots.is_empty() {
				action
					.roots
					.extend(action.changes.iter().map(|c| format!("{}: {c}", action.name)));
			}
			roots.insert(action.id, action.roots.clone());
		}
		while let Some(id) = tail {
			self.critical_path.push(id);
			tail = paths[&id].1;
		}
		self.critical_path.reverse();
		let cpu: BTreeMap<_, _> = self.actions.iter().map(|a| (a.id, a.cpu_ns)).collect();
		self.top_cpu.sort_by_key(|id| std::cmp::Reverse(cpu[id]));
	}

	fn human(&self) -> String {
		use std::fmt::Write;
		let mut out = format!(
			"vango {} ({}){}\n",
			self.command,
			self.profile,
			if self.incomplete { " incomplete" } else { "" }
		);
		let actions: BTreeMap<_, _> = self.actions.iter().map(|a| (a.id, a)).collect();
		for a in &self.actions {
			let _ = write!(out, "{} {}", a.outcome, a.name);
			if let Some(seed) = a.seed {
				let _ = write!(out, " seed={}", if seed { "reused" } else { "absent" });
			}
			for change in &a.changes {
				let _ = write!(out, " | {change}");
			}
			for root in &a.roots {
				if !root.starts_with(&a.name) {
					let _ = write!(out, " | via {root}");
				}
			}
			out.push('\n');
		}
		let _ = write!(out, "critical path {:.2} ms", self.wall_ns as f64 / 1e6);
		for id in &self.critical_path {
			if let Some(a) = actions.get(id) {
				let _ = write!(out, " -> {} ({:.2} ms)", a.name, (a.end_ns - a.start_ns) as f64 / 1e6);
			}
		}
		out.push_str("\ntop CPU\n");
		for id in self.top_cpu.iter().take(5) {
			if let Some(a) = actions.get(id) {
				let _ = writeln!(out, "{:.2} ms {}", a.cpu_ns as f64 / 1e6, a.name);
			}
		}
		out
	}
}
