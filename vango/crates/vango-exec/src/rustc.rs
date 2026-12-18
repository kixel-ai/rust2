//! What one rustc invocation compiles, from the arguments Cargo passed its wrapper.

use std::{
	ffi::OsString,
	fs,
	path::{Path, PathBuf},
};

/// Options whose value is the next argument when not joined with `=`.
const VALUED: &[&str] = &[
	"--cfg",
	"--check-cfg",
	"-L",
	"-l",
	"--crate-type",
	"--crate-name",
	"--edition",
	"--emit",
	"--print",
	"-o",
	"--out-dir",
	"--explain",
	"--target",
	"-W",
	"--warn",
	"-A",
	"--allow",
	"-D",
	"--deny",
	"-F",
	"--forbid",
	"--force-warn",
	"--cap-lints",
	"-C",
	"--codegen",
	"-Z",
	"--error-format",
	"--json",
	"--color",
	"--diagnostic-width",
	"--remap-path-prefix",
	"--remap-path-scope",
	"--env-set",
	"--extern",
	"--sysroot",
];

/// Cargo's call: the programs it named, then rustc's own arguments.
pub struct Call {
	/// A workspace wrapper, when Cargo chained one, then the compiler.
	pub programs: Vec<OsString>,
	/// Rustc's arguments as Cargo passed them, argfiles unread.
	pub args: Vec<OsString>,
}

impl Call {
	/// Split `[shim, program, (program,) args...]`. Cargo puts `RUSTC_WORKSPACE_WRAPPER` before rustc, and
	/// starts rustc's own arguments with an option, so a second leading non-option is the compiler.
	pub fn split(mut argv: Vec<OsString>) -> Option<Self> {
		if argv.len() < 2 {
			return None;
		}
		argv.remove(0);
		let chained = argv.get(1).is_some_and(|arg| {
			let arg = arg.to_string_lossy();
			!arg.starts_with('-') && !arg.starts_with('@') && !arg.ends_with(".rs")
		});
		let args = argv.split_off(if chained { 2 } else { 1 });
		Some(Self { programs: argv, args })
	}

	/// The compiler, after any workspace wrapper.
	pub fn compiler(&self) -> &OsString {
		self.programs.last().expect("a call names a compiler")
	}
}

/// How the key hashes an argument or environment value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Keying {
	/// Root paths in it become tokens, since it only locates inputs and outputs.
	Located,
	/// Hashed as written, since the output can embed it, as a linker's `-rpath` does.
	Embedded,
}

/// The program a unit runs, which decides what it writes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tool {
	/// Rustc, whose outputs in `--out-dir` start with the stem, as written.
	Rustc,
	/// Rustdoc writing `<stem>.json`, which names extern crates by absolute path, so it is stored with path
	/// tokens. Rustdoc writes no dep-info alongside JSON, so a second run with `--emit=dep-info` reports it.
	RustdocJson,
	/// Rustdoc writing one crate into a private directory before merging its parts.
	RustdocHtml,
}

/// A compile the cache can serve.
#[derive(Debug)]
pub struct Unit {
	pub tool: Tool,
	/// Rustc's arguments with argfiles read, which the key hashes.
	pub args: Vec<(Keying, String)>,
	pub out_dir: PathBuf,
	/// Rustc output prefix (after an optional `lib`), or the documented crate name.
	pub stem: String,
	pub target: Option<String>,
	pub sysroot: Option<PathBuf>,
	/// The linker rustc would run, when the crate links: `-C linker`'s, or `None` for the target default.
	pub link: Option<Option<String>>,
	/// Whether rustc links a proc macro dylib (a test harness is an executable).
	pub proc_macro: bool,
	/// `-C incremental`'s directory, whose session files change no output.
	pub incremental: Option<PathBuf>,
	/// `-L dependency=` and `-L crate=` directories, where rustc finds crates `--extern` does not name.
	pub crates: Vec<PathBuf>,
	pub externs: Vec<PathBuf>,
	/// Static native libraries rustc may bundle into an rlib itself: each `-l static` one, and every
	/// archive in a native search directory under the crate's own build script's `OUT_DIR`, since a
	/// `#[link(kind = "static")]` in the source names one without an argument. Cargo passes a `-sys`
	/// crate's search directories to all of its dependents too, whose archives there are not theirs.
	pub statics: Vec<PathBuf>,
	/// Whether the shim may remap the working directory to `.`: Cargo passes a relative source only when it
	/// runs rustc from the workspace root, and the arguments set no remapping of their own.
	pub remap_cwd: bool,
	/// Rustc computes rpaths from the original output and dependency locations.
	pub rpath: bool,
}

