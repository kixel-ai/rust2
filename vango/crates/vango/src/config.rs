//! The Cargo configuration and environment that change how a workspace builds.

use std::{
	collections::BTreeMap,
	env, fs,
	path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use toml::{Table, Value};

use crate::source::{Location, Sources};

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
	/// `[env]` values, already resolved against their configuration file.
	pub env: BTreeMap<String, EnvValue>,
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

/// One `[env]` entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnvValue {
	pub value: String,
	/// Replace a variable the caller's environment already sets.
	pub force: bool,
}

/// One `[target]` table.
#[derive(Debug, Default)]
pub struct TargetConfig {
	pub rustflags: Option<Vec<String>>,
	pub linker: Option<PathBuf>,
	/// The key that sets a runner, which only running tests needs.
	runner: Option<String>,
	unsupported: Vec<String>,
}

impl Config {
	/// Read every configuration file that applies to `cwd`, then the `CARGO_*` overrides.
	pub fn load(cwd: &Path) -> Result<Self> {
		Self::from_table(Self::merged(cwd)?).context("reading Cargo configuration")
	}

	/// Lint needs package locations even when vango cannot build with the caller's settings.
	pub fn sources(cwd: &Path) -> Result<Sources> {
		Self::take_sources(&mut Self::merged(cwd)?).context("reading Cargo sources")
	}

	fn merged(cwd: &Path) -> Result<Table> {
		let mut files: Vec<PathBuf> = cwd
			.ancestors()
			.flat_map(|dir| [dir.join(".cargo/config.toml"), dir.join(".cargo/config")])
			.collect();
		if let Some(home) = cargo_home() {
			for name in ["config.toml", "config"] {
				let path = home.join(name);
				if !files.contains(&path) {
					files.push(path);
				}
			}
		}

		// Merge from the lowest priority (`CARGO_HOME`) up to the deepest directory.
		let mut merged = Table::new();
		for path in files.iter().rev() {
			let Ok(text) = fs::read_to_string(path) else {
				continue;
			};
			let mut table: Table = toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
			// Paths are relative to the directory holding `.cargo`.
			let base = path.parent().and_then(Path::parent).unwrap_or(Path::new("/"));
			resolve_paths(&mut table, base).with_context(|| format!("in {}", path.display()))?;
			merge(&mut merged, table);
		}
		Ok(merged)
	}

	fn take_sources(table: &mut Table) -> Result<Sources> {
		let mut sources = Sources::default();
		if let Some(value) = table.remove("registries") {
			Self::registries(&mut sources, value)?;
		}
		if let Some(value) = table.remove("source") {
			Self::source_tables(&mut sources, value)?;
		}
		Ok(sources)
	}

