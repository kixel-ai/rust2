//! The shim as rustc's linker: run the real linker with the flag its flavor uses to report every file it
//! read, since rustc discards a successful linker's output.

use std::{
	env,
	ffi::OsString,
	fs,
	io::{self, Write},
	path::{Path, PathBuf},
	process::{Command, ExitCode, Stdio},
};

use serde::{Deserialize, Serialize};

use vango_cache::{Depfile, Escaping};

use crate::exit;

/// The trampoline the wrapper passed as `-C linker`. Rustc's other children, such as a proc macro running
/// `cargo`, inherit these variables, so only a process started by this path links.
pub const TRAMPOLINE: &str = "VANGO_SHIM_TRAMPOLINE";
/// The linker rustc would have run, resolved by the wrapper to the file it keyed.
pub const LINKER: &str = "VANGO_SHIM_LINKER";
/// The file each link appends its `Report` to.
pub const REPORT: &str = "VANGO_SHIM_LINK_REPORT";
/// The target triple, which picks the reporting flag for a C compiler driver.
pub const TARGET: &str = "VANGO_SHIM_TARGET";
/// The default install name for an Apple proc macro.
pub const PROC_MACRO: &str = "VANGO_SHIM_PROC_MACRO";

/// One successful link's inputs, or why it could not report them.
#[derive(Debug, Deserialize, Serialize)]
pub enum Report {
	Inputs(Vec<PathBuf>),
	Unsupported(String),
}

/// How a linker reports what it read.
#[derive(Debug, Eq, PartialEq)]
pub enum Method {
	/// lld, GNU ld 2.35+, and mold write a Makefile depfile.
	DepFile {
		driver: bool,
	},
	/// Apple ld64 writes its binary `-dependency_info`.
	DependencyInfo {
		driver: bool,
	},
	/// wasm-ld has no depfile, but `--trace` prints each input on stdout.
	Trace,
	/// COFF linkers list resolved inputs, including libraries selected through /DEFAULTLIB.
	Coff {
		msvc: bool,
	},
	Unsupported(String),
}

/// Outside a developer shell rustc can choose a different linker through the registry.
pub fn discoverable(target: &str) -> bool {
	!target.ends_with("-msvc")
		|| crate::native::msvc_arch(target)
			.is_some_and(|arch| env::var_os("VSCMD_ARG_TGT_ARCH").is_some_and(|value| value == arch))
}

/// Without a linker report, every library is a potential input.
pub fn msvc_libraries(state: &crate::State, field: impl FnMut(&[u8])) -> Result<(), String> {
	msvc_search(Some(state), field)
}

/// The shim verifies the contents of searched libraries through the linker's report.
pub(crate) fn msvc_library_listing(field: impl FnMut(&[u8])) -> Result<(), String> {
	msvc_search(None, field)
}

fn msvc_search(state: Option<&crate::State>, mut field: impl FnMut(&[u8])) -> Result<(), String> {
	// A new library earlier in LIB can shadow a previously selected one.
	let lib = env::var_os("LIB").ok_or("unsupported MSVC library path")?;
	let mut dirs = env::split_paths(&lib)
		.filter(|dir| !dir.as_os_str().is_empty())
		.peekable();
	if dirs.peek().is_none() {
		return Err("unsupported MSVC library path".into());
	}
	for dir in dirs {
		if !dir.is_absolute() {
			return Err("unsupported MSVC library path".into());
		}
		field(dir.as_os_str().as_encoded_bytes());
		if !dir.try_exists().map_err(|error| error.to_string())? {
			field(b"absent");
			continue;
		}
		field(b"present");
		for name in crate::native::files(&dir)? {
			field(name.as_bytes());
			if let Some(state) = state {
				field(
					state
						.digest(&dir.join(name))
						.map_err(|error| error.to_string())?
						.as_bytes(),
				);
			}
		}
	}
	Ok(())
}

impl Method {
	/// Pick from the linker's name, an lld `-flavor` argument, and the target, as rustc does.
	pub fn detect(linker: &str, args: &[OsString], target: &str) -> Self {
		let stem = Path::new(linker)
			.file_stem()
			.and_then(|stem| stem.to_str())
			.unwrap_or_default();
		let flavor = match args {
			[flag, flavor, ..] if flag == "-flavor" => flavor.to_str(),
			_ => None,
		};
		let apple = target.contains("-apple-");
		let has = |flag: &str| args.iter().any(|arg| arg == flag);
		match (flavor, stem) {
			(Some("link"), _) => Self::Coff { msvc: false },
			(Some("wasm"), _) => Self::Trace,
			(Some("gnu" | "ld"), _) => Self::DepFile { driver: false },
			(Some("darwin" | "ld64"), _) => Self::DependencyInfo { driver: false },
			(Some(flavor), _) => Self::Unsupported(format!("lld flavor {flavor}")),
			(None, "wasm-ld") => Self::Trace,
			(None, "rust-lld" | "lld") if target.starts_with("wasm") => Self::Trace,
			(None, "ld64" | "ld64.lld") => Self::DependencyInfo { driver: false },
			(None, "ld" | "ld.lld" | "ld.bfd" | "ld.mold" | "mold") if apple && stem == "ld" => {
				Self::DependencyInfo { driver: false }
			}
			(None, "ld" | "ld.lld" | "ld.bfd" | "ld.mold" | "mold") => Self::DepFile { driver: false },
			(None, "ld.gold") => Self::Unsupported("gold writes no depfile".into()),
			(None, "link") if target.ends_with("-msvc") => Self::Coff { msvc: true },
			(None, "lld-link") => Self::Coff { msvc: false },
			(None, stem) if driver(stem) => {
				if has("-fuse-ld=gold") {
					Self::Unsupported("gold writes no depfile".into())
				} else if apple {
					Self::DependencyInfo { driver: true }
				} else if target.starts_with("wasm") || target.contains("-msvc") {
					Self::Unsupported(format!("C driver {stem} for {target}"))
				} else {
					Self::DepFile { driver: true }
				}
			}
			(None, stem) if stem.ends_with("-ld") => Self::DepFile { driver: false },
			(None, stem) => Self::Unsupported(format!("unknown linker {stem}")),
		}
	}
}

