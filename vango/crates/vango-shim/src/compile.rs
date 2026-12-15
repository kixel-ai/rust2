//! One rustc or rustdoc invocation: look its result up, restore it, or run it and commit what it read and
//! wrote.

mod seed;
mod translate;

use std::{
	collections::{BTreeMap, HashMap},
	env,
	ffi::{OsStr, OsString},
	fs,
	io::{self, Read, Write},
	path::{Path, PathBuf},
	process::{Command, ExitCode, Stdio},
	sync::Arc,
	thread,
	time::{Duration, SystemTime},
};

use vango_cache::telemetry::Lookup;
use vango_cache::{
	Artifact, CacheHit, Claim, CommitOutcome, Depfile, Digest, Error, Escaping, Hasher, Input, InputSet, Mode,
	Observation, Output, Payload, Reads, Submission, Trace,
};

use crate::{
	background::{self, Background},
	cache::Cache,
	exit, link, native, replace,
	roots::Roots,
	rustc::{self, Call, Keying, Tool, Unit},
	rustdoc::Html,
	script,
	state::State,
	which,
};

/// Bumped when the key or stored layout changes meaning.
const VERSION: &str = "vango-shim/6";

/// How the key hashes an environment variable rustc, a proc macro, or, for a crate that `links`, a linker
/// driver may read without a dep-info record, or `None` for one it ignores.
fn keyed_env(name: &str, links: bool) -> Option<Keying> {
	const COMPILER: &[&str] = &["RUSTC_BOOTSTRAP", "SDKROOT"];
	// Cargo's own variables locate the package and its outputs. The linker driver's, such as `LD_RUN_PATH`
	// or `NIX_LDFLAGS`, can reach the output as an rpath, so they key as written, but only where a linker
	// runs: a dev shell's per-checkout flags would otherwise split every library crate by worktree.
	let located = name == "OUT_DIR"
		|| name.starts_with("CLIPPY_")
		|| name.starts_with("__CARGO_")
		|| name.starts_with("CARGO") && name != "CARGO_MAKEFLAGS";
	let embedded =
		COMPILER.contains(&name) || name.ends_with("_DEPLOYMENT_TARGET") || links && vango_cache::linker_var(name);
	if located {
		Some(Keying::Located)
	} else if embedded {
		Some(Keying::Embedded)
	} else {
		None
	}
}

/// Only suppress known compiler queries. Some print modes, including link-args and
/// native-static-libs, run the compiler and can write artifacts.
fn query(args: &[OsString]) -> bool {
	let mut args = args.iter();
	while let Some(arg) = args.next() {
		let Some(arg) = arg.to_str() else { continue };
		if matches!(arg, "-V" | "-vV" | "--version" | "-h" | "--help") || rustc::split(arg, "--explain").is_some() {
			return true;
		}
		if let Some(value) = rustc::split(arg, "--print") {
			let value = value.or_else(|| args.next()?.to_str());
			if let Some(mode) = value.and_then(|value| value.split('=').next())
				&& !matches!(mode, "link-args" | "native-static-libs")
			{
				return true;
			}
		}
	}
	false
}

pub fn run(call: Call) -> ExitCode {
	let build_out = env::var_os("OUT_DIR").map(PathBuf::from);
	let unit = match Unit::plan(&call.args, build_out.as_deref()) {
		Ok(unit) => unit,
		Err(_) => {
			// Cargo asks for the compiler version and target information before scheduling units.
			if query(&call.args) {
				crate::telemetry::probe();
			}
			return replace(command(&call));
		}
	};
	// A workspace wrapper other than clippy may write files of its own, as rust2's drivers do, so only
	// clippy's results are known to be whole.
	if call.programs.len() > 1 && !stem_is(&call.programs[0], "clippy-driver") {
		return replace(command(&call));
	}
	cached(&call, &unit)
}

/// Serve a planned unit from the cache, or run it and store its result.
pub fn cached(call: &Call, unit: &Unit) -> ExitCode {
	// Re-exec on Windows before probing rustc or hashing the toolchain. Unix can fork after
	// planning, so an unsupported invocation needs no extra process.
	#[cfg(windows)]
	let background = background::split();
	let session = match Session::new(call, unit) {
		Ok(session) => session,
		Err(Uncached::Unsupported) => return uncached(call, unit),
		Err(Uncached::Failed(error)) => {
			eprintln!("vango-shim: compiling without the cache: {error}");
			return uncached(call, unit);
		}
	};
	#[cfg(unix)]
	let background = background::split();
	match background {
		Ok(background) => session.run(background),
		Err(error) => {
			eprintln!("vango-shim: compiling without the cache: starting its uploader: {error}");
			session.uncached()
		}
	}
}

/// Run a unit without the cache. A build script still gets its trampoline, so its run and the C compiles
/// it starts are served even where its own compile is not.
fn uncached(call: &Call, unit: &Unit) -> ExitCode {
	crate::telemetry::bypass();
	if !script::builds_script(unit) {
		return replace(command(call));
	}
	let code = match command(call).status() {
		Ok(status) => exit(status),
		Err(error) => {
			eprintln!("vango-shim: running {}: {error}", call.programs[0].display());
			return ExitCode::FAILURE;
		}
	};
	script::install(unit, code)
}

/// Why a unit compiles without the cache.
enum Uncached {
	/// The shim cannot observe this unit whole, which is routine.
	Unsupported,
	/// The shim failed, which the build survives but its user should hear about.
	Failed(String),
}

impl From<String> for Uncached {
	fn from(error: String) -> Self {
		Self::Failed(error)
	}
}

impl From<&str> for Uncached {
	fn from(error: &str) -> Self {
		Self::Failed(error.to_owned())
	}
}

fn stem_is(program: &OsString, name: &str) -> bool {
	Path::new(program).file_stem().is_some_and(|stem| stem == name)
}

