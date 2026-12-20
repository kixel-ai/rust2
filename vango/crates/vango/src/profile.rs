//! Cargo profiles: named defaults, `inherits`, per-package and `build-override` tables, and the
//! host-unit defaults Cargo applies to build scripts, proc macros, and their dependencies.
//!
//! Unlike Cargo, a `package."*"` override reaches only target units: host tools such as `syn` or a
//! derive crate run once per expansion, so a wildcard meant to speed up the program's dependencies
//! would only slow their compile. A named `package.<name>` override still reaches both. And a dev
//! profile that sets no `opt-level` of its own compiles registry and git dependencies' target units at
//! [`DEPENDENCY_OPT_LEVEL`].

use std::{collections::BTreeMap, env};

use crate::package::Package;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use toml::{Table, Value};

#[cfg(test)]
mod test;

/// The `opt-level` a dev profile gives registry and git dependencies' target units, measured in
/// `bench/build/README.md`, "Third-party opt-level in vango".
const DEPENDENCY_OPT_LEVEL: &str = "1";

/// A fully resolved profile for one unit.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Profile {
	pub name: String,
	/// Whether the profile inherits from `release` rather than `dev`.
	pub release: bool,
	pub opt_level: String,
	pub lto: Lto,
	pub codegen_units: Option<u32>,
	pub debuginfo: DebugInfo,
	pub split_debuginfo: Option<String>,
	pub debug_assertions: bool,
	pub overflow_checks: bool,
	pub rpath: bool,
	pub incremental: bool,
	pub panic: Panic,
	pub strip: Strip,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Debug {
	None,
	LineDirectivesOnly,
	LineTablesOnly,
	Limited,
	Full,
}

/// Debuginfo for host units waits until the graph shows whether a target unit could share them.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DebugInfo {
	Resolved(Debug),
	Deferred(Debug),
}

