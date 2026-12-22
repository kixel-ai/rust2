//! The `rustc`, `rustdoc`, and build-script command lines and environments Cargo would use for a unit.

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use crate::package::{CrateType, Package, TargetKind};
use anyhow::{Context, Result, bail};
use cargo_platform::Cfg;

use crate::{
	Session,
	exec::Built,
	feature::is_proc_macro,
	layout::{Layouts, OutDir, crate_name},
	profile::{Debug, Panic, Strip, StripLevel},
	script::LinkArgs,
	toolchain::LintDriver,
	unit::{Codegen, CompileKind, Mode, Unit},
};

/// A process to run: everything that decides its result except the files it reads.
#[derive(Clone, Debug)]
pub struct Invocation {
	pub program: PathBuf,
	pub args: Vec<String>,
	/// Variables set over the inherited environment.
	pub env: BTreeMap<String, String>,
	/// Inherited variables removed before `env` applies.
	pub removed: &'static [&'static str],
	pub cwd: PathBuf,
}

impl Invocation {
	/// Locate the incremental directory vango supplied, even after adding other flags.
	pub fn incremental(&self) -> Option<usize> {
		self.args
			.windows(2)
			.rposition(|pair| pair[0] == "-C" && pair[1].starts_with("incremental="))
	}
}

/// A dependency's available outputs, as a dependent sees it.
pub struct DepView<'a> {
	pub unit: &'a Unit,
	pub built: &'a Built,
	pub extern_name: Option<&'a str>,
}

/// Static archives need the same dependency closure as final links.
pub fn links(unit: &Unit) -> bool {
	external_link(unit) || unit.mode == Mode::Build && unit.target.crate_types.contains(&CrateType::StaticLib)
}

/// Whether rustc invokes a linker rather than its internal archiver.
pub fn external_link(unit: &Unit) -> bool {
	match unit.mode {
		Mode::Check | Mode::CheckTest | Mode::RunCustomBuild | Mode::Doctest => false,
		Mode::Test => true,
		Mode::Build => unit.target.crate_types.iter().any(|t| {
			matches!(
				t,
				CrateType::Bin | CrateType::DyLib | CrateType::CDyLib | CrateType::ProcMacro
			)
		}),
	}
}

/// Whether a build emits both an rlib and standalone metadata.
pub fn emits_rlib(unit: &Unit) -> bool {
	unit.is_lib()
		&& unit
			.target
			.crate_types
			.iter()
			.any(|t| matches!(t, CrateType::Lib | CrateType::RLib))
}

