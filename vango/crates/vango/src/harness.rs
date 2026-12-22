//! Run built test binaries and doctests in Cargo's order and environment.

pub(crate) mod affected;
mod batch;
pub(crate) mod bridge;
mod filter;
#[cfg(unix)]
pub(crate) mod native;
mod report;
#[cfg(target_os = "linux")]
mod sandbox;
mod verdict;

use std::{
	collections::BTreeMap,
	env,
	ffi::OsString,
	io::{self, Seek, Write},
	path::PathBuf,
	process::{Command, ExitCode},
	sync::{Arc, Mutex, mpsc},
	time::{Duration, Instant},
};

use anyhow::{Context, Result};
use vango_cache::{Mounts, telemetry::Outcome};

use crate::{
	Session,
	exec::Outputs,
	link,
	package::TargetKind,
	rustc::{self, DepView, Invocation},
	unit::{Mode, Unit},
};

use report::Suite;

#[derive(clap::Args)]
pub struct Options {
	/// Run all requested tests without local coverage selection.
	#[arg(long)]
	pub all_tests: bool,
	#[command(flatten)]
	pub vm: crate::mir::Options,
	/// Delegate the build and execution to cross with a container init process.
	#[arg(long,conflicts_with_all=["socket","explain","junit","timeout","slow_timeout","filterset","partition","retries"])]
	pub cross: bool,
	/// Run with --no-sandbox and --real-time, without test verdict caching.
	#[arg(long)]
	host: bool,
	/// Run native Linux tests without filesystem and network isolation.
	#[arg(long)]
	no_sandbox: bool,
	/// Allow host clocks, randomness and timed waits.
	#[arg(long)]
	real_time: bool,
	/// Limit time to the first libtest completion (including startup), between
	/// observed completions (including setup), and from the last to exit.
	/// Custom harnesses and doctest runs each get one interval.
	#[arg(long, default_value = "60s", value_parser = duration)]
	timeout: Duration,
	/// Warn when a test runs this long, without interrupting it.
	#[arg(long,default_value="30s",value_parser=duration)]
	slow_timeout: Duration,
	/// Select tests matching any nextest filterset.
	#[arg(short = 'E', long, conflicts_with = "doc")]
	filterset: Vec<String>,
	#[arg(skip)]
	compiled: Vec<nextest_filtering::Filterset>,
	/// Run one partition of each binary (count:M/N or hash:M/N).
	#[arg(long, conflicts_with = "doc")]
	partition: Option<filter::Partition>,
	/// Retry failed tests in fresh processes.
	#[arg(long, default_value_t = 0)]
	retries: u32,
	/// Write JUnit XML to this file.
	#[arg(long)]
	junit: Option<PathBuf>,
	#[command(flatten)]
	pub lints: crate::Lints,
}

fn duration(text: &str) -> Result<Duration> {
	let duration = [("ms", 1), ("s", 1000), ("m", 60000)]
		.into_iter()
		.find_map(|(suffix, scale)| text.strip_suffix(suffix)?.parse::<u64>().ok()?.checked_mul(scale))
		.map(Duration::from_millis)
		.filter(|d| !d.is_zero() && Instant::now().checked_add(*d).is_some())
		.context("expected a positive timeout such as 500ms, 60s or 5m")?;
	Ok(duration)
}

impl Options {
	pub fn can_index(&self) -> bool {
		!self.cross
			&& !self.all_tests
			&& !self.vm.enabled()
			&& self.filterset.is_empty()
			&& self.partition.is_none()
			&& self.retries == 0
	}

	pub fn compile(&mut self, session: &Session) -> Result<()> {
		self.compiled = filter::compile(session, &self.filterset)?;
		Ok(())
	}
	fn selection<'a>(&'a self, session: &'a Session, unit: &'a Unit) -> filter::Selection<'a> {
		filter::Selection {
			filters: &self.compiled,
			partition: self.partition,
			unit,
			package: &session.workspace.package(&unit.package).name,
		}
	}
}

