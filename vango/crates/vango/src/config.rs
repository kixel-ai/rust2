//! The Cargo configuration and environment that change how a workspace builds.

use std::{
	collections::BTreeMap,
	env,
	ffi::OsString,
	path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use toml::{Table, Value};
use vango_graph::config::{self, string_of, table_of};

use crate::source::Sources;

/// Top-level configuration tables that never change a build's output.
const INERT: &[&str] = &[
	"alias",
	"cargo-new",
	"credential-alias",
	"doc",
	"future-incompat-report",
	"cache",
	"resolver",
	"http",
	"install",
	"net",
	"registry",
	"term",
];

/// Settings merged from `.cargo/config.toml` files and `CARGO_*` variables.
#[derive(Debug, Default)]
pub struct Config {
	/// `[env]` overrides remaining after inheritance and relative path resolution.
	pub env: BTreeMap<String, String>,
	pub build_rustflags: Option<Vec<String>>,
	/// `[target.<triple>]` and `[target.'cfg(..)']` tables.
	pub targets: BTreeMap<String, TargetConfig>,
	pub incremental: Option<bool>,
	pub deny_warnings: bool,
	pub target_dir: Option<PathBuf>,
	pub jobs: Option<usize>,
	pub rustc: PathBuf,
	pub rustdoc: PathBuf,
	/// `build.target`, the platforms to cross-compile for, of which vango takes at most one.
	pub target: Vec<String>,
	/// `RUSTC_WORKSPACE_WRAPPER`, which may only name `clippy-driver`.
	pub lint_driver: Option<PathBuf>,
	/// `[profile]` tables, overriding the manifest's key by key.
	pub profiles: Table,
	/// Cargo's `[unstable] panic-abort-tests` switch, which lets tests keep a `panic = "abort"`
	/// profile where rustc accepts unstable flags.
	pub panic_abort_tests: bool,
	/// `[registries]` and `[source]`, which say where packages come from.
	pub sources: Sources,
}

/// One `[target]` table.
#[derive(Debug, Default)]
pub struct TargetConfig {
	pub rustflags: Option<Vec<String>>,
	pub linker: Option<PathBuf>,
	/// The program and fixed arguments Cargo puts before a test executable.
	runner: Option<Vec<String>>,
	unsupported: Vec<String>,
}

impl Config {
	/// Resolve a variable using Cargo's `[env]` precedence.
	pub fn effective_env(&self, name: &str) -> Option<OsString> {
		self.env.get(name).map(OsString::from).or_else(|| env::var_os(name))
	}

	/// Read every configuration file that applies to `cwd`, then the `CARGO_*` overrides.
	pub fn load(cwd: &Path) -> Result<Self> {
		let mut table = config::load(cwd, config::cargo_home().as_deref())?;
		if let Some(protocol) = table
			.get("registries")
			.and_then(|r| r.get("crates-io"))
			.and_then(|r| r.get("protocol"))
		{
			sparse(&string_of(protocol.clone(), "registries.crates-io.protocol")?)?;
		}
		let mut config = Self {
			sources: Sources::from_config(&mut table)?,
			rustc: "rustc".into(),
			rustdoc: "rustdoc".into(),
			..Self::default()
		};
		for (key, value) in table {
			match key.as_str() {
				"build" => config.build(value)?,
				"env" => config.env_table(value)?,
				"target" => config.target_tables(value)?,
				"profile" => config.profiles = table_of(value, "profile")?,
				// vango reads `[patch]` from manifests only.
				"patch" if table_of(value.clone(), &key)?.is_empty() => {}
				"patch" => bail!("vango does not support `[patch]` in configuration; put it in the root manifest"),
				"unstable" => config.unstable(value)?,
				key if INERT.contains(&key) => {}
				key => bail!("vango does not support the `{key}` configuration table"),
			}
		}
		config.environment(cwd)?;
		Ok(config)
	}

	fn build(&mut self, value: Value) -> Result<()> {
		for (key, value) in table_of(value, "build")? {
			match key.as_str() {
				"rustflags" => self.build_rustflags = Some(flags(value, "build.rustflags")?),
				"incremental" => self.incremental = Some(bool_of(value, "build.incremental")?),
				"target-dir" => self.target_dir = Some(string_of(value, "build.target-dir")?.into()),
				"jobs" => self.jobs = Some(jobs(&value)?),
				"warnings" => self.deny_warnings = warnings(&string_of(value, "build.warnings")?)?,
				"rustc" => self.rustc = string_of(value, "build.rustc")?.into(),
				"rustc-workspace-wrapper" => {
					self.lint_driver = Some(string_of(value, "build.rustc-workspace-wrapper")?.into())
				}
				"rustdoc" => self.rustdoc = string_of(value, "build.rustdoc")?.into(),
				"target" => self.target = targets(value)?,
				key => bail!("vango does not support `build.{key}`"),
			}
		}
		Ok(())
	}

	fn unstable(&mut self, value: Value) -> Result<()> {
		for (key, value) in table_of(value, "unstable")? {
			match key.as_str() {
				"panic-abort-tests" => self.panic_abort_tests = bool_of(value, "unstable.panic-abort-tests")?,
				key => bail!("vango does not support `unstable.{key}`"),
			}
		}
		Ok(())
	}

	fn env_table(&mut self, value: Value) -> Result<()> {
		for (key, value) in table_of(value, "env")? {
			let (value, force) = match value {
				Value::String(value) => (value, false),
				Value::Table(mut table) => {
					let value = string_of(
						table.remove("value").context("`[env]` table needs a value")?,
						"env.value",
					)?;
					let force = table.remove("force").map(|v| bool_of(v, "env.force")).transpose()?;
					// `relative` was resolved while loading the file.
					table.remove("relative");
					if let Some(key) = table.keys().next() {
						bail!("unknown `[env]` key `{key}`");
					}
					(value, force.unwrap_or(false))
				}
				_ => bail!("`[env].{key}` must be a string or a table"),
			};
			if force || env::var_os(&key).is_none() {
				self.env.insert(key, value);
			}
		}
		Ok(())
	}

	fn target_tables(&mut self, value: Value) -> Result<()> {
		for (name, value) in table_of(value, "target")? {
			let mut target = TargetConfig::default();
			for (key, value) in table_of(value, "target")? {
				match key.as_str() {
					"rustflags" => target.rustflags = Some(flags(value, "target.rustflags")?),
					"linker" => target.linker = Some(string_of(value, "target.linker")?.into()),
					"runner" => target.runner = Some(flags(value, "target.runner")?),
					key => target.unsupported.push(format!("target.{name}.{key}")),
				}
			}
			self.targets.insert(name, target);
		}
		Ok(())
	}

	/// Apply `CARGO_*` variables, which take precedence over every file.
	fn environment(&mut self, cwd: &Path) -> Result<()> {
		if let Some(protocol) = var("CARGO_REGISTRIES_CRATES_IO_PROTOCOL") {
			sparse(&protocol)?;
		}
		if let Some(value) = var("RUSTC").or_else(|| var("CARGO_BUILD_RUSTC")) {
			self.rustc = value.into();
		}
		if let Some(value) = var("RUSTDOC").or_else(|| var("CARGO_BUILD_RUSTDOC")) {
			self.rustdoc = value.into();
		}
		if let Some(value) =
			env::var_os("RUSTC_WORKSPACE_WRAPPER").or_else(|| env::var_os("CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER"))
		{
			self.lint_driver = Some(value.into());
		}
		self.lint_driver = self.lint_driver.take().filter(|path| !path.as_os_str().is_empty());
		if let Some(path) = &self.lint_driver {
			// Another wrapper could write files or change results in ways no key can see.
			if path.file_stem().and_then(|stem| stem.to_str()) != Some("clippy-driver") {
				bail!(
					"vango supports only `clippy-driver` as `RUSTC_WORKSPACE_WRAPPER`, not `{}`",
					path.display()
				);
			}
		}
		for name in ["RUSTC_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER"] {
			if var(name).is_some() {
				bail!("vango does not support `{name}`");
			}
		}
		if let Some(value) = var("CARGO_BUILD_TARGET") {
			self.target = vec![value];
		}
		if let Some(value) = var("CARGO_BUILD_RUSTFLAGS") {
			self.build_rustflags = Some(value.split_whitespace().map(String::from).collect());
		}
		if let Some(value) = var("CARGO_INCREMENTAL").or_else(|| var("CARGO_BUILD_INCREMENTAL")) {
			self.incremental = Some(matches!(value.as_str(), "1" | "true"));
		} else if self.incremental.is_none() && ["CI", "TF_BUILD"].iter().any(|name| env::var_os(name).is_some()) {
			// Cargo's rule, whatever the variable holds: a CI machine rarely reuses the state.
			self.incremental = Some(false);
		}
		if let Some(value) = var("CARGO_TARGET_DIR").or_else(|| var("CARGO_BUILD_TARGET_DIR")) {
			self.target_dir = Some(env::current_dir()?.join(value));
		}
		if let Some(value) = var("CARGO_BUILD_JOBS") {
			self.jobs = Some(jobs(&Value::String(value))?);
		}
		if let Some(value) = var("CARGO_UNSTABLE_PANIC_ABORT_TESTS") {
			self.panic_abort_tests = match value.as_str() {
				"true" => true,
				"false" => false,
				_ => bail!("CARGO_UNSTABLE_PANIC_ABORT_TESTS must be `true` or `false`, not `{value}`"),
			};
		}
		if let Some(value) = var("CARGO_BUILD_WARNINGS") {
			self.deny_warnings = warnings(&value)?;
		}
		for (name, value) in env::vars() {
			let Some(rest) = name.strip_prefix("CARGO_TARGET_") else {
				continue;
			};
			let (triple, key) = if let Some(triple) = rest.strip_suffix("_RUSTFLAGS") {
				(triple, "rustflags")
			} else if let Some(triple) = rest.strip_suffix("_LINKER") {
				(triple, "linker")
			} else if let Some(triple) = rest.strip_suffix("_RUNNER") {
				(triple, "runner")
			} else if matches!(rest, "DIR" | "TMPDIR" | "APPLIES_TO_HOST") {
				continue;
			} else {
				bail!("vango does not support `{name}`");
			};
			let triple = triple.to_lowercase().replace('_', "-");
			// Triples use `_` in some components (`x86_64`), so match against the known tables first.
			let entry = self
				.targets
				.keys()
				.find(|known| known.replace('_', "-") == triple)
				.cloned()
				.unwrap_or_else(|| triple_env_name(&triple));
			let target = self.targets.entry(entry).or_default();
			match key {
				"rustflags" => target.rustflags = Some(value.split_whitespace().map(String::from).collect()),
				"linker" => target.linker = Some(value.into()),
				_ => {
					let mut args: Vec<_> = value.split_whitespace().map(String::from).collect();
					if let Some(exe) = args.first_mut()
						&& exe.contains(std::path::is_separator)
					{
						*exe = cwd.join(&*exe).to_string_lossy().into_owned();
					}
					target.runner = Some(args);
				}
			}
		}
		Ok(())
	}

	/// Only settings for a platform units compile for can change a build.
	pub fn validate_target(&self, triple: &str, cfg: &[cargo_platform::Cfg]) -> Result<()> {
		for (name, target) in &self.targets {
			if let Some(key) = target.unsupported.first()
				&& target_matches(name, triple, cfg)?
			{
				bail!("vango does not support '{key}'");
			}
		}
		Ok(())
	}

	/// An exact triple takes priority even when several cfg expressions match.
	fn target_tool<'a, T: ?Sized>(
		&'a self,
		triple: &str,
		cfg: &[cargo_platform::Cfg],
		key: &str,
		get: impl Fn(&'a TargetConfig) -> Option<&'a T>,
	) -> Result<Option<&'a T>> {
		let mut matches = Vec::new();
		for (name, target) in &self.targets {
			if let Some(tool) = get(target)
				&& target_matches(name, triple, cfg)?
			{
				if !name.starts_with("cfg(") {
					return Ok(Some(tool));
				}
				matches.push(tool);
			}
		}
		match matches.as_slice() {
			[] => Ok(None),
			[tool] => Ok(Some(*tool)),
			_ => bail!("several target cfg tables set a {key} for {triple}"),
		}
	}

	pub fn runner(&self, triple: &str, cfg: &[cargo_platform::Cfg]) -> Result<&[String]> {
		match self.target_tool(triple, cfg, "runner", |target| target.runner.as_deref())? {
			None => Ok(&[]),
			Some(args) if args.first().is_none_or(String::is_empty) => bail!("empty runner for {triple}"),
			Some(args) => Ok(args),
		}
	}

	/// The rustflags for units built for `triple`, in Cargo's precedence order.
	pub fn rustflags(&self, triple: &str, cfg: Option<&[cargo_platform::Cfg]>) -> Result<Vec<String>> {
		if let Some(value) = env::var_os("CARGO_ENCODED_RUSTFLAGS") {
			let value = value
				.into_string()
				.ok()
				.context("CARGO_ENCODED_RUSTFLAGS is not UTF-8")?;
			return Ok(value
				.split('\x1f')
				.filter(|f| !f.is_empty())
				.map(String::from)
				.collect());
		}
		if let Some(value) = env::var_os("RUSTFLAGS") {
			let value = value.to_str().context("RUSTFLAGS is not UTF-8")?;
			return Ok(value.split_whitespace().map(String::from).collect());
		}
		// Target triple flags precede matching cfg tables, regardless of their lexical order.
		let mut matched = Vec::new();
		for (name, target) in &self.targets {
			if !name.starts_with("cfg(")
				&& target_matches(name, triple, &[])?
				&& let Some(flags) = &target.rustflags
			{
				matched.extend_from_slice(flags);
			}
		}
		if let Some(cfg) = cfg {
			for (name, target) in &self.targets {
				if name.starts_with("cfg(")
					&& target_matches(name, triple, cfg)?
					&& let Some(flags) = &target.rustflags
				{
					matched.extend_from_slice(flags);
				}
			}
		}
		if matched.is_empty() {
			Ok(self.build_rustflags.clone().unwrap_or_default())
		} else {
			Ok(matched)
		}
	}

	/// The linker configured for `triple`, by triple or `cfg(..)`.
	pub fn linker(&self, triple: &str, cfg: &[cargo_platform::Cfg]) -> Result<Option<&Path>> {
		self.target_tool(triple, cfg, "linker", |target| target.linker.as_deref())
	}
}

