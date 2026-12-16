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
	Artifact, CacheHit, Depfile, Digest, Error, Escaping, Hasher, InputSet, Mode, Observation, Output, Payload,
	Submission,
};

use crate::{
	cache::Cache,
	compile,
	native::{self, Action, Found},
	replace,
	rustc::Keying,
	state::Content,
	which,
};

/// Bumped when the key or stored layout changes meaning.
const VERSION: &str = "vango-shim-cc/2";

/// A JSON map from each compiler trampoline the build script's run placed to the command it stands for.
pub const COMPILERS: &str = "VANGO_SHIM_CC";
/// The file each compiler run appends its `Report` to, while a build script's run is being observed.
pub const REPORT: &str = "VANGO_SHIM_SCRIPT_REPORT";

/// The enclosing script's path roots, encoded as JSON.
pub const ROOTS: &str = "VANGO_SHIM_SCRIPT_ROOTS";

/// The socket the script selected before tracing.
pub const SOCKET: &str = "VANGO_SHIM_SCRIPT_SOCKET";

/// The private compiler socket for this script only.
pub const BROKER: &str = "VANGO_SHIM_CC_BROKER";

#[cfg(target_os = "linux")]
mod broker;
#[cfg(target_os = "linux")]
pub use broker::umask;
#[cfg(target_os = "linux")]
pub(crate) use broker::{Outcome, handle};

/// What one compiler run read, which the build script's run adds to its own inputs.
#[derive(Debug, Deserialize, Serialize)]
pub enum Report {
	Read {
		files: Vec<PathBuf>,
		env: Vec<String>,
		/// The worktree-owned roots its output names, such as debug info's working directory.
		roots: Vec<String>,
	},
	/// The script trace must supply all file inputs for this local assembly.
	Assembly { env: Vec<String> },
	/// A run that could have read or written what the shim cannot list, such as a link.
	Unsupported(String),
}

/// The command a compiler trampoline stands for, when this process is one.
pub fn invoked(args: &[OsString]) -> Option<String> {
	let compilers: BTreeMap<String, String> = serde_json::from_str(env::var(COMPILERS).ok()?.as_str()).ok()?;
	compilers.get(args.first()?.to_str()?).cloned()
}

/// How the key hashes a variable a C compiler driver reads, or `None` for one it ignores.
pub(crate) fn keyed_env(name: &str) -> Option<Keying> {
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
		// `cl` reads its language from `VSLANG`, which also changes the `/showIncludes` prefix.
		"VSLANG",
	];
	if matches!(name, "PATH" | "INCLUDE" | "EXTERNAL_INCLUDE") {
		Some(Keying::Located)
	} else if READ.contains(&name) || name.ends_with("_DEPLOYMENT_TARGET") || vango_cache::nix_var(name) {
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
	fn parse(chosen: &str, cwd: &Path) -> Self {
		let mut programs = Vec::new();
		let mut rest = Vec::new();
		// `cc` takes a variable naming an existing file as the compiler whole, as a path with spaces may be.
		if cwd.join(chosen).is_file() {
			programs.push(chosen.to_owned());
		} else {
			for word in chosen.split_whitespace() {
				if rest.is_empty() && !word.starts_with('-') {
					programs.push(word.to_owned());
				} else {
					rest.push(word.to_owned());
				}
			}
		}
		Self { programs, args: rest }
	}

	fn roots(&self, action: &Action, output: &str, debug: bool) -> Vec<&'static str> {
		let mut roots: Vec<_> = self
			.args
			.iter()
			.filter(|arg| *arg != output && **arg != format!("-o{output}"))
			.flat_map(|arg| action.named(arg.as_bytes()))
			.collect();
		if debug {
			roots.push("cwd");
		}
		roots.sort();
		roots.dedup();
		roots
	}

	/// The programs alone, without the arguments. The first runs from where `PATH` finds it: Windows would
	/// otherwise look in this executable's own directory first, where the trampoline named like it is.
	fn programs(&self) -> Command {
		let program = which(OsStr::new(&self.programs[0])).unwrap_or_else(|_| PathBuf::from(&self.programs[0]));
		let mut command = Command::new(program);
		command
			.args(&self.programs[1..])
			.env_remove(BROKER)
			.env_remove(COMPILERS)
			.env_remove(REPORT)
			.env_remove(ROOTS)
			.env_remove(SOCKET);
		command
	}

	fn command(&self) -> Command {
		let mut command = self.programs();
		command.args(&self.args);
		command
	}
}

/// The argument syntax a compiler takes, by its file name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Driver {
	Gnu,
	/// `cl.exe`, or `clang-cl` when `clang`.
	Msvc {
		clang: bool,
	},
}

