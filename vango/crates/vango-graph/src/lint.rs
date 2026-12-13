//! `vango lint`: one pass over a workspace's manifests, `Cargo.lock`, and the sources its targets
//! load, checking manifest order as `cargo sort --no-format` does, unused and misplaced
//! dependencies as `cargo shear` does, and the workspace's path and publish boundaries. `--fix`
//! removes unused dependencies, moves misplaced ones, and sorts, writing each manifest once.

use std::{
	collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
	env, fmt, fs,
	path::{Path, PathBuf},
	rc::Rc,
	str::FromStr,
};

use anyhow::{Context, Result};
use cargo_platform::Platform;
use semver::{Op, VersionReq};
use toml_edit::{DocumentMut, Item, TableLike};

use crate::{
	discover::{Location, Roots},
	lock::Lock,
	manifest::{Manifest, Normalize, Publish, normalize},
	package::{DeclaredSource, Dependency, DependencyKind, GitReference, Package, PackageId, TargetKind},
	source::{Directory, Origin, SourceId, Sources},
};

mod scan;
mod sort;

/// The line `cargo hakari` opens its generated section with, which marks a workspace-hack crate:
/// it declares dependencies only to unify their features, in an order `cargo hakari` owns.
const HAKARI: &str = "### BEGIN HAKARI SECTION";

/// One finding, at a manifest's line and column.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Diagnostic {
	pub path: PathBuf,
	pub line: usize,
	pub column: usize,
	pub kind: Kind,
}

impl fmt::Display for Diagnostic {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(
			f,
			"{}:{}:{}: {}",
			self.path.display(),
			self.line,
			self.column,
			self.kind
		)
	}
}

/// What a [`Diagnostic`] found.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum Kind {
	/// The manifest is not in `cargo sort`'s order. `--fix` sorts it.
	Unsorted,
	/// No target names the dependency. `--fix` removes it.
	Unused { key: String },
	/// Only tests, benches, and examples name this normal dependency. `--fix` moves it to
	/// `[dev-dependencies]`.
	Misplaced { key: String },
	/// No member inherits this `[workspace.dependencies]` entry. `--fix` removes it.
	UnusedWorkspace { key: String },
	/// A path dependency's directory holds no `Cargo.toml`.
	MissingPath { key: String, path: PathBuf },
	/// A path dependency's package has another name than the declaration names.
	WrongName { key: String, found: String },
	/// A publishable package depends on one that never publishes.
	Unpublished { key: String },
	/// A registry dependency whose requirement the same workspace's member of that name satisfies:
	/// Cargo builds the published copy, not the member.
	VersionOnly { key: String },
	/// Another `[workspace.dependencies]` entry declares the same package on the same
	/// semver-compatible line, which Cargo unifies into one.
	Conflicting { key: String, other: String },
}

impl Kind {
	/// Whether `--fix` repairs it.
	pub fn fixable(&self) -> bool {
		matches!(
			self,
			Self::Unsorted | Self::Unused { .. } | Self::Misplaced { .. } | Self::UnusedWorkspace { .. }
		)
	}
}

impl fmt::Display for Kind {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Unsorted => write!(f, "this manifest is not sorted as `cargo sort` orders it"),
			Self::Unused { key } => write!(f, "no target uses dependency `{key}`"),
			Self::Misplaced { key } => {
				write!(
					f,
					"only tests, benches, and examples use `{key}`: make it a dev-dependency"
				)
			}
			Self::UnusedWorkspace { key } => write!(f, "no member inherits `[workspace.dependencies]` `{key}`"),
			Self::MissingPath { key, path } => {
				write!(f, "`{key}`'s path {} holds no `Cargo.toml`", path.display())
			}
			Self::WrongName { key, found } => write!(f, "`{key}`'s path holds package `{found}`"),
			Self::Unpublished { key } => {
				write!(f, "this package publishes, but `{key}` sets `publish = false`")
			}
			Self::VersionOnly { key } => write!(
				f,
				"`{key}` names a version this workspace's own member has: depend on it by `path`"
			),
			Self::Conflicting { key, other } => {
				write!(
					f,
					"`{key}` and `{other}` declare the same package on one semver-compatible line"
				)
			}
		}
	}
}

/// What a run found, and in `--fix` mode, what it repaired.
#[derive(Debug, Default)]
pub struct Report {
	/// What remains: in `--fix` mode, only what it cannot repair.
	pub diagnostics: Vec<Diagnostic>,
	/// What `--fix` repaired.
	pub fixed: Vec<Diagnostic>,
}