	fn from_table(mut table: Table) -> Result<Self> {
		let mut config = Self {
			sources: Self::take_sources(&mut table)?,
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
		config.environment()?;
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
				"rustdoc" => self.rustdoc = string_of(value, "build.rustdoc")?.into(),
				"target" => self.target = targets(value)?,
				key => bail!("vango does not support `build.{key}`"),
			}
		}
		Ok(())
	}

	fn registries(sources: &mut Sources, value: Value) -> Result<()> {
		for (name, registry) in table_of(value, "registries")? {
			for (key, value) in table_of(registry, &format!("registries.{name}"))? {
				match key.as_str() {
					"protocol" if name == "crates-io" => sparse(&string_of(value, "registries.crates-io.protocol")?)?,
					"index" if name != "crates-io" => {
						let index = string_of(value, &format!("registries.{name}.index"))?;
						sources.add_registry(name.clone(), index);
					}
					// Credentials change how Cargo fetches, never what it fetches.
					"token" | "credential-provider" | "secret-key" | "secret-key-subject" => {}
					key => bail!("vango does not support `registries.{name}.{key}`"),
				}
			}
		}
		Ok(())
	}

	/// `[source.<name>]`: a source's location and the source that replaces it.
	fn source_tables(sources: &mut Sources, value: Value) -> Result<()> {
		for (name, source) in table_of(value, "source")? {
			let mut source = table_of(source, &format!("source.{name}"))?;
			let mut take = |key: &str| {
				source
					.remove(key)
					.map(|value| string_of(value, &format!("source.{name}.{key}")))
					.transpose()
			};
			let replace_with = take("replace-with")?;
			let reference = match (take("branch")?, take("tag")?, take("rev")?) {
				(None, None, None) => None,
				(Some(branch), None, None) => Some(("branch".to_owned(), branch)),
				(None, Some(tag), None) => Some(("tag".to_owned(), tag)),
				(None, None, Some(rev)) => Some(("rev".to_owned(), rev)),
				_ => bail!("`source.{name}` names more than one of `branch`, `tag`, and `rev`"),
			};
			let mut locations = Vec::new();
			if let Some(index) = take("registry")? {
				locations.push(Location::Registry(index));
			}
			if let Some(path) = take("local-registry")? {
				locations.push(Location::LocalRegistry(path.into()));
			}
			if let Some(path) = take("directory")? {
				locations.push(Location::Directory(path.into()));
			}
			match take("git")? {
				Some(url) => locations.push(Location::Git { url, reference }),
				None if reference.is_some() => bail!("`source.{name}` names a git reference without `git`"),
				None => {}
			}
			if let Some(key) = source.keys().next() {
				bail!("vango does not support `source.{name}.{key}`");
			}
			if locations.len() > 1 {
				bail!("`source.{name}` names more than one location");
			}
			sources.add_source(&name, locations.pop(), replace_with)?;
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
			let entry = match value {
				Value::String(value) => EnvValue { value, force: false },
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
					EnvValue {
						value,
						force: force.unwrap_or(false),
					}
				}
				_ => bail!("`[env].{key}` must be a string or a table"),
			};
			self.env.insert(key, entry);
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
					"runner" => target.runner = Some(format!("target.{name}.runner")),
					key => target.unsupported.push(format!("target.{name}.{key}")),
				}
			}
			self.targets.insert(name, target);
		}
		Ok(())
	}

	/// Apply `CARGO_*` variables, which take precedence over every file.
	fn environment(&mut self) -> Result<()> {
		if let Some(protocol) = var("CARGO_REGISTRIES_CRATES_IO_PROTOCOL") {
			sparse(&protocol)?;
		}
		if let Some(value) = var("RUSTC").or_else(|| var("CARGO_BUILD_RUSTC")) {
			self.rustc = value.into();
		}
		if let Some(value) = var("RUSTDOC").or_else(|| var("CARGO_BUILD_RUSTDOC")) {
			self.rustdoc = value.into();
		}
		if let Some(value) = var("RUSTC_WORKSPACE_WRAPPER").or_else(|| var("CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER")) {
			let path = PathBuf::from(value);
			// Another wrapper could write files or change results in ways no key can see.
			if path.file_stem().and_then(|stem| stem.to_str()) != Some("clippy-driver") {
				bail!(
					"vango supports only `clippy-driver` as `RUSTC_WORKSPACE_WRAPPER`, not `{}`",
					path.display()
				);
			}
			self.lint_driver = Some(path);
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
			} else if rest == "DIR" {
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
				_ => target.runner = Some(name.clone()),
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

	/// A runner changes no build, only how tests run, which vango always does directly.
	pub fn validate_runner(&self, triple: &str, cfg: &[cargo_platform::Cfg]) -> Result<()> {
		for (name, target) in &self.targets {
			if let Some(key) = &target.runner
				&& target_matches(name, triple, cfg)?
			{
				bail!("vango does not support '{key}' for running tests; build them with `--no-run`");
			}
		}
		Ok(())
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
		if let Some(value) = var("RUSTFLAGS") {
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
		let mut found = None;
		for (name, target) in &self.targets {
			if let Some(linker) = &target.linker
				&& target_matches(name, triple, cfg)?
			{
				if found.is_some() {
					bail!("several `[target]` tables set a linker for {triple}");
				}
				found = Some(linker.as_path());
			}
		}
		Ok(found)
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

/// `CARGO_HOME`, defaulting to `~/.cargo`.
pub fn cargo_home() -> Option<PathBuf> {
	var("CARGO_HOME")
		.map(PathBuf::from)
		.or_else(|| env::home_dir().map(|home| home.join(".cargo")))
}

fn var(name: &str) -> Option<String> {
	env::var(name).ok().filter(|value| !value.is_empty())
}

fn resolve_paths(table: &mut Table, base: &Path) -> Result<()> {
	if let Some(Value::Table(build)) = table.get_mut("build")
		&& let Some(Value::String(dir)) = build.get_mut("target-dir")
	{
		*dir = base.join(&*dir).to_string_lossy().into_owned();
	}
	if let Some(Value::Table(targets)) = table.get_mut("target") {
		for (_, target) in targets.iter_mut() {
			// A linker with a separator is a path; a bare name is looked up on `PATH`.
			if let Value::Table(target) = target
				&& let Some(Value::String(linker)) = target.get_mut("linker")
				&& linker.contains(std::path::MAIN_SEPARATOR)
			{
				*linker = base.join(&*linker).to_string_lossy().into_owned();
			}
		}
	}
	// `directory` and `local-registry` paths, which Cargo joins without normalizing.
	if let Some(Value::Table(sources)) = table.get_mut("source") {
		for (_, source) in sources.iter_mut() {
			let Value::Table(source) = source else { continue };
			for key in ["directory", "local-registry"] {
				if let Some(Value::String(path)) = source.get_mut(key) {
					*path = base.join(&*path).to_string_lossy().into_owned();
				}
			}
		}
	}
	if let Some(Value::Table(vars)) = table.get_mut("env") {
		for (_, value) in vars.iter_mut() {
			if let Value::Table(entry) = value
				&& entry.get("relative").and_then(Value::as_bool) == Some(true)
				&& let Some(Value::String(path)) = entry.get_mut("value")
			{
				*path = base.join(&*path).to_string_lossy().into_owned();
			}
		}
	}
	Ok(())
}

/// Merge `over` into `base` as Cargo does: tables recursively, arrays appended, and scalars replaced.
pub fn merge(base: &mut Table, over: Table) {
	for (key, value) in over {
		match (base.get_mut(&key), value) {
			(Some(Value::Table(base)), Value::Table(over)) => merge(base, over),
			(Some(Value::Array(base)), Value::Array(over)) => base.extend(over),
			(_, value) => {
				base.insert(key, value);
			}
		}
	}
}

fn table_of(value: Value, name: &str) -> Result<Table> {
	match value {
		Value::Table(table) => Ok(table),
		_ => bail!("`{name}` must be a table"),
	}
}

fn string_of(value: Value, name: &str) -> Result<String> {
	match value {
		Value::String(value) => Ok(value),
		_ => bail!("`{name}` must be a string"),
	}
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