impl Unit {
	/// Read the arguments, given the `OUT_DIR` Cargo sets for a crate with a build script, or say why the
	/// call passes through uncached.
	pub fn plan(args: &[OsString], build_out: Option<&Path>) -> Result<Self, String> {
		let args = expand(args)?;
		let mut keyed = Vec::with_capacity(args.len());
		let mut crate_name = None;
		let mut out_dir = None;
		let mut extra = String::new();
		let mut target = None;
		let mut sysroot = None;
		let mut crate_types = Vec::new();
		let mut emits = Vec::new();
		let mut test = false;
		let mut linker = None;
		let mut incremental = None;
		let mut externs = Vec::new();
		let mut search = Vec::new();
		let mut crates = Vec::new();
		let mut statics = Vec::new();
		let mut remaps = false;
		let mut rpath = false;
		let mut relative_source = false;
		let mut args = args.into_iter();
		while let Some(arg) = args.next() {
			let Some((flag, joined)) = valued(&arg) else {
				match arg.as_str() {
					"--test" => test = true,
					"-" => return Err("reads stdin".into()),
					"-V" | "-vV" | "--version" | "-h" | "--help" => return Err("not a compile".into()),
					source if !source.starts_with('-') => relative_source = Path::new(source).is_relative(),
					_ => {}
				}
				keyed.push((Keying::Located, arg));
				continue;
			};
			let value = match joined {
				Some(value) => value.to_owned(),
				None => args.next().ok_or(format!("{flag} needs a value"))?,
			};
			// Rustc spells `-C` and `-Z` options with `_` and accepts `-` for it.
			let option = matches!(flag, "-C" | "--codegen" | "-Z")
				.then_some(&value)
				.and_then(|value| value.split_once('='))
				.map(|(option, value)| (option.replace('-', "_"), value));
			// A linker argument can reach the output, as `-Wl,-rpath,<dir>` does.
			let embedded = option.as_ref().is_some_and(|(option, _)| option.contains("link_arg"));
			remaps |= flag.starts_with("--remap-path-")
				|| option.as_ref().is_some_and(|(option, _)| option.starts_with("remap_"));
			rpath |= matches!(flag, "-C" | "--codegen") && value.split('=').next() == Some("rpath");
			match flag {
				"--crate-name" => crate_name = Some(value.clone()),
				"--out-dir" => out_dir = Some(PathBuf::from(&value)),
				"--target" => target = Some(value.clone()),
				"--sysroot" => sysroot = Some(PathBuf::from(&value)),
				"--crate-type" => crate_types.extend(value.split(',').map(str::to_owned)),
				"--emit" => emits.extend(value.split(',').map(str::to_owned)),
				"--print" | "--explain" => return Err("prints".into()),
				"-o" => return Err("names its output file".into()),
				"-C" | "--codegen" => match option.as_ref().map(|(option, value)| (option.as_str(), *value)) {
					Some(("extra_filename", value)) => extra = value.to_owned(),
					Some(("linker", value)) => linker = Some(value.to_owned()),
					Some(("incremental", value)) => incremental = Some(PathBuf::from(value)),
					_ => {}
				},
				"--extern" => {
					// `[opts:]name[=path]`; a bare name resolves through `-L` and reads nothing new.
					if let Some((_, path)) = value.split_once('=') {
						externs.push(PathBuf::from(path));
					}
				}
				"-L" => {
					if let Some(dir) = native_dir(&value) {
						search.push(dir);
					} else if let Some(("dependency" | "crate", dir)) = value.split_once('=') {
						crates.push(PathBuf::from(dir));
					}
				}
				"-l" => {
					let (kind, name) = value.split_once('=').unwrap_or(("dylib", &value));
					let name = name.split_once(':').map_or(name, |(name, _)| name);
					if kind.split(':').next() == Some("static") {
						statics.push(name.to_owned());
					}
				}
				_ => {}
			}
			let keying = if embedded { Keying::Embedded } else { Keying::Located };
			match joined {
				Some(_) => keyed.push((keying, arg)),
				None => keyed.extend([(Keying::Located, arg), (keying, value)]),
			}
		}
		let crate_name = crate_name.ok_or("names no crate")?;
		if crate_name == "___" {
			return Err("probes the compiler".into());
		}
		let out_dir = out_dir.ok_or("names no output directory")?;
		if emits.iter().any(|emit| emit.contains('=')) {
			return Err("emits to a named path".into());
		}
		if !emits.iter().any(|emit| emit == "dep-info") {
			return Err("writes no dep-info".into());
		}
		let links = emits.iter().any(|emit| emit == "link")
			&& (test
				|| crate_types
					.iter()
					.any(|kind| matches!(kind.as_str(), "bin" | "dylib" | "cdylib" | "proc-macro")));
		let mut statics = statics
			.into_iter()
			.map(|name| find_static(&search, &name))
			.collect::<Result<Vec<_>, _>>()?;
		let own: Vec<PathBuf> = search
			.into_iter()
			.filter(|dir| build_out.is_some_and(|out| dir.starts_with(out)))
			.collect();
		statics.extend(archives(&own)?);
		Ok(Self {
			tool: Tool::Rustc,
			args: keyed,
			stem: format!("{crate_name}{extra}"),
			out_dir,
			target,
			sysroot,
			link: links.then_some(linker),
			proc_macro: links && !test && crate_types.iter().any(|kind| kind == "proc-macro"),
			incremental,
			crates,
			externs,
			statics,
			remap_cwd: relative_source && !remaps,
			rpath,
		})
	}

