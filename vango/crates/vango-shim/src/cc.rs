//! The shim as a build script's C or C++ compiler: serve each single-source compile from the cache, keyed
//! on the compiler's identity and its arguments, with the headers it read as inputs, and tell the build
//! script's run what every compile read.

use std::{
	collections::BTreeMap,
	env,
	ffi::{OsStr, OsString},
	fs,
	io::{self, Write},
	path::{Path, PathBuf},
	process::{Command, ExitCode, Stdio},
	sync::Arc,
	time::SystemTime,
};

use serde::{Deserialize, Serialize};
use vango_cache::{
	Artifact, CacheHit, Digest, Error, Hasher, InputSet, Mode, Observation, Output, Payload, Submission,
};

use crate::{
	cache::Cache,
	compile, depfile, exit,
	native::{self, Action, Found},
	replace,
	rustc::Keying,
	which,
};

/// Bumped when the key or stored layout changes meaning.
const VERSION: &str = "vango-shim-cc/1";

/// A JSON map from each compiler trampoline the build script's run placed to the command it stands for.
pub const COMPILERS: &str = "VANGO_SHIM_CC";
/// The file each compiler run appends its `Report` to, while a build script's run is being observed.
pub const REPORT: &str = "VANGO_SHIM_SCRIPT_REPORT";

/// What one compiler run read, which the build script's run adds to its own inputs.
#[derive(Debug, Deserialize, Serialize)]
pub enum Report {
	Read {
		files: Vec<PathBuf>,
		env: Vec<String>,
		/// The worktree-owned roots its output names, such as debug info's working directory.
		roots: Vec<String>,
	},
	/// A run that could have read or written what the shim cannot list, such as a link.
	Unsupported(String),
}

/// The command a compiler trampoline stands for, when this process is one.
pub fn invoked(args: &[OsString]) -> Option<String> {
	let compilers: BTreeMap<String, String> = serde_json::from_str(env::var(COMPILERS).ok()?.as_str()).ok()?;
	compilers.get(args.first()?.to_str()?).cloned()
}

/// How the key hashes a variable a C compiler driver reads, or `None` for one it ignores.
fn keyed_env(name: &str) -> Option<Keying> {
	const READ: &[&str] = &[
		"CPATH",
		"C_INCLUDE_PATH",
		"CPLUS_INCLUDE_PATH",
		"OBJC_INCLUDE_PATH",
		"OBJCPLUS_INCLUDE_PATH",
		"GCC_EXEC_PREFIX",
		"COMPILER_PATH",
		"SOURCE_DATE_EPOCH",
		"SDKROOT",
		"LANG",
		"LC_ALL",
		"LC_CTYPE",
		"LC_MESSAGES",
	];
	if name == "PATH" {
		Some(Keying::Located)
	} else if READ.contains(&name)
		|| name.ends_with("_DEPLOYMENT_TARGET")
		|| name.starts_with("NIX_") && compile::NIX.iter().any(|part| name.contains(part))
	{
		Some(Keying::Embedded)
	} else {
		None
	}
}

/// A compiler invocation, split into the programs the command named and every argument after them.
struct Invocation {
	programs: Vec<String>,
	args: Vec<String>,
}

impl Invocation {
	fn command(&self) -> Command {
		let mut command = Command::new(&self.programs[0]);
		command
			.args(&self.programs[1..])
			.args(&self.args)
			.env_remove(COMPILERS)
			.env_remove(REPORT);
		command
	}
}

/// What the arguments ask the compiler to do.
#[derive(Debug, Eq, PartialEq)]
enum Plan {
	/// Compile one source to one object, which the cache serves.
	Compile {
		output: String,
		debug: bool,
	},
	/// Ask the compiler about itself, as `cc` does to tell GCC from Clang, which reads only the compiler.
	Probe,
	Unsupported(String),
}

/// Options whose value is the next argument when not joined.
const VALUED: &[&str] = &[
	"-o",
	"-I",
	"-D",
	"-U",
	"-isystem",
	"-iquote",
	"-idirafter",
	"-include",
	"-imacros",
	"-x",
	"-target",
	"-arch",
	"-isysroot",
];