pub fn command(call: &Call) -> Command {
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
	/// The current digest of an input name, `NotFound` when it no longer exists as the kind it names or
	/// names a root this invocation lacks.
	fn digest(&self, name: &str) -> io::Result<Digest> {
		if let Some(var) = name.strip_prefix("env:") {
			return Ok(env_digest(env::var_os(var).as_deref()));
		}
		let (kind, path) = name
			.split_once(':')
			.filter(|(_, path)| self.roots.resolves(path.as_bytes()))
			.ok_or(io::ErrorKind::NotFound)?;
		let path = String::from_utf8(self.roots.expand(path.as_bytes())).expect("tokens expand to UTF-8");
		let path = Path::new(&path);
		traced_digest(&self.state, kind, path)
	}

	/// The name of a path input of a kind `digest` knows.
	fn name(&self, kind: &str, path: &Path) -> Option<String> {
		Some(format!("{kind}:{}", self.roots.normalize_str(path.to_str()?).ok()?))
	}
}

/// The current digest of a traced input of `kind`, `NotFound` when it no longer exists as that kind.
pub fn traced_digest(state: &State, kind: &str, path: &Path) -> io::Result<Digest> {
	match kind {
		"file" => state.digest(path),
		"link" => match fs::read_link(path) {
			Ok(target) => Ok(Hasher::new()
				.update(b"link")
				.update(target.as_os_str().as_encoded_bytes())
				.finalize()),
			Err(error) if error.kind() == io::ErrorKind::InvalidInput => Ok(marker(b"plain")),
			Err(error) if absent(&error) => Ok(marker(b"missing")),
			Err(error) => Err(error),
		},
		"dir" => match fs::metadata(path) {
			Ok(metadata) if metadata.is_dir() => Ok(marker(b"dir")),
			Ok(_) => Err(io::ErrorKind::NotFound.into()),
			Err(error) => Err(missing(error)),
		},
		"list" => {
			let mut names = Vec::new();
			for entry in fs::read_dir(path).map_err(missing)? {
				names.push(entry?.file_name());
			}
			names.sort();
			let mut hasher = Hasher::new();
			for name in names {
				let name = name.as_encoded_bytes();
				hasher.update(&(name.len() as u64).to_le_bytes()).update(name);
			}
			Ok(hasher.finalize())
		}
		"absent" => match fs::metadata(path) {
			Ok(_) => Ok(marker(b"present")),
			Err(error) if absent(&error) => Ok(marker(b"absent")),
			Err(error) => Err(error),
		},
		_ => Err(io::ErrorKind::NotFound.into()),
	}
}

/// A traced input's kind, as `traced_digest` names it, and its path.
pub fn traced_kind(input: &Input) -> (&'static str, &Path) {
	match input {
		Input::File(path) => ("file", path),
		Input::Directory(path) => ("dir", path),
		Input::Listing(path) => ("list", path),
		Input::Absent(path) => ("absent", path),
	}
}

/// The digest a path input of a kind without content keys by.
fn marker(state: &[u8]) -> Digest {
	Hasher::new().update(state).finalize()
}

/// Whether a lookup failed because the path does not exist, including through a component that is a file.
fn absent(error: &io::Error) -> bool {
	matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory)
}

/// A lookup error, as `NotFound` when the path does not exist, which rules out only one observation.
fn missing(error: io::Error) -> io::Error {
	if absent(&error) {
		io::ErrorKind::NotFound.into()
	} else {
		error
	}
}

/// An `env:` input's digest, from the variable's value or its absence.
pub fn env_digest(value: Option<&OsStr>) -> Digest {
	let mut hasher = Hasher::new();
	match value {
		Some(value) => hasher.update(b"set\0").update(value.as_encoded_bytes()),
		None => hasher.update(b"unset"),
	};
	hasher.finalize()
}

/// What a compiler probe memo records about its executable.
#[derive(serde::Deserialize, serde::Serialize)]
enum Probe {
	/// A rustup proxy, which can select a different toolchain in every working directory, so each
	/// compile probes it again.
	Proxy,
	/// An executable inside the toolchain it reported, whose probe holds until the executable changes.
	Direct { sysroot: PathBuf, host: String },
}

/// The compiler's sysroot and host. The memo is locked, so a cold wave of compiles probes a direct
/// toolchain once, and learns a proxy is one, which it then probes without waiting.
fn toolchain(state: &State, probe: &Path) -> io::Result<(PathBuf, String)> {
	let executable = probe.canonicalize()?;
	let run = || {
		let output = Command::new(probe)
			.args(["--print", "sysroot", "--print", "host-tuple"])
			.stderr(Stdio::inherit())
			.output()?;
		if !output.status.success() {
			return Err(io::Error::other(format!("compiler exited with {}", output.status)));
		}
		let printed = String::from_utf8(output.stdout).map_err(io::Error::other)?;
		let mut lines = printed.lines();
		let (Some(sysroot), Some(host)) = (lines.next(), lines.next()) else {
			return Err(io::Error::other("compiler printed no sysroot and host"));
		};
		Ok((PathBuf::from(sysroot), host.to_owned()))
	};
	let memo = state.tool_memo(
		"toolchain",
		std::slice::from_ref(&executable),
		probe.as_os_str().as_encoded_bytes(),
	)?;
	let Some(memo) = memo else { return run() };
	let mut probed = None;
	let bytes = memo.get(|| {
		let (sysroot, host) = run()?;
		let memo = if executable.starts_with(sysroot.canonicalize()?) {
			Probe::Direct {
				sysroot: sysroot.clone(),
				host: host.clone(),
			}
		} else {
			Probe::Proxy
		};
		probed = Some((sysroot, host));
		Ok(serde_json::to_vec(&memo)?)
	})?;
	if let Some(probed) = probed {
		return Ok(probed);
	}
	match serde_json::from_slice(&bytes)? {
		Probe::Proxy => run(),
		Probe::Direct { sysroot, host } => Ok((sysroot, host)),
	}
}

/// The aggregate contains only filenames and content hashes. Directory and file stamps
/// decide whether to reuse it locally and never enter the portable action key.
fn library_identity(state: &State, libdir: PathBuf, target: PathBuf, context: &[u8]) -> io::Result<Vec<u8>> {
	let mut paths = vec![libdir, target];
	for index in 0..2 {
		let start = paths.len();
		for entry in fs::read_dir(&paths[index])? {
			let entry = entry?;
			if index == 0 && !entry.file_name().to_string_lossy().contains("rustc_driver") {
				continue;
			}
			let path = entry.path();
			if path.is_file() {
				paths.push(path);
			}
		}
		paths[start..].sort();
	}
	let compute = || {
		let mut bytes = Vec::new();
		for (path, digest) in paths[2..].iter().zip(digest_all(state, &paths[2..])?) {
			for field in [
				path.file_name().unwrap_or_default().as_encoded_bytes(),
				digest.as_bytes(),
			] {
				bytes.extend_from_slice(&(field.len() as u64).to_le_bytes());
				bytes.extend_from_slice(field);
			}
		}
		Ok(bytes)
	};
	match state.tool_memo("libraries", &paths, context)? {
		Some(memo) => memo.get(compute),
		None => compute(),
	}
}

