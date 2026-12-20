//! Links that vango runs itself. On Linux, rustc's linker is a trampoline back into vango: for most
//! units it runs the real linker with lld kept to one thread, and for a test target it only records the
//! link, so every compatible test target of a `(target, panic)` group links once into a unified binary
//! that dispatches on `VANGO_TEST_ID`.

use std::{
	collections::{BTreeMap, BTreeSet, HashMap, HashSet},
	env, fs,
	io::Write as _,
	path::{Path, PathBuf},
	process::{Command, ExitCode, ExitStatus, Stdio},
	sync::Arc,
	time::Duration,
};

use crate::package::CrateType;
use anyhow::{Context, Result, anyhow, bail, ensure};
use object::{
	Endian as _, Object as _, ObjectSection as _, ObjectSymbol as _,
	read::{
		archive::ArchiveFile,
		elf::{FileHeader, SectionHeader as _, Sym as _},
	},
};
use serde::{Deserialize, Serialize};
use vango_cache::telemetry::Lookup;
use vango_cache::{Digest, Hasher, InputSet};

use crate::{
	Session,
	cache::{Inputs, field},
	exec::{Ambient, Built, Ctx, Origin, Stamp, ambient, digest_with, file_outputs},
	layout::{Layout, Layouts},
	rustc::{external_link, utf8},
	toolchain::{Platform, Toolchain},
	unit::{Codegen, CompileKind, Mode, Unit},
};

/// Set on rustc's environment to pick what the trampoline does.
pub const MODE: &str = "VANGO_LINK";
/// Record the link without running it. The version names the spec format, so it keys the compile.
const CAPTURE: &str = "capture-v3";
pub const CAPTURE_SYSROOT: &str = "VANGO_CAPTURE_SYSROOT";
/// Run the real linker named by [`LINKER`].
pub const EXEC: &str = "exec";
const LINKER: &str = "VANGO_LINKER";
/// The variable a unified test binary dispatches on.
pub const TEST_ID: &str = "VANGO_TEST_ID";
const SPEC: &str = ".vlink.json";
/// The directory under the profile holding the trampolines.
const TRAMPOLINES: &str = ".vango-link";

pub(crate) mod prelink;
/// Version both rustc-linked and separately linked executable cache entries together.
pub const LINK_VERSION: &[u8] = b"vango-link-v8\0";
pub use prelink::{GROUP as PRELINK, SIDECAR as PRELINK_SIDECAR, outputs as prelink_outputs};

/// The third-party crates a link of `unit` through the trampoline may prelink.
pub fn prelink_group<'a>(
	session: &Session,
	unit: usize,
	built: impl Fn(usize) -> &'a Built,
) -> Result<Option<prelink::Group>> {
	let kind = session.graph.units[unit].kind;
	prelink::group(session, unit, linker(session, kind)?, built)
}

/// Act as rustc's linker when vango runs as the trampoline.
pub fn trampoline() -> Option<ExitCode> {
	let mode = env::var_os(MODE)?;
	// rustc's other descendants inherit the variable, so only a process started by this path links.
	let arg0 = PathBuf::from(env::args_os().next()?);
	if arg0.parent().and_then(Path::file_name) != Some(TRAMPOLINES.as_ref()) {
		return None;
	}
	let result = match mode.to_str() {
		Some(CAPTURE) => capture(),
		Some(EXEC) => exec(),
		_ => Err(anyhow!("unknown {MODE}={}", mode.display())),
	};
	Some(result.unwrap_or_else(|error| {
		eprintln!("error: vango linker trampoline: {error:#}");
		ExitCode::FAILURE
	}))
}

/// How rustc links a unit.
pub enum Plan {
	/// rustc runs its linker directly, as on platforms other than Linux.
	Rustc,
	/// The trampoline runs the real linker.
	Exec,
	/// The trampoline records the link for [`tests`].
	Capture,
}

/// Whether links for `platform` go through the trampoline: ELF Linux, from a host that can place the
/// trampoline's symbolic link.
fn trampolined(platform: &Platform) -> bool {
	cfg!(unix) && platform.os() == Some("linux")
}

/// Choose how a unit links. Only links for ELF Linux go through the trampoline, and only a test target
/// whose objects can share a binary records its link.
pub fn plan(session: &Session, index: usize) -> Result<Plan> {
	let unit = &session.graph.units[index];
	let platform = session.toolchain.platform(unit.kind);
	if (session.mir.is_some() && unit.mode == Mode::Test) || !external_link(unit) || !trampolined(platform) {
		return Ok(Plan::Rustc);
	}
	let shared_objects = matches!(
		session.graph.codegen[index],
		Codegen::Object | Codegen::Off | Codegen::Both
	);
	// thorin reads the linked executable to pack split debuginfo, so packed links must run.
	let split = unit.profile.split_debuginfo.as_deref().is_some_and(|s| s != "off");
	// The unified binary's dispatcher compiles with the C driver's defaults, which build for the host,
	// so only a link for the host's own triple may share one.
	let host = platform.triple == session.toolchain.host.triple;
	let linker = linker(session, unit.kind)?;
	if linker.program.is_none() {
		return Ok(Plan::Rustc);
	}
	// Keep-going must finish independent links even if another root never compiles.
	if !session.keep_going
		&& session.command != crate::unit::Command::Bench
		&& unit.mode == Mode::Test
		&& shared_objects
		&& !split
		&& host
		&& linker.is_cc()
	{
		Ok(Plan::Capture)
	} else {
		Ok(Plan::Exec)
	}
}

/// The rustc arguments and variables that route the link of a unit of `kind` through the trampoline.
pub fn route(
	session: &Session,
	layout: &Layout,
	kind: CompileKind,
	plan: &Plan,
) -> Result<Option<(PathBuf, BTreeMap<String, String>)>> {
	let mode = match plan {
		Plan::Rustc => return Ok(None),
		Plan::Exec => EXEC,
		Plan::Capture => CAPTURE,
	};
	let program = linker(session, kind)?
		.program
		.as_ref()
		.context("routing a link whose linker only rustc knows")?;
	let mut env = BTreeMap::from([(MODE.to_owned(), mode.to_owned())]);
	if let Plan::Exec = plan {
		env.insert(LINKER.into(), utf8(program)?.to_owned());
	} else {
		env.insert(CAPTURE_SYSROOT.into(), utf8(&session.toolchain.sysroot)?.into());
	}
	Ok(Some((trampoline_path(layout, program), env)))
}

/// Place the trampoline of each Linux platform some unit links for in its layout: a link to this
/// executable named like the real linker, so rustc infers the same linker flavor from its name.
pub fn install(session: &Session, layouts: &Layouts) -> Result<()> {
	for kind in [CompileKind::Host, CompileKind::Target] {
		let linking = session
			.graph
			.units
			.iter()
			.any(|unit| unit.kind == kind && external_link(unit));
		if !linking || !trampolined(session.toolchain.platform(kind)) {
			continue;
		}
		if let Some(program) = &linker(session, kind)?.program {
			install_one(&trampoline_path(layouts.get(kind), program))?;
		}
	}
	Ok(())
}

fn install_one(path: &Path) -> Result<()> {
	let exe = env::current_exe().context("locating the vango executable")?;
	if fs::read_link(path).is_ok_and(|target| target == exe) {
		return Ok(());
	}
	fs::create_dir_all(path.parent().expect("in a directory"))?;
	let staged = path.with_extension("tmp");
	let _ = fs::remove_file(&staged);
	#[cfg(unix)]
	{
		// A nested build replaces the outer /vango mounts. Keep the trampoline
		// reachable through the inner target even when this executable is hidden.
		if exe.starts_with("/vango") {
			fs::copy(&exe, &staged)?;
			// A prelinked executable finds its library beside it, through its run path's `$ORIGIN`.
			for library in prelink::libraries(&exe)? {
				let name = library.file_name().expect("a library names a file");
				fs::copy(&library, path.with_file_name(name))?;
			}
		} else {
			std::os::unix::fs::symlink(&exe, &staged)?;
		}
		fs::rename(&staged, path)?;
		Ok(())
	}
	#[cfg(not(unix))]
	bail!("linker trampolines need symbolic links")
}

