//! One `Cargo.toml`, parsed as Cargo's schema and normalized into a [`Package`] as Cargo does:
//! workspace inheritance, implicit features, and target auto-discovery.

use std::{
	collections::{BTreeMap, BTreeSet},
	fmt::Display,
	fs,
	ops::Range,
	path::{Component, Path, PathBuf},
	str::FromStr,
};

use anyhow::{Context, Result, anyhow, bail};
use cargo_platform::Platform;
use semver::{Version, VersionReq};
use serde::{Deserialize, de::DeserializeOwned};
use toml::{Spanned, Table, Value};

use crate::package::{
	CrateType, DeclaredSource, Dependency, DependencyKind, GitReference, Package, PackageId, Target, TargetKind,
};
use crate::source::{SourceId, Sources};

/// An error at `span` of `path`, as `path:line:column: message`.
pub fn span_error(path: &Path, text: &str, span: Range<usize>, message: impl Display) -> anyhow::Error {
	let start = span.start.min(text.len());
	let before = &text[..start];
	let line = before.matches('\n').count() + 1;
	let column = before.len() - before.rfind('\n').map_or(0, |i| i + 1) + 1;
	anyhow!("{}:{line}:{column}: {message}", path.display())
}

/// `path` with `.` and `..` resolved lexically, as Cargo normalizes manifest paths.
pub fn normalize(path: &Path) -> PathBuf {
	let mut out = PathBuf::new();
	for component in path.components() {
		match component {
			Component::CurDir => {}
			Component::ParentDir => {
				if matches!(out.components().next_back(), Some(Component::Normal(_))) {
					out.pop();
				} else {
					out.push("..");
				}
			}
			other => out.push(other),
		}
	}
	out
}

/// A parsed manifest and the text its spans index.
pub struct Manifest {
	pub path: PathBuf,
	text: String,
	toml: TomlManifest,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct TomlManifest {
	#[serde(alias = "project")]
	package: Option<TomlPackage>,
	lib: Option<TomlTarget>,
	bin: Option<Vec<TomlTarget>>,
	example: Option<Vec<TomlTarget>>,
	test: Option<Vec<TomlTarget>>,
	bench: Option<Vec<TomlTarget>>,
	dependencies: Option<DepTable>,
	#[serde(rename = "dev-dependencies", alias = "dev_dependencies")]
	dev_dependencies: Option<DepTable>,
	#[serde(rename = "build-dependencies", alias = "build_dependencies")]
	build_dependencies: Option<DepTable>,
	features: Option<BTreeMap<String, Vec<String>>>,
	target: Option<BTreeMap<Spanned<String>, DepTables>>,
	patch: Option<BTreeMap<String, BTreeMap<String, Spanned<TomlDep>>>>,
	replace: Option<Spanned<Table>>,
	profile: Option<Table>,
	workspace: Option<TomlWorkspace>,
	lints: Option<Spanned<Value>>,
	badges: Option<Value>,
	cargo_features: Option<Spanned<Vec<String>>>,
	hints: Option<Spanned<Table>>,
}

type DepTable = BTreeMap<String, Spanned<TomlDep>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DepTables {
	dependencies: Option<DepTable>,
	#[serde(rename = "dev-dependencies", alias = "dev_dependencies")]
	dev_dependencies: Option<DepTable>,
	#[serde(rename = "build-dependencies", alias = "build_dependencies")]
	build_dependencies: Option<DepTable>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct TomlPackage {
	name: String,
	version: Field<String>,
	edition: Field<String>,
	rust_version: Field<String>,
	authors: Field<Vec<String>>,
	build: Option<Spanned<Value>>,
	links: Option<Spanned<String>>,
	description: Field<String>,
	homepage: Field<String>,
	documentation: Field<Value>,
	repository: Field<String>,
	license: Field<String>,
	license_file: Field<String>,
	readme: Field<Value>,
	keywords: Field<Value>,
	categories: Field<Value>,
	exclude: Field<Value>,
	include: Field<Value>,
	publish: Field<Value>,
	workspace: Option<String>,
	autolib: Option<bool>,
	autobins: Option<bool>,
	autoexamples: Option<bool>,
	autotests: Option<bool>,
	autobenches: Option<bool>,
	default_run: Option<String>,
	resolver: Option<Spanned<String>>,
	metadata: Option<Value>,
}

/// A `[package]` field that may say `{ workspace = true }`.
type Field<T> = Option<Spanned<Inheritable<T>>>;

#[derive(Deserialize)]
#[serde(untagged)]
enum Inheritable<T> {
	Workspace(WorkspaceRef),
	Value(T),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkspaceRef {
	workspace: bool,
}

#[derive(Clone, Deserialize)]
#[serde(untagged)]
enum TomlDep {
	Simple(String),
	Detailed(Box<DetailedDep>),
}

#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct DetailedDep {
	version: Option<String>,
	path: Option<String>,
	git: Option<String>,
	branch: Option<String>,
	tag: Option<String>,
	rev: Option<String>,
	registry: Option<String>,
	registry_index: Option<String>,
	package: Option<String>,
	optional: Option<bool>,
	#[serde(alias = "default_features")]
	default_features: Option<bool>,
	features: Option<Vec<String>>,
	workspace: Option<bool>,
	public: Option<bool>,
	artifact: Option<Value>,
	lib: Option<bool>,
	target: Option<String>,
	base: Option<String>,
}

#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct TomlTarget {
	name: Option<String>,
	path: Option<String>,
	test: Option<bool>,
	doctest: Option<bool>,
	bench: Option<bool>,
	doc: Option<bool>,
	harness: Option<bool>,
	#[serde(alias = "crate_type")]
	crate_type: Option<Vec<String>>,
	#[serde(alias = "proc_macro")]
	proc_macro: Option<bool>,
	plugin: Option<bool>,
	required_features: Option<Vec<String>>,
	edition: Option<String>,
	#[serde(rename = "doc-scrape-examples")]
	_doc_scrape_examples: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct TomlWorkspace {
	members: Option<Vec<String>>,
	exclude: Option<Vec<String>>,
	default_members: Option<Vec<String>>,
	resolver: Option<Spanned<String>>,
	package: Option<Table>,
	dependencies: Option<DepTable>,
	lints: Option<Spanned<Value>>,
	metadata: Option<Value>,
}

/// A `[workspace]` table, with paths resolved against the root manifest's directory.
pub struct WorkspaceConfig {
	pub root: PathBuf,
	pub members: Vec<String>,
	pub exclude: Vec<PathBuf>,
	pub default_members: Option<Vec<String>>,
}

impl WorkspaceConfig {
	/// Whether `manifest` sits under an excluded path that no member path re-includes.
	pub fn is_excluded(&self, manifest: &Path) -> bool {
		let excluded = self.exclude.iter().any(|ex| manifest.starts_with(ex));
		let explicit = self
			.members
			.iter()
			.any(|member| manifest.starts_with(normalize(&self.root.join(member))));
		excluded && !explicit
	}
}

/// Whether a package may be published, as `package.publish` says.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Publish {
	/// No `publish` key: Cargo publishes to crates.io.
	Unset,
	/// `publish = true` or a non-empty list of registries.
	Allowed,
	/// `publish = false` or an empty list.
	Never,
}

/// The context a package's manifest normalizes in.
pub struct Normalize<'a> {
	pub id: PackageId,
	pub source: Option<String>,
	/// The workspace root manifest this package inherits from.
	pub workspace: Option<&'a Manifest>,
	/// The configured registries a declaration may name.
	pub sources: &'a Sources,
}