/// `CARGO_HOME`, where Cargo unpacks registry packages: the variable, else `~/.cargo`.
pub fn cargo_home() -> Option<PathBuf> {
	env::var_os("CARGO_HOME")
		.filter(|home| !home.is_empty())
		.map(PathBuf::from)
		.or_else(|| env::home_dir().map(|home| home.join(".cargo")))
}

/// Lint the workspace of each directory's `Cargo.toml`, repairing what it can when `fix` is set,
/// reading registry packages' library names under `cargo_home` and naming registries as `sources`
/// configures them.
pub fn lint(dirs: &[PathBuf], fix: bool, cargo_home: Option<&Path>, sources: &Sources) -> Result<Report> {
	let cwd = env::current_dir().context("reading the current directory")?;
	let mut report = Report::default();
	let check = |dir: &Path| {
		Workspace::load(dir, cargo_home, sources)
			.and_then(Workspace::lint)
			.with_context(|| format!("linting the workspace of {}", dir.display()))
	};
	for dir in dirs {
		let dir = normalize(&cwd.join(dir));
		let mut found = check(&dir)?;
		if fix && found.values().flatten().any(|f| f.kind.fixable()) {
			for (path, findings) in &found {
				if findings.iter().any(|f| f.kind.fixable()) {
					let applied = apply(path, findings)?;
					report.fixed.extend(diagnostics(path, applied));
				}
			}
			// What remains, read afresh, since one repair can remove what another finding names.
			found = check(&dir)?;
		}
		for (path, findings) in &found {
			report.diagnostics.extend(diagnostics(path, findings));
		}
	}
	report.diagnostics.sort();
	report.diagnostics.dedup();
	report.fixed.sort();
	report.fixed.dedup();
	Ok(report)
}

/// `findings` in the manifest at `path`, as diagnostics.
fn diagnostics<'a>(
	path: &'a Path,
	findings: impl IntoIterator<Item = &'a Finding> + 'a,
) -> impl Iterator<Item = Diagnostic> + 'a {
	findings.into_iter().map(move |finding| Diagnostic {
		path: path.to_owned(),
		line: finding.line,
		column: finding.column,
		kind: finding.kind.clone(),
	})
}

/// Run [`lint`], printing each diagnostic and each repair with its path relative to the current
/// directory, and return whether nothing remains to fix.
pub fn run(dirs: &[PathBuf], fix: bool, sources: &Sources) -> Result<bool> {
	let report = lint(dirs, fix, cargo_home().as_deref(), sources)?;
	let cwd = env::current_dir().context("reading the current directory")?;
	let relative = |diagnostic: &Diagnostic| Diagnostic {
		path: diagnostic
			.path
			.strip_prefix(&cwd)
			.unwrap_or(&diagnostic.path)
			.to_owned(),
		..diagnostic.clone()
	};
	for fixed in &report.fixed {
		eprintln!("fixed {}", relative(fixed));
	}
	for diagnostic in &report.diagnostics {
		println!("{}", relative(diagnostic));
	}
	if !fix && report.diagnostics.iter().any(|d| d.kind.fixable()) {
		eprintln!("`vango lint --fix` repairs the sorting, unused, and misplaced dependencies above");
	}
	Ok(report.diagnostics.is_empty())
}

/// A finding before it is placed in its manifest, and how `--fix` edits for it.
#[derive(Debug)]
struct Finding {
	line: usize,
	column: usize,
	kind: Kind,
	/// The dependency table that declares it, for the fixes that edit one.
	table: Option<TablePath>,
}

/// Where a dependency table sits: `[<kind>]`, `[target.<platform>.<kind>]`, or
/// `[workspace.dependencies]`.
#[derive(Clone, Debug, Eq, PartialEq)]
enum TablePath {
	Package { platform: Option<String>, name: String },
	Workspace,
}

/// A manifest's text and the declarations it makes, with their places.
struct Text {
	text: String,
	/// Every dependency declaration: its table, its key, where it is, and whether it inherits.
	entries: Vec<Entry>,
	/// `[package.metadata.cargo-shear] ignored`, as crate names.
	ignored: BTreeSet<String>,
}

struct Entry {
	table: TablePath,
	kind: DependencyKind,
	platform: Option<Platform>,
	key: String,
	line: usize,
	column: usize,
	inherits: bool,
}