fn trampoline_path(layout: &Layout, program: &Path) -> PathBuf {
	layout
		.dest
		.join(TRAMPOLINES)
		.join(program.file_name().expect("a resolved linker names a file"))
}

/// The linker rustc runs for one platform.
#[derive(Debug)]
pub struct Linker {
	/// What rustc runs: a bare name it finds on `PATH`, or a path, which a relative one names from the
	/// workspace root, where rustc runs. `None` for a target whose default only rustc knows.
	pub program: Option<PathBuf>,
	/// The program's name, which picks rustc's linker flavor, and the content of the file it runs, for
	/// keying the units that link. Keying content rather than `PATH` lets hosts and checkouts whose
	/// `PATH`s differ, such as by a per-worktree directory, share every linked result. `None` where vango
	/// cannot find it as rustc does, so such links key `PATH` instead: MSVC, whose linker rustc locates
	/// itself, a default only rustc knows, or a linker that is missing, which fails in rustc's own words.
	pub digest: Option<Digest>,
}

impl Linker {
	/// Whether the linker accepts compiler-driver flags such as `-Wl,`.
	pub fn is_cc(&self) -> bool {
		self.program.as_deref().is_some_and(cc_like)
	}
}

/// The linker units of `kind` run, resolved when a unit of that platform first links, so a platform
/// that never links never looks for its linker.
pub fn linker(session: &Session, kind: CompileKind) -> Result<&Linker> {
	let platform = session.toolchain.platform(kind);
	if let Some(linker) = platform.resolved.get() {
		return Ok(linker);
	}
	let linker = resolve(session, platform)?;
	Ok(platform.resolved.get_or_init(|| linker))
}

/// The last `-C linker` in the platform's rustflags, which overrides the configured `[target] linker`
/// (the trampoline, placed after the rustflags, runs it in their place), else that configured linker,
/// else the target's default.
fn resolve(session: &Session, platform: &Platform) -> Result<Linker> {
	let flags = &platform.rustflags;
	let mut flagged = None;
	for (at, flag) in flags.iter().enumerate() {
		let arg = match flag.as_str() {
			"-C" | "--codegen" => flags.get(at + 1).map(String::as_str),
			flag => flag.strip_prefix("-C").or_else(|| flag.strip_prefix("--codegen=")),
		};
		if let Some(linker) = arg.and_then(|arg| arg.strip_prefix("linker=")) {
			flagged = Some(PathBuf::from(linker));
		}
	}
	let Some(named) = flagged
		.or_else(|| platform.linker.clone())
		.or_else(|| vango_cache::default_linker(&platform.triple).map(PathBuf::from))
	else {
		return Ok(Linker {
			program: None,
			digest: None,
		});
	};
	let Some(name) = named.file_name() else {
		bail!("the linker `{}` names no file", named.display());
	};
	let program = if named.components().count() > 1 {
		session.workspace.root.join(&named)
	} else {
		named.clone()
	};
	let found = if !vango_exec::link::discoverable(&platform.triple) {
		None
	} else {
		vango_cache::which_in(program.as_os_str(), &tool_dirs(&session.toolchain))
			.ok()
			.filter(|path| path.is_file())
			.filter(|path| {
				!platform.triple.ends_with("-msvc") || name != "link.exe" || path.with_file_name("cl.exe").is_file()
			})
	};
	let digest = match found {
		Some(path) => {
			let mut hasher = Hasher::new();
			hasher.update(b"vango-linker\0");
			field(&mut hasher, name.as_encoded_bytes());
			let digest =
				crate::cache::file_digest(&path).with_context(|| format!("hashing the linker {}", path.display()))?;
			hasher.update(digest.as_bytes());
			if platform.triple.ends_with("-msvc")
				&& vango_exec::link::msvc_libraries(crate::cache::state()?, |bytes| field(&mut hasher, bytes)).is_err()
			{
				None
			} else {
				Some(hasher.finalize())
			}
		}
		None => None,
	};
	Ok(Linker {
		program: Some(program),
		digest,
	})
}

/// The toolchain's own tools, which rustc puts ahead of `PATH` for its linker.
pub fn tool_dirs(toolchain: &Toolchain) -> [PathBuf; 2] {
	let bin = toolchain
		.sysroot
		.join("lib/rustlib")
		.join(&toolchain.host.triple)
		.join("bin");
	let contained = bin.join("self-contained");
	[bin, contained]
}

/// The `PATH` rustc runs its linker with: the toolchain's own tools, then the inherited one.
fn tool_path(toolchain: &Toolchain) -> Vec<PathBuf> {
	let mut path = tool_dirs(toolchain).to_vec();
	if let Some(existing) = env::var_os("PATH") {
		path.extend(env::split_paths(&existing));
	}
	path
}

/// A C compiler driver, which can also compile the unified binary's dispatcher.
fn cc_like(linker: &Path) -> bool {
	let Some(name) = linker.file_name().and_then(|n| n.to_str()) else {
		return false;
	};
	matches!(name, "cc" | "c++" | "gcc" | "g++" | "clang" | "clang++")
		|| ["-cc", "-gcc", "-clang"].iter().any(|suffix| name.ends_with(suffix))
}

/// The flag that keeps lld on one thread, or none for a linker that may reject it.
pub fn single_thread(linker: &Path, args: &[String]) -> Option<&'static str> {
	let name = linker.file_name()?.to_str()?;
	if matches!(name, "ld.lld" | "lld" | "rust-lld") {
		return Some("--threads=1");
	}
	// The driver uses the last `-fuse-ld=`, so a later user choice overrides rustc's lld.
	let ld = args.iter().rev().find_map(|arg| arg.strip_prefix("-fuse-ld="))?;
	(ld == "lld" || ld.ends_with("/ld.lld")).then_some("-Wl,--threads=1")
}

/// The trampoline's arguments, expanding rustc's response files.
fn linker_args() -> Result<Vec<String>> {
	let mut args = Vec::new();
	for arg in env::args_os().skip(1) {
		let arg = arg
			.into_string()
			.map_err(|arg| anyhow!("non-UTF-8 linker argument {}", arg.display()))?;
		match arg.strip_prefix('@') {
			Some(file) => args.extend(response_file(
				&fs::read_to_string(file).with_context(|| format!("reading {file}"))?,
			)),
			None => args.push(arg),
		}
	}
	Ok(args)
}

/// rustc writes one argument per line, escaping `\` and space with `\`.
fn response_file(text: &str) -> Vec<String> {
	text.lines()
		.map(|line| {
			let mut arg = String::with_capacity(line.len());
			let mut chars = line.chars();
			while let Some(c) = chars.next() {
				arg.push(if c == '\\' { chars.next().unwrap_or(c) } else { c });
			}
			arg
		})
		.collect()
}

fn exec() -> Result<ExitCode> {
	let linker = PathBuf::from(env::var_os(LINKER).context("no linker named")?);
	let mut command = Command::new(&linker);
	command.env_remove(MODE).env_remove(LINKER).env_remove(PRELINK);
	let args = linker_args()?;
	let thread = single_thread(&linker, &args);
	// rustc writes a response file only when the line exceeds the system's limit, so a rewritten line
	// goes back into one beside it.
	let responses = env::args_os()
		.skip(1)
		.find_map(|arg| Some(Path::new(arg.to_str()?.strip_prefix('@')?).parent()?.to_owned()));
	let mut response = None;
	match env::var(PRELINK) {
		Ok(group) => {
			let group = serde_json::from_str(&group).with_context(|| format!("reading {PRELINK}"))?;
			let mut run = |args: &[String], quiet: bool| {
				let mut command = Command::new(&linker);
				command.env_remove(MODE).env_remove(LINKER).env_remove(PRELINK);
				let _file = pass(&mut command, args, responses.as_deref())?;
				if quiet {
					command.stdout(Stdio::null()).stderr(Stdio::null());
				}
				command
					.status()
					.with_context(|| format!("running {}", linker.display()))
			};
			let driver = prelink::Driver {
				program: &linker,
				cwd: Path::new("."),
			};
			let (args, decision) = prelink::apply(driver, args, &group, &mut run)?;
			if let Some(decision) = decision {
				let out = args
					.windows(2)
					.find(|w| w[0] == "-o")
					.map(|w| w[1].clone())
					.context("rustc linked without -o")?;
				fs::write(format!("{out}{PRELINK_SIDECAR}"), decision)?;
			}
			response = pass(&mut command, &args, responses.as_deref())?;
		}
		Err(env::VarError::NotPresent) => {
			command.args(env::args_os().skip(1));
		}
		Err(error) => return Err(error).context(PRELINK),
	}
	command.args(thread);
	if let Some(report) = env::var_os(vango_exec::link::REPORT) {
		let report = PathBuf::from(report);
		let listing = tempfile::NamedTempFile::new_in(report.parent().context("missing report directory")?)?;
		let args = command.get_args().map(ToOwned::to_owned).collect::<Vec<_>>();
		let method =
			vango_exec::link::Method::detect(&linker.to_string_lossy(), &args, &env::var(vango_exec::link::TARGET)?);
		command
			.env_remove(vango_exec::link::REPORT)
			.env_remove(vango_exec::link::TARGET);
		vango_exec::link::configure(&mut command, &method, listing.path())?;
		return Ok(vango_exec::link::finish(command, method, listing.path(), &report)?);
	}
	let status = command
		.status()
		.with_context(|| format!("running {}", linker.display()))?;
	drop(response);
	Ok(exit_code(status))
}