impl Driver {
	/// The driver a program runs, by its file name in either separator, as Windows takes both.
	fn of(program: &str) -> Self {
		let name = program
			.rsplit(['/', '\\'])
			.next()
			.unwrap_or(program)
			.to_ascii_lowercase();
		match name.strip_suffix(".exe").unwrap_or(&name) {
			"cl" => Self::Msvc { clang: false },
			"clang-cl" => Self::Msvc { clang: true },
			_ => Self::Gnu,
		}
	}
}

/// What the arguments ask the compiler to do.
#[derive(Debug, Eq, PartialEq)]
enum Plan {
	/// Compile one source to one object, which the cache serves.
	Compile {
		source: String,
		output: String,
		debug: bool,
	},
	Assembly,
	/// Already refused by the script cache. Only these assembly jobs may leave the trace.
	UncachedAssembly {
		source: String,
		output: String,
	},
	/// Ask the compiler about itself, naming no source, as `cc` does with `-?`, which reads only the
	/// compiler.
	Probe,
	/// Preprocess one source, as `cc` does to tell GCC from Clang or to read a header's macros, which the
	/// shim runs uncached.
	Preprocess {
		source: String,
	},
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
	// Only prints what the driver runs.
	"-v",
	"-w",
	"-pipe",
	"-pedantic",
	"-pedantic-errors",
	"-ansi",
	"-pthread",
	"-nostdinc",
	"-nostdinc++",
];

/// Options that ask the compiler about itself, a `Plan::Probe` when no source is named.
const QUERIES: &[&str] = &[
	"--version",
	"-v",
	"-dumpversion",
	"-dumpfullversion",
	"-dumpmachine",
	"-###",
	"-?",
];

// GCC -MD records preprocessor includes but omits files read by the assembler itself.
const SOURCES: &[&str] = &["c", "cc", "cpp", "cxx", "c++", "C", "m", "mm"];

impl Plan {
	fn of(driver: Driver, args: &[String]) -> Self {
		match driver {
			Driver::Gnu => Self::gnu(args),
			Driver::Msvc { clang } => Self::msvc(args, clang),
		}
	}

	fn gnu(args: &[String]) -> Self {
		let source = |arg: &String| {
			!arg.starts_with(['-', '@'])
				&& Path::new(arg)
					.extension()
					.and_then(|ext| ext.to_str())
					.is_some_and(|ext| SOURCES.contains(&ext) || matches!(ext, "s" | "S"))
		};
		let mut language_override = false;
		let mut noexecstack = false;
		let mut forced = false;
		let mut query = false;
		let mut unsupported = None;
		let mut compile = false;
		let mut preprocess = false;
		let mut debug = false;
		let mut output = None;
		let mut sources = Vec::new();
		let mut args = args.iter();
		while let Some(arg) = args.next() {
			if let Some(flag) = VALUED.iter().find(|flag| arg.starts_with(*flag)) {
				let value = match &arg[flag.len()..] {
					"" => match args.next() {
						Some(value) if value.starts_with('@') => return Self::Unsupported(format!("argument {value}")),
						Some(value) => value.as_str(),
						None => return Self::Unsupported(format!("{flag} needs a value")),
					},
					joined => joined,
				};
				language_override |= *flag == "-x";
				if *flag == "-x" && value.starts_with("assembler") {
					return Self::Unsupported("assembler inputs are absent from the depfile".into());
				}
				if *flag == "-o" && output.replace(value.to_owned()).is_some() {
					return Self::Unsupported("multiple output options".into());
				}
			} else if QUERIES.contains(&arg.as_str()) || arg.starts_with("-print-") {
				query = true;
				// Only verbose mode can accompany a supported compile.
				if !PLAIN.contains(&arg.as_str()) {
					unsupported = Some(arg);
				}
			} else if arg == "-E" {
				preprocess = true;
			} else if PLAIN.contains(&arg.as_str()) {
				compile |= arg == "-c";
			} else if arg == "-Wa,--noexecstack" {
				noexecstack = true;
			} else if arg.strip_prefix("--include=").is_some_and(|name| !name.is_empty()) {
				forced = true;
			} else if FLAGS.iter().any(|prefix| arg.starts_with(prefix)) {
				if SIDE_FILES.iter().any(|prefix| arg.starts_with(prefix)) {
					return Self::Unsupported(format!("{arg} reads or writes a file of its own"));
				}
				// The last `-g` level wins; `-gz` only compresses it.
				if arg.starts_with("-g") && !arg.starts_with("-gz") {
					debug = arg != "-g0";
				}
			} else if arg.starts_with('-') && arg != "-" && arg != "--" {
				unsupported = Some(arg);
			} else if source(arg) {
				sources.push(arg.clone());
			} else {
				return Self::Unsupported(format!("argument {arg}"));
			}
		}
		if noexecstack || forced {
			if noexecstack
				&& !language_override
				&& compile && !preprocess
				&& unsupported.is_none()
				&& let [source] = sources.as_slice()
				&& (source.ends_with(".S") || source.ends_with(".s"))
				&& let Some(output) = output.filter(|name| name != "-" && !name.is_empty())
			{
				return Self::UncachedAssembly {
					source: source.clone(),
					output,
				};
			}
			return Self::Unsupported("unsupported assembler or forced include option".into());
		}
		if query && sources.is_empty() {
			return Self::Probe;
		}
		if let Some(arg) = unsupported {
			return Self::Unsupported(format!("argument {arg}"));
		}
		Self::single(
			preprocess,
			compile,
			sources,
			output.filter(|output| output != "-"),
			debug,
		)
	}