impl Text {
	fn read(path: &Path) -> Result<Self> {
		let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
		let doc = toml_edit::Document::parse(text.clone()).with_context(|| format!("parsing {}", path.display()))?;
		let place = |span: Option<std::ops::Range<usize>>| location(&text, span.map_or(0, |s| s.start));
		let mut entries = Vec::new();
		let mut tables: Vec<(TablePath, DependencyKind, Option<Platform>, &dyn TableLike)> = Vec::new();
		let kinds = [
			("dependencies", DependencyKind::Normal),
			("dev-dependencies", DependencyKind::Development),
			("dev_dependencies", DependencyKind::Development),
			("build-dependencies", DependencyKind::Build),
			("build_dependencies", DependencyKind::Build),
		];
		for (name, kind) in kinds {
			if let Some(table) = doc.get(name).and_then(Item::as_table_like) {
				let path = TablePath::Package {
					platform: None,
					name: name.to_owned(),
				};
				tables.push((path, kind, None, table));
			}
		}
		for (platform, item) in doc
			.get("target")
			.and_then(Item::as_table_like)
			.into_iter()
			.flat_map(|t| t.iter())
		{
			let parsed = Platform::from_str(platform)
				.with_context(|| format!("{}: invalid platform `{platform}`", path.display()))?;
			for (name, kind) in kinds {
				if let Some(table) = item.get(name).and_then(Item::as_table_like) {
					let path = TablePath::Package {
						platform: Some(platform.to_owned()),
						name: name.to_owned(),
					};
					tables.push((path, kind, Some(parsed.clone()), table));
				}
			}
		}
		if let Some(table) = doc
			.get("workspace")
			.and_then(|w| w.get("dependencies"))
			.and_then(Item::as_table_like)
		{
			tables.push((TablePath::Workspace, DependencyKind::Normal, None, table));
		}
		for (table_path, kind, platform, table) in tables {
			for (key, item) in table.iter() {
				let (key_ref, _) = table.get_key_value(key).expect("iterated key");
				let (line, column) = place(key_ref.span().or_else(|| item.span()));
				let inherits = item
					.as_table_like()
					.and_then(|t| t.get("workspace"))
					.and_then(Item::as_bool)
					== Some(true);
				entries.push(Entry {
					table: table_path.clone(),
					kind,
					platform: platform.clone(),
					key: key.to_owned(),
					line,
					column,
					inherits,
				});
			}
		}
		let ignored = |item: Option<&Item>| -> BTreeSet<String> {
			item.and_then(|m| m.get("cargo-shear"))
				.and_then(|s| s.get("ignored"))
				.and_then(Item::as_array)
				.into_iter()
				.flatten()
				.filter_map(|v| v.as_str())
				.map(|name| name.replace('-', "_"))
				.collect()
		};
		let mut names = ignored(doc.get("package").and_then(|p| p.get("metadata")));
		names.extend(ignored(doc.get("workspace").and_then(|p| p.get("metadata"))));
		drop(doc);
		Ok(Self {
			text,
			entries,
			ignored: names,
		})
	}
}

/// The 1-based line and column of byte `offset` in `text`.
fn location(text: &str, offset: usize) -> (usize, usize) {
	let before = text.get(..offset).unwrap_or(text);
	let line = before.matches('\n').count() + 1;
	let column = before.len() - before.rfind('\n').map_or(0, |i| i + 1) + 1;
	(line, column)
}

/// One `[workspace.dependencies]` entry.
struct WorkspaceDep {
	key: String,
	/// The package it names: `package`, else the key.
	package: String,
	source: DeclaredSource,
	req: Option<VersionReq>,
	line: usize,
	column: usize,
}

/// A member: its manifest, its normalized package, and its text.
struct Member {
	package: Package,
	text: Text,
	hakari: bool,
}

/// A workspace as the linter reads it: its root, its members, and its lock when it has one.
struct Workspace<'a> {
	roots: Roots,
	root: Rc<Manifest>,
	/// The root's text, `None` when the root is also a member, which holds it.
	root_text: Option<Text>,
	members: Vec<Member>,
	/// `Cargo.lock`, read only when a finding needs it: most runs never do.
	lock: std::cell::OnceCell<Option<Lock>>,
	lock_path: PathBuf,
	cargo_home: Option<PathBuf>,
	/// The configured registries a declaration may name.
	sources: &'a Sources,
}

impl<'a> Workspace<'a> {
	fn load(dir: &Path, cargo_home: Option<&Path>, sources: &'a Sources) -> Result<Self> {
		let mut roots = Roots::default();
		let location = Location::find(&mut roots, Some(Path::new("Cargo.toml")), dir)?;
		let root = roots.manifest(&location.root)?;
		let inherit = root.workspace().is_some().then_some(&*root);
		let mut members = Vec::new();
		let paths = roots.members(&location)?;
		for path in &paths {
			let manifest = roots.manifest(path)?;
			if manifest.package_name().is_none() {
				continue;
			}
			let package = manifest.package(Normalize {
				id: PackageId {
					repr: path.display().to_string(),
				},
				source: None,
				workspace: inherit,
				sources,
			})?;
			let text = Text::read(path)?;
			members.push(Member {
				hakari: text.text.contains(HAKARI),
				package,
				text,
			});
		}
		let root_text = if members.iter().any(|m| m.package.manifest_path == location.root) {
			None
		} else {
			Some(Text::read(&location.root)?)
		};
		let lock_path = location.dir().join("Cargo.lock");
		Ok(Self {
			roots,
			root,
			root_text,
			members,
			lock: std::cell::OnceCell::new(),
			lock_path,
			cargo_home: cargo_home.map(Path::to_owned),
			sources,
		})
	}

