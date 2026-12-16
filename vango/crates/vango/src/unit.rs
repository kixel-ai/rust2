//! The explicit DAG of compile and build-script actions, built as Cargo builds its unit graph.

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::package::{CrateType, PackageId, Target, TargetKind};
use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::{
	feature::{For, Kind, Resolved, is_proc_macro},
	profile::{Debug, DebugInfo, Lto, Panic, Profile, Profiles, Strip, StripLevel},
	workspace::Workspace,
};

/// What a unit does with its target.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
	Build,
	Check,
	Test,
	Doctest,
	RunCustomBuild,
}

/// The command a graph serves.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
	Build,
	Check,
	Test,
}

/// The platform a unit compiles for, as Cargo's `CompileKind`. Without `--target` every unit is
/// `Host`; with it, build scripts, proc macros, and their dependencies stay `Host` apart from the rest.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CompileKind {
	Host,
	Target,
}

/// One action in the graph.
#[derive(Clone, Debug)]
pub struct Unit {
	pub package: PackageId,
	pub target: Target,
	pub mode: Mode,
	pub features: Vec<String>,
	pub profile: Profile,
	pub kind: CompileKind,
	pub deps: Vec<Dep>,
}

/// An edge to a unit this one needs first.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Dep {
	pub unit: usize,
	/// The crate name a lib dependency is passed as, or `None` for a non-crate edge.
	pub extern_name: Option<String>,
}

/// The finished graph. Dependencies always precede their dependents.
#[derive(Debug)]
pub struct Graph {
	pub units: Vec<Unit>,
	pub roots: Vec<usize>,
	pub codegen: Vec<Codegen>,
}

impl Unit {
	pub fn is_custom_build(&self) -> bool {
		self.target.kind.contains(&TargetKind::CustomBuild)
	}

	pub fn is_lib(&self) -> bool {
		is_lib(&self.target)
	}
}

pub use crate::package::is_lib;

/// Whether other crates can link a lib target.
fn linkable(target: &Target) -> bool {
	target.crate_types.iter().any(|t| {
		matches!(
			t,
			CrateType::Lib | CrateType::RLib | CrateType::DyLib | CrateType::ProcMacro
		)
	})
}

type Key = (PackageId, String, Vec<TargetKind>, Mode, Vec<String>, Profile, bool);
/// Candidate for sharing before comparing the resolved dependencies.
type Candidate = (
	PackageId,
	String,
	Vec<TargetKind>,
	Mode,
	Vec<String>,
	Profile,
	CompileKind,
);

struct Builder<'a> {
	mir: bool,
	workspace: &'a Workspace,
	resolved: &'a Resolved,
	profiles: &'a Profiles,
	profile: &'a str,
	/// Whether test harnesses keep the profile's `panic` strategy, which rustc allows only with
	/// `-Z panic-abort-tests`. Otherwise tests and everything they link unwind, as Cargo builds them.
	abort_tests: bool,
	units: Vec<Unit>,
	interned: HashMap<Key, usize>,
	/// The packages whose lib's unit tests compile as an overlay over the lib.
	overlay: &'a HashSet<PackageId>,
}

/// What graph [`build`] makes.
pub struct Options<'a> {
	pub mir: bool,
	pub command: Command,
	/// The `--release` or `--profile` name, else `dev`, or `test` for `Command::Test`.
	pub profile: Option<&'a str>,
	/// `--target`: keep host units apart from target units.
	pub cross: bool,
	/// Tests keep a `panic = "abort"` profile, so `build`, `check`, and `test` share one abort graph,
	/// as Cargo's `-Z panic-abort-tests`.
	pub abort_tests: bool,
	/// The packages whose lib's unit tests compile as an overlay over the lib.
	pub overlay: &'a HashSet<PackageId>,
}