pub fn run(
	session: &Session,
	outputs: &Outputs,
	args: &[String],
	fail_fast: bool,
	options: &Options,
	paired: Option<&affected::Build>,
) -> Result<ExitCode> {
	let mode = affected::Mode::new(session, outputs, options, paired, None)?;
	let mut published = 0;
	let graph = &session.graph;
	let mut roots: Vec<usize> = graph
		.roots
		.iter()
		.copied()
		.filter(|r| matches!(graph.units[*r].mode, Mode::Test | Mode::Doctest))
		.filter(|r| {
			paired
				.and_then(|p| p.dirty.as_ref())
				.is_none_or(|targets| targets.contains_key(r))
		})
		.filter(|r| {
			let unit = &graph.units[*r];
			let selection = options.selection(session, unit);
			!selection.active() || (unit.mode != Mode::Doctest && selection.matches(None))
		})
		.collect();
	roots.sort_by_key(|r| {
		let unit = &graph.units[*r];
		let package = session.workspace.package(&unit.package);
		(package.name.to_string(), order(unit), unit.target.name.clone())
	});
	let mut suites = Vec::new();
	let mut failed = false;
	let result = schedule(
		session.jobs,
		&roots,
		&|root| Target::start(session, outputs, root, args, options, &mode),
		fail_fast,
		|root, target, finished| {
			let unit = &graph.units[root];
			let doc = unit.mode == Mode::Doctest;
			let package = session.workspace.package(&unit.package);
			let mut name = package.name.clone();
			if doc {
				name.push_str("::doctests");
			} else if !crate::unit::is_lib(&unit.target) {
				name.push_str(&format!("::{}", unit.target.name));
			}
			if suites.iter().any(|s: &Suite| s.name == name) {
				name.push_str(&format!("::{root}"));
			}
			let run = target.report(session, finished, &mut published)?;
			if !run.success() {
				failed = true;
				eprintln!("error: test `{name}` failed with {}", run.reason());
			}
			suites.push(Suite { name, cases: run.cases });
			Ok(())
		},
	);
	if let Err(error) = outputs.cache.drain() {
		verdict::write_error(outputs.cache.clients.as_deref(), error, io::stderr())?;
	}
	if let Some(path) = &options.junit {
		report::write(path, &suites)?;
	}
	result?;
	anyhow::ensure!(
		paired.is_none()
			|| failed
			|| published > 0
				&& paired
					.and_then(|p| p.dirty.as_ref())
					.is_none_or(|targets| published == targets.len()),
		"no coverage baseline published"
	);
	Ok(if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS })
}

enum Job<'a> {
	Discover(usize),
	Shard(usize, Arc<Target<'a>>, usize),
}

enum Completion<'a> {
	Discovered(usize, Result<Arc<Target<'a>>>),
	Shard(usize, Option<bool>),
}