	/// Every finding, by manifest.
	fn lint(mut self) -> Result<BTreeMap<PathBuf, Vec<Finding>>> {
		let mut found: BTreeMap<PathBuf, Vec<Finding>> = BTreeMap::new();
		let root_path = self.root.path.clone();
		let root_text = match &self.root_text {
			Some(text) => text,
			None => {
				&self
					.members
					.iter()
					.find(|m| m.package.manifest_path == root_path)
					.context("the root is a member")?
					.text
			}
		};
		let workspace_ignored = root_text.ignored.clone();
		let workspace_entries = self.workspace_dependencies(root_text)?;
		let member_versions: HashMap<String, semver::Version> = self
			.members
			.iter()
			.map(|m| (m.package.name.clone(), m.package.version.clone()))
			.collect();
		let hakari_names: HashSet<String> = self
			.members
			.iter()
			.filter(|m| m.hakari)
			.map(|m| m.package.name.clone())
			.collect();
		let roots: Vec<PathBuf> = self
			.members
			.iter()
			.filter(|m| !m.hakari)
			.flat_map(|m| m.package.targets.iter().map(|t| t.src_path.clone()))
			.collect();
		let imports = scan::imports(&roots)?;
		// `[workspace.dependencies]` keys a used declaration inherits.
		let mut inherited: HashSet<String> = HashSet::new();
		for index in 0..self.members.len() {
			let member = &self.members[index];
			let path = member.package.manifest_path.clone();
			let mut findings = Vec::new();
			if !member.hakari {
				findings.extend(sorted(&path, &member.text.text)?);
			}
			let unused = if member.hakari {
				Vec::new()
			} else {
				self.unused(index, &imports, &workspace_ignored, &hakari_names)?
			};
			let member = &self.members[index];
			// A misplaced declaration moves to dev-dependencies and still inherits.
			for entry in &member.text.entries {
				if entry.inherits
					&& !unused.iter().any(|f| {
						matches!(f.kind, Kind::Unused { .. })
							&& f.table.as_ref() == Some(&entry.table)
							&& key_of(f) == entry.key
					}) {
					inherited.insert(entry.key.clone());
				}
			}
			findings.extend(unused);
			if !self.members[index].hakari {
				findings.extend(self.boundaries(index, &member_versions)?);
			}
			found.entry(path).or_default().extend(findings);
		}
		let mut root_findings = Vec::new();
		if let Some(text) = &self.root_text {
			root_findings.extend(sorted(&root_path, &text.text)?);
		}
		for dep in &workspace_entries {
			if !inherited.contains(&dep.key) && !workspace_ignored.contains(&dep.key.replace('-', "_")) {
				root_findings.push(Finding {
					line: dep.line,
					column: dep.column,
					kind: Kind::UnusedWorkspace { key: dep.key.clone() },
					table: Some(TablePath::Workspace),
				});
			}
		}
		for (i, dep) in workspace_entries.iter().enumerate() {
			let other = workspace_entries[..i].iter().find(|other| {
				other.package == dep.package
					&& other.source == dep.source
					&& match (&other.req, &dep.req) {
						(Some(a), Some(b)) => same_line(a, b),
						_ => true,
					}
			});
			if let Some(other) = other {
				root_findings.push(Finding {
					line: dep.line,
					column: dep.column,
					kind: Kind::Conflicting {
						key: dep.key.clone(),
						other: other.key.clone(),
					},
					table: Some(TablePath::Workspace),
				});
			}
		}
		found.entry(root_path).or_default().extend(root_findings);
		Ok(found)
	}