/// Pass `args` to `command`, in a response file in `dir` when there is one, which lives as long as the
/// returned path.
fn pass(command: &mut Command, args: &[String], dir: Option<&Path>) -> Result<Option<tempfile::TempPath>> {
	let Some(dir) = dir else {
		command.args(args);
		return Ok(None);
	};
	let mut text = String::new();
	for arg in args {
		for c in arg.chars() {
			if matches!(c, '\\' | ' ' | '\t' | '\n' | '"' | '\'') {
				text.push('\\');
			}
			text.push(c);
		}
		text.push('\n');
	}
	let mut file = tempfile::NamedTempFile::new_in(dir)?;
	file.write_all(text.as_bytes())?;
	let path = file.into_temp_path();
	command.arg(format!("@{}", utf8(&path)?));
	Ok(Some(path))
}

fn exit_code(status: ExitStatus) -> ExitCode {
	status
		.code()
		.and_then(|code| u8::try_from(code).ok())
		.map_or(ExitCode::FAILURE, ExitCode::from)
}

/// One linker argument, recorded so a restore into another worktree resolves its own paths.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Arg {
	/// Expand for execution, including the tool search flag prefix when present.
	Sysroot {
		flag: String,
		path: String,
	},
	Literal(String),
	/// A captured object beside the spec, by file name.
	Object(String),
	/// A path under the profile directory.
	Profile(String),
}

#[derive(Deserialize, Serialize)]
struct Spec {
	args: Vec<Arg>,
}

// Capture moves compiler objects into deps/. Keep OUT_DIR objects at their
// original paths so prelink can still recognize them as native inputs on replay.
fn compiler_object(path: &Path, deps: &Path, profile: &Path) -> bool {
	path.strip_prefix(deps)
		.or_else(|_| path.strip_prefix(profile.join("incremental")))
		.is_ok_and(|rel| !rel.components().any(|c| c == std::path::Component::ParentDir))
}

/// Record the link: keep rustc's objects, which it deletes once its linker returns, and write the
/// arguments to `<output>.vlink.json` without linking.
fn capture() -> Result<ExitCode> {
	let args = linker_args()?;
	let out = args
		.windows(2)
		.find(|w| w[0] == "-o")
		.map(|w| PathBuf::from(&w[1]))
		.context("rustc linked without -o")?;
	let deps = out.parent().context("the output has no directory")?;
	ensure!(
		deps.file_name().is_some_and(|n| n == "deps"),
		"a captured link must write to deps/"
	);
	let profile = deps.parent().context("deps/ has no parent")?;
	let stem = out.file_name().and_then(|n| n.to_str()).context("non-UTF-8 output")?;
	let temporary = |path: &Path| {
		path.strip_prefix(deps).is_ok_and(|rel| {
			rel.components().count() > 1
				&& rel
					.components()
					.next()
					.and_then(|c| c.as_os_str().to_str())
					.is_some_and(|c| c.starts_with("rustc"))
		})
	};
	let sysroot = env::var(CAPTURE_SYSROOT)?;
	let mut spec = Vec::new();
	let mut index = 0;
	while index < args.len() {
		let arg = &args[index];
		index += 1;
		if arg == "-o" {
			index += 1;
			continue;
		}
		// rustc's empty `raw-dylibs` search directory lives in its temporary directory.
		if arg == "-L"
			&& let Some(dir) = args.get(index)
			&& temporary(Path::new(dir))
		{
			ensure!(
				fs::read_dir(dir).map_or(true, |mut entries| entries.next().is_none()),
				"rustc passed a non-empty temporary search directory {dir}"
			);
			index += 1;
			continue;
		}
		let path = Path::new(arg);
		// rustc's own objects, including any it reused from the incremental cache.
		if arg.ends_with(".o") && compiler_object(path, deps, profile) {
			let name = format!("{stem}.vlink.{}.o", spec.len());
			let kept = deps.join(&name);
			let _ = fs::remove_file(&kept);
			if fs::hard_link(path, &kept).is_err() {
				fs::copy(path, &kept).with_context(|| format!("keeping {arg}"))?;
			}
			spec.push(Arg::Object(name));
		} else if temporary(path) {
			bail!("unsupported temporary linker input {arg}");
		} else if let Ok(rel) = path.strip_prefix(profile) {
			spec.push(Arg::Profile(utf8(rel)?.to_owned()));
		} else {
			// rustc also embeds the sysroot in -B and -L arguments.
			let (flag, path) = ["-B", "-L"]
				.into_iter()
				.find_map(|flag| arg.strip_prefix(flag).map(|path| (flag, path)))
				.unwrap_or(("", arg.as_str()));
			if let Ok(rel) = Path::new(path).strip_prefix(&sysroot) {
				spec.push(Arg::Sysroot {
					flag: flag.into(),
					path: utf8(rel)?.into(),
				});
			} else {
				spec.push(Arg::Literal(arg.clone()));
			}
		}
	}
	fs::write(
		deps.join(format!("{stem}{SPEC}")),
		serde_json::to_vec(&Spec { args: spec })?,
	)?;
	Ok(ExitCode::SUCCESS)
}

/// A test target's executable, as the test runner launches it.
#[derive(Clone, Debug, Serialize)]
pub struct Launch {
	pub package: String,
	pub target: String,
	/// The unit's index in the graph.
	#[serde(skip)]
	pub unit: usize,
	pub executable: PathBuf,
	/// Whether launch requires the checkout and target mounts.
	pub mounted: bool,
	/// Guest roots and their consuming host directories for external launchers.
	#[serde(skip_serializing_if = "BTreeMap::is_empty")]
	pub mounts: BTreeMap<&'static str, PathBuf>,
	/// The `VANGO_TEST_ID` that selects this target in a unified binary.
	pub test_id: Option<String>,
	/// Why a captured target links alone, when it shares no binary.
	pub isolated: Option<Isolation>,
	/// The linked executable's content, before anything is spliced into it.
	pub baseline_binary_digest: String,
	/// Captured link dependencies beyond each target's Rust inputs, if reported.
	#[serde(skip)]
	pub native: Option<Digest>,
	/// This target's own objects, by content.
	pub objects: Vec<String>,
	/// Every crate this target links, by the digest of the unit that built it.
	pub rlibs: Vec<String>,
	/// The digest of each patch spliced into the executable since it linked.
	pub applied_patch_digests: Vec<String>,
}

/// Why a test target cannot share a unified binary.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Isolation {
	/// It defines its own `#[global_allocator]`, which would replace every other target's.
	GlobalAllocator,
	/// It reads `std::env::current_exe`, which would name the shared binary. Only the target's own
	/// objects are checked, not the crates it links.
	CurrentExe,
	/// Its objects carry constructors or linker-collected sections, which would run or appear for
	/// every target.
	Section,
	/// It defines a global symbol another target or crate in the group also defines.
	Symbol,
	/// Its objects define no single `main`.
	Entry,
	/// No other target shares its target, panic strategy, and link flags.
	Alone,
}

