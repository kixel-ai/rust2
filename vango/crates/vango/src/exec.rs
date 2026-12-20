//! Schedule the graph's actions under a jobserver, serving each from the cache or running it and
//! committing the result.

use std::{
	env, fs,
	io::BufWriter,
	path::{Path, PathBuf},
	sync::{
		Arc, Mutex,
		atomic::{AtomicBool, Ordering},
		mpsc,
	},
	time::SystemTime,
};

use crate::package::{CrateType, TargetKind};
use anyhow::{Context, Result, bail};
use serde::Serialize;
use vango_cache::telemetry::{Lookup, Miss, Outcome, Summary};
use vango_cache::{
	Artifact, DiagnosticOutcome, DiagnosticPolicy, Digest, Hasher, InputSet, Mounts, Observation, Output, Payload, Seed,
};

use crate::{
	Session,
	cache::{self, Cache, Inputs, field},
	dedup::{self, Overlay},
	explain::Action,
	layout::{Layouts, OutDir, crate_name},
	link::{self, Launch},
	process,
	profile::{Debug, Lto, Panic, Strip, StripLevel},
	rustc::{self, DepView, links, utf8},
	script::Directives,
	splice::{self, Splicer},
	unit::{CompileKind, Mode, Unit},
};

/// The outputs available to a dependent at its scheduling boundary.
#[derive(Debug)]
pub struct Built {
	/// The files this dependent can use.
	pub files: Vec<PathBuf>,
	/// The content digest of those outputs.
	pub digest: Digest,
	/// A build-script run's directives and `OUT_DIR`.
	pub script: Option<ScriptRun>,
	/// `-L` directories from build scripts this unit links against.
	pub native_dirs: Vec<String>,
	/// The [`OutDir::Unhashed`] directories of this unit and everything it depends on, transitively.
	pub dylib_dirs: Vec<PathBuf>,
	/// Whether the unit's compiler output included a warning.
	pub warned: bool,
	pub origin: Origin,
}

/// Where a unit's outputs came from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Origin {
	/// Only the metadata is needed by this dependent.
	Metadata,
	/// Already in place from an earlier build with the same key and inputs.
	Fresh,
	Cache(Option<vango_cache::Source>),
	/// Ran locally, spending this much CPU time.
	Ran(std::time::Duration, Miss),
	/// Doctests, which build when the tests run.
	Deferred,
	/// Compiled on its own to splice into what links it, spending this much CPU time, while its
	/// dependents see it as it last built.
	Spliced(std::time::Duration),
	/// An earlier splice still supplies this edit without running rustc.
	Kept,
}

impl Origin {
	/// The word `-v` prints before an action.
	pub fn label(self) -> &'static str {
		match self {
			Origin::Metadata => "Metadata",
			Origin::Fresh => "Fresh",
			Origin::Cache(_) => "Cached",
			Origin::Ran(..) => "Ran",
			Origin::Deferred => "Deferred",
			Origin::Spliced(_) | Origin::Kept => "Spliced",
		}
	}
}

#[derive(Debug)]
pub struct ScriptRun {
	/// Output tree alone, excluding build-script stdout with checkout-specific search paths.
	pub files_digest: Digest,
	pub directives: Directives,
	pub out_dir: PathBuf,
}

/// The finished graph.
pub struct Outputs {
	pub toolchain: Digest,
	/// Workspace-relative unit identities used for rustc metadata.
	pub metas: Vec<String>,
	pub cache: Cache,
	_lock: fs::File,
	pub layouts: Layouts,
	pub mounts: Option<Mounts>,
	pub built: Vec<Arc<Built>>,
	/// How to launch each test root, in root order.
	pub tests: Vec<Launch>,
}

pub(crate) struct Ctx<'a> {
	pub session: &'a Session,
	pub cache: &'a Cache,
	summary: Option<&'a Mutex<Summary>>,
	pub layouts: Layouts,
	pub mounts: Option<Mounts>,
	pub metas: Vec<String>,
	pub jobserver: jobserver::Client,
	requests: mpsc::Sender<Request>,
	pub toolchain: Digest,
	/// Set once a unit fails, so units still waiting for a job token give up instead of running.
	failed: AtomicBool,
	pub splicer: Splicer,
	pub messages: crate::message::Messages,
}

/// A unit that gave up its local run because another unit failed first.
#[derive(Debug)]
struct Cancelled;

impl std::fmt::Display for Cancelled {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		f.write_str("cancelled after another unit failed")
	}
}

impl std::error::Error for Cancelled {}

/// Whether a canonical cwd preserves the paths requested by this unit.
pub fn mountable(session: &Session, unit: &Unit) -> bool {
	let flags = &session.toolchain.platform(unit.kind).rustflags;
	let rustdoc = (unit.mode == Mode::Doctest).then(|| env::var("RUSTDOCFLAGS").unwrap_or_default());
	// User remaps and rustc's relative rpaths need the original directory layout.
	session.command != crate::unit::Command::Bench
 // Cargo clients execute published tests without Vango's mount namespace.
 && !(unit.mode == Mode::Test && session.messages_enabled())
		&& (unit.profile.incremental || matches!(unit.mode, Mode::Test | Mode::Doctest))
		&& session.workspace.is_local(&unit.package)
		&& !unit.profile.rpath
		&& !flags
			.iter()
			.map(String::as_str)
			.chain(rustdoc.as_deref().into_iter().flat_map(str::split_whitespace))
			.any(|flag| {
				let option = flag
					.strip_prefix("-C")
					.or_else(|| flag.strip_prefix("--codegen="))
					.unwrap_or(flag);
				flag.starts_with("--remap-path-") || option.split('=').next() == Some("rpath")
			})
}

impl Ctx<'_> {
	pub fn mounts_for(&self, unit: &Unit) -> Option<&Mounts> {
		self.mounts.as_ref().filter(|_| mountable(self.session, unit))
	}

	/// A job token for a local run, or `Cancelled` once the build has failed.
	pub fn token(&self, action: &mut Action) -> Result<jobserver::Acquired> {
		if self.failed.load(Ordering::Acquire) {
			return Err(Cancelled.into());
		}
		let token = action.acquire(|index| {
			let (send, receive) = mpsc::channel();
			self.requests.send((index, send)).expect("token dispatcher alive");
			receive.recv().expect("token dispatcher alive")
		})?;
		if self.failed.load(Ordering::Acquire) {
			return Err(Cancelled.into());
		}
		Ok(token)
	}

	pub fn record(&self, mut action: Action, result: Result<Origin, &anyhow::Error>) {
		if let Ok(Origin::Ran(cpu, _) | Origin::Spliced(cpu)) = result {
			action.cpu(cpu);
		}
		let outcome = match result {
			Ok(Origin::Fresh | Origin::Kept) => Outcome::Bypassed,
			Ok(Origin::Metadata | Origin::Deferred) => return,
			Ok(Origin::Cache(source)) => Outcome::Hit(source),
			Ok(Origin::Ran(_, reason)) => Outcome::Compiled(Some(reason)),
			// A splice compiles on purpose without consulting the cache.
			Ok(Origin::Spliced(_)) => Outcome::Compiled(Some(Miss::Disabled)),
			Err(e) if e.root_cause().is::<Cancelled>() => return,
			Err(_) => Outcome::Failed,
		};
		action.finish(self.session, outcome);
		if let Some(summary) = self.summary {
			summary.lock().expect("summary lock poisoned").record(outcome);
		}
	}
}

/// Build every unit, in dependency order and up to `session.jobs` at once.
pub fn run(session: &Session, common: &crate::Common) -> Result<Outputs> {
	let summary = Summary::enabled().then(|| Mutex::new(Summary::default()));
	let result = Cache::connect(common.no_cache, common.socket.as_deref()).and_then(|cache| {
		let jobserver = jobserver::Client::new(session.jobs).context("creating the jobserver")?;
		let (requests, pending) = mpsc::channel();
		std::thread::scope(|scope| {
			scope.spawn(|| dispatch(pending, &depths(&session.graph.units), || jobserver.acquire()));
			schedule_graph(session, cache, summary.as_ref(), jobserver.clone(), requests)
		})
	});
	if let Some(summary) = summary {
		let mut summary = summary.into_inner().expect("summary lock poisoned");
		summary.incomplete |= result.is_err();
		summary.publish();
	}
	if session.messages_enabled() {
		println!(
			"{}",
			serde_json::json!({"reason":"build-finished","success":result.is_ok()})
		);
	}
	result
}