/// The `rustc` invocation for a compile unit.
pub fn compile(
	session: &Session,
	layouts: &Layouts,
	index: usize,
	meta: &str,
	deps: &[DepView],
	primary: bool,
	mounts: Option<&vango_cache::Mounts>,
) -> Result<Invocation> {
	let workspace = &session.workspace;
	let unit = &session.graph.units[index];
	let package = workspace.package(&unit.package);
	let local = workspace.is_local(&unit.package);
	let profile = &unit.profile;
	let layout = layouts.get(unit.kind);
	let platform = session.toolchain.platform(unit.kind);
	let mut args = vec!["--crate-name".to_owned(), crate_name(unit)];
	args.push(format!("--edition={}", unit.target.edition.as_str()));
	args.push(source_path(session, unit)?);
	args.extend(
		[
			"--error-format=json",
			"--json=diagnostic-rendered-ansi,artifacts,future-incompat",
		]
		.map(String::from),
	);

	let test = matches!(unit.mode, Mode::Test | Mode::CheckTest);
	if test {
		if !unit.target.harness {
			args.extend(["--cfg".into(), "test".into()]);
		} else {
			args.push("--test".into());
			if let Some(adapter) = layout.adapters.get(&profile.panic) {
				let adapter = mounts.map_or_else(|| adapter.clone(), |m| m.guest(adapter));
				args.extend(["--extern".into(), format!("test={}", utf8(&adapter)?)]);
			}
		}
	} else {
		for crate_type in &unit.target.crate_types {
			args.extend(["--crate-type".into(), crate_type.to_string()]);
		}
	}
	args.push(
		match unit.mode {
			Mode::Check | Mode::CheckTest => "--emit=dep-info,metadata",
			Mode::Test if session.mir.is_some() => "--emit=metadata",
			Mode::Build if emits_rlib(unit) => "--emit=dep-info,metadata,link",
			_ => "--emit=dep-info,link",
		}
		.into(),
	);

	if profile.opt_level != "0" {
		args.extend(["-C".into(), format!("opt-level={}", profile.opt_level)]);
	}
	// Host units, a proc macro's own lib included, already resolve to unwind.
	if profile.panic == Panic::Abort {
		args.extend(["-C".into(), "panic=abort".into()]);
		if test {
			args.extend(["-Z".into(), "panic-abort-tests".into()]);
		}
	}
	match session.graph.codegen[index] {
		Codegen::Object => args.extend(["-C".into(), "embed-bitcode=no".into()]),
		Codegen::Off => args.extend(["-C", "lto=off", "-C", "embed-bitcode=no"].map(String::from)),
		Codegen::Bitcode => args.extend(["-C".into(), "linker-plugin-lto".into()]),
		Codegen::Both => {}
		Codegen::Thin => args.extend(["-C".into(), "lto=thin".into()]),
		Codegen::Fat => args.extend(["-C".into(), "lto".into()]),
	}
	if let Some(units) = profile.codegen_units {
		args.extend(["-C".into(), format!("codegen-units={units}")]);
	}
	let debug = match profile.debuginfo.level() {
		Debug::None => None,
		Debug::LineDirectivesOnly => Some("line-directives-only"),
		Debug::LineTablesOnly => Some("line-tables-only"),
		Debug::Limited => Some("1"),
		Debug::Full => Some("2"),
	};
	if let Some(debug) = debug {
		args.extend(["-C".into(), format!("debuginfo={debug}")]);
		let split = profile
			.split_debuginfo
			.as_deref()
			.or_else(|| platform.triple.contains("-apple-").then_some("unpacked"));
		if let Some(split) = split {
			args.extend(["-C".into(), format!("split-debuginfo={split}")]);
		}
	}
	let default_assertions = profile.opt_level == "0";
	if profile.debug_assertions != default_assertions {
		args.extend([
			"-C".into(),
			format!("debug-assertions={}", on(profile.debug_assertions)),
		]);
	}
	if profile.overflow_checks != profile.debug_assertions {
		args.extend(["-C".into(), format!("overflow-checks={}", on(profile.overflow_checks))]);
	}
	match profile.strip {
		Strip::Resolved(StripLevel::Debuginfo) => args.extend(["-C".into(), "strip=debuginfo".into()]),
		Strip::Resolved(StripLevel::Symbols) => args.extend(["-C".into(), "strip=symbols".into()]),
		_ => {}
	}
	if profile.rpath {
		args.extend(["-C".into(), "rpath".into()]);
	}
	for feature in &unit.features {
		args.extend(["--cfg".into(), format!("feature=\"{feature}\"")]);
	}
	args.extend(check_cfg(package, workspace.check_cfg(&unit.package)));

	args.extend(["-C".into(), format!("metadata={meta}")]);
	let out_dir = layout.out_dir(unit, &package.name, meta, local);
	if let OutDir::Hashed { suffix, .. } = &out_dir {
		args.extend(["-C".into(), format!("extra-filename={suffix}")]);
	}
	if external_link(unit) && platform.triple.contains("-apple-") && crate::link::linker(session, unit.kind)?.is_cc() {
		// rustc loads proc macros by path, but ld64 also records the output path as their ID.
		if !test && unit.target.is_proc_macro() && !profile.rpath {
			args.extend([
				"-C".into(),
				format!(
					"link-arg=-Wl,-install_name,@rpath/lib{}{}.dylib",
					crate_name(unit),
					out_dir.suffix()
				),
			]);
		}
	}
	let mapped = |path: &Path| mounts.map_or_else(|| path.to_owned(), |m| m.guest(path));
	args.extend(["--out-dir".into(), utf8(&mapped(out_dir.dir()))?.into()]);
	let (trampoline, link_env) =
		crate::link::route(session, layout, unit.kind, &crate::link::plan(session, index)?)?.unzip();
	if trampoline.is_none()
		&& let Some(linker) = &platform.linker
	{
		args.extend(["-C".into(), format!("linker={}", utf8(linker)?)]);
	}
	args.extend(target_args(layouts, unit.kind, platform, deps, mounts)?);

	for dep in deps {
		let Some(name) = dep.extern_name else {
			continue;
		};
		let file = extern_file(dep)?;
		args.extend(["--extern".into(), format!("{name}={}", utf8(&mapped(file))?)]);
	}
	if unit.target.crate_types.contains(&CrateType::ProcMacro) {
		args.extend(["--extern".into(), "proc_macro".into()]);
	}
	if !local {
		args.extend(["--cap-lints".into(), "allow".into()]);
	} else {
		for lint in workspace.lints(&unit.package) {
			args.push(format!("--{}={}", lint.level, lint.name));
		}
	}

	let mut env = package_env(session, package, unit)?;
	env.extend(link_env.into_iter().flatten());
	env.insert("CARGO_CRATE_NAME".into(), crate_name(unit));
	if primary {
		env.insert("CARGO_PRIMARY_PACKAGE".into(), "1".into());
	}
	if unit.target.kind.contains(&TargetKind::Bin) {
		env.insert("CARGO_BIN_NAME".into(), unit.target.name.clone());
	}
	if test
		&& unit
			.target
			.kind
			.iter()
			.any(|k| matches!(k, TargetKind::Test | TargetKind::Bench))
	{
		env.insert("CARGO_TARGET_TMPDIR".into(), utf8(&layout.tmp)?.into());
		// Checks declare every path, even when a feature gate prevents building the binary.
		if unit.mode == Mode::CheckTest {
			for bin in package.targets.iter().filter(|t| t.kind.contains(&TargetKind::Bin)) {
				env.insert(
					format!("CARGO_BIN_EXE_{}", bin.name),
					utf8(&layout.dest.join(platform.exe(&bin.name)))?.into(),
				);
			}
		}
	}
	bin_exes(session, deps, &mut env)?;

	// The package's own build script applies to every one of its targets.
	let own = deps
		.iter()
		.find(|d| d.unit.mode == Mode::RunCustomBuild && d.unit.package == unit.package);
	if let Some(script) = own.and_then(|d| d.built.script.as_ref()) {
		env.insert("OUT_DIR".into(), utf8(&script.out_dir)?.into());
		for cfg in &script.directives.cfgs {
			args.extend(["--cfg".into(), cfg.clone()]);
		}
		for cfg in &script.directives.check_cfgs {
			args.extend(["--check-cfg".into(), cfg.clone()]);
		}
		for (name, value) in &script.directives.env {
			env.insert(name.clone(), value.clone());
		}
		let has_lib = package.targets.iter().any(crate::unit::is_lib);
		if unit.is_lib() || !has_lib {
			for lib in &script.directives.link_libs {
				args.extend(["-l".into(), lib.clone()]);
			}
		}
		if links(unit) {
			for (kind, arg) in &script.directives.link_args {
				if link_arg_applies(kind, unit) {
					args.extend(["-C".into(), format!("link-arg={arg}")]);
				}
			}
		}
	}
	if test && let Some(mounts) = mounts {
		mount_env(&mut env, mounts)?;
	}
	add_native_dirs(&mut args, deps, mounts)?;
	// rustc hashes every remap for incremental reuse, even an unused host prefix.
	let flags = &platform.rustflags;
	if !flags.iter().any(|f| f.starts_with("--remap-path-")) {
		// With rust-src installed, even inlined core functions carry a sysroot path.
		args.extend([
			"--remap-path-prefix".into(),
			format!("{}=/rust", utf8(&session.toolchain.sysroot)?),
		]);
		if !local && let Some(home) = crate::cache::cargo_home() {
			args.extend(["--remap-path-prefix".into(), format!("{}=/cargo", utf8(home)?)]);
		}
		let root = mounts.map_or(workspace.root.as_path(), vango_cache::Mounts::cwd);
		args.extend(["--remap-path-prefix".into(), format!("{}=.", utf8(root)?)]);
	}
	args.extend_from_slice(flags);
	if let crate::Build::Instrumented(coverage) = &session.build
		&& coverage.units.contains(&index)
	{
		args.extend(
			[
				"-Cdebuginfo=line-tables-only",
				"-Cstrip=none",
				"-Cpasses=sancov-module",
				"-Cllvm-args=-sanitizer-coverage-level=1",
				"-Cllvm-args=-sanitizer-coverage-trace-pc-guard",
				"-Cllvm-args=-sanitizer-coverage-pc-table",
			]
			.map(String::from),
		);
		if test {
			args.push(format!("-Clink-arg={}", utf8(&mapped(&coverage.runtime))?));
		}
	}
	// After the rustflags, whose own `-C linker` the trampoline runs in their place.
	if let Some(linker) = trampoline {
		args.extend(["-C".into(), format!("linker={}", utf8(&mapped(&linker))?)]);
	}

	Ok(Invocation {
		program: session.toolchain.rustc.clone(),
		args,
		env,
		removed: &[],
		cwd: session.workspace.root.clone(),
	})
}

