//! Answering a body-only edit of a workspace crate without rebuilding what depends on it: the edited
//! unit compiles on its own, and the objects of it that changed are spliced into every executable
//! already linked from it, in milliseconds instead of a rebuild of each dependent and a link.
//!
//! A unit that may splice keeps a copy of its Rust sources as each compile read them. When it is
//! next stale with only its sources changed, [`classify`] compares each changed file with that copy,
//! and an edit that touches nothing another crate compiles (see there) compiles the unit alone,
//! with its own incremental state, while its outputs wait aside. Its dependents see the unit as it
//! last built, so they and the links stay fresh, and once they are, each changed object is spliced
//! into the executables that link the unit (see [`elf`]). The unit's own outputs and stamp stay as
//! they were, so the next build compares against the same baseline and a build that cannot splice
//! rebuilds from it in full.
//!
//! A build first undoes the splices left in the executables it links or launches, so whatever it
//! links or keeps fresh is what the linker wrote. Anything a splice cannot answer, an edit the
//! classifier refuses, a dependent that would run or copy the unit's code itself, or an object the
//! splicer refuses, says why on stderr and builds in full.

mod classify;
mod elf;

use std::{
	collections::{BTreeMap, BTreeSet, HashSet},
	ffi::OsString,
	fs,
	path::{Path, PathBuf},
	sync::{
		Arc, Mutex,
		atomic::{AtomicBool, Ordering},
	},
	time::{Duration, SystemTime},
};

use anyhow::{Context, Result, bail, ensure};
use object::read::archive::ArchiveFile;
use serde::{Deserialize, Serialize};
use vango_cache::{Digest, InputSet};

use crate::{
	Session,
	cache::{self, Inputs},
	exec::{Built, Ctx, Origin, Stamp, describe, files_digest, render, warned},
	layout::{Layout, Layouts, crate_name},
	link::{self, Launch, Plan},
	package::CrateType,
	process,
	rustc::{self, DepView, Invocation, links},
	toolchain::LintDriver,
	unit::{Codegen, Mode},
};

/// Where a layout keeps splice state: the sources each unit last compiled, and each splice's undo.
const STATE: &str = ".vango-splice";

/// One build's splices: whether it may splice, why each unit cannot, and what is left to splice.
pub struct Splicer {
	enabled: AtomicBool,
	/// Whether a unit could splice at all, so it keeps a copy of its sources.
	own: Vec<bool>,
	/// Why a unit cannot splice in this build whatever its edit, from it or what depends on it.
	refusals: Vec<Option<String>>,
	pending: Mutex<Vec<Pending>>,
}

/// A unit compiled on its own, whose objects wait to be spliced.
struct Pending {
	unit: usize,
	/// Its objects whose content differs from every object it last linked from.
	objects: Vec<PathBuf>,
	/// Holds `objects` until the splice.
	_scratch: tempfile::TempDir,
}

/// A unit's outputs, moved out of the way of a compile that writes where they were: with the
/// `--remap-path-prefix` vango passes, rustc reuses the code an incremental compile kept only when
/// the next one writes its outputs to the same place. They go back with [`Aside::put_back`], or
/// when dropped.
struct Aside {
	/// Where they wait.
	dir: PathBuf,
	out: PathBuf,
	/// What every name of the unit's outputs holds: its metadata hash.
	suffix: String,
	names: Vec<OsString>,
	put_back: bool,
}

impl Aside {
	/// Move them aside, into a directory [`recover`] has emptied.
	fn take(dir: PathBuf, out: &Path, meta: &str) -> Result<Aside> {
		fs::create_dir_all(&dir)?;
		let mut aside = Aside {
			dir,
			out: out.to_owned(),
			suffix: format!("-{meta}"),
			names: Vec::new(),
			put_back: false,
		};
		for name in aside.owned()? {
			fs::rename(out.join(&name), aside.dir.join(&name))?;
			aside.names.push(name);
		}
		Ok(aside)
	}

	/// The names in the output directory that are the unit's, as a compile writes them.
	fn owned(&self) -> Result<Vec<OsString>> {
		let mut names = Vec::new();
		for entry in fs::read_dir(&self.out)? {
			let name = entry?.file_name();
			if name.to_str().is_some_and(|it| it.contains(&self.suffix)) {
				names.push(name);
			}
		}
		names.sort();
		Ok(names)
	}