	/// The plan for one source: preprocessed, or compiled to one object.
	fn single(preprocess: bool, compile: bool, mut sources: Vec<String>, output: Option<String>, debug: bool) -> Self {
		if sources.len() != 1 {
			return Self::Unsupported("not a compile or preprocess of one source".into());
		}
		let source = sources.remove(0);
		let assembly = source.ends_with(".s") || source.ends_with(".S");
		match output {
			_ if preprocess && !assembly => Self::Preprocess { source },
			Some(_) if compile && assembly => Self::Assembly,
			Some(output) if compile => Self::Compile { source, output, debug },
			_ => Self::Unsupported("not a compile of one source to one object".into()),
		}
	}

	/// Plan `cl` or `clang-cl` arguments, spelled with `-` or `/`.
	fn msvc(args: &[String], clang: bool) -> Self {
		fn options(arg: &str) -> Option<&str> {
			arg.strip_prefix(['-', '/'])
		}
		let extensions: &[&str] = if clang { SOURCES } else { MSVC_SOURCES };
		let source = |arg: &str| {
			Path::new(arg)
				.extension()
				.and_then(|ext| ext.to_str())
				.is_some_and(|ext| extensions.contains(&ext))
		};
		if !args.iter().any(|arg| options(arg).is_none() && source(arg))
			&& args
				.iter()
				.filter_map(|arg| options(arg))
				.any(|option| MSVC_QUERIES.contains(&option))
		{
			return Self::Probe;
		}
		let mut compile = false;
		let mut preprocess = false;
		let mut debug = false;
		let mut output = None;
		let mut sources = Vec::new();
		let mut ended = false;
		let mut args = args.iter();
		while let Some(arg) = args.next() {
			let option = match options(arg) {
				Some(option) if !ended => option,
				_ => {
					if !source(arg) {
						return Self::Unsupported(format!("argument {arg}"));
					}
					sources.push(arg.clone());
					continue;
				}
			};
			if SIDE_FILES.iter().any(|prefix| option.starts_with(&prefix[1..])) {
				return Self::Unsupported(format!("{arg} reads or writes a file of its own"));
			}
			let valued = MSVC_VALUED
				.iter()
				.chain(if clang { CLANG_CL_VALUED } else { &[] })
				.find(|flag| option.starts_with(*flag));
			if let Some(flag) = valued {
				let joined = &option[flag.len()..];
				let joined = if *flag == "Fo" {
					joined.strip_prefix(':').unwrap_or(joined)
				} else {
					joined
				};
				let value = match joined {
					"" if *flag != "clang:" => match args.next() {
						Some(value) => value.as_str(),
						None => return Self::Unsupported(format!("{arg} needs a value")),
					},
					joined => joined,
				};
				match *flag {
					"Fo" if value.ends_with(['/', '\\']) => {
						return Self::Unsupported(format!("{arg} names a directory"));
					}
					"Fo" => output = Some(value.to_owned()),
					"Tc" | "Tp" => sources.push(value.to_owned()),
					// What `clang-cl` hands Clang as is takes the GCC-style flags `Plan::gnu` does, and
					// CodeView's object name.
					"Xclang" | "clang:"
						if !(PLAIN.contains(&value)
							|| value.starts_with("-object-file-name=")
							|| FLAGS.iter().any(|prefix| value.starts_with(prefix))
								&& !SIDE_FILES.iter().any(|prefix| value.starts_with(prefix))) =>
					{
						return Self::Unsupported(format!("{arg} {value}"));
					}
					_ => {}
				}
			} else if option == "-" {
				ended = true;
			} else if option == "c" {
				compile = true;
			} else if matches!(option, "E" | "EP") {
				preprocess = true;
			} else if option == "Z7" {
				debug = true;
			} else if !(MSVC_PLAIN.contains(&option)
				|| MSVC_FLAGS.iter().any(|prefix| option.starts_with(prefix))
				|| clang && CLANG_CL_FLAGS.iter().any(|prefix| option.starts_with(prefix)))
			{
				return Self::Unsupported(format!("argument {arg}"));
			}
		}
		Self::single(preprocess, compile, sources, output, debug)
	}
}

/// `cl` options, without their `-` or `/`, that ask the compiler about itself.
const MSVC_QUERIES: &[&str] = &["?", "help", "Bv", "-version", "-help"];

/// `cl` options whose value is joined or the next argument. `/Tc` and `/Tp` name a source.
const MSVC_VALUED: &[&str] = &["external:I", "FI", "Fo", "Tc", "Tp", "I", "D", "U"];