type Request<T = std::io::Result<jobserver::Acquired>> = (usize, mpsc::Sender<T>);

/// Number of downstream steps on each unit's longest path to a root.
fn depths(units: &[Unit]) -> Vec<usize> {
	// Dependencies precede their users, as in metas().
	let mut depth = vec![0; units.len()];
	for (index, unit) in units.iter().enumerate().rev() {
		for dep in &unit.deps {
			depth[dep.unit] = depth[dep.unit].max(depth[index] + 1);
		}
	}
	depth
}

/// Wait for a real jobserver token before choosing a compile. New misses can then
/// overtake queued leaves while rustc and native children still share the pipe.
fn dispatch<T>(requests: mpsc::Receiver<Request<T>>, depth: &[usize], mut acquire: impl FnMut() -> T) {
	use std::{cmp::Reverse, collections::BTreeMap};

	// A unit runs once per schedule and waits for at most one token at a time.
	let key = |index: usize| (depth[index], Reverse(index));
	let mut pending = BTreeMap::new();
	while let Ok((index, send)) = requests.recv() {
		pending.insert(key(index), send);
		while !pending.is_empty() {
			let token = acquire();
			for (index, send) in requests.try_iter() {
				pending.insert(key(index), send);
			}
			let (_, send) = pending.pop_last().expect("at least one request");
			let _ = send.send(token);
		}
	}
}

#[cfg(test)]
mod test;

fn schedule_graph(
	session: &Session,
	cache: Cache,
	summary: Option<&Mutex<Summary>>,
	jobserver: jobserver::Client,
	requests: mpsc::Sender<Request>,
) -> Result<Outputs> {
	let target_dir = session
		.config
		.target_dir
		.clone()
		.unwrap_or_else(|| session.workspace.root.join("target"));
	let triple = session.toolchain.target.as_ref().map(|t| t.triple.as_str());
	let mut layouts = Layouts::new(&target_dir, &session.profile_dir, triple);
	// Every command writes the host's directory, so its lock covers a target's too.
	let host = &layouts.host;
	fs::create_dir_all(&host.dest)?;
	let lock = fs::File::options()
		.create(true)
		.read(true)
		.append(true)
		.open(host.dest.join(".lock"))?;
	match lock.try_lock() {
		Ok(()) => {}
		Err(fs::TryLockError::WouldBlock) => {
			eprintln!("Blocking waiting for file lock on {}", host.dest.display());
			lock.lock().context("locking the vango output directory")?;
		}
		Err(fs::TryLockError::Error(error)) => return Err(error).context("locking the vango output directory"),
	}
	for layout in layouts.all() {
		for dir in [
			&layout.deps,
			&layout.build,
			&layout.incremental,
			&layout.tmp,
			&layout.stamps,
		] {
			fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
		}
	}
	link::install(session, &layouts)?;

	let mut toolchain = Hasher::new();
	field(&mut toolchain, session.toolchain.version.as_bytes());
	let tools = &session.toolchain;
	let compiler = vango_cache::which_in(tools.rustc.as_os_str(), &[])?;
	let compiler = session.workspace.root.join(compiler);
	let mut chain = vec![compiler];
	let direct = tools.sysroot.join("bin").join(tools.host.exe("rustc"));
	if direct.is_file() && direct != chain[0] {
		chain.push(direct);
	}
	for platform in std::iter::once(&tools.host).chain(&tools.target) {
		vango_exec::identity(
			&mut toolchain,
			cache::state()?,
			&chain,
			&tools.sysroot,
			&tools.sysroot,
			&platform.triple,
			vango_exec::Tool::Rustc,
		)?;
	}
	toolchain.update(&[u8::from(process::traced())]);
	let mounts = if session.graph.units.iter().any(|u| mountable(session, u)) {
		Mounts::build(&session.workspace.root, &host.root).ok()
	} else {
		None
	};
	let toolchain = toolchain.finalize();
	if session.command != crate::unit::Command::Bench {
		crate::harness::bridge::install(session, &mut layouts, toolchain.as_bytes())?;
	}
	let mut context = Ctx {
		mounts,
		summary,
		session,
		cache: &cache,
		metas: metas(session)?,
		layouts,
		jobserver,
		requests,
		toolchain,
		failed: AtomicBool::new(false),
		splicer: Splicer::new(session)?,
		messages: crate::message::Messages::default(),
	};
	// A splice that fails leaves its edited units stale, so building again without splicing
	// rebuilds them and everything that depends on them.
	let scheduled = (|| -> Result<_> {
		let mut reuse = !session.keep_going && matches!(session.build, crate::Build::Ordinary);
		if !reuse {
			context.splicer.disable();
		}
		loop {
			splice::restore(&mut context, reuse)?;
			reuse = false;
			let built = schedule(&context)?;
			if session.mir.is_some() {
				break Ok((built, Vec::new(), Vec::new()));
			}
			let (mut tests, links) = link::tests(&context, &built)?;
			// A queued upload may still open a baseline by name. Finish before any replacement or retry.
			cache.drain()?;
			match splice::apply(&context, &built, &mut tests) {
				Ok(splice::Applied::Done) => break Ok((built, tests, links)),
				Ok(splice::Applied::Retry) => (),
				Err(error) => {
					eprintln!("vango: rebuilding in full: {error:#}");
					context.splicer.disable();
				}
			}
			// The rerun accounts for every action again.
			context.messages = crate::message::Messages::default();
			session.trace.reset();
			if let Some(summary) = context.summary {
				*summary.lock().expect("summary lock poisoned") = Summary::default();
			}
		}
	})()
	.and_then(|(built, tests, links)| {
		let mut published = uplift(&context, |root| Some(&built[root]))?;
		if session.messages_enabled() {
			for test in &tests {
				published.insert(test.unit, vec![test.publish()?]);
			}
		}
		context.emit(|i| Some(&built[i]), &published);
		Ok((built, tests, links))
	});
	if scheduled.is_err() {
		context.emit(|_| None, &Default::default());
	}
	let uploads = cache.drain();
	let (built, tests, links) = scheduled?;
	uploads?;
	if !tests.is_empty() {
		fs::write(
			context.layouts.get(CompileKind::Target).dest.join("vango-tests.json"),
			serde_json::to_vec_pretty(&tests)?,
		)?;
	}
	let origins: Vec<Origin> = built.iter().map(|b| b.origin).chain(links).collect();
	let fresh = origins.iter().filter(|o| **o == Origin::Fresh).count();
	let cached = origins.iter().filter(|o| matches!(o, Origin::Cache(_))).count();
	let (ran, spliced, cpu) = origins
		.iter()
		.fold((0, 0, std::time::Duration::ZERO), |(n, s, cpu), o| match o {
			Origin::Ran(time, _) => (n + 1, s, cpu + *time),
			Origin::Spliced(time) => (n, s + 1, cpu + *time),
			Origin::Kept => (n, s + 1, cpu),
			_ => (n, s, cpu),
		});
	let spliced_note = if spliced > 0 {
		format!(", {spliced} spliced")
	} else {
		String::new()
	};
	eprintln!(
		"vango: {} actions, {fresh} fresh, {cached} from cache, {ran} ran{spliced_note} using {:.1} CPU-s",
		fresh + cached + ran + spliced,
		cpu.as_secs_f64()
	);
	if session.config.deny_warnings {
		// Run and bench retain Cargo's configured warning policy for editable path dependencies.
		let configured = matches!(session.command, crate::unit::Command::Run | crate::unit::Command::Bench);
		if built
			.iter()
			.zip(&session.graph.units)
			.any(|(result, unit)| result.warned && (configured || session.workspace.is_member(&unit.package)))
		{
			if configured {
				bail!("warnings are denied by `build.warnings = \"deny\"`");
			}
			bail!("workspace warnings are denied, pass --allow-warnings to report them without failing");
		}
	}
	Ok(Outputs {
		toolchain,
		metas: context.metas,
		_lock: lock,
		layouts: context.layouts,
		mounts: context.mounts,
		built,
		tests,
		cache,
	})
}