/// One inspected object file.
struct Object {
	path: PathBuf,
	/// Strong global symbols it defines, other than `main`.
	defines: Vec<String>,
	main: bool,
	current_exe: bool,
	/// A constructor or linker-collected section.
	section: bool,
}

impl Object {
	fn inspect(path: &Path) -> Result<Self> {
		let data = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
		Self::parse(path, &data)
	}

	fn parse(path: &Path, data: &[u8]) -> Result<Self> {
		let file = object::File::parse(data).with_context(|| format!("parsing {}", path.display()))?;
		let mut object = Self::from_file(&file)?;
		object.path = path.to_owned();
		Ok(object)
	}

	fn from_file<'data>(file: &object::File<'data, impl object::ReadRef<'data>>) -> Result<Self> {
		let mut object = Self {
			path: PathBuf::new(),
			defines: Vec::new(),
			main: false,
			current_exe: false,
			section: false,
		};
		for symbol in file.symbols() {
			let name = symbol.name()?;
			if name.contains("3std3env11current_exe") {
				object.current_exe = true;
			}
			if !symbol.is_definition() || symbol.is_local() || symbol.is_weak() {
				continue;
			}
			if name == "main" {
				object.main = true;
			} else {
				object.defines.push(name.to_owned());
			}
		}
		for section in file.sections() {
			if section.size() > 0 && collected(section.name()?) {
				object.section = true;
			}
		}
		Ok(object)
	}

	/// rustc's allocator shim, which every target with the default allocator defines identically.
	fn shim(&self) -> bool {
		!self.main && !self.defines.is_empty() && self.defines.iter().all(|s| shim_symbol(s))
	}
}

/// Whether an object is rustc's allocator shim.
pub(crate) fn is_shim(path: &Path) -> Result<bool> {
	Ok(Object::inspect(path)?.shim())
}

/// Whether an object defines `main`.
pub(crate) fn defines_main(path: &Path) -> Result<bool> {
	Ok(Object::inspect(path)?.main)
}

/// Sections the runtime or linker gathers from every object: constructors, and sections whose names
/// are C identifiers, which get `__start_`/`__stop_` symbols.
fn collected(name: &str) -> bool {
	let ctor = [".init_array", ".preinit_array", ".fini_array", ".ctors", ".dtors"]
		.iter()
		.any(|prefix| name == *prefix || name.strip_prefix(prefix).is_some_and(|rest| rest.starts_with('.')));
	let identifier = !name.is_empty()
		&& !name.starts_with(|c: char| c.is_ascii_digit())
		&& name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
	ctor || identifier
}

/// An item of rustc's `__rustc` pseudo-crate: the allocator shim's entry points.
fn shim_symbol(name: &str) -> bool {
	(name.starts_with("_RNvCs") && name.contains("_7___rustc"))
		|| name.starts_with("__rust_")
		|| name.starts_with("__rg_")
}

/// Targets share a binary when they share a compile kind (and so a layout and linker), a target
/// triple, a panic strategy, every link flag, and the crates they link that carry constructors or
/// collected sections.
type GroupKey<'a> = (CompileKind, String, String, Vec<Option<&'a Arg>>, Vec<PathBuf>);

/// A recorded test link, resolved against this worktree.
struct Member {
	unit: usize,
	/// `<crate>-<meta>`, the file rustc would have linked.
	stem: String,
	items: Vec<Item>,
	objects: Vec<Object>,
	object_digests: Vec<String>,
	isolated: Option<Isolation>,
}

#[derive(Clone)]
enum Item {
	Object(usize),
	Rlib(PathBuf),
	/// A flag as recorded, so profile paths stay relative in group names and link keys.
	Flag(Arg),
}

impl Item {
	fn rlib(&self) -> Option<&PathBuf> {
		match self {
			Self::Rlib(path) => Some(path),
			_ => None,
		}
	}
}

impl Member {
	fn rlibs(&self) -> impl Iterator<Item = &PathBuf> {
		self.items.iter().filter_map(Item::rlib)
	}

	/// The arguments other than objects and crates, which must match to share a link.
	fn skeleton(&self) -> Vec<Option<&Arg>> {
		let mut skeleton = Vec::new();
		for item in &self.items {
			match item {
				Item::Flag(flag) => skeleton.push(Some(flag)),
				_ if skeleton.last() == Some(&None) => {}
				_ => skeleton.push(None),
			}
		}
		skeleton
	}

	/// The gap-separated runs of objects and crates between skeleton flags.
	fn gaps(&self) -> Vec<Vec<&Item>> {
		let mut gaps = Vec::new();
		let mut open = false;
		for item in &self.items {
			match item {
				Item::Flag(_) => open = false,
				_ => {
					if !open {
						gaps.push(Vec::new());
						open = true;
					}
					gaps.last_mut().expect("opened").push(item);
				}
			}
		}
		gaps
	}

	fn shim(&self) -> Option<&Object> {
		self.objects.iter().find(|o| o.shim())
	}
}

/// Inspect independent inputs after compilation, retaining graph order for grouping and link keys.
fn inspect<T: Sync, U: Send>(inputs: &[T], jobs: usize, read: impl Fn(&T) -> Result<U> + Sync) -> Result<Vec<U>> {
	if inputs.len() <= 1 || jobs == 1 {
		return inputs.iter().map(read).collect();
	}
	std::thread::scope(|scope| {
		let workers: Vec<_> = inputs
			.chunks(inputs.len().div_ceil(jobs))
			.map(|chunk| scope.spawn(|| chunk.iter().map(&read).collect::<Result<Vec<_>>>()))
			.collect();
		let mut results = Vec::with_capacity(inputs.len());
		for worker in workers {
			results.extend(worker.join().expect("an inspection thread panicked")?);
		}
		Ok(results)
	})
}