	/// Replace what the compile wrote with the outputs it found.
	fn put_back(&mut self) -> Result<()> {
		self.put_back = true;
		for name in self.owned()? {
			fs::remove_file(self.out.join(name))?;
		}
		for name in &self.names {
			fs::rename(self.dir.join(name), self.out.join(name))?;
		}
		fs::remove_dir_all(&self.dir)?;
		Ok(())
	}
}

/// Put back the outputs a splice left aside when it was interrupted before it could, unless a compile
/// since wrote the ones the stamp names.
fn recover(dir: &Path, out: &Path, meta: &str, stamp: &Stamp) -> Result<()> {
	if !dir.exists() {
		return Ok(());
	}
	if files_digest(out, &stamp.files).ok() == Some(stamp.digest) {
		fs::remove_dir_all(dir)?;
		return Ok(());
	}
	let mut names = Vec::new();
	for entry in fs::read_dir(dir)? {
		names.push(entry?.file_name());
	}
	Aside {
		dir: dir.to_owned(),
		out: out.to_owned(),
		suffix: format!("-{meta}"),
		names,
		put_back: false,
	}
	.put_back()
}

impl Drop for Aside {
	fn drop(&mut self) {
		if !self.put_back {
			let _ = self.put_back();
		}
	}
}

impl Splicer {
	pub fn new(session: &Session) -> Result<Self> {
		let units = &session.graph.units;
		let mut dependents = vec![Vec::new(); units.len()];
		for (index, unit) in units.iter().enumerate() {
			for dep in &unit.deps {
				dependents[dep.unit].push(index);
			}
		}
		let mut own = Vec::with_capacity(units.len());
		let mut refusals = Vec::with_capacity(units.len());
		for index in 0..units.len() {
			let refusal = refuse_own(session, index)?;
			own.push(refusal.is_none());
			refusals.push(match refusal {
				Some(why) => Some(why),
				None => refuse_dependents(session, index, &dependents)?,
			});
		}
		Ok(Self {
			enabled: AtomicBool::new(true),
			own,
			refusals,
			pending: Mutex::new(Vec::new()),
		})
	}

	/// Build in full from here on, after a splice failed.
	pub fn disable(&self) {
		self.enabled.store(false, Ordering::Release);
		self.pending.lock().expect("unpoisoned").clear();
	}

	fn enabled(&self) -> bool {
		self.enabled.load(Ordering::Acquire)
	}
}

/// Why a unit's own compile cannot be spliced: only a workspace member's library or captured test
/// target, compiled to plain objects for ELF Linux, keeps the objects a splice needs.
fn refuse_own(session: &Session, index: usize) -> Result<Option<String>> {
	let unit = &session.graph.units[index];
	let platform = session.toolchain.platform(unit.kind);
	if !session.workspace.is_member(&unit.package)
		|| platform.os() != Some("linux")
		|| !cfg!(target_os = "linux")
		|| !matches!(platform.cfg("target_arch"), Some("x86_64" | "aarch64"))
	{
		return Ok(Some("only workspace members on Linux splice".into()));
	}
	let lib = unit.mode == Mode::Build
		&& !unit.is_custom_build()
		&& unit
			.target
			.crate_types
			.iter()
			.all(|t| matches!(t, CrateType::Lib | CrateType::RLib));
	let captured = unit.mode == Mode::Test && matches!(link::plan(session, index)?, Plan::Capture);
	if !lib && !captured {
		return Ok(Some("only libraries and test targets sharing a binary splice".into()));
	}
	if session.driver.is_some() && crate::dedup::overlay(&session.workspace, unit).is_some() {
		return Ok(Some("the driver compiles it".into()));
	}
	if !matches!(session.graph.codegen[index], Codegen::Object | Codegen::Off) {
		return Ok(Some("it compiles for link-time optimization".into()));
	}
	let profile = &unit.profile;
	if profile.split_debuginfo.as_deref().is_some_and(|s| s != "off") {
		return Ok(Some("its debuginfo is split".into()));
	}
	// rustc infers more functions inlinable across crates when it optimizes without incremental
	// compilation, and a downstream copy of one would miss the splice.
	if profile.opt_level != "0" && !profile.incremental {
		return Ok(Some("it optimizes without incremental compilation".into()));
	}
	Ok(None)
}