/// Only a non-linking compile can consume an rmeta in place of an rlib.
fn pipelines(unit: &Unit, dep: &Unit) -> bool {
	matches!(unit.mode, Mode::Build | Mode::Check) && !links(unit) && dep.mode == Mode::Build && rustc::emits_rlib(dep)
}

type Sender = mpsc::Sender<(usize, Result<Built>)>;

/// Cache lookups need no job token. Only a miss waits for a token to run locally.
fn schedule(context: &Ctx) -> Result<Vec<Arc<Built>>> {
	let units = &context.session.graph.units;
	let mut waiting = vec![0usize; units.len()];
	let mut dependents = vec![Vec::new(); units.len()];
	let mut readers = vec![Vec::new(); units.len()];
	let mut link_deps = vec![None; units.len()];
	for (index, unit) in units.iter().enumerate() {
		if links(unit) {
			// An intermediate rlib can finish before one of its own dependencies. The linker
			// reads those transitive rlibs too, even though they aren't passed to --extern.
			let closure = link::closure(units, index);
			for &dep in &closure {
				dependents[dep].push(index);
				waiting[index] += 1;
			}
			link_deps[index] = Some(closure);
		} else {
			for dep in &unit.deps {
				if pipelines(unit, &units[dep.unit]) {
					readers[dep.unit].push(index);
				} else {
					dependents[dep.unit].push(index);
				}
				waiting[index] += 1;
			}
		}
	}
	let mut metadata: Vec<Option<Arc<Built>>> = vec![None; units.len()];
	let mut ready: Vec<usize> = (0..units.len()).filter(|i| waiting[*i] == 0).collect();
	let mut built: Vec<Option<Arc<Built>>> = vec![None; units.len()];
	let mut failure = None;

	std::thread::scope(|scope| {
		let (sender, receiver) = mpsc::channel();
		let mut running = 0;
		loop {
			if failure.is_none() || context.session.keep_going {
				for index in ready.drain(..) {
					let deps: Vec<_> = units[index]
						.deps
						.iter()
						.map(|d| {
							let outputs = if pipelines(&units[index], &units[d.unit]) {
								&metadata
							} else {
								&built
							};
							outputs[d.unit].clone().expect("dependency ready")
						})
						.collect();
					let sender = sender.clone();
					let publish = !readers[index].is_empty();
					let closure = link_deps[index].take();
					// A link may prelink any crate it reaches, so it sees every unit it depends on.
					let mut reached = vec![None; units.len()];
					for &dep in closure.iter().flatten() {
						reached[dep] = built[dep].clone();
					}
					running += 1;
					scope.spawn(move || {
						let kind = if units[index].mode == Mode::RunCustomBuild {
							"script"
						} else {
							"compile"
						};
						let mut action = Action::new(context.session, index, index, kind);
						let result = execute(context, index, &deps, &reached, &mut action, publish.then_some(&sender))
							.with_context(|| describe(context.session, &units[index]));
						if let Some(closure) = closure {
							action.deps = closure;
						}
						context.record(action, result.as_ref().map(|b| b.origin));
						if context.session.verbose
							&& let Ok(built) = &result
						{
							eprintln!(
								"{:>9} {}",
								built.origin.label(),
								describe(context.session, &units[index])
							);
						}
						let _ = sender.send((index, result));
					});
				}
			}
			if running == 0 {
				break;
			}
			let (index, result) = receiver.recv().expect("a sender is alive");
			let released = match result {
				Ok(output) if output.origin == Origin::Metadata => {
					metadata[index] = Some(Arc::new(output));
					&readers[index]
				}
				Ok(done) => {
					running -= 1;
					built[index] = Some(Arc::new(done));
					&dependents[index]
				}
				Err(error) => {
					running -= 1;
					if !error.root_cause().is::<Cancelled>() {
						if !context.session.keep_going {
							context.failed.store(true, Ordering::Release);
						} else if failure.is_some() {
							eprintln!("error: {error:#}");
						}
						failure.get_or_insert(error);
					}
					continue;
				}
			};
			for &dependent in released {
				waiting[dependent] -= 1;
				if waiting[dependent] == 0 {
					ready.push(dependent);
				}
			}
		}
	});

	if let Some(failure) = failure {
		let mut published = Default::default();
		if context.session.keep_going {
			// A pipelined library can finish before a dependency fails during codegen.
			match uplift(context, |root| {
				let output = built[root].as_deref()?;
				link::closure(units, root)
					.iter()
					.all(|&dep| built[dep].is_some())
					.then_some(output)
			}) {
				Ok(files) => published = files,
				Err(error) => eprintln!("error: {error:#}"),
			}
		}
		context.emit(|i| built[i].as_deref(), &published);
		return Err(failure);
	}
	built
		.into_iter()
		.map(|b| b.context("a unit never became ready"))
		.collect()
}

pub(crate) fn describe(session: &Session, unit: &Unit) -> String {
	let package = session.workspace.package(&unit.package);
	let what = match unit.mode {
		Mode::RunCustomBuild => "running the build script of".to_owned(),
		_ if unit.is_custom_build() => "compiling the build script of".to_owned(),
		_ => format!("compiling {} `{}` of", kind_name(unit), unit.target.name),
	};
	format!("{what} {} v{}", package.name, package.version)
}

fn kind_name(unit: &Unit) -> &'static str {
	let kind = &unit.target.kind;
	if matches!(unit.mode, Mode::Test | Mode::CheckTest) {
		"test"
	} else if kind.contains(&TargetKind::Bin) {
		"bin"
	} else if kind.contains(&TargetKind::Example) {
		"example"
	} else {
		"lib"
	}
}

fn execute(
	context: &Ctx,
	index: usize,
	deps: &[Arc<Built>],
	reached: &[Option<Arc<Built>>],
	action: &mut Action,
	publish: Option<&Sender>,
) -> Result<Built> {
	let unit = &context.session.graph.units[index];
	let views: Vec<DepView> = unit
		.deps
		.iter()
		.zip(deps)
		.map(|(dep, built)| DepView {
			unit: &context.session.graph.units[dep.unit],
			built,
			extern_name: dep.extern_name.as_deref(),
		})
		.collect();
	match unit.mode {
		// Doctests compile and run together when the tests run.
		Mode::Doctest => Ok(Built {
			files: Vec::new(),
			digest: cache::digest_of(b""),
			script: None,
			native_dirs: Vec::new(),
			dylib_dirs: Vec::new(),
			warned: false,
			origin: Origin::Deferred,
		}),
		Mode::RunCustomBuild => run_script(context, index, &views, action),
		_ => compile(context, index, &views, reached, action, publish),
	}
}