impl DebugInfo {
	pub fn level(self) -> Debug {
		match self {
			Self::Resolved(level) | Self::Deferred(level) => level,
		}
	}
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Lto {
	Bool(bool),
	Thin,
	Fat,
	Off,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Panic {
	Unwind,
	Abort,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StripLevel {
	None,
	Debuginfo,
	Symbols,
}

/// An unset `strip` strips debuginfo once the unit and its dependencies carry none.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Strip {
	Resolved(StripLevel),
	Deferred,
}

/// One `[profile.*]` table, with every key optional.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct Toml {
	opt_level: Option<OptLevel>,
	lto: Option<TomlLto>,
	codegen_units: Option<u32>,
	debug: Option<TomlDebug>,
	split_debuginfo: Option<String>,
	debug_assertions: Option<bool>,
	rpath: Option<bool>,
	panic: Option<String>,
	overflow_checks: Option<bool>,
	incremental: Option<bool>,
	strip: Option<TomlStrip>,
	inherits: Option<String>,
	package: Option<BTreeMap<String, Toml>>,
	build_override: Option<Box<Toml>>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum OptLevel {
	Int(u8),
	Str(String),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum TomlLto {
	Bool(bool),
	Str(String),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum TomlDebug {
	Bool(bool),
	Int(u8),
	Str(String),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum TomlStrip {
	Bool(bool),
	Str(String),
}

/// The workspace's profile tables, merged from the manifest, configuration, and environment.
pub struct Profiles {
	tables: BTreeMap<String, Toml>,
	incremental: Option<bool>,
}

impl Profiles {
	pub fn new(manifest: &Table, config: &Table, incremental: Option<bool>) -> Result<Self> {
		let mut merged = manifest.clone();
		vango_graph::config::merge(&mut merged, config.clone());
		environment(&mut merged)?;
		let tables = merged
			.into_iter()
			.map(|(name, value)| {
				let toml = Toml::deserialize(value).with_context(|| format!("reading `[profile.{name}]`"))?;
				Ok((name, toml))
			})
			.collect::<Result<_>>()?;
		Ok(Self { tables, incremental })
	}

	/// The profile chain from the root built-in to `name`, root first.
	fn chain(&self, name: &str) -> Result<Vec<&Toml>> {
		let mut chain = Vec::new();
		let mut current = name.to_owned();
		loop {
			if chain.len() > self.tables.len() + 2 {
				bail!("profile `{name}` inherits in a cycle");
			}
			let toml = self.tables.get(&current);
			chain.push((current.clone(), toml));
			match (current.as_str(), toml.and_then(|t| t.inherits.clone())) {
				("dev" | "release", Some(_)) => bail!("profile `{current}` cannot set `inherits`"),
				("dev" | "release", None) => break,
				("test", None) => current = "dev".into(),
				("bench", None) => current = "release".into(),
				(_, Some(parent)) => current = parent,
				(_, None) => bail!("profile `{current}` must set `inherits`"),
			}
		}
		Ok(chain.into_iter().rev().filter_map(|(_, toml)| toml).collect())
	}

	fn root(&self, name: &str) -> Result<&'static str> {
		let mut current = name.to_owned();
		for _ in 0..=self.tables.len() + 2 {
			match current.as_str() {
				"dev" | "test" => return Ok("dev"),
				"release" | "bench" => return Ok("release"),
				_ => {}
			}
			current = self
				.tables
				.get(&current)
				.and_then(|t| t.inherits.clone())
				.with_context(|| format!("profile `{current}` is not defined"))?;
		}
		bail!("profile `{name}` inherits in a cycle")
	}

	/// Cargo's `--profile` rules (`validate_profile_name` in `cargo-util-schemas`, which also reserves
	/// `tmp`, the directory `vango` keeps beside its profiles), plus `debug`, the directory `dev` writes.
	pub fn validate_name(name: &str) -> Result<String, String> {
		if name.is_empty() {
			return Err("profile name must not be empty".into());
		}
		if let Some(ch) = name.chars().find(|c| !c.is_alphanumeric() && !matches!(c, '_' | '-')) {
			return Err(format!(
				"invalid character `{ch}` in profile name `{name}`; allowed are letters, numbers, `_`, and `-`"
			));
		}
		let lower = name.to_lowercase();
		if matches!(
			lower.as_str(),
			"debug"
				| "doc"
				| "build-override"
				| "build"
				| "check"
				| "clean"
				| "config"
				| "fetch"
				| "fix"
				| "install"
				| "metadata"
				| "package"
				| "publish"
				| "report"
				| "root"
				| "run"
				| "rust"
				| "rustc"
				| "rustdoc"
				| "target"
				| "tmp"
				| "uninstall"
		) || lower.starts_with("cargo")
		{
			return Err(format!("profile name `{name}` is reserved"));
		}
		Ok(name.to_owned())
	}

	/// Whether `name` builds as `release` rather than `dev`, which an undefined profile cannot say.
	pub fn inherits_release(&self, name: &str) -> Result<bool> {
		Ok(self.root(name)? == "release")
	}

	/// The output directory name for a profile, as Cargo names it.
	pub fn dir_name(name: &str) -> &str {
		match name {
			"dev" | "test" => "debug",
			"bench" => "release",
			name => name,
		}
	}

	/// The profile for a unit, before deferred settings resolve.
	pub fn get(&self, name: &str, package: &Package, member: bool, local: bool, host: bool) -> Result<Profile> {
		let mut profile = match self.root(name)? {
			"dev" => Profile {
				name: name.to_owned(),
				release: false,
				opt_level: "0".into(),
				lto: Lto::Bool(false),
				codegen_units: None,
				debuginfo: DebugInfo::Resolved(Debug::Full),
				split_debuginfo: None,
				debug_assertions: true,
				overflow_checks: true,
				rpath: false,
				incremental: true,
				panic: Panic::Unwind,
				strip: Strip::Deferred,
			},
			_ => Profile {
				name: name.to_owned(),
				release: true,
				opt_level: "3".into(),
				lto: Lto::Bool(false),
				codegen_units: None,
				debuginfo: DebugInfo::Resolved(Debug::None),
				split_debuginfo: None,
				debug_assertions: false,
				overflow_checks: false,
				rpath: false,
				incremental: false,
				panic: Panic::Unwind,
				strip: Strip::Deferred,
			},
		};
		let chain = self.chain(name)?;
		for toml in &chain {
			apply(&mut profile, toml)?;
		}
		// A registry or git dependency's target unit is cached and never edited, so a dev profile that
		// leaves `opt-level` at its default optimizes it once instead of running it unoptimized in every test.
		if !profile.release && !member && !local && !host && chain.iter().all(|toml| toml.opt_level.is_none()) {
			profile.opt_level = DEPENDENCY_OPT_LEVEL.into();
		}
		if host {
			profile.opt_level = "0".into();
			profile.codegen_units = None;
			profile.debuginfo = DebugInfo::Deferred(profile.debuginfo.level());
		}
		for toml in &chain {
			if host && let Some(build) = &toml.build_override {
				apply(&mut profile, build)?;
			}
			let Some(packages) = &toml.package else {
				continue;
			};
			if !member
				&& !host
				&& let Some(all) = packages.get("*")
			{
				apply(&mut profile, all)?;
			}
			for (spec, overrides) in packages {
				let (spec_name, version) = spec
					.split_once('@')
					.map_or((spec.as_str(), None), |(n, v)| (n, Some(v)));
				if spec_name == package.name.as_str() && version.is_none_or(|v| package.version.to_string() == v) {
					apply(&mut profile, overrides)?;
				}
			}
		}
		if let Some(incremental) = self.incremental {
			profile.incremental = incremental;
		}
		if !local {
			profile.incremental = false;
		}
		Ok(profile)
	}
}

fn apply(profile: &mut Profile, toml: &Toml) -> Result<()> {
	if let Some(level) = &toml.opt_level {
		profile.opt_level = match level {
			OptLevel::Int(level @ 0..=3) => level.to_string(),
			OptLevel::Str(level) if matches!(level.as_str(), "0" | "1" | "2" | "3" | "s" | "z") => level.clone(),
			level => bail!("invalid `opt-level` {level:?}"),
		};
	}
	if let Some(lto) = &toml.lto {
		profile.lto = match lto {
			TomlLto::Bool(value) => Lto::Bool(*value),
			TomlLto::Str(value) => match value.as_str() {
				"thin" => Lto::Thin,
				"fat" => Lto::Fat,
				"off" => Lto::Off,
				value => bail!("invalid `lto` {value:?}"),
			},
		};
	}
	if let Some(units) = toml.codegen_units {
		profile.codegen_units = Some(units);
	}
	if let Some(debug) = &toml.debug {
		let level = match debug {
			TomlDebug::Bool(false) | TomlDebug::Int(0) => Debug::None,
			TomlDebug::Int(1) => Debug::Limited,
			TomlDebug::Bool(true) | TomlDebug::Int(2) => Debug::Full,
			TomlDebug::Str(value) => match value.as_str() {
				"none" => Debug::None,
				"line-directives-only" => Debug::LineDirectivesOnly,
				"line-tables-only" => Debug::LineTablesOnly,
				"limited" => Debug::Limited,
				"full" => Debug::Full,
				value => bail!("invalid `debug` {value:?}"),
			},
			TomlDebug::Int(level) => bail!("invalid `debug` {level}"),
		};
		// An explicit level is final even for host units.
		profile.debuginfo = DebugInfo::Resolved(level);
	}
	if let Some(split) = &toml.split_debuginfo {
		profile.split_debuginfo = Some(split.clone());
	}
	if let Some(value) = toml.debug_assertions {
		profile.debug_assertions = value;
	}
	if let Some(value) = toml.overflow_checks {
		profile.overflow_checks = value;
	}
	if let Some(value) = toml.rpath {
		profile.rpath = value;
	}
	if let Some(value) = toml.incremental {
		profile.incremental = value;
	}
	if let Some(panic) = &toml.panic {
		profile.panic = match panic.as_str() {
			"unwind" => Panic::Unwind,
			"abort" => Panic::Abort,
			value => bail!("invalid `panic` {value:?}"),
		};
	}
	if let Some(strip) = &toml.strip {
		profile.strip = Strip::Resolved(match strip {
			TomlStrip::Bool(false) => StripLevel::None,
			TomlStrip::Bool(true) => StripLevel::Symbols,
			TomlStrip::Str(value) => match value.as_str() {
				"none" => StripLevel::None,
				"debuginfo" => StripLevel::Debuginfo,
				"symbols" => StripLevel::Symbols,
				value => bail!("invalid `strip` {value:?}"),
			},
		});
	}
	Ok(())
}

/// Apply `CARGO_PROFILE_<NAME>_<KEY>` variables over the merged tables.
fn environment(tables: &mut Table) -> Result<()> {
	const KEYS: &[&str] = &[
		"OPT_LEVEL",
		"LTO",
		"CODEGEN_UNITS",
		"DEBUG",
		"SPLIT_DEBUGINFO",
		"DEBUG_ASSERTIONS",
		"RPATH",
		"PANIC",
		"OVERFLOW_CHECKS",
		"INCREMENTAL",
		"STRIP",
		"INHERITS",
	];
	for (name, value) in env::vars() {
		let Some(rest) = name.strip_prefix("CARGO_PROFILE_") else {
			continue;
		};
		if value.is_empty() {
			continue;
		}
		let Some((profile, build_override, key)) = KEYS.iter().find_map(|key| {
			let profile = rest.strip_suffix(key)?.strip_suffix('_')?;
			match profile.strip_suffix("_BUILD_OVERRIDE") {
				Some(profile) => Some((profile, true, *key)),
				None => Some((profile, false, *key)),
			}
		}) else {
			bail!("vango does not support `{name}`");
		};
		if profile.contains("_PACKAGE_") {
			bail!("vango does not support `{name}`");
		}
		let profile = profile.to_lowercase().replace('_', "-");
		let key = key.to_lowercase().replace('_', "-");
		let parsed = match value.as_str() {
			"true" => Value::Boolean(true),
			"false" => Value::Boolean(false),
			value => match value.parse::<i64>() {
				Ok(number) => Value::Integer(number),
				Err(_) => Value::String(value.into()),
			},
		};
		// `opt-level` accepts `"s"` and integers alike, so keep integers for it.
		let table = tables
			.entry(profile)
			.or_insert_with(|| Value::Table(Table::new()))
			.as_table_mut()
			.context("profile is not a table")?;
		let table = if build_override {
			table
				.entry("build-override")
				.or_insert_with(|| Value::Table(Table::new()))
				.as_table_mut()
				.context("build-override is not a table")?
		} else {
			table
		};
		table.insert(key, parsed);
	}
	Ok(())
}
