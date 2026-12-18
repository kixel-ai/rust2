//! A dev link loads its third-party crates from a cached shared library, so a relink after a workspace
//! edit processes only the workspace's code. Whole archives keep every symbol a static link would
//! discard, so only a proven-safe group is prelinked and every other link stays static, chosen before
//! the executable links.

use std::{
	collections::HashSet,
	fs,
	path::{Path, PathBuf},
	process::ExitStatus,
};

use anyhow::{Context, Result, bail};
#[cfg(unix)]
use object::read::elf::FileHeader;
use serde::{Deserialize, Serialize};
use vango_cache::Hasher;

use super::{Linker, Object, cc_like, inspect_rlib, single_thread};
use crate::{
	Session,
	cache::field,
	exec::{Ambient, Built, ambient},
	package::CrateType,
	profile::Lto,
	unit::{Mode, Unit},
};

/// Set on rustc's environment: the [`Group`] a link may prelink, as JSON.
pub const GROUP: &str = "VANGO_PRELINK";
/// Beside an executable: the name of the prelink decision it linked with.
pub const SIDECAR: &str = ".vprelink";
/// The names of decisions and their shared libraries.
const PREFIX: &str = "libvango-3p-";
/// Where a relinked executable looks for its shared library: beside it in `deps/`, from the profile
/// directory a binary is copied to, and from `examples/`.
const RPATH: &str = "-Wl,-rpath,$ORIGIN:$ORIGIN/deps:$ORIGIN/../deps";

/// The third-party crates one link may prelink.
#[derive(Debug, Deserialize, Serialize)]
pub struct Group {
	/// The linker and every candidate's name, content, and dependencies, hashed.
	key: String,
	/// Dependencies first.
	crates: Vec<Crate>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Crate {
	/// The rlib's file name, as it appears on the link line.
	file: String,
	/// Indices of the candidates it depends on.
	deps: Vec<usize>,
}

/// What a key's group links as: the crates in its shared library, or none for a static link.
#[derive(Debug, Default, Deserialize, Serialize)]
struct Decision {
	crates: Vec<String>,
}

/// Whether `unit` may prelink: an executable of a dev profile whose crates compile to machine code.
fn eligible(unit: &Unit) -> bool {
	let profile = &unit.profile;
	!profile.release
		&& matches!(profile.lto, Lto::Off | Lto::Bool(false))
		&& profile.split_debuginfo.as_deref().is_none_or(|s| s == "off")
		&& !unit.is_custom_build()
		&& (unit.mode == Mode::Test || unit.target.crate_types.contains(&CrateType::Bin))
}

/// The third-party crates a link of `unit` may prelink: each library from a registry or git source
/// that `unit` links, except one that depends on a local crate, and the crates depending on it, whose
/// symbols the shared library would take from the program. `None` when the unit never prelinks.
pub fn group<'a>(
	session: &Session,
	unit: usize,
	linker: &Linker,
	built: impl Fn(usize) -> &'a Built,
) -> Result<Option<Group>> {
	let units = &session.graph.units;
	let root = &units[unit];
	let program = match &linker.program {
		Some(program) if eligible(root) && cc_like(program) => program,
		_ => return Ok(None),
	};
	let mut hasher = Hasher::new();
	field(&mut hasher, b"vango-prelink-v4");
	// The linker and its environment, as the enclosing link keys them.
	let scope = match linker.digest {
		Some(digest) => {
			hasher.update(digest.as_bytes());
			Ambient::Link
		}
		None => {
			field(&mut hasher, program.as_os_str().as_encoded_bytes());
			Ambient::Script
		}
	};
	for (name, value) in ambient(scope) {
		field(&mut hasher, name.as_bytes());
		field(&mut hasher, value.as_bytes());
	}
	// Graph order puts each crate after its dependencies.
	let mut at = vec![None; units.len()];
	let mut local = vec![false; units.len()];
	let mut crates = Vec::new();
	for dep in super::closure(units, unit) {
		let lib = &units[dep];
		// An unbundled native library reaches the shared link via -L, outside the rlib.
		if lib.mode == Mode::RunCustomBuild {
			let output = built(dep);
			if output
				.script
				.as_ref()
				.is_some_and(|s| !s.directives.link_search.is_empty())
			{
				hasher.update(output.digest.as_bytes());
			}
			continue;
		}
		let rlib = lib.mode == Mode::Build
			&& lib.kind == root.kind
			&& lib
				.target
				.crate_types
				.iter()
				.any(|t| matches!(t, CrateType::Lib | CrateType::RLib));
		if !rlib {
			continue;
		}
		let linked: Vec<usize> = lib
			.deps
			.iter()
			.map(|d| d.unit)
			.filter(|d| at[*d].is_some() || local[*d])
			.collect();
		if session.workspace.is_local(&lib.package) || linked.iter().any(|d| local[*d]) {
			local[dep] = true;
			continue;
		}
		let built = built(dep);
		let file = built
			.files
			.iter()
			.find(|f| f.extension().is_some_and(|e| e == "rlib"))
			.and_then(|f| f.file_name()?.to_str())
			.with_context(|| format!("{} built no rlib", lib.target.name))?;
		let deps: Vec<usize> = linked.iter().filter_map(|d| at[*d]).collect();
		field(&mut hasher, file.as_bytes());
		hasher.update(built.digest.as_bytes());
		for dep in &deps {
			hasher.update(&(*dep as u64).to_le_bytes());
		}
		at[dep] = Some(crates.len());
		crates.push(Crate {
			file: file.to_owned(),
			deps,
		});
	}
	if crates.is_empty() {
		return Ok(None);
	}
	Ok(Some(Group {
		key: hasher.finalize().to_hex().to_string(),
		crates,
	}))
}