fn compile(
	context: &Ctx,
	index: usize,
	deps: &[DepView],
	reached: &[Option<Arc<Built>>],
	action: &mut Action,
	mut metadata_sender: Option<&Sender>,
) -> Result<Built> {
	let session = context.session;
	let unit = &session.graph.units[index];
	let meta = &context.metas[index];
	let package = session.workspace.package(&unit.package);
	let primary = session
		.graph
		.roots
		.iter()
		.any(|r| session.graph.units[*r].package == unit.package)
		&& session.workspace.is_member(&unit.package);
	if unit.mode == Mode::Test
		&& let Some(driver) = &session.mir
	{
		let invocation = rustc::compile(session, &context.layouts, index, meta, deps, primary, None)?;
		return driver.run(context, action, invocation, deps, index);
	}
	let mounts = context.mounts_for(unit);
	let mut invocation = rustc::compile(session, &context.layouts, index, meta, deps, primary, mounts)?;
	let link_plan = link::plan(session, index)?;
	if let link::Plan::Exec = link_plan
		&& let Some(group) = link::prelink_group(session, index, |dep| {
			reached[dep]
				.as_deref()
				.expect("a link runs after every unit it reaches")
		})? {
		invocation
			.env
			.insert(link::PRELINK.into(), serde_json::to_string(&group)?);
	}
	let render = |line: &str| context.render(index, line, mounts);
	let layout = context.layouts.get(unit.kind);
	let out = layout.out_dir(unit, &package.name, meta, session.workspace.is_local(&unit.package));
	let out_dir = out.dir();
	fs::create_dir_all(out_dir)?;
	let driven = session
		.driver
		.as_ref()
		.and_then(|driver| Some((driver, dedup::overlay(&session.workspace, unit)?)));
	let mut extra = vec![context.toolchain];
	extra.extend(driven.map(|(driver, _)| driver.digest));
	// Only the members clippy wraps key on its release and config, so dependencies stay shared with plain
	// builds. The key covers the plain rustc command, not the driver's path, so hosts share results.
	let lint = rustc::lint_driver(session, unit);
	if let Some(lint) = lint {
		extra.push(cache::digest_of(lint.version.as_bytes()));
		extra.push(cache::file_digest(
			&session
				.workspace
				.root
				.join(vango_cache::which_in(lint.path.as_os_str(), &[])?),
		)?);
		let package_dir = package.manifest_path.parent().context("manifest has no directory")?;
		extra.push(clippy_config(&invocation, package_dir)?);
	}
	let dependency_offset = extra.len();
	let inputs = Inputs {
		sysroot: Some(&session.toolchain.sysroot),
		script: None,
		workspace: &session.workspace.root,
		target: &layout.root,
		env: &invocation.env,
		removed: invocation.removed,
	};
	let scope = if rustc::external_link(unit) {
		match link::linker(session, unit.kind)?.digest {
			Some(linker) => {
				action.invocation.linker = Some(linker);
				extra.push(linker);
				Ambient::Link
			}
			None => Ambient::Script,
		}
	} else {
		Ambient::Compile
	};
	// Keyed by the stock invocation and the driver's contents, so worktrees with their own driver builds share results.
	let kind = driven.map_or(
		if lint.is_some() { "clippy-driver" } else { "rustc" },
		|(_, overlay)| overlay.kind(),
	);
	let ambient = ambient(scope);
	// Keep one local session per unit, driver and path layout across build-script edits.
	// Only daemon discovery needs the full invocation without dependency digests.
	let incremental = if unit.profile.incremental {
		let seed_invocation = inputs.invocation(kind, &invocation, &ambient, &extra)?;
		let paths = if mounts.is_some() { "mounted" } else { "host" };
		let dir = layout.incremental.join(format!("vango-{meta}-{kind}-{paths}"));
		let guest = mounts.map_or_else(|| dir.clone(), |m| m.guest(&dir));
		invocation
			.args
			.extend(["-C".into(), format!("incremental={}", utf8(&guest)?)]);
		Some((seed_invocation, dir))
	} else {
		None
	};
	// A final link reads archives beyond --extern, even when their metadata stayed
	// identical. Captured tests key those inputs at the separate link instead.
	let mut transitive = Vec::new();
	if links(unit) && !matches!(link_plan, link::Plan::Capture) {
		// Invalidate executables uploaded after a splice, without invalidating incremental seeds.
		extra.push(cache::digest_of(link::LINK_VERSION));
		for (index, output) in reached.iter().enumerate() {
			let Some(output) = output else { continue };
			let dep = &session.graph.units[index];
			let library = dep.mode == Mode::Build
				&& (rustc::emits_rlib(dep) || dep.target.crate_types.contains(&CrateType::DyLib));
			if (!library && dep.mode != Mode::RunCustomBuild) || action.deps.contains(&index) {
				continue;
			}
			let digest = output.digest;
			transitive.push(digest);
			action.invocation.dependencies.insert(
				session.trace.units[index].clone(),
				crate::explain::Dependency { unit: index, digest },
			);
		}
	}
	extra.splice(
		dependency_offset..dependency_offset,
		deps.iter().map(|d| d.built.digest).chain(transitive),
	);
	let key = inputs.invocation(kind, &invocation, &ambient, &extra)?;
	action.invocation.driver = extra[1..dependency_offset].to_vec();
	action.command(&session.trace, &invocation, ambient, deps, Some(&inputs))?;
	let native_dirs = rustc::native_dirs(deps);
	let mut dylib_dirs: Vec<PathBuf> = rustc::dylib_dirs(deps).into_iter().map(Path::to_owned).collect();
	if let OutDir::Unhashed(dir) = &out {
		dylib_dirs.push(dir.clone());
	}
	let stamp = layout.stamp(meta);
	// The same path and digest feed --extern and the action key on a miss, stamp or restore.
	let suffix = out.suffix();
	let rmeta = out_dir.join(format!("lib{}{suffix}.rmeta", crate_name(unit)));
	let mut publish_metadata = |action: &mut Action| -> Result<()> {
		if let Some(sender) = metadata_sender.take() {
			let output = Built {
				digest: cache::file_digest(&rmeta)?,
				files: vec![rmeta.clone()],
				script: None,
				native_dirs: native_dirs.clone(),
				dylib_dirs: dylib_dirs.clone(),
				warned: false,
				origin: Origin::Metadata,
			};
			action.release_metadata(&session.trace);
			let _ = sender.send((index, Ok(output)));
		}
		Ok(())
	};

	// Never build an overlay against stale sources. Reuse a proven shared test,
	// or compile the independent --test with its own configuration and dependencies.
	let edited_lib = if matches!(driven, Some((_, Overlay::Test))) {
		unit.deps.iter().zip(deps).find_map(|(dep, view)| {
			(dep.extern_name.as_deref() == Some(dedup::LIB)
				&& matches!(view.built.origin, Origin::Spliced(_) | Origin::Kept))
			.then_some(dep.unit)
		})
	} else {
		None
	};
	let fresh = if let Some(lib) = edited_lib
		&& let Some(mut last) = Stamp::load(&stamp)
		&& last.invocation == key
		&& context
			.splicer
			.shared_test(lib, &context.metas[lib], &mut last, &inputs)?
		&& last.intact(context, out_dir)
	{
		if session.verbose {
			eprintln!("  Reusing test overlay of {}", crate_name(unit));
		}
		Some(last)
	} else {
		Stamp::fresh(context, &stamp, key, &inputs, out_dir)?
	};
	if let Some(fresh) = fresh {
		action.inputs = Some(fresh.inputs.clone());
		splice::remember(context, index, meta, &inputs, &fresh.inputs)?;
		let warned = context.replay(index, &fresh.output, mounts)?;
		publish_metadata(action)?;
		return Ok(Built {
			digest: fresh.digest,
			files: fresh.files,
			script: None,
			native_dirs,
			dylib_dirs,
			warned,
			origin: Origin::Fresh,
		});
	}
	let edit = splice::Edit {
		index,
		meta,
		invocation: &invocation,
		driven,
		lint,
		key,
		inputs: &inputs,
		stamp: &stamp,
		out_dir,
		native_dirs: native_dirs.clone(),
		dylib_dirs: dylib_dirs.clone(),
	};
	if let Some(spliced) = splice::attempt(context, edit, action, incremental.as_ref())? {
		// The splice restored the original outputs for dependents.
		publish_metadata(action)?;
		return Ok(spliced);
	}
	match &out {
		// Everything in the unit's own directory is a stale output of its own.
		OutDir::Unhashed(dir) => {
			fs::remove_dir_all(dir)?;
			fs::create_dir_all(dir)?;
		}
		OutDir::Hashed { .. } => {
			// Unpacked split debuginfo leaves one sidecar per codegen unit. Their names also
			// include a fresh per-compile hash, so neither rustc nor a restore overwrites the old set.
			// The driver's `.vango` library file shares the stock compile's name, which would
			// otherwise collect it.
			let sidecar = format!("{suffix}.");
			let executable = session
				.toolchain
				.platform(unit.kind)
				.exe(&format!("{}{suffix}", crate_name(unit)));
			for entry in fs::read_dir(out_dir)? {
				let entry = entry?;
				let name = entry.file_name();
				// So do a recorded link's objects, whose count follows the codegen units. A test linked alone
				// writes the executable rustc would have, which must not join this compile's outputs.
				if let Some(name) = name.to_str()
					&& ((name.contains(&sidecar)
						&& (name.ends_with(".rcgu.o")
							|| name.ends_with(".rcgu.dwo")
							|| name.contains(".vlink.")
							|| name.ends_with(link::PRELINK_SIDECAR)
							|| name.ends_with(".vango")))
						|| (unit.mode == Mode::Test && name == executable))
				{
					fs::remove_file(entry.path())?;
				}
			}
		}
	}
	let instrumented = matches!(&session.build, crate::Build::Instrumented(c) if c.units.contains(&index));
	let (lookup, producer) = if instrumented {
		let lookup = context.cache.instrumented(key, &inputs, out_dir)?;
		(lookup, None)
	} else {
		context.cache.acquire(
			key,
			&inputs,
			out_dir,
			action,
			!session.workspace.is_local(&unit.package),
		)?
	};
	let reason = match lookup {
		Lookup::Hit(restored) => {
			action.inputs = Some(restored.inputs.clone());
			let diagnostics = inputs.roots().expand(&restored.diagnostics);
			let warned = context.replay(index, &diagnostics, mounts)?;
			publish_metadata(action)?;
			let files = restored.files;
			let digest = files_digest(out_dir, &files)?;
			splice::remember(context, index, meta, &inputs, &restored.inputs)?;
			Stamp::write(&stamp, key, restored.inputs, &files, digest, diagnostics)?;
			return Ok(Built {
				digest,
				files,
				script: None,
				native_dirs,
				dylib_dirs,
				warned,
				origin: Origin::Cache(restored.source),
			});
		}
		Lookup::Miss(reason) => reason,
	};

	let mut publish = None;
	if let Some((id, dir)) = &incremental
		&& mounts.is_some()
		&& context.cache.enabled()
	{
		fs::create_dir_all(dir)?;
		let seed = Seed::new(dir.clone());
		let mut dependencies = InputSet::default();
		for (index, dep) in deps.iter().enumerate() {
			dependencies.0.insert(format!("dep:{index}"), dep.built.digest);
		}
		if context.cache.start_seed(&seed, *id, &inputs, &dependencies)? {
			publish = Some((seed, *id, dependencies));
		}
	}
	action.record_seed(incremental.as_ref());
	let token = context.token(action)?;
	let started = SystemTime::now();
	// A private report per invocation keeps concurrent links independent. Linux still
	// applies prelinking inside its trampoline, and capture waits for the separate link.
	let mut invocation = invocation.clone();
	let linking = rustc::external_link(unit) && !matches!(link_plan, link::Plan::Capture);
	let report = if linking
		&& link::linker(session, unit.kind)?.digest.is_some()
		&& let Some(linker) = &link::linker(session, unit.kind)?.program
	{
		use vango_exec::link as shared;
		let triple = &session.toolchain.platform(unit.kind).triple;
		let file = tempfile::NamedTempFile::new_in(cache::state()?.dir())?.into_temp_path();
		invocation.env.insert(shared::REPORT.into(), utf8(&file)?.into());
		invocation.env.insert(shared::TARGET.into(), triple.clone());
		if matches!(link_plan, link::Plan::Rustc) {
			let actual = vango_cache::which_in(linker.as_os_str(), &link::tool_dirs(&session.toolchain))?;
			let trampoline = cache::state()?.trampoline(utf8(linker)?)?;
			invocation
				.args
				.extend(["-C".into(), format!("linker={}", utf8(&trampoline)?)]);
			invocation
				.env
				.insert(shared::TRAMPOLINE.into(), utf8(&trampoline)?.into());
			invocation.env.insert(shared::LINKER.into(), utf8(&actual)?.into());
		}
		Some(file)
	} else {
		None
	};
	// Drain and reap rustc even when reading the announced file fails.
	let mut announced = Ok(());
	let mut on_line = |line: &str| {
		if render(line).as_ref() == Some(&rmeta) && announced.is_ok() {
			announced = publish_metadata(action);
		}
	};
	let finished = match driven {
		None => match lint {
			Some(lint) => process::run(
				&rustc::wrap(&invocation, lint)?,
				&context.jobserver,
				mounts,
				&mut on_line,
			)?,
			None => process::run(&invocation, &context.jobserver, mounts, &mut on_line)?,
		},
		Some((driver, Overlay::Lib)) => process::run(
			&driver.wrap(Overlay::Lib, &invocation),
			&context.jobserver,
			mounts,
			&mut on_line,
		)?,
		Some((driver, Overlay::Test)) => {
			// Hold the overlay's diagnostics until it succeeds, so a fallback reports only its own.
			let overlay = edited_lib
				.is_none()
				.then(|| {
					process::run(
						&driver.wrap(Overlay::Test, &invocation),
						&context.jobserver,
						mounts,
						|_| {},
					)
				})
				.transpose()?;
			match overlay {
				Some(overlay) if overlay.status.success() => {
					fs::write(out_dir.join(format!("{}{suffix}.vango", crate_name(unit))), [])?;
					for line in String::from_utf8_lossy(&overlay.stderr).lines() {
						render(line);
					}
					overlay
				}
				failed => {
					if session.verbose {
						let reason = failed.as_ref().map_or_else(
							|| "library edit requires an independent test build".to_owned(),
							|o| dedup::reason(&o.stderr),
						);
						eprintln!("vango: {} fell back to `--test`: {reason}", describe(session, unit));
					}
					publish = None;
					let mut stock_invocation = dedup::stock(&invocation);
					if incremental.is_some() {
						let at = stock_invocation
							.incremental()
							.context("missing incremental directory")?;
						stock_invocation.args[at + 1].push_str("-stock");
					}
					let mut stock = process::run(&stock_invocation, &context.jobserver, mounts, |line| {
						render(line);
					})?;
					if let Some(overlay) = failed {
						stock.cpu_time += overlay.cpu_time;
					}
					stock
				}
			}
		}
	};
	drop(token);
	action.cpu(finished.cpu_time);
	if !finished.status.success() {
		bail!("rustc failed with {}", finished.status);
	}
	announced?;
	// A wrapper can buffer or suppress artifact notices.
	publish_metadata(action)?;
	let warned = warned(&finished.stderr)?;
	let mut files = Vec::new();
	for entry in fs::read_dir(out_dir)? {
		let entry = entry?;
		let name = entry.file_name();
		let Some(name) = name.to_str() else { continue };
		// An unhashed unit's directory holds only its own files, so its empty suffix matches all of them.
		if !name.contains(suffix) {
			continue;
		}
		let path = entry.path();
		if entry.file_type()?.is_dir() && name.ends_with(".dSYM") {
			// Packed Apple debug information is a bundle alongside the executable.
			files.extend(walk(&path, false)?);
		} else if !entry.file_type()?.is_file() {
			bail!("rustc wrote {}, which is not a regular file", path.display());
		} else if !name.ends_with(".d") {
			// The dep-info is consumed here. It contains the producer's absolute paths.
			files.push(path);
		}
	}
	// A prelinked executable needs its shared library, so the library joins the outputs it restores with.
	let mut prelinked = Vec::new();
	for file in files
		.iter()
		.filter(|f| f.to_string_lossy().ends_with(link::PRELINK_SIDECAR))
	{
		prelinked.extend(link::prelink_outputs(out_dir, &fs::read_to_string(file)?));
	}
	files.extend(prelinked);
	files.sort();
	let dep_info = out_dir.join(format!("{}{suffix}.d", crate_name(unit)));
	let text = fs::read_to_string(&dep_info).with_context(|| format!("reading {}", dep_info.display()))?;
	let mut names = inputs.dep_info(&text, &invocation.cwd, mounts)?;
	let replayable = inputs.compiler_reads(
		finished.reads,
		&mut names,
		&context.layouts,
		incremental.as_ref().map(|(_, dir)| dir.as_path()),
	)?;
	let linked = if let Some(report) = report {
		let text = fs::read_to_string(report)?;
		let mut linked = !text.is_empty();
		for line in text.lines() {
			match serde_json::from_str(line)? {
				vango_exec::link::Report::Inputs(paths) => {
					for path in paths {
						let path = mounts.map_or_else(|| invocation.cwd.join(&path), |m| m.host(m.cwd().join(&path)));
						if files.contains(&path) || path.starts_with(out_dir) && !path.exists() {
							continue;
						}
						names.insert(format!("file:{}", inputs.path(&path)?));
					}
				}
				vango_exec::link::Report::Unsupported(_) => linked = false,
			}
		}
		linked
	} else {
		!linking
	};
	if session.mir.is_some() && session.workspace.is_local(&unit.package) {
		// rustc records the chosen module but adding the other candidate makes
		// the crate ambiguous even when no previously read file changed.
		let mut probes = Vec::new();
		for path in names.iter().filter_map(|name| inputs.file(name)) {
			if path.extension().is_none_or(|ext| ext != "rs") {
				continue;
			}
			let other = if path.ends_with("mod.rs") {
				path.parent().context("missing module directory")?.with_extension("rs")
			} else {
				path.with_extension("").join("mod.rs")
			};
			if !other.try_exists().or_else(|err| match err.kind() {
				std::io::ErrorKind::NotADirectory => Ok(false),
				_ => Err(err),
			})? {
				probes.push(format!("absent:{}", inputs.path(&other)?));
			}
		}
		names.extend(probes);
	}
	// A proc macro can embed a path via std::env::var without an env-dep in dep-info.
	for root in inputs.embedded_roots(&[], &files)? {
		names.insert(format!("location:{root}"));
	}
	let digest = files_digest(out_dir, &files)?;
	let search = || vango_exec::native_search(&native_dirs, &session.toolchain.platform(unit.kind).rustflags);
	// Rustc bundles native archives into libraries without invoking the linker.
	if unit.mode == Mode::Build && (rustc::emits_rlib(unit) || unit.target.crate_types.contains(&CrateType::StaticLib))
	{
		for dir in search() {
			names.insert(format!("archives:{}", inputs.path(&invocation.cwd.join(dir))?));
		}
	}
	if !linked {
		inputs.local_link(&mut names, search())?;
	}
	if replayable && let Some(observed) = inputs.observe(names, started)? {
		action.inputs = Some(observed.clone());
		splice::remember(context, index, meta, &inputs, &observed)?;
		Stamp::write(&stamp, key, observed.clone(), &files, digest, finished.stderr.clone())?;
		if linked
			&& context.cache.enabled()
			&& let Ok(diagnostics) = inputs.roots().normalize(&finished.stderr)
		{
			let mut outputs = file_outputs(out_dir, &files)?;
			outputs.push(Output {
				artifact: Artifact::Diagnostics,
				payload: Payload::Bytes {
					data: diagnostics,
					mode: vango_cache::Mode::READ_ONLY,
				},
			});
			let seed = if let Some((seed, invocation, mut inputs)) = publish {
				inputs.0.extend(observed.0.clone());
				seed.snapshot(
					cache::action_key(invocation, &inputs),
					Observation { invocation, inputs },
				)?
			} else {
				None
			};
			let mut submission = cache::submission(key, observed, finished.cpu_time, outputs);
			submission.local_only = instrumented;
			context.cache.publish(submission, producer);
			if let Some(seed) = seed {
				context.cache.upload(seed);
			}
		}
	}
	Ok(Built {
		digest,
		files,
		script: None,
		native_dirs,
		dylib_dirs,
		warned,
		origin: Origin::Ran(finished.cpu_time, reason),
	})
}