/// `--target` for a target unit, and where to find its dependencies: a target unit also finds the
/// host's, as Cargo passes both.
fn target_args(
	layouts: &Layouts,
	kind: CompileKind,
	platform: &crate::toolchain::Platform,
	deps: &[DepView],
	mounts: Option<&vango_cache::Mounts>,
) -> Result<Vec<String>> {
	let mapped = |path: &Path| mounts.map_or_else(|| path.to_owned(), |m| m.guest(path));
	let mut args = Vec::new();
	if kind == CompileKind::Target
		&& let Some(target) = &layouts.target
	{
		args.extend(["--target".into(), platform.triple.clone()]);
		args.extend(["-L".into(), format!("dependency={}", utf8(&mapped(&target.deps))?)]);
	}
	args.extend([
		"-L".into(),
		format!("dependency={}", utf8(&mapped(&layouts.host.deps))?),
	]);
	for dir in dylib_dirs(deps) {
		args.extend(["-L".into(), format!("dependency={}", utf8(&mapped(dir))?)]);
	}
	Ok(args)
}

/// The lint driver wrapping the unit's rustc: Cargo runs the workspace wrapper for members only.
pub fn lint_driver<'a>(session: &'a Session, unit: &Unit) -> Option<&'a LintDriver> {
	(session.toolchain.lint_driver.as_ref()).filter(|_| session.workspace.is_member(&unit.package))
}

