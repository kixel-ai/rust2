//! Build-script runs: the shim stands in for each build script it compiles, and serves its run from the
//! cache, restoring `OUT_DIR` and replaying its directives, or runs it and stores what it wrote.

use std::{
	collections::BTreeMap,
	env,
	ffi::OsString,
	fs, io,
	path::{Component, Path, PathBuf},
	process::{Command, ExitCode, Stdio},
	sync::Arc,
	time::SystemTime,
};

use vango_cache::{
	Artifact, CacheHit, Digest, Error, Hasher, Input, InputSet, Mode, Observation, Output, Payload, Reads, Submission,
	Trace,
};

use crate::{
	cache::Cache,
	cc, compile, exit,
	native::{self, Action, Env, Found},
	replace,
	rustc::{Keying, Unit},
	state::State,
};

/// Bumped when the key or stored layout changes meaning.
const VERSION: &str = "vango-shim-script/10";

/// Native tool settings affect a script even when it omits rerun-if-env-changed.
pub fn native_env(name: &str) -> bool {
	cc::keyed_env(name).is_some()
		|| [
			"CC",
			"CXX",
			"AR",
			"CFLAGS",
			"CXXFLAGS",
			"ARFLAGS",
			"CL",
			"_CL_",
			"DEPENDENCIES_OUTPUT",
			"SUNPRO_DEPENDENCIES",
			"PKG_CONFIG",
			"PKG_CONFIG_PATH",
			"PKG_CONFIG_LIBDIR",
			"PKG_CONFIG_SYSROOT_DIR",
		]
		.iter()
		.any(|var| {
			name == *var
				|| name.strip_prefix(var).is_some_and(|rest| rest.starts_with('_'))
				|| name
					.strip_suffix(var)
					.is_some_and(|prefix| matches!(prefix, "HOST_" | "TARGET_"))
		})
}

/// The suffix of the build script's own binary, which the trampoline in its place runs.
const REAL: &str = "real";

fn is_build_output(output: &Path) -> bool {
	let legacy = output
		.parent()
		.and_then(Path::file_name)
		.is_some_and(|name| name == "build");
	let current = output.file_name().is_some_and(|name| name == "out")
		&& output
			.parent()
			.and_then(Path::parent)
			.and_then(Path::parent)
			.and_then(Path::file_name)
			.is_some_and(|name| name == "build");
	legacy || current
}

/// Whether a compile builds a build script: Cargo names its crate `build_script_*` and puts its output under `build`.
pub fn builds_script(unit: &Unit) -> bool {
	unit.link.is_some() && unit.stem.starts_with("build_script_") && is_build_output(&unit.out_dir)
}

/// After a build script compiled or restored, move its binary aside and put a trampoline that runs this
/// executable in its place, so Cargo runs the shim.
pub fn install(unit: &Unit, code: ExitCode) -> ExitCode {
	if code != ExitCode::SUCCESS || !builds_script(unit) {
		return code;
	}
	let binary = unit.out_dir.join(format!("{}{}", unit.stem, env::consts::EXE_SUFFIX));
	let real = real(&binary);
	let placed = fs::rename(&binary, &real).and_then(|()| {
		env::current_exe()
			.and_then(|exe| place(&exe, &binary))
			.inspect_err(|_| {
				let _ = fs::remove_file(&binary);
				let _ = fs::rename(&real, &binary);
			})
	});
	if let Err(error) = placed {
		crate::telemetry::incomplete();
		eprintln!("vango-shim: running {} uncached: {error}", unit.stem);
	}
	code
}

fn real(binary: &Path) -> PathBuf {
	let mut name = binary.as_os_str().to_os_string();
	name.push(".");
	name.push(REAL);
	PathBuf::from(name)
}

/// The trampoline is a file of its own, written now: Cargo calls a script's compile stale when a build
/// dependency's output is newer than the script's binary, which a link would give the shim's older mtime.
/// On Unix it is a script whose `#!` line names the shim and this marker, so the kernel runs the shim with
/// the path Cargo ran and no shell rewrites the environment: dash drops variables such as
/// `CC_x86_64-unknown-linux-gnu`, whose names are not shell identifiers.
#[cfg(unix)]
fn place(exe: &Path, path: &Path) -> io::Result<()> {
	use std::os::unix::fs::OpenOptionsExt;
	let line = [
		b"#!",
		exe.as_os_str().as_encoded_bytes(),
		b" ",
		MARKER.as_bytes(),
		b"\n",
	]
	.concat();
	// The kernel ends the interpreter at whitespace and reads only the line's first bytes.
	if exe.as_os_str().as_encoded_bytes().iter().any(u8::is_ascii_whitespace) || line.len() > SHEBANG {
		return Err(io::Error::other(format!(
			"the shim's path {} holds whitespace or is too long for a `#!` line",
			exe.display()
		)));
	}
	let mut file = fs::OpenOptions::new()
		.write(true)
		.create_new(true)
		.mode(0o755)
		.open(path)?;
	io::Write::write_all(&mut file, &line)
}

