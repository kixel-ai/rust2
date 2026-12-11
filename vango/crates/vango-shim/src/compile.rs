//! One rustc invocation: look its result up, restore it, or compile it and commit what it read and wrote.

use std::{
	collections::{BTreeMap, HashMap},
	env,
	ffi::OsString,
	fs,
	io::{self, Read, Write},
	path::{Path, PathBuf},
	process::{Command, ExitCode, Stdio},
	sync::Arc,
	thread,
	time::{Duration, SystemTime},
};

use vango_cache::{
	Artifact, CacheHit, Claim, Digest, Error, Hasher, InputSet, Mode, Observation, Output, Payload, Submission,
};

use crate::{
	cache::Cache,
	depfile, exit, link, replace,
	roots::Roots,
	rustc::{self, Call, Unit},
	state::State,
	which,
};

/// Bumped when the key or stored layout changes meaning.
const VERSION: &str = "vango-shim/1";

/// Environment rustc, a proc macro, or a linker driver may read without a dep-info record.
fn keyed_env(name: &str) -> bool {
	const EXACT: &[&str] = &[
		"OUT_DIR",
		"RUSTC_BOOTSTRAP",
		"SDKROOT",
		"LIBRARY_PATH",
		"LD_RUN_PATH",
		"COMPILER_PATH",
		"GCC_EXEC_PREFIX",
		"LIB",
		"LIBPATH",
		"LINK",
		"_LINK_",
		"ZERO_AR_DATE",
	];
	const NIX: &[&str] = &["FLAGS", "HARDENING", "RPATH", "WRAPPER", "BINTOOLS", "_CC"];
	EXACT.contains(&name)
		|| name.ends_with("_DEPLOYMENT_TARGET")
		|| name.starts_with("CLIPPY_")
		|| name.starts_with("__CARGO_")
		|| name.starts_with("CARGO") && name != "CARGO_MAKEFLAGS"
		|| name.starts_with("NIX_") && NIX.iter().any(|part| name.contains(part))
}

pub fn run(call: Call) -> ExitCode {
	let unit = match Unit::plan(&call.args) {
		Ok(unit) => unit,
		Err(_) => return replace(command(&call)),
	};
	// A workspace wrapper other than clippy may write files of its own, as rust2's drivers do, so only
	// clippy's results are known to be whole.
	if call.programs.len() > 1 && !stem_is(&call.programs[0], "clippy-driver") {
		return replace(command(&call));
	}
	match Session::new(call, unit) {
		Ok(session) => session.run(),
		Err((call, error)) => {
			eprintln!("vango-shim: compiling without the cache: {error}");
			replace(command(&call))
		}
	}
}

fn stem_is(program: &OsString, name: &str) -> bool {
	Path::new(program).file_stem().is_some_and(|stem| stem == name)
}

fn command(call: &Call) -> Command {
	let mut command = Command::new(&call.programs[0]);
	command.args(&call.programs[1..]).args(&call.args);
	command
}

/// Rewrites stored names and text between this invocation's paths and every other's.
#[derive(Clone)]
struct Resolver {
	roots: Arc<Roots>,
	state: Arc<State>,
}

impl Resolver {
	/// The current digest of an input name, `NotFound` when it no longer exists or names a root this
	/// invocation lacks.
	fn digest(&self, name: &str) -> io::Result<Digest> {
		if let Some(var) = name.strip_prefix("env:") {
			return Ok(env_digest(var));
		}
		let path = name
			.strip_prefix("file:")
			.filter(|path| self.roots.resolves(path.as_bytes()))
			.ok_or(io::ErrorKind::NotFound)?;
		let path = String::from_utf8(self.roots.expand(path.as_bytes())).expect("tokens expand to UTF-8");
		self.state.digest(Path::new(&path))
	}

	fn file_name(&self, path: &Path) -> Option<String> {
		Some(format!("file:{}", self.roots.normalize_str(path.to_str()?).ok()?))
	}
}