/// `invocation` run through `driver` as Cargo does, passing it `rustc` first.
pub fn wrap(invocation: &Invocation, driver: &LintDriver) -> Result<Invocation> {
	let mut args = vec![utf8(&invocation.program)?.to_owned()];
	args.extend_from_slice(&invocation.args);
	Ok(Invocation {
		program: driver.path.clone(),
		args,
		..invocation.clone()
	})
}

/// `CARGO_BIN_EXE_<name>` for the package binaries an integration test depends on.
fn bin_exes(session: &Session, deps: &[DepView], env: &mut BTreeMap<String, String>) -> Result<()> {
	for dep in deps {
		if dep.extern_name.is_none()
			&& dep.unit.mode == Mode::Build
			&& dep.unit.target.kind.contains(&TargetKind::Bin)
			&& let Some(exe) = session.toolchain.platform(dep.unit.kind).find_exe(&dep.built.files)
		{
			env.insert(format!("CARGO_BIN_EXE_{}", dep.unit.target.name), utf8(exe)?.into());
		}
	}
	Ok(())
}

/// Tests and their children run in the same namespace in which these paths were embedded.
pub fn mount_env(env: &mut BTreeMap<String, String>, mounts: &vango_cache::Mounts) -> Result<()> {
	for (name, value) in env {
		if matches!(
			name.as_str(),
			"CARGO_MANIFEST_DIR" | "CARGO_MANIFEST_PATH" | "OUT_DIR" | "CARGO_TARGET_TMPDIR"
		) || name.starts_with("CARGO_BIN_EXE_")
		{
			*value = utf8(&mounts.guest(Path::new(value)))?.to_owned();
		}
	}
	Ok(())
}