/// The bytes of a `#!` line Linux reads (`BINPRM_BUF_SIZE`); macOS reads 512.
#[cfg(unix)]
const SHEBANG: usize = 256;

/// On Windows, which starts only an executable, it is a copy of the shim, written rather than copied whole:
/// `CopyFile` keeps the shim's mtime, and a precise `SystemTime::now()` set in its place can run ahead of
/// the coarser clock NTFS stamps Cargo's own files with.
#[cfg(windows)]
fn place(exe: &Path, path: &Path) -> io::Result<()> {
	let mut file = fs::OpenOptions::new().write(true).create_new(true).open(path)?;
	io::copy(&mut fs::File::open(exe)?, &mut file).map(drop)
}

/// What a Unix trampoline's `#!` line passes the shim, before the kernel adds the path Cargo ran.
const MARKER: &str = "--vango-build-script";

/// The build script this process stands in for: Cargo runs it by its `build-script-*` name, or the
/// compile's own, in the directory that holds the moved binary. A Unix trampoline passes that path after
/// `MARKER`; a Windows one is this executable, run by it.
pub fn invoked(args: &[OsString]) -> Option<PathBuf> {
	let path = match args {
		[path] => Path::new(path),
		[_, marker, path] if marker == MARKER => Path::new(path),
		_ => return None,
	};
	let name = path.file_name()?.to_str()?;
	if !(name.starts_with("build-script-") || name.starts_with("build_script_")) {
		return None;
	}
	let mut found = fs::read_dir(path.parent()?).ok()?.filter_map(|entry| {
		let path = entry.ok()?.path();
		let name = path.file_name()?.to_str()?;
		(name.starts_with("build_script_") && path.extension().is_some_and(|ext| ext == REAL)).then_some(path)
	});
	let real = found.next()?;
	found.next().is_none().then_some(real)
}

/// How the key hashes a variable Cargo gives a build script, or `None` for one it leaves to the script's
/// own `rerun-if-env-changed` lines.
fn keyed_env(name: &str) -> Option<Keying> {
	if name == "CARGO_MAKEFLAGS" {
		// The jobserver's descriptors, which differ every build.
		None
	} else if name.starts_with("CARGO")
		|| name.starts_with("DEP_")
		|| name.starts_with("RUSTC")
		|| matches!(name, "OUT_DIR" | "PATH" | "RUSTDOC")
	{
		Some(Keying::Located)
	} else if native_env(name) || matches!(name, "TARGET" | "HOST" | "PROFILE" | "OPT_LEVEL" | "DEBUG") {
		Some(Keying::Embedded)
	} else {
		None
	}
}

pub fn run(real: PathBuf) -> ExitCode {
	let (given, interposed, chose) = environments(env::vars_os().collect());
	let uncached = || replace(command(&real, &interposed));
	let fresh = given
		.get(&OsString::from("OUT_DIR"))
		.and_then(|dir| fs::read_dir(dir).ok())
		.is_some_and(|mut entries| entries.next().is_none());
	// A script rerun against its last run's `OUT_DIR` may build on what it left there, which the cache
	// cannot restore, so only a run from an empty one is served or stored.
	if !fresh {
		return uncached();
	}
	// The run is keyed on the variables as the build gave them, so a `rerun-if-env-changed=CC` sees the
	// compiler chosen, not the trampoline standing in for it.
	let action = match Action::new(given) {
		Ok(action) => Arc::new(action),
		Err(error) => {
			eprintln!("vango-shim: running the build script uncached: {error}");
			return uncached();
		}
	};
	let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
		Ok(runtime) => runtime,
		Err(error) => {
			eprintln!("vango-shim: running the build script uncached: starting a runtime: {error}");
			return uncached();
		}
	};
	let jobs = tokio::task::LocalSet::new();
	let serving = serve(action, real, interposed, chose);
	#[cfg(target_os = "linux")]
	{
		// Compiler groups do not receive the terminal's signals. Drop the local tasks
		// to kill and reap their groups even if the script's blocking wait is still live.
		let result = runtime.block_on(async {
			tokio::select! {
				biased;
				signal = termination(libc::SIGINT) => signal,
				signal = termination(libc::SIGTERM) => signal,
				signal = termination(libc::SIGHUP) => signal,
				code = jobs.run_until(serving) => return Ok(code),
			}
			.map(|signal| ExitCode::from(128 + signal as u8))
		});
		drop(jobs);
		runtime.shutdown_background();
		result.unwrap_or_else(|error| {
			eprintln!("vango-shim: installing compiler cancellation: {error}");
			ExitCode::FAILURE
		})
	}
	#[cfg(not(target_os = "linux"))]
	jobs.block_on(&runtime, serving)
}