/// Option prefixes that only change how the one source compiles.
const FLAGS: &[&str] = &[
	"-O",
	"-g",
	"-f",
	"-m",
	"-W",
	"-std=",
	"--target=",
	"-stdlib=",
	"--sysroot=",
];

/// Prefixes among `FLAGS` that read or write a file of their own.
const SIDE_FILES: &[&str] = &[
	"-gsplit-dwarf",
	"-fprofile",
	"-fcoverage",
	"-ftest-coverage",
	"-fdump",
	"-fsave-optimization-record",
	"-fstack-usage",
	"-fcallgraph-info",
	"-fplugin",
	"-fmodules",
	"-fpch",
	"-ftime-trace",
	"-fcrash-diagnostics",
	"-fsanitize-ignorelist",
	"-fsanitize-blacklist",
	"-fsanitize-coverage-allowlist",
	"-fsanitize-coverage-ignorelist",
	"-fopt-info",
	"-fdiagnostics-add-output",
	"-fdiagnostics-format=sarif-file",
	"-fdiagnostics-format=json-file",
	"-Wa,",
	"-Wl,",
	"-Wp,",
];

const PLAIN: &[&str] = &[
	"-c",
	"-w",
	"-pipe",
	"-pedantic",
	"-pedantic-errors",
	"-ansi",
	"-pthread",
	"-nostdinc",
	"-nostdinc++",
];

const PROBES: &[&str] = &[
	"-E",
	"--version",
	"-v",
	"-dumpversion",
	"-dumpfullversion",
	"-dumpmachine",
	"-###",
];

const SOURCES: &[&str] = &["c", "cc", "cpp", "cxx", "c++", "C", "m", "mm", "s", "S"];

impl Plan {
	fn of(args: &[String]) -> Self {
		if args
			.iter()
			.any(|arg| PROBES.contains(&arg.as_str()) || arg.starts_with("-print-"))
		{
			return Self::Probe;
		}
		let mut compile = false;
		let mut debug = false;
		let mut output = None;
		let mut sources = 0;
		let mut args = args.iter();
		while let Some(arg) = args.next() {
			if let Some(flag) = VALUED.iter().find(|flag| arg.starts_with(*flag)) {
				let value = match &arg[flag.len()..] {
					"" => match args.next() {
						Some(value) => value.as_str(),
						None => return Self::Unsupported(format!("{flag} needs a value")),
					},
					joined => joined,
				};
				if *flag == "-o" {
					output = Some(value.to_owned());
				}
			} else if PLAIN.contains(&arg.as_str()) {
				compile |= arg == "-c";
			} else if FLAGS.iter().any(|prefix| arg.starts_with(prefix)) {
				if SIDE_FILES.iter().any(|prefix| arg.starts_with(prefix)) {
					return Self::Unsupported(format!("{arg} reads or writes a file of its own"));
				}
				// The last `-g` level wins; `-gz` only compresses it.
				if arg.starts_with("-g") && !arg.starts_with("-gz") {
					debug = arg != "-g0";
				}
			} else if !arg.starts_with('-')
				&& Path::new(arg)
					.extension()
					.and_then(|ext| ext.to_str())
					.is_some_and(|ext| SOURCES.contains(&ext))
			{
				sources += 1;
			} else {
				return Self::Unsupported(format!("argument {arg}"));
			}
		}
		match output {
			Some(output) if compile && sources == 1 && output != "-" => Self::Compile { output, debug },
			_ => Self::Unsupported("not a compile of one source to one object".into()),
		}
	}
}