fn run_script(context: &Ctx, index: usize, deps: &[DepView], action: &mut Action) -> Result<Built> {
	let session = context.session;
	let unit = &session.graph.units[index];
	let package = session.workspace.package(&unit.package);
	let compiled = deps
		.iter()
		.find(|d| d.unit.mode == Mode::Build && d.unit.is_custom_build())
		.context("the build script was not compiled")?;
	let program = session
		.toolchain
		.platform(compiled.unit.kind)
		.find_exe(&compiled.built.files)
		.context("the build script compiled to no executable")?;
	let layout = context.layouts.get(unit.kind);
	let run_dir = layout.script_dir(&package.name, &context.metas[index]);
	let out_dir = run_dir.join("out");
	let invocation = rustc::script_run(session, unit, program, &out_dir, deps)?;
	let mut extra = vec![
		context.toolchain,
		cache::digest_of(&[u8::from(context.cache.enabled())]),
	];
	#[cfg(target_os = "linux")]
	extra.push(cache::digest_of(
		&vango_exec::umask().map_err(anyhow::Error::msg)?.to_le_bytes(),
	));
	extra.extend(deps.iter().map(|d| d.built.digest));
	let mut env: std::collections::BTreeMap<_, _> = env::vars_os().collect();
	for &name in invocation.removed {
		env.remove(std::ffi::OsStr::new(name));
	}
	env.extend(invocation.env.iter().map(|(name, value)| (name.into(), value.into())));
	let script = vango_exec::Script::scheduled(
		&invocation.cwd,
		&session.workspace.root,
		&layout.root,
		&session.toolchain.sysroot,
		env,
	)?;
	let inputs = Inputs {
		sysroot: Some(&session.toolchain.sysroot),
		script: Some(&script),
		workspace: &session.workspace.root,
		target: &layout.root,
		env: &invocation.env,
		removed: invocation.removed,
	};
	let ambient = ambient(Ambient::Script);
	let key = inputs.invocation("build-script", &invocation, &ambient, &extra)?;
	action.command(&session.trace, &invocation, ambient, deps, Some(&inputs))?;
	let local = session.workspace.is_local(&unit.package);
	let stamp = layout.stamp(&context.metas[index]);

	let fresh = Stamp::fresh(context, &stamp, key, &inputs, &out_dir)?;
	let mut literal = false;
	let (stdout, digest, origin) = if let Some(fresh) = fresh {
		action.inputs = Some(fresh.inputs);
		(fresh.output, fresh.digest, Origin::Fresh)
	} else {
		if out_dir.exists() {
			fs::remove_dir_all(&out_dir)?;
		}
		fs::create_dir_all(&out_dir)?;
		let (lookup, producer) = context.cache.acquire(key, &inputs, &out_dir, action, !local)?;
		match lookup {
			Lookup::Hit(restored) => {
				action.inputs = Some(restored.inputs.clone());
				let files = walk(&out_dir, true)?;
				let digest = files_digest(&out_dir, &files)?;
				Stamp::write(&stamp, key, restored.inputs, &files, digest, restored.stdout.clone())?;
				(restored.stdout, digest, Origin::Cache(restored.source))
			}
			Lookup::Miss(reason) => {
				// A failed or unstampable rerun can leave the same files but different directives.
				match fs::remove_file(&stamp) {
					Ok(()) => {}
					Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
					Err(error) => return Err(error.into()),
				}
				let token = context.token(action)?;
				let run = script.run(
					program,
					context.cache.clients.clone(),
					key,
					&context.cache.runtime,
					|command| context.jobserver.configure(command),
				)?;
				drop(token);
				action.cpu(run.cpu);
				if run.trace.incomplete()
					&& let Some(summary) = context.summary
				{
					summary.lock().expect("summary lock poisoned").incomplete = true;
				}
				let reason = if run.trace.unavailable() {
					Miss::TraceUnavailable
				} else {
					reason
				};
				let finished = run.output;
				if !finished.status.success() {
					bail!(
						"the build script failed with {}\n--- stdout\n{}\n--- stderr\n{}",
						finished.status,
						String::from_utf8_lossy(&finished.stdout),
						String::from_utf8_lossy(&finished.stderr)
					);
				}
				parse_script(&finished.stdout)?;
				let files = walk(&out_dir, true)?;
				let digest = files_digest(&out_dir, &files)?;
				let stdout = script.roots().normalize(&finished.stdout);
				if let Ok(stdout) = &stdout {
					action.inputs = match &run.reuse {
						vango_exec::Reuse::Unsafe => None,
						vango_exec::Reuse::Local(inputs) => Some(inputs.clone()),
						vango_exec::Reuse::Shared(submission) => Some(
							submission
								.observation
								.as_ref()
								.expect("script observation")
								.inputs
								.clone(),
						),
					};
					if let Some(observed) = &action.inputs {
						Stamp::write(&stamp, key, observed.clone(), &files, digest, stdout.clone())?;
					}
					if let vango_exec::Reuse::Shared(submission) = run.reuse {
						context.cache.publish(submission, producer);
					}
				}
				(
					stdout.unwrap_or_else(|_| {
						literal = true;
						finished.stdout
					}),
					digest,
					Origin::Ran(run.cpu, reason),
				)
			}
		}
	};
	let directives = if literal {
		parse_script(&stdout)?
	} else {
		parse_script(&script.roots().expand(&stdout))?
	};
	if local {
		for warning in &directives.warnings {
			eprintln!("warning: {}@{}: {warning}", package.name, package.version);
		}
	}
	let files_digest = digest;
	let mut hasher = Hasher::new();
	field(&mut hasher, &stdout);
	hasher.update(digest.as_bytes());
	// External native libraries can change without touching stdout or OUT_DIR.
	// Keep ordinary script reruns with identical outputs transparent to consumers.
	let external = directives.link_search.iter().any(|search| {
		let path = search.split_once('=').map_or(search.as_str(), |(_, path)| path);
		let path = Path::new(path);
		!path.starts_with(&out_dir) || path.components().any(|c| c == std::path::Component::ParentDir)
	});
	let digest = if external || !directives.link_args.is_empty() {
		if let Some(observed) = &action.inputs {
			cache::action_key(hasher.finalize(), observed)
		} else {
			let ordinary = Inputs { script: None, ..inputs };
			ordinary.link_inputs(hasher, ordinary.script(&invocation.cwd, &directives)?)?
		}
	} else {
		hasher.finalize()
	};
	Ok(Built {
		files: Vec::new(),
		digest,
		script: Some(ScriptRun {
			directives,
			out_dir,
			files_digest,
		}),
		native_dirs: Vec::new(),
		dylib_dirs: Vec::new(),
		warned: false,
		origin,
	})
}