#[cfg(target_os = "linux")]
async fn termination(number: libc::c_int) -> io::Result<libc::c_int> {
	use tokio::signal::unix::{SignalKind, signal};
	// Preserve ignored dispositions from nohup and background shells across exec.
	let mut action = std::mem::MaybeUninit::uninit();
	// SAFETY: a null new action queries the disposition and initializes action on success.
	if unsafe { libc::sigaction(number, std::ptr::null(), action.as_mut_ptr()) } != 0 {
		return Err(io::Error::last_os_error());
	}
	// SAFETY: sigaction succeeded above.
	if unsafe { action.assume_init().sa_sigaction } == libc::SIG_IGN {
		return std::future::pending().await;
	}
	signal(SignalKind::from_raw(number))?.recv().await;
	Ok(number)
}

/// The environment as the build gave it, the one the script runs in, its compilers interposed, and the
/// variables that chose them. A compiler variable an outer build script's run pointed at a trampoline, as a
/// nested `cargo` inherits, maps back to the command it stands for.
fn environments(mut given: Env) -> (Env, Env, Vec<String>) {
	given.remove(std::ffi::OsStr::new(cc::BROKER));
	given.remove(std::ffi::OsStr::new(cc::REPORT));
	given.remove(std::ffi::OsStr::new(cc::ROOTS));
	given.remove(std::ffi::OsStr::new(cc::SOCKET));
	let compilers: BTreeMap<String, String> = given
		.remove(&OsString::from(cc::COMPILERS))
		.and_then(|json| serde_json::from_str(json.to_str()?).ok())
		.unwrap_or_default();
	for value in given.values_mut() {
		if let Some(command) = value.to_str().and_then(|value| compilers.get(value)) {
			*value = command.into();
		}
	}
	let mut interposed = given.clone();
	let chose = interpose(&mut interposed).unwrap_or_else(|error| {
		crate::telemetry::incomplete();
		eprintln!("vango: compiling C uncached: {error}");
		interposed = given.clone();
		Vec::new()
	});
	(given, interposed, chose)
}

fn command(real: &Path, env: &Env) -> Command {
	let mut command = Command::new(real);
	command.env_clear().envs(env);
	command
}

async fn serve(action: Arc<Action>, real: PathBuf, env: Env, chose: Vec<String>) -> ExitCode {
	let cache = match Cache::discover() {
		Ok(cache) => Arc::new(cache),
		Err(error) => {
			compile::warn(&error);
			return replace(command(&real, &env));
		}
	};
	let invocation = match invocation(&action, &real) {
		Ok(invocation) => invocation,
		Err(error) => {
			eprintln!("vango-shim: running the build script uncached: {error}");
			return replace(command(&real, &env));
		}
	};
	let producer = match native::find(&action, &cache, invocation, action.cold()).await {
		Found::Hit(hit) => match restore(&action, hit).await {
			Ok(()) => return ExitCode::SUCCESS,
			Err(error) => {
				compile::lookup_error(&error);
				None
			}
		},
		Found::Miss(producer) => producer,
	};
	let run = command(&real, &env);
	let script = Script { action, env, chose };
	let ran = match script
		.execute(run, Some(cache.clone()), invocation, io::stdout(), io::stderr())
		.await
	{
		Ok(ran) => ran,
		Err(error) => {
			eprintln!("vango-shim: running {}: {error}", real.display());
			return ExitCode::FAILURE;
		}
	};
	if ran.trace.unavailable() {
		crate::telemetry::miss(vango_cache::telemetry::Miss::TraceUnavailable);
	}
	if ran.trace.incomplete() {
		crate::telemetry::incomplete();
	}
	if let Reuse::Shared(submission) = ran.reuse {
		native::store(&cache, producer, submission, "the build script").await;
	}
	exit(ran.output.status)
}

/// A script owns its environment and observation roots, even when other scripts run concurrently.
#[derive(Clone)]
pub struct Script {
	action: Arc<Action>,
	env: Env,
	chose: Vec<String>,
}

/// The local result and the optional replayable observation of a script.
pub struct Finished {
	pub output: std::process::Output,
	pub cpu: std::time::Duration,
	pub reuse: Reuse,
	pub trace: TraceStatus,
}

/// The evidence available after a successful build script.
pub enum Reuse {
	Unsafe,
	Local(InputSet),
	Shared(Submission),
}

/// Coverage of a script's read observations.
pub enum TraceStatus {
	Complete,
	Unsupported,
	Failed,
}

impl TraceStatus {
	pub fn unavailable(&self) -> bool {
		!matches!(self, Self::Complete)
	}

	pub fn incomplete(&self) -> bool {
		matches!(self, Self::Failed)
	}
}

impl Script {
	/// Prepare a script in a scheduler that owns the workspace and the target layout.
	pub fn scheduled(cwd: &Path, workspace: &Path, target: &Path, sysroot: &Path, env: Env) -> io::Result<Self> {
		let (given, env, chose) = environments(env);
		let mut roots = native::ScriptRoots::discover(&given, cwd).map_err(io::Error::other)?;
		roots.target = Some(target.to_owned());
		roots.workspace = Some(workspace.to_owned());
		roots.sysroot = Some(sysroot.to_owned());
		let action = Action::at(given, cwd.to_owned(), roots).map_err(io::Error::other)?;
		Ok(Self {
			action: Arc::new(action),
			env,
			chose,
		})
	}