	/// `[workspace.dependencies]`.
	fn workspace_dependencies(&self, root_text: &Text) -> Result<Vec<WorkspaceDep>> {
		let doc: DocumentMut = root_text.text.parse()?;
		let mut out = Vec::new();
		for entry in root_text.entries.iter().filter(|e| e.table == TablePath::Workspace) {
			let item = &doc["workspace"]["dependencies"][&entry.key];
			let get = |key: &str| item.get(key).and_then(Item::as_str).map(str::to_owned);
			let version = match item {
				Item::Value(toml_edit::Value::String(version)) => Some(version.value().clone()),
				_ => get("version"),
			};
			let package = get("package");
			let source = match (get("path"), get("git")) {
				(Some(path), _) => DeclaredSource::Path(normalize(&self.root.dir().join(path))),
				(None, Some(url)) => DeclaredSource::Git {
					url,
					reference: get("branch")
						.map(GitReference::Branch)
						.or_else(|| get("tag").map(GitReference::Tag))
						.or_else(|| get("rev").map(GitReference::Rev)),
					precise: None,
				},
				(None, None) => DeclaredSource::Registry(match (get("registry"), get("registry-index")) {
					(Some(name), _) => self
						.sources
						.registry(&name)?
						.with_context(|| format!("no `registries.{name}.index` is configured"))?,
					(None, Some(index)) => SourceId::registry(&index)?,
					(None, None) => SourceId::crates_io(),
				}),
			};
			let req = version.as_deref().map(VersionReq::parse).transpose().with_context(|| {
				format!(
					"{}:{}:{}: invalid version requirement",
					self.root.path.display(),
					entry.line,
					entry.column
				)
			})?;
			out.push(WorkspaceDep {
				key: entry.key.clone(),
				package: package.unwrap_or_else(|| entry.key.clone()),
				source,
				req,
				line: entry.line,
				column: entry.column,
			});
		}
		Ok(out)
	}

	/// Member `index`'s unused and misplaced dependencies.
	fn unused(
		&mut self,
		index: usize,
		imports: &HashMap<PathBuf, BTreeSet<String>>,
		workspace_ignored: &BTreeSet<String>,
		hakari: &HashSet<String>,
	) -> Result<Vec<Finding>> {
		let mut normal = BTreeSet::new();
		let mut dev = BTreeSet::new();
		let mut build = BTreeSet::new();
		for target in &self.members[index].package.targets {
			let set = if target.kind.contains(&TargetKind::CustomBuild) {
				&mut build
			} else if target
				.kind
				.iter()
				.any(|k| matches!(k, TargetKind::Test | TargetKind::Bench | TargetKind::Example))
			{
				&mut dev
			} else {
				&mut normal
			};
			set.extend(imports[&target.src_path].iter().cloned());
		}
		let all: BTreeSet<&String> = normal.iter().chain(&dev).chain(&build).collect();
		let member = &self.members[index];
		// Keys `[features]` names: `dep:key`, `key/feature`, and `key?/feature`.
		let in_features: HashSet<&str> = member
			.package
			.features
			.values()
			.flatten()
			.filter_map(|value| match value.strip_prefix("dep:") {
				Some(key) => Some(key),
				None => value.split_once('/').map(|(key, _)| key.trim_end_matches('?')),
			})
			.collect();
		let mut findings = Vec::new();
		let entries: Vec<(&Entry, &Dependency)> = member
			.text
			.entries
			.iter()
			.filter(|e| e.table != TablePath::Workspace)
			.map(|entry| Ok((entry, declaration(&member.package, entry)?)))
			.collect::<Result<_>>()?;
		let mut lib_names = HashMap::new();
		for (_, dep) in &entries {
			lib_names.insert(dep.toml_name().to_owned(), import_name(&mut self.roots, dep)?);
		}
		for (entry, dep) in entries {
			if hakari.contains(&dep.name) {
				continue;
			}
			let import = &lib_names[dep.toml_name()];
			let ignored = member.text.ignored.contains(import)
				|| workspace_ignored.contains(import)
				|| member.text.ignored.contains(&entry.key.replace('-', "_"));
			if ignored {
				continue;
			}
			if !all.contains(import) {
				if dep.optional || in_features.contains(entry.key.as_str()) {
					continue;
				}
				// A pin stays whatever its library's name, which only an unpacked copy says.
				if self.pins(dep, &member.package)?
					|| self
						.renamed_lib(dep, &member.package)?
						.is_some_and(|name| all.contains(&name))
				{
					continue;
				}
				findings.push(Finding {
					line: entry.line,
					column: entry.column,
					kind: Kind::Unused { key: entry.key.clone() },
					table: Some(entry.table.clone()),
				});
			} else if entry.kind == DependencyKind::Normal
				&& !dep.optional
				&& !normal.contains(import)
				&& dev.contains(import)
			{
				findings.push(Finding {
					line: entry.line,
					column: entry.column,
					kind: Kind::Misplaced { key: entry.key.clone() },
					table: Some(entry.table.clone()),
				});
			}
		}
		Ok(findings)
	}