impl Manifest {
	pub fn read(path: &Path) -> Result<Self> {
		let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
		let toml: TomlManifest = toml::from_str(&text).map_err(|e| match e.span() {
			Some(span) => span_error(path, &text, span, e.message()),
			None => anyhow!("{}: {}", path.display(), e.message()),
		})?;
		let manifest = Self {
			path: path.to_owned(),
			text,
			toml,
		};
		manifest.check_unsupported()?;
		Ok(manifest)
	}

	pub fn error(&self, span: Range<usize>, message: impl Display) -> anyhow::Error {
		span_error(&self.path, &self.text, span, message)
	}

	pub fn dir(&self) -> &Path {
		self.path.parent().expect("a manifest path has a directory")
	}

	fn check_unsupported(&self) -> Result<()> {
		if let Some(features) = &self.toml.cargo_features
			&& !features.get_ref().is_empty()
		{
			return Err(self.error(features.span(), "vango does not support unstable `cargo-features`"));
		}
		// Stable Cargo ignores `hints.mostly-unused`; only an unstable flag applies it.
		if let Some(hints) = &self.toml.hints
			&& let Some(key) = hints.get_ref().keys().find(|k| *k != "mostly-unused")
		{
			return Err(self.error(hints.span(), format!("vango does not support `hints.{key}`")));
		}
		if let Some(lints) = &self.toml.lints
			&& let Some(table) = lints.get_ref().as_table()
			&& table.get("workspace").and_then(Value::as_bool) == Some(true)
			&& table.len() != 1
		{
			return Err(self.error(
				lints.span(),
				"`lints.workspace` cannot be combined with other lint tables",
			));
		}
		for lints in [
			self.toml.lints.as_ref(),
			self.toml.workspace.as_ref().and_then(|w| w.lints.as_ref()),
		]
		.into_iter()
		.flatten()
		{
			if let Some(tools) = lints.get_ref().as_table() {
				for (tool, entries) in tools {
					let Some(entries) = entries.as_table() else { continue };
					for (name, entry) in entries {
						if let Some(priority) = entry.get("priority")
							&& priority.as_integer().and_then(|n| i8::try_from(n).ok()).is_none()
						{
							return Err(self.error(
								lints.span(),
								format!("`{tool}.{name}.priority` must be an integer in -128..=127"),
							));
						}
					}
				}
			}
		}
		let _ = &self.toml.badges;
		Ok(())
	}

	/// The package's name, if this manifest has a `[package]`.
	pub fn package_name(&self) -> Option<&str> {
		self.toml.package.as_ref().map(|p| p.name.as_str())
	}

	pub fn workspace(&self) -> Option<WorkspaceConfig> {
		let workspace = self.toml.workspace.as_ref()?;
		let _ = &workspace.metadata;
		let root = self.dir().to_owned();
		Some(WorkspaceConfig {
			members: workspace.members.clone().unwrap_or_default(),
			exclude: workspace
				.exclude
				.iter()
				.flatten()
				.map(|ex| normalize(&root.join(ex)))
				.collect(),
			default_members: workspace.default_members.clone(),
			root,
		})
	}