/// Why what depends on a unit stops a splice of it: anything that runs its code while building,
/// compiles it into a library of another format, or links it where the splice cannot follow.
fn refuse_dependents(session: &Session, index: usize, dependents: &[Vec<usize>]) -> Result<Option<String>> {
	let units = &session.graph.units;
	let mut seen = vec![false; units.len()];
	let mut stack = vec![index];
	let mut linked = units[index].mode == Mode::Test;
	while let Some(next) = stack.pop() {
		for &dependent in &dependents[next] {
			if std::mem::replace(&mut seen[dependent], true) {
				continue;
			}
			stack.push(dependent);
			let unit = &units[dependent];
			let name = || describe(session, unit);
			match unit.mode {
				Mode::Check => continue,
				// Doctests compile against the edit itself (see [`doctest_extern`]), which only works when
				// nothing else they link was compiled against the library as it last built.
				Mode::Doctest => {
					let through = unit
						.deps
						.iter()
						.any(|d| d.unit != index && link::closure(units, d.unit).contains(&index));
					if next != index || through {
						return Ok(Some(format!("doctests link it through another crate ({})", name())));
					}
					continue;
				}
				Mode::RunCustomBuild => return Ok(Some(format!("a build script runs it ({})", name()))),
				Mode::Build | Mode::Test => {}
			}
			if unit.is_custom_build() {
				return Ok(Some(format!("a build script links it ({})", name())));
			}
			let foreign = unit.target.crate_types.iter().any(|t| {
				matches!(
					t,
					CrateType::ProcMacro | CrateType::DyLib | CrateType::CDyLib | CrateType::StaticLib
				)
			});
			if foreign && unit.mode == Mode::Build {
				return Ok(Some(format!("it is linked into a library ({})", name())));
			}
			if links(unit) {
				if matches!(link::plan(session, dependent)?, Plan::Rustc) {
					return Ok(Some(format!("rustc links it itself ({})", name())));
				}
				if !matches!(session.graph.codegen[dependent], Codegen::Object | Codegen::Off) {
					return Ok(Some(format!("it is linked with link-time optimization ({})", name())));
				}
				if matches!(
					unit.profile.strip,
					crate::profile::Strip::Resolved(crate::profile::StripLevel::Symbols)
				) {
					return Ok(Some(format!("it is linked without symbols ({})", name())));
				}
				linked = true;
			}
		}
	}
	// With nothing linking it, a splice leaves nothing to answer and only the library stale.
	Ok((!linked).then(|| "nothing this build links uses it".into()))
}

fn state(layout: &Layout) -> PathBuf {
	layout.dest.join(STATE)
}

/// What a splice changed of an executable, so a later build can undo it.
#[derive(Deserialize, Serialize)]
struct Record {
	exe: PathBuf,
	/// The `-C metadata` of each unit that links or launches it: only a build of one of them
	/// relinks or splices it, so only such a build undoes it.
	owners: BTreeSet<String>,
	/// The file's length and modification time after the splice, which only the splice left.
	len: u64,
	modified: Duration,
	undo: elf::Undo,
}

fn modified(metadata: &fs::Metadata) -> Result<Duration> {
	Ok(metadata.modified()?.duration_since(SystemTime::UNIX_EPOCH)?)
}

/// Undo each splice an earlier build left in an executable this build links or launches, so it
/// starts from what the linker wrote. Others, such as every one under `vango check`, keep theirs.
pub fn restore(context: &Ctx) -> Result<()> {
	let ours: HashSet<&str> = context.metas.iter().map(String::as_str).collect();
	for layout in context.layouts.all() {
		let records = state(layout).join("records");
		let Ok(entries) = fs::read_dir(&records) else {
			continue;
		};
		for entry in entries {
			let path = entry?.path();
			let record: Option<Record> = fs::read(&path)
				.ok()
				.and_then(|bytes| serde_json::from_slice(&bytes).ok());
			if let Some(record) = record {
				if !record.owners.iter().any(|owner| ours.contains(owner.as_str())) {
					continue;
				}
				undo(&record)?;
			}
			fs::remove_file(&path)?;
		}
	}
	Ok(())
}