/// Link every captured test target and describe how to launch each test root.
pub fn tests(context: &Ctx, built: &[Arc<Built>]) -> Result<(Vec<Launch>, Vec<Origin>)> {
	let session = context.session;
	let graph = &session.graph;
	let mut specs = Vec::new();
	let mut launches = Vec::new();
	for &root in &graph.roots {
		let unit = &graph.units[root];
		if unit.mode != Mode::Test {
			continue;
		}
		match built[root].files.iter().find(|f| f.to_string_lossy().ends_with(SPEC)) {
			Some(spec) => specs.push((root, spec)),
			None => {
				let exe = session
					.toolchain
					.platform(unit.kind)
					.find_exe(&built[root].files)
					.context("the test compiled to no executable")?;
				let digest = crate::cache::file_digest(exe)?.to_hex().to_string();
				launches.push(launch(
					context,
					built,
					root,
					(exe, digest, None),
					None,
					None,
					Vec::new(),
				)?);
			}
		}
	}
	let mut members = inspect(&specs, session.jobs, |&(root, spec)| load(context, root, spec))?;
	// A crate only some targets link reaches the others too, so targets share a binary only with
	// those linking the same constructor-carrying crates.
	let instrumented = matches!(session.build, crate::Build::Instrumented(_));
	let candidates: Vec<usize> = if !instrumented {
		(0..members.len()).filter(|i| members[*i].isolated.is_none()).collect()
	} else {
		Vec::new()
	};
	let paths: Vec<_> = partial(&members, &candidates).into_iter().collect();
	let inspected = inspect(&paths, session.jobs, |path| inspect_rlib(path))?;
	let rlibs: HashMap<_, _> = paths.into_iter().zip(inspected).collect();
	let mut groups: BTreeMap<GroupKey, Vec<usize>> = BTreeMap::new();
	let mut alone: Vec<usize> = if instrumented {
		(0..members.len()).collect()
	} else {
		(0..members.len()).filter(|i| members[*i].isolated.is_some()).collect()
	};
	for &index in &candidates {
		let member = &members[index];
		let mut sections = Vec::new();
		for rlib in member.rlibs() {
			if rlibs.get(rlib).is_some_and(|r| r.section) {
				sections.push(rlib.clone());
			}
		}
		let unit = &graph.units[member.unit];
		let panic = format!("{:?}", unit.profile.panic).to_lowercase();
		let triple = session.toolchain.platform(unit.kind).triple.clone();
		groups
			.entry((unit.kind, triple, panic, member.skeleton(), sections))
			.or_default()
			.push(index);
	}
	let mut jobs: Vec<(Vec<usize>, Option<String>)> = Vec::new();
	let mut isolations = Vec::new();
	for ((kind, triple, panic, skeleton, sections), group) in groups {
		let (group, isolated) = collisions(&members, group, &rlibs);
		isolations.extend(isolated);
		if let [only] = group[..] {
			alone.push(only);
			continue;
		}
		if group.is_empty() {
			continue;
		}
		let mut hasher = Hasher::new();
		field(&mut hasher, triple.as_bytes());
		field(&mut hasher, panic.as_bytes());
		field(&mut hasher, &serde_json::to_vec(&skeleton)?);
		for rlib in sections {
			let relative = rlib
				.strip_prefix(&context.layouts.get(kind).dest)
				.or_else(|_| rlib.strip_prefix(&session.toolchain.sysroot))
				.unwrap_or(&rlib);
			field(&mut hasher, relative.as_os_str().as_encoded_bytes());
		}
		jobs.push((
			group,
			Some(format!("vango-tests-{}", &hasher.finalize().to_hex()[..16])),
		));
	}
	for (index, reason) in isolations {
		members[index].isolated = Some(reason);
		alone.push(index);
	}
	alone.sort_unstable();
	for index in alone {
		jobs.push((vec![index], None));
	}
	let results: Vec<Result<Linked>> = std::thread::scope(|scope| {
		let handles: Vec<_> = jobs
			.iter()
			.enumerate()
			.map(|(index, (group, name))| {
				let members = &members;
				scope.spawn(move || {
					let group: Vec<&Member> = group.iter().map(|i| &members[*i]).collect();
					let mut action =
						crate::explain::Action::link(session, index, group.iter().map(|m| m.unit).collect());
					let linked = link(context, built, &group, name.as_deref(), &mut action);
					context.record(action, linked.as_ref().map(|result| result.origin));
					let linked = linked?;
					if session.verbose {
						let file = linked.exe.file_name().unwrap_or_default().display();
						eprintln!("{:>9} linking {file}", linked.origin.label());
					}
					Ok(linked)
				})
			})
			.collect();
		handles
			.into_iter()
			.map(|h| h.join().expect("a link thread panicked"))
			.collect()
	});
	let mut origins = Vec::new();
	for ((group, name), result) in jobs.iter().zip(results) {
		let Linked {
			exe,
			origin,
			digest,
			native,
		} = result?;
		origins.push(origin);
		for &index in group {
			let member = &mut members[index];
			let objects = std::mem::take(&mut member.object_digests);
			let isolated = match (&member.isolated, name) {
				(Some(reason), _) => Some(*reason),
				(None, None) => Some(Isolation::Alone),
				(None, Some(_)) => None,
			};
			let id = name.as_ref().map(|_| member.stem.clone());
			launches.push(launch(
				context,
				built,
				member.unit,
				(&exe, digest.clone(), native),
				id,
				isolated,
				objects,
			)?);
		}
	}
	launches.sort_by_key(|l| graph.roots.iter().position(|r| *r == l.unit));
	Ok((launches, origins))
}

fn launch(
	context: &Ctx,
	built: &[Arc<Built>],
	unit: usize,
	(exe, digest, native): (&Path, String, Option<Digest>),
	test_id: Option<String>,
	isolated: Option<Isolation>,
	objects: Vec<String>,
) -> Result<Launch> {
	let session = context.session;
	let graph = &session.graph;
	let rlibs = linked(session, unit, &built[unit])
		.into_iter()
		.filter(|dep| {
			let unit = &graph.units[*dep];
			matches!(unit.mode, Mode::Build)
				&& unit
					.target
					.crate_types
					.iter()
					.any(|t| *t == CrateType::Lib || *t == CrateType::RLib)
		})
		.map(|dep| built[dep].digest.to_hex().to_string())
		.collect();
	let mounts = context.mounts_for(&graph.units[unit]);
	Ok(Launch {
		package: session.workspace.package(&graph.units[unit].package).name.to_string(),
		target: graph.units[unit].target.name.clone(),
		unit,
		executable: exe.to_owned(),
		mounted: mounts.is_some(),
		mounts: mounts.into_iter().flat_map(|m| m.paths().iter().cloned()).collect(),
		test_id,
		isolated,
		baseline_binary_digest: digest,
		native,
		objects,
		rlibs,
		applied_patch_digests: Vec::new(),
	})
}

/// A stock fallback did not link the synthetic test-overlay edge.
pub(crate) fn linked(session: &Session, unit: usize, built: &Built) -> Vec<usize> {
	let units = &session.graph.units;
	let stock = session.driver.is_some()
		&& crate::dedup::overlay(&session.workspace, &units[unit]) == Some(crate::dedup::Overlay::Test)
		&& !crate::dedup::shared(&built.files);
	walk_deps(units, unit, stock)
}

/// Every unit `unit` transitively depends on, in graph order.
pub(crate) fn closure(units: &[Unit], unit: usize) -> Vec<usize> {
	walk_deps(units, unit, false)
}

fn walk_deps(units: &[Unit], unit: usize, stock: bool) -> Vec<usize> {
	let mut seen = vec![false; units.len()];
	let mut stack = vec![unit];
	while let Some(next) = stack.pop() {
		for dep in &units[next].deps {
			// Only skip the synthetic edge. A dev-dependency can link the
			// library back into an independent test of the very same package.
			if stock && next == unit && dep.extern_name.as_deref() == Some(crate::dedup::LIB) {
				continue;
			}
			if !seen[dep.unit] {
				seen[dep.unit] = true;
				stack.push(dep.unit);
			}
		}
	}
	(0..units.len()).filter(|i| seen[*i]).collect()
}

fn load(context: &Ctx, unit: usize, spec_path: &Path) -> Result<Member> {
	let spec: Spec =
		serde_json::from_slice(&fs::read(spec_path)?).with_context(|| format!("reading {}", spec_path.display()))?;
	let name = spec_path
		.file_name()
		.and_then(|n| n.to_str())
		.context("non-UTF-8 spec")?;
	let stem = name.strip_suffix(SPEC).expect("matched").to_owned();
	let layout = context.layouts.get(context.session.graph.units[unit].kind);
	let mut items = Vec::new();
	let mut objects = Vec::new();
	let mut object_digests = Vec::new();
	let mounts = context.mounts_for(&context.session.graph.units[unit]);
	for mut arg in spec.args {
		// A captured -L can name a workspace library outside the profile. Rebase
		// it only on replay, so the stored spec travels with the checkout.
		if let (Some(mounts), Arg::Literal(value)) = (mounts, &mut arg)
			&& value.starts_with("/vango/")
		{
			*value = utf8(&mounts.host(PathBuf::from(&*value)))?.to_owned();
		}
		match arg {
			Arg::Object(name) => {
				// Hash the original bytes here, before linking renames main or drops duplicate shims.
				let path = layout.deps.join(name);
				let data = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
				objects.push(Object::parse(&path, &data)?);
				object_digests.push(Hasher::new().update(&data).finalize().to_hex().to_string());
				items.push(Item::Object(objects.len() - 1));
			}
			Arg::Sysroot { flag, path } if flag.is_empty() && path.ends_with(".rlib") => {
				items.push(Item::Rlib(context.session.toolchain.sysroot.join(path)));
			}
			Arg::Profile(rel) if rel.ends_with(".rlib") => items.push(Item::Rlib(layout.dest.join(rel))),
			Arg::Literal(arg) if arg.ends_with(".rlib") => items.push(Item::Rlib(arg.into())),
			flag => items.push(Item::Flag(flag)),
		}
	}
	Ok(Member {
		unit,
		stem,
		items,
		isolated: isolation(&objects),
		object_digests,
		objects,
	})
}