/// The environment Cargo gives a test process: the package's variables, its binaries, and its build
/// script's `rustc-env` values. `CARGO_TARGET_TMPDIR` is a compile-time variable only.
pub fn runtime_env(
	session: &Session,
	package: &Package,
	unit: &Unit,
	deps: &[DepView],
) -> Result<BTreeMap<String, String>> {
	let mut env = package_env(session, package, unit)?;
	bin_exes(session, deps, &mut env)?;
	let own = deps
		.iter()
		.find(|d| d.unit.mode == Mode::RunCustomBuild && d.unit.package == unit.package);
	if let Some(script) = own.and_then(|d| d.built.script.as_ref()) {
		env.insert("OUT_DIR".into(), utf8(&script.out_dir)?.into());
		env.extend(script.directives.env.iter().cloned());
	}
	Ok(env)
}

/// `-L` directories from every build script reachable through this unit's dependencies, deduplicated in
/// first-seen order.
pub fn native_dirs(deps: &[DepView]) -> Vec<String> {
	let mut dirs = Vec::new();
	for dep in deps {
		let own = dep.built.script.iter().flat_map(|s| s.directives.link_search.iter());
		for dir in own.chain(dep.built.native_dirs.iter()) {
			if !dirs.contains(dir) {
				dirs.push(dir.clone());
			}
		}
	}
	dirs
}

fn add_native_dirs(args: &mut Vec<String>, deps: &[DepView], mounts: Option<&vango_cache::Mounts>) -> Result<()> {
	for mut dir in native_dirs(deps) {
		if let Some(mounts) = mounts {
			let path = dir
				.split_once('=')
				.filter(|(kind, _)| matches!(*kind, "native" | "crate" | "dependency" | "framework" | "all"))
				.map_or(dir.as_str(), |(_, path)| path);
			let guest = mounts.guest(Path::new(path));
			dir.replace_range(dir.len() - path.len().., utf8(&guest)?);
		}
		args.extend(["-L".into(), dir]);
	}
	Ok(())
}

fn link_arg_applies(kind: &LinkArgs, unit: &Unit) -> bool {
	let kinds = &unit.target.kind;
	match kind {
		LinkArgs::All => true,
		LinkArgs::Bins => kinds.contains(&TargetKind::Bin),
		LinkArgs::Bin(name) => kinds.contains(&TargetKind::Bin) && unit.target.name == *name,
		LinkArgs::Tests => kinds.contains(&TargetKind::Test),
		LinkArgs::Examples => kinds.contains(&TargetKind::Example),
		LinkArgs::Benches => kinds.contains(&TargetKind::Bench),
		LinkArgs::Cdylib => unit.target.crate_types.contains(&CrateType::CDyLib),
	}
}

/// The directories of the unhashed libraries `deps` link, transitively, which rustc searches like
/// `deps/` for the crates its `--extern` crates name.
pub fn dylib_dirs<'a>(deps: &[DepView<'a>]) -> Vec<&'a Path> {
	let mut dirs: Vec<&Path> = Vec::new();
	for dir in deps.iter().flat_map(|d| &d.built.dylib_dirs) {
		if !dirs.contains(&dir.as_path()) {
			dirs.push(dir);
		}
	}
	dirs
}