	/// `package.workspace`: the root this member points at.
	pub fn workspace_pointer(&self) -> Option<PathBuf> {
		let pointer = self.toml.package.as_ref()?.workspace.as_ref()?;
		Some(normalize(&self.dir().join(pointer).join("Cargo.toml")))
	}

	/// Check that this root selects Cargo's version 2 feature resolver, the one vango implements.
	pub fn check_resolver(&self) -> Result<()> {
		let resolver = self
			.toml
			.workspace
			.as_ref()
			.and_then(|w| w.resolver.as_ref())
			.or_else(|| self.toml.package.as_ref().and_then(|p| p.resolver.as_ref()));
		match resolver {
			Some(resolver) if matches!(resolver.get_ref().as_str(), "2" | "3") => Ok(()),
			Some(resolver) => Err(self.error(
				resolver.span(),
				format!(
					"vango implements Cargo's version 2 feature resolver, not `resolver = \"{}\"`",
					resolver.get_ref()
				),
			)),
			None if self.toml.package.is_some() && self.edition(Some(self))? >= 2021 => Ok(()),
			None => Err(anyhow!(
				"{}: this workspace defaults to Cargo's version 1 feature resolver, which vango does not \
				 implement; set `resolver = \"2\"`",
				self.path.display()
			)),
		}
	}

	pub(crate) fn links(&self) -> Option<&Spanned<String>> {
		self.toml.package.as_ref()?.links.as_ref()
	}

	pub fn profiles(&self) -> Table {
		self.toml.profile.clone().unwrap_or_default()
	}

	pub fn lints(&self) -> Option<&Value> {
		self.toml.lints.as_ref().map(Spanned::get_ref)
	}

	pub fn workspace_lints(&self) -> Option<&Value> {
		self.toml.workspace.as_ref()?.lints.as_ref().map(Spanned::get_ref)
	}

	/// The workspace root's `[patch.<source>]` entries, with paths resolved against `self`'s
	/// directory. Cargo reads `[patch]` and `[replace]` from the root only and ignores them elsewhere.
	pub fn patches(&self, sources: &Sources) -> Result<Vec<Patch>> {
		if let Some(replace) = &self.toml.replace {
			return Err(self.error(replace.span(), "vango does not support `[replace]`; use `[patch]`"));
		}
		let mut out = Vec::new();
		for (source, entries) in self.toml.patch.iter().flatten() {
			// Cargo takes a configured registry's name first, then a URL.
			let patched = match sources.registry(source)? {
				Some(registry) => registry.canonical().clone(),
				None => {
					let url = url::Url::parse(source)
						.with_context(|| format!("`[patch.{source}]` names neither a configured registry nor a URL"))?;
					crate::source::canonical_url(&url)?
				}
			};
			for (key, dep) in entries {
				let declared = self.declaration(key, dep, None, sources, DependencyKind::Normal, None)?;
				if matches!(declared.source, DeclaredSource::Registry(_)) {
					return Err(self.error(dep.span(), "a `[patch]` entry must name a path or git source"));
				}
				out.push(Patch {
					patched: patched.clone(),
					name: declared.name,
					replacement: declared.source,
					span: dep.span(),
				});
			}
		}
		Ok(out)
	}

	/// Every dependency table, with the platform its `[target]` table names.
	fn tables(&self) -> Vec<(Option<&Spanned<String>>, DependencyKind, &DepTable)> {
		let mut out = Vec::new();
		let top = [
			(DependencyKind::Normal, &self.toml.dependencies),
			(DependencyKind::Build, &self.toml.build_dependencies),
			(DependencyKind::Development, &self.toml.dev_dependencies),
		];
		out.extend(
			top.into_iter()
				.filter_map(|(kind, t)| t.as_ref().map(|t| (None, kind, t))),
		);
		for (platform, tables) in self.toml.target.iter().flatten() {
			let nested = [
				(DependencyKind::Normal, &tables.dependencies),
				(DependencyKind::Build, &tables.build_dependencies),
				(DependencyKind::Development, &tables.dev_dependencies),
			];
			out.extend(
				nested
					.into_iter()
					.filter_map(|(kind, t)| t.as_ref().map(|t| (Some(platform), kind, t))),
			);
		}
		out
	}

	/// The path dependencies this manifest declares, as Cargo follows them to find members.
	pub fn path_dependencies(&self, workspace: Option<&Manifest>, dev: bool) -> Vec<PathBuf> {
		let mut out = Vec::new();
		for (_, kind, table) in self.tables() {
			if kind == DependencyKind::Development && !dev {
				continue;
			}
			for (key, dep) in table {
				let TomlDep::Detailed(detail) = dep.get_ref() else {
					continue;
				};
				let path = if detail.workspace == Some(true) {
					workspace.and_then(|w| {
						let inherited = w.toml.workspace.as_ref()?.dependencies.as_ref()?.get(key)?;
						match inherited.get_ref() {
							TomlDep::Detailed(detail) => detail.path.as_ref().map(|path| w.dir().join(path)),
							TomlDep::Simple(_) => None,
						}
					})
				} else {
					detail.path.as_ref().map(|path| self.dir().join(path))
				};
				out.extend(path.map(|path| normalize(&path)));
			}
		}
		out
	}