pub fn run(chosen: String, args: Vec<OsString>) -> ExitCode {
	let report = env::var_os(REPORT).map(PathBuf::from);
	let mut programs = Vec::new();
	let mut rest = Vec::new();
	for word in chosen.split_whitespace() {
		if rest.is_empty() && !word.starts_with('-') {
			programs.push(word.to_owned());
		} else {
			rest.push(word.to_owned());
		}
	}
	if programs.is_empty() {
		eprintln!("vango-shim: the compiler command {chosen:?} names no program");
		return ExitCode::FAILURE;
	}
	let Some(args) = args[1..]
		.iter()
		.map(|arg| arg.to_str().map(str::to_owned))
		.collect::<Option<Vec<_>>>()
	else {
		tell(report.as_deref(), &Report::Unsupported("a non-UTF-8 argument".into()));
		let mut command = Invocation { programs, args: rest }.command();
		command.args(&args[1..]);
		return replace(command);
	};
	rest.extend(args);
	let invocation = Invocation { programs, args: rest };
	let identity: Vec<PathBuf> = invocation
		.programs
		.iter()
		.filter_map(|program| which(OsStr::new(program)).ok())
		.collect();
	let keyed: Vec<String> = env::vars_os()
		.filter_map(|(name, _)| name.into_string().ok())
		.filter(|name| keyed_env(name).is_some())
		.collect();
	// What the build script's run learns from this compile: the files it read and the compiler itself.
	let read = |read: Result<(Vec<PathBuf>, Vec<String>), String>| match read {
		Ok((mut files, roots)) => {
			files.extend(identity.iter().cloned());
			Report::Read {
				files,
				env: keyed.clone(),
				roots,
			}
		}
		Err(reason) => Report::Unsupported(reason),
	};
	let plan = if ["DEPENDENCIES_OUTPUT", "SUNPRO_DEPENDENCIES"]
		.iter()
		.any(|var| env::var_os(var).is_some())
	{
		Plan::Unsupported("the environment names a depfile".into())
	} else {
		Plan::of(&invocation.args)
	};
	let (output, debug) = match plan {
		Plan::Compile { output, debug } => (output, debug),
		Plan::Probe => {
			tell(report.as_deref(), &read(Ok(Default::default())));
			return replace(invocation.command());
		}
		Plan::Unsupported(reason) => {
			tell(report.as_deref(), &Report::Unsupported(reason));
			return replace(invocation.command());
		}
	};
	let uncached = |error: String| {
		eprintln!("vango-shim: compiling {output} uncached: {error}");
		tell(report.as_deref(), &Report::Unsupported(error));
		replace(invocation.command())
	};
	let action = match Action::new(env::vars_os().collect()) {
		Ok(action) => Arc::new(action),
		Err(error) => return uncached(error),
	};
	// The output can name any root its arguments do, as a source's path in `__FILE__` or a header's in
	// debug info, but for the object's own path; debug info also names the working directory.
	let mut roots: Vec<&str> = invocation
		.args
		.iter()
		.filter(|arg| **arg != output && **arg != format!("-o{output}"))
		.flat_map(|arg| action.named(arg.as_bytes()))
		.collect();
	if debug {
		roots.push("cwd");
	}
	roots.sort();
	roots.dedup();
	let compile = Compile {
		action: action.clone(),
		invocation: &invocation,
		output: PathBuf::from(&output),
		identity: &identity,
		roots,
	};
	let key = match compile.key(&keyed) {
		Ok(key) => key,
		Err(error) => return uncached(error),
	};
	let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
		Ok(runtime) => runtime,
		Err(error) => return uncached(format!("starting a runtime: {error}")),
	};
	match runtime.block_on(compile.serve(key)) {
		Ok((code, files)) => {
			tell(report.as_deref(), &read(files));
			code
		}
		Err(error) => uncached(error),
	}
}

/// Append a line to the build script run's report, when one is being observed. A lost line would leave
/// the run another compile's inputs alone, so failing to write it fails the compile.
fn tell(report: Option<&Path>, line: &Report) {
	let Some(report) = report else {
		return;
	};
	let mut line = serde_json::to_vec(line).expect("a report serializes");
	line.push(b'\n');
	let written = fs::OpenOptions::new()
		.append(true)
		.create(true)
		.open(report)
		.and_then(|mut file| file.write_all(&line));
	if let Err(error) = written {
		eprintln!("vango-shim: reporting a compile to its build script: {error}");
		std::process::exit(1);
	}
}