/// The files a link with decision `name` leaves in `deps/` beside its executable: the decision, and
/// the shared library when the group prelinks.
pub fn outputs(deps: &Path, name: &str) -> Vec<PathBuf> {
	let mut files = vec![deps.join(format!("{name}.json"))];
	let library = deps.join(format!("{name}.so"));
	if library.exists() {
		files.push(library);
	}
	files
}

/// The prelinked libraries `exe` loads, found where its run path looks.
#[cfg(unix)]
pub fn libraries(exe: &Path) -> Result<Vec<PathBuf>> {
	let data = fs::read(exe)?;
	let needed = match object::FileKind::parse(&*data)? {
		object::FileKind::Elf64 => needed::<object::elf::FileHeader64<object::Endianness>>(&data),
		object::FileKind::Elf32 => needed::<object::elf::FileHeader32<object::Endianness>>(&data),
		_ => return Ok(Vec::new()),
	}
	.with_context(|| format!("reading {}", exe.display()))?;
	let dir = exe.parent().context("the executable has no directory")?;
	let mut found = Vec::new();
	for name in needed.iter().filter(|n| n.starts_with(PREFIX)) {
		let library = [dir.to_owned(), dir.join("deps"), dir.join("../deps")]
			.into_iter()
			.map(|d| d.join(name))
			.find(|p| p.exists())
			.with_context(|| format!("{} needs {name}, which is not beside it", exe.display()))?;
		found.push(library);
	}
	Ok(found)
}

/// The names in an ELF file's `DT_NEEDED` entries.
#[cfg(unix)]
fn needed<Elf: FileHeader<Endian = object::Endianness>>(data: &[u8]) -> Result<Vec<String>> {
	let header = Elf::parse(data)?;
	let endian = header.endian()?;
	let table = header.sections(endian, data)?.dynamic_table(endian, data)?;
	table
		.iter()
		.filter(|entry| entry.tag == object::elf::DT_NEEDED)
		.map(|entry| Ok(String::from_utf8(table.string(entry)?.to_vec())?))
		.collect()
}

/// Identify a prelink pair without treating ordinary build outputs as link decisions.
pub(crate) fn decision_path(path: &Path) -> Option<PathBuf> {
	let key = path.file_stem()?.to_str()?.strip_prefix(PREFIX)?;
	(key.len() == 32
		&& key.bytes().all(|b| b.is_ascii_hexdigit())
		&& matches!(path.extension()?.to_str()?, "json" | "so"))
	.then(|| path.with_extension("json"))
}

fn lock(path: &Path) -> Result<fs::File> {
	let file = fs::File::options()
		.create(true)
		.truncate(false)
		.write(true)
		.open(path.with_extension("lock"))?;
	file.lock()?;
	Ok(file)
}

fn read(path: &Path) -> Result<Option<Decision>> {
	match fs::read(path) {
		Ok(bytes) => {
			let decision: Decision =
				serde_json::from_slice(&bytes).with_context(|| format!("reading {}", path.display()))?;
			Ok((decision.crates.is_empty() || path.with_extension("so").try_exists()?).then_some(decision))
		}
		Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
		Err(error) => Err(error).with_context(|| format!("reading {}", path.display())),
	}
}