	/// Resolve an observed script or compiler input in this checkout.
	pub fn digest(&self, name: &str) -> io::Result<Digest> {
		self.action.digest(name)
	}

	/// Roots shared by script stdout, C compiler reports and stored input names.
	pub fn roots(&self) -> &crate::Roots {
		&self.action.roots
	}

	/// Configure jobserver inheritance after setting the per-command environment.
	pub fn run(
		&self,
		program: &Path,
		cache: Option<Arc<Cache>>,
		invocation: Digest,
		runtime: &tokio::runtime::Runtime,
		configure: impl FnOnce(&mut Command),
	) -> io::Result<Finished> {
		let mut run = command(program, if cache.is_some() { &self.env } else { &self.action.env });
		run.current_dir(&self.action.cwd).stdin(Stdio::null());
		configure(&mut run);
		tokio::task::LocalSet::new().block_on(runtime, self.execute(run, cache, invocation, io::sink(), io::sink()))
	}

	async fn execute(
		&self,
		mut run: Command,
		cache: Option<Arc<Cache>>,
		invocation: Digest,
		stdout_sink: impl io::Write + Send + 'static,
		stderr_sink: impl io::Write + Send + 'static,
	) -> io::Result<Finished> {
		let action = &self.action;
		let report = if let Some(cache) = &cache {
			let report = tempfile::Builder::new()
				.prefix(".vango-script")
				.tempfile_in(action.state.dir())?
				.into_temp_path();
			run.env(cc::REPORT, &report)
				.env(cc::ROOTS, serde_json::to_string(&*action.script)?)
				.env(cc::SOCKET, cache.endpoint.path());
			Some(report)
		} else {
			None
		};
		#[cfg(target_os = "linux")]
		let broker = match (cache, self.env.get(std::ffi::OsStr::new(cc::COMPILERS))) {
			(Some(cache), Some(compilers)) => match Broker::bind(&mut run, compilers) {
				Ok(broker) => Some((broker, cache)),
				Err(error) => {
					eprintln!("vango: running the build script without the compiler broker: {error}");
					None
				}
			},
			_ => None,
		};
		crate::telemetry::executing();
		let started = SystemTime::now();
		run.stdout(Stdio::piped()).stderr(Stdio::piped());
		// A hit rechecks the stored inputs regardless of how the producer learned them.
		let spawned = match action.state.probe_trace() {
			Ok(()) => Trace::spawn(run).map(|(child, trace)| (child, Ok(trace))),
			Err(error) => run.spawn().map(|child| (child.into(), Err(error))),
		};
		let wait = move || {
			spawned.and_then(|(mut child, trace)| {
				let stdout = compile::tee(child.stdout.take().expect("piped"), stdout_sink);
				let stderr = compile::tee(child.stderr.take().expect("piped"), stderr_sink);
				let (status, cpu) = child.wait()?;
				Ok((
					status,
					cpu,
					stdout.join().expect("tee thread")?,
					stderr.join().expect("tee thread")?,
					trace.map(Trace::finish),
				))
			})
		};
		#[cfg(target_os = "linux")]
		let (ran, brokered, publish) = match broker {
			Some((broker, cache)) => {
				let mut wait = tokio::task::spawn_blocking(wait);
				let mut jobs = tokio::task::JoinSet::new();
				let mut result = loop {
					tokio::select! {
						result = &mut wait => break result.expect("script wait"),
						accepted = broker.listener.accept() => {
							let (socket, _) = accepted.expect("accepting compiler");
							let action = action.clone();
							let cache = cache.clone();
							let compilers = broker.compilers.clone();
							jobs.spawn_local(async move { cc::handle(socket, action, cache, &compilers).await });
						}
					}
				};
				drop(broker);
				// Each client receives the result before its upload. Keep the runtime alive for all stores.
				let brokered = !jobs.is_empty();
				let mut publish = true;
				while let Some(job) = jobs.join_next().await {
					match job.expect("compiler broker") {
						Ok(outcome) => {
							let executed = match outcome {
								cc::Outcome::Reported(cpu) => cpu,
								cc::Outcome::Uncacheable(cpu) => {
									// Never depend on a client writing its report after an untraced assembly.
									publish = false;
									cpu
								}
							};
							// The script's wait includes local children, but broker children are ours.
							if let Ok((_, cpu, ..)) = &mut result {
								*cpu += executed;
							}
						}
						Err(error) => {
							crate::telemetry::incomplete();
							eprintln!("vango: serving compiler: {error}");
							publish = false;
						}
					}
				}
				// Cancellation and untraced assembly leave the script status intact but
				// preclude publication even with explicit rerun directives.
				(result, brokered, publish)
			}
			None => (wait(), false, true),
		};
		#[cfg(not(target_os = "linux"))]
		let (ran, brokered, publish) = (wait(), false, true);
		let (status, cpu, stdout, stderr, reads) = ran?;
		let output = std::process::Output { status, stdout, stderr };
		let mut finished = Finished {
			output,
			cpu,
			reuse: Reuse::Unsafe,
			trace: TraceStatus::Complete,
		};
		if !status.success() || !publish {
			return Ok(finished);
		}
		// A failed supervisor lost observations, including possible external writes.
		let reads = match reads {
			Ok(Ok(reads)) => Ok(reads),
			Ok(Err(error)) => {
				finished.trace = TraceStatus::Failed;
				eprintln!("vango: not caching the build script: tracing the run: {error}");
				return Ok(finished);
			}
			Err(error)
				if error.kind() != io::ErrorKind::Unsupported
					&& Directives::parse(&String::from_utf8_lossy(&finished.output.stdout))
						.changed
						.is_empty() =>
			{
				finished.trace = TraceStatus::Failed;
				eprintln!("vango: not caching the build script: tracing the run: {error}");
				return Ok(finished);
			}
			Err(unavailable) => Err(unavailable),
		};
		let observed = Run {
			action,
			started,
			stdout: &finished.output.stdout,
			stderr: &finished.output.stderr,
			report: report.as_deref(),
			chose: &self.chose,
			reads,
		};
		match observed.submission(invocation, cpu, brokered) {
			Ok(reuse) => {
				if matches!(reuse, Reuse::Local(_)) {
					finished.trace = TraceStatus::Unsupported;
				}
				finished.reuse = reuse;
			}
			Err(error) => eprintln!("vango: not caching the build script {}: {error}", action.cwd.display()),
		}
		Ok(finished)
	}
}