/// Undo a splice in a copy that then replaces the executable, unless it was written since, as by a
/// link. A hard link to it, as the published binary is, keeps the spliced code until a build that
/// succeeds publishes another, even if this one fails.
fn undo(record: &Record) -> Result<()> {
	let Ok(metadata) = fs::metadata(&record.exe) else {
		return Ok(());
	};
	if metadata.len() != record.len || modified(&metadata)? != record.modified {
		return Ok(());
	}
	let dir = record.exe.parent().context("an executable has no directory")?;
	let staged = tempfile::NamedTempFile::new_in(dir)?;
	// A copy within one filesystem shares its blocks where the filesystem can, as XFS and Btrfs do.
	fs::copy(&record.exe, staged.path())?;
	record
		.undo
		.apply(staged.as_file())
		.with_context(|| format!("undoing the splice of {}", record.exe.display()))?;
	staged.persist(&record.exe)?;
	Ok(())
}

/// Keep a copy of the Rust sources a unit's compile read, by content, as the baseline its next edit
/// is compared with, dropping copies no compile of it read.
pub fn remember(context: &Ctx, index: usize, meta: &str, inputs: &Inputs, read: &InputSet) -> Result<()> {
	if !context.splicer.own[index] {
		return Ok(());
	}
	let unit = &context.session.graph.units[index];
	let layout = context.layouts.get(unit.kind);
	// The edit a splice kept for doctests, which this compile's outputs now hold.
	let kept = state(layout).join("doctest").join(rlib(unit, meta));
	if kept.exists() {
		fs::remove_file(&kept)?;
	}
	let dir = state(layout).join("sources").join(meta);
	fs::create_dir_all(&dir)?;
	let mut kept = BTreeSet::new();
	for (name, digest) in &read.0 {
		let Some(path) = inputs.file(name).filter(|p| p.extension().is_some_and(|e| e == "rs")) else {
			continue;
		};
		let blob = digest.to_hex().to_string();
		let copy = dir.join(&blob);
		kept.insert(blob);
		if copy.exists() {
			continue;
		}
		let staged = tempfile::NamedTempFile::new_in(&dir)?;
		fs::copy(&path, staged.path())?;
		// A file saved since the compile read it is not that baseline.
		if cache::file_digest(staged.path())? == *digest {
			staged.persist(&copy)?;
		}
	}
	for entry in fs::read_dir(&dir)? {
		let entry = entry?;
		if entry.file_name().to_str().is_none_or(|name| !kept.contains(name)) {
			let _ = fs::remove_file(entry.path());
		}
	}
	Ok(())
}

/// A stale unit's compile, as a splice would run it.
pub struct Edit<'a> {
	pub index: usize,
	pub meta: &'a str,
	pub invocation: &'a Invocation,
	pub lint: Option<&'a LintDriver>,
	/// The compile's key, which must match the last one: only its sources may differ.
	pub key: Digest,
	pub inputs: &'a Inputs<'a>,
	pub stamp: &'a Path,
	pub out_dir: &'a Path,
	pub native_dirs: Vec<String>,
}