fn parse_script(stdout: &[u8]) -> Result<Directives> {
	Directives::parse(std::str::from_utf8(stdout).context("the build script printed non-UTF-8 output")?)
}

/// A unit's local fingerprint: the key and inputs that produced the files now on disk.
#[derive(serde::Deserialize, Serialize)]
pub(crate) struct Stamp {
	pub invocation: Digest,
	pub inputs: InputSet,
	pub files: Vec<PathBuf>,
	pub digest: Digest,
	/// Diagnostics to replay, or a build script's stdout.
	pub output: Vec<u8>,
}

impl Stamp {
	/// The stamp as the last build left it, whether or not it still matches.
	pub fn load(path: &Path) -> Option<Self> {
		serde_json::from_slice(&fs::read(path).ok()?).ok()
	}

	/// The stamp when its key and inputs still match and its files are unchanged.
	pub fn fresh(context: &Ctx, path: &Path, invocation: Digest, inputs: &Inputs, root: &Path) -> Result<Option<Self>> {
		let Ok(bytes) = fs::read(path) else {
			return Ok(None);
		};
		let Ok(stamp) = serde_json::from_slice::<Self>(&bytes) else {
			return Ok(None);
		};
		if stamp.invocation != invocation || !inputs.matches(&stamp.inputs)? {
			return Ok(None);
		}
		// Scripts own the complete tree, including empty directories. An extra
		// file left there can also change a later native library search.
		if inputs.script.is_some() && !walk(root, true).is_ok_and(|files| files == stamp.files) {
			return Ok(None);
		}
		Ok(stamp.intact(context, root).then_some(stamp))
	}