/// The key before the run's inputs are known: the script's binary, the package's place, and the variables
/// Cargo gives every build script, with root paths as tokens.
fn invocation(action: &Action, real: &Path) -> Result<Digest, String> {
	let mut key = Hasher::new();
	let mut field = |bytes: &[u8]| {
		key.update(&(bytes.len() as u64).to_le_bytes()).update(bytes);
	};
	field(VERSION.as_bytes());
	#[cfg(target_os = "linux")]
	field(&cc::umask()?.to_le_bytes());
	let binary = action
		.state
		.digest(real)
		.map_err(|error| format!("hashing {}: {error}", real.display()))?;
	field(binary.as_bytes());
	let normalize = |bytes: &[u8]| {
		action
			.roots
			.normalize(bytes)
			.map_err(|_| "a variable already holds a path token".to_owned())
	};
	field(&normalize(action.cwd.as_os_str().as_encoded_bytes())?);
	for (name, value) in &action.env {
		let Some(keying) = name.to_str().and_then(keyed_env) else {
			continue;
		};
		field(name.as_encoded_bytes());
		match keying {
			Keying::Located => field(&normalize(value.as_encoded_bytes())?),
			Keying::Embedded => field(value.as_encoded_bytes()),
		}
	}
	Ok(key.finalize())
}

/// Recreate empty OUT_DIR subdirectories and recover the portable directives.
pub fn directives(root: &Path, bytes: &[u8]) -> vango_cache::Result<Vec<u8>> {
	let (stdout, dirs): (String, Vec<String>) =
		serde_json::from_slice(bytes).map_err(|_| Error::Corrupt("invalid script output"))?;
	for dir in dirs {
		fs::create_dir_all(root.join(compile::checked(&dir)?))?;
	}
	Ok(stdout.into_bytes())
}

async fn restore(action: &Action, mut hit: CacheHit) -> vango_cache::Result<()> {
	let out_dir = action
		.cwd
		.join(action.var("OUT_DIR").ok_or(Error::Invalid("OUT_DIR is not set"))?);
	let mut stdout = Vec::new();
	let mut stderr = Vec::new();
	let outputs = hit.result().outputs.clone();
	for (index, output) in outputs.iter().enumerate() {
		let text = |text: Vec<u8>| {
			if action.roots.resolves(&text) {
				Ok(action.roots.expand(&text))
			} else {
				Err(Error::Corrupt(
					"a stored build script output names a root this run lacks",
				))
			}
		};
		match &output.artifact {
			Artifact::File(name) => {
				let destination = out_dir.join(compile::checked(name)?);
				if let Some(parent) = destination.parent() {
					fs::create_dir_all(parent)?;
				}
				hit.restore(index, destination).await?;
			}
			Artifact::BuildDirectives => {
				stdout = text(directives(&out_dir, &hit.read(index, compile::read_all).await?)?)?
			}
			Artifact::Stderr => stderr = text(hit.read(index, compile::read_all).await?)?,
			Artifact::Stdout | Artifact::Diagnostics => {
				return Err(Error::Corrupt("unexpected artifact in a build script result"));
			}
		}
	}
	let source = hit.source;
	hit.finish(true).await?;
	io::Write::write_all(&mut io::stdout(), &stdout)?;
	io::Write::write_all(&mut io::stderr(), &stderr)?;
	crate::telemetry::hit(source);
	Ok(())
}