/// Build the graph for `options` over `roots`.
pub fn build(
	workspace: &Workspace,
	resolved: &Resolved,
	profiles: &Profiles,
	options: &Options,
	roots: &[PackageId],
) -> Result<Graph> {
	let &Options {
		mir,
		command,
		profile,
		cross,
		abort_tests,
		overlay,
	} = options;
	let profile = match (command, profile) {
		(_, Some(name)) => name,
		(Command::Test, None) => "test",
		(_, None) => "dev",
	};
	let mut builder = Builder {
		mir,
		workspace,
		resolved,
		profiles,
		profile,
		abort_tests,
		units: Vec::new(),
		interned: HashMap::new(),
		overlay,
	};
	let mut root_units = Vec::new();
	for id in roots {
		let package = workspace.package(id);
		let root_for = if is_proc_macro(package) { For::Host } else { For::Target };
		for target in &package.targets {
			let lib = is_lib(target);
			let for_ = if lib { root_for } else { For::Target };
			let features = resolved.features(id, for_).context("root was not resolved")?;
			if !target.required_features.iter().all(|f| features.contains(f)) {
				continue;
			}
			if mir && (!lib || !target.test) {
				continue;
			}
			if mir && (!target.harness || is_proc_macro(package)) {
				bail!("MIR tests require a library with the standard test harness");
			}
			let bin = target.kind.contains(&TargetKind::Bin);
			let mode = match command {
				Command::Build if lib || bin => Mode::Build,
				Command::Check if lib || bin => Mode::Check,
				Command::Test if (lib || bin || target.kind.contains(&TargetKind::Test)) && target.test => Mode::Test,
				Command::Test if target.kind.contains(&TargetKind::Bench) && target.test => Mode::Test,
				Command::Test if target.is_example() && target.test => Mode::Test,
				Command::Test if target.is_example() => Mode::Build,
				_ => continue,
			};
			root_units.push(builder.root(id, target, mode, for_)?);
		}
		if !mir
			&& command == Command::Test
			&& let Some(lib) = package.targets.iter().find(|t| is_lib(t))
			&& lib.doctest
			&& lib
				.crate_types
				.iter()
				.any(|t| matches!(t, CrateType::Lib | CrateType::RLib | CrateType::ProcMacro))
		{
			root_units.push(builder.root(id, lib, Mode::Doctest, root_for)?);
		}
	}
	root_units.sort();
	root_units.dedup();
	share(builder.units, &root_units, cross)
}