	/// `package.publish`, inherited from `[workspace.package]` when it says so.
	pub fn publish(&self, workspace: Option<&Manifest>) -> Result<Publish> {
		let package = self.toml.package.as_ref().context("not a package")?;
		let Some(field) = &package.publish else {
			return Ok(Publish::Unset);
		};
		match self.inherit(workspace, field, "publish")? {
			Value::Boolean(true) => Ok(Publish::Allowed),
			Value::Boolean(false) => Ok(Publish::Never),
			Value::Array(registries) if registries.is_empty() => Ok(Publish::Never),
			Value::Array(_) => Ok(Publish::Allowed),
			_ => Err(self.error(field.span(), "`publish` must be a boolean or a list of registries")),
		}
	}

	pub(crate) fn defines_default(&self) -> bool {
		self.toml
			.features
			.as_ref()
			.is_some_and(|features| features.contains_key("default"))
	}

	/// The crate name a dependent imports this package's library by: `[lib] name`, else the
	/// package's name with `-` as `_`.
	pub fn lib_name(&self) -> Option<String> {
		let explicit = self.toml.lib.as_ref().and_then(|lib| lib.name.clone());
		explicit.or_else(|| self.package_name().map(|name| name.replace('-', "_")))
	}

	/// The package's version, defaulting to `0.0.0` as Cargo does.
	pub fn version(&self, workspace: Option<&Manifest>) -> Result<Version> {
		let package = self.toml.package.as_ref().context("not a package")?;
		let Some(field) = &package.version else {
			return Ok(Version::new(0, 0, 0));
		};
		let version: String = self.inherit(workspace, field, "version")?;
		Version::parse(&version).map_err(|e| self.error(field.span(), format!("invalid version: {e}")))
	}

	fn edition(&self, workspace: Option<&Manifest>) -> Result<u32> {
		let Some(field) = self.toml.package.as_ref().and_then(|p| p.edition.as_ref()) else {
			return Ok(2015);
		};
		let edition: String = self.inherit(workspace, field, "edition")?;
		match edition.as_str() {
			"2015" => Ok(2015),
			"2018" => Ok(2018),
			"2021" => Ok(2021),
			"2024" => Ok(2024),
			other => Err(self.error(field.span(), format!("vango does not know edition `{other}`"))),
		}
	}

	/// A field's value, from `[workspace.package]` when it says `{ workspace = true }`.
	fn inherit<T: DeserializeOwned + Clone>(
		&self,
		workspace: Option<&Manifest>,
		field: &Spanned<Inheritable<T>>,
		key: &str,
	) -> Result<T> {
		let marker = match field.get_ref() {
			Inheritable::Value(value) => return Ok(value.clone()),
			Inheritable::Workspace(marker) => marker,
		};
		if !marker.workspace {
			return Err(self.error(field.span(), "`workspace` must be `true` to inherit"));
		}
		let value = workspace
			.and_then(|w| w.toml.workspace.as_ref())
			.and_then(|w| w.package.as_ref())
			.and_then(|p| p.get(key))
			.ok_or_else(|| {
				self.error(
					field.span(),
					format!("`{key}` inherits from `[workspace.package]`, which does not set it"),
				)
			})?;
		T::deserialize(value.clone()).map_err(|e| self.error(field.span(), format!("inheriting `{key}`: {e}")))
	}

	fn field<T: DeserializeOwned + Clone>(
		&self,
		workspace: Option<&Manifest>,
		field: &Field<T>,
		key: &str,
	) -> Result<Option<T>> {
		field.as_ref().map(|f| self.inherit(workspace, f, key)).transpose()
	}

	/// A path-valued field; an inherited path is re-rooted at this package, as Cargo does.
	fn path_field(&self, workspace: Option<&Manifest>, field: &Field<Value>, key: &str) -> Result<Option<Value>> {
		let value = self.field(workspace, field, key)?;
		match (field.as_ref().map(Spanned::get_ref), value) {
			(Some(Inheritable::Workspace(_)), Some(Value::String(path))) => {
				let root = workspace.expect("inherit checked the workspace").dir();
				Ok(Some(Value::String(relative(&normalize(&root.join(path)), self.dir()))))
			}
			(_, value) => Ok(value),
		}
	}