// Only the coordinator admits work and reports results. A sliding window
// bounds both speculative targets and buffered output behind a slow test.
fn schedule<'a>(
	jobs: usize,
	roots: &[usize],
	discover: &(impl Fn(usize) -> Result<Target<'a>> + Sync),
	fail_fast: bool,
	mut report: impl FnMut(usize, Target<'a>, Instant) -> Result<()>,
) -> Result<()> {
	let (send, receive) = mpsc::channel::<Job>();
	let receive = Mutex::new(receive);
	let (done, events) = mpsc::channel();
	std::thread::scope(|scope| {
		for _ in 0..jobs {
			let done = done.clone();
			let receive = &receive;
			scope.spawn(move || {
				loop {
					let Ok(job) = receive.lock().unwrap().recv() else { break };
					let event = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match job {
						Job::Discover(i) => Completion::Discovered(i, discover(roots[i]).map(Arc::new)),
						Job::Shard(i, target, shard) => {
							let plan = target.plan.as_ref().unwrap().as_ref().unwrap();
							Completion::Shard(i, plan.execute(&target.launch, shard))
						}
					}));
					done.send((event, Instant::now())).unwrap();
				}
			});
		}
		let mut pending = BTreeMap::new();
		let mut active = BTreeMap::new();
		let mut next = 0;
		let mut first = 0;
		let mut running = 0;
		let mut end = roots.len();
		let mut abort = None;
		loop {
			while abort.is_none() && running < jobs {
				let job = if let Some((_, job)) = pending.pop_first() {
					job
				} else if next < end && next - first < jobs {
					next += 1;
					Job::Discover(next - 1)
				} else {
					break;
				};
				send.send(job).unwrap();
				running += 1;
			}
			if running == 0 {
				break;
			}
			running -= 1;
			let (event, finished) = events.recv().unwrap();
			let event = event.unwrap_or_else(|panic| std::panic::resume_unwind(panic));
			if abort.is_some() {
				continue;
			}
			let (index, outcome) = match event {
				Completion::Discovered(i, result) => {
					if i >= end {
						continue;
					}
					let mut count = 0;
					let success = result.as_ref().ok().and_then(|target| {
						let plan = target.plan.as_ref().ok()?;
						if let Some(plan) = plan {
							count = plan.len();
							// Give each discovered target a first shard before any second shard.
							pending.extend((0..count).map(|n| ((n, i), Job::Shard(i, target.clone(), n))));
						}
						Some(target.run.success())
					});
					active.insert(i, (result, count, finished));
					(i, success)
				}
				Completion::Shard(i, success) => {
					if i >= end {
						continue;
					}
					let (_, left, last) = active.get_mut(&i).unwrap();
					*left -= 1;
					*last = (*last).max(finished);
					(i, success)
				}
			};
			if outcome.is_none() {
				// A supervisor error (including cancellation) stops the whole
				// run. Drop queued work and let active children flush stderr.
				pending.clear();
				abort = Some(index);
				continue;
			}
			if fail_fast && outcome == Some(false) {
				// Drain in-flight jobs, but never launch another shard beyond
				// the earliest failed target. Finish the failed suite itself.
				end = end.min(index + 1);
				pending.retain(|&(_, i), _| i < end);
			}
			while first < end && active.get(&first).is_some_and(|(_, left, _)| *left == 0) {
				let (result, _, finished) = active.remove(&first).unwrap();
				report(
					roots[first],
					Arc::into_inner(result?).expect("all shards returned"),
					finished,
				)?;
				first += 1;
			}
		}
		drop(send);
		if let Some(i) = abort {
			let (result, _, finished) = active.remove(&i).unwrap();
			report(
				roots[i],
				Arc::into_inner(result?).expect("all shards drained"),
				finished,
			)?;
		}
		Ok(())
	})
}

struct Target<'a> {
	action: crate::explain::Action,
	header: String,
	run: batch::Run,
	stdout: Vec<u8>,
	launch: Launch<'a>,
	plan: Result<Option<batch::Plan>>,
}

impl<'a> Target<'a> {
	fn start(
		session: &'a Session,
		outputs: &'a Outputs,
		root: usize,
		args: &[String],
		options: &Options,
		mode: &affected::Mode,
	) -> Result<Self> {
		let unit = &session.graph.units[root];
		let doc = unit.mode == Mode::Doctest;
		let mut action = crate::explain::Action::test(session, root, doc);
		let mut header = String::new();
		let mut stdout = Vec::new();
		let mut run = batch::Run::default();
		let mut launch = prepare(session, outputs, root, args, options, &mut action, &mut header)?;
		let help = args.iter().any(|a| matches!(a.as_str(), "--help" | "-h"));
		let info = help || args.iter().any(|a| a == "--list");
		let selection = options.selection(session, unit);
		let plan = if !unit.target.harness && selection.active() {
			anyhow::bail!("cannot select individual tests in custom harness {}", unit.target.name)
		} else if doc || !unit.target.harness || help || info && !selection.active() {
			batch::whole(
				&launch,
				&launch.invocation.args,
				(!info).then_some(&unit.target.name),
				&mut stdout,
			)
			.map(|whole| {
				run = whole;
				None
			})
		} else {
			mode.prepare(session, outputs, root, &mut launch)?;
			batch::discover(&mut launch, session.jobs, &mut run, &mut stdout, &selection)
		};
		Ok(Self {
			action,
			header,
			run,
			stdout,
			launch,
			plan,
		})
	}