fn env_digest(name: &str) -> Digest {
	let mut hasher = Hasher::new();
	match env::var_os(name) {
		Some(value) => hasher.update(b"set\0").update(value.as_encoded_bytes()),
		None => hasher.update(b"unset"),
	};
	hasher.finalize()
}

struct Session {
	call: Call,
	unit: Unit,
	cwd: PathBuf,
	out_dir: PathBuf,
	target: String,
	resolver: Resolver,
	invocation: Digest,
	/// A crate from Cargo's home, which other worktrees compile identically.
	cold: bool,
}

type Refused = (Call, String);

impl Session {
	fn new(call: Call, unit: Unit) -> Result<Self, Refused> {
		match Self::prepare(&call, &unit) {
			Ok(parts) => {
				let (cwd, out_dir, target, resolver, invocation, cold) = parts;
				Ok(Self {
					call,
					unit,
					cwd,
					out_dir,
					target,
					resolver,
					invocation,
					cold,
				})
			}
			Err(error) => Err((call, error)),
		}
	}

	fn prepare(call: &Call, unit: &Unit) -> Result<(PathBuf, PathBuf, String, Resolver, Digest, bool), String> {
		let state = State::open().map_err(|error| format!("opening the shim's directory: {error}"))?;
		let cwd = env::current_dir().map_err(|error| format!("reading the working directory: {error}"))?;
		let out_dir = cwd.join(&unit.out_dir);
		let compiler = which(call.compiler()).map_err(|error| error.to_string())?;
		let printed = Command::new(&compiler)
			.args(["--print", "sysroot", "--print", "host-tuple"])
			.stderr(Stdio::inherit())
			.output()
			.map_err(|error| format!("asking {} for its sysroot: {error}", compiler.display()))?;
		let printed = String::from_utf8(printed.stdout).map_err(|_| "the compiler printed non-UTF-8")?;
		let (Some(sysroot), Some(host)) = ({
			let mut lines = printed.lines();
			(lines.next(), lines.next())
		}) else {
			return Err(format!("{} printed no sysroot and host", compiler.display()));
		};
		let sysroot = PathBuf::from(sysroot);
		let target = unit.target.clone().unwrap_or_else(|| host.to_owned());

		let mut key = Hasher::new();
		let mut field = |bytes: &[u8]| {
			key.update(&(bytes.len() as u64).to_le_bytes()).update(bytes);
		};
		field(VERSION.as_bytes());
		field(target.as_bytes());
		// The compiler's identity: every program Cargo chained, rustc's driver library, and the target's
		// standard library, by content.
		let mut identity = Vec::new();
		for program in &call.programs {
			identity.push(which(program).map_err(|error| error.to_string())?);
		}
		let libdir = sysroot.join(if cfg!(windows) { "bin" } else { "lib" });
		let target_libdir = unit
			.sysroot
			.as_ref()
			.map_or(&sysroot, |path| path)
			.join("lib/rustlib")
			.join(&target)
			.join("lib");
		for dir in [&libdir, &target_libdir] {
			let mut files: Vec<PathBuf> = fs::read_dir(dir)
				.map_err(|error| format!("listing {}: {error}", dir.display()))?
				.filter_map(|entry| entry.ok().map(|entry| entry.path()))
				.filter(|path| {
					let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
					dir == &target_libdir || name.contains("rustc_driver")
				})
				.filter(|path| path.is_file())
				.collect();
			files.sort();
			identity.extend(files);
		}
		for path in identity {
			let digest = state
				.digest(&path)
				.map_err(|error| format!("hashing {}: {error}", path.display()))?;
			field(path.file_name().map(|name| name.as_encoded_bytes()).unwrap_or_default());
			field(digest.as_bytes());
		}

		let target_dir = out_dir.ancestors().find(|dir| dir.join("CACHEDIR.TAG").is_file());
		let cargo_home = env::var_os("CARGO_HOME")
			.map(PathBuf::from)
			.or_else(|| env::home_dir().map(|home| home.join(".cargo")));
		let named = [
			("target", target_dir),
			("cwd", Some(cwd.as_path())),
			("cargo", cargo_home.as_deref()),
			("sysroot", Some(sysroot.as_path())),
		];
		for (name, path) in &named {
			field(name.as_bytes());
			field(&[u8::from(path.is_some())]);
		}
		let roots = Roots::new(named);
		let normalize = |text: &[u8]| {
			roots
				.normalize(text)
				.map_err(|_| "an argument already holds a path token")
		};
		for arg in &unit.args {
			field(&normalize(arg.as_bytes())?);
		}
		let mut vars: Vec<(String, OsString)> = env::vars_os()
			.filter_map(|(name, value)| Some((name.into_string().ok()?, value)))
			.filter(|(name, _)| keyed_env(name))
			.collect();
		vars.sort();
		for (name, value) in vars {
			field(name.as_bytes());
			field(&normalize(value.as_encoded_bytes())?);
		}
		let cold = env::var_os("CARGO_MANIFEST_DIR")
			.zip(cargo_home.as_ref())
			.is_some_and(|(dir, home)| Path::new(&dir).starts_with(home));
		Ok((
			cwd,
			out_dir,
			target,
			Resolver {
				roots: Arc::new(roots),
				state: Arc::new(state),
			},
			key.finalize(),
			cold,
		))
	}