	/// Normalize into a [`Package`].
	pub fn package(&self, context: Normalize<'_>) -> Result<Package> {
		let package = self.toml.package.as_ref().context("not a package")?;
		let workspace = context.workspace;
		if let Some(build) = &package.build
			&& matches!(build.get_ref(), Value::Array(_))
		{
			return Err(self.error(build.span(), "vango does not support several build scripts"));
		}
		let _ = (
			&package.documentation,
			&package.keywords,
			&package.categories,
			&package.exclude,
		);
		let _ = (&package.include, &package.publish, &package.metadata);
		let edition = self.edition(workspace)?;
		let readme = match self.path_field(workspace, &package.readme, "readme")? {
			None => ["README.md", "README.txt", "README"]
				.into_iter()
				.find(|name| self.dir().join(name).is_file())
				.map(str::to_owned),
			Some(Value::Boolean(false)) => None,
			Some(Value::Boolean(true)) => Some("README.md".into()),
			Some(Value::String(path)) => Some(path),
			Some(_) => bail!(
				"{}: `package.readme` must be a string or a boolean",
				self.path.display()
			),
		};
		let license_file = match &package.license_file {
			None => None,
			Some(field) => {
				let value: String = self.inherit(workspace, field, "license-file")?;
				Some(match field.get_ref() {
					Inheritable::Workspace(_) => {
						let root = workspace.expect("inherit checked the workspace").dir();
						relative(&normalize(&root.join(value)), self.dir())
					}
					Inheritable::Value(_) => value,
				})
			}
		};
		let mut dependencies = Vec::new();
		for (platform, kind, table) in self.tables() {
			let platform = platform
				.map(|p| {
					Platform::from_str(p.get_ref()).map_err(|e| self.error(p.span(), format!("invalid platform: {e}")))
				})
				.transpose()?;
			for (key, dep) in table {
				dependencies.push(self.declaration(key, dep, workspace, context.sources, kind, platform.clone())?);
			}
		}
		let mut features = self.toml.features.clone().unwrap_or_default();
		let named: BTreeSet<&str> = features
			.values()
			.flatten()
			.filter_map(|value| value.strip_prefix("dep:"))
			.collect();
		let implicit: Vec<String> = dependencies
			.iter()
			.filter(|dep| dep.optional && !named.contains(dep.toml_name()))
			.map(|dep| dep.toml_name().to_owned())
			.collect();
		for name in implicit {
			features
				.entry(name.clone())
				.or_insert_with(|| vec![format!("dep:{name}")]);
		}
		Ok(Package {
			id: context.id,
			default_run: package.default_run.clone(),
			name: package.name.clone(),
			version: self.version(workspace)?,
			source: context.source,
			manifest_path: self.path.clone(),
			authors: self.field(workspace, &package.authors, "authors")?.unwrap_or_default(),
			description: self.field(workspace, &package.description, "description")?,
			homepage: self.field(workspace, &package.homepage, "homepage")?,
			repository: self.field(workspace, &package.repository, "repository")?,
			license: self.field(workspace, &package.license, "license")?,
			license_file,
			readme,
			rust_version: self.field(workspace, &package.rust_version, "rust-version")?,
			links: package.links.as_ref().map(|links| links.get_ref().clone()),
			targets: self.targets(package, edition)?,
			features,
			dependencies,
		})
	}

	/// One declaration, merged with `[workspace.dependencies]` when it inherits.
	fn declaration(
		&self,
		key: &str,
		spanned: &Spanned<TomlDep>,
		workspace: Option<&Manifest>,
		sources: &Sources,
		kind: DependencyKind,
		target: Option<Platform>,
	) -> Result<Dependency> {
		let error = |message: String| self.error(spanned.span(), message);
		let mut detail = match spanned.get_ref() {
			TomlDep::Simple(version) => DetailedDep {
				version: Some(version.clone()),
				..DetailedDep::default()
			},
			TomlDep::Detailed(detail) => (**detail).clone(),
		};
		let mut base = self.dir().to_owned();
		if detail.workspace == Some(true) {
			let DetailedDep {
				workspace: _,
				features,
				optional,
				default_features,
				public,
				version: None,
				path: None,
				git: None,
				branch: None,
				tag: None,
				rev: None,
				registry: None,
				registry_index: None,
				package: None,
				artifact: None,
				lib: None,
				target: None,
				base: None,
			} = detail
			else {
				return Err(error(format!(
					"`{key}` cannot override a dependency source or artifact with `workspace = true`"
				)));
			};
			let root = workspace
				.and_then(|w| w.toml.workspace.as_ref().map(|t| (w, t)))
				.ok_or_else(|| error(format!("`{key}` inherits from a workspace this package is not in")))?;
			let inherited = root
				.1
				.dependencies
				.as_ref()
				.and_then(|deps| deps.get(key))
				.ok_or_else(|| error(format!("`[workspace.dependencies]` has no `{key}`")))?;
			let mut merged = match inherited.get_ref() {
				TomlDep::Simple(version) => DetailedDep {
					version: Some(version.clone()),
					..DetailedDep::default()
				},
				TomlDep::Detailed(detail) => (**detail).clone(),
			};
			if merged.optional.is_some() {
				return Err(root.0.error(
					inherited.span(),
					"`[workspace.dependencies]` entries cannot be optional",
				));
			}
			if self.edition(workspace)? >= 2024 {
				merged.default_features = default_features.or(merged.default_features);
			} else if default_features == Some(true) && merged.default_features == Some(false) {
				merged.default_features = Some(true);
			}
			merged.features = match (merged.features, features) {
				(Some(mut own), Some(more)) => {
					own.extend(more);
					Some(own)
				}
				(own, more) => own.or(more),
			};
			merged.optional = optional;
			merged.public = public;
			detail = merged;
			base = root.0.dir().to_owned();
		} else if detail.workspace == Some(false) {
			return Err(error("`workspace = false` is not a valid dependency".into()));
		}
		let _ = detail.public;
		// Cargo resolves the registry even where a path or git source wins locally.
		let registry = match (&detail.registry, &detail.registry_index) {
			(Some(_), Some(_)) => return Err(error(format!("`{key}` names both `registry` and `registry-index`"))),
			(Some(name), None) => Some(
				sources
					.registry(name)
					.map_err(|e| error(format!("{e:#}")))?
					.ok_or_else(|| error(format!("no `registries.{name}.index` is configured")))?,
			),
			(None, Some(index)) => Some(SourceId::registry(index).map_err(|e| error(format!("{e:#}")))?),
			(None, None) => None,
		};
		if detail.artifact.is_some() || detail.lib.is_some() || detail.target.is_some() {
			return Err(error("vango does not support unstable artifact dependencies".into()));
		}
		if detail.base.is_some() {
			return Err(error("vango does not support unstable path bases".into()));
		}
		let source = match (&detail.path, &detail.git) {
			(Some(_), Some(_)) => return Err(error(format!("`{key}` names both a path and a git repository"))),
			(Some(path), None) => DeclaredSource::Path(normalize(&base.join(path))),
			(None, Some(url)) => {
				let reference = match (&detail.branch, &detail.tag, &detail.rev) {
					(None, None, None) => None,
					(Some(branch), None, None) => Some(GitReference::Branch(branch.clone())),
					(None, Some(tag), None) => Some(GitReference::Tag(tag.clone())),
					(None, None, Some(rev)) => Some(GitReference::Rev(rev.clone())),
					_ => {
						return Err(error(format!(
							"`{key}` names more than one of `branch`, `tag`, and `rev`"
						)));
					}
				};
				DeclaredSource::Git {
					url: url.clone(),
					reference,
					precise: None,
				}
			}
			(None, None) => {
				if detail.branch.is_some() || detail.tag.is_some() || detail.rev.is_some() {
					return Err(error(format!("`{key}` names a git reference without `git`")));
				}
				if detail.version.is_none() {
					return Err(error(format!("`{key}` names no version, path, or git repository")));
				}
				DeclaredSource::Registry(registry.unwrap_or_else(SourceId::crates_io))
			}
		};
		let req = match &detail.version {
			Some(version) => VersionReq::parse(version)
				.map_err(|e| error(format!("invalid version requirement `{version}`: {e}")))?,
			None => VersionReq::STAR,
		};
		Ok(Dependency {
			name: detail.package.clone().unwrap_or_else(|| key.to_owned()),
			rename: detail.package.is_some().then(|| key.to_owned()),
			source,
			req,
			kind,
			target,
			optional: detail.optional.unwrap_or(false),
			uses_default_features: detail.default_features.unwrap_or(true),
			features: detail.features.unwrap_or_default(),
			resolved: None,
		})
	}