/// The file a dependent passes to `--extern`.
pub fn extern_file<'a>(dep: &DepView<'a>) -> Result<&'a Path> {
	let wanted: &[&str] = if dep.unit.mode == Mode::Check || dep.built.origin == crate::exec::Origin::Metadata {
		&["rmeta"]
	} else if dep.unit.target.crate_types.contains(&CrateType::ProcMacro) {
		&["so", "dylib", "dll"]
	} else {
		&["rlib", "so", "dylib", "dll"]
	};
	for extension in wanted {
		if let Some(file) = dep
			.built
			.files
			.iter()
			.find(|f| f.extension().is_some_and(|e| e == *extension))
		{
			return Ok(file);
		}
	}
	bail!("{} produced no crate file for dependents", dep.unit.target.name)
}

/// `--check-cfg` for the package's features and the cfgs Cargo always allows.
fn check_cfg(package: &Package, extra: &[String]) -> Vec<String> {
	let features: Vec<String> = package.features.keys().map(|f| format!("\"{f}\"")).collect();
	let mut args = vec![
		"--check-cfg".into(),
		"cfg(docsrs,test)".into(),
		"--check-cfg".into(),
		format!("cfg(feature, values({}))", features.join(", ")),
	];
	for cfg in extra {
		args.extend(["--check-cfg".into(), cfg.clone()]);
	}
	args
}

/// The `CARGO_PKG_*` variables and `[env]` configuration every action of a package sees.
pub fn package_env(session: &Session, package: &Package, unit: &Unit) -> Result<BTreeMap<String, String>> {
	let mut env = session.config.env.clone();
	let manifest = package.manifest_path.as_path();
	let dir = manifest.parent().context("manifest has no directory")?;
	let version = &package.version;
	let mut set = |name: &str, value: String| {
		env.insert(name.to_owned(), value);
	};
	set("CARGO", utf8(&cargo_path(session))?.into());
	set("CARGO_MANIFEST_DIR", utf8(dir)?.into());
	set("CARGO_MANIFEST_PATH", utf8(manifest)?.into());
	set("CARGO_PKG_NAME", package.name.to_string());
	set("CARGO_PKG_VERSION", version.to_string());
	set("CARGO_PKG_VERSION_MAJOR", version.major.to_string());
	set("CARGO_PKG_VERSION_MINOR", version.minor.to_string());
	set("CARGO_PKG_VERSION_PATCH", version.patch.to_string());
	set("CARGO_PKG_VERSION_PRE", version.pre.to_string());
	set("CARGO_PKG_AUTHORS", package.authors.join(":"));
	set("CARGO_PKG_DESCRIPTION", package.description.clone().unwrap_or_default());
	set("CARGO_PKG_HOMEPAGE", package.homepage.clone().unwrap_or_default());
	set("CARGO_PKG_REPOSITORY", package.repository.clone().unwrap_or_default());
	set("CARGO_PKG_LICENSE", package.license.clone().unwrap_or_default());
	set(
		"CARGO_PKG_LICENSE_FILE",
		package.license_file.as_ref().map(|p| p.to_string()).unwrap_or_default(),
	);
	set(
		"CARGO_PKG_RUST_VERSION",
		package.rust_version.as_ref().map(|v| v.to_string()).unwrap_or_default(),
	);
	set(
		"CARGO_PKG_README",
		package.readme.as_ref().map(|p| p.to_string()).unwrap_or_default(),
	);
	let _ = unit;
	Ok(env)
}

/// The absolute `cargo` its packages see. A bare name would find whatever wrapper `PATH` puts first.
fn cargo_path(session: &Session) -> PathBuf {
	if let Some(cargo) = std::env::var_os("CARGO") {
		return cargo.into();
	}
	let tools = &session.toolchain;
	let cargo = tools.sysroot.join("bin").join(tools.host.exe("cargo"));
	if cargo.is_file() { cargo } else { "cargo".into() }
}

