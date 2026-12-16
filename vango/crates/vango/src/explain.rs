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
	pub dependencies: BTreeMap<String, Dependency>,
	pub features: Vec<String>,
	pub cwd: PathBuf,
}

#[derive(Serialize, Deserialize)]
pub struct Dependency {
	pub unit: usize,
	pub digest: Digest,
}

#[derive(Serialize, Deserialize)]
pub struct Action {
	id: usize,
	identity: String,
	name: String,
	kind: String,
	pub deps: Vec<usize>,
	metadata_deps: BTreeSet<usize>,
	metadata_ns: Option<u64>,
	pub invocation: Invocation,
	pub inputs: Option<InputSet>,
	pub seed: Option<bool>,
	pub spliced: bool,
	wait_ns: u64,
	diagnostics: Vec<String>,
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
			identity: format!("{kind} {}", session.trace.units[unit]),
			name,
			kind: kind.into(),
			metadata_deps: BTreeSet::new(),
			metadata_ns: None,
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
			spliced: false,
			wait_ns: 0,
			diagnostics: Vec::new(),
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
			// Compile and link IDs each occupy at most one range of unit IDs.
			// Concurrent tests cannot allocate by counting completed actions.
			2 * session.graph.units.len() + root,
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
		trace: &Trace,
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
		for (&unit, dep) in self.deps.iter().zip(deps) {
			if dep.built.origin == exec::Origin::Metadata {
				self.metadata_deps.insert(unit);
			}
			let label = &trace.units[unit];
			let name = dep
				.extern_name
				.map_or_else(|| label.clone(), |name| format!("--extern {name} ({label})"));
			invocation.dependencies.insert(
				name,
				Dependency {
					unit,
					digest: dep.built.digest,
				},
			);
		}
		Ok(())
	}

	fn compare(&mut self, old: &Self, roots: &BTreeMap<usize, BTreeSet<String>>) {
		let before = &old.invocation;
		let now = &self.invocation;
		for (name, dep) in &now.dependencies {
			let digest = dep.digest;
			let change = match before.dependencies.get(name) {
				Some(previous) if previous.digest == digest => continue,
				Some(previous) => format!("dependency {name} {} -> {digest}", previous.digest),
				None => format!("added dependency {name} {digest}"),
			};
			self.changes.push(change);
			if let Some(upstream) = roots.get(&dep.unit) {
				self.roots.extend(upstream.iter().cloned());
			}
		}
		for name in before
			.dependencies
			.keys()
			.filter(|k| !now.dependencies.contains_key(*k))
		{
			self.changes.push(format!("removed dependency {name}"));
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

	pub fn diagnostic(&mut self, message: String) {
		warn(&message);
		self.diagnostics.push(message);
	}

	pub fn record_seed(&mut self, incremental: Option<&(Digest, PathBuf)>) {
		let Some((_, dir)) = incremental else { return };
		match vango_cache::Seed::new(dir.clone()).available() {
			Ok(seed) => self.seed = Some(seed),
			Err(error) => self.diagnostic(format!("cannot inspect incremental seed for {}: {error:#}", self.name)),
		}
	}

	pub fn acquire(
		&mut self,
		acquire: impl FnOnce(usize) -> std::io::Result<jobserver::Acquired>,
	) -> Result<jobserver::Acquired> {
		let start = Instant::now();
		let result = acquire(self.id);
		self.wait_ns += nanos(start.elapsed());
		result.context("acquiring a jobserver token")
	}

	pub fn release_metadata(&mut self, trace: &Trace) {
		self.metadata_ns = Some(nanos(trace.start.elapsed()));
	}

	fn work_ns(&self, end: u64) -> u64 {
		end - self.start_ns - self.wait_ns
	}

	pub fn add_cpu(&mut self, cpu: Duration) {
		self.cpu_ns += nanos(cpu);
	}

	pub fn cpu(&mut self, cpu: Duration) {
		self.cpu_ns = nanos(cpu);
	}

	pub fn finish(self, session: &Session, outcome: Outcome) {
		self.finish_at(session, Instant::now(), outcome);
	}

	/// Ordered reporting can lag behind the last worker completing the action.
	pub fn finish_at(mut self, session: &Session, finished: Instant, outcome: Outcome) {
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
		self.end_ns = nanos(finished.duration_since(session.trace.start));
		session.trace.actions.lock().expect("trace").push(self);
	}
}

fn warn(message: &str) {
	use io::Write;
	let _ = writeln!(io::stderr(), "warning: vango explain: {message}");
}

fn nanos(duration: Duration) -> u64 {
	duration.as_nanos() as u64
}

pub struct Trace {
	pub units: Vec<String>,
	start: Instant,
	actions: Mutex<Vec<Action>>,
}

impl Trace {
	pub fn new(graph: &crate::unit::Graph) -> Self {
		// Split same-target variants by the resolved graph, independent of scheduling and
		// unit numbering. Keep unique targets comparable across feature/profile changes.
		let mut units = Vec::new();
		let mut variants = Vec::<Digest>::new();
		let mut counts = BTreeMap::new();
		for u in &graph.units {
			let label = format!(
				"{} {:?} {} {:?} {:?}",
				u.package, u.target.kind, u.target.name, u.mode, u.kind
			);
			let mut deps: Vec<_> = u
				.deps
				.iter()
				.map(|d| (&d.extern_name, variants[d.unit].as_bytes()))
				.collect();
			deps.sort();
			let variant =
				crate::cache::digest_of(format!("{label} {:?} {:?} {deps:?}", u.features, u.profile).as_bytes());
			variants.push(variant);
			*counts.entry(label.clone()).or_insert(0) += 1;
			units.push(label);
		}
		for (label, variant) in units.iter_mut().zip(variants) {
			if counts[&*label] > 1 {
				*label = format!("{label} [{variant}]");
			}
		}
		Self {
			units,
			start: Instant::now(),
			actions: Mutex::default(),
		}
	}

	/// Read the completed build actions before the harness appends its own.
	pub fn build_inputs(&self) -> BTreeMap<usize, InputSet> {
		self.actions
			.lock()
			.expect("trace")
			.iter()
			.filter_map(|a| Some((a.id, a.inputs.clone()?)))
			.collect()
	}

	pub fn reset(&self) {
		self.actions.lock().expect("trace").clear();
	}

	pub fn publish(&self, session: &Session, command: Command, failed: bool, inline: bool) {
		if let Err(error) = self.save(session, command, failed, inline) {
			warn(&format!("cannot publish local trace: {error:#}"));
		}
	}

	fn save(&self, session: &Session, command: Command, failed: bool, inline: bool) -> Result<()> {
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
			Ok(bytes) => match serde_json::from_slice::<Report>(&bytes) {
				Ok(report) => {
					write(&dir, &format!("{key}.previous.json"), &bytes)?;
					Some(report)
				}
				Err(error) => {
					warn(&format!("cannot read previous trace {}: {error}", current.display()));
					None
				}
			},
			Err(e) if e.kind() == io::ErrorKind::NotFound => None,
			Err(e) => return Err(e.into()),
		};
		let actions = std::mem::take(&mut *self.actions.lock().expect("trace"));
		let mut report = Report {
			command,
			profile,
			incomplete: failed
				|| actions
					.iter()
					.any(|a| a.outcome == "incomplete" || !a.diagnostics.is_empty()),
			actions,
			critical_path: vec![],
			wall_ns: 0,
			top_cpu: vec![],
		};
		report.analyze(previous.as_ref());
		write(&dir, &format!("{key}.json"), &serde_json::to_vec(&report)?)?;
		write(&dir, "last", key.as_bytes())?;
		if inline {
			use io::Write;
			io::stderr().write_all(report.human().as_bytes())?;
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

pub fn last(manifest: Option<PathBuf>, target_dir: Option<PathBuf>, json: bool) -> Result<()> {
	let cwd = std::env::current_dir()?;
	let mut config = crate::Config::load(&cwd)?;
	if let Some(dir) = target_dir {
		config.target_dir = Some(cwd.join(dir));
	}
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
		// A metadata reader can finish before its producer. Graph IDs are topological,
		// followed by the shared links and test runs.
		self.actions.sort_by_key(|a| a.id);
		let mut metadata = BTreeMap::new();
		let mut paths: BTreeMap<usize, (u64, Option<usize>)> = BTreeMap::new();
		let mut roots: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
		let mut tail = None;
		for action in &mut self.actions {
			let (cost, parent) = action
				.deps
				.iter()
				.filter_map(|id| {
					let cost = if action.metadata_deps.contains(id) {
						*metadata.get(id)?
					} else {
						paths.get(id)?.0
					};
					Some((cost, Some(*id)))
				})
				.max()
				.unwrap_or_default();
			if let Some(release) = action.metadata_ns {
				metadata.insert(action.id, cost + action.work_ns(release));
			}
			let cost = cost + action.work_ns(action.end_ns);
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
		let mut unchanged = BTreeMap::new();
		for a in &self.actions {
			if matches!(a.outcome.as_str(), "bypassed" | "local_hit" | "remote_hit")
				&& !matches!(a.kind.as_str(), "test" | "doctest")
				&& a.changes.is_empty()
				&& a.roots.is_empty()
				&& a.diagnostics.is_empty()
			{
				*unchanged.entry(&a.outcome).or_insert(0) += 1;
				continue;
			}
			let outcome = if a.spliced { "spliced" } else { &a.outcome };
			let _ = write!(out, "{outcome} {}", a.name);
			for message in &a.diagnostics {
				let _ = write!(out, " | {message}");
			}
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
		for (outcome, count) in unchanged {
			let _ = writeln!(out, "{count} unchanged ({outcome})");
		}
		let _ = write!(out, "critical path {:.2} ms", self.wall_ns as f64 / 1e6);
		for (index, id) in self.critical_path.iter().enumerate() {
			if let Some(a) = actions.get(id) {
				let end = self
					.critical_path
					.get(index + 1)
					.and_then(|next| actions.get(next))
					.filter(|next| next.metadata_deps.contains(id))
					.and(a.metadata_ns)
					.unwrap_or(a.end_ns);
				let _ = write!(out, " -> {} ({:.2} ms)", a.name, a.work_ns(end) as f64 / 1e6);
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