struct Compile<'a> {
	action: Arc<Action>,
	invocation: &'a Invocation,
	output: PathBuf,
	identity: &'a [PathBuf],
	/// The worktree-owned roots the output names, which tie the result to them.
	roots: Vec<&'static str>,
}

impl Compile<'_> {
	/// The compiler's identity by content, the working directory and every argument with root paths as
	/// tokens, and the variables the driver reads.
	fn key(&self, keyed: &[String]) -> Result<Digest, String> {
		let action = &self.action;
		let mut key = Hasher::new();
		let mut field = |bytes: &[u8]| {
			key.update(&(bytes.len() as u64).to_le_bytes()).update(bytes);
		};
		field(VERSION.as_bytes());
		for program in &self.invocation.programs {
			field(program.as_bytes());
		}
		for path in self.identity {
			let digest = action
				.state
				.digest(path)
				.map_err(|error| format!("hashing {}: {error}", path.display()))?;
			field(digest.as_bytes());
		}
		let normalize = |bytes: &[u8]| {
			action
				.roots
				.normalize(bytes)
				.map_err(|_| "an argument already holds a path token".to_owned())
		};
		field(&normalize(action.cwd.as_os_str().as_encoded_bytes())?);
		for arg in &self.invocation.args {
			field(&normalize(arg.as_bytes())?);
		}
		let mut keyed = keyed.to_vec();
		keyed.sort();
		for name in keyed {
			let value = env::var_os(&name).unwrap_or_default();
			field(name.as_bytes());
			match keyed_env(&name) {
				Some(Keying::Located) => field(&normalize(value.as_encoded_bytes())?),
				_ => field(value.as_encoded_bytes()),
			}
		}
		Ok(key.finalize())
	}

	/// Restore or run the compile, with the files it read and the roots its output names, or why they are
	/// unknown.
	async fn serve(
		&self,
		invocation: Digest,
	) -> Result<(ExitCode, Result<(Vec<PathBuf>, Vec<String>), String>), String> {
		let cache = Cache::discover().map_err(|error| error.to_string())?;
		let action = &self.action;
		let producer = match native::find(action, &cache, invocation, action.cold()).await {
			Found::Hit(hit) => {
				let read = match &hit.result().observation {
					Some(observation) => {
						let names = observation.inputs.0.keys();
						Ok((
							names
								.clone()
								.filter_map(|name| name.strip_prefix("file:"))
								.map(|path| {
									PathBuf::from(
										String::from_utf8_lossy(&action.roots.expand(path.as_bytes())).into_owned(),
									)
								})
								.collect(),
							names
								.filter_map(|name| name.strip_prefix("root:"))
								.map(str::to_owned)
								.collect(),
						))
					}
					None => Err("the stored compile names no inputs".to_owned()),
				};
				match self.restore(hit).await {
					Ok(()) => return Ok((ExitCode::SUCCESS, read)),
					Err(error) => {
						compile::warn(&error);
						None
					}
				}
			}
			Found::Miss(producer) => producer,
		};
		let depfile = tempfile::Builder::new()
			.prefix(".vango-cc")
			.tempfile_in(action.state.dir())
			.map_err(|error| error.to_string())?
			.into_temp_path();
		let mut command = self.invocation.command();
		command.arg("-MD").arg("-MF").arg(&depfile);
		let started = SystemTime::now();
		let mut child = command
			.stdout(Stdio::piped())
			.stderr(Stdio::piped())
			.spawn()
			.map_err(|error| format!("running {}: {error}", self.invocation.programs[0]))?;
		let stdout = compile::tee(child.stdout.take().expect("piped"), io::stdout());
		let stderr = compile::tee(child.stderr.take().expect("piped"), io::stderr());
		let (status, cpu) = compile::wait(&mut child).map_err(|error| error.to_string())?;
		let stdout = stdout.join().expect("tee thread").map_err(|error| error.to_string())?;
		let stderr = stderr.join().expect("tee thread").map_err(|error| error.to_string())?;
		// A failed compile, as `cc`'s flag checks expect of some, read the compiler, which the report names.
		if !status.success() {
			return Ok((exit(status), Ok(Default::default())));
		}
		let text = fs::read_to_string(&depfile).map_err(|error| format!("reading the compiler's depfile: {error}"))?;
		let read: Vec<PathBuf> = depfile::Make::parse(&text)
			.inputs
			.into_iter()
			.map(|input| action.cwd.join(input))
			.collect();
		if read.is_empty() {
			return Ok((ExitCode::SUCCESS, Err("the compiler wrote no depfile".into())));
		}
		match self.submission(invocation, &read, started, cpu, &stdout, &stderr) {
			Ok(submission) => native::store(&cache, producer, submission, &self.output.display().to_string()).await,
			Err(error) => eprintln!("vango-shim: not caching {}: {error}", self.output.display()),
		}
		let roots = self.roots.iter().map(|root| root.to_string()).collect();
		Ok((ExitCode::SUCCESS, Ok((read, roots))))
	}

	async fn restore(&self, mut hit: CacheHit) -> vango_cache::Result<()> {
		let action = &self.action;
		let mut stdout = Vec::new();
		let mut stderr = Vec::new();
		let outputs = hit.result().outputs.clone();
		for (index, output) in outputs.iter().enumerate() {
			let text = |text: Vec<u8>| {
				if action.roots.resolves(&text) {
					Ok(action.roots.expand(&text))
				} else {
					Err(Error::Corrupt(
						"a stored compiler output names a root this compile lacks",
					))
				}
			};
			match &output.artifact {
				Artifact::File(name) if name == "object" => {
					hit.restore(index, action.cwd.join(&self.output)).await?;
				}
				Artifact::Stdout => stdout = text(hit.read(index, compile::read_all).await?)?,
				Artifact::Stderr => stderr = text(hit.read(index, compile::read_all).await?)?,
				_ => return Err(Error::Corrupt("unexpected artifact in a C compile's result")),
			}
		}
		hit.finish(true).await?;
		io::stdout().write_all(&stdout)?;
		io::stderr().write_all(&stderr)?;
		Ok(())
	}

	fn submission(
		&self,
		invocation: Digest,
		read: &[PathBuf],
		started: SystemTime,
		cpu: std::time::Duration,
		stdout: &[u8],
		stderr: &[u8],
	) -> Result<Submission, String> {
		let action = &self.action;
		let object = action.cwd.join(&self.output);
		let mut inputs = BTreeMap::new();
		for path in read {
			let modified = fs::metadata(path)
				.and_then(|metadata| metadata.modified())
				.map_err(|error| format!("reading input {}: {error}", path.display()))?;
			if modified > started {
				return Err(format!("input {} changed during the compile", path.display()));
			}
			let name = action
				.file_name(path)
				.ok_or("an input path is not UTF-8 or holds a token")?;
			let digest = action
				.digest(&name)
				.map_err(|error| format!("hashing input {}: {error}", path.display()))?;
			inputs.insert(name, digest);
		}
		action
			.tie(self.roots.iter().copied(), &mut inputs)
			.map_err(|error| error.to_string())?;
		let mut outputs = vec![Output {
			artifact: Artifact::File("object".into()),
			payload: Payload::File(object),
		}];
		for (artifact, bytes) in [(Artifact::Stdout, stdout), (Artifact::Stderr, stderr)] {
			if !bytes.is_empty() {
				outputs.push(Output {
					artifact,
					payload: Payload::Bytes {
						data: action.roots.normalize(bytes).map_err(|_| "output holds a path token")?,
						mode: Mode::WRITABLE,
					},
				});
			}
		}
		let inputs = InputSet(inputs);
		Ok(Submission {
			key: native::key(invocation, &inputs),
			observation: Some(Observation { invocation, inputs }),
			cpu_time: cpu,
			outputs,
		})
	}
}

#[cfg(test)]
mod test;