/// Restore a staged pair only if another link has not published it during the transfer.
pub(crate) fn publish(path: &Path, stage: &Path) -> Result<()> {
	let decision = stage.join(path.file_name().context("missing decision name")?);
	let cached = read(&decision)?.context("incomplete cached prelink")?;
	let _lock = lock(path)?;
	if let Some(existing) = read(path)? {
		if existing.crates != cached.crates {
			bail!("inconsistent prelink decisions for {}", path.display());
		}
		return Ok(());
	}
	if cached.crates.is_empty() {
		remove_orphan(&path.with_extension("so"))?;
	} else {
		fs::rename(decision.with_extension("so"), path.with_extension("so"))?;
	}
	fs::rename(decision, path)?;
	Ok(())
}

// A previous publisher can have stopped between the library and the decision.
fn remove_orphan(library: &Path) -> Result<()> {
	if library.try_exists()? {
		fs::remove_file(library)?;
	}
	Ok(())
}

/// How [`apply`] runs the linker: with these arguments, returning its status. A quiet run's output is
/// discarded.
pub type Run<'a> = dyn FnMut(&[String], bool) -> Result<ExitStatus> + 'a;

/// Rewrite the link `args` of `program` to load `group`'s proven-safe crates from a shared library
/// beside the output, deciding and building it the first time its key links. Returns the arguments and
/// the decision's name, which also names the shared library, or `None` when the link cannot prelink.
pub fn apply(program: &Path, args: Vec<String>, group: &Group, run: &mut Run) -> Result<(Vec<String>, Option<String>)> {
	let Some(line) = Line::new(program, &args, group)? else {
		return Ok((args, None));
	};
	let name = line.name(group);
	let decision_path = line.deps.join(format!("{name}.json"));
	let library = line.deps.join(format!("{name}.so"));
	let _lock = lock(&decision_path)?;
	let decision = match read(&decision_path)? {
		Some(decision) => decision,
		None => {
			let decision = line.decide(program, group, &name, &library, run)?;
			if decision.crates.is_empty() {
				remove_orphan(&library)?;
			}
			let mut staged = tempfile::NamedTempFile::new_in(&line.deps)?;
			serde_json::to_writer(&mut staged, &decision)?;
			staged.persist(&decision_path)?;
			decision
		}
	};
	if decision.crates.is_empty() {
		return Ok((args, Some(name)));
	}
	let chosen: Vec<&str> = decision.crates.iter().map(String::as_str).collect();
	let mut out = line.substitute(&chosen, &library, true)?;
	out.push(RPATH.into());
	Ok((out, Some(name)))
}

/// rustc's own objects and its temporary directory, which change with every compile of the
/// executable's crate.
fn own(profile: &Path, deps: &Path, arg: &str) -> bool {
	let path = Path::new(arg);
	(arg.ends_with(".o") && path.starts_with(profile))
		|| path.strip_prefix(deps).is_ok_and(|rel| {
			rel.components().count() > 1
				&& rel
					.components()
					.next()
					.and_then(|c| c.as_os_str().to_str())
					.is_some_and(|c| c.starts_with("rustc"))
		})
}

/// A link line as [`apply`] reads it.
struct Line<'a> {
	args: &'a [String],
	/// Shared and proof links omit the program's transient inputs and output.
	auxiliary: Vec<String>,
	deps: PathBuf,
	profile: PathBuf,
	/// The group's crate files on the line.
	present: HashSet<&'a str>,
}