	/// Only the locked registry package's manifest can tell us its library's actual name.
	fn renamed_lib(&self, dep: &Dependency, owner: &Package) -> Result<Option<String>> {
		if dep.rename.is_some() || !matches!(dep.source, DeclaredSource::Registry(_)) {
			return Ok(None);
		}
		let (lock, _, entry) = self.resolve(dep, owner)?;
		let entry = &lock.entries[entry];
		let version = &entry.version;
		let source = entry
			.source
			.as_deref()
			.context("locked registry package has no source")?;
		let home = self.cargo_home.as_deref().context("cannot locate Cargo home")?;
		let path = match self.sources.origin(home, source)? {
			Origin::Unpacked(dir) => dir.join(format!("{}-{version}", dep.name)).join("Cargo.toml"),
			Origin::Directory(dir) => Directory::read(&dir)?.manifest(&dep.name, version, entry.checksum.as_deref())?,
			Origin::Git(_) => anyhow::bail!("expected a registry package for {}", dep.name),
		};
		let text = fs::read_to_string(&path).with_context(|| {
			format!(
				"{}: reading {} for the library name of `{}`; run `cargo fetch` to unpack {}-{version}",
				owner.manifest_path.display(),
				path.display(),
				dep.toml_name(),
				dep.name
			)
		})?;
		let table: toml::Table = text
			.parse()
			.with_context(|| format!("{}-{version}'s manifest is not TOML", dep.name))?;
		Ok(table
			.get("lib")
			.and_then(|lib| lib.get("name"))
			.and_then(|name| name.as_str())
			.map(|name| name.replace('-', "_")))
	}

	/// The lock and the entries `owner` and its declaration `dep` resolve to, which a current
	/// `Cargo.lock` always has.
	fn resolve(&self, dep: &Dependency, owner: &Package) -> Result<(&Lock, usize, usize)> {
		let lock = self.lock()?.with_context(|| {
			format!(
				"{}: whether `{}` is used depends on what `Cargo.lock` resolves; generate it",
				owner.manifest_path.display(),
				dep.toml_name()
			)
		})?;
		let (own, entry) = locked(lock, dep, owner).with_context(|| {
			format!(
				"{}: `Cargo.lock` does not resolve `{}`; update it",
				owner.manifest_path.display(),
				dep.toml_name()
			)
		})?;
		Ok((lock, own, entry))
	}

	/// The workspace's `Cargo.lock`, if it has one, read on first use.
	fn lock(&self) -> Result<Option<&Lock>> {
		if let Some(lock) = self.lock.get() {
			return Ok(lock.as_ref());
		}
		let lock = self
			.lock_path
			.is_file()
			.then(|| Lock::read(&self.lock_path))
			.transpose()?;
		Ok(self.lock.get_or_init(|| lock).as_ref())
	}

	/// Whether `dep`, which no target names, pins a package `owner` also reaches through another
	/// dependency, which `Cargo.lock` links from another of `owner`'s dependencies: an exact or
	/// upper-bounded requirement caps its version, and a `features` list turns features on. A
	/// caret or `>=` requirement alone only raises a floor the lock already holds, so it pins
	/// nothing and stays unused.
	fn pins(&self, dep: &Dependency, owner: &Package) -> Result<bool> {
		let bounded = dep
			.req
			.comparators
			.iter()
			.any(|c| matches!(c.op, Op::Exact | Op::Less | Op::LessEq | Op::Tilde));
		if !bounded && dep.features.is_empty() {
			return Ok(false);
		}
		let (lock, own, target) = self.resolve(dep, owner)?;
		let mut seen: HashSet<usize> = HashSet::new();
		let mut queue: VecDeque<usize> = lock.entries[own]
			.dependencies
			.iter()
			.copied()
			.filter(|&index| index != target)
			.collect();
		while let Some(index) = queue.pop_front() {
			if index == target {
				return Ok(true);
			}
			if seen.insert(index) {
				queue.extend(lock.entries[index].dependencies.iter().copied());
			}
		}
		Ok(false)
	}