/// A C or C++ compiler driver, which forwards `-Xlinker` arguments to its linker.
fn driver(stem: &str) -> bool {
	["cc", "gcc", "clang", "c++", "g++", "clang++"]
		.iter()
		.any(|name| stem == *name || stem.ends_with(&format!("-{name}")))
}

/// Whether this process is rustc running the trampoline, rather than another child that inherited its
/// environment.
pub fn invoked(args: &[OsString]) -> bool {
	env::var_os(TRAMPOLINE).is_some_and(|trampoline| args.first() == Some(&trampoline))
}

/// Run as the linker. Rustc reports a failure with the linker's own output, so this only adds a flag.
pub fn run(args: Vec<OsString>) -> ExitCode {
	match link(args) {
		Ok(code) => code,
		Err(error) => {
			eprintln!("vango-shim: linking: {error}");
			ExitCode::FAILURE
		}
	}
}

fn link(args: Vec<OsString>) -> io::Result<ExitCode> {
	let var = |name| env::var_os(name).ok_or_else(|| io::Error::other(format!("{name} is not set")));
	let (linker, report) = (PathBuf::from(var(LINKER)?), PathBuf::from(var(REPORT)?));
	let target = var(TARGET)?
		.into_string()
		.map_err(|_| io::Error::other("the target is not UTF-8"))?;
	let args = &args[1..];
	let method = Method::detect(&linker.to_string_lossy(), args, &target);
	let listing = tempfile::Builder::new()
		.prefix(".vango-link")
		.tempfile_in(report.parent().unwrap_or(Path::new(".")))?
		.into_temp_path();
	// The wrapper resolved the linker to a path, since a bare name could find this trampoline again, as
	// Windows searches the running executable's directory first.
	let mut command = Command::new(&linker);
	// Set the ID before ld64 signs the dylib. Both clang and ld64 take the last
	// install name, so put the default before caller flags (including response
	// files), but after lld's required leading flavor selector.
	let mut args = args;
	if matches!(method, Method::DependencyInfo { .. })
		&& let Some(name) = env::var_os(PROC_MACRO)
	{
		if let [flag, flavor, rest @ ..] = args
			&& flag == "-flavor"
		{
			command.args([flag, flavor]);
			args = rest;
		}
		command.arg("-install_name").arg(name);
	}
	command
		.args(args)
		.env_remove(TRAMPOLINE)
		.env_remove(LINKER)
		.env_remove(REPORT)
		.env_remove(TARGET)
		.env_remove(PROC_MACRO);
	configure(&mut command, &method, &listing)?;
	finish(command, method, &listing, &report)
}

/// Attach the selected linker's input-listing flags to an existing command.
pub fn configure(command: &mut Command, method: &Method, listing: &Path) -> io::Result<()> {
	let listed = listing.as_os_str();
	// ld64 otherwise puts absolute object paths in the Mach-O debug map, even when
	// rustc remaps source paths. Resolve the objects from the restoring workspace.
	if let Method::DependencyInfo { driver } = method {
		let prefix = env::current_dir()?.join("");
		if *driver {
			command.args(["-Xlinker", "-oso_prefix", "-Xlinker"]);
		} else {
			command.arg("-oso_prefix");
		}
		command.arg(prefix);
	}
	// `-Xlinker` forwards one argument whole, where `-Wl,` would split a path at its commas.
	match method {
		Method::DepFile { driver: true } => command.arg("-Xlinker").arg(concat_os("--dependency-file=", listed)),
		Method::DepFile { driver: false } => command.arg(concat_os("--dependency-file=", listed)),
		Method::DependencyInfo { driver: true } => {
			command.args(["-Xlinker", "-dependency_info", "-Xlinker"]).arg(listed)
		}
		Method::DependencyInfo { driver: false } => command.arg("-dependency_info").arg(listed),
		Method::Coff { msvc } => {
			if *msvc {
				// The report parser recognizes the English "Searching " prefix.
				command.env("VSLANG", "1033").arg("/VERBOSE:LIB").stdout(Stdio::piped());
			}
			command.arg(concat_os("/LINKREPROFULLPATHRSP:", listed))
		}
		Method::Trace => command.arg("--trace").stdout(Stdio::piped()),
		Method::Unsupported(_) => command,
	};
	Ok(())
}