impl<'a> Line<'a> {
	/// The line, when it links an executable through lld with a C compiler driver and names some of
	/// `group`'s crates.
	fn new(program: &Path, args: &'a [String], group: &'a Group) -> Result<Option<Self>> {
		let lld = single_thread(program, args).is_some();
		let fully_static = args.iter().any(|a| a == "-static" || a == "-static-pie");
		if !cc_like(program) || !lld || fully_static {
			return Ok(None);
		}
		let out = args
			.windows(2)
			.find(|w| w[0] == "-o")
			.map(|w| PathBuf::from(&w[1]))
			.context("the linker has no -o")?;
		let deps = out.parent().context("the output has no directory")?.to_owned();
		let profile = deps.parent().context("deps/ has no parent")?.to_owned();
		let mut line = Self {
			args,
			auxiliary: Vec::new(),
			deps,
			profile,
			present: HashSet::new(),
		};
		let files: HashSet<&str> = group.crates.iter().map(|c| c.file.as_str()).collect();
		let present: HashSet<&'a str> = args
			.iter()
			.filter_map(|arg| line.crate_of(arg))
			.filter(|file| files.contains(file))
			.collect();
		if present.is_empty() {
			return Ok(None);
		}
		line.present = present;
		// Decode the driver's forwarding syntax before consuming paired operands. A search
		// path can span two -Xlinker flags or sit between unrelated -Wl options.
		let mut iter = args.iter();
		let mut words = Vec::new();
		while let Some(arg) = iter.next() {
			if arg == "-Xlinker" {
				words.push((iter.next().context("missing -Xlinker operand")?.as_str(), true));
			} else if let Some(list) = arg.strip_prefix("-Wl,") {
				words.extend(list.split(',').map(|word| (word, true)));
			} else {
				words.push((arg.as_str(), false));
			}
		}
		// Only substitute ordinary archive operands. Forwarded archives must keep their
		// driver prefix, and can occur inside a single comma-separated option.
		if words.iter().any(|(word, forwarded)| {
			*forwarded && (word.ends_with(".rlib") || matches!(*word, "-static" | "--static" | "-static-pie"))
		}) {
			return Ok(None);
		}
		let mut emit = |(word, forwarded): (&str, bool)| {
			if forwarded && word.contains(',') {
				line.auxiliary.extend(["-Xlinker".into(), word.to_owned()]);
			} else if forwarded {
				line.auxiliary.push(format!("-Wl,{word}"));
			} else {
				line.auxiliary.push(word.into());
			}
		};
		let mut words = words.into_iter();
		while let Some((word, forwarded)) = words.next() {
			match word {
				"-o" => {
					words.next().context("missing -o operand")?;
				}
				"-L" | "--library-path" => {
					let dir = words.next().context("missing library path")?;
					if !own(&line.profile, &line.deps, dir.0) {
						emit((word, forwarded));
						emit(dir);
					}
				}
				_ => {
					let path = word
						.strip_prefix("-L")
						.or_else(|| word.strip_prefix("--library-path="))
						.unwrap_or(word);
					if !own(&line.profile, &line.deps, path) {
						emit((word, forwarded));
					}
				}
			}
		}
		Ok(Some(line))
	}