/// Compile an edited unit on its own and keep its changed objects to splice, handing its
/// dependents the unit as it last built. `None` when its dependents must rebuild instead.
pub fn attempt(
	context: &Ctx,
	edit: Edit,
	action: &mut crate::explain::Action,
	incremental: Option<&(Digest, PathBuf)>,
) -> Result<Option<Built>> {
	let splicer = &context.splicer;
	let index = edit.index;
	if !splicer.enabled() || !splicer.own[index] {
		return Ok(None);
	}
	let session = context.session;
	let unit = &session.graph.units[index];
	let layout = context.layouts.get(unit.kind);
	let Some(stamp) = Stamp::load(edit.stamp) else {
		return Ok(None);
	};
	let aside = state(layout).join("aside").join(edit.meta);
	recover(&aside, edit.out_dir, edit.meta, &stamp)?;
	if stamp.invocation != edit.key {
		return Ok(None);
	}
	// Waiting for a slot after classifying would leave time to save an edit rustc then compiles
	// unclassified. One saved while it runs is caught after.
	let token = context.token(action)?;
	let changed = edit.inputs.changed(&stamp.inputs)?;
	if changed.is_empty() {
		return Ok(None);
	}
	let refuse = |why: &str| {
		eprintln!(
			"vango: {}: rebuilding what depends on it: {why}",
			describe(session, unit)
		);
		Ok(None)
	};
	if let Some(why) = &splicer.refusals[index] {
		return refuse(why);
	}
	// Every Rust file its last compile read, which holds any include macro reading a changed one.
	let read: Vec<PathBuf> = stamp
		.inputs
		.0
		.keys()
		.filter_map(|name| edit.inputs.file(name))
		.filter(|path| path.extension().is_some_and(|e| e == "rs"))
		.collect();
	let sources = state(layout).join("sources").join(edit.meta);
	// Each changed file, with the digest of the text classified.
	let mut classified = Vec::new();
	for name in &changed {
		let Some(path) = edit.inputs.file(name) else {
			return refuse(&format!("{name} changed"));
		};
		let shown = path.strip_prefix(&session.workspace.root).unwrap_or(&path).display();
		if path.extension().is_none_or(|e| e != "rs") {
			return refuse(&format!("{shown} changed"));
		}
		if let Err(why) = classify::module(&unit.target.src_path, &path, &read) {
			return refuse(&format!("{shown} {why}"));
		}
		let Ok(old) = fs::read_to_string(sources.join(stamp.inputs.0[name].to_hex().to_string())) else {
			return refuse(&format!("no copy of {shown} as it last compiled"));
		};
		let Ok(new) = fs::read_to_string(&path) else {
			return refuse(&format!("{shown} is gone"));
		};
		if let Err(why) = classify::compare(&old, &new) {
			return refuse(&format!("{shown} {why}"));
		}
		classified.push((path, cache::digest_of(new.as_bytes())));
	}
	if files_digest(edit.out_dir, &stamp.files).ok() != Some(stamp.digest) {
		return Ok(None);
	}

	let scratch = tempfile::Builder::new().prefix("splice-").tempdir_in(&layout.tmp)?;
	let mut aside = Aside::take(aside, edit.out_dir, edit.meta)?;
	let invocation = match edit.lint {
		Some(lint) => rustc::wrap(edit.invocation, lint)?,
		None => edit.invocation.clone(),
	};
	let mounts = context.mounts_for(unit);
	action.record_seed(incremental);
	let finished = process::run(&invocation, &context.jobserver, mounts, |line| render(line, mounts))?;
	drop(token);
	if !finished.status.success() {
		bail!("rustc failed with {}", finished.status);
	}
	let resaved = edit.inputs.changed(&stamp.inputs)? != changed
		|| classified
			.iter()
			.any(|(path, digest)| cache::file_digest(path).ok() != Some(*digest));
	if resaved {
		aside.put_back()?;
		return refuse("its sources changed while it compiled");
	}
	let objects = match unit.mode {
		Mode::Test => {
			if let Some(why) = reshared(&aside)? {
				aside.put_back()?;
				return refuse(why);
			}
			changed_captures(&aside, scratch.path())?
		}
		_ => {
			let rlib = rlib(unit, edit.meta);
			let objects = changed_members(&aside, &rlib, scratch.path())?;
			let doctest = state(layout).join("doctest");
			fs::create_dir_all(&doctest)?;
			fs::rename(edit.out_dir.join(&rlib), doctest.join(&rlib))?;
			objects
		}
	};
	aside.put_back()?;
	// Dependents are handed the unit as it last built, which must be what they find.
	ensure!(
		files_digest(edit.out_dir, &stamp.files)? == stamp.digest,
		"the outputs of {} did not go back as they were",
		describe(session, unit)
	);
	// The consumers still see the old artifact. Record the inputs of the isolated compile.
	let mut observed = stamp.inputs;
	for (name, (_, digest)) in changed.into_iter().zip(classified) {
		action.changes.push(format!("changed {name}"));
		observed.0.insert(name, digest);
	}
	action.inputs = Some(observed);
	action.spliced = true;
	splicer.pending.lock().expect("unpoisoned").push(Pending {
		unit: index,
		objects,
		_scratch: scratch,
	});
	Ok(Some(Built {
		files: stamp.files,
		digest: stamp.digest,
		script: None,
		native_dirs: edit.native_dirs,
		warned: warned(&finished.stderr)?,
		origin: Origin::Spliced(finished.cpu_time),
	}))
}

/// The name of a library unit's archive.
fn rlib(unit: &crate::unit::Unit, meta: &str) -> String {
	format!("lib{}-{meta}.rlib", crate_name(unit))
}