impl Builder<'_> {
	/// A unit the command asked for. Even a proc macro's own root takes the target profile, not the host
	/// defaults, though its features resolve for the host.
	fn root(&mut self, id: &PackageId, target: &Target, mode: Mode, for_: For) -> Result<usize> {
		let panic_ok = self.abort_tests || !matches!(mode, Mode::Test | Mode::Doctest);
		self.make(id, target, mode, for_, false, panic_ok)
	}

	fn unit(&mut self, id: &PackageId, target: &Target, mode: Mode, for_: For, panic_ok: bool) -> Result<usize> {
		self.make(id, target, mode, for_, for_ == For::Host, panic_ok)
	}

	fn make(
		&mut self,
		id: &PackageId,
		target: &Target,
		mode: Mode,
		for_: For,
		host_profile: bool,
		panic_ok: bool,
	) -> Result<usize> {
		let host = for_ == For::Host;
		let package = self.workspace.package(id);
		let features: Vec<String> = self
			.resolved
			.features(id, for_)
			.with_context(|| format!("{} was not resolved for {for_:?}", package.name))?
			.iter()
			.cloned()
			.collect();
		let mut profile = self.profiles.get(
			self.profile,
			package,
			self.workspace.is_member(id),
			self.workspace.is_local(id),
			host_profile,
		)?;
		if host || !panic_ok {
			profile.panic = Panic::Unwind;
		}
		self.intern(id, target, mode, features, profile, host, for_, panic_ok)
	}

	#[expect(clippy::too_many_arguments, reason = "the parts of a unit's identity")]
	fn intern(
		&mut self,
		id: &PackageId,
		target: &Target,
		mode: Mode,
		features: Vec<String>,
		profile: Profile,
		host: bool,
		edges_for: For,
		panic_ok: bool,
	) -> Result<usize> {
		let key: Key = (
			id.clone(),
			target.name.clone(),
			target.kind.clone(),
			mode,
			features.clone(),
			profile.clone(),
			host,
		);
		if let Some(index) = self.interned.get(&key) {
			return Ok(*index);
		}
		let deps = self.deps(id, target, mode, host, edges_for, &profile, panic_ok)?;
		let index = self.units.len();
		self.units.push(Unit {
			package: id.clone(),
			target: target.clone(),
			mode,
			features,
			profile,
			kind: if host { CompileKind::Host } else { CompileKind::Target },
			deps,
		});
		self.interned.insert(key, index);
		Ok(index)
	}

	#[expect(clippy::too_many_arguments, reason = "the parts of a unit's identity")]
	fn deps(
		&mut self,
		id: &PackageId,
		target: &Target,
		mode: Mode,
		host: bool,
		edges_for: For,
		profile: &Profile,
		panic_ok: bool,
	) -> Result<Vec<Dep>> {
		let package = self.workspace.package(id);
		let for_ = if host { For::Host } else { For::Target };
		let mut deps = Vec::new();

		if mode == Mode::RunCustomBuild {
			let compile = self.script_compile(id, target, for_)?;
			deps.push(Dep {
				unit: compile,
				extern_name: None,
			});
			// Build scripts of dependencies with `links` pass `DEP_<links>_*` metadata to this one.
			let edges: Vec<_> = self
				.resolved
				.edges(id, for_)
				.filter(|e| e.kind == Kind::Normal)
				.cloned()
				.collect();
			for edge in edges {
				let dep = self.workspace.package(&edge.package);
				if dep.links.is_none() {
					continue;
				}
				if let Some(dep_script) = dep.targets.iter().find(|t| t.kind.contains(&TargetKind::CustomBuild))
					&& let Some(lib) = dep.targets.iter().find(|t| is_lib(t))
				{
					let lib_unit = self.unit(&edge.package, lib, Mode::Build, edge.for_, panic_ok)?;
					let parent = self.units[lib_unit].profile.clone();
					let run = self.run_custom_build(&edge.package, dep_script, edge.for_, &parent, panic_ok)?;
					deps.push(Dep {
						unit: run,
						extern_name: None,
					});
				}
			}
			deps.sort();
			deps.dedup();
			return Ok(deps);
		}

		if target.kind.contains(&TargetKind::CustomBuild) {
			// Compiling a build script links its `[build-dependencies]`, resolved for the unit it builds for.
			let edges: Vec<_> = self
				.resolved
				.edges(id, edges_for)
				.filter(|e| e.kind == Kind::Build)
				.cloned()
				.collect();
			for edge in edges {
				deps.push(self.lib_dep(&edge.package, &edge.extern_name, Mode::Build, edge.for_, false)?);
			}
			deps.sort();
			deps.dedup();
			return Ok(deps);
		}

		if let Some(script) = package
			.targets
			.iter()
			.find(|t| t.kind.contains(&TargetKind::CustomBuild))
		{
			deps.push(Dep {
				unit: self.run_custom_build(id, script, for_, profile, panic_ok)?,
				extern_name: None,
			});
		}
		let dev = matches!(mode, Mode::Test | Mode::Doctest) || target.kind.contains(&TargetKind::Example);
		let check = mode == Mode::Check || (self.mir && mode == Mode::Test);
		let edges: Vec<_> = self
			.resolved
			.edges(id, for_)
			.filter(|e| e.kind == Kind::Normal || (dev && e.kind == Kind::Dev))
			.cloned()
			.collect();
		let dep_panic_ok = panic_ok && (self.abort_tests || !matches!(mode, Mode::Test | Mode::Doctest));
		for edge in edges {
			let dep_package = self.workspace.package(&edge.package);
			let dep_mode = if check && !is_proc_macro(dep_package) {
				Mode::Check
			} else {
				Mode::Build
			};
			deps.push(self.lib_dep(&edge.package, &edge.extern_name, dep_mode, edge.for_, dep_panic_ok)?);
		}

		// Everything but the lib itself links the package's own lib.
		let own_lib = package.targets.iter().find(|t| is_lib(t));
		if let Some(lib) = own_lib
			&& (!is_lib(target) || mode == Mode::Doctest)
			&& linkable(lib)
		{
			let lib_mode = if check { Mode::Check } else { Mode::Build };
			let lib_for = if is_proc_macro(package) { For::Host } else { for_ };
			let unit = self.unit(id, lib, lib_mode, lib_for, dep_panic_ok)?;
			deps.push(Dep {
				unit,
				extern_name: Some(lib.name.replace('-', "_")),
			});
		} else if mode == Mode::Test && is_lib(target) && self.overlay.contains(id) {
			// The lib's unit tests compile as an overlay over the lib itself.
			let unit = self.unit(id, target, Mode::Build, for_, dep_panic_ok)?;
			deps.push(Dep {
				unit,
				extern_name: Some(crate::dedup::LIB.to_owned()),
			});
		}
		// Integration tests and benches find the package's binaries through `CARGO_BIN_EXE_<name>`.
		if mode == Mode::Test
			&& target
				.kind
				.iter()
				.any(|k| matches!(k, TargetKind::Test | TargetKind::Bench))
		{
			let features = self.resolved.features(id, For::Target).expect("resolved").clone();
			let bins: Vec<_> = package
				.targets
				.iter()
				.filter(|t| t.kind.contains(&TargetKind::Bin))
				.filter(|t| t.required_features.iter().all(|f| features.contains(f)))
				.cloned()
				.collect();
			for bin in bins {
				deps.push(Dep {
					unit: self.unit(id, &bin, Mode::Build, For::Target, true)?,
					extern_name: None,
				});
			}
		}
		deps.sort();
		deps.dedup();
		Ok(deps)
	}

	fn lib_dep(&mut self, id: &PackageId, extern_name: &str, mode: Mode, for_: For, panic_ok: bool) -> Result<Dep> {
		let package = self.workspace.package(id);
		let lib = package
			.targets
			.iter()
			.find(|t| is_lib(t))
			.with_context(|| format!("dependency {} has no lib target", package.name))?;
		if !linkable(lib) {
			bail!("dependency {} has no lib that other crates can link", package.name);
		}
		let unit = self.unit(id, lib, mode, for_, panic_ok)?;
		Ok(Dep {
			unit,
			extern_name: Some(extern_name.to_owned()),
		})
	}

	fn script_compile(&mut self, id: &PackageId, script: &Target, parent: For) -> Result<usize> {
		let features: Vec<String> = self
			.resolved
			.features(id, parent)
			.expect("resolved")
			.iter()
			.cloned()
			.collect();
		let package = self.workspace.package(id);
		let mut profile = self.profiles.get(
			self.profile,
			package,
			self.workspace.is_member(id),
			self.workspace.is_local(id),
			true,
		)?;
		profile.panic = Panic::Unwind;
		self.intern(id, script, Mode::Build, features, profile, true, parent, false)
	}

	fn run_custom_build(
		&mut self,
		id: &PackageId,
		script: &Target,
		for_: For,
		parent: &Profile,
		panic_ok: bool,
	) -> Result<usize> {
		let features: Vec<String> = self
			.resolved
			.features(id, for_)
			.expect("resolved")
			.iter()
			.cloned()
			.collect();
		// Cargo describes the script's run with only what it tells the script about the profile.
		let profile = Profile {
			name: parent.name.clone(),
			release: parent.release,
			opt_level: parent.opt_level.clone(),
			lto: crate::profile::Lto::Bool(false),
			codegen_units: None,
			debuginfo: parent.debuginfo,
			split_debuginfo: None,
			debug_assertions: parent.debug_assertions,
			overflow_checks: false,
			rpath: false,
			incremental: false,
			panic: Panic::Unwind,
			strip: Strip::Deferred,
		};
		self.intern(
			id,
			script,
			Mode::RunCustomBuild,
			features,
			profile,
			for_ == For::Host,
			for_,
			panic_ok,
		)
	}
}