	/// Targets in Cargo's order: the library, binaries, examples, tests, benches, then the build script.
	fn targets(&self, package: &TomlPackage, edition: u32) -> Result<Vec<Target>> {
		let root = self.dir();
		let edition_name = edition.to_string();
		let mut targets = Vec::new();
		if let Some(lib) = self.lib(package, edition)? {
			targets.push(lib);
		}
		let has_lib = !targets.is_empty();
		let kinds: [TargetSet<'_>; 4] = [
			("bin", &self.toml.bin, package.autobins, {
				let mut inferred = Vec::new();
				if root.join("src/main.rs").exists() {
					inferred.push((package.name.clone(), PathBuf::from("src/main.rs")));
				}
				inferred.extend(infer_directory(root, Path::new("src/bin")));
				inferred
			}),
			(
				"example",
				&self.toml.example,
				package.autoexamples,
				infer_directory(root, Path::new("examples")),
			),
			(
				"test",
				&self.toml.test,
				package.autotests,
				infer_directory(root, Path::new("tests")),
			),
			(
				"bench",
				&self.toml.bench,
				package.autobenches,
				infer_directory(root, Path::new("benches")),
			),
		];
		for (kind, explicit, autodiscover, inferred) in kinds {
			let normalized =
				autodiscover == Some(false) && explicit.iter().flatten().all(|t| t.name.is_some() && t.path.is_some());
			let list = if normalized {
				explicit.clone().unwrap_or_default()
			} else {
				let mut list = with_inferred(explicit.as_ref(), &inferred, root, autodiscover, edition);
				for target in &mut list {
					if target.path.is_none() {
						let name = target_name(target, kind)?;
						let matching: Vec<&PathBuf> =
							inferred.iter().filter(|(n, _)| n == name).map(|(_, p)| p).collect();
						let legacy = || {
							(edition == 2015)
								.then(|| legacy_path(root, kind, name, has_lib))
								.flatten()
						};
						let path = match (matching.as_slice(), legacy()) {
							([one], _) => (*one).clone(),
							(_, Some(legacy)) => legacy,
							([], None) => bail!("{}: can't find `{name}` {kind}; set its `path`", self.path.display()),
							(_, None) => bail!(
								"{}: cannot infer the path of `{name}` {kind}, several files match",
								self.path.display()
							),
						};
						target.path = Some(path.to_string_lossy().into_owned());
					}
				}
				list
			};
			let mut names = BTreeSet::new();
			for toml in &list {
				let name = target_name(toml, kind)?;
				if !names.insert(name) {
					bail!("{}: found duplicate {kind} name {name}", self.path.display());
				}
				if toml.proc_macro == Some(true) {
					bail!("{}: {kind} target `{name}` cannot be a proc macro", self.path.display());
				}
				let (target_kind, crate_types, test, doctest) = match kind {
					"bin" => {
						if toml.crate_type.as_ref().is_some_and(|t| !t.is_empty()) {
							bail!("{}: binary `{name}` cannot set crate types", self.path.display());
						}
						(vec![TargetKind::Bin], vec![CrateType::Bin], true, false)
					}
					"example" => {
						let types = match &toml.crate_type {
							Some(types) => crate_types(self, types)?,
							None => vec![CrateType::Bin],
						};
						(vec![TargetKind::Example], types, false, false)
					}
					"test" => (vec![TargetKind::Test], vec![CrateType::Bin], true, false),
					_ => (vec![TargetKind::Bench], vec![CrateType::Bin], false, false),
				};
				targets.push(self.target(toml, name, target_kind, crate_types, test, doctest, &edition_name)?);
			}
		}
		if targets.is_empty() {
			bail!(
				"{}: no targets specified in the manifest; either src/lib.rs, src/main.rs, a [lib] section, or [[bin]] section must be present",
				self.path.display()
			);
		}
		let build = match package.build.as_ref().map(Spanned::get_ref) {
			None => root.join("build.rs").is_file().then(|| "build.rs".to_owned()),
			Some(Value::Boolean(false)) => None,
			Some(Value::Boolean(true)) => Some("build.rs".into()),
			Some(Value::String(path)) => Some(path.clone()),
			Some(_) => bail!("{}: `package.build` must be a path or a boolean", self.path.display()),
		};
		if let Some(build) = build {
			let path = normalize(Path::new(&build));
			let stem = path
				.file_stem()
				.with_context(|| format!("{}: invalid `package.build`", self.path.display()))?;
			targets.push(Target {
				name: format!("build-script-{}", stem.to_string_lossy()),
				kind: vec![TargetKind::CustomBuild],
				crate_types: vec![CrateType::Bin],
				// Cargo joins the normalized relative path, keeping a leading `..`.
				src_path: root.join(path),
				edition: edition_name,
				required_features: Vec::new(),
				test: false,
				bench: false,
				doctest: false,
				doc: false,
				harness: true,
			});
		}
		Ok(targets)
	}