/// Hash files on every core. A toolchain's libraries run to hundreds of megabytes, which the first
/// compiles after a toolchain change wait for, and the largest alone takes a fraction of the total.
fn digest_all(state: &State, paths: &[PathBuf]) -> io::Result<Vec<Digest>> {
	let threads = thread::available_parallelism().map_or(1, usize::from).min(paths.len());
	let next = std::sync::atomic::AtomicUsize::new(0);
	let mut digests: Vec<_> = thread::scope(|scope| {
		let workers: Vec<_> = (0..threads)
			.map(|_| {
				scope.spawn(|| {
					let mut done = Vec::new();
					loop {
						let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
						let Some(path) = paths.get(index) else { return Ok(done) };
						done.push((index, state.digest(path)?));
					}
				})
			})
			.collect();
		workers
			.into_iter()
			.map(|worker| worker.join().expect("hashing thread"))
			.collect::<io::Result<Vec<_>>>()
	})?
	.into_iter()
	.flatten()
	.collect();
	digests.sort_by_key(|(index, _)| *index);
	Ok(digests.into_iter().map(|(_, digest)| digest).collect())
}

struct Session<'a> {
	call: &'a Call,
	unit: &'a Unit,
	cwd: PathBuf,
	out_dir: PathBuf,
	html: Option<Html>,
	target: String,
	resolver: Resolver,
	invocation: Digest,
	incremental: Option<seed::Incremental>,
	/// A crate from Cargo's home, which other worktrees compile identically.
	cold: bool,
	/// The checkout directory rustc probes on the way to Cargo's target directory.
	output_parent: Option<PathBuf>,
	/// The trampoline rustc links through and the real linker it runs, when the crate links.
	linker: Option<(PathBuf, PathBuf)>,
	/// `--remap-path-prefix` for the worktree, so outputs another worktree restores embed no path into
	/// this one.
	remap: Option<OsString>,
	/// Whether the compile runs traced, adding its undeclared reads to the inputs.
	traced: bool,
	/// Directories whose files the key already covers or that change no output: the sysroots, the
	/// shim's own directory, the incremental directory, and rustc's crate search directories, whose
	/// crates `--extern` and the hashes in their metadata pin, and where Cargo's pipelining still writes
	/// a dependency's rlib while its dependents compile against its rmeta.
	untracked: Vec<PathBuf>,
}