fn target_matches(name: &str, triple: &str, cfg: &[cargo_platform::Cfg]) -> Result<bool> {
	if name.starts_with("cfg(") {
		let platform: cargo_platform::Platform = name.parse().with_context(|| format!("parsing `target.{name}`"))?;
		Ok(platform.matches(triple, cfg))
	} else {
		Ok(name == triple || triple_env_name(name) == triple_env_name(triple))
	}
}

/// `build.target`: one triple, or a list of them.
fn targets(value: Value) -> Result<Vec<String>> {
	match value {
		Value::String(triple) => Ok(vec![triple]),
		Value::Array(triples) => triples.into_iter().map(|t| string_of(t, "build.target")).collect(),
		_ => bail!("`build.target` must be a string or an array of strings"),
	}
}

/// The one platform to cross-compile for: `--target`, else `build.target`. Cargo's several targets at
/// once and custom target specification files are out of scope.
pub fn select_target<'a>(flag: Option<&'a str>, config: &'a [String]) -> Result<Option<&'a str>> {
	let triple = match (flag, config) {
		(Some(triple), _) => triple,
		(None, []) => return Ok(None),
		(None, [triple]) => triple,
		(None, _) => bail!("vango builds for one `build.target` at a time; pick one with `--target`"),
	};
	check_triple(triple)?;
	Ok(Some(triple))
}