/// A finished run, as the shim saw it.
struct Run<'a> {
	action: &'a Action,
	started: SystemTime,
	stdout: &'a [u8],
	stderr: &'a [u8],
	report: Option<&'a Path>,
	/// The variables `interpose` read to choose the compilers, which a script other than `cc` may not name.
	chose: &'a [String],
	/// What the run touched, or why tracing was unavailable.
	reads: io::Result<Reads>,
}

impl Run<'_> {
	/// Check the trace, native reports, outputs and input stability before permitting reuse.
	fn submission(&self, invocation: Digest, cpu: std::time::Duration, brokered: bool) -> Result<Reuse, String> {
		let action = self.action;
		let directives = Directives::parse(std::str::from_utf8(self.stdout).map_err(|_| "stdout is not UTF-8")?);
		let out_dir = action.cwd.join(action.var("OUT_DIR").ok_or("OUT_DIR is not set")?);
		let mut inputs = BTreeMap::new();
		let undeclared = directives.changed.is_empty();
		// Without the daemon Vango runs the original compiler directly. No report can
		// distinguish a script that ran a driver from one that only read its declared files.
		let mut needs_trace = self.report.is_none();
		let mut paths = Vec::new();
		let mut vars = directives.env;
		vars.extend_from_slice(self.chose);
		let mut tied = Vec::new();
		for path in &directives.changed {
			let path = action.cwd.join(path);
			// Cargo reruns a script whose `rerun-if-changed` path is missing on every build.
			if !path.exists() {
				return Ok(Reuse::Unsafe);
			}
			paths.push(path);
		}
		let report = self
			.report
			.map(fs::read_to_string)
			.transpose()
			.map_err(|error| format!("reading the C compiles' report: {error}"))?
			.unwrap_or_default();
		for line in report.lines() {
			match serde_json::from_str(line).map_err(|error| error.to_string())? {
				cc::Report::Read { files, env, roots } => {
					paths.extend(files.into_iter().map(|path| action.cwd.join(path)));
					// Cargo puts target directories on PATH on Windows. The invocation
					// already keys it with those roots normalized, as the C compile does.
					vars.extend(env.into_iter().filter(|name| name != "PATH"));
					tied.extend(roots);
				}
				cc::Report::Trace { env } => {
					needs_trace = true;
					vars.extend(env.into_iter().filter(|name| name != "PATH"));
				}
				cc::Report::Unsupported(_) => return Ok(Reuse::Unsafe),
			}
		}

		// Cargo directives omit driver configuration, failed lookups and assembler inputs.
		let portable = match &self.reads {
			Ok(reads) => {
				let Some(portable) = self.traced(reads, &out_dir, &mut inputs, undeclared || needs_trace)? else {
					return Ok(Reuse::Unsafe);
				};
				portable && !(undeclared && brokered)
			}
			Err(_) if needs_trace => return Ok(Reuse::Unsafe),
			Err(_) => !undeclared,
		};
		if !portable {
			// Native depfiles add headers outside the package but omit missing probes.
			let digest = action
				.observe("package:", Some(self.started))
				.map_err(|error| error.to_string())?;
			inputs.insert("package:".into(), digest);
		}
		let (files, empty) = native::outputs(&out_dir)?;
		// Every translation unit reports its whole include tree.
		paths.sort_unstable();
		paths.dedup();
		vars.sort_unstable();
		vars.dedup();
		tied.sort_unstable();
		tied.dedup();
		for path in paths {
			if path.starts_with(&out_dir) && !path.components().any(|part| part == Component::ParentDir) {
				continue;
			}
			let name = action
				.file_name(&path)
				.ok_or("an input path is not UTF-8 or holds a token")?;
			let digest = action
				.observe(&name, Some(self.started))
				.map_err(|error| format!("hashing input {}: {error}", path.display()))?;
			inputs.insert(name, digest);
		}
		for var in vars {
			inputs.insert(format!("env:{var}"), action.env_digest(&var));
		}
		action
			.tie(tied.iter().map(String::as_str), &mut inputs)
			.map_err(|error| error.to_string())?;
		let mut outputs = Vec::new();
		for name in files {
			let path = out_dir.join(&name);
			let bytes = fs::read(&path).map_err(|error| format!("reading {}: {error}", path.display()))?;
			action
				.embedded(&bytes, &mut inputs)
				.map_err(|error| error.to_string())?;
			outputs.push(Output {
				artifact: Artifact::File(name),
				payload: Payload::File(path),
			});
		}
		let stdout = action
			.roots
			.normalize_str(std::str::from_utf8(self.stdout).map_err(|_| "stdout is not UTF-8")?)
			.map_err(|_| "output holds a path token")?;
		action
			.embedded(stdout.as_bytes(), &mut inputs)
			.map_err(|error| error.to_string())?;
		outputs.push(Output {
			artifact: Artifact::BuildDirectives,
			payload: Payload::Bytes {
				data: serde_json::to_vec(&(stdout, empty)).map_err(|error| error.to_string())?,
				mode: Mode::WRITABLE,
			},
		});
		if !self.stderr.is_empty() {
			outputs.push(Output {
				artifact: Artifact::Stderr,
				payload: Payload::Bytes {
					data: action
						.roots
						.normalize(self.stderr)
						.map_err(|_| "output holds a path token")?,
					mode: Mode::WRITABLE,
				},
			});
		}
		let inputs = InputSet(inputs);
		if !portable {
			return Ok(Reuse::Local(inputs));
		}
		Ok(Reuse::Shared(Submission {
			local_only: false,
			key: native::key(invocation, &inputs),
			observation: Some(Observation { invocation, inputs }),
			cpu_time: cpu,
			outputs,
		}))
	}
}