	/// The file name of the crate `arg` links from `deps/`.
	fn crate_of<'b>(&self, arg: &'b str) -> Option<&'b str> {
		let path = Path::new(arg);
		if !arg.ends_with(".rlib") || path.parent() != Some(&self.deps) {
			return None;
		}
		path.file_name()?.to_str()
	}

	/// The decision's name: the group's key, the group's crates on the line, and every argument but the
	/// executable's own inputs and output, with the profile directory as a token so worktrees share it.
	fn name(&self, group: &Group) -> String {
		let mut hasher = Hasher::new();
		field(&mut hasher, group.key.as_bytes());
		for krate in group.crates.iter().filter(|c| self.present.contains(c.file.as_str())) {
			field(&mut hasher, krate.file.as_bytes());
		}
		let profile = self.profile.to_string_lossy();
		for arg in &self.auxiliary {
			if arg.ends_with(".rlib") && Path::new(arg).starts_with(&self.profile) {
				continue;
			}
			field(&mut hasher, arg.replace(&*profile, "<profile>").as_bytes());
		}
		format!("{PREFIX}{}", &hasher.finalize().to_hex()[..32])
	}

	/// The line with `library` in place of the `chosen` crates. Without the `program`, it also leaves
	/// out the output, rustc's own objects and temporary directory, and the other crates from `deps/`,
	/// which are the executable's own and the ones it keeps static.
	fn substitute(&self, chosen: &[&str], library: &Path, program: bool) -> Result<Vec<String>> {
		let mut out = Vec::with_capacity(self.args.len());
		let mut placed = false;
		for arg in if program { self.args } else { &self.auxiliary } {
			match self.crate_of(arg) {
				Some(file) if chosen.contains(&file) => {
					if !placed {
						placed = true;
						out.push("-Wl,--push-state,-Bdynamic".into());
						out.push(crate::rustc::utf8(library)?.to_owned());
						out.push("-Wl,--pop-state".into());
					}
					continue;
				}
				Some(_) if !program => continue,
				_ => out.push(arg.clone()),
			}
		}
		Ok(out)
	}

	/// The `chosen` crates as one shared library: whole archives, with the native libraries and flags
	/// of the line, and the toolchain's crates left for the executable to define.
	fn shared(&self, chosen: &[&str]) -> Vec<String> {
		let mut out = Vec::new();
		let mut placed = false;
		for arg in &self.auxiliary {
			if matches!(arg.strip_prefix("-Wl,").unwrap_or(arg), "-pie" | "-no-pie")
				|| arg.ends_with(".rlib") && self.crate_of(arg).is_none()
			{
				continue;
			}
			match self.crate_of(arg) {
				Some(file) if chosen.contains(&file) => {
					if !placed {
						placed = true;
						out.push("-Wl,--whole-archive".into());
						out.extend(
							self.args
								.iter()
								.filter(|a| self.crate_of(a).is_some_and(|f| chosen.contains(&f)))
								.cloned(),
						);
						out.push("-Wl,--no-whole-archive".into());
					}
				}
				Some(_) => {}
				None => out.push(arg.clone()),
			}
		}
		out
	}

	/// Choose the group's proven-safe crates and build their shared library.
	///
	/// A group is proven safe when none of its crates carries a constructor or linker-collected section,
	/// which a whole archive would run or gather even where a static link drops its member (such a crate
	/// and the crates depending on it stay static), and the shared library of the rest, as whole
	/// archives, links into an executable made of nothing else from the line: the toolchain's crates,
	/// the native libraries and flags, `main`, and rustc's allocator shim, which every executable
	/// defines. lld refuses an executable whose shared libraries leave a symbol undefined, so every
	/// reference the library keeps then resolves against what the real executable exports, as it would
	/// in a static link that kept that code. The stub cannot check references in the other direction:
	/// an executable edit can add a call to a hidden native definition without changing the key.
	/// Keep those archives and their dependents static too.
	fn decide(&self, program: &Path, group: &Group, name: &str, library: &Path, run: &mut Run) -> Result<Decision> {
		// Absence from the line alone does not keep a crate's dependents static.
		let mut excluded = vec![false; group.crates.len()];
		for (index, krate) in group.crates.iter().enumerate() {
			excluded[index] = krate.deps.iter().any(|d| excluded[*d])
				|| (self.present.contains(krate.file.as_str()) && {
					let rlib = inspect_rlib(&self.deps.join(&krate.file))?;
					rlib.section || rlib.hidden_native
				});
		}
		let chosen: Vec<&str> = group
			.crates
			.iter()
			.zip(&excluded)
			.filter(|(krate, excluded)| !**excluded && self.present.contains(krate.file.as_str()))
			.map(|(krate, _)| krate.file.as_str())
			.collect();
		if chosen.is_empty() {
			return Ok(Decision::default());
		}
		let thread = single_thread(program, self.args).map(String::from);
		let scratch = tempfile::tempdir_in(&self.deps)?;
		let staged = scratch.path().join(format!("{name}.so"));

		let mut build = self.shared(&chosen);
		build.extend(["-shared".into(), format!("-Wl,-soname,{name}.so"), "-o".into()]);
		build.push(crate::rustc::utf8(&staged)?.to_owned());
		build.extend(thread.clone());
		// Whole archives can fail where a static link succeeds, such as a duplicate symbol or a member
		// built without PIC, so that too keeps the group static.
		if !settled(run(&build, true)?, library)? {
			return Ok(Decision::default());
		}

		let mut proof = self.substitute(&chosen, &staged, false)?;
		proof.push("-o".into());
		proof.push(crate::rustc::utf8(&scratch.path().join("proof"))?.to_owned());
		proof.push("-Wl,--defsym=main=0".into());
		for object in self
			.args
			.iter()
			.filter(|a| a.ends_with(".o") && Path::new(a).starts_with(&self.profile))
		{
			let object = Object::inspect(Path::new(object))?;
			if object.shim() {
				proof.extend(object.defines.iter().map(|symbol| format!("-Wl,--defsym={symbol}=0")));
			}
		}
		proof.extend(thread);
		if !settled(run(&proof, true)?, library)? {
			return Ok(Decision::default());
		}
		fs::rename(&staged, library)?;
		Ok(Decision {
			crates: chosen.into_iter().map(String::from).collect(),
		})
	}
}

/// Whether a linker step succeeded, or an error when a signal stopped it, which says nothing about the
/// group and so must not persist as a static decision.
fn settled(status: ExitStatus, library: &Path) -> Result<bool> {
	if status.code().is_none() {
		bail!("linking {} stopped: {status}", library.display());
	}
	Ok(status.success())
}

#[cfg(test)]
mod test;