/// `clang-cl` options with a value: `/clang:` only joined, `-Xclang` only the next argument.
const CLANG_CL_VALUED: &[&str] = &["Xclang", "clang:", "imsvc", "vctoolsdir", "winsdkdir", "winsysroot"];

/// `cl` options that only change how the one source compiles.
const MSVC_PLAIN: &[&str] = &[
	"nologo",
	"Brepro",
	"bigobj",
	"utf-8",
	"validate-charset",
	"validate-charset-",
	"permissive",
	"permissive-",
	"sdl",
	"sdl-",
	"J",
	"TC",
	"TP",
	"FS",
	"MD",
	"MDd",
	"MT",
	"MTd",
	"showIncludes",
	"experimental:deterministic",
	"external:anglebrackets",
	"openmp",
	"openmp-",
];

/// `cl` option prefixes that only change how the one source compiles.
const MSVC_FLAGS: &[&str] = &[
	"O",
	"W",
	"w",
	"EH",
	"GR",
	"GS",
	"Gy",
	"Gw",
	"GF",
	"GL",
	"Gd",
	"Gr",
	"Gz",
	"Gv",
	"Gs",
	"Zc:",
	"Zl",
	"Zp",
	"Zo",
	"ZH:",
	"MP",
	"Q",
	"arch:",
	"std:",
	"source-charset:",
	"execution-charset:",
	"volatile:",
	"favor:",
	"fp:",
	"guard:",
	"external:W",
	"external:templates",
	"diagnostics:",
];

/// `clang-cl` option prefixes, beyond `cl`'s, that only change how the one source compiles.
const CLANG_CL_FLAGS: &[&str] = &["f", "m", "-target=", "-std="];

/// The sources `cl` compiles by extension; it takes any other file as a link input.
const MSVC_SOURCES: &[&str] = &["c", "cpp", "cxx"];