impl Run<'_> {
	/// Add what a traced run read to its inputs, leaving out what it wrote to `OUT_DIR` and the shim's own
	/// files its C compiles touched. None means even a local stamp would be unsafe.
	fn traced(
		&self,
		reads: &Reads,
		out_dir: &Path,
		inputs: &mut BTreeMap<String, Digest>,
		collect: bool,
	) -> Result<Option<bool>, String> {
		let action = self.action;
		// A traced path may name a directory through a symlink this spelling resolves, or the reverse.
		let mut untracked = vec![out_dir.to_path_buf(), action.state.dir().to_path_buf()];
		untracked.extend(
			untracked
				.iter()
				.filter_map(|dir| dir.canonicalize().ok())
				.collect::<Vec<_>>(),
		);
		// A traced path keeps its `..` components, which may leave the directory it starts with.
		let inside = |path: &Path| {
			!path.components().any(|part| part == Component::ParentDir)
				&& untracked.iter().any(|dir| path.starts_with(dir))
		};
		let mut portable = true;
		let mut settings = Vec::new();
		let observations = if collect {
			reads.checked_inputs(inside, |path| {
				if native::kernel_setting(path) {
					settings.push(format!("kernel:{}", path.display()));
				} else if path != Path::new("/dev/tty") && path != Path::new("/dev/null") {
					return false;
				}
				portable = false;
				true
			})
		} else {
			reads.check_mutations(inside)
		};
		let Ok(observed) = observations else {
			return Ok(None);
		};
		for name in settings {
			let digest = action.digest(&name).map_err(|error| error.to_string())?;
			inputs.insert(name, digest);
		}
		for input in observed {
			// A file's content or a directory's entries that changed during the run may not be what it read.
			if let Input::File(path) | Input::Listing(path) = &input {
				let modified = fs::metadata(path)
					.and_then(|metadata| metadata.modified())
					.map_err(|error| format!("reading input {}: {error}", path.display()))?;
				if modified >= self.started {
					return Err(format!("input {} changed during the run", path.display()));
				}
			}
			let name = action
				.traced_name(&input)
				.ok_or_else(|| format!("traced input {} is not UTF-8 or holds a token", input.path().display()))?;
			let digest = action
				.digest(&name)
				.map_err(|error| format!("hashing input {}: {error}", input.path().display()))?;
			inputs.insert(name, digest);
		}
		Ok(Some(portable))
	}
}

/// What a script's directives say it read.
#[derive(Debug, Default, Eq, PartialEq)]
struct Directives {
	changed: Vec<PathBuf>,
	env: Vec<String>,
}

impl Directives {
	fn parse(stdout: &str) -> Self {
		let mut directives = Self::default();
		for line in stdout.lines() {
			let Some(rest) = line.strip_prefix("cargo::").or_else(|| line.strip_prefix("cargo:")) else {
				continue;
			};
			let Some((key, value)) = rest.split_once('=') else {
				continue;
			};
			match key {
				"rerun-if-changed" => directives.changed.push(PathBuf::from(value)),
				"rerun-if-env-changed" => directives.env.push(value.to_owned()),
				_ => {}
			}
		}
		directives
	}
}