impl<'a> Session<'a> {
	fn new(call: &'a Call, unit: &'a Unit) -> Result<Self, Uncached> {
		let state = State::open().map_err(|error| format!("opening the shim's directory: {error}"))?;
		let cwd = env::current_dir().map_err(|error| format!("reading the working directory: {error}"))?;
		let out_dir = cwd.join(&unit.out_dir);
		let compiler = which(call.compiler()).map_err(|error| error.to_string())?;
		// Rustdoc prints no sysroot, so the rustc beside it, which a rustup proxy resolves alike, does.
		let probe = match unit.tool {
			Tool::Rustc => compiler.clone(),
			Tool::RustdocJson | Tool::RustdocHtml => {
				compiler.with_file_name(format!("rustc{}", env::consts::EXE_SUFFIX))
			}
		};
		let (sysroot, host) = toolchain(&state, &probe)
			.map_err(|error| format!("asking {} for its sysroot: {error}", probe.display()))?;
		let target = unit.target.clone().unwrap_or_else(|| host.clone());
		// The linker this build would run, which the key names so a `PATH` that now selects another
		// toolchain misses. On MSVC, without a developer shell rustc may discover a different linker and
		// library search path through Visual Studio's registry entries.
		let linker = match &unit.link {
			None => None,
			Some(_)
				if target.ends_with("-msvc")
					&& !crate::native::msvc_arch(&target)
						.is_some_and(|arch| env::var_os("VSCMD_ARG_TGT_ARCH").is_some_and(|value| value == arch)) =>
			{
				return Err(Uncached::Unsupported);
			}
			Some(linker) => {
				let name = match linker {
					Some(linker) => linker.as_str(),
					None => vango_cache::default_linker(&target).ok_or(Uncached::Unsupported)?,
				};
				// A linker that is not there fails the same in rustc, which says so in its own words.
				let tools = unit
					.sysroot
					.as_ref()
					.map_or(&sysroot, |path| path)
					.join("lib/rustlib")
					.join(host)
					.join("bin");
				let path = vango_cache::which_in(name.as_ref(), &[tools]).map_err(|_| Uncached::Unsupported)?;
				if target.ends_with("-msvc") && linker.is_none() && !path.with_file_name("cl.exe").is_file() {
					// Git for Windows also ships a link.exe, unrelated to Visual Studio.
					return Err(Uncached::Unsupported);
				}
				let trampoline = state
					.trampoline(name)
					.map_err(|error| format!("placing the linker trampoline: {error}"))?;
				Some((trampoline, path))
			}
		};

		let mut key = Hasher::new();
		let mut field = |bytes: &[u8]| {
			key.update(&(bytes.len() as u64).to_le_bytes()).update(bytes);
		};
		field(VERSION.as_bytes());
		if unit.tool == Tool::RustdocHtml {
			field(b"rustdoc-html/3");
		}
		if target.contains("-apple-") || target.ends_with("-windows-msvc") {
			field(b"relative-debug-paths");
		}
		if unit.proc_macro && target.contains("-apple-") {
			field(b"relocatable-proc-macro");
		}
		// An untraced result may have read a file the key never names, so it never serves a traced compile.
		// Where a filter cannot install, such as under another tracer, compiles run untraced.
		let traced = Trace::probe()
			.inspect_err(|error| {
				if error.kind() != io::ErrorKind::Unsupported {
					crate::telemetry::incomplete();
				}
			})
			.is_ok();
		field(if traced { b"traced" } else { b"untraced" });
		field(target.as_bytes());
		if linker.is_some() && target.ends_with("-msvc") {
			// A new library earlier in LIB can shadow a previously selected one.
			let lib = env::var_os("LIB").ok_or(Uncached::Unsupported)?;
			let mut dirs = env::split_paths(&lib)
				.filter(|dir| !dir.as_os_str().is_empty())
				.peekable();
			if dirs.peek().is_none() {
				return Err(Uncached::Unsupported);
			}
			for dir in dirs {
				if !dir.is_absolute() {
					return Err(Uncached::Unsupported);
				}
				field(dir.as_os_str().as_encoded_bytes());
				if !dir.try_exists().map_err(|error| error.to_string())? {
					field(b"absent");
					continue;
				}
				field(b"present");
				for name in crate::native::files(&dir)? {
					field(name.as_bytes());
					field(
						state
							.digest(&dir.join(name))
							.map_err(|error| error.to_string())?
							.as_bytes(),
					);
				}
			}
		}
		// The compiler's identity: every program Cargo chained, rustc's driver library, and the target's
		// standard library, by content, then the linker's. A rustup proxy is not the toolchain's rustdoc,
		// which holds rustdoc itself, so that keys too.
		// Keep the existing length-prefixed key bytes, so memo hits and misses share cache entries.
		let mut programs = Vec::new();
		for program in &call.programs {
			programs.push(which(program).map_err(|error| error.to_string())?);
		}
		if unit.tool != Tool::Rustc {
			let rustdoc = sysroot.join("bin").join(compiler.file_name().unwrap_or_default());
			if rustdoc.is_file() {
				programs.push(rustdoc);
			}
		}
		let mut context = vec![unit.tool as u8];
		context.extend_from_slice(target.as_bytes());
		for path in programs {
			let digest = state
				.digest(&path)
				.map_err(|error| format!("hashing {}: {error}", path.display()))?;
			field(path.file_name().unwrap_or_default().as_encoded_bytes());
			field(digest.as_bytes());
			context.extend_from_slice(digest.as_bytes());
		}
		let libdir = sysroot.join(if cfg!(windows) { "bin" } else { "lib" });
		let target_libdir = unit
			.sysroot
			.as_ref()
			.unwrap_or(&sysroot)
			.join("lib/rustlib")
			.join(&target)
			.join("lib");
		let libraries = library_identity(&state, libdir, target_libdir, &context)
			.map_err(|error| format!("identifying compiler libraries: {error}"))?;
		key.update(&libraries);
		let mut field = |bytes: &[u8]| {
			key.update(&(bytes.len() as u64).to_le_bytes()).update(bytes);
		};
		if let Some((_, path)) = &linker {
			let digest = state
				.digest(path)
				.map_err(|error| format!("hashing {}: {error}", path.display()))?;
			field(path.file_name().unwrap_or_default().as_encoded_bytes());
			field(digest.as_bytes());
		}

		let target_dir = target_dir(&out_dir, unit.target.as_deref());
		let cargo_home = env::var_os("CARGO_HOME")
			.map(PathBuf::from)
			.or_else(|| env::home_dir().map(|home| home.join(".cargo")));
		// Rustdoc records canonical extern paths, including Windows' verbatim prefix.
		// Give that spelling its own root so replay doesn't expand it as the ordinary target path.
		let canonical_target = if cfg!(windows) && unit.tool == Tool::RustdocJson {
			target_dir
				.map(Path::canonicalize)
				.transpose()
				.map_err(|error| format!("resolving rustdoc target: {error}"))?
		} else {
			None
		};
		let html = if unit.tool == Tool::RustdocHtml {
			Some(
				Html::prepare(call, unit, state.dir(), |name| {
					if !traced {
						field(name);
					}
				})
				.map_err(|error| error.to_string())?
				.ok_or(Uncached::Unsupported)?,
			)
		} else {
			None
		};
		let named = [
			("target", target_dir),
			("cwd", Some(cwd.as_path())),
			("cargo", cargo_home.as_deref()),
			("sysroot", Some(sysroot.as_path())),
		];
		let named = canonical_target
			.as_deref()
			.map(|path| ("canonical-target", Some(path)))
			.into_iter()
			.chain(named);
		for (name, path) in named.clone() {
			field(name.as_bytes());
			field(&[u8::from(path.is_some())]);
		}
		// Re-resolve rustdoc's directory probes against this invocation's private tree.
		// Without tracing, prepare conservatively keys all available documentation.
		let roots = Roots::new(named.chain(html.as_ref().map(|html| ("doc", Some(html.0.path())))));
		let mut keyed = |keying: Keying, bytes: &[u8]| -> Result<(), Uncached> {
			match keying {
				Keying::Located => {
					field(b"located");
					field(
						&roots
							.normalize(bytes)
							.map_err(|_| "an argument already holds a path token")?,
					);
				}
				Keying::Embedded => {
					field(b"embedded");
					field(bytes);
				}
			}
			Ok(())
		};
		for (keying, arg) in &unit.args {
			keyed(*keying, arg.as_bytes())?;
		}
		let mut vars: Vec<(String, Keying, OsString)> = env::vars_os()
			.filter_map(|(name, value)| {
				let name = name.into_string().ok()?;
				let keying = keyed_env(&name, unit.link.is_some())?;
				Some((name, keying, value))
			})
			.collect();
		vars.sort_by(|a, b| a.0.cmp(&b.0));
		for (name, keying, value) in vars {
			keyed(Keying::Embedded, name.as_bytes())?;
			keyed(keying, value.as_encoded_bytes())?;
		}
		let cold = env::var_os("CARGO_MANIFEST_DIR")
			.zip(cargo_home.as_ref())
			.is_some_and(|(dir, home)| Path::new(&dir).starts_with(home));
		// Only discard probes for direct rustc. A compiler proxy, proc macro, or linker
		// could instead test the original checkout's existence to decide what to emit.
		let output_parent = target_dir
			.and_then(Path::parent)
			.filter(|_| {
				cold && unit.tool == Tool::Rustc
					&& call.programs.len() == 1
					&& unit.externs.is_empty()
					&& unit.link.is_none()
					&& probe == sysroot.join("bin").join(format!("rustc{}", env::consts::EXE_SUFFIX))
			})
			.map(Path::to_owned);
		// Cargo runs a workspace member's compiles from the workspace root, which debug info, metadata, and
		// panic locations name as the working directory. Remapping it to `.`, as `vango` does, keeps
		// relative source paths resolving from whichever worktree restored the result.
		let remap = unit.remap_cwd.then(|| {
			let mut arg = OsString::from("--remap-path-prefix=");
			arg.push(&cwd);
			arg.push("=.");
			arg
		});
		// Any other package keeps its absolute root, which its outputs embed. Cargo's `-C metadata` does not
		// always tie that root to the key (a crate vendored into the worktree keeps its registry id), so
		// the key names it: raw, unless it is under Cargo's home, which every worktree shares. Rustdoc's
		// JSON is stored with path tokens, so it embeds no root.
		if remap.is_none() && unit.tool == Tool::Rustc {
			field(b"root");
			match cargo_home.as_ref().and_then(|home| cwd.strip_prefix(home).ok()) {
				Some(path) => {
					field(b"cargo");
					field(path.as_os_str().as_encoded_bytes());
				}
				None => field(cwd.as_os_str().as_encoded_bytes()),
			}
		}
		// A traced path may name a directory through a symlink this spelling resolves, or the reverse.
		let mut untracked: Vec<PathBuf> = [Some(sysroot.as_path()), unit.sysroot.as_deref(), Some(state.dir())]
			.into_iter()
			.flatten()
			.map(Path::to_path_buf)
			.chain(unit.incremental.iter().chain(&unit.crates).map(|dir| cwd.join(dir)))
			.collect();
		untracked.extend(
			untracked
				.iter()
				.filter_map(|dir| dir.canonicalize().ok())
				.collect::<Vec<_>>(),
		);
		// A caller remap or an absolute source already pins the host cwd in the key. Keep
		// that cwd for rustc too, including its debug info and the caller's remap rules.
		let incremental = (!cold && remap.is_some())
			.then(|| seed::Incremental::prepare(&cwd, &out_dir, unit, &mut key))
			.flatten();
		let out_dir = html.as_ref().map_or(out_dir, |html| html.0.path().to_owned());
		Ok(Self {
			html,
			incremental,
			call,
			unit,
			cwd,
			out_dir,
			target,
			resolver: Resolver {
				roots: Arc::new(roots),
				state: Arc::new(state),
			},
			invocation: key.finalize(),
			cold,
			output_parent,
			linker,
			remap,
			traced,
			untracked,
		})
	}