	/// Whether rustc could have written this file in the output directory for this crate.
	pub fn owns(&self, name: &str) -> bool {
		if self.tool == Tool::RustdocHtml {
			return name == self.stem || matches!(name, "src" | "help.html" | "settings.html" | ".parts");
		}
		if self.tool == Tool::RustdocJson {
			return name.strip_suffix(".json") == Some(&self.stem);
		}
		let name = name
			.strip_prefix("lib")
			.filter(|rest| rest.starts_with(&self.stem))
			.unwrap_or(name);
		name.strip_prefix(&self.stem)
			.is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
	}
}

/// `--flag value`, `--flag=value`, or for a short flag `-Xvalue`.
pub fn split<'a>(arg: &'a str, flag: &str) -> Option<Option<&'a str>> {
	let rest = arg.strip_prefix(flag)?;
	if rest.is_empty() {
		return Some(None);
	}
	if let Some(value) = rest.strip_prefix('=') {
		return Some(Some(value));
	}
	(!flag.starts_with("--")).then_some(Some(rest))
}

fn valued(arg: &str) -> Option<(&'static str, Option<&str>)> {
	VALUED
		.iter()
		.find_map(|flag| split(arg, flag).map(|value| (*flag, value)))
}

fn native_dir(value: &str) -> Option<PathBuf> {
	let (kind, path) = value.split_once('=').unwrap_or(("all", value));
	matches!(kind, "native" | "all").then(|| PathBuf::from(path))
}

/// Native search directories from build scripts and the platform's effective rustflags.
pub fn native_search<'a>(dirs: &'a [String], rustflags: &'a [String]) -> impl Iterator<Item = PathBuf> + 'a {
	let mut args = rustflags.iter();
	let flags = std::iter::from_fn(move || {
		loop {
			let Some((flag, joined)) = valued(args.next()?) else {
				continue;
			};
			let value = joined.or_else(|| args.next().map(String::as_str))?;
			if flag == "-L" {
				return Some(value);
			}
		}
	});
	dirs.iter().map(String::as_str).chain(flags).filter_map(native_dir)
}