/// The build-script run: its program, working directory, and Cargo's variables.
pub fn script_run(
	session: &Session,
	unit: &Unit,
	script: &Path,
	out_dir: &Path,
	deps: &[DepView],
) -> Result<Invocation> {
	let package = session.workspace.package(&unit.package);
	let toolchain = &session.toolchain;
	// The script runs on the host but describes the platform of the unit it builds for.
	let platform = toolchain.platform(unit.kind);
	let mut env = package_env(session, package, unit)?;
	let mut set = |name: &str, value: String| {
		env.insert(name.to_owned(), value);
	};
	set("OUT_DIR", utf8(out_dir)?.into());
	set("TARGET", platform.triple.clone());
	set("HOST", toolchain.host.triple.clone());
	set("NUM_JOBS", session.jobs.to_string());
	set("OPT_LEVEL", unit.profile.opt_level.clone());
	set("DEBUG", (unit.profile.debuginfo.level() != Debug::None).to_string());
	set("PROFILE", if unit.profile.release { "release" } else { "debug" }.into());
	set("RUSTC", utf8(&toolchain.rustc)?.into());
	set("RUSTDOC", utf8(&toolchain.rustdoc)?.into());
	// Cargo hands the workspace wrapper to members' build scripts only, and removes it from the others'.
	if let Some(driver) = lint_driver(session, unit) {
		set("RUSTC_WORKSPACE_WRAPPER", utf8(&driver.path)?.into());
	}
	set("CARGO_ENCODED_RUSTFLAGS", platform.rustflags.join("\x1f"));
	if let Some(linker) = &platform.linker {
		set("RUSTC_LINKER", utf8(linker)?.into());
	}
	if let Some(links) = &package.links {
		set("CARGO_MANIFEST_LINKS", links.clone());
	}
	for feature in &unit.features {
		set(&format!("CARGO_FEATURE_{}", env_name(feature)), "1".into());
	}
	set("CARGO_CFG_FEATURE", unit.features.join(","));
	let mut cfgs: BTreeMap<String, Vec<String>> = BTreeMap::new();
	for cfg in &platform.cfg {
		match cfg {
			Cfg::Name(name) if name.as_str() == "debug_assertions" => {}
			Cfg::Name(name) => {
				cfgs.entry(name.to_string()).or_default();
			}
			Cfg::KeyPair(key, value) => cfgs.entry(key.to_string()).or_default().push(value.clone()),
		}
	}
	if unit.profile.debug_assertions {
		cfgs.entry("debug_assertions".into()).or_default();
	}
	for (name, values) in cfgs {
		set(&format!("CARGO_CFG_{}", env_name(&name)), values.join(","));
	}
	for dep in deps {
		if dep.unit.mode != Mode::RunCustomBuild || dep.unit.package == unit.package {
			continue;
		}
		let dep_package = session.workspace.package(&dep.unit.package);
		let (Some(links), Some(script)) = (&dep_package.links, &dep.built.script) else {
			continue;
		};
		for (key, value) in &script.directives.metadata {
			set(&format!("DEP_{}_{}", env_name(links), env_name(key)), value.clone());
		}
	}
	let cwd = package
		.manifest_path
		.parent()
		.context("manifest has no directory")?
		.to_owned();
	Ok(Invocation {
		program: script.to_owned(),
		args: Vec::new(),
		env,
		removed: &["RUSTC_WORKSPACE_WRAPPER"],
		cwd,
	})
}