	fn report(mut self, session: &Session, finished: Instant, published: &mut usize) -> Result<batch::Run> {
		eprintln!("{}", self.header);
		let mut stderr = self.launch.stderr.into_inner().unwrap();
		stderr.rewind()?;
		io::copy(&mut stderr, &mut io::stderr().lock())?;
		io::stdout().write_all(&self.stdout)?;
		let result = self.plan.and_then(|plan| match plan {
			None => Ok(self.run),
			Some(plan) => plan.report(self.run, self.launch.coverage.as_ref(), published),
		});
		if let Ok(run) = &result {
			self.action.cpu(run.cpu);
		}
		self.action.finish_at(
			session,
			finished,
			if result.as_ref().is_ok_and(batch::Run::success) {
				Outcome::Bypassed
			} else {
				Outcome::Failed
			},
		);
		result
	}
}

struct Launch<'a> {
	coverage: Option<affected::Coverage<'a>>,
	stderr: Mutex<std::fs::File>,
	verdict: Option<verdict::Target<'a>>,
	runner: &'a [String],
	#[cfg(unix)]
	target_tmp: PathBuf,
	workspace: Option<&'a std::path::Path>,
	library: Option<tempfile::TempDir>,
	invocation: Invocation,
	environment: BTreeMap<OsString, OsString>,
	mounts: Option<&'a Mounts>,
	timeout: Duration,
	slow_timeout: Duration,
	retries: u32,
	label: String,
	adapted: bool,
}

impl Launch<'_> {
	fn command(&self, batch: &std::path::Path) -> Result<Command> {
		let mut command = if let Some((program, args)) = self.runner.split_first() {
			let mut cmd = Command::new(program);
			cmd.args(args).arg(&self.invocation.program);
			cmd
		} else if self.workspace.is_some() || self.library.is_some() {
			#[cfg(unix)]
			{
				let mut cmd = Command::new(env::current_exe()?);
				cmd.arg(native::HELPER)
					.arg(batch)
					.arg(&self.target_tmp)
					.arg(self.workspace.unwrap_or(std::path::Path::new("")))
					.arg(
						self.library
							.as_ref()
							.map(|dir| dir.path().join("preload"))
							.unwrap_or_default(),
					)
					.arg(&self.invocation.program);
				cmd
			}
			#[cfg(not(unix))]
			unreachable!()
		} else {
			Command::new(&self.invocation.program)
		};
		command
			.stderr(self.stderr.lock().unwrap().try_clone()?)
			.current_dir(&self.invocation.cwd)
			.env_clear()
			.envs(&self.environment);
		if self.workspace.is_some() {
			std::fs::create_dir(batch.join("tmp"))?;
			if self.library.is_some() {
				// Only the final exec may load the library and signal the witness.
				command.env_remove("LD_PRELOAD").env_remove("VANGO_TEST_LOADED_FD");
			}
		}
		Ok(command)
	}

	fn execute(
		&self,
		command: Command,
		batch: &std::path::Path,
		capture: Option<vango_cache::Capture<'_>>,
		trace: Option<vango_cache::TestTrace<'_>>,
	) -> Result<(vango_cache::Timed, Duration)> {
		let result = vango_cache::timed(command, self.mounts, self.timeout, capture, trace).with_context(|| {
			if self.runner.is_empty() {
				format!("running {}", self.invocation.program.display())
			} else {
				format!("launching test runner {:?}", self.runner)
			}
		})?;
		if self.library.is_some() && matches!(result.0,vango_cache::Timed::Exited(status) if status.success()) {
			anyhow::ensure!(
				std::fs::read(batch.join("loaded")).is_ok_and(|v| v == b"1"),
				"test did not load the deterministic preload, pass --real-time for static executables"
			);
		}
		Ok(result)
	}
}