/// Read `@path` argfiles, one argument per line, as rustc does.
pub fn expand(args: &[OsString]) -> Result<Vec<String>, String> {
	let mut out = Vec::with_capacity(args.len());
	for arg in args {
		let arg = arg.to_str().ok_or("passes a non-UTF-8 argument")?;
		match arg.strip_prefix('@') {
			Some(path) if !path.starts_with("shell:") => {
				let text = fs::read_to_string(path).map_err(|error| format!("reading argfile {path}: {error}"))?;
				out.extend(text.lines().map(str::to_owned));
			}
			Some(_) => return Err("passes a shell argfile".into()),
			None => out.push(arg.to_owned()),
		}
	}
	Ok(out)
}

/// The file an `-l static` names, as is for `+verbatim`, or as rustc spells an archive.
fn find_static(search: &[PathBuf], name: &str) -> Result<PathBuf, String> {
	search
		.iter()
		.flat_map(|dir| {
			[
				dir.join(name),
				dir.join(format!("lib{name}.a")),
				dir.join(format!("{name}.lib")),
			]
		})
		.find(|path| path.is_file())
		.ok_or(format!("static library {name} is not in a search path"))
}

/// Libraries in one native search directory, in deterministic order.
pub fn libraries(dir: &Path, dynamic: bool) -> std::io::Result<Vec<PathBuf>> {
	let entries = match fs::read_dir(dir) {
		Ok(entries) => entries,
		Err(error)
			if matches!(
				error.kind(),
				std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
			) =>
		{
			return Ok(Vec::new());
		}
		Err(error) => return Err(error),
	};
	let mut found = Vec::new();
	for entry in entries {
		let path = entry?.path();
		let archive = path.extension().is_some_and(|ext| ext == "a" || ext == "lib");
		if (archive
			|| dynamic
				&& path
					.extension()
					.is_some_and(|ext| ext == "so" || ext == "dylib" || ext == "dll"))
			&& path.is_file()
		{
			found.push(path);
		}
	}
	found.sort();
	Ok(found)
}

fn archives(search: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
	let mut found = Vec::new();
	for dir in search {
		found.extend(libraries(dir, false).map_err(|error| format!("listing {}: {error}", dir.display()))?);
	}
	found.sort();
	found.dedup();
	Ok(found)
}

impl Unit {
	/// Rewrite only compiler locations, leaving linker arguments and embedded paths on the host.
	pub fn mounted_args(&self, cwd: &Path, target: Option<&Path>) -> Vec<String> {
		let mut args: Vec<_> = self.args.iter().map(|(_, arg)| arg.clone()).collect();
		let mut iter = args.iter_mut();
		while let Some(arg) = iter.next() {
			let Some((flag, joined)) = valued(arg) else {
				continue;
			};
			let (arg, offset) = match joined {
				Some(value) => {
					let offset = arg.len() - value.len();
					(arg, offset)
				}
				None => (iter.next().expect("planned argument"), 0),
			};
			let value = &arg[offset..];
			let (path, guest) = match flag {
				"--out-dir" => (value, "/vango/out".to_owned()),
				"-C" | "--codegen" if value.starts_with("incremental=") => {
					(&value["incremental=".len()..], "/vango/inc".to_owned())
				}
				"--extern" | "-L" => {
					let path = match value.split_once('=') {
						Some((_, path)) => path,
						None if flag == "-L" => value,
						None => continue,
					};
					let Some(target) = target else { continue };
					let absolute = cwd.join(path);
					let Ok(relative) = absolute.strip_prefix(target) else {
						continue;
					};
					// Mounts use Linux paths even when the planner runs on Windows.
					let mut guest = String::from("/vango/target");
					for part in relative {
						guest.push('/');
						guest.push_str(&part.to_string_lossy());
					}
					(path, guest)
				}
				_ => continue,
			};
			arg.truncate(arg.len() - path.len());
			arg.push_str(&guest);
		}
		args
	}
}

#[cfg(test)]
mod test;