/// Settle every unit's deferred strip, and each host unit's deferred debuginfo. Without `cross`, also
/// merge host units into identical target units, as Cargo does when it builds for the host, and
/// compile every unit for the host. With `cross`, host units keep their deferred debuginfo level, as
/// Cargo's `traverse_and_share` leaves it when the host was not requested.
fn share(units: Vec<Unit>, roots: &[usize], cross: bool) -> Result<Graph> {
	let target_units: BTreeSet<_> = units
		.iter()
		.filter(|u| u.kind == CompileKind::Target)
		.map(|u| {
			(
				u.package.clone(),
				u.target.name.clone(),
				u.target.kind.clone(),
				u.mode,
				u.features.clone(),
				u.profile.clone(),
				CompileKind::Host,
			)
		})
		.collect();
	let mut out = Vec::new();
	let mut interned: HashMap<(Candidate, Vec<Dep>), usize> = HashMap::new();
	let mut memo: HashMap<usize, usize> = HashMap::new();

	fn visit(
		index: usize,
		units: &[Unit],
		cross: bool,
		target_units: &BTreeSet<Candidate>,
		out: &mut Vec<Unit>,
		interned: &mut HashMap<(Candidate, Vec<Dep>), usize>,
		memo: &mut HashMap<usize, usize>,
	) -> usize {
		if let Some(done) = memo.get(&index) {
			return *done;
		}
		let unit = &units[index];
		let mut deps: Vec<Dep> = unit
			.deps
			.iter()
			.map(|dep| Dep {
				unit: visit(dep.unit, units, cross, target_units, out, interned, memo),
				extern_name: dep.extern_name.clone(),
			})
			.collect();
		deps.sort();
		deps.dedup();
		let mut profile = unit.profile.clone();
		if profile.strip == Strip::Deferred
			&& profile.debuginfo.level() == Debug::None
			&& deps
				.iter()
				.all(|d| out[d.unit].profile.debuginfo.level() == Debug::None)
		{
			profile.strip = Strip::Resolved(StripLevel::Debuginfo);
		}
		if let DebugInfo::Deferred(level) = profile.debuginfo
			&& cross
		{
			profile.debuginfo = DebugInfo::Resolved(level);
		} else if let DebugInfo::Deferred(level) = profile.debuginfo {
			let mut canonical = profile.clone();
			canonical.debuginfo = DebugInfo::Resolved(level);
			let probe = (
				unit.package.clone(),
				unit.target.name.clone(),
				unit.target.kind.clone(),
				unit.mode,
				unit.features.clone(),
				canonical,
				CompileKind::Host,
			);
			profile.debuginfo = if target_units.contains(&probe) {
				DebugInfo::Resolved(level)
			} else {
				DebugInfo::Resolved(Debug::None)
			};
		}
		let kind = if cross { unit.kind } else { CompileKind::Host };
		let key = (
			unit.package.clone(),
			unit.target.name.clone(),
			unit.target.kind.clone(),
			unit.mode,
			unit.features.clone(),
			profile.clone(),
			kind,
		);
		let shared = *interned.entry((key, deps.clone())).or_insert_with(|| {
			out.push(Unit {
				profile,
				kind,
				deps,
				..unit.clone()
			});
			out.len() - 1
		});
		memo.insert(index, shared);
		shared
	}

	let mut new_roots: Vec<usize> = roots
		.iter()
		.map(|root| visit(*root, &units, cross, &target_units, &mut out, &mut interned, &mut memo))
		.collect();
	new_roots.sort();
	new_roots.dedup();
	Ok(Graph {
		codegen: codegen(&out, &new_roots),
		units: out,
		roots: new_roots,
	})
}