	fn lib(&self, package: &TomlPackage, edition: u32) -> Result<Option<Target>> {
		let root = self.dir();
		let inferred = root.join("src/lib.rs").exists().then(|| PathBuf::from("src/lib.rs"));
		let normalized = package.autolib == Some(false)
			&& self
				.toml
				.lib
				.as_ref()
				.is_none_or(|lib| lib.name.is_some() && lib.path.is_some());
		let mut lib = match (&self.toml.lib, normalized) {
			(lib, true) => match lib {
				Some(lib) => lib.clone(),
				None => return Ok(None),
			},
			(Some(lib), false) => lib.clone(),
			(None, false) => match &inferred {
				Some(path) => TomlTarget {
					path: Some(path.to_string_lossy().into_owned()),
					..TomlTarget::default()
				},
				None => return Ok(None),
			},
		};
		let name = lib.name.get_or_insert_with(|| package.name.replace('-', "_")).clone();
		if name.contains('-') {
			bail!(
				"{}: library target names cannot contain hyphens: {name}",
				self.path.display()
			);
		}
		if lib.path.is_none() {
			let legacy = PathBuf::from(format!("src/{name}.rs"));
			lib.path = Some(match inferred {
				Some(path) => path.to_string_lossy().into_owned(),
				None if edition == 2015 && root.join(&legacy).exists() => legacy.to_string_lossy().into_owned(),
				None => bail!(
					"{}: can't find library `{name}`; add `src/lib.rs` or set `lib.path`",
					self.path.display()
				),
			});
		}
		let types = match (&lib.crate_type, lib.proc_macro) {
			(Some(types), _) if types.iter().any(|t| t == "dylib") && types.iter().any(|t| t == "cdylib") => {
				bail!(
					"{}: library `{name}` cannot be both `dylib` and `cdylib`",
					self.path.display()
				)
			}
			(Some(types), _) if types.iter().any(|t| t == "proc-macro") => {
				if types.len() > 1 {
					bail!(
						"{}: cannot mix `proc-macro` with other crate types",
						self.path.display()
					);
				}
				vec![CrateType::ProcMacro]
			}
			(Some(types), _) => crate_types(self, types)?,
			(None, Some(true)) => vec![CrateType::ProcMacro],
			(None, _) => vec![CrateType::Lib],
		};
		let kinds = types.iter().map(|t| t.lib_kind()).collect();
		let mut target = self.target(&lib, &name, kinds, types, true, true, &edition.to_string())?;
		// Only a library rustdoc can link has doctests, as `cargo metadata` reports them.
		target.doctest &= target
			.crate_types
			.iter()
			.any(|t| matches!(t, CrateType::Lib | CrateType::RLib | CrateType::ProcMacro));
		Ok(Some(target))
	}