/// Why a captured target's own objects keep it from sharing a binary, if they do.
fn isolation(objects: &[Object]) -> Option<Isolation> {
	if objects.iter().filter(|o| o.main).count() != 1 {
		Some(Isolation::Entry)
	} else if objects
		.iter()
		.any(|o| !o.shim() && o.defines.iter().any(|s| shim_symbol(s)))
	{
		Some(Isolation::GlobalAllocator)
	} else if objects.iter().any(|o| o.current_exe) {
		Some(Isolation::CurrentExe)
	} else if objects.iter().any(|o| o.section) {
		Some(Isolation::Section)
	} else {
		None
	}
}

/// What of a captured target's own objects decides whether it shares a binary.
#[derive(Debug, PartialEq)]
pub(crate) struct Sharing {
	isolated: Option<Isolation>,
	/// The global symbols they define that no crate's mangling makes their own, which another
	/// target or crate in a group may also define.
	exported: BTreeSet<String>,
}

pub(crate) fn sharing(paths: &[PathBuf]) -> Result<Sharing> {
	let objects = paths.iter().map(|p| Object::inspect(p)).collect::<Result<Vec<_>>>()?;
	let exported = objects
		.iter()
		.filter(|o| !o.shim())
		.flat_map(|o| &o.defines)
		.filter(|s| !s.starts_with("_R") && !s.starts_with("_ZN"))
		.cloned()
		.collect();
	Ok(Sharing {
		isolated: isolation(&objects),
		exported,
	})
}

/// The targets of a group that still share it, and the ones split off with why.
type Split = (Vec<usize>, Vec<(usize, Isolation)>);

/// Crates some, but not all, of `members` link.
fn partial(members: &[Member], indices: &[usize]) -> HashSet<PathBuf> {
	let mut users: HashMap<&PathBuf, usize> = HashMap::new();
	for &index in indices {
		let own: HashSet<&PathBuf> = members[index].rlibs().collect();
		for rlib in own {
			*users.entry(rlib).or_default() += 1;
		}
	}
	users
		.into_iter()
		.filter(|(_, count)| *count < indices.len())
		.map(|(rlib, _)| rlib.clone())
		.collect()
}

/// Split off the targets of a group that cannot share its binary: ones whose allocator shim differs,
/// and ones defining a global symbol another target, or a crate it does not link, also defines.
fn collisions(members: &[Member], group: Vec<usize>, rlibs: &HashMap<PathBuf, Rlib>) -> Split {
	let mut isolated: BTreeMap<usize, Isolation> = BTreeMap::new();
	let mut shim = None;
	let mut owners: HashMap<&str, Vec<usize>> = HashMap::new();
	for &index in &group {
		let member = &members[index];
		if let Some(own) = member.shim()
			&& *shim.get_or_insert(&own.defines) != &own.defines
		{
			isolated.insert(index, Isolation::GlobalAllocator);
		}
		for object in member.objects.iter().filter(|o| !o.shim()) {
			for symbol in &object.defines {
				let owners = owners.entry(symbol).or_default();
				if owners.last() != Some(&index) {
					owners.push(index);
				}
			}
		}
	}
	for owners in owners.values().filter(|o| o.len() > 1) {
		for &index in owners {
			isolated.entry(index).or_insert(Isolation::Symbol);
		}
	}
	let remaining: Vec<usize> = group.into_iter().filter(|i| !isolated.contains_key(i)).collect();
	let partial: Vec<PathBuf> = partial(members, &remaining).into_iter().collect();
	let links = |index: usize, rlib: &PathBuf| members[index].rlibs().any(|r| r == rlib);
	let mut defined: HashMap<String, Vec<usize>> = HashMap::new();
	for (at, rlib) in partial.iter().enumerate() {
		// A crate linked by some but not all of this subset was partial in the full set too.
		for symbol in &rlibs[rlib].defines {
			defined.entry(symbol.clone()).or_default().push(at);
		}
	}
	for (symbol, defining) in &defined {
		// A target defines what a crate it does not link defines.
		for &index in owners.get(symbol.as_str()).into_iter().flatten() {
			if remaining.contains(&index) && defining.iter().any(|r| !links(index, &partial[*r])) {
				isolated.entry(index).or_insert(Isolation::Symbol);
			}
		}
		// Two such crates define one symbol, and no target links both.
		if defining.len() > 1
			&& !remaining
				.iter()
				.any(|i| defining.iter().all(|r| links(*i, &partial[*r])))
		{
			for &index in &remaining {
				if defining.iter().any(|r| links(index, &partial[*r])) {
					isolated.entry(index).or_insert(Isolation::Symbol);
				}
			}
		}
	}
	let remaining = remaining.into_iter().filter(|i| !isolated.contains_key(i)).collect();
	(remaining, isolated.into_iter().collect())
}

/// What a crate's objects carry, inspected once per run.
struct Rlib {
	/// A bundled native definition that cannot be exported by a shared library.
	hidden_native: bool,
	/// A constructor or linker-collected section.
	section: bool,
	/// Strong global symbols.
	defines: HashSet<String>,
}

/// Inspect the crate for test grouping and prelink eligibility.
fn inspect_rlib(path: &Path) -> Result<Rlib> {
	let file = fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
	let cache = object::ReadCache::new(file);
	let archive = ArchiveFile::parse(&cache).with_context(|| format!("parsing {}", path.display()))?;
	let mut section = false;
	let mut hidden_native = false;
	let mut defines = HashSet::new();
	for member in archive.members() {
		let member = member?;
		let name = member.name();
		if name == b"lib.rmeta" || name.starts_with(b"/") {
			continue;
		}
		let (offset, size) = member.file_range();
		let object = object::File::parse(cache.range(offset, size))
			.with_context(|| format!("parsing member {} of {}", String::from_utf8_lossy(name), path.display()))?;
		// rustc hides private items shared between its own codegen units. Bundled
		// native objects can instead satisfy extern declarations in any downstream
		// crate, even with weak binding or a symbol type such as TLS.
		if !name.ends_with(b".rcgu.o") && !hidden_native {
			hidden_native = object.symbols().any(|symbol| {
				!symbol.is_local()
					&& !symbol.is_undefined()
					&& matches!(symbol.flags(), object::SymbolFlags::Elf { st_other, .. }
						if matches!(st_other.visibility(), object::elf::STV_HIDDEN | object::elf::STV_INTERNAL))
			});
		}
		let object = Object::from_file(&object)?;
		section |= object.section;
		defines.extend(object.defines);
	}
	Ok(Rlib {
		section,
		hidden_native,
		defines,
	})
}

/// Keep each archive in the last member that links it, including any repeats there.
/// When A needs B scanned after it, each rustc link containing A also supplies B
/// after it. Thus the last member with B either comes later than the last with A
/// or orders them itself. Independent crates can switch order between members.
fn archives<'a>(members: impl Iterator<Item = impl Iterator<Item = &'a PathBuf>>) -> Vec<&'a PathBuf> {
	let mut order = Vec::new();
	let mut last = HashMap::new();
	for (index, member) in members.enumerate() {
		for path in member {
			last.insert(path, index);
			order.push((index, path));
		}
	}
	order
		.into_iter()
		.filter_map(|(i, path)| (last[path] == i).then_some(path))
		.collect()
}

/// A linked executable, hashed once for every target it runs.
struct Linked {
	exe: PathBuf,
	native: Option<Digest>,
	origin: Origin,
	digest: String,
}