fn prepare<'a>(
	session: &'a Session,
	outputs: &'a Outputs,
	root: usize,
	args: &[String],
	options: &Options,
	action: &mut crate::explain::Action,
	header: &mut String,
) -> Result<Launch<'a>> {
	let unit = &session.graph.units[root];
	let deps = views(session, outputs, unit);
	let doc = unit.mode == Mode::Doctest;
	let (invocation, mounts) = if doc {
		*header = format!("   Doc-tests {}", unit.target.name.replace('-', "_"));
		let mounts = outputs
			.mounts
			.as_ref()
			.filter(|_| crate::exec::mountable(session, unit));
		(
			rustc::doctest(session, &outputs.layouts, unit, &deps, args, mounts)?,
			mounts,
		)
	} else {
		let launch = outputs
			.tests
			.iter()
			.find(|l| l.unit == root)
			.context("the test has no executable")?;
		let exe = &launch.executable;
		let package = session.workspace.package(&unit.package);
		// Cargo's header: the path under the package, and `unittests` for a target that is not
		// itself a test or bench file. `bench/build/vango-parity.py` compares these lines.
		let package_dir = package.manifest_path.parent().context("manifest has no directory")?;
		let src = &unit.target.src_path;
		let kind = if unit
			.target
			.kind
			.iter()
			.any(|k| matches!(k, TargetKind::Test | TargetKind::Bench))
		{
			""
		} else {
			"unittests "
		};
		*header = format!(
			"     Running {kind}{} ({})",
			src.strip_prefix(package_dir).unwrap_or(src).display(),
			exe.display()
		);
		let mounts = if launch.mounted {
			Some(outputs.mounts.as_ref().context("missing test mounts")?)
		} else {
			None
		};
		let mut env = rustc::runtime_env(session, package, unit, &deps)?;
		if let Some(mounts) = mounts {
			rustc::mount_env(&mut env, mounts)?;
		}
		if let Some(id) = &launch.test_id {
			env.insert(link::TEST_ID.into(), id.clone());
		}
		(
			Invocation {
				program: mounts.map_or_else(|| exe.clone(), |m| m.guest(exe)),
				cwd: package_dir.to_owned(),
				args: args.to_vec(),
				env,
				removed: &[],
			},
			mounts,
		)
	};
	action.command(&session.trace, &invocation, vec![], if doc { &deps } else { &[] }, None)?;
	let platform = session.toolchain.platform(unit.kind);
	let runner = if doc {
		&[][..]
	} else {
		session.config.runner(&platform.triple, &platform.cfg)?
	};
	let native = !doc && runner.is_empty() && platform.triple == session.toolchain.host.triple;
	#[cfg(unix)]
	let library = if native {
		native::library(options.real_time || options.host)?
	} else {
		None
	};
	#[cfg(not(unix))]
	let library: Option<tempfile::TempDir> = None;
	let sandbox = native && cfg!(target_os = "linux") && !options.no_sandbox && !options.host;
	let verdict = if matches!(session.build, crate::Build::Ordinary)
		&& sandbox
		&& outputs.cache.enabled()
		&& let Some(lib) = &library
		&& vango_cache::Trace::probe().is_ok()
	{
		verdict::Target::new(session, outputs, root, lib.path())?
	} else {
		None
	};
	let mut environment: BTreeMap<_, _> = env::vars_os().collect();
	// Windows matches variable names without regard to case. Do not let
	// inherited Path overwrite the generated PATH when installing the map.
	#[cfg(windows)]
	environment.retain(|name, _| !name.as_encoded_bytes().eq_ignore_ascii_case(b"PATH"));
	environment.extend(
		invocation
			.env
			.iter()
			.map(|(k, v)| (OsString::from(k), OsString::from(v))),
	);
	for key in [
		"VANGO_SUMMARY_DIR",
		"VANGO_EVENTS",
		"VANGO_NATIVE_FORMAT",
		crate::mir::VM_ENV,
	] {
		environment.remove(std::ffi::OsStr::new(key));
	}
	environment.insert(
		library_path_var().into(),
		library_path(session, outputs, unit, &deps, mounts)?,
	);
	#[cfg(unix)]
	let target_tmp = mounts.map_or_else(
		|| outputs.layouts.host.tmp.clone(),
		|m| m.guest(&outputs.layouts.host.tmp),
	);
	#[cfg(unix)]
	{
		for key in ["VANGO_TEST_SEED", "VANGO_TEST_WARP", "VANGO_TEST_LOADED_FD"] {
			environment.remove(std::ffi::OsStr::new(key));
		}
		if sandbox {
			environment.retain(|key, _| !native::ephemeral(key));
			if let Some(mounts) = mounts {
				for key in ["PATH", "LD_LIBRARY_PATH"] {
					if let Some(value) = environment.get_mut(std::ffi::OsStr::new(key)) {
						*value = env::join_paths(env::split_paths(value).map(|path| mounts.guest(&path)))?;
					}
				}
			}
			for key in ["TMPDIR", "TEMP", "TMP", "HOME"] {
				environment.insert(key.into(), target_tmp.clone().into_os_string());
			}
			if library.is_some() {
				environment.insert("LD_PRELOAD".into(), target_tmp.join("preload").into_os_string());
				environment.insert("VANGO_TEST_LOADED_FD".into(), native::WITNESS.to_string().into());
			}
		}
	}
	Ok(Launch {
		coverage: None,
		stderr: Mutex::new(tempfile::tempfile()?),
		verdict,
		#[cfg(unix)]
		target_tmp,
		runner,
		library,
		workspace: sandbox.then_some(&session.workspace.root),
		invocation,
		mounts,
		timeout: options.timeout,
		slow_timeout: options.slow_timeout,
		retries: options.retries,
		label: unit.target.name.clone(),
		adapted: outputs
			.layouts
			.get(unit.kind)
			.adapters
			.contains_key(&unit.profile.panic),
		environment,
	})
}