	/// Member `index`'s path and publish boundaries.
	fn boundaries(&mut self, index: usize, members: &HashMap<String, semver::Version>) -> Result<Vec<Finding>> {
		let mut findings = Vec::new();
		let member = &self.members[index];
		let roots = &mut self.roots;
		let manifest = roots.manifest(&member.package.manifest_path)?;
		let inherit = self.root.workspace().is_some().then_some(&*self.root);
		let publishes = manifest.publish(inherit)? == Publish::Allowed;
		for entry in member.text.entries.iter().filter(|e| e.table != TablePath::Workspace) {
			let dep = declaration(&member.package, entry)?;
			let key = entry.key.clone();
			let mut finding = |kind: Kind| {
				findings.push(Finding {
					line: entry.line,
					column: entry.column,
					kind,
					table: Some(entry.table.clone()),
				});
			};
			match &dep.source {
				DeclaredSource::Path(dir) => {
					let path = dir.join("Cargo.toml");
					if !path.is_file() {
						finding(Kind::MissingPath { key, path: dir.clone() });
						continue;
					}
					let target = roots.manifest(&path)?;
					if target.package_name() != Some(dep.name.as_str()) {
						let found = target.package_name().unwrap_or("no package").to_owned();
						finding(Kind::WrongName { key, found });
						continue;
					}
					// Cargo drops a dev-dependency with no version from what it publishes.
					let published = entry.kind != DependencyKind::Development || dep.req != VersionReq::STAR;
					if publishes && published {
						let root = roots.find(&path, None)?.map(|r| roots.manifest(&r)).transpose()?;
						let root = root.as_deref().filter(|r| r.workspace().is_some());
						if target.publish(root)? == Publish::Never {
							finding(Kind::Unpublished { key });
						}
					}
				}
				DeclaredSource::Registry(_) if members.get(&dep.name).is_some_and(|v| dep.req.matches(v)) => {
					finding(Kind::VersionOnly { key });
				}
				_ => {}
			}
		}
		Ok(findings)
	}
}

/// The declaration `entry` makes in `package`.
fn declaration<'a>(package: &'a Package, entry: &Entry) -> Result<&'a Dependency> {
	package
		.dependencies
		.iter()
		.find(|d| d.kind == entry.kind && d.target == entry.platform && d.toml_name() == entry.key)
		.with_context(|| format!("{}: no declaration of `{}`", package.manifest_path.display(), entry.key))
}

/// The lock entries of `owner` and of the package its declaration `dep` resolves to.
fn locked(lock: &Lock, dep: &Dependency, owner: &Package) -> Option<(usize, usize)> {
	let own = lock.get(&owner.name, &owner.version, None)?;
	let entry = lock.entries[own].dependencies.iter().copied().find(|&index| {
		let entry = &lock.entries[index];
		let unversioned = !matches!(dep.source, DeclaredSource::Registry(_)) && dep.req == VersionReq::STAR;
		entry.name == dep.name && (unversioned || dep.req.matches(&entry.version))
	})?;
	Some((own, entry))
}

/// The crate name `dep`'s dependent imports it by: the key when `package` renames it, else its
/// library's name, which a path dependency's manifest says and others' default to.
fn import_name(roots: &mut Roots, dep: &Dependency) -> Result<String> {
	if let Some(rename) = &dep.rename {
		return Ok(rename.replace('-', "_"));
	}
	if let DeclaredSource::Path(dir) = &dep.source {
		let manifest = dir.join("Cargo.toml");
		if manifest.is_file()
			&& let Some(name) = roots.manifest(&manifest)?.lib_name()
		{
			return Ok(name);
		}
	}
	Ok(dep.name.replace('-', "_"))
}

/// Whether two requirements select the same semver-compatible line: the same major version, or
/// for `0.x`, the same minor.
fn same_line(a: &VersionReq, b: &VersionReq) -> bool {
	let line = |req: &VersionReq| {
		req.comparators
			.first()
			.map(|c| (c.major, if c.major == 0 { c.minor } else { None }))
	};
	line(a).is_some() && line(a) == line(b)
}

/// The key a fixable finding names.
fn key_of(finding: &Finding) -> &str {
	match &finding.kind {
		Kind::Unused { key } | Kind::Misplaced { key } | Kind::UnusedWorkspace { key } => key,
		_ => "",
	}
}

/// Whether the manifest at `path` is in `cargo sort`'s order, and if not, where it first strays.
fn sorted(path: &Path, text: &str) -> Result<Option<Finding>> {
	let normalized = text.replace("\r\n", "\n");
	let mut doc: DocumentMut = normalized
		.parse()
		.with_context(|| format!("parsing {}", path.display()))?;
	sort::sort(&mut doc);
	let output = doc.to_string();
	if output == normalized {
		return Ok(None);
	}
	let line = normalized
		.lines()
		.zip(output.lines())
		.position(|(a, b)| a != b)
		.unwrap_or_else(|| normalized.lines().count().min(output.lines().count()))
		+ 1;
	Ok(Some(Finding {
		line,
		column: 1,
		kind: Kind::Unsorted,
		table: None,
	}))
}