	fn run(self) -> ExitCode {
		let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
			Ok(runtime) => runtime,
			Err(error) => {
				eprintln!("vango-shim: compiling without the cache: starting a runtime: {error}");
				return replace(command(&self.call));
			}
		};
		runtime.block_on(self.serve())
	}

	async fn serve(self) -> ExitCode {
		let cache = match Cache::discover() {
			Ok(cache) => cache,
			Err(error) => {
				warn(&error);
				return replace(command(&self.call));
			}
		};
		match self.find(&cache).await {
			Ok(Some(hit)) => match self.restore(hit).await {
				Ok(()) => return ExitCode::SUCCESS,
				Err(error) => warn(&error),
			},
			Ok(None) => {}
			Err(error) => warn(&error),
		}
		let claim = if self.cold {
			cache.claim(self.invocation).await.unwrap_or_else(|error| {
				warn(&error);
				None
			})
		} else {
			None
		};
		let producer = match claim {
			Some(Claim::Wait(waiter)) => {
				let resolver = self.resolver.clone();
				match waiter.wait(move |name| resolver.digest(name)).await {
					Ok(Some(hit)) => match self.restore(hit).await {
						Ok(()) => return ExitCode::SUCCESS,
						Err(error) => warn(&error),
					},
					Ok(None) => {}
					Err(error) => warn(&error),
				}
				None
			}
			Some(Claim::Produce(producer)) => Some(producer),
			None => None,
		};
		let compiled = match self.compile() {
			Ok(compiled) => compiled,
			Err(error) => {
				eprintln!("vango-shim: running {}: {error}", self.call.programs[0].display());
				return ExitCode::FAILURE;
			}
		};
		let code = exit(compiled.status);
		if !compiled.status.success() {
			return code;
		}
		let submission = match self.submission(compiled) {
			Ok(submission) => submission,
			// An uncacheable result, such as a link whose linker reports no inputs, still built.
			Err(_) => return code,
		};
		let committed = match producer {
			Some(producer) => producer.publish(submission).await,
			None => cache
				.commit(submission)
				.await
				.map(|_| vango_cache::CommitOutcome::Stored),
		};
		if let Err(error) = committed {
			warn(&error);
		}
		code
	}

	/// The first recent observation whose inputs this worktree still has, and its stored result.
	async fn find(&self, cache: &Cache) -> vango_cache::Result<Option<CacheHit>> {
		for set in cache.input_sets(self.invocation).await? {
			let resolver = self.resolver.clone();
			let candidate = set.clone();
			let matches =
				tokio::task::spawn_blocking(move || candidate.matches(|name| resolver.digest(name))).await??;
			if matches && let Some(hit) = cache.lookup(self.key(&set)).await? {
				return Ok(Some(hit));
			}
		}
		Ok(None)
	}

	fn key(&self, inputs: &InputSet) -> Digest {
		let mut hasher = Hasher::new();
		hasher.update(self.invocation.as_bytes());
		for (name, digest) in &inputs.0 {
			hasher
				.update(&(name.len() as u64).to_le_bytes())
				.update(name.as_bytes())
				.update(digest.as_bytes());
		}
		hasher.finalize()
	}

	async fn restore(&self, mut hit: CacheHit) -> vango_cache::Result<()> {
		let mut stdout = Vec::new();
		let mut stderr = Vec::new();
		let outputs = hit.result().outputs.clone();
		for (index, output) in outputs.iter().enumerate() {
			match &output.artifact {
				Artifact::File(name) => {
					let destination = self.out_dir.join(checked(name)?);
					if let Some(parent) = destination.parent() {
						fs::create_dir_all(parent)?;
					}
					if self.dep_info(name) {
						let text = hit.read(index, read_all).await?;
						if !self.resolver.roots.resolves(&text) {
							return Err(Error::Corrupt("stored dep-info names a root this invocation lacks"));
						}
						write_atomic(&destination, &self.resolver.roots.expand(&text))?;
					} else {
						hit.restore(index, destination).await?;
					}
				}
				Artifact::Stdout => stdout = self.resolver.roots.expand(&hit.read(index, read_all).await?),
				Artifact::Stderr => stderr = self.resolver.roots.expand(&hit.read(index, read_all).await?),
				Artifact::Diagnostics | Artifact::BuildDirectives => {
					return Err(Error::Corrupt("unexpected artifact in a rustc result"));
				}
			}
		}
		hit.finish(true).await?;
		io::stdout().write_all(&stdout)?;
		io::stderr().write_all(&stderr)?;
		Ok(())
	}

	fn dep_info(&self, name: &str) -> bool {
		name.strip_suffix(".d") == Some(&self.unit.stem)
	}

	fn compile(&self) -> io::Result<Compiled> {
		let before = snapshot(&self.out_dir, &self.unit)?;
		let mut command = command(&self.call);
		let report = match &self.unit.link {
			Some(linker) => {
				let linker = linker
					.clone()
					.unwrap_or_else(|| rustc::default_linker(&self.target).to_owned());
				let trampoline = self.resolver.state.trampoline(&linker)?;
				let report = tempfile::Builder::new()
					.prefix(".vango-link")
					.tempfile_in(&self.out_dir)?
					.into_temp_path();
				let mut arg = OsString::from("linker=");
				arg.push(&trampoline);
				command
					.arg("-C")
					.arg(arg)
					.env(link::LINKER, &linker)
					.env(link::REPORT, &report)
					.env(link::TARGET, &self.target);
				Some(report)
			}
			None => None,
		};
		let started = SystemTime::now();
		let mut child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
		let stdout = tee(child.stdout.take().expect("piped"), io::stdout());
		let stderr = tee(child.stderr.take().expect("piped"), io::stderr());
		let status = child.wait()?;
		let cpu = children_cpu();
		Ok(Compiled {
			status,
			stdout: stdout.join().expect("tee thread")?,
			stderr: stderr.join().expect("tee thread")?,
			cpu,
			started,
			before,
			report,
		})
	}

	/// The result and observed inputs, or why they cannot be cached.
	fn submission(&self, compiled: Compiled) -> Result<Submission, String> {
		let roots = &self.resolver.roots;
		let produced: Vec<String> = snapshot(&self.out_dir, &self.unit)
			.map_err(|error| error.to_string())?
			.into_iter()
			.filter(|(name, stamp)| compiled.before.get(name) != Some(stamp))
			.map(|(name, _)| name)
			.collect();
		let dep_info = produced
			.iter()
			.find(|name| self.dep_info(name))
			.ok_or("rustc wrote no dep-info")?;
		let dep_info_text = fs::read(self.out_dir.join(dep_info)).map_err(|error| error.to_string())?;
		let make = depfile::Make::parse(std::str::from_utf8(&dep_info_text).map_err(|_| "dep-info is not UTF-8")?);

		let mut paths: Vec<PathBuf> = make.inputs.iter().map(|input| self.cwd.join(input)).collect();
		paths.extend(self.unit.externs.iter().map(|path| self.cwd.join(path)));
		paths.extend(self.unit.statics.iter().map(|path| self.cwd.join(path)));
		if let Some(report) = &compiled.report {
			let text = fs::read_to_string(report).map_err(|error| format!("reading the link report: {error}"))?;
			let mut linked = false;
			for line in text.lines() {
				match serde_json::from_str(line).map_err(|error| error.to_string())? {
					link::Report::Inputs { linker, inputs } => {
						linked = true;
						paths.push(self.cwd.join(linker));
						for input in inputs {
							let input = self.cwd.join(input);
							// Rustc's own temporaries, gone once it links.
							if input.starts_with(&self.out_dir) && !input.exists() {
								continue;
							}
							paths.push(input);
						}
					}
					link::Report::Unsupported(reason) => return Err(reason),
				}
			}
			if !linked {
				return Err("the crate linked without the shim's linker".into());
			}
		}
		let outputs: Vec<PathBuf> = produced.iter().map(|name| self.out_dir.join(name)).collect();
		let mut inputs = BTreeMap::new();
		for path in paths {
			if outputs.contains(&path) {
				continue;
			}
			let modified = fs::metadata(&path)
				.and_then(|metadata| metadata.modified())
				.map_err(|error| format!("reading input {}: {error}", path.display()))?;
			if modified > compiled.started {
				return Err(format!("input {} changed during the compile", path.display()));
			}
			let name = self
				.resolver
				.file_name(&path)
				.ok_or("an input path is not UTF-8 or holds a token")?;
			let digest = self.resolver.digest(&name).map_err(|error| error.to_string())?;
			inputs.insert(name, digest);
		}
		for var in &make.env {
			inputs.insert(format!("env:{var}"), env_digest(var));
		}
		let inputs = InputSet(inputs);

		let mut submitted = Vec::new();
		for name in produced {
			let path = self.out_dir.join(&name);
			let payload = if self.dep_info(&name) {
				Payload::Bytes {
					data: roots
						.normalize(&dep_info_text)
						.map_err(|_| "dep-info holds a path token")?,
					mode: Mode::WRITABLE,
				}
			} else {
				Payload::File(path)
			};
			submitted.push(Output {
				artifact: Artifact::File(name),
				payload,
			});
		}
		for (artifact, bytes) in [
			(Artifact::Stdout, &compiled.stdout),
			(Artifact::Stderr, &compiled.stderr),
		] {
			if !bytes.is_empty() {
				submitted.push(Output {
					artifact,
					payload: Payload::Bytes {
						data: roots.normalize(bytes).map_err(|_| "output holds a path token")?,
						mode: Mode::WRITABLE,
					},
				});
			}
		}
		Ok(Submission {
			key: self.key(&inputs),
			observation: Some(Observation {
				invocation: self.invocation,
				inputs,
			}),
			cpu_time: compiled.cpu,
			outputs: submitted,
		})
	}
}