pub fn run(chosen: String, args: Vec<OsString>) -> ExitCode {
	let report = env::var_os(REPORT).map(PathBuf::from);
	let Invocation {
		programs,
		args: mut rest,
	} = Invocation::parse(&chosen, Path::new(""));
	let Some(compiler) = programs.last() else {
		eprintln!("vango-shim: the compiler command {chosen:?} names no program");
		return ExitCode::FAILURE;
	};
	let driver = Driver::of(compiler);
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
	#[cfg(target_os = "linux")]
	let offset = rest.len();
	rest.extend(args);
	let mut invocation = Invocation { programs, args: rest };
	let programs = &invocation.programs;
	let identity = std::cell::LazyCell::new(|| {
		programs
			.iter()
			.filter_map(|program| which(OsStr::new(program)).ok())
			.collect::<Vec<_>>()
	});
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
	let set = |vars: &[&str]| vars.iter().any(|var| env::var_os(var).is_some());
	let plan = match driver {
		Driver::Gnu if set(&["DEPENDENCIES_OUTPUT", "SUNPRO_DEPENDENCIES"]) => {
			Plan::Unsupported("the environment names a depfile".into())
		}
		Driver::Msvc { .. } if set(&["CL", "_CL_"]) => Plan::Unsupported("the environment adds cl arguments".into()),
		_ => Plan::of(driver, &invocation.args),
	};
	#[cfg(target_os = "linux")]
	if let Plan::Compile { output, .. } | Plan::UncachedAssembly { output, .. } = &plan
		&& let Some(socket) = env::var_os(BROKER)
	{
		match broker::request(&socket, &chosen, &invocation.args[offset..], output) {
			Ok(Some((code, files))) => {
				let report_line = match files {
					Ok((files, roots)) => Report::Read {
						files,
						env: keyed,
						roots,
					},
					Err(reason) => Report::Unsupported(reason),
				};
				tell(report.as_deref(), &report_line);
				return ExitCode::from(code);
			}
			Ok(None) => {
				tell(
					report.as_deref(),
					&Report::Unsupported(format!("broker declined {output}")),
				);
				return replace(invocation.command());
			}
			Err(error) => {
				tell(report.as_deref(), &Report::Unsupported(error.to_string()));
				let _ = writeln!(io::stderr(), "vango-shim: requesting compiler: {error}");
				return ExitCode::FAILURE;
			}
		}
	}
	let (source, output, debug) = match plan {
		Plan::Compile { source, output, debug } => (source, output, debug),
		Plan::UncachedAssembly { .. } => {
			tell(report.as_deref(), &Report::Unsupported("uncacheable assembly".into()));
			return replace(invocation.command());
		}
		Plan::Assembly => {
			tell(report.as_deref(), &Report::Assembly { env: keyed });
			return replace(invocation.command());
		}
		Plan::Probe => {
			crate::telemetry::probe();
			tell(report.as_deref(), &read(Ok(Default::default())));
			return replace(invocation.command());
		}
		Plan::Preprocess { source } => {
			tell(report.as_deref(), &read(unlisted(Path::new(&source), &invocation.args)));
			return replace(invocation.command());
		}
		Plan::Unsupported(reason) => {
			tell(report.as_deref(), &Report::Unsupported(reason));
			return replace(invocation.command());
		}
	};

	let action = Action::new(env::vars_os().collect()).map(Arc::new);
	let mut roots = Vec::new();
	match (&action, driver) {
		// The output can name any root its arguments do, as a source's path in `__FILE__` or a header's in
		// debug info, but for the object's own path; debug info also names the working directory.
		(Ok(action), Driver::Gnu) => {
			roots = invocation.roots(action, &output, debug);
		}
		// Every MSVC compile writes the roots it names under fixed names, cached or not, so its object
		// matches across worktrees.
		(Ok(action), Driver::Msvc { clang }) => match remap(action, clang, Path::new(&output)) {
			Ok(remap) => invocation.args.extend(remap),
			Err(error) => {
				eprintln!("vango-shim: compiling {output} uncached: {error}");
				tell(report.as_deref(), &Report::Unsupported(error));
				return replace(invocation.command());
			}
		},
		(Err(_), _) => {}
	}
	let uncached = |error: String| {
		eprintln!("vango-shim: compiling {output} uncached: {error}");
		tell(report.as_deref(), &Report::Unsupported(error));
		replace(invocation.command())
	};
	let action = match action {
		Ok(action) => action,
		Err(error) => return uncached(error),
	};
	let compile = Compile {
		action: action.clone(),
		invocation: &invocation,
		driver,
		source: PathBuf::from(&source),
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
	let cache = match Cache::select(env::var_os(SOCKET).as_deref().map(Path::new)) {
		Ok(cache) => cache,
		Err(error) => return uncached(error.to_string()),
	};
	match runtime.block_on(compile.serve(key, &cache, &mut Delivery::Local)) {
		Ok((code, files)) => {
			tell(report.as_deref(), &read(files));
			ExitCode::from(code)
		}
		Err(error) => uncached(error),
	}
}

/// The arguments that make an MSVC compile write each worktree-owned root it names as a fixed name, as
/// rustc's `--remap-path-prefix` does, so its object matches across worktrees. `cl` takes the first
/// `/pathmap` that matches, so the longest root goes first. `clang-cl` also records its command line and
/// the object's path in CodeView, which `-Xclang` drops and renames.
fn remap(action: &Action, clang: bool, output: &Path) -> Result<Vec<String>, String> {
	let mut args = Vec::new();
	let mut object = action.cwd.join(output);
	let mut mapped = false;
	for (name, root) in action.owned() {
		let raw = root.to_str().ok_or("a root path is not UTF-8")?;
		if raw.contains('=') {
			return Err(format!("the root {raw} holds `=`, which a path map cannot"));
		}
		let fixed = PathBuf::from(format!("{MAPPED}{name}"));
		if !mapped && let Ok(rest) = object.strip_prefix(root) {
			object = fixed.join(rest);
			mapped = true;
		}
		let fixed = fixed.display();
		args.push(match clang {
			true => format!("/clang:-ffile-prefix-map={raw}={fixed}"),
			false => format!("/pathmap:{raw}={fixed}"),
		});
	}
	if clang {
		let object = object.to_str().ok_or("the object path is not UTF-8")?;
		args.extend([
			"-Xclang".into(),
			"-gno-codeview-command-line".into(),
			"-Xclang".into(),
			format!("-object-file-name={object}"),
		]);
	} else {
		args.push("/experimental:deterministic".into());
	}
	Ok(args)
}

/// Where an MSVC compile's output names a worktree-owned root, as `\vango\target`.
const MAPPED: &str = r"\vango\";

/// What a run whose reads the compiler does not list, a preprocess or a failed compile, read beyond the
/// compiler: its source alone, when the source can name no other file. One that could may have looked
/// for a header that is missing, as a check for an optional library does, which no listing names.
fn unlisted(source: &Path, args: &[String]) -> Result<(Vec<PathBuf>, Vec<String>), String> {
	if let Some(arg) = args.iter().find(|arg| {
		["-include", "-imacros", "/FI", "-FI"]
			.iter()
			.any(|forced| arg.starts_with(forced))
	}) {
		return Err(format!("{arg} includes a file"));
	}
	let text = fs::read(source).map_err(|error| format!("reading {}: {error}", source.display()))?;
	if names_file(&text) {
		return Err(format!("{} could include a file", source.display()));
	}
	let source = std::path::absolute(source).map_err(|error| error.to_string())?;
	Ok((vec![source], Vec::new()))
}

/// Whether C source text could read a file other than itself through the preprocessor: an `#include`,
/// `#import`, `#embed`, `__has_include`, or `#pragma GCC dependency`. Backslashes, `??/`, and whitespace go
/// first, so a line splice cannot hide one.
fn names_file(text: &[u8]) -> bool {
	let mut squeezed = Vec::with_capacity(text.len());
	let mut rest = text;
	while let Some((&byte, tail)) = rest.split_first() {
		if rest.starts_with(b"??/") {
			rest = &rest[3..];
			continue;
		}
		if byte != b'\\' && !byte.is_ascii_whitespace() {
			squeezed.push(byte);
		}
		rest = tail;
	}
	[&b"include"[..], b"import", b"embed", b"dependency", b"incbin"]
		.iter()
		.any(|word| squeezed.windows(word.len()).any(|window| window == *word))
}

/// Append a line to the build script run's report, when one is being observed. A lost line would leave
/// the run another compile's inputs alone, so failing to write it fails the compile.
fn tell(report: Option<&Path>, line: &Report) {
	let Some(report) = report else {
		return;
	};
	if let Err(error) = crate::report::append(report, line) {
		eprintln!("vango-shim: reporting a compile to its build script: {error}");
		std::process::exit(1);
	}
}

type Inputs = Result<(Vec<PathBuf>, Vec<String>), String>;

enum Delivery {
	Local,
	#[cfg(target_os = "linux")]
	Broker(Box<broker::Reply>),
}

struct Compile<'a> {
	action: Arc<Action>,
	invocation: &'a Invocation,
	driver: Driver,
	source: PathBuf,
	output: PathBuf,
	identity: &'a [PathBuf],
	/// The worktree-owned roots the arguments tie the output to.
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
		#[cfg(target_os = "linux")]
		field(&umask()?.to_le_bytes());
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
			// MSVC joins a path to its option, as `/Fo<path>`, where a root starts mid-word.
			let (option, value) = match self.driver {
				Driver::Msvc { clang } => joined(arg, clang),
				Driver::Gnu => ("", arg.as_str()),
			};
			field(&[option.as_bytes(), &normalize(value.as_bytes())?].concat());
		}
		let mut keyed = keyed.to_vec();
		keyed.sort();
		for name in keyed {
			let value = action.var(&name).expect("keyed variable");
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
	async fn serve(&self, invocation: Digest, cache: &Cache, delivery: &mut Delivery) -> Result<(u8, Inputs), String> {
		let action = &self.action;
		let producer = match native::find(action, cache, invocation, action.cold()).await {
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
				match self.restore(hit, delivery).await {
					Ok(()) => return Ok((0, read)),
					Err(error) => {
						compile::lookup_error(&error);
						None
					}
				}
			}
			Found::Miss(producer) => producer,
		};
		let mut command = match delivery {
			Delivery::Local => self.invocation.command(),
			#[cfg(target_os = "linux")]
			Delivery::Broker(_) => broker::command(self),
		};
		// How the compiler lists the headers it read: GCC and Clang in a depfile, MSVC on stdout.
		let listing = match self.driver {
			Driver::Gnu => {
				let depfile = tempfile::Builder::new()
					.prefix(".vango-cc")
					.tempfile_in(action.state.dir())
					.map_err(|error| error.to_string())?
					.into_temp_path();
				command.arg("-MD").arg("-MF").arg(&depfile);
				Listing::Depfile(depfile)
			}
			Driver::Msvc { .. } => {
				let prefix = self.include_prefix()?;
				let asked = self.invocation.args[..]
					.iter()
					.any(|arg| matches!(arg.as_str(), "-showIncludes" | "/showIncludes"));
				if !asked {
					command.arg("/showIncludes");
				}
				Listing::Stdout { prefix, asked }
			}
		};
		crate::telemetry::executing();
		let started = SystemTime::now();
		let (status, cpu, mut stdout, stderr) = match delivery {
			#[cfg(target_os = "linux")]
			Delivery::Broker(reply) => reply.run(command).await.map_err(|error| error.to_string())?,
			Delivery::Local => {
				let mut child = command
					.stdout(Stdio::piped())
					.stderr(Stdio::piped())
					.spawn()
					.map_err(|error| format!("running {}: {error}", self.invocation.programs[0]))?;
				// MSVC's stdout holds the header list the shim strips, so it is forwarded once the compile ends.
				let forward: Box<dyn Write + Send> = match listing {
					Listing::Depfile(_) => Box::new(io::stdout()),
					Listing::Stdout { .. } => Box::new(io::sink()),
				};
				let stdout = compile::tee(child.stdout.take().expect("piped"), forward);
				let stderr = compile::tee(child.stderr.take().expect("piped"), io::stderr());
				let (status, cpu) = vango_cache::wait(&mut child).map_err(|error| error.to_string())?;
				let stdout = stdout.join().expect("tee thread").map_err(|error| error.to_string())?;
				let stderr = stderr.join().expect("tee thread").map_err(|error| error.to_string())?;
				(status, cpu, stdout, stderr)
			}
		};
		#[cfg(target_os = "linux")]
		if let Delivery::Broker(reply) = delivery {
			reply.stdout = stdout.clone();
			reply.stderr = stderr.clone();
		}
		let read = match &listing {
			Listing::Depfile(depfile) if status.success() => {
				// A listing the shim cannot read leaves the finished compile uncached rather than rerun.
				fs::read_to_string(depfile)
					.map_err(|error| format!("reading the compiler's depfile: {error}"))
					.and_then(|text| Depfile::parse(&text, Escaping::Make).map_err(|error| error.to_string()))
					.map(|depfile| depfile.inputs.into_iter().map(|input| action.cwd.join(input)).collect())
			}
			Listing::Depfile(_) => Ok(Vec::new()),
			Listing::Stdout { prefix, asked } => {
				let (headers, rest) = includes(&stdout, prefix);
				if !asked {
					stdout = rest;
				}
				io::stdout().write_all(&stdout).map_err(|error| error.to_string())?;
				headers.map(|headers| {
					std::iter::once(action.cwd.join(&self.source))
						.chain(headers.into_iter().map(|header| action.cwd.join(header)))
						.collect()
				})
			}
		};
		// A failed compile, as `cc`'s flag checks expect of some, may have failed to find a header, which no
		// listing names.
		if !status.success() {
			return Ok((
				status.code().and_then(|code| u8::try_from(code).ok()).unwrap_or(1),
				unlisted(&action.cwd.join(&self.source), &self.invocation.args),
			));
		}
		let read = match read {
			Ok(read) if !read.is_empty() => read,
			Ok(_) => return Ok((0, Err("the compiler wrote no depfile".into()))),
			Err(error) => return Ok((0, Err(error))),
		};
		let inputs = match self.inputs(&read, started) {
			Ok(inputs) => inputs,
			Err(reason) => return Ok((0, Err(reason))),
		};
		// An object can still name a root the arguments did not tie, as a path map left out.
		let object = match fs::read(action.cwd.join(&self.output)) {
			Ok(object) => object,
			Err(error) => return Ok((0, Err(format!("reading the object: {error}")))),
		};
		let mut roots = self.roots.clone();
		roots.extend(action.named(&object));
		roots.sort();
		roots.dedup();
		let ran = Ran {
			cpu,
			stdout: &stdout,
			stderr: &stderr,
		};
		match self.submission(invocation, inputs, &roots, ran) {
			Ok(submission) => match delivery {
				Delivery::Local => native::store(cache, producer, submission, &self.output.display().to_string()).await,
				#[cfg(target_os = "linux")]
				Delivery::Broker(reply) => {
					if let Err(error) = reply.stage(producer, submission, object) {
						return Ok((0, Err(error)));
					}
				}
			},
			Err(error) => eprintln!("vango-shim: not caching {}: {error}", self.output.display()),
		}
		let roots = roots.iter().map(|root| root.to_string()).collect();
		Ok((0, Ok((read, roots))))
	}

	/// The text `cl` puts before each header `/showIncludes` lists, which it localizes, learned from a probe
	/// compile once per compiler and `VSLANG`, as Ninja's `msvc_deps_prefix` names it.
	fn include_prefix(&self) -> Result<Vec<u8>, String> {
		let state = &self.action.state;
		let mut id = Hasher::new();
		for program in &self.invocation.programs {
			id.update(&(program.len() as u64).to_le_bytes())
				.update(program.as_bytes());
		}
		for path in self.identity {
			let digest = state
				.digest(path)
				.map_err(|error| format!("hashing {}: {error}", path.display()))?;
			id.update(digest.as_bytes());
		}
		id.update(env::var_os("VSLANG").unwrap_or_default().as_encoded_bytes());
		let dir = state.dir().join("cl-prefix");
		let known = dir.join(&id.finalize().to_hex()[..16]);
		if let Ok(prefix) = fs::read(&known) {
			return Ok(prefix);
		}
		let probe = tempfile::Builder::new()
			.prefix(".vango-cl")
			.tempdir_in(state.dir())
			.map_err(|error| error.to_string())?;
		let header = probe.path().join("vango-probe.h");
		let source = probe.path().join("vango-probe.c");
		let failed = |error: io::Error| format!("probing the /showIncludes prefix: {error}");
		fs::write(&header, "").map_err(failed)?;
		// An include names its file verbatim, with no escapes, and an absolute one prints absolute.
		let line = format!("#include \"{}\"\n", header.display());
		fs::write(&source, line).map_err(failed)?;
		let output = self
			.invocation
			.programs()
			.args(["/nologo", "/Zs", "/showIncludes"])
			.arg(&source)
			.current_dir(probe.path())
			.stdin(Stdio::null())
			.output()
			.map_err(failed)?;
		let prefix = output
			.stdout
			.split(|&byte| byte == b'\n')
			.find_map(|line| {
				let line = line.trim_ascii_end();
				if !line.ends_with(b"vango-probe.h") {
					return None;
				}
				// The header's path starts at its drive, the first `X:\` on the line.
				let start = line
					.windows(3)
					.position(|w| w[0].is_ascii_alphabetic() && w[1] == b':' && matches!(w[2], b'\\' | b'/'))?;
				Some(line[..start].trim_ascii_end().to_vec())
			})
			.filter(|prefix| !prefix.is_empty())
			.ok_or_else(|| {
				format!(
					"probing the /showIncludes prefix: the compiler listed no header\n{}",
					String::from_utf8_lossy(&output.stdout)
				)
			})?;
		fs::create_dir_all(&dir).map_err(failed)?;
		let staged = tempfile::NamedTempFile::new_in(&dir).map_err(failed)?;
		fs::write(staged.path(), &prefix).map_err(failed)?;
		staged.persist(&known).map_err(|error| failed(error.error))?;
		Ok(prefix)
	}

	async fn restore(&self, mut hit: CacheHit, delivery: &mut Delivery) -> vango_cache::Result<()> {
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
		let source = hit.source;
		hit.finish(true).await?;
		match delivery {
			Delivery::Local => {
				io::stdout().write_all(&stdout)?;
				io::stderr().write_all(&stderr)?;
			}
			#[cfg(target_os = "linux")]
			Delivery::Broker(reply) => {
				reply.stdout = stdout;
				reply.stderr = stderr;
			}
		}
		crate::telemetry::hit(source);
		Ok(())
	}

	fn inputs(&self, read: &[PathBuf], started: SystemTime) -> Result<BTreeMap<String, Digest>, String> {
		let action = &self.action;
		let content = match self.driver {
			Driver::Gnu | Driver::Msvc { clang: true } => Content::CSource,
			Driver::Msvc { clang: false } => Content::File,
		};
		let mut inputs = BTreeMap::new();
		for path in read {
			let metadata = fs::metadata(path).map_err(|error| format!("reading input {}: {error}", path.display()))?;
			if metadata.modified().map_err(|error| error.to_string())? > started {
				return Err(format!("input {} changed during the compile", path.display()));
			}
			let name = action
				.roots
				.normalize_str(path.to_str().ok_or("input path is not UTF-8")?)
				.map_err(|_| "input path holds a token")?;
			let digest = action
				.state
				.digest_input(path, &metadata, content)
				.map_err(|error| format!("checking input {}: {error}", path.display()))?;
			inputs.insert(format!("file:{name}"), digest);
		}
		Ok(inputs)
	}

	fn submission(
		&self,
		invocation: Digest,
		mut inputs: BTreeMap<String, Digest>,
		roots: &[&str],
		ran: Ran,
	) -> Result<Submission, String> {
		let Ran { cpu, stdout, stderr } = ran;
		let action = &self.action;
		let object = action.cwd.join(&self.output);
		action
			.tie(roots.iter().copied(), &mut inputs)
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
			local_only: false,
			key: native::key(invocation, &inputs),
			observation: Some(Observation { invocation, inputs }),
			cpu_time: cpu,
			outputs,
		})
	}
}

