//! Cargo configuration discovery, merging and package sources.

use std::{
	env, fs,
	path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use toml::{Table, Value};

use crate::source::{Location, Sources};

/// `CARGO_HOME`, where Cargo unpacks registry packages: the variable, else `~/.cargo`.
pub fn cargo_home() -> Option<PathBuf> {
	env::var_os("CARGO_HOME")
		.filter(|home| !home.is_empty())
		.map(PathBuf::from)
		.or_else(|| env::home_dir().map(|home| home.join(".cargo")))
}

/// Read Cargo configuration in precedence order, resolving paths relative to each file.
pub fn load(cwd: &Path, cargo_home: Option<&Path>) -> Result<Table> {
	let mut files: Vec<PathBuf> = cwd
		.ancestors()
		.flat_map(|dir| [dir.join(".cargo/config.toml"), dir.join(".cargo/config")])
		.collect();
	if let Some(home) = cargo_home {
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
		let text = match fs::read_to_string(path) {
			Ok(text) => text,
			Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
			Err(err) => return Err(err).with_context(|| format!("reading {}", path.display())),
		};
		let mut table: Table = toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
		// Paths are relative to the directory holding `.cargo`.
		let base = path.parent().and_then(Path::parent).unwrap_or(Path::new("/"));
		resolve_paths(&mut table, base);
		merge(&mut merged, table);
	}
	Ok(merged)
}

fn resolve_paths(table: &mut Table, base: &Path) {
	if let Some(Value::Table(build)) = table.get_mut("build") {
		if let Some(Value::String(dir)) = build.get_mut("target-dir") {
			*dir = base.join(&*dir).to_string_lossy().into_owned();
		}
		if let Some(Value::String(wrapper)) = build.get_mut("rustc-workspace-wrapper")
			&& wrapper.contains(std::path::is_separator)
		{
			*wrapper = base.join(&*wrapper).to_string_lossy().into_owned();
		}
	}
	if let Some(Value::Table(targets)) = table.get_mut("target") {
		for (_, target) in targets.iter_mut() {
			// Resolve just the executable, preserving array arguments with spaces.
			if let Some(runner) = target.get_mut("runner") {
				if let Value::String(s) = runner
					&& s.split_whitespace()
						.next()
						.is_some_and(|exe| exe.contains(std::path::is_separator))
				{
					*runner = Value::Array(
						s.split_whitespace()
							.map(|word| Value::String(word.to_owned()))
							.collect(),
					);
				}
				if let Value::Array(args) = runner
					&& let Some(Value::String(exe)) = args.first_mut()
					&& exe.contains(std::path::is_separator)
				{
					*exe = base.join(&*exe).to_string_lossy().into_owned();
				}
			}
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
}

/// Merge tables recursively, appending arrays and replacing scalars and runner commands.
pub fn merge(base: &mut Table, over: Table) {
	for (key, value) in over {
		match (base.get_mut(&key), value) {
			(Some(Value::Table(base)), Value::Table(over)) => merge(base, over),
			// A resolved runner string is an argv array so a base path can contain spaces.
			(Some(Value::Array(base)), Value::Array(over)) if key != "runner" => base.extend(over),
			(_, value) => {
				base.insert(key, value);
			}
		}
	}
}

/// Require a Cargo configuration table.
pub fn table_of(value: Value, name: &str) -> Result<Table> {
	match value {
		Value::Table(table) => Ok(table),
		_ => bail!("`{name}` must be a table"),
	}
}

/// Require a Cargo configuration string.
pub fn string_of(value: Value, name: &str) -> Result<String> {
	match value {
		Value::String(value) => Ok(value),
		_ => bail!("`{name}` must be a string"),
	}
}

impl Sources {
	/// Read the package sources configured for one workspace directory.
	pub fn load(dir: &Path, cargo_home: Option<&Path>) -> Result<Self> {
		Self::from_config(&mut load(dir, cargo_home)?)
	}

	/// Extract source settings, leaving build settings for the caller.
	pub fn from_config(table: &mut Table) -> Result<Sources> {
		let mut sources = Sources::default();
		if let Some(value) = table.remove("registries") {
			sources.registries(value)?;
		}
		if let Some(value) = table.remove("source") {
			sources.source_tables(value)?;
		}
		Ok(sources)
	}

	fn registries(&mut self, value: Value) -> Result<()> {
		for (name, registry) in table_of(value, "registries")? {
			for (key, value) in table_of(registry, &format!("registries.{name}"))? {
				match key.as_str() {
					"protocol" if name == "crates-io" => {}
					"index" if name != "crates-io" => {
						let index = string_of(value, &format!("registries.{name}.index"))?;
						self.add_registry(name.clone(), index);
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
	fn source_tables(&mut self, value: Value) -> Result<()> {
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
			self.add_source(&name, locations.pop(), replace_with)?;
		}
		Ok(())
	}
}