struct Compiled {
	status: std::process::ExitStatus,
	stdout: Vec<u8>,
	stderr: Vec<u8>,
	cpu: Duration,
	started: SystemTime,
	before: HashMap<String, Stamp>,
	report: Option<tempfile::TempPath>,
}

/// A file's identity and change time, which a rewrite changes.
#[derive(Debug, Eq, PartialEq)]
struct Stamp {
	len: u64,
	modified: Option<SystemTime>,
	#[cfg(unix)]
	inode: u64,
}

/// Every file under the output directory this unit could own, by relative path.
fn snapshot(dir: &Path, unit: &Unit) -> io::Result<HashMap<String, Stamp>> {
	let mut files = HashMap::new();
	let entries = match fs::read_dir(dir) {
		Ok(entries) => entries,
		// Rustc refuses a missing output directory itself.
		Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(files),
		Err(error) => return Err(error),
	};
	for entry in entries {
		let entry = entry?;
		let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
			continue;
		};
		if unit.owns(&name) {
			walk(&entry.path(), name, &mut files)?;
		}
	}
	Ok(files)
}

fn walk(path: &Path, name: String, files: &mut HashMap<String, Stamp>) -> io::Result<()> {
	let metadata = fs::symlink_metadata(path)?;
	if metadata.is_dir() {
		for entry in fs::read_dir(path)? {
			let entry = entry?;
			if let Some(child) = entry.file_name().to_str() {
				walk(&entry.path(), format!("{name}/{child}"), files)?;
			}
		}
	} else if metadata.is_file() {
		files.insert(
			name,
			Stamp {
				len: metadata.len(),
				modified: metadata.modified().ok(),
				#[cfg(unix)]
				inode: std::os::unix::fs::MetadataExt::ino(&metadata),
			},
		);
	}
	Ok(())
}