	fn intact(&self, context: &Ctx, root: &Path) -> bool {
		digest_with(root, &self.files, |file| context.splicer.baseline(file)).ok() == Some(self.digest)
	}

	pub fn write(
		path: &Path,
		invocation: Digest,
		inputs: InputSet,
		files: &[PathBuf],
		digest: Digest,
		output: Vec<u8>,
	) -> Result<()> {
		let stamp = Self {
			invocation,
			inputs,
			files: files.to_vec(),
			digest,
			output,
		};
		// JSON emits each byte of a build script's stdout as a separate number.
		let staged = tempfile::NamedTempFile::new_in(path.parent().context("missing stamp directory")?)?;
		let mut writer = BufWriter::new(staged);
		serde_json::to_writer(&mut writer, &stamp)?;
		writer.into_inner()?.persist(path)?;
		Ok(())
	}
}

/// Collect a bundle or build-script tree without following links out of it.
fn walk(root: &Path, directories: bool) -> Result<Vec<PathBuf>> {
	let mut files = Vec::new();
	let mut stack = vec![root.to_owned()];
	while let Some(dir) = stack.pop() {
		for entry in fs::read_dir(&dir)? {
			let entry = entry?;
			let kind = entry.file_type()?;
			let path = entry.path();
			if kind.is_dir() {
				if directories {
					files.push(path.clone());
				}
				stack.push(path);
			} else if kind.is_file() || kind.is_symlink() {
				files.push(path);
			} else {
				bail!("unsupported output {}", path.display());
			}
		}
	}
	files.sort();
	Ok(files)
}

pub(crate) fn file_outputs(root: &Path, files: &[PathBuf]) -> Result<Vec<Output>> {
	files
		.iter()
		.map(|path| {
			Ok(Output {
				artifact: Artifact::File(utf8(path.strip_prefix(root)?)?.to_owned()),
				payload: Payload::File(path.clone()),
			})
		})
		.collect()
}

pub(crate) fn files_digest(root: &Path, files: &[PathBuf]) -> Result<Digest> {
	digest_with(root, files, cache::file_digest)
}

/// Hash output paths and symlink targets with the supplied content digest for each regular file.
pub(crate) fn digest_with(
	root: &Path,
	files: &[PathBuf],
	digest: impl Fn(&Path) -> std::io::Result<Digest>,
) -> Result<Digest> {
	let mut hasher = Hasher::new();
	for file in files {
		field(&mut hasher, file.strip_prefix(root)?.as_os_str().as_encoded_bytes());
		if file.is_symlink() {
			hasher.update(b"link");
			field(&mut hasher, fs::read_link(file)?.as_os_str().as_encoded_bytes());
		} else if file.is_dir() {
			hasher.update(b"dir");
		} else {
			hasher.update(b"file");
			hasher.update(digest(file)?.as_bytes());
		}
	}
	Ok(hasher.finalize())
}

/// What reads the environment beyond rustc's dep-info, which decides the variables a key covers.
#[derive(Clone, Copy)]
pub(crate) enum Ambient {
	/// rustc alone.
	Compile,
	/// rustc and the linker it runs, whose program the key names by content instead of `PATH`.
	Link,
	/// A build script, which may run any program on `PATH` and read any of these; also a link whose
	/// linker vango cannot find as rustc does, such as MSVC's.
	Script,
}

/// Ambient variables that change a result without appearing in dep-info: rustc's own switches, and for
/// links and build scripts, how the C toolchain is configured. Nix's per-shell scratch directory is left
/// out, since no compiler reads it and every `nix develop` names a new one.
pub(crate) fn ambient(scope: Ambient) -> Vec<(String, String)> {
	const SEARCH: &[&str] = &[
		"PATH",
		"LIBRARY_PATH",
		"LD_LIBRARY_PATH",
		"DYLD_LIBRARY_PATH",
		"DYLD_FALLBACK_LIBRARY_PATH",
		"LIB",
		"LIBPATH",
	];
	let mut vars: Vec<(String, String)> = env::vars()
		.filter(|(name, _)| {
			let rustc = name.starts_with("RUSTC_") && name != "RUSTC_WRAPPER" && name != "RUSTC_WORKSPACE_WRAPPER";
			let sdk = name == "SDKROOT" || name.ends_with("_DEPLOYMENT_TARGET");
			rustc
				|| match scope {
					Ambient::Compile => false,
					Ambient::Link => sdk || vango_cache::linker_var(name),
					Ambient::Script => {
						sdk || vango_cache::linker_var(name)
							|| vango_exec::native_env(name)
							|| SEARCH.contains(&name.as_str())
							|| (name.starts_with("NIX_") && name != "NIX_BUILD_TOP" && name != "NIX_LOG_FD")
					}
				}
		})
		.collect();
	vars.sort();
	vars
}

/// Which clippy config a member's lint run reads, located as clippy does: from `CLIPPY_CONF_DIR` or else
/// the package directory, up to the first directory holding `.clippy.toml` or `clippy.toml`. Its dep-info
/// names only the file it read, so without this a first or nearer config would leave results fresh. The
/// directory is keyed by its depth rather than its path, so checkouts at different paths share results.
fn clippy_config(invocation: &rustc::Invocation, package_dir: &Path) -> Result<Digest> {
	const NAMES: [&str; 2] = [".clippy.toml", "clippy.toml"];
	let cwd = &invocation.cwd;
	// `[env]` can set it over the inherited value.
	let conf_dir = (invocation.env.get("CLIPPY_CONF_DIR").map(std::ffi::OsString::from))
		.or_else(|| env::var_os("CLIPPY_CONF_DIR"));
	let start = conf_dir
		.as_ref()
		.map_or_else(|| package_dir.to_owned(), |dir| cwd.join(dir));
	let mut dir = start
		.canonicalize()
		.with_context(|| format!("locating clippy's config from {}", start.display()))?;
	let mut hasher = Hasher::new();
	hasher.update(b"clippy-config\0");
	hasher.update(&[u8::from(conf_dir.is_some())]);
	for depth in 0u64.. {
		// Clippy skips a name it cannot resolve or that names a directory, and warns when both exist.
		let found: Vec<&str> = NAMES
			.into_iter()
			.filter(|name| fs::metadata(dir.join(name)).is_ok_and(|m| !m.is_dir()))
			.collect();
		if !found.is_empty() {
			hasher.update(&depth.to_le_bytes());
			for name in found {
				field(&mut hasher, name.as_bytes());
			}
			break;
		}
		if !dir.pop() {
			hasher.update(b"none");
			break;
		}
	}
	Ok(hasher.finalize())
}