/// Refuse a target specification file, which vango does not support.
fn check_triple(triple: &str) -> Result<()> {
	if triple.ends_with(".json") || triple.contains(['/', '\\']) {
		bail!("vango does not support the target specification file `{triple}`");
	}
	Ok(())
}

fn triple_env_name(triple: &str) -> String {
	triple.replace('_', "-")
}

/// crates.io's protocol, which decides where its packages unpack.
fn sparse(protocol: &str) -> Result<()> {
	if protocol != "sparse" {
		bail!("vango reads crates.io packages fetched over the sparse protocol, not `{protocol}`");
	}
	Ok(())
}

fn var(name: &str) -> Option<String> {
	env::var(name).ok().filter(|value| !value.is_empty())
}

fn bool_of(value: Value, name: &str) -> Result<bool> {
	value.as_bool().with_context(|| format!("`{name}` must be a boolean"))
}

fn flags(value: Value, name: &str) -> Result<Vec<String>> {
	match value {
		Value::String(value) => Ok(value.split_whitespace().map(String::from).collect()),
		Value::Array(values) => values.into_iter().map(|value| string_of(value, name)).collect(),
		_ => bail!("`{name}` must be a string or an array of strings"),
	}
}

fn jobs(value: &Value) -> Result<usize> {
	let jobs = match value {
		Value::Integer(jobs) => *jobs,
		Value::String(jobs) => jobs.parse().context("`build.jobs` must be an integer")?,
		_ => bail!("`build.jobs` must be an integer"),
	};
	let parallelism = std::thread::available_parallelism()?.get() as i64;
	let jobs = if jobs < 0 { parallelism + jobs } else { jobs };
	if jobs < 1 {
		bail!("`build.jobs` leaves no jobs");
	}
	Ok(jobs as usize)
}

fn warnings(value: &str) -> Result<bool> {
	match value {
		"deny" => Ok(true),
		"warn" => Ok(false),
		value => bail!("vango does not support `build.warnings = {value:?}`"),
	}
}