/// The output a unit needs to supply to all of its consumers, after host/target sharing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codegen {
	Object,
	Bitcode,
	Both,
	Off,
	Thin,
	Fat,
}

impl Codegen {
	fn merge(self, other: Self) -> Self {
		if self == other {
			self
		} else if matches!(self, Self::Off) || matches!(other, Self::Off) {
			Self::Off
		} else {
			Self::Both
		}
	}
}

/// Walk from final links to their inputs. A library used by both an LTO binary and a host tool
/// must carry object code as well as bitcode. A proc macro or build script starts a new link.
fn codegen(units: &[Unit], roots: &[usize]) -> Vec<Codegen> {
	use Codegen::*;
	let mut needs = vec![None; units.len()];
	for &root in roots {
		needs[root] = Some(match units[root].profile.lto {
			Lto::Off => Off,
			Lto::Bool(false) => Object,
			_ => Bitcode,
		});
	}
	for (index, unit) in units.iter().enumerate().rev() {
		let requested = needs[index].expect("a root or a dependency");
		let types = &unit.target.crate_types;
		let can_lto = |t: &CrateType| matches!(t, CrateType::Bin | CrateType::CDyLib | CrateType::StaticLib);
		let output = if unit.is_custom_build() || unit.target.is_proc_macro() || unit.mode == Mode::Doctest {
			// rustdoc links doctests without the profile's LTO flags.
			Object
		} else if unit.mode == Mode::Test || types.iter().all(can_lto) {
			match unit.profile.lto {
				Lto::Off => Off,
				Lto::Bool(false) => Object,
				Lto::Thin => Thin,
				Lto::Bool(true) | Lto::Fat => Fat,
			}
		} else if requested == Bitcode && types.iter().any(|t| can_lto(t) || *t == CrateType::DyLib) {
			if types.iter().all(|t| *t == CrateType::DyLib) {
				Object
			} else {
				Both
			}
		} else {
			requested
		};
		needs[index] = Some(output);
		let input = if matches!(output, Thin | Fat) { Bitcode } else { output };
		for dep in &unit.deps {
			let need = &mut needs[dep.unit];
			*need = Some(need.map_or(input, |prior| prior.merge(input)));
		}
	}
	needs.into_iter().map(Option::unwrap).collect()
}