/// The archive doctests link for a dependency: a spliced library's edit, kept aside when it
/// compiled, where its outputs are still those of its last full compile.
pub fn doctest_extern(layouts: &Layouts, dep: &DepView, file: &Path) -> PathBuf {
	match (dep.built.origin, file.file_name()) {
		(Origin::Spliced(_), Some(name)) => state(layouts.get(dep.unit.kind)).join("doctest").join(name),
		_ => file.to_owned(),
	}
}

/// The objects of a library's new archive that none of its last archive's are, written out.
fn changed_members(aside: &Aside, rlib: &str, scratch: &Path) -> Result<Vec<PathBuf>> {
	ensure!(
		aside.names.iter().any(|it| it == rlib),
		"the library's last compile wrote no archive"
	);
	let mut known = HashSet::new();
	for (_, data) in members(&fs::read(aside.dir.join(rlib))?)? {
		known.insert(cache::digest_of(&data));
	}
	let mut changed = Vec::new();
	for (name, data) in members(&fs::read(aside.out.join(rlib))?)? {
		if !known.contains(&cache::digest_of(&data)) {
			let path = scratch.join(format!("{}.{name}", changed.len()));
			fs::write(&path, data)?;
			changed.push(path);
		}
	}
	Ok(changed)
}

/// An archive's objects, by name.
fn members(archive: &[u8]) -> Result<Vec<(String, Vec<u8>)>> {
	let file = ArchiveFile::parse(archive)?;
	let mut objects = Vec::new();
	for member in file.members() {
		let member = member?;
		let name = String::from_utf8_lossy(member.name()).into_owned();
		if name == "lib.rmeta" || name.starts_with('/') || !name.ends_with(".o") {
			continue;
		}
		objects.push((name, member.data(archive)?.to_vec()));
	}
	Ok(objects)
}

/// Whether a file is an object of a test target's captured link.
fn captured(name: &OsString) -> bool {
	name.to_str()
		.is_some_and(|it| it.contains(".vlink.") && it.ends_with(".o"))
}

/// Why a test target's new captured link may not share a binary as its last one did, as when the
/// edit reads `std::env::current_exe`: the binary it was linked into is chosen by the last one.
fn reshared(aside: &Aside) -> Result<Option<&'static str>> {
	let last: Vec<PathBuf> = aside
		.names
		.iter()
		.filter(|it| captured(it))
		.map(|n| aside.dir.join(n))
		.collect();
	let new: Vec<PathBuf> = aside
		.owned()?
		.iter()
		.filter(|it| captured(it))
		.map(|n| aside.out.join(n))
		.collect();
	Ok(
		(link::sharing(&last)? != link::sharing(&new)?)
			.then_some("the edit changes whether it may share a test binary"),
	)
}

/// The objects a test target's new captured link keeps that none of its last one's are, other
/// than the allocator shim, which a shared binary links once from another target.
fn changed_captures(aside: &Aside, scratch: &Path) -> Result<Vec<PathBuf>> {
	let mut known = HashSet::new();
	for name in aside.names.iter().filter(|it| captured(it)) {
		known.insert(cache::file_digest(&aside.dir.join(name))?);
	}
	let mut changed = Vec::new();
	for name in aside.owned()?.iter().filter(|it| captured(it)) {
		let path = aside.out.join(name);
		if !known.contains(&cache::file_digest(&path)?) && !link::is_shim(&path)? {
			let kept = scratch.join(format!("{}.o", changed.len()));
			fs::rename(&path, &kept)?;
			changed.push(kept);
		}
	}
	Ok(changed)
}

/// A pending patch an executable links, by its index, and the test id whose `main` its objects
/// define there.
type Linked = (usize, Option<String>);

/// An executable a patch may be spliced into.
struct Target<'a> {
	layout: &'a Layout,
	/// The `-C metadata` of each unit that links or launches it.
	owners: BTreeSet<String>,
	/// Each pending patch it links.
	linked: BTreeSet<Linked>,
}