/// Repair `path`'s fixable findings, then sort it, writing it once if anything changed.
fn apply<'a>(path: &Path, findings: &'a [Finding]) -> Result<Vec<&'a Finding>> {
	let original = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
	let crlf = original.contains("\r\n");
	let mut doc: DocumentMut = original
		.replace("\r\n", "\n")
		.parse()
		.with_context(|| format!("parsing {}", path.display()))?;
	// Every sorting finding, which the sort below repairs, and each other repair made.
	let mut applied: Vec<&Finding> = findings.iter().filter(|f| f.kind == Kind::Unsorted).collect();
	for finding in findings {
		let Some(table) = &finding.table else { continue };
		match &finding.kind {
			Kind::Unused { key } | Kind::UnusedWorkspace { key } => {
				if let Some(deps) = table_mut(&mut doc, table)
					&& deps.remove(key).is_some()
				{
					applied.push(finding);
				}
			}
			Kind::Misplaced { key } => {
				let TablePath::Package { platform, .. } = table else {
					continue;
				};
				// Merging two declarations' requirements and features is the author's call, so a
				// key the dev table already has leaves both in place and the finding standing.
				let scope = match platform {
					Some(platform) => doc.get("target").and_then(|t| t.get(platform)),
					None => Some(doc.as_item()),
				};
				let declared = scope.is_some_and(|scope| {
					["dev-dependencies", "dev_dependencies"]
						.iter()
						.any(|name| scope.get(name).and_then(|deps| deps.get(key)).is_some())
				});
				if declared {
					continue;
				}
				let Some(item) = table_mut(&mut doc, table).and_then(|deps| deps.remove(key)) else {
					continue;
				};
				let value = match item {
					Item::Table(table) => Item::Value(toml_edit::Value::InlineTable(table.into_inline_table())),
					other => other,
				};
				let scope = match platform {
					Some(platform) => {
						let targets = doc.entry("target").or_insert(toml_edit::table());
						if let Some(t) = targets.as_table_mut() {
							t.set_implicit(true)
						}
						let target = targets
							.as_table_like_mut()
							.context("`target` is a table")?
							.entry(platform)
							.or_insert(toml_edit::table());
						if let Some(t) = target.as_table_mut() {
							t.set_implicit(true)
						}
						target.as_table_like_mut().context("a `[target]` entry is a table")?
					}
					None => doc.as_table_mut() as &mut dyn TableLike,
				};
				let name = if scope.contains_key("dev_dependencies") {
					"dev_dependencies"
				} else {
					"dev-dependencies"
				};
				let deps = scope.entry(name).or_insert(toml_edit::table());
				deps.as_table_like_mut()
					.with_context(|| format!("{}: `{name}` is not a table", path.display()))?
					.insert(key, value);
				applied.push(finding);
			}
			_ => {}
		}
	}
	remove_empty(&mut doc);
	sort::sort(&mut doc);
	let mut output = doc.to_string();
	if crlf {
		output = output.replace('\n', "\r\n");
	}
	if output != original {
		fs::write(path, output).with_context(|| format!("writing {}", path.display()))?;
	}
	Ok(applied)
}

/// The dependency table `path` names, if the document has it.
fn table_mut<'a>(doc: &'a mut DocumentMut, path: &TablePath) -> Option<&'a mut dyn TableLike> {
	match path {
		TablePath::Workspace => doc.get_mut("workspace")?.get_mut("dependencies")?.as_table_like_mut(),
		TablePath::Package { platform: None, name } => doc.get_mut(name)?.as_table_like_mut(),
		TablePath::Package {
			platform: Some(platform),
			name,
		} => doc
			.get_mut("target")?
			.get_mut(platform)?
			.get_mut(name)?
			.as_table_like_mut(),
	}
}

/// Drop dependency tables a fix emptied, and `[target]` entries left with none.
fn remove_empty(doc: &mut DocumentMut) {
	let names = [
		"dependencies",
		"dev-dependencies",
		"dev_dependencies",
		"build-dependencies",
		"build_dependencies",
	];
	let empty = |table: &mut dyn TableLike| {
		for name in names {
			if table
				.get(name)
				.and_then(Item::as_table_like)
				.is_some_and(TableLike::is_empty)
			{
				table.remove(name);
			}
		}
	};
	empty(doc.as_table_mut());
	if let Some(targets) = doc.get_mut("target").and_then(Item::as_table_like_mut) {
		let keys: Vec<String> = targets.iter().map(|(k, _)| k.to_owned()).collect();
		for key in keys {
			if let Some(target) = targets.get_mut(&key).and_then(Item::as_table_like_mut) {
				empty(target);
				if target.is_empty() {
					targets.remove(&key);
				}
			}
		}
		if targets.is_empty() {
			doc.remove("target");
		}
	}
	if let Some(workspace) = doc.get_mut("workspace").and_then(Item::as_table_like_mut)
		&& workspace
			.get("dependencies")
			.and_then(Item::as_table_like)
			.is_some_and(TableLike::is_empty)
	{
		workspace.remove("dependencies");
	}
}

#[cfg(test)]
mod test;