/// Link one group, or one target alone, reusing an earlier link with the same key.
fn link(
	context: &Ctx,
	built: &[Arc<Built>],
	group: &[&Member],
	unified: Option<&str>,
	action: &mut crate::explain::Action,
) -> Result<Linked> {
	let session = context.session;
	let kind = session.graph.units[group[0].unit].kind;
	let layout = context.layouts.get(kind);
	let platform = session.toolchain.platform(kind);
	let deps = &layout.deps;
	let name = unified.unwrap_or(&group[0].stem);
	let exe = deps.join(platform.exe(name));
	let linker = linker(session, kind)?;
	let program = linker.program.as_ref().context("a captured link has a known linker")?;

	// Key: the toolchain, the linker and its environment, each target's recorded link and objects,
	// and everything each target depends on.
	let mut hasher = Hasher::new();
	hasher.update(LINK_VERSION);
	let dispatch = unified.map(|_| dispatcher(group));
	if let Some(source) = &dispatch {
		field(&mut hasher, source.as_bytes());
	}
	hasher.update(context.toolchain.as_bytes());
	let scope = match linker.digest {
		Some(linker) => {
			hasher.update(linker.as_bytes());
			Ambient::Link
		}
		None => {
			field(&mut hasher, program.as_os_str().as_encoded_bytes());
			Ambient::Script
		}
	};
	action.invocation.program = program.clone();
	action.invocation.cwd = session.workspace.root.clone();

	action.invocation.linker = linker.digest;
	action.invocation.args = group[0]
		.items
		.iter()
		.filter_map(|item| match item {
			Item::Flag(Arg::Literal(flag) | Arg::Profile(flag)) => Some(flag.clone()),
			Item::Flag(Arg::Sysroot { flag, path }) => Some(format!("{flag}<sysroot>/{path}")),
			_ => None,
		})
		.collect();
	for (name, value) in ambient(scope) {
		field(&mut hasher, name.as_bytes());
		field(&mut hasher, value.as_bytes());
		action.invocation.ambient.insert(name, value);
	}
	field(&mut hasher, name.as_bytes());
	for member in group {
		field(&mut hasher, member.stem.as_bytes());
		for unit in std::iter::once(member.unit).chain(closure(&session.graph.units, member.unit)) {
			let digest = built[unit].digest;
			action.invocation.dependencies.insert(
				session.trace.units[unit].clone(),
				crate::explain::Dependency { unit, digest },
			);
			hasher.update(digest.as_bytes());
		}
	}
	let key = hasher.finalize();
	let empty = BTreeMap::new();
	let inputs = Inputs {
		sysroot: Some(&session.toolchain.sysroot),
		script: None,
		workspace: &session.workspace.root,
		target: &layout.root,
		env: &empty,
		removed: &[],
	};
	// The unified executable also changes for unrelated siblings. Separate
	// the reported native files from objects and crates keyed per target.
	let native = |observed: &InputSet| -> Option<Digest> {
		if observed.0.contains_key("local-link") {
			return None;
		}
		let rust: HashSet<_> = group
			.iter()
			.flat_map(|member| member.objects.iter().map(|object| &object.path).chain(member.rlibs()))
			.collect();
		let mut hash = Hasher::new();
		for (name, digest) in &observed.0 {
			if !rust.contains(&inputs.file(name)?) {
				field(&mut hash, name.as_bytes());
				hash.update(digest.as_bytes());
			}
		}
		Some(hash.finalize())
	};
	let stamp = layout.stamp(&format!("link-{name}"));
	if let Some(fresh) = Stamp::fresh(context, &stamp, key, &inputs, deps)?
		&& fresh.files.first() == Some(&exe)
	{
		let native = native(&fresh.inputs);
		action.inputs = Some(fresh.inputs);
		// A fresh stamp can describe a splice baseline. Launch the bytes on disk.
		let digest = crate::cache::file_digest(&exe)?.to_hex().to_string();
		return Ok(Linked {
			exe,
			origin: Origin::Fresh,
			digest,
			native,
		});
	}
	// The launch table needs the executable alone. Reuse its hash in the stamp,
	// which also covers relative paths and any prelinked libraries.
	let record = |files: &[PathBuf], origin, observed: Option<InputSet>| -> Result<Linked> {
		let binary = crate::cache::file_digest(&exe)?;
		let digest = digest_with(deps, files, |path| {
			if path == exe {
				Ok(binary)
			} else {
				crate::cache::file_digest(path)
			}
		})?;
		let native = observed.as_ref().and_then(native);
		if let Some(observed) = observed {
			Stamp::write(&stamp, key, observed, files, digest, Vec::new())?;
		}
		Ok(Linked {
			exe: exe.clone(),
			origin,
			digest: binary.to_hex().to_string(),
			native,
		})
	};
	// The private SanCov image dies with its scratch tree. Only retain its compile inputs.
	let instrumented = matches!(session.build, crate::Build::Instrumented(_));
	let reason = if instrumented {
		vango_cache::telemetry::Miss::Disabled
	} else {
		match context.cache.fetch(key, &inputs, deps, action)? {
			Lookup::Hit(restored) => {
				ensure!(
					restored.files.first() == Some(&exe),
					"a cached link restored unexpected files"
				);
				action.inputs = Some(restored.inputs.clone());
				return record(&restored.files, Origin::Cache(restored.source), Some(restored.inputs));
			}
			Lookup::Miss(reason) => reason,
		}
	};

	// As with compiles, only a local run waits for a job token.
	let _token = action.acquire(|_| context.jobserver.acquire())?;
	let scratch = tempfile::tempdir_in(&layout.tmp)?;
	let mut cpu = Duration::ZERO;
	let mut objects: Vec<PathBuf> = Vec::new();
	if let Some(dispatch) = dispatch {
		let source = scratch.path().join("dispatch.c");
		fs::write(&source, dispatch)?;
		let object = scratch.path().join("dispatch.o");
		let finished = run(
			context,
			action,
			Command::new(program)
				.args(["-c", "-O2", "-fPIC", "-o"])
				.arg(&object)
				.arg(&source),
		)?;
		cpu += finished;
		objects.push(object);
	}
	// Lay out the first target's flags, filling each gap between them with every target's objects
	// (one allocator shim, each `main` renamed) and the union of their crates.
	let mut shim = group
		.iter()
		.find_map(|m| m.shim())
		.map(|o| o.path.clone())
		.filter(|_| unified.is_some());
	let gaps: Vec<Vec<Vec<&Item>>> = group.iter().map(|m| m.gaps()).collect();
	let mut args = Vec::new();
	let mut gap = 0;
	let mut in_gap = false;
	for item in &group[0].items {
		if let Item::Flag(flag) = item {
			args.push(match flag {
				Arg::Literal(flag) => flag.clone(),
				Arg::Profile(rel) => utf8(&layout.dest.join(rel))?.to_owned(),
				Arg::Sysroot { flag, path } => format!("{flag}{}", utf8(&session.toolchain.sysroot.join(path))?),
				Arg::Object(_) => unreachable!("only flags remain"),
			});
			in_gap = false;
			continue;
		}
		if in_gap {
			continue;
		}
		in_gap = true;
		for (member, member_gaps) in group.iter().zip(&gaps) {
			for item in &member_gaps[gap] {
				match item {
					Item::Object(object) => {
						let object = &member.objects[*object];
						if unified.is_none() {
							objects.push(object.path.clone());
						} else if object.main {
							let renamed = scratch.path().join(format!("{}.o", member.stem));
							rename_main(&object.path, &renamed, &entry(&member.stem))?;
							objects.push(renamed);
						} else if object.shim() {
							objects.extend(shim.take());
						} else {
							objects.push(object.path.clone());
						}
					}
					Item::Rlib(_) => {}
					Item::Flag(_) => unreachable!("gaps hold no flags"),
				}
			}
		}
		let rlibs = archives(gaps.iter().map(|runs| runs[gap].iter().filter_map(|item| item.rlib())));
		for path in objects.drain(..).chain(rlibs.into_iter().cloned()) {
			args.push(utf8(&path)?.to_owned());
		}
		gap += 1;
	}
	args.push("-o".into());
	args.push(utf8(&exe)?.to_owned());
	let thread = single_thread(program, &args);
	let mut files = vec![exe.clone()];
	// An isolated indexing link runs under the ordinary target's library
	// search path. Keep its private third-party objects in the executable.
	let prelinked = match unified {
		None if !matches!(session.build, crate::Build::Instrumented(_)) => {
			prelink::group(session, group[0].unit, linker, |dep| &built[dep])?
		}
		_ => None,
	};
	if let Some(prelinked) = prelinked {
		let mut link = |args: &[String], quiet: bool| {
			let mut command = Command::new(program);
			command.args(args);
			let (finished, status) = run_status(context, action, &mut command, quiet)?;
			cpu += finished;
			Ok(status)
		};
		let driver = prelink::Driver {
			program,
			cwd: &session.workspace.root,
		};
		let (rewritten, decision) = prelink::apply(driver, args, &prelinked, &mut link)?;
		args = rewritten;
		files.extend(decision.map(|name| prelink::outputs(deps, &name)).into_iter().flatten());
	}
	args.extend(thread.map(String::from));
	let _ = fs::remove_file(&exe);
	// Captured links have no enclosing rustc process to receive a report.
	let mut command = Command::new(program);
	command.args(args);
	let listing = scratch.path().join("link.d");
	let args = command.get_args().map(ToOwned::to_owned).collect::<Vec<_>>();
	let method = vango_exec::link::Method::detect(utf8(program)?, &args, &platform.triple);
	vango_exec::link::configure(&mut command, &method, &listing)?;
	let started = std::time::SystemTime::now();
	cpu += run(context, action, &mut command)?;
	let mut names = BTreeSet::new();
	let complete = if let Ok(paths) = vango_exec::link::inputs(method, &listing, Vec::new())
		&& !paths.is_empty()
		&& linker.digest.is_some()
	{
		for path in paths {
			let path = session.workspace.root.join(path);
			if !path.starts_with(scratch.path()) && !files.contains(&path) {
				names.insert(format!("file:{}", inputs.path(&path)?));
			}
		}
		true
	} else {
		let search = vango_exec::native_search(&built[group[0].unit].native_dirs, &platform.rustflags);
		inputs.local_link(&mut names, search)?;
		false
	};
	action.inputs = inputs.observe(names, started)?;
	if complete
		&& !instrumented
		&& context.cache.enabled()
		&& let Some(observed) = &action.inputs
	{
		context
			.cache
			.commit(key, observed.clone(), cpu, file_outputs(deps, &files)?);
	}
	record(&files, Origin::Ran(cpu, reason), action.inputs.clone())
}