/// Run an already configured linker and append its inputs to the enclosing compile's report.
pub fn finish(mut command: Command, method: Method, listing: &Path, report: &Path) -> io::Result<ExitCode> {
	let mut child = command.spawn()?;
	let mut traced = Vec::new();
	let read = match child.stdout.take() {
		Some(mut stdout) => io::Read::read_to_end(&mut stdout, &mut traced).map(drop),
		None => Ok(()),
	};
	let status = child.wait()?;
	if !status.success() {
		io::stdout().write_all(&traced)?;
		return Ok(exit(status));
	}
	// The link succeeded, so nothing past here fails it: a report it cannot read makes it uncacheable.
	let line = match read
		.map_err(|error| error.to_string())
		.and_then(|()| inputs(method, listing, traced))
	{
		Ok(inputs) if inputs.is_empty() => Report::Unsupported("the linker reported no inputs".into()),
		Ok(inputs) => Report::Inputs(inputs),
		Err(reason) => Report::Unsupported(reason),
	};
	// A lost report would leave the wrapper another link's inputs alone, so failing to write it fails.
	crate::report::append(report, &line)?;
	Ok(ExitCode::SUCCESS)
}

/// Parse a completed linker listing or trace.
pub fn inputs(method: Method, listing: &Path, traced: Vec<u8>) -> Result<Vec<PathBuf>, String> {
	let read = |listing| fs::read(listing).map_err(|error| format!("reading the linker's report: {error}"));
	let inputs = match method {
		Method::DepFile { .. } => {
			let text = String::from_utf8(read(listing)?).map_err(|_| "the linker's depfile is not UTF-8")?;
			// A partial final rule can parse as a shorter, valid list of inputs.
			if !text.ends_with('\n') || text.lines().next_back().is_some_and(|line| line.ends_with('\\')) {
				return Err("truncated linker depfile".into());
			}
			Depfile::parse(&text, Escaping::Make)
				.map_err(|error| error.to_string())?
				.inputs
		}
		Method::DependencyInfo { .. } => {
			Depfile::ld64(&read(listing)?)
				.map_err(|error| error.to_string())?
				.inputs
		}
		Method::Coff { msvc } => {
			let mut paths = coff_inputs(&read(listing)?)?;
			if msvc {
				let verbose = String::from_utf8(traced).map_err(|_| "link.exe output is not UTF-8")?;
				for line in verbose.lines() {
					if let Some(path) = line.trim().strip_prefix("Searching ").and_then(|s| s.strip_suffix(':')) {
						paths.push(path.to_owned());
					}
				}
			}
			paths
		}
		// An archive member prints as `archive(member)`.
		Method::Trace => String::from_utf8(traced)
			.map_err(|_| "the linker's trace is not UTF-8")?
			.lines()
			.map(
				|line| match line.strip_suffix(')').and_then(|line| line.rsplit_once('(')) {
					Some((archive, _)) => archive.to_owned(),
					None => line.to_owned(),
				},
			)
			.collect(),
		Method::Unsupported(reason) => return Err(reason),
	};
	Ok(inputs.into_iter().map(PathBuf::from).collect())
}

/// Both link.exe and lld-link write one quoted absolute path per line. LLD retains the
/// /defaultlib: prefix inside the quotes for libraries selected by directives in objects.
fn coff_inputs(bytes: &[u8]) -> Result<Vec<String>, String> {
	// MSVC emits UTF-16LE with a BOM, while LLD emits UTF-8.
	let decoded;
	let text = if let Some(bytes) = bytes.strip_prefix(&[0xff, 0xfe]) {
		let (words, tail) = bytes.as_chunks::<2>();
		if !tail.is_empty() {
			return Err("truncated COFF input report".into());
		}
		decoded = char::decode_utf16(words.iter().copied().map(u16::from_le_bytes))
			.collect::<Result<String, _>>()
			.map_err(|_| "invalid UTF-16 COFF input report")?;
		&decoded
	} else {
		std::str::from_utf8(bytes).map_err(|_| "COFF input report is not UTF-8")?
	};
	let mut paths = Vec::new();
	for line in text.trim_start_matches('\u{feff}').lines() {
		let path = line
			.strip_prefix('"')
			.and_then(|s| s.strip_suffix('"'))
			.ok_or("invalid COFF input record")?;
		let path = path
			.strip_prefix("/defaultlib:")
			.or_else(|| path.strip_prefix("/natvis:"))
			.unwrap_or(path);
		if !Path::new(path).is_absolute() || path.contains('"') {
			return Err("invalid COFF input path".into());
		}
		paths.push(path.to_owned());
	}
	if paths.is_empty() {
		return Err("empty COFF input report".into());
	}
	Ok(paths)
}

fn concat_os(prefix: &str, path: &std::ffi::OsStr) -> OsString {
	let mut arg = OsString::from(prefix);
	arg.push(path);
	arg
}

#[cfg(test)]
mod test;