	#[expect(
		clippy::too_many_arguments,
		reason = "one call per target kind, each naming its defaults"
	)]
	fn target(
		&self,
		toml: &TomlTarget,
		name: &str,
		kind: Vec<TargetKind>,
		crate_types: Vec<CrateType>,
		test: bool,
		doctest: bool,
		edition: &str,
	) -> Result<Target> {
		if toml.plugin.is_some() {
			bail!("{}: target `{name}` sets the removed `plugin` key", self.path.display());
		}
		let doc = toml.doc.unwrap_or_else(|| {
			!kind
				.iter()
				.any(|k| matches!(k, TargetKind::Example | TargetKind::Test | TargetKind::Bench))
		});
		let path = toml.path.as_deref().expect("paths are inferred first");
		Ok(Target {
			name: name.to_owned(),
			bench: toml
				.bench
				.unwrap_or(!kind.contains(&TargetKind::Example) && !kind.contains(&TargetKind::Test)),
			kind,
			crate_types,
			src_path: self.dir().join(normalize(Path::new(path))),
			edition: match &toml.edition {
				Some(edition) => edition.clone(),
				None => edition.to_owned(),
			},
			required_features: toml.required_features.clone().unwrap_or_default(),
			test: toml.test.unwrap_or(test),
			doctest: toml.doctest.unwrap_or(doctest),
			doc,
			harness: toml.harness.unwrap_or(true),
		})
	}
}

/// A target kind's name, explicit targets, `auto*` flag, and inferred `(name, path)`s.
type TargetSet<'a> = (
	&'a str,
	&'a Option<Vec<TomlTarget>>,
	Option<bool>,
	Vec<(String, PathBuf)>,
);

/// A `[patch]` entry.
pub struct Patch {
	/// The canonical URL of the source it patches.
	pub patched: url::Url,
	pub name: String,
	pub replacement: DeclaredSource,
	pub span: Range<usize>,
}

fn crate_types(manifest: &Manifest, types: &[String]) -> Result<Vec<CrateType>> {
	types
		.iter()
		.map(|t| CrateType::parse(t).with_context(|| format!("{}: unknown crate type `{t}`", manifest.path.display())))
		.collect()
}

fn target_name<'a>(target: &'a TomlTarget, kind: &str) -> Result<&'a str> {
	match target.name.as_deref() {
		Some(name) if !name.trim().is_empty() => Ok(name),
		Some(_) => bail!("{kind} target names cannot be empty"),
		None => bail!("{kind} target needs a name"),
	}
}

/// Explicit targets plus inferred ones whose name and path no explicit target takes, sorted by
/// name as Cargo sorts them.
fn with_inferred(
	explicit: Option<&Vec<TomlTarget>>,
	inferred: &[(String, PathBuf)],
	root: &Path,
	autodiscover: Option<bool>,
	edition: u32,
) -> Vec<TomlTarget> {
	let inferred_targets = inferred.iter().map(|(name, path)| TomlTarget {
		name: Some(name.clone()),
		path: Some(path.to_string_lossy().into_owned()),
		..TomlTarget::default()
	});
	let mut list: Vec<TomlTarget> = match explicit {
		None if autodiscover == Some(false) => Vec::new(),
		None => inferred_targets.collect(),
		Some(explicit) => {
			let path = |t: &TomlTarget| t.path.as_ref().map(|p| root.join(p));
			let names: BTreeSet<_> = explicit.iter().map(|t| t.name.clone()).collect();
			let paths: Vec<_> = explicit.iter().map(path).collect();
			let rest: Vec<TomlTarget> = inferred_targets
				.filter(|t| !names.contains(&t.name) && !paths.contains(&path(t)))
				.collect();
			let mut list = explicit.clone();
			if autodiscover.unwrap_or(edition != 2015) {
				list.extend(rest);
			}
			list
		}
	};
	list.sort_by(|a, b| a.name.cmp(&b.name));
	list
}

/// `<dir>/*.rs` and `<dir>/*/main.rs`, named by file stem and directory.
fn infer_directory(root: &Path, dir: &Path) -> Vec<(String, PathBuf)> {
	let Ok(entries) = fs::read_dir(root.join(dir)) else {
		return Vec::new();
	};
	let mut out = Vec::new();
	for entry in entries.flatten() {
		let name = entry.file_name();
		let Some(name) = name.to_str() else { continue };
		if name.starts_with('.') {
			continue;
		}
		if entry.file_type().is_ok_and(|t| t.is_dir()) {
			if entry.path().join("main.rs").exists() {
				out.push((name.to_owned(), dir.join(name).join("main.rs")));
			}
		} else if let Some(stem) = name.strip_suffix(".rs") {
			out.push((stem.to_owned(), dir.join(name)));
		}
	}
	out
}

/// Paths edition 2015 accepted for a target named nowhere else.
fn legacy_path(root: &Path, kind: &str, name: &str, has_lib: bool) -> Option<PathBuf> {
	let candidates: Vec<PathBuf> = match kind {
		"bin" => {
			let mut paths = Vec::new();
			if !has_lib {
				paths.push(PathBuf::from(format!("src/{name}.rs")));
			}
			paths.extend([PathBuf::from("src/main.rs"), PathBuf::from("src/bin/main.rs")]);
			paths
		}
		"bench" if name == "bench" => vec![PathBuf::from("src/bench.rs")],
		_ => Vec::new(),
	};
	candidates.into_iter().find(|p| root.join(p).exists())
}

/// `path` relative to `base`, as Cargo re-roots an inherited path.
fn relative(path: &Path, base: &Path) -> String {
	let path: Vec<_> = path.components().collect();
	let base: Vec<_> = base.components().collect();
	let common = path.iter().zip(&base).take_while(|(a, b)| a == b).count();
	let mut out = PathBuf::new();
	for _ in common..base.len() {
		out.push("..");
	}
	for component in &path[common..] {
		out.push(component);
	}
	out.to_string_lossy().into_owned()
}
