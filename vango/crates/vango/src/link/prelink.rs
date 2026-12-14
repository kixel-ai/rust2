//! A dev link loads its third-party crates from a cached shared library, so a relink after a workspace
//! edit processes only the workspace's code. Whole archives keep every symbol a static link would
//! discard, so only a proven-safe group is prelinked and every other link stays static, chosen before
//! the executable links.

use std::{
	collections::HashSet,
	fs,
	path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use vango_cache::Hasher;

use super::{Linker, Object, cc_like, inspect_rlib, single_thread};
use crate::{
	Session,
	cache::field,
	exec::Built,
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
	field(&mut hasher, b"vango-prelink-v1");
	match linker.digest {
		Some(digest) => {
			hasher.update(digest.as_bytes());
		}
		None => field(&mut hasher, program.as_os_str().as_encoded_bytes()),
	}
	// Graph order puts each crate after its dependencies.
	let mut at = vec![None; units.len()];
	let mut local = vec![false; units.len()];
	let mut crates = Vec::new();
	for dep in super::closure(units, unit) {
		let lib = &units[dep];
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

/// How [`apply`] runs the linker: with these arguments, reporting whether it succeeded. A quiet run's
/// output is discarded.
pub type Run<'a> = dyn FnMut(&[String], bool) -> Result<bool> + 'a;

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
	let decision: Decision = match fs::read(&decision_path) {
		Ok(bytes) => serde_json::from_slice(&bytes).with_context(|| format!("reading {}", decision_path.display()))?,
		Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
			let decision = line.decide(program, group, &name, &library, run)?;
			let mut staged = tempfile::NamedTempFile::new_in(&line.deps)?;
			serde_json::to_writer(&mut staged, &decision)?;
			staged.persist(&decision_path)?;
			decision
		}
		Err(error) => return Err(error).with_context(|| format!("reading {}", decision_path.display())),
	};
	if decision.crates.is_empty() {
		return Ok((args, Some(name)));
	}
	let chosen: Vec<&str> = decision.crates.iter().map(String::as_str).collect();
	let mut out = line.substitute(&chosen, &library, true)?;
	out.push(RPATH.into());
	Ok((out, Some(name)))
}

/// A link line as [`apply`] reads it.
struct Line<'a> {
	args: &'a [String],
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

	/// rustc's own objects and its temporary directory, which change with every compile of the
	/// executable's crate.
	fn own(&self, arg: &str) -> bool {
		let path = Path::new(arg);
		(arg.ends_with(".o") && path.starts_with(&self.profile))
			|| path.strip_prefix(&self.deps).is_ok_and(|rel| {
				rel.components().count() > 1
					&& rel
						.components()
						.next()
						.and_then(|c| c.as_os_str().to_str())
						.is_some_and(|c| c.starts_with("rustc"))
			})
	}

	/// The decision's name: the group's key and every argument but the executable's own inputs and
	/// output, with the profile directory as a token so worktrees share it.
	fn name(&self, group: &Group) -> String {
		let mut hasher = Hasher::new();
		field(&mut hasher, group.key.as_bytes());
		let profile = self.profile.to_string_lossy();
		let mut args = self.args.iter();
		while let Some(arg) = args.next() {
			if arg == "-o" {
				args.next();
				continue;
			}
			if self.own(arg) || (arg.ends_with(".rlib") && Path::new(arg).starts_with(&self.profile)) {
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
		let mut dynamic = true;
		let mut placed = false;
		let mut args = self.args.iter();
		while let Some(arg) = args.next() {
			match arg.as_str() {
				"-Wl,-Bstatic" => dynamic = false,
				"-Wl,-Bdynamic" => dynamic = true,
				"-o" | "-L" if !program => {
					if let Some(next) = args.next()
						&& arg == "-L" && !self.own(next)
					{
						out.extend([arg.clone(), next.clone()]);
					}
					continue;
				}
				_ => {}
			}
			match self.crate_of(arg) {
				Some(file) if chosen.contains(&file) => {
					if !placed {
						placed = true;
						out.push("-Wl,-Bdynamic".into());
						out.push(crate::rustc::utf8(library)?.to_owned());
						out.push(if dynamic { "-Wl,-Bdynamic" } else { "-Wl,-Bstatic" }.into());
					}
					continue;
				}
				Some(_) if !program => continue,
				_ if !program && self.own(arg) => continue,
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
		let mut args = self.args.iter();
		while let Some(arg) = args.next() {
			match arg.as_str() {
				"-o" => {
					args.next();
					continue;
				}
				"-L" => {
					if let Some(dir) = args.next()
						&& !self.own(dir)
					{
						out.extend([arg.clone(), dir.clone()]);
					}
					continue;
				}
				"-pie" | "-no-pie" => continue,
				_ if self.own(arg) || arg.ends_with(".rlib") && self.crate_of(arg).is_none() => continue,
				_ => {}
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
	/// in a static link that kept that code. The program's own code only adds definitions.
	fn decide(&self, program: &Path, group: &Group, name: &str, library: &Path, run: &mut Run) -> Result<Decision> {
		let mut excluded = vec![false; group.crates.len()];
		for (index, krate) in group.crates.iter().enumerate() {
			excluded[index] = !self.present.contains(krate.file.as_str())
				|| krate.deps.iter().any(|d| excluded[*d])
				|| inspect_rlib(&self.deps.join(&krate.file))?.section;
		}
		let chosen: Vec<&str> = group
			.crates
			.iter()
			.zip(&excluded)
			.filter(|(_, excluded)| !**excluded)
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
		if !run(&build, false)? {
			bail!("building {} failed", library.display());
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
		if !run(&proof, true)? {
			return Ok(Decision::default());
		}
		fs::rename(&staged, library)?;
		Ok(Decision {
			crates: chosen.into_iter().map(String::from).collect(),
		})
	}
}

#[cfg(test)]
mod test;