/// A stored output name, refused if it could escape the output directory.
fn checked(name: &str) -> vango_cache::Result<&str> {
	let path = Path::new(name);
	if path.is_absolute()
		|| path
			.components()
			.any(|part| !matches!(part, std::path::Component::Normal(_)))
	{
		return Err(Error::Corrupt("stored output name leaves the output directory"));
	}
	Ok(name)
}

fn read_all(reader: &mut dyn Read) -> io::Result<Vec<u8>> {
	let mut bytes = Vec::new();
	reader.read_to_end(&mut bytes)?;
	Ok(bytes)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
	let mut staged = tempfile::Builder::new()
		.prefix(".vango-")
		.tempfile_in(path.parent().unwrap_or(Path::new(".")))?;
	staged.write_all(bytes)?;
	staged.persist(path).map_err(|error| error.error)?;
	Ok(())
}

/// Copy a child's stream to ours as it arrives, so Cargo sees rustc's artifact notices live, and keep it.
fn tee(
	mut from: impl Read + Send + 'static,
	mut to: impl Write + Send + 'static,
) -> thread::JoinHandle<io::Result<Vec<u8>>> {
	thread::spawn(move || {
		let mut kept = Vec::new();
		let mut buffer = [0; 64 * 1024];
		loop {
			let count = from.read(&mut buffer)?;
			if count == 0 {
				return Ok(kept);
			}
			to.write_all(&buffer[..count])?;
			to.flush()?;
			kept.extend_from_slice(&buffer[..count]);
		}
	})
}

/// User plus system time of every waited-for child, which is only the compiler and what it ran.
#[cfg(unix)]
fn children_cpu() -> Duration {
	let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
	// SAFETY: getrusage writes a whole rusage into the buffer it is given.
	if unsafe { libc::getrusage(libc::RUSAGE_CHILDREN, usage.as_mut_ptr()) } != 0 {
		return Duration::ZERO;
	}
	// SAFETY: getrusage returned success, so it initialized the buffer.
	let usage = unsafe { usage.assume_init() };
	let time = |time: libc::timeval| Duration::new(time.tv_sec as u64, time.tv_usec as u32 * 1000);
	time(usage.ru_utime) + time(usage.ru_stime)
}

#[cfg(not(unix))]
fn children_cpu() -> Duration {
	Duration::ZERO
}

/// Report a cache failure the build survives by compiling. A busy daemon is routine.
fn warn(error: &Error) {
	if !matches!(error, Error::Busy) {
		eprintln!("vango-shim: compiling without the cache: {error}");
	}
}