fn order(unit: &Unit) -> u8 {
	let kind = &unit.target.kind;
	if unit.mode == Mode::Doctest {
		3
	} else if crate::unit::is_lib(&unit.target) {
		0
	} else if kind.contains(&TargetKind::Bin) {
		1
	} else {
		2
	}
}

fn views<'a>(session: &'a Session, outputs: &'a Outputs, unit: &'a Unit) -> Vec<DepView<'a>> {
	unit.deps
		.iter()
		.map(|dep| DepView {
			unit: &session.graph.units[dep.unit],
			built: &outputs.built[dep.unit],
			extern_name: dep.extern_name.as_deref(),
		})
		.collect()
}

fn library_path_var() -> &'static str {
	if cfg!(windows) {
		"PATH"
	} else if cfg!(target_os = "macos") {
		"DYLD_FALLBACK_LIBRARY_PATH"
	} else {
		"LD_LIBRARY_PATH"
	}
}

/// Native directories inside the target directory, the unhashed libraries the unit links, `deps/`, and
/// the toolchain's libraries, ahead of the caller's own search path.
fn library_path(
	session: &Session,
	outputs: &Outputs,
	unit: &Unit,
	deps: &[DepView],
	mounts: Option<&vango_cache::Mounts>,
) -> Result<OsString> {
	let layout = outputs.layouts.get(unit.kind);
	let target_root = &layout.root;
	let mut paths: Vec<PathBuf> = rustc::native_dirs(deps)
		.into_iter()
		.map(|dir| PathBuf::from(dir.split_once('=').map_or(dir.as_str(), |(_, path)| path)))
		.filter(|dir| dir.starts_with(target_root))
		.collect();
	paths.extend(rustc::dylib_dirs(deps).into_iter().map(PathBuf::from));
	paths.push(layout.deps.clone());
	if let Some(mounts) = mounts {
		for path in &mut paths {
			*path = mounts.guest(path);
		}
	}
	paths.push(
		session
			.toolchain
			.sysroot
			.join("lib/rustlib")
			.join(&session.toolchain.platform(unit.kind).triple)
			.join("lib"),
	);
	if let Some(existing) = env::var_os(library_path_var()) {
		paths.extend(env::split_paths(&existing));
	}
	Ok(env::join_paths(paths)?)
}