/// An MSVC argument split into a valued option and the value joined to it, or `("", arg)`.
fn joined(arg: &str, clang: bool) -> (&str, &str) {
	let Some(option) = arg.strip_prefix(['-', '/']) else {
		return ("", arg);
	};
	let flag = MSVC_VALUED
		.iter()
		.chain(if clang { CLANG_CL_VALUED } else { &[] })
		.find(|flag| option.starts_with(*flag));
	match flag {
		Some(flag) => {
			let mut at = 1 + flag.len();
			if *flag == "Fo" && arg[at..].starts_with(':') {
				at += 1;
			}
			arg.split_at(at)
		}
		None => ("", arg),
	}
}

/// What a compile that ran left.
struct Ran<'a> {
	cpu: std::time::Duration,
	stdout: &'a [u8],
	stderr: &'a [u8],
}

/// How a compile lists the headers it read.
enum Listing {
	Depfile(tempfile::TempPath),
	/// `/showIncludes` lines on stdout, which the shim strips unless the arguments `asked` for them.
	Stdout {
		prefix: Vec<u8>,
		asked: bool,
	},
}

/// The headers `/showIncludes` listed in a compile's stdout, and the stdout without them.
fn includes(stdout: &[u8], prefix: &[u8]) -> (Result<Vec<PathBuf>, String>, Vec<u8>) {
	let mut headers = Ok(Vec::new());
	let mut rest = Vec::new();
	for line in stdout.split_inclusive(|&byte| byte == b'\n') {
		match line.strip_prefix(prefix) {
			Some(path) => match (&mut headers, std::str::from_utf8(path.trim_ascii())) {
				(Ok(headers), Ok(path)) => headers.push(PathBuf::from(path)),
				(Ok(_), Err(_)) => headers = Err("a header path is not UTF-8".to_owned()),
				(Err(_), _) => {}
			},
			None => rest.extend_from_slice(line),
		}
	}
	(headers, rest)
}

#[cfg(test)]
mod test;
