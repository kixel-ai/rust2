//! The shim as rustc's linker: run the real linker with the flag its flavor uses to report every file it
//! read, since rustc discards a successful linker's output.

use std::{
	env,
	ffi::OsString,
	fs,
	io::{self, BufRead, Write},
	path::{Path, PathBuf},
	process::{Command, ExitCode, Stdio},
};

use serde::{Deserialize, Serialize};

use crate::{depfile, exit, which};

/// The linker rustc would have run, as the wrapper found it.
pub const LINKER: &str = "VANGO_SHIM_LINKER";
/// The file each link appends its `Report` to.
pub const REPORT: &str = "VANGO_SHIM_LINK_REPORT";
/// The target triple, which picks the reporting flag for a C compiler driver.
pub const TARGET: &str = "VANGO_SHIM_TARGET";

/// One successful link's inputs, or why it could not report them.
#[derive(Debug, Deserialize, Serialize)]
pub enum Report {
	Inputs { linker: PathBuf, inputs: Vec<PathBuf> },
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
	Unsupported(String),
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
			(None, "link" | "lld-link") => Self::Unsupported("MSVC linkers are not supported yet".into()),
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

/// A C or C++ compiler driver, which forwards `-Wl,` arguments to its linker.
fn driver(stem: &str) -> bool {
	["cc", "gcc", "clang", "c++", "g++", "clang++"]
		.iter()
		.any(|name| stem == *name || stem.ends_with(&format!("-{name}")))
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
	let var = |name| env::var(name).map_err(|_| io::Error::other(format!("{name} is not set")));
	let (linker, report, target) = (var(LINKER)?, PathBuf::from(var(REPORT)?), var(TARGET)?);
	let args = &args[1..];
	let method = Method::detect(&linker, args, &target);
	let listing = tempfile::Builder::new()
		.prefix(".vango-link")
		.tempfile_in(report.parent().unwrap_or(Path::new(".")))?
		.into_temp_path();
	let mut command = Command::new(&linker);
	command
		.args(args)
		.env_remove(LINKER)
		.env_remove(REPORT)
		.env_remove(TARGET);
	let listed = listing.as_os_str();
	match &method {
		Method::DepFile { driver: true } => command.arg(concat_os("-Wl,--dependency-file=", listed)),
		Method::DepFile { driver: false } => command.arg(concat_os("--dependency-file=", listed)),
		Method::DependencyInfo { driver: true } => command.arg(concat_os("-Wl,-dependency_info,", listed)),
		Method::DependencyInfo { driver: false } => command.arg("-dependency_info").arg(listed),
		Method::Trace => command.arg("--trace").stdout(Stdio::piped()),
		Method::Unsupported(_) => &mut command,
	};
	let mut child = command.spawn()?;
	let traced = match child.stdout.take() {
		Some(stdout) => io::BufReader::new(stdout).lines().collect::<io::Result<Vec<_>>>()?,
		None => Vec::new(),
	};
	let status = child.wait()?;
	if !status.success() {
		return Ok(exit(status));
	}
	let inputs = match method {
		Method::DepFile { .. } => Ok(depfile::Make::parse(&fs::read_to_string(&listing)?).inputs),
		Method::DependencyInfo { .. } => depfile::dependency_info(&fs::read(&listing)?).map_err(String::from),
		// An archive member prints as `archive(member)`.
		Method::Trace => Ok(traced
			.into_iter()
			.map(
				|line| match line.strip_suffix(')').and_then(|line| line.rsplit_once('(')) {
					Some((archive, _)) => archive.to_owned(),
					None => line,
				},
			)
			.collect()),
		Method::Unsupported(reason) => Err(reason),
	};
	let report_line = match inputs {
		Ok(inputs) => Report::Inputs {
			linker: which(OsString::from(&linker).as_ref())?,
			inputs: inputs.into_iter().map(PathBuf::from).collect(),
		},
		Err(reason) => Report::Unsupported(reason),
	};
	let mut line = serde_json::to_vec(&report_line)?;
	line.push(b'\n');
	fs::OpenOptions::new()
		.append(true)
		.create(true)
		.open(&report)?
		.write_all(&line)?;
	Ok(ExitCode::SUCCESS)
}

fn concat_os(prefix: &str, path: &std::ffi::OsStr) -> OsString {
	let mut arg = OsString::from(prefix);
	arg.push(path);
	arg
}

#[cfg(test)]
mod test;