/// Splice each kept patch into every executable linked from its unit, recording in `launches` the
/// digest of what each test binary had spliced into it.
pub fn apply(context: &Ctx, built: &[Arc<Built>], launches: &mut [Launch]) -> Result<()> {
	let pending = std::mem::take(&mut *context.splicer.pending.lock().expect("unpoisoned"));
	if pending.is_empty() {
		return Ok(());
	}
	let session = context.session;
	let units = &session.graph.units;
	// Each executable, the layout it is in, and each pending unit it links, with the test id whose
	// `main` the unit's objects define in a shared binary.
	let mut targets: BTreeMap<PathBuf, Target> = BTreeMap::new();
	let mut add = |exe: &Path, kind, unit: usize, id: Option<String>| {
		let target = targets.entry(exe.to_owned()).or_insert_with(|| Target {
			layout: context.layouts.get(kind),
			owners: BTreeSet::new(),
			linked: BTreeSet::new(),
		});
		target.owners.insert(context.metas[unit].clone());
		let closure = link::closure(units, unit);
		for (at, pending) in pending.iter().enumerate() {
			let own = (pending.unit == unit).then(|| id.clone());
			if closure.contains(&pending.unit) || own.is_some() {
				target.linked.insert((at, own.flatten()));
			}
		}
	};
	for (index, unit) in units.iter().enumerate() {
		if unit.mode == Mode::Build
			&& links(unit)
			&& let Some(exe) = session.toolchain.platform(unit.kind).find_exe(&built[index].files)
		{
			add(exe, unit.kind, index, None);
		}
	}
	for launch in launches.iter() {
		add(
			&launch.executable,
			units[launch.unit].kind,
			launch.unit,
			launch.test_id.clone(),
		);
	}
	for (exe, Target { layout, owners, linked }) in targets {
		if linked.is_empty() {
			continue;
		}
		let scratch = tempfile::tempdir_in(&layout.tmp)?;
		let mut objects = Vec::new();
		for (at, id) in linked {
			for object in &pending[at].objects {
				match &id {
					Some(id) if link::defines_main(object)? => {
						let renamed = scratch.path().join(format!("{}.o", objects.len()));
						link::rename_main(object, &renamed, &link::entry(id))?;
						objects.push(renamed);
					}
					_ => objects.push(object.clone()),
				}
			}
		}
		if objects.is_empty() {
			continue;
		}
		let patch = match &objects[..] {
			[only] => fs::read(only)?,
			_ => merge(context, &objects, scratch.path())?,
		};
		let digest = cache::digest_of(&patch).to_hex().to_string();
		let spliced = elf::splice(&exe, &patch).with_context(|| format!("splicing into {}", exe.display()))?;
		let metadata = fs::metadata(&exe)?;
		let record = Record {
			exe: exe.clone(),
			owners,
			len: metadata.len(),
			modified: modified(&metadata)?,
			undo: spliced.undo,
		};
		let records = state(layout).join("records");
		fs::create_dir_all(&records)?;
		let name = exe.file_name().context("an executable names no file")?;
		fs::write(
			records.join(format!("{}.json", name.to_string_lossy())),
			serde_json::to_vec(&record)?,
		)?;
		if session.verbose {
			eprintln!(
				"  Spliced {} into {}: {} functions redirected, {} bytes appended",
				objects.len(),
				name.to_string_lossy(),
				spliced.redirected,
				spliced.appended
			);
		}
		for launch in launches.iter_mut().filter(|l| l.executable == exe) {
			launch.applied_patch_digests.push(digest.clone());
		}
	}
	// Each pending unit's scratch directory lives until here.
	drop(pending);
	Ok(())
}

/// Merge objects into one relocatable object with the toolchain's own lld.
fn merge(context: &Ctx, objects: &[PathBuf], scratch: &Path) -> Result<Vec<u8>> {
	let toolchain = &context.session.toolchain;
	let lld = toolchain
		.sysroot
		.join("lib/rustlib")
		.join(&toolchain.host.triple)
		.join("bin")
		.join(toolchain.host.exe("rust-lld"));
	let out = scratch.join("patch.o");
	let mut command = std::process::Command::new(&lld);
	command.args(["-flavor", "gnu", "-r", "-o"]).arg(&out).args(objects);
	let output = command
		.output()
		.with_context(|| format!("running {} to merge the patch's objects", lld.display()))?;
	if !output.status.success() {
		bail!(
			"merging the patch's objects failed: {}",
			String::from_utf8_lossy(&output.stderr)
		);
	}
	Ok(fs::read(out)?)
}