pub(crate) fn warned(diagnostics: &[u8]) -> Result<bool> {
	Ok(DiagnosticPolicy::DenyWarnings.evaluate(diagnostics)? == DiagnosticOutcome::DeniedWarnings)
}

/// Copy root binaries and libraries out of `deps/` to `<profile>/` (examples to `examples/`) under
/// their unhashed names, as Cargo's uplift does.
fn uplift<'a>(
	context: &Ctx,
	built: impl Fn(usize) -> Option<&'a Built>,
) -> Result<std::collections::HashMap<usize, Vec<PathBuf>>> {
	let mut published = std::collections::HashMap::<usize, Vec<PathBuf>>::new();
	let session = context.session;
	for root in &session.graph.roots {
		let unit = &session.graph.units[*root];
		if unit.mode != Mode::Build {
			continue;
		}
		let layout = context.layouts.get(unit.kind);
		let Some(completed) = built(*root) else {
			continue;
		};
		let dir = layout.published(unit);
		let platform = session.toolchain.platform(unit.kind);
		let files = &completed.files;
		let mut copies = Vec::new();
		if unit.target.crate_types.contains(&CrateType::Bin)
			&& let Some(exe) = platform.find_exe(files)
		{
			copies.push((exe.clone(), platform.exe(&unit.target.name)));
		}
		let name = crate_name(unit);
		let package = session.workspace.package(&unit.package);
		let out = layout.out_dir(
			unit,
			&package.name,
			&context.metas[*root],
			session.workspace.is_local(&unit.package),
		);
		let output = |prefix: &str, suffix: &str| {
			let built = format!("{prefix}{name}{}{suffix}", out.suffix());
			files
				.iter()
				.find(|f| f.file_name().is_some_and(|n| n == built.as_str()))
		};
		for crate_type in &unit.target.crate_types {
			// Copy what rustc wrote, as Cargo does: it drops a crate type its target cannot build, such as
			// `dylib` on wasm, and the linker may write no import or export file.
			for (prefix, suffix) in platform.lib_files(*crate_type) {
				if let Some(from) = output(prefix, suffix) {
					let source = splice::archive(layout, completed.origin, from);
					copies.push((source, format!("{prefix}{name}{suffix}")));
				}
			}
		}
		if copies.is_empty() {
			continue;
		}
		fs::create_dir_all(&dir)?;
		for (from, name) in copies {
			let dest = dir.join(name);
			if dest.exists() {
				fs::remove_file(&dest)?;
			}
			if fs::hard_link(&from, &dest).is_err() {
				fs::copy(&from, &dest)?;
			}
			published.entry(*root).or_default().push(dest);
		}
	}
	Ok(published)
}

/// Each unit's `-C metadata` hash: its identity and its dependencies' hashes.
fn metas(session: &Session) -> Result<Vec<String>> {
	let mut metas: Vec<String> = Vec::with_capacity(session.graph.units.len());
	for unit in &session.graph.units {
		let mut hasher = Hasher::new();
		hasher.update(b"vango-unit-v1\0");
		let package = session.workspace.package(&unit.package);
		if let Ok(path) = package.manifest_path.strip_prefix(&session.workspace.root) {
			field(&mut hasher, path.as_os_str().as_encoded_bytes());
			field(&mut hasher, package.name.as_bytes());
			field(&mut hasher, package.version.to_string().as_bytes());
			if session.mir.is_some() {
				for path in [
					&package.manifest_path,
					&session.workspace.root.join("Cargo.toml"),
					&session.workspace.root.join("Cargo.lock"),
				] {
					field(&mut hasher, cache::file_digest(path)?.as_bytes());
				}
			}
		} else {
			field(&mut hasher, unit.package.repr.as_bytes());
		}
		field(&mut hasher, unit.target.name.as_bytes());
		field(&mut hasher, format!("{:?}{:?}", unit.target.kind, unit.mode).as_bytes());
		field(&mut hasher, unit.features.join(",").as_bytes());
		// Like Cargo, hash the profile's settings but not its name, so `test` shares `dev` builds.
		let settings = crate::profile::Profile {
			name: String::new(),
			release: false,
			..unit.profile.clone()
		};
		field(&mut hasher, format!("{settings:?}").as_bytes());
		field(&mut hasher, session.toolchain.version.as_bytes());
		let platform = session.toolchain.platform(unit.kind);
		if unit.kind == CompileKind::Target {
			field(&mut hasher, platform.triple.as_bytes());
		}
		field(&mut hasher, platform.rustflags.join("\x1f").as_bytes());
		let mut deps: Vec<&str> = unit.deps.iter().map(|d| metas[d.unit].as_str()).collect();
		deps.sort();
		for dep in deps {
			field(&mut hasher, dep.as_bytes());
		}
		metas.push(hasher.finalize().to_hex()[..16].to_owned());
	}
	Ok(metas)
}

/// The graph in the shape of Cargo's `--unit-graph` output.
pub fn unit_graph(session: &Session) -> serde_json::Value {
	#[derive(Serialize)]
	struct Graph {
		version: u32,
		units: Vec<serde_json::Value>,
		roots: Vec<usize>,
	}
	let units = session
		.graph
		.units
		.iter()
		.map(|unit| {
			let profile = &unit.profile;
			serde_json::json!({
				"pkg_id": unit.package.repr,
				"target": unit.target,
			"profile": {
					"name": profile.name,
					"opt_level": profile.opt_level,
					"lto": match profile.lto {
						Lto::Bool(value) => value.to_string(),
						Lto::Thin => "thin".into(),
						Lto::Fat => "fat".into(),
						Lto::Off => "off".into(),
					},
					"codegen_units": profile.codegen_units,
					"debuginfo": debuginfo(unit),
					"debug_assertions": profile.debug_assertions,
					"overflow_checks": profile.overflow_checks,
					"rpath": profile.rpath,
					"incremental": profile.incremental,
					"panic": match profile.panic { Panic::Unwind => "unwind", Panic::Abort => "abort" },
					"strip": match profile.strip {
						Strip::Deferred => "deferred",
						Strip::Resolved(StripLevel::None) => "none",
						Strip::Resolved(StripLevel::Debuginfo) => "debuginfo",
						Strip::Resolved(StripLevel::Symbols) => "symbols",
					},
				},
				"platform": match unit.kind {
					CompileKind::Host => None,
					CompileKind::Target => Some(&session.toolchain.platform(unit.kind).triple),
				},
				"mode": if unit.mode == Mode::CheckTest { Mode::Check } else { unit.mode },
				"features": unit.features,
				"dependencies": unit.deps.iter().map(|d| serde_json::json!({
					"index": d.unit,
					"extern_crate_name": d.extern_name.clone().unwrap_or_else(|| crate_name(&session.graph.units[d.unit])),
				})).collect::<Vec<_>>(),
			})
		})
		.collect();
	serde_json::to_value(Graph {
		version: 1,
		units,
		roots: session.graph.roots.clone(),
	})
	.expect("serializable")
}

pub(crate) fn debuginfo(unit: &Unit) -> serde_json::Value {
	match unit.profile.debuginfo.level() {
		Debug::None => serde_json::json!(0),
		Debug::Limited => serde_json::json!(1),
		Debug::Full => serde_json::json!(2),
		Debug::LineDirectivesOnly => serde_json::json!("line-directives-only"),
		Debug::LineTablesOnly => serde_json::json!("line-tables-only"),
	}
}