	fn uncached(self) -> ExitCode {
		// exec replaces the process without dropping the temporary mount tree.
		drop(self.incremental);
		drop(self.html);
		uncached(self.call, self.unit)
	}

	fn run(self, background: Background) -> ExitCode {
		let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
			Ok(runtime) => runtime,
			Err(error) => {
				eprintln!("vango-shim: compiling without the cache: starting a runtime: {error}");
				return self.uncached();
			}
		};
		runtime.block_on(self.serve(background))
	}

	async fn serve(self, background: Background) -> ExitCode {
		let mut uploads = tokio::task::JoinSet::new();
		let Some(code) = self.produce(&mut uploads).await else {
			return self.uncached();
		};
		if code == ExitCode::SUCCESS
			&& let Some(html) = &self.html
		{
			match html.publish(self.call, self.unit) {
				Ok(true) => {}
				Ok(false) => {
					drop(uploads);
					return self.uncached();
				}
				Err(error) => {
					eprintln!("vango-shim: publishing documentation: {error}");
					return ExitCode::FAILURE;
				}
			}
		}
		// Cargo may run a build script as soon as Cargo has the compile's status, so its trampoline goes in
		// before the shim detaches.
		let code = script::install(self.unit, code);
		if !uploads.is_empty() {
			crate::telemetry::finish(code);
			if code == ExitCode::SUCCESS {
				background.detach(&self.resolver.state.dir().join("background.log"));
			}
			while let Some(upload) = uploads.join_next().await {
				match upload.unwrap_or_else(|error| Err(error.into())) {
					Ok(_) | Err(Error::Busy) => {}
					Err(error) => eprintln!("vango-shim: not caching {}: {error}", self.unit.stem),
				}
			}
		}
		code
	}

	/// Restore or run the compile, or return `None` to run it uncached.
	async fn produce(
		&self,
		uploads: &mut tokio::task::JoinSet<vango_cache::Result<CommitOutcome>>,
	) -> Option<ExitCode> {
		let cache = match Cache::discover() {
			Ok(cache) => cache,
			Err(error) => {
				warn(&error);
				return None;
			}
		};
		match self.find(&cache).await {
			Ok(Lookup::Hit(hit)) => match self.restore(hit).await {
				Ok(code) => return Some(code),
				Err(error) => lookup_error(&error),
			},
			Ok(Lookup::Miss(reason)) => crate::telemetry::miss(reason),
			Err(error) => lookup_error(&error),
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
						Ok(code) => return Some(code),
						Err(error) => lookup_error(&error),
					},
					Ok(None) => {}
					Err(error) => warn(&error),
				}
				None
			}
			Some(Claim::Produce(producer)) => Some(producer),
			None => None,
		};
		let publish = match &self.incremental {
			Some(inc) => match inc
				.seed
				.start(
					cache.readers(),
					self.invocation,
					|name| self.resolver.digest(name),
					native::key,
				)
				.await
			{
				Ok(true) => Some(inc),
				Ok(false) => None,
				Err(error) => {
					warn(&error);
					None
				}
			},
			None => None,
		};
		let launch = match self.launch() {
			Ok(launch) => launch,
			Err(error) => {
				eprintln!("vango-shim: compiling without the cache: {error}");
				return None;
			}
		};
		crate::telemetry::executing();
		let compiled = match launch.run() {
			Ok(Some(compiled)) => compiled,
			Ok(None) => return None,
			Err(error) => {
				eprintln!("vango-shim: running {}: {error}", self.call.programs[0].display());
				return Some(ExitCode::FAILURE);
			}
		};
		let code = exit(compiled.status);
		if let Some(inc) = &self.incremental
			&& let Err(error) = translate::dep_info(&inc.mounts, &self.out_dir.join(format!("{}.d", self.unit.stem)))
		{
			eprintln!("vango-shim: translating dep-info: {error}");
			return Some(ExitCode::FAILURE);
		}
		if !compiled.status.success()
			&& !(self.html.is_some() && compiled.status.code() == Some(1) && Html::denied_lint(&compiled.stderr))
		{
			return Some(code);
		}
		// A result the shim cannot store only costs the next build.
		let submission = match self.submission(compiled) {
			Ok(submission) => submission,
			Err(Uncached::Unsupported) => return Some(code),
			Err(Uncached::Failed(error)) => {
				eprintln!("vango-shim: not caching {}: {error}", self.unit.stem);
				return Some(code);
			}
		};
		// Accepting the offer opens every output, so Cargo may replace them once the shim returns, and
		// counts the commit as in flight, so `vangod flush` waits for it.
		let seed = publish.and_then(|inc| {
			inc.seed
				.snapshot(
					submission.key,
					submission.observation.clone().expect("compile records its inputs"),
				)
				.unwrap_or_else(|error| {
					warn(&error);
					None
				})
		});
		let action = match producer {
			Some(producer) => producer.begin(submission).await.map(Some),
			None => cache.begin(submission).await,
		};
		// Start streaming each accepted offer immediately. Otherwise concurrent compiles can
		// occupy every socket waiting for a second one before sending any bytes on the first.
		let mut upload = |offered| match offered {
			Ok(Some(commit)) => {
				uploads.spawn(vango_cache::Commit::finish(commit));
			}
			Ok(None) | Err(Error::Busy) => {}
			Err(error) => eprintln!("vango-shim: not caching {}: {error}", self.unit.stem),
		};
		upload(action);
		if let Some(seed) = seed {
			upload(cache.begin(seed).await);
		}
		Some(code)
	}

	/// The first recent observation whose inputs this worktree still has, and its stored result.
	async fn find(&self, cache: &Cache) -> vango_cache::Result<Lookup<CacheHit>> {
		cache
			.find(self.invocation, async |set| {
				let resolver = self.resolver.clone();
				let candidate = set.clone();
				// An input another worktree read that this one cannot, such as a path that is a directory here,
				// rules out only that observation.
				let matches = tokio::task::spawn_blocking(move || candidate.matches(|name| resolver.digest(name)))
					.await?
					.unwrap_or(false);
				Ok(matches.then(|| native::key(self.invocation, set)))
			})
			.await
	}

	async fn restore(&self, mut hit: CacheHit) -> vango_cache::Result<ExitCode> {
		let mut code = ExitCode::SUCCESS;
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
					if self.tokenized(name) {
						let text = hit.read(index, read_all).await?;
						if !self.resolver.roots.resolves(&text) {
							return Err(Error::Corrupt("a stored output names a root this invocation lacks"));
						}
						write_atomic(&destination, &self.resolver.roots.expand(&text))?;
					} else {
						hit.restore(index, destination).await?;
					}
				}
				Artifact::Stdout => stdout = self.resolver.roots.expand(&hit.read(index, read_all).await?),
				Artifact::Stderr => stderr = self.resolver.roots.expand(&hit.read(index, read_all).await?),
				Artifact::Diagnostics if self.html.is_some() => {
					code = ExitCode::FAILURE;
					stderr = self.resolver.roots.expand(&hit.read(index, read_all).await?);
				}
				Artifact::Diagnostics | Artifact::BuildDirectives => {
					return Err(Error::Corrupt("unexpected artifact in a rustc result"));
				}
			}
		}
		let source = hit.source;
		hit.finish(true).await?;
		io::stdout().write_all(&stdout)?;
		io::stderr().write_all(&stderr)?;
		crate::telemetry::hit(source);
		Ok(code)
	}

	fn dep_info(&self, name: &str) -> bool {
		name.strip_suffix(".d") == Some(&self.unit.stem)
	}

	/// Whether a traced input keys the result.
	fn tracked_html_input(&self, input: &Input) -> bool {
		// The staging directory is inside the otherwise ignored shim state. Keep only
		// rustdoc's probes for local crates, including absent transitive dependencies.
		if matches!(input, Input::Directory(_) | Input::Absent(_))
			&& input.path().parent() == Some(self.out_dir.as_path())
			&& input
				.path()
				.file_name()
				.and_then(|name| name.to_str())
				.is_some_and(|name| name.chars().all(|c| c.is_alphanumeric() || c == '_'))
		{
			return true;
		}
		!self.untracked.iter().any(|dir| input.path().starts_with(dir))
	}

	/// Whether an output is stored with path tokens and restored with this invocation's paths.
	fn tokenized(&self, name: &str) -> bool {
		match self.unit.tool {
			Tool::Rustc => self.dep_info(name),
			Tool::RustdocJson | Tool::RustdocHtml => true,
		}
	}

	/// The compile as the shim runs it, through the linker trampoline when the crate links.
	fn launch(&self) -> io::Result<Launch> {
		let before = snapshot(&self.out_dir, self.unit)?;
		let dep_info = match self.unit.tool {
			Tool::Rustc | Tool::RustdocHtml => None,
			Tool::RustdocJson => {
				let dir = tempfile::Builder::new()
					.prefix(".vango-doc")
					.tempdir_in(self.resolver.state.dir())?;
				let path = dir.path().join(format!("{}.d", self.unit.stem));
				let path = path
					.to_str()
					.filter(|path| !path.contains(','))
					.ok_or_else(|| io::Error::other(format!("{} is not UTF-8 or holds a comma", path.display())))?;
				let mut run = command(self.call);
				run.arg(format!("--emit=dep-info={path}"));
				Some(DepInfo { command: run, dir })
			}
		};
		let mut command = if let Some(html) = &self.html {
			// The default merge into an empty private tree also emits help and settings, which
			// neither --merge=none nor a no-input finalize writes. Keep only the crate and parts.
			let mut command = html.command(self.call, self.unit);
			command
				.arg("--parts-out-dir")
				.arg(self.out_dir.join(".parts"))
				.arg(format!(
					"--emit=invocation-specific,dep-info={}",
					self.out_dir.join("inputs.d").display()
				));
			command
		} else if let Some(inc) = &self.incremental {
			let mut command = Command::new(&self.call.programs[0]);
			command.args(&self.call.programs[1..]).args(
				self.unit
					.mounted_args(&self.cwd, target_dir(&self.out_dir, self.unit.target.as_deref())),
			);
			// Absolute includes through CARGO_MANIFEST_DIR or OUT_DIR still use the host
			// spelling, so both spellings need the same remap.
			let mut arg = OsString::from("--remap-path-prefix=");
			arg.push(inc.mounts.cwd());
			arg.push("=.");
			command.arg(arg);
			command
		} else {
			command(self.call)
		};
		command.args(&self.remap);
		// CodeView names the object inside a dependency's rlib. Its source tree is
		// outside the workspace, but its object still lives under this target directory.
		if self.unit.tool == Tool::Rustc && self.target.ends_with("-windows-msvc") && self.remap.is_none() {
			let mut map = OsString::from("--remap-path-prefix=");
			map.push(&self.out_dir);
			map.push("=.");
			command.arg(map);
		}
		let report = match &self.linker {
			Some((trampoline, linker)) => {
				let report = tempfile::Builder::new()
					.prefix(".vango-link")
					.tempfile_in(self.resolver.state.dir())?
					.into_temp_path();
				let mut arg = OsString::from("linker=");
				arg.push(trampoline);
				command
					.arg("-C")
					.arg(arg)
					.env(link::TRAMPOLINE, trampoline)
					.env(link::LINKER, linker)
					.env(link::REPORT, &report)
					.env(link::TARGET, &self.target)
					.env_remove(link::PROC_MACRO);
				if self.unit.proc_macro && self.target.contains("-apple-") {
					command.env(link::PROC_MACRO, format!("@rpath/lib{}.dylib", self.unit.stem));
				}
				Some(report)
			}
			None => None,
		};
		Ok(Launch {
			mounts: self.incremental.as_ref().map(|inc| inc.mounts.clone()),
			command,
			before,
			report,
			traced: self.traced,
			dep_info,
		})
	}

	/// The result and observed inputs, or why they cannot be cached.
	fn submission(&self, compiled: Compiled) -> Result<Submission, Uncached> {
		let roots = &self.resolver.roots;
		let produced: Vec<String> = snapshot(&self.out_dir, self.unit)
			.map_err(|error| error.to_string())?
			.into_iter()
			.filter(|(name, stamp)| compiled.before.get(name) != Some(stamp))
			.map(|(name, _)| name)
			.collect();
		let dep_info = match &compiled.dep_info {
			None if let Some(html) = &self.html => {
				let path = self.out_dir.join("inputs.d");
				// Denied lints abort before rustdoc writes dep-info. Only cache failures for which
				// relaxing the lint cap yields a complete input set.
				if !compiled.status.success() {
					let status = html
						.command(self.call, self.unit)
						.arg("--cap-lints=allow")
						.arg(format!("--emit=dep-info={}", path.display()))
						.stdout(Stdio::null())
						.stderr(Stdio::null())
						.status()
						.map_err(|error| error.to_string())?;
					if !status.success() {
						return Err(Uncached::Unsupported);
					}
				}
				path
			}
			Some((status, _)) if !status.success() => return Err("rustdoc's dep-info run failed".into()),
			Some((_, dir)) => dir.path().join(format!("{}.d", self.unit.stem)),
			None => self.out_dir.join(
				produced
					.iter()
					.find(|name| self.dep_info(name))
					.ok_or("rustc wrote no dep-info")?,
			),
		};
		let dep_info_text = fs::read(&dep_info).map_err(|error| error.to_string())?;
		let make = Depfile::parse(
			std::str::from_utf8(&dep_info_text).map_err(|_| "dep-info is not UTF-8")?,
			Escaping::Rustc,
		)
		.map_err(|error| error.to_string())?;

		let mut paths: Vec<PathBuf> = make.inputs.iter().map(|input| self.cwd.join(input)).collect();
		paths.extend(self.unit.externs.iter().map(|path| self.cwd.join(path)));
		paths.extend(self.unit.statics.iter().map(|path| self.cwd.join(path)));
		if let Some(report) = &compiled.report {
			let text = fs::read_to_string(report).map_err(|error| format!("reading the link report: {error}"))?;
			let mut linked = false;
			for line in text.lines() {
				match serde_json::from_str(line).map_err(|error| error.to_string())? {
					link::Report::Inputs(inputs) => {
						linked = true;
						for input in inputs {
							let input = self.cwd.join(input);
							let input = match &self.incremental {
								Some(inc) => inc.mounts.host(input),
								None => input,
							};
							// Rustc's own temporaries, gone once it links.
							if input.starts_with(&self.out_dir) && !input.exists() {
								continue;
							}
							paths.push(input);
						}
					}
					// A linker the shim cannot observe is routine, as an unsupported unit is.
					link::Report::Unsupported(_) => return Err(Uncached::Unsupported),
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
			let name = self
				.resolver
				.name("file", &path)
				.ok_or("an input path is not UTF-8 or holds a token")?;
			if inputs.contains_key(&name) {
				continue;
			}
			let metadata = fs::metadata(&path).map_err(|error| format!("reading input {}: {error}", path.display()))?;
			if metadata.modified().map_err(|error| error.to_string())? > compiled.started {
				return Err(format!("input {} changed during the compile", path.display()).into());
			}
			let digest = self
				.resolver
				.state
				.digest_file(&path, &metadata)
				.map_err(|error| error.to_string())?;
			inputs.insert(name, digest);
		}
		for var in &make.env {
			inputs.insert(format!("env:{var}"), env_digest(env::var_os(var).as_deref()));
		}
		if let Some(reads) = compiled.reads {
			let reads = reads.map_err(|error| format!("tracing the compile: {error}"))?;
			// HTML needs the input kind before it can exclude the shim state.
			let untracked = if self.html.is_some() { &[][..] } else { &self.untracked };
			for input in reads
				.inputs(untracked)
				.map_err(|error| format!("reading a traced input: {error}"))?
			{
				// Its existence follows from the output path. Listings still matter.
				if matches!(&input, Input::Directory(path) if Some(path) == self.output_parent.as_ref()) {
					continue;
				}
				if self.html.is_some() && !self.tracked_html_input(&input) {
					continue;
				}
				let (kind, path) = traced_kind(&input);
				if reads.probed(path) {
					let link = self.resolver.name("link", path).ok_or("invalid link path")?;
					inputs.insert(
						link,
						traced_digest(&self.resolver.state, "link", path).map_err(|error| error.to_string())?,
					);
				}
				let name = self
					.resolver
					.name(kind, path)
					.ok_or_else(|| format!("traced input {} is not UTF-8 or holds a token", path.display()))?;
				// Dep-info, `--extern`, and the link report already keyed most of what rustc read.
				if inputs.contains_key(&name) {
					continue;
				}
				// A file's content or a directory's entries that changed during the compile may not be what it read.
				if let Input::File(path) | Input::Listing(path) = &input {
					let modified = fs::metadata(path)
						.and_then(|metadata| metadata.modified())
						.map_err(|error| format!("reading input {}: {error}", path.display()))?;
					if modified > compiled.started {
						return Err(format!("input {} changed during the compile", path.display()).into());
					}
				}
				let digest = self.resolver.digest(&name).map_err(|error| error.to_string())?;
				inputs.insert(name, digest);
			}
		}
		let inputs = InputSet(inputs);

		let mut submitted = Vec::new();
		for name in produced {
			let path = self.out_dir.join(&name);
			let payload = if self.tokenized(&name) {
				let text = fs::read(&path).map_err(|error| error.to_string())?;
				Payload::Bytes {
					data: roots
						.normalize(&text)
						.map_err(|_| format!("{name} holds a path token"))?,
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
			(
				if compiled.status.success() {
					Artifact::Stderr
				} else {
					Artifact::Diagnostics
				},
				&compiled.stderr,
			),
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
			local_only: false,
			key: native::key(self.invocation, &inputs),
			observation: Some(Observation {
				invocation: self.invocation,
				inputs,
			}),
			cpu_time: compiled.cpu,
			outputs: submitted,
		})
	}
}

struct Launch {
	mounts: Option<vango_cache::Mounts>,
	command: Command,
	before: HashMap<String, Stamp>,
	report: Option<tempfile::TempPath>,
	traced: bool,
	dep_info: Option<DepInfo>,
}

/// Rustdoc's second run, alongside the first, writing only dep-info into its own directory.
struct DepInfo {
	command: Command,
	dir: tempfile::TempDir,
}

impl Launch {
	fn run(mut self) -> io::Result<Option<Compiled>> {
		let started = SystemTime::now();
		// Its diagnostics repeat the first run's.
		let dep_info = match self.dep_info {
			Some(mut dep_info) => Some((
				dep_info
					.command
					.stdin(Stdio::null())
					.stdout(Stdio::null())
					.stderr(Stdio::null())
					.spawn()?,
				dep_info.dir,
			)),
			None => None,
		};
		self.command.stdout(Stdio::piped()).stderr(Stdio::piped());
		let spawned = if self.traced {
			Trace::compiler(self.command, self.mounts.clone()).map(|(child, trace)| (child, Some(trace)))
		} else if let Some(mounts) = &self.mounts {
			mounts.spawn(self.command, false)
		} else {
			self.command.spawn().map(|child| (child.into(), None))
		};
		let (mut child, trace) = match spawned {
			Ok(started) => started,
			// A mount can disappear after the probe. No compiler started, so retry only
			// the original invocation and never publish under the mounted key.
			Err(error) if self.mounts.is_some() => {
				eprintln!("vango-shim: starting the namespaced compiler: {error}");
				return Ok(None);
			}
			Err(error) => return Err(error),
		};
		let stdout = translate::stream(child.stdout.take().expect("piped"), io::stdout(), self.mounts.as_ref());
		let stderr = translate::stream(child.stderr.take().expect("piped"), io::stderr(), self.mounts.as_ref());
		let (status, mut cpu) = child.wait()?;
		let dep_info = match dep_info {
			Some((mut child, dir)) => {
				let (status, time) = vango_cache::wait(&mut child)?;
				cpu += time;
				Some((status, dir))
			}
			None => None,
		};
		Ok(Some(Compiled {
			status,
			stdout: stdout.join().expect("tee thread")?,
			stderr: stderr.join().expect("tee thread")?,
			cpu,
			started,
			before: self.before,
			report: self.report,
			reads: trace.map(Trace::finish),
			dep_info,
		}))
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
	/// What the compile touched, when it ran traced.
	reads: Option<io::Result<Reads>>,
	/// The dep-info run's status and the directory it wrote to, for rustdoc.
	dep_info: Option<(std::process::ExitStatus, tempfile::TempDir)>,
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

/// Cargo's target directory holding an output directory. Cargo tags both it and, under `--target`, the
/// target's own directory in it (named for a target spec file's stem), whose compiles still name the
/// host's directory beside it.
pub fn target_dir<'a>(out_dir: &'a Path, target: Option<&str>) -> Option<&'a Path> {
	let tagged = |dir: &Path| dir.join("CACHEDIR.TAG").is_file();
	let triple = target.and_then(|target| Path::new(target.strip_suffix(".json").unwrap_or(target)).file_name());
	out_dir
		.ancestors()
		.find(|dir| tagged(dir))
		.map(|dir| match dir.parent() {
			Some(parent) if triple.is_some() && dir.file_name() == triple && tagged(parent) => parent,
			_ => dir,
		})
}

/// A stored output name, refused if it could escape the output directory.
pub fn checked(name: &str) -> vango_cache::Result<&str> {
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

pub fn read_all(reader: &mut dyn Read) -> io::Result<Vec<u8>> {
	let mut bytes = Vec::new();
	reader.read_to_end(&mut bytes)?;
	Ok(bytes)
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
	let mut staged = tempfile::Builder::new()
		.prefix(".vango-")
		.tempfile_in(path.parent().unwrap_or(Path::new(".")))?;
	staged.write_all(bytes)?;
	staged.persist(path).map_err(|error| error.error)?;
	Ok(())
}

/// Copy a child's stream to ours as it arrives, so Cargo sees rustc's artifact notices live, and keep it.
pub fn tee(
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

/// Only lookups and restores explain why an action ran. Claims and seeds are independent.
pub fn lookup_error(error: &Error) {
	crate::telemetry::error(error);
	warn(error);
}

/// Report a cache failure the build survives by compiling. A busy daemon is routine.
pub fn warn(error: &Error) {
	if !matches!(error, Error::Busy) {
		eprintln!("vango-shim: compiling without the cache: {error}");
	}
}

#[cfg(test)]
mod test;