/// Run a linker step as rustc runs its linker, with the toolchain's tools first on `PATH`.
fn run(context: &Ctx, action: &mut crate::explain::Action, command: &mut Command) -> Result<Duration> {
	let (cpu, status) = run_status(context, action, command, false)?;
	if !status.success() {
		let args: Vec<_> = command.get_args().map(|a| a.to_string_lossy()).collect();
		bail!(
			"linking failed with {status}: {} {}",
			command.get_program().display(),
			args.join(" ")
		);
	}
	Ok(cpu)
}

/// Run a linker step, returning its CPU time and status. A quiet step's output is discarded.
fn run_status(
	context: &Ctx,
	action: &mut crate::explain::Action,
	command: &mut Command,
	quiet: bool,
) -> Result<(Duration, ExitStatus)> {
	command
		.env("PATH", env::join_paths(tool_path(&context.session.toolchain))?)
		.env("LC_ALL", "C");
	let invocation = crate::rustc::Invocation {
		program: PathBuf::from(command.get_program()),
		args: command.get_args().map(|a| a.to_string_lossy().into_owned()).collect(),
		env: command
			.get_envs()
			.filter_map(|(k, v)| Some((k.to_str()?.to_owned(), v?.to_str()?.to_owned())))
			.collect(),
		cwd: context.session.workspace.root.clone(),
		removed: &[],
	};
	action.invocation.env.clone_from(&invocation.env);
	let finished = crate::process::plain(&invocation, &context.jobserver, |line| {
		if !quiet {
			eprintln!("{line}");
		}
	})?;
	action.add_cpu(finished.cpu_time);
	Ok((finished.cpu_time, finished.status))
}

pub(crate) fn entry(stem: &str) -> String {
	format!("__vango_entry_{}", stem.replace('-', "_"))
}

// Keep aliases beside the executable for $ORIGIN. Hash the id so rustc's output
// discovery cannot mistake the alias for another file with the unit's suffix.
fn alias(id: &str) -> String {
	format!("vango-launch-{}", crate::cache::digest_of(id.as_bytes()).to_hex())
}

impl Launch {
	/// Publish a path that selects this target even outside the Vango harness.
	pub fn publish(&self) -> Result<PathBuf> {
		let Some(id) = &self.test_id else {
			return Ok(self.executable.clone());
		};
		let path = self.executable.with_file_name(alias(id));
		if path.try_exists()? {
			fs::remove_file(&path)?;
		}
		fs::hard_link(&self.executable, &path)?;
		Ok(path)
	}
}

/// The harness selects by environment. External callers select by executable name.
fn dispatcher(group: &[&Member]) -> String {
	let mut source = String::from("#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n");
	for member in group {
		source.push_str(&format!("int {}(int, char **);\n", entry(&member.stem)));
	}
	source.push_str(&format!(
		r#"int main(int argc, char **argv) {{
	const char *path = argc ? argv[0] : "";
	const char *slash = strrchr(path, '/');
	const char *name = slash ? slash + 1 : path;
	const char *id = strncmp(name, "vango-launch-", sizeof("vango-launch-") - 1) ? getenv("{TEST_ID}") : NULL;
"#
	));
	for member in group {
		source.push_str(&format!(
			"\tif (strcmp(name, \"{}\") == 0 || (id && strcmp(id, \"{}\") == 0)) return {}(argc, argv);\n",
			alias(&member.stem),
			member.stem,
			entry(&member.stem)
		));
	}
	source.push_str(&format!("\tif (!id) fputs(\"vango: set {TEST_ID} to choose a test target in this binary\\n\", stderr);\n\telse fprintf(stderr, \"vango: no test target %s in this binary\\n\", id);\n\treturn 101;\n}}\n"));
	source
}

/// Copy an object, renaming its `main` so another `main` can dispatch to it.
pub(crate) fn rename_main(from: &Path, to: &Path, name: &str) -> Result<()> {
	let mut data = fs::read(from)?;
	match object::FileKind::parse(&*data)? {
		object::FileKind::Elf64 => patch_main::<object::elf::FileHeader64<object::Endianness>>(&mut data, name),
		object::FileKind::Elf32 => patch_main::<object::elf::FileHeader32<object::Endianness>>(&mut data, name),
		kind => bail!("cannot rename `main` in a {kind:?} object"),
	}
	.with_context(|| format!("renaming `main` in {}", from.display()))?;
	fs::write(to, data)?;
	Ok(())
}

/// Point the `main` symbol at a new name in a copy of the string table appended to the file. The old
/// bytes stay put: LLVM shares string tails, so `main` may end another symbol's name.
fn patch_main<Elf: FileHeader<Endian = object::Endianness>>(data: &mut Vec<u8>, name: &str) -> Result<()> {
	let (symbol, header, mut strings, endian, wide) = {
		let file = Elf::parse(&**data)?;
		let endian = file.endian()?;
		let sections = file.sections(endian, &**data)?;
		let symbols = sections.symbols(endian, &**data, object::elf::SHT_SYMTAB)?;
		let index = symbols
			.iter()
			.position(|s| {
				s.name(endian, symbols.strings()) == Ok(b"main")
					&& !s.is_undefined(endian)
					&& s.st_bind() == object::elf::STB_GLOBAL
			})
			.context("the object defines no `main`")?;
		let symtab = sections.section(symbols.section())?;
		let symbol = symtab.sh_offset(endian).into() + (index * size_of::<Elf::Sym>()) as u64;
		let strtab_index = symbols.string_section();
		let strtab = sections.section(strtab_index)?;
		let strings = strtab.data(endian, &**data)?.to_vec();
		let header = file.e_shoff(endian).into() + strtab_index.0 as u64 * u64::from(file.e_shentsize(endian));
		(symbol, header, strings, endian, file.is_type_64())
	};
	let offset = data.len() as u64;
	let name_offset = u32::try_from(strings.len())?;
	strings.extend_from_slice(name.as_bytes());
	strings.push(0);
	let size = strings.len() as u64;
	data.extend_from_slice(&strings);
	let mut put = |at: u64, bytes: &[u8]| {
		let at = at as usize;
		data[at..at + bytes.len()].copy_from_slice(bytes);
	};
	// `sh_offset` and `sh_size` sit at 24 and 32 in a 64-bit section header, 16 and 20 in a 32-bit one.
	if wide {
		put(header + 24, &endian.write_u64(offset));
		put(header + 32, &endian.write_u64(size));
	} else {
		put(header + 16, &endian.write_u32(u32::try_from(offset)?));
		put(header + 20, &endian.write_u32(u32::try_from(size)?));
	}
	// `st_name` leads both symbol layouts.
	put(symbol, &endian.write_u32(name_offset));
	Ok(())
}

#[cfg(test)]
mod test;