/// The `rustdoc --test` invocation that compiles and runs a library's doctests.
pub fn doctest(
	session: &Session,
	layouts: &Layouts,
	unit: &Unit,
	deps: &[DepView],
	test_args: &[String],
	mounts: Option<&vango_cache::Mounts>,
) -> Result<Invocation> {
	let package = session.workspace.package(&unit.package);
	let dir = package.manifest_path.parent().context("manifest has no directory")?;
	let platform = session.toolchain.platform(unit.kind);
	let mapped = |path: &Path| mounts.map_or_else(|| path.to_owned(), |m| m.guest(path));
	let mut args = vec![
		format!("--edition={}", unit.target.edition.as_str()),
		"--crate-name".into(),
		crate_name(unit),
		"--test".into(),
		source_path(session, unit)?,
		"--test-run-directory".into(),
		utf8(&mapped(dir))?.to_owned(),
	];
	args.extend(target_args(layouts, unit.kind, platform, deps, mounts)?);
	if is_proc_macro(package) {
		args.extend([
			"--crate-type".into(),
			"proc-macro".into(),
			"--extern".into(),
			"proc_macro".into(),
		]);
	}
	for dep in deps {
		if let Some(name) = dep.extern_name {
			let file = crate::splice::archive(layouts.get(dep.unit.kind), dep.built.origin, extern_file(dep)?);
			args.extend(["--extern".into(), format!("{name}={}", utf8(&mapped(&file))?)]);
		}
	}
	// Doctests link the same abort dependencies as the unit tests.
	if unit.profile.panic == Panic::Abort {
		args.extend(["-C", "panic=abort", "-Z", "panic-abort-tests"].map(String::from));
	}
	for feature in &unit.features {
		args.extend(["--cfg".into(), format!("feature=\"{feature}\"")]);
	}
	args.extend(check_cfg(package, session.workspace.check_cfg(&unit.package)));
	let mut env = package_env(session, package, unit)?;
	env.insert("CARGO_CRATE_NAME".into(), crate_name(unit));
	let own = deps
		.iter()
		.find(|d| d.unit.mode == Mode::RunCustomBuild && d.unit.package == unit.package);
	if let Some(script) = own.and_then(|d| d.built.script.as_ref()) {
		env.insert("OUT_DIR".into(), utf8(&script.out_dir)?.into());
		for cfg in &script.directives.cfgs {
			args.extend(["--cfg".into(), cfg.clone()]);
		}
		for cfg in &script.directives.check_cfgs {
			args.extend(["--check-cfg".into(), cfg.clone()]);
		}
		for (name, value) in &script.directives.env {
			env.insert(name.clone(), value.clone());
		}
	}
	add_native_dirs(&mut args, deps, mounts)?;
	for lint in session.workspace.lints(&unit.package) {
		args.push(format!("--{}={}", lint.level, lint.name));
	}
	if let Some(linker) = &platform.linker {
		args.extend(["-C".into(), format!("linker={}", utf8(linker)?)]);
	}
	if let Ok(flags) = std::env::var("RUSTDOCFLAGS") {
		args.extend(flags.split_whitespace().map(String::from));
	}
	if let Some(mounts) = mounts {
		mount_env(&mut env, mounts)?;
	}
	if let Some((tool, fixed)) = session.config.runner(&platform.triple, &platform.cfg)?.split_first() {
		args.extend(["--test-runtool".into(), tool.clone()]);
		args.extend(fixed.iter().map(|arg| format!("--test-runtool-arg={arg}")));
	}
	for arg in test_args {
		args.extend(["--test-args".into(), arg.clone()]);
	}
	Ok(Invocation {
		program: session.toolchain.rustdoc.clone(),
		args,
		env,
		removed: &[],
		cwd: session.workspace.root.clone(),
	})
}

/// The source path as Cargo passes it: relative to the workspace root when inside it.
fn source_path(session: &Session, unit: &Unit) -> Result<String> {
	let path = unit.target.src_path.as_path();
	let path = path.strip_prefix(&session.workspace.root).unwrap_or(path);
	Ok(utf8(path)?.to_owned())
}

pub fn env_name(name: &str) -> String {
	name.to_uppercase().replace('-', "_")
}

fn on(value: bool) -> &'static str {
	if value { "on" } else { "off" }
}

pub fn utf8(path: &Path) -> Result<&str> {
	path.to_str()
		.with_context(|| format!("{} is not UTF-8", path.display()))
}