/// Cross owns both the toolchain in its image and the runner it configures.
/// Keep all Cargo arguments, including an argument named --cross after --.
pub fn cross(lints: &crate::Lints, fail_fast: bool) -> Result<ExitCode> {
	if !lints.no_clippy {
		eprintln!("vango: skipping clippy-driver for --cross");
	}
	let mut command = Command::new("cross");
	command.arg("test").env(
		"CARGO_BUILD_WARNINGS",
		if lints.allow_warnings { "warn" } else { "deny" },
	);
	if !fail_fast {
		command.arg("--no-fail-fast");
	}
	let mut cargo = true;
	for arg in env::args_os().skip(2) {
		if arg == "--" {
			cargo = false
		}
		if cargo
			&& matches!(
				arg.to_str(),
				Some(
					"--cross"
						| "--no-clippy"
						| "--allow-warnings"
						| "--fail-fast"
						| "--all-tests"
						| "--host"
						| "--no-cache"
						| "--no-sandbox"
						| "--real-time"
				)
			) {
			continue;
		}
		command.arg(arg);
	}
	let mut opts = env::var_os("CROSS_CONTAINER_OPTS").unwrap_or_default();
	if !opts
		.as_encoded_bytes()
		.split(u8::is_ascii_whitespace)
		.any(|word| word == b"--init")
	{
		if !opts.is_empty() {
			opts.push(" ")
		}
		opts.push("--init");
	}
	let status = command
		.env("CROSS_CONTAINER_OPTS", opts)
		.status()
		.context("running cross test")?;
	Ok(if status.success() {
		ExitCode::SUCCESS
	} else {
		ExitCode::FAILURE
	})
}

/// Launch programs with the caller's streams and clocks. Benchmarks run one at a time.
pub fn direct(session: &Session, outputs: Outputs, args: &[OsString]) -> Result<ExitCode> {
	let mut commands = Vec::new();
	for &root in &session.graph.roots {
		let unit = &session.graph.units[root];
		let platform = session.toolchain.platform(unit.kind);
		let runner = session.config.runner(&platform.triple, &platform.cfg)?;
		let exe = if unit.mode == Mode::Build {
			outputs
				.layouts
				.get(unit.kind)
				.published(unit)
				.join(platform.exe(&unit.target.name))
		} else {
			platform
				.find_exe(&outputs.built[root].files)
				.context("no benchmark executable")?
				.clone()
		};
		let mut cmd = if let Some((program, flags)) = runner.split_first() {
			let mut cmd = Command::new(program);
			cmd.args(flags).arg(&exe);
			cmd
		} else {
			Command::new(&exe)
		};
		let package = session.workspace.package(&unit.package);
		let deps = views(session, &outputs, unit);
		cmd.args(args)
			.envs(rustc::runtime_env(session, package, unit, &deps)?)
			.env(library_path_var(), library_path(session, &outputs, unit, &deps, None)?);
		if unit.mode == Mode::Test {
			cmd.current_dir(package.manifest_path.parent().context("missing package directory")?)
				.arg("--bench");
		}
		commands.push((cmd, exe));
	}
	// A program can invoke Vango recursively or stay alive across subsequent builds.
	drop(outputs);
	for (mut cmd, exe) in commands {
		let status = cmd.status().with_context(|| format!("running {}", exe.display()))?;
		if !status.success() {
			return Ok(status
				.code()
				.and_then(|code| u8::try_from(code).ok())
				.map_or(ExitCode::FAILURE, ExitCode::from));
		}
	}
	Ok(ExitCode::SUCCESS)
}