/// Point the variables `cc` and other build tools read for the C and C++ compilers at trampolines that run
/// the shim in its compiler mode, which runs the compiler they chose, wrapper and all. Returns the
/// variables it read beyond those the run's key holds.
fn interpose(env: &mut Env) -> Result<Vec<String>, String> {
	let get = |env: &Env, name: &str| {
		env.get(&OsString::from(name))
			.and_then(|value| value.to_str())
			.map(str::trim)
			.filter(|value| !value.is_empty())
			.map(str::to_owned)
	};
	let (Some(host), Some(target)) = (get(env, "HOST"), get(env, "TARGET")) else {
		return Ok(Vec::new());
	};
	// `cc` prefers clang over its default for linker-plugin LTO, which a trampoline would hide.
	let lto = get(env, "CARGO_ENCODED_RUSTFLAGS").is_some_and(|flags| flags.contains("linker-plugin-lto"));
	let state = State::open().map_err(|error| format!("opening the shim's directory: {error}"))?;
	let mut compilers = BTreeMap::new();
	let mut read = Vec::new();
	for (tool, default) in [("CC", "cc"), ("CXX", "c++")] {
		// `cc`'s lookup order for each triple: the triple's variables, then the kind's, then the bare one
		// for the target alone.
		let triples = if host == target {
			vec![(&host, "HOST", true)]
		} else {
			vec![(&host, "HOST", false), (&target, "TARGET", true)]
		};
		for (triple, kind, bare) in triples {
			let mut names = vec![
				format!("{tool}_{triple}"),
				format!("{tool}_{}", triple.replace(['-', '.'], "_")),
				format!("{kind}_{tool}"),
			];
			if bare {
				names.push(tool.to_owned());
			}
			read.extend(names.iter().cloned());
			let last = names.last().expect("a name per triple").clone();
			let (var, chosen) = match names.iter().find_map(|name| Some((name.clone(), get(env, name)?))) {
				Some(set) => set,
				// A default goes in the last variable `cc` looks at, so `cc` still looks at, and names in its
				// `rerun-if-env-changed` lines, every one before it: Cargo reruns the script when one is set.
				None if kind == "HOST" && !lto => match default_compiler(triple, env, &mut read) {
					Some(DefaultCompiler::Gnu) => (last, default.to_owned()),
					Some(DefaultCompiler::Msvc) => (last, "cl.exe".to_owned()),
					None => continue,
				},
				None => continue,
			};
			let Some(name) = chosen.split_whitespace().rfind(|word| !word.starts_with('-')) else {
				continue;
			};
			let trampoline = state
				.trampoline(name)
				.map_err(|error| format!("placing the {name} trampoline: {error}"))?;
			let trampoline = trampoline
				.into_os_string()
				.into_string()
				.map_err(|_| "the shim's directory is not UTF-8")?;
			// Two choices of one name would share a trampoline, so the second stays as it was.
			if compilers.get(&trampoline).is_some_and(|other| *other != chosen) {
				continue;
			}
			env.insert(var.into(), trampoline.clone().into());
			compilers.insert(trampoline, chosen);
		}
	}
	if !compilers.is_empty() {
		let json = serde_json::to_string(&compilers).expect("a map serializes");
		env.insert(cc::COMPILERS.into(), json.into());
	}
	Ok(read)
}

/// The compiler `cc` picks for a native build with no variable set, where the shim knows it.
#[derive(Debug, Eq, PartialEq)]
enum DefaultCompiler {
	/// `cc` and `c++` on `PATH`.
	Gnu,
	/// `cl.exe` on `PATH`, which `cc` takes as is inside a Visual Studio developer shell for its own
	/// architecture. Elsewhere `cc` finds Visual Studio and sets the compiler's environment itself, which a
	/// trampoline would hide.
	Msvc,
}

/// Adds the variables it reads to `read`; the run's key holds `PATH` already.
fn default_compiler(triple: &str, env: &Env, read: &mut Vec<String>) -> Option<DefaultCompiler> {
	if ["-linux-gnu", "-linux-musl", "-apple-darwin"]
		.iter()
		.any(|os| triple.contains(os))
	{
		return Some(DefaultCompiler::Gnu);
	}
	let mut var = |name: &str| {
		read.push(name.to_owned());
		env.get(&OsString::from(name))
	};
	let arch = native::msvc_arch(triple)?;
	let developer_shell = triple.ends_with("-msvc")
		&& var("VCINSTALLDIR").is_some()
		&& var("VSCMD_ARG_TGT_ARCH").is_some_and(|target| target == arch);
	let on_path = env
		.get(&OsString::from("PATH"))
		.is_some_and(|path| env::split_paths(path).any(|dir| dir.join("cl.exe").exists()));
	(developer_shell && on_path).then_some(DefaultCompiler::Msvc)
}

#[cfg(test)]
mod test;

#[cfg(target_os = "linux")]
struct Broker {
	listener: tokio::net::UnixListener,
	_dir: tempfile::TempDir,
	compilers: Arc<BTreeMap<String, String>>,
}

#[cfg(target_os = "linux")]
impl Broker {
	fn bind(run: &mut Command, compilers: &std::ffi::OsStr) -> io::Result<Self> {
		use std::os::unix::fs::PermissionsExt;
		let dir = tempfile::Builder::new()
			.permissions(fs::Permissions::from_mode(0o700))
			.tempdir()?;
		let compilers = Arc::new(serde_json::from_slice(compilers.as_encoded_bytes())?);
		let path = dir.path().join("cc");
		let listener = tokio::net::UnixListener::bind(&path)?;
		run.env(cc::BROKER, path);
		Ok(Self {
			listener,
			_dir: dir,
			compilers,
		})
	}
}
