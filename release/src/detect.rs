//! Whether a crate's shipped code or manifest changed since its published `.crate`, and
//! which commits since then carry breaking markers or name their pull request.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::{Component, Path};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};

use crate::archive::{Baseline, generated};
use crate::workspace::{Crate, Dep, Target};

/// A commit touching the crate since its baseline.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Commit {
	pub sha: String,
	pub subject: String,
	/// The pull request a squash merge names at the subject's end, as `(#123)`. Its
	/// description's `## Impact` is the downstream step's to fetch, so planning stays offline.
	pub pr: Option<u64>,
	/// Carries `!:` or `BREAKING CHANGE:` and touches what the crate ships.
	pub breaking: bool,
}

/// What changed in one crate since its published version.
#[derive(Debug, Default)]
pub struct Changes {
	/// Shipped code files changed since the baseline, relative to the crate.
	pub files: Vec<String>,
	/// What changed in the published manifest: dependencies, features, or build settings.
	pub manifest: Vec<String>,
	pub commits: Vec<Commit>,
}

impl Changes {
	pub fn changed(&self) -> bool {
		!self.files.is_empty() || !self.manifest.is_empty()
	}

	pub fn breaking(&self) -> bool {
		self.commits.iter().any(|c| c.breaking)
	}
}

/// A manifest field a crate can inherit from the workspace root.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
	/// A `[package]` key, such as `edition` or `rust-version`.
	Package(String),
	/// A dependency, by the key it is declared under.
	Dep(String),
}

/// What a member manifest inherits with `workspace = true`: `[package]` keys and dependency keys.
#[derive(Debug, Default, PartialEq, Eq)]
struct Inherits {
	package: BTreeSet<String>,
	deps: BTreeSet<String>,
}

impl Inherits {
	fn covers(&self, field: &Field) -> bool {
		match field {
			Field::Package(key) => self.package.contains(key),
			Field::Dep(key) => self.deps.contains(key),
		}
	}
}

/// The repository the workspace lives in.
pub struct Repo<'a> {
	/// The git toplevel.
	pub root: &'a Path,
	/// The workspace root.
	pub workspace: &'a Path,
}

/// The git reads every crate's detection shares, each made once for the whole workspace rather
/// than once per crate: crates published from one commit share its diff and history.
pub struct History {
	/// Each `<crate>-v<version>` tag's commit, or none where the tag is missing.
	tags: BTreeMap<String, Option<String>>,
	/// Untracked files no `.gitignore` excludes, under any crate's pathspecs.
	untracked: Vec<String>,
	/// What changed since each baseline commit.
	since: BTreeMap<String, Since>,
}

/// What changed since one baseline commit.
struct Since {
	/// Files the working tree changed since it, under the pathspecs of every crate on it.
	touched: Vec<String>,
	/// `git log` of every commit since it, as [`log_records`] reads.
	log: Vec<u8>,
}

impl History {
	/// The commit `name`'s tag for `version` names.
	fn base(&self, name: &str, version: &Version) -> Result<&str> {
		let tag = tag(name, version);
		self.tags.get(&tag).and_then(Option::as_deref).with_context(|| {
			format!(
				"{name} {version} is on crates.io but tag {tag} is missing: fetch tags, or tag the commit it was published from"
			)
		})
	}
}

/// An object `git cat-file` found.
struct Object {
	id: String,
	kind: String,
	/// Its contents, when asked for.
	data: Vec<u8>,
}

impl Repo<'_> {
	fn git(&self, args: &[&str]) -> Result<String> {
		String::from_utf8(self.git_bytes(args)?).context("git printed non-UTF-8")
	}

	/// `git` output as raw bytes, for listings that may name non-UTF-8 paths.
	fn git_bytes(&self, args: &[&str]) -> Result<Vec<u8>> {
		let output = Command::new("git")
			.arg("-C")
			.arg(self.root)
			// Paths print raw, not quoted and escaped, so a non-ASCII one still matches its crate.
			.args(["-c", "core.quotePath=false"])
			// Every pathspec here is a crate's directory or a file, matched as written, as
			// `matches` does, never as a glob or `:(magic)`.
			.arg("--literal-pathspecs")
			.args(args)
			.output()
			.context("running git")?;
		ensure!(
			output.status.success(),
			"git {} failed:\n{}",
			args.join(" "),
			String::from_utf8_lossy(&output.stderr)
		);
		Ok(output.stdout)
	}

	/// Look up every one of `objects`, such as `rev:path`, in one `git cat-file`, with each
	/// one's contents when `contents` is set; none where it does not resolve, as for a path a
	/// revision lacks or a root commit's parent.
	fn cat_file(&self, objects: &[String], contents: bool) -> Result<Vec<Option<Object>>> {
		let mut input = Vec::new();
		for object in objects {
			ensure!(!object.contains('\n'), "git cannot look up {object:?}");
			input.extend_from_slice(object.as_bytes());
			input.push(b'\n');
		}
		let mut child = Command::new("git")
			.arg("-C")
			.arg(self.root)
			.args(["cat-file", if contents { "--batch" } else { "--batch-check" }])
			.stdin(Stdio::piped())
			.stdout(Stdio::piped())
			.stderr(Stdio::piped())
			.spawn()
			.context("running git cat-file")?;
		let mut stdin = child.stdin.take().expect("stdin is piped");
		// Written alongside the read, so neither side fills a pipe the other waits on.
		let writer = std::thread::spawn(move || stdin.write_all(&input));
		let output = child.wait_with_output().context("running git cat-file")?;
		ensure!(
			output.status.success(),
			"git cat-file failed:\n{}",
			String::from_utf8_lossy(&output.stderr)
		);
		writer
			.join()
			.expect("the git cat-file writer panicked")
			.context("writing to git cat-file")?;
		let mut rest = output.stdout.as_slice();
		let mut found = Vec::with_capacity(objects.len());
		for object in objects {
			let end = rest
				.iter()
				.position(|&b| b == b'\n')
				.context("truncated git cat-file output")?;
			let header = std::str::from_utf8(&rest[..end]).context("git cat-file printed non-UTF-8")?;
			rest = &rest[end + 1..];
			// Git names an object it lacks as asked, or by the ID a name resolved to, as for an
			// object a partial clone never fetched; a submodule's commit is never here either.
			if header.ends_with(" missing") || header.ends_with(" submodule") {
				found.push(None);
				continue;
			}
			let fields: Vec<&str> = header.split(' ').collect();
			let [id, kind, size] = fields[..] else {
				bail!("git cat-file could not look up {object}: {header}");
			};
			let mut data = Vec::new();
			if contents {
				let size: usize = size.parse().context("git cat-file printed a bad size")?;
				ensure!(rest.get(size) == Some(&b'\n'), "truncated git cat-file output");
				data = rest[..size].to_vec();
				rest = &rest[size + 1..];
			}
			found.push(Some(Object {
				id: id.to_string(),
				kind: kind.to_string(),
				data,
			}));
		}
		Ok(found)
	}

	/// A file at `rev`, or none if it did not exist there.
	fn show(&self, rev: &str, path: &str) -> Result<Option<String>> {
		let object = format!("{rev}:{path}");
		let Some(found) = self.cat_file(std::slice::from_ref(&object), true)?.pop().flatten() else {
			return Ok(None);
		};
		ensure!(found.kind == "blob", "{object} is a {}, not a file", found.kind);
		String::from_utf8(found.data)
			.with_context(|| format!("{object} is not UTF-8"))
			.map(Some)
	}

	/// Whether `path` exists at `rev`; a revision that does not resolve, such as a root
	/// commit's parent, holds nothing.
	fn exists(&self, rev: &str, path: &str) -> Result<bool> {
		Ok(self
			.cat_file(&[format!("{rev}:{path}")], false)?
			.pop()
			.flatten()
			.is_some())
	}

	/// The nightly channel the workspace builds on, if its toolchain file names one, which
	/// [`Repo::nightly_moved`] compares with each release's.
	pub fn nightly(&self) -> Result<Option<String>> {
		let channel = self.channel(None, &relative(self.root, self.workspace)?)?;
		Ok(channel.filter(|channel| channel.starts_with("nightly")))
	}

	/// Whether `nightly`, the workspace's, differs from the channel at `name`'s `version` tag, when
	/// a `rustc_private` archive may no longer build; a stable toolchain keeps building what an
	/// older one did.
	pub fn nightly_moved(&self, nightly: &str, history: &History, name: &str, version: &Version) -> Result<bool> {
		let base = history.base(name, version)?;
		let then = self.channel(Some(base), &relative(self.root, self.workspace)?)?;
		Ok(then.as_deref() != Some(nightly))
	}

	/// The `channel` rustup picks for `dir`, from the nearest toolchain file at or above it within
	/// the repository, at `rev` or in the working tree; none when no file names one.
	fn channel(&self, rev: Option<&str>, dir: &str) -> Result<Option<String>> {
		let mut dir = dir;
		loop {
			// rustup prefers the legacy file when a directory holds both.
			for file in ["rust-toolchain", "rust-toolchain.toml"] {
				let path = if dir.is_empty() {
					file.to_string()
				} else {
					format!("{dir}/{file}")
				};
				let text = match rev {
					Some(rev) => self.show(rev, &path)?,
					None => match std::fs::read_to_string(self.root.join(&path)) {
						Ok(text) => Some(text),
						Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
						Err(e) => return Err(e).with_context(|| format!("reading {path}")),
					},
				};
				let Some(text) = text else { continue };
				return match text.parse::<toml::Table>() {
					Ok(table) => Ok(table
						.get("toolchain")
						.and_then(|t| t.get("channel")?.as_str())
						.map(str::to_string)),
					// The legacy file may hold just a channel's name.
					Err(_) if file == "rust-toolchain" && !text.trim().is_empty() && !text.trim().contains('\n') => {
						Ok(Some(text.trim().to_string()))
					}
					Err(e) => Err(e).with_context(|| {
						format!("parsing {path}{}", rev.map(|r| format!(" at {r}")).unwrap_or_default())
					}),
				};
			}
			if dir.is_empty() {
				return Ok(None);
			}
			dir = dir.rsplit_once('/').map_or("", |(parent, _)| parent);
		}
	}

	/// Read what detecting changes in each of `crates`, at its published version, shares: every
	/// tag with one `git cat-file`, untracked files with one `git ls-files`, and per distinct
	/// baseline commit one `git diff` and one `git log`, those run at once.
	pub fn history(&self, crates: &[(&Crate, &Version)]) -> Result<History> {
		let tags: Vec<String> = crates
			.iter()
			.map(|(krate, version)| tag(&krate.name, version))
			.collect();
		let peeled: Vec<String> = tags.iter().map(|t| format!("refs/tags/{t}^{{commit}}")).collect();
		let commits: Vec<Option<String>> = self
			.cat_file(&peeled, false)?
			.into_iter()
			.map(|found| found.map(|o| o.id))
			.collect();
		let mut everywhere = BTreeSet::new();
		// Each release commit's crates, and their pathspecs.
		let mut by_base: BTreeMap<&str, (Vec<&str>, BTreeSet<String>)> = BTreeMap::new();
		for ((krate, _), commit) in crates.iter().zip(&commits) {
			let specs = specs(&relative(self.root, &krate.dir)?);
			if let Some(commit) = commit {
				let (names, all) = by_base.entry(commit).or_default();
				names.push(&krate.name);
				all.extend(specs.iter().cloned());
			}
			everywhere.extend(specs);
		}
		let (untracked, since) = std::thread::scope(|scope| {
			let untracked = scope.spawn(|| -> Result<Vec<String>> {
				// No pathspec at all would list the whole repository.
				if everywhere.is_empty() {
					return Ok(Vec::new());
				}
				let args = ["ls-files", "--others", "--exclude-standard", "--"]
					.into_iter()
					.chain(everywhere.iter().map(String::as_str));
				Ok(self
					.git(&args.collect::<Vec<_>>())?
					.lines()
					.map(str::to_string)
					.collect())
			});
			let since: Vec<_> = by_base
				.iter()
				.map(|(base, (names, specs))| {
					let read = move || -> Result<(String, Since)> {
						let diff = ["diff", "--name-only", "--no-renames", base, "--"]
							.into_iter()
							.chain(specs.iter().map(String::as_str));
						let touched = self
							.git(&diff.collect::<Vec<_>>())?
							.lines()
							.map(str::to_string)
							.collect();
						let range = format!("{base}..HEAD");
						// Every commit in the range, a merge diffed against its first parent: a
						// pathspec would let Git's history simplification drop a merge whose files
						// came unchanged from one parent, and with it a `BREAKING CHANGE:` only that
						// merge's message carries.
						let log = self.git_bytes(&[
							"log",
							"--no-renames",
							"--diff-merges=first-parent",
							// Signature checks print outside the NUL-delimited records.
							"--no-show-signature",
							"--format=%x00%H%x00%s%x00%b",
							"--name-only",
							"-z",
							&range,
						])?;
						Ok((base.to_string(), Since { touched, log }))
					};
					scope.spawn(move || {
						read().with_context(|| format!("reading what changed in {} since {base}", names.join(", ")))
					})
				})
				.collect();
			let untracked = untracked.join().expect("a git thread panicked")?;
			let since = since
				.into_iter()
				.map(|h| h.join().expect("a git thread panicked"))
				.collect::<Result<BTreeMap<_, _>>>()?;
			anyhow::Ok((untracked, since))
		})?;
		Ok(History {
			tags: tags.into_iter().zip(commits).collect(),
			untracked,
			since,
		})
	}

	/// The files `cargo package` would ship of `krate`, relative to it.
	fn packaged(&self, krate: &Crate) -> Result<BTreeSet<String>> {
		let output = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
			// A plan reads the working tree, which may be dirty, and must not rewrite the lockfile.
			.args([
				"package",
				"--list",
				"--quiet",
				"--allow-dirty",
				"--locked",
				"-p",
				&krate.name,
				"--manifest-path",
			])
			.arg(krate.dir.join("Cargo.toml"))
			// The workspace's own toolchain and Cargo configuration, as `cargo metadata` read it.
			.current_dir(self.workspace)
			.output()
			.context("running cargo package --list")?;
		ensure!(
			output.status.success(),
			"cargo package --list -p {} failed:\n{}",
			krate.name,
			String::from_utf8_lossy(&output.stderr)
		);
		// Windows lists `src\lib.rs`; every other path here is `/`-separated, as the archive's are.
		Ok(String::from_utf8(output.stdout)?
			.lines()
			.map(|f| {
				if cfg!(windows) {
					f.replace('\\', "/")
				} else {
					f.to_string()
				}
			})
			.collect())
	}

	/// Detect what changed in `krate` since `baseline`, published at `version`, from the
	/// `history` read for it.
	pub fn changes(
		&self,
		history: &History,
		krate: &Crate,
		nested: &[&Path],
		version: &Version,
		baseline: &Baseline,
	) -> Result<Changes> {
		let base = history.base(&krate.name, version)?;
		let since = &history.since[base];
		let dir = relative(self.root, &krate.dir)?;
		// Where the crate lived when it shipped, as Cargo recorded it, so commits from before a
		// move still count.
		let shipped_from = path_in_vcs(&baseline.dir)?.filter(|old| *old != dir);
		// Workspace members inside the crate now, relative to it.
		let nested_now: Vec<String> = nested.iter().map(|n| relative(&krate.dir, n)).collect::<Result<_>>()?;
		let mut changes = Changes::default();

		// Each shipped file against the archive's copy. Cargo copies a `readme` or
		// `license-file` from outside the crate into its root; the crate never holds those.
		let copied = copied_in(&baseline.dir.join("Cargo.toml"))?;
		// Markdown that code compiles in as data ships like code; documentation does not.
		let compiled = compiled_inputs(&[&baseline.dir, &krate.dir], &baseline.files)?;
		let mut files = BTreeSet::new();
		// A copied file the crate itself holds and compiles in as data still ships as code.
		let shipped_code = |f: &str| {
			!generated(f)
				&& (code(f) || compiled.contains(f))
				&& (!copied.contains(f) || (compiled.contains(f) && krate.dir.join(f).is_file()))
		};
		for inner in baseline.files.iter().filter(|f| shipped_code(f)) {
			let path = krate.dir.join(inner);
			match std::fs::read(&path) {
				Ok(now) => {
					if now != std::fs::read(baseline.dir.join(inner))? {
						files.insert(inner.clone());
					}
				}
				// Gone, or replaced by a directory, or under a directory a file replaced.
				Err(e) if no_file(&e, &path) => {
					files.insert(inner.clone());
				}
				Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
			}
		}
		// The set of shipped files moves only with a new file, or an edit to the manifest or a
		// `.gitignore` in or above the crate that widens or narrows it: only then does listing
		// the package pay off.
		let specs = specs(&dir);
		let touched: Vec<&str> = since
			.touched
			.iter()
			.chain(&history.untracked)
			.map(String::as_str)
			.filter(|path| specs.iter().any(|spec| matches(spec, path)))
			.collect();
		let manifest = manifest_path(&dir);
		let root = manifest_path(&relative(self.root, self.workspace)?);
		let current = inherited(&std::fs::read_to_string(krate.dir.join("Cargo.toml"))?)?;
		// A root edit to an `include` or `exclude` the crate inherits moves its listing too.
		let packaging = ["include", "exclude"].map(|key| Field::Package(key.into()));
		let inherited_packaging = root != manifest && packaging.iter().any(|f| current.covers(f)) && {
			let now = workspace_fields(&std::fs::read_to_string(self.root.join(&root))?)?;
			let then = workspace_fields(&self.show(base, &root)?.unwrap_or_default())?;
			packaging.iter().any(|f| current.covers(f) && now.get(f) != then.get(f))
		};
		let relist = inherited_packaging
			|| touched.iter().any(|path| {
				let inner = ours_in(&dir, &nested_now, path);
				inner.as_deref().is_some_and(|inner| {
					(shipped_code(inner) && !baseline.files.contains(inner)) || inner == "Cargo.toml"
				}) || gitignore(path)
			});
		// Whether what ships differs from the archive's listing, which a manifest or `.gitignore`
		// edit can move.
		let mut listing_moved = false;
		if relist {
			let listed: BTreeSet<String> = self.packaged(krate)?.into_iter().filter(|f| shipped_code(f)).collect();
			let was: BTreeSet<String> = baseline.files.iter().filter(|f| shipped_code(f)).cloned().collect();
			for inner in listed.symmetric_difference(&was) {
				listing_moved = true;
				files.insert(inner.clone());
			}
		}
		changes.files = files.into_iter().collect();

		let (descriptions, mut differ) = compare(krate, &baseline.krate);
		changes.manifest = descriptions;
		if listing_moved {
			differ.extend(["include", "exclude"].map(|key| Field::Package(key.into())));
		}

		// Commits touching the crate, and root manifest commits that moved a field it inherits
		// that still differs from what shipped. Attribution is conservative, by key rather than
		// by value: an unchanged crate never takes a breaking floor, and a clean revert leaves
		// nothing differing, but a breaking edit, its revert, and a different surviving edit to
		// the same file, listing, manifest, or inherited key in one window still count the
		// breaking commit, over-reporting a break rather than missing one.
		let follow_root = root != manifest && !differ.is_empty();
		let shipped: BTreeSet<&str> = changes.files.iter().map(String::as_str).collect();
		// Whether a path could be the crate's in any of its directories, compared as bytes so a
		// non-UTF-8 name elsewhere in the repository never matters.
		let homes: Vec<&str> = std::iter::once(dir.as_str()).chain(shipped_from.as_deref()).collect();
		let ignores: BTreeSet<String> = homes.iter().flat_map(|at| ignores_above(at)).collect();
		let relevant = |path: &[u8]| {
			homes
				.iter()
				.any(|at| at.is_empty() || path.strip_prefix(at.as_bytes()).is_some_and(|p| p.starts_with(b"/")))
				|| (follow_root && path == root.as_bytes())
				|| ignores.iter().any(|i| path == i.as_bytes())
		};
		for LogRecord {
			sha,
			subject,
			body,
			paths,
		} in log_records(&since.log)?
		{
			// A path Cargo could ship is UTF-8, so a lossy name matches nothing shipped.
			let paths: Vec<String> = paths
				.into_iter()
				.filter(|p| relevant(p))
				.map(|p| String::from_utf8_lossy(p).into_owned())
				.collect();
			if paths.is_empty() {
				continue;
			}
			let sha = std::str::from_utf8(sha).context("git printed a non-UTF-8 commit hash")?;
			// Each commit's paths count from the directory the crate held at that commit, so a
			// move into a parent or child, or another crate taking over the old directory, maps
			// nothing onto the wrong file. Each commit decides alone, so a branch forked before
			// the move and merged after it maps its own commits from the old directory: the
			// crate is in its current directory when that commit's manifest there names it, and
			// in its old one otherwise. The old path is never read, so whatever stays there, a
			// same-named copy or an invalid manifest, cannot claim the crate.
			let at = match &shipped_from {
				Some(old) if !self.holds(sha, &dir, &krate.name)? => old.as_str(),
				_ => dir.as_str(),
			};
			let from_root = follow_root
				&& paths.contains(&root)
				&& self.inherits_moved(sha, &root, &manifest_path(at), &differ, &current)?;
			// Packages nested in the crate where it lived then, which ship on their own.
			let mut nested_then = if at == dir {
				nested_now.clone()
			} else {
				self.packages_under(sha, at)?
			};
			// A commit splitting a package out of the crate also takes its files from the crate,
			// so a package counts as nested only if it was there before the commit too.
			let parent = format!("{sha}^");
			let mut kept = Vec::new();
			for n in nested_then {
				let full = if at.is_empty() { n.clone() } else { format!("{at}/{n}") };
				let touched = paths.iter().any(|p| Path::new(p).starts_with(&full));
				if !touched || self.exists(&parent, &manifest_path(&full))? {
					kept.push(n);
				}
			}
			nested_then = kept;
			let files: Vec<String> = paths
				.iter()
				.filter_map(|path| ours_in(at, &nested_then, path))
				.collect();
			let above = ignores_above(at);
			let from_ignore = listing_moved && paths.iter().any(|path| above.contains(path));
			// A commit touching only a nested member belongs to that member.
			if files.is_empty() && !from_root && !from_ignore {
				continue;
			}
			// A breaking marker counts only where the commit's change still ships.
			let touches_code = from_root
				|| from_ignore
				|| files.iter().any(|inner| {
					shipped.contains(inner.as_str())
						|| (inner == "Cargo.toml" && !changes.manifest.is_empty())
						|| ((inner == "Cargo.toml" || gitignore(inner)) && listing_moved)
				});
			let (subject, body) = (String::from_utf8_lossy(subject), String::from_utf8_lossy(body));
			changes.commits.push(Commit {
				sha: sha.to_string(),
				subject: subject.to_string(),
				pr: pr(&subject),
				breaking: touches_code && breaking(&subject, &body),
			});
		}
		Ok(changes)
	}

	/// Directories under `at` at `commit` that hold a package of their own, relative to `at`.
	fn packages_under(&self, commit: &str, at: &str) -> Result<Vec<String>> {
		let spec = if at.is_empty() { "." } else { at };
		let listing = self.git_bytes(&["ls-tree", "-r", "-z", "--name-only", commit, "--", spec])?;
		Ok(listing
			.split(|&b| b == 0)
			.filter_map(|p| std::str::from_utf8(p).ok())
			.filter_map(|p| within(at, p)?.strip_suffix("/Cargo.toml").map(str::to_string))
			.collect())
	}

	/// Whether the manifest in `dir` at `commit` is the package `name`.
	fn holds(&self, commit: &str, dir: &str, name: &str) -> Result<bool> {
		let Some(text) = self.show(commit, &manifest_path(dir))? else {
			return Ok(false);
		};
		// A manifest that does not parse there was never this crate's.
		let Ok(table) = text.parse::<toml::Table>() else {
			return Ok(false);
		};
		Ok(table
			.get("package")
			.and_then(|p| p.get("name"))
			.and_then(toml::Value::as_str)
			== Some(name))
	}

	/// Whether `commit` changed a `[workspace.package]` key or `[workspace.dependencies]` entry
	/// of the root manifest at `root` that still differs from what shipped (`differ`), and that
	/// the member at `manifest` inherited at that commit or inherits now (`current`).
	fn inherits_moved(
		&self,
		commit: &str,
		root: &str,
		manifest: &str,
		differ: &BTreeSet<Field>,
		current: &Inherits,
	) -> Result<bool> {
		let then = match self.show(commit, manifest)? {
			Some(member) => inherited(&member)?,
			None => Inherits::default(),
		};
		let after = self.show(commit, root)?.unwrap_or_default();
		let before = self.show(&format!("{commit}^"), root)?.unwrap_or_default();
		let (after, before) = (workspace_fields(&after)?, workspace_fields(&before)?);
		Ok(after
			.keys()
			.chain(before.keys())
			.filter(|f| after.get(*f) != before.get(*f))
			.any(|f| differ.contains(f) && (then.covers(f) || current.covers(f))))
	}
}

/// One commit of `git log -z --name-only --format=%x00%H%x00%s%x00%b`.
#[derive(Debug, PartialEq, Eq)]
struct LogRecord<'a> {
	sha: &'a [u8],
	subject: &'a [u8],
	body: &'a [u8],
	paths: Vec<&'a [u8]>,
}

/// Split a NUL-delimited log into commits. Each starts with an empty token, which no path can
/// be, then its hash, subject, and body (any of which bytes a path may also hold), then its
/// paths, the first behind the newline Git puts after a commit's header.
fn log_records(log: &[u8]) -> Result<Vec<LogRecord<'_>>> {
	let mut tokens = log.split(|&b| b == 0).peekable();
	let mut records = Vec::new();
	while let Some(marker) = tokens.next() {
		// The last commit's closing NUL.
		if marker.is_empty() && tokens.peek().is_none() {
			break;
		}
		ensure!(
			marker.is_empty(),
			"unexpected git log token: {:?}",
			String::from_utf8_lossy(marker)
		);
		let (Some(sha), Some(subject), Some(body)) = (tokens.next(), tokens.next(), tokens.next()) else {
			anyhow::bail!("truncated git log record");
		};
		let mut paths = Vec::new();
		while let Some(path) = tokens.next_if(|t| !t.is_empty()) {
			paths.push(match paths.is_empty() {
				true => path
					.strip_prefix(b"\n")
					.context("git log paths without their newline")?,
				false => path,
			});
		}
		records.push(LogRecord {
			sha,
			subject,
			body,
			paths,
		});
	}
	Ok(records)
}

/// Where an unpacked archive's crate lived in its repository, from `.cargo_vcs_info.json`.
fn path_in_vcs(archive: &Path) -> Result<Option<String>> {
	let info = match std::fs::read(archive.join(".cargo_vcs_info.json")) {
		Ok(info) => info,
		Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
		Err(e) => return Err(e).context("reading .cargo_vcs_info.json"),
	};
	let info: serde_json::Value = serde_json::from_slice(&info).context("parsing .cargo_vcs_info.json")?;
	Ok(info
		.get("path_in_vcs")
		.and_then(serde_json::Value::as_str)
		.map(str::to_string))
}

/// The versions a requirement accepts, spelled one way: `0.1`, `^0.1.0`, and
/// `>=0.0.0, <0.2` alike. A requirement naming a prerelease compares by its sorted
/// comparators instead: Cargo admits a prerelease only where a comparator names its
/// `MAJOR.MINOR.PATCH`, so equal intervals can differ there. That never misses a change; at
/// worst a respelling publishes a patch.
fn range(req: &VersionReq) -> String {
	use semver::Op;
	if req.comparators.iter().any(|c| !c.pre.is_empty()) {
		let mut comparators: Vec<String> = req.comparators.iter().map(ToString::to_string).collect();
		comparators.sort();
		return comparators.join(", ");
	}
	// The greatest lower bound (inclusive, or exclusive past the largest version) and the
	// least exclusive upper bound; none is unbounded.
	let mut lower: Option<Version> = None;
	let mut upper: Option<Version> = None;
	let v = |major, minor, patch| Version::new(major, minor, patch);
	for c in &req.comparators {
		let (major, minor, patch) = (c.major, c.minor, c.patch);
		let floor = v(major, minor.unwrap_or(0), patch.unwrap_or(0));
		// The first version past the comparator's precision: `1` to 2.0.0, `1.2` to 1.3.0,
		// `1.2.3` to 1.2.4. None past the largest version.
		let next = match (minor, patch) {
			(None, _) => major.checked_add(1).map(|m| v(m, 0, 0)),
			(Some(minor), None) => minor.checked_add(1).map(|n| v(major, n, 0)),
			(Some(minor), Some(patch)) => patch.checked_add(1).map(|p| v(major, minor, p)),
		};
		let (lo, hi) = match c.op {
			Op::Exact | Op::Wildcard => (Some(floor), next),
			// Past the largest version nothing matches; keep the spelling.
			Op::Greater => match next {
				Some(next) => (Some(next), None),
				None => return req.to_string(),
			},
			Op::GreaterEq => (Some(floor), None),
			Op::Less => (None, Some(floor)),
			Op::LessEq => (None, next),
			Op::Tilde => (
				Some(floor),
				match minor {
					None => major.checked_add(1).map(|m| v(m, 0, 0)),
					Some(minor) => minor.checked_add(1).map(|n| v(major, n, 0)),
				},
			),
			Op::Caret => (
				Some(floor),
				match (major, minor, patch) {
					(0, None, _) => Some(v(1, 0, 0)),
					(0, Some(0), None) => Some(v(0, 1, 0)),
					(0, Some(0), Some(patch)) => patch.checked_add(1).map(|p| v(0, 0, p)),
					(0, Some(minor), _) => minor.checked_add(1).map(|n| v(0, n, 0)),
					(major, ..) => major.checked_add(1).map(|m| v(m, 0, 0)),
				},
			),
			_ => return req.to_string(),
		};
		if let Some(lo) = lo
			&& lower.as_ref().is_none_or(|l| lo > *l)
		{
			lower = Some(lo);
		}
		if let Some(hi) = hi
			&& upper.as_ref().is_none_or(|u| hi < *u)
		{
			upper = Some(hi);
		}
	}
	// Every version is at least 0.0.0, so that bound says nothing.
	let lower = lower.filter(|l| *l != Version::new(0, 0, 0));
	let lower = lower.map_or_else(|| "*".to_string(), |l| format!(">={l}"));
	let upper = upper.map_or_else(String::new, |u| format!(", <{u}"));
	format!("{lower}{upper}")
}

/// `path` relative to the crate directory `dir`, both relative to the repository; empty for
/// `dir` itself.
fn within<'a>(dir: &str, path: &'a str) -> Option<&'a str> {
	if dir.is_empty() {
		return Some(path);
	}
	match path.strip_prefix(dir)? {
		"" => Some(""),
		rest => rest.strip_prefix('/'),
	}
}

/// A repository path as a file of the crate in `at`, relative to it: none outside it, or in a
/// package `nested` (relative to `at`) inside it.
fn ours_in(at: &str, nested: &[String], path: &str) -> Option<String> {
	let inner = within(at, path)?;
	let in_nested = nested.iter().any(|n| Path::new(inner).starts_with(n));
	(!inner.is_empty() && !in_nested).then(|| inner.to_string())
}

/// The pathspecs, relative to the repository, of what can move the crate in `dir`'s shipped
/// files: the crate itself, and each `.gitignore` above it.
fn specs(dir: &str) -> Vec<String> {
	let own = if dir.is_empty() {
		".".to_string()
	} else {
		dir.to_string()
	};
	std::iter::once(own).chain(ignores_above(dir)).collect()
}

/// Whether a literal pathspec from [`specs`] matches `path`: `.` matches everything, and any
/// other the path itself and everything under it, as Git matches a pathspec without wildcards.
fn matches(spec: &str, path: &str) -> bool {
	spec == "."
		|| path
			.strip_prefix(spec)
			.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The `.gitignore` files strictly above the crate directory `dir`, which `cargo package` also
/// reads.
fn ignores_above(dir: &str) -> Vec<String> {
	if dir.is_empty() {
		return Vec::new();
	}
	let parts: Vec<&str> = dir.split('/').collect();
	(0..parts.len())
		.map(|n| manifest_path(&parts[..n].join("/")).replace("Cargo.toml", ".gitignore"))
		.collect()
}

fn gitignore(path: &str) -> bool {
	path.rsplit('/').next() == Some(".gitignore")
}

/// Whether reading `path` failed because no file is there: it is gone, a directory, or under
/// a file. Windows reports reading a directory as `PermissionDenied`, so that case asks the disk.
fn no_file(e: &std::io::Error, path: &Path) -> bool {
	use std::io::ErrorKind;
	match e.kind() {
		ErrorKind::NotFound | ErrorKind::IsADirectory | ErrorKind::NotADirectory => true,
		ErrorKind::PermissionDenied => cfg!(windows) && path.is_dir(),
		_ => false,
	}
}

/// The Markdown files, relative to the crate, that a shipped source in `dirs` (the archive and
/// the working crate) compiles in as data with `include_str!` or `include_bytes!`. An include
/// in a `doc = ...` attribute is documentation, as `README.md` included into rustdoc is.
fn compiled_inputs(dirs: &[&Path], files: &BTreeSet<String>) -> Result<BTreeSet<String>> {
	let mut found = BTreeSet::new();
	for file in files.iter().filter(|f| f.ends_with(".rs") && code(f)) {
		for dir in dirs {
			let path = dir.join(file);
			let text = match std::fs::read(&path) {
				Ok(text) => text,
				Err(e) if no_file(&e, &path) => continue,
				Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
			};
			// Not UTF-8 is not Rust source that compiles.
			let Ok(text) = String::from_utf8(text) else { continue };
			let from = file.rsplit_once('/').map_or("", |(parent, _)| parent);
			found.extend(
				data_includes(&text)
					.into_iter()
					// Windows reads an include's `\` as a separator, which the package list spells `/`.
					.map(|(crate_relative, path)| match cfg!(windows) {
						true => (crate_relative, path.replace('\\', "/")),
						false => (crate_relative, path),
					})
					.filter_map(|(crate_relative, path)| match crate_relative {
						true => normalize("", &path),
						// An absolute path is outside the package.
						false if path.starts_with('/') => None,
						false => normalize(from, &path),
					})
					.filter(|path| path.ends_with(".md")),
			);
		}
	}
	Ok(found)
}

/// Each non-doc `include_str!` or `include_bytes!` path literal in `source`, and whether it is
/// relative to the crate root (`concat!(env!("CARGO_MANIFEST_DIR"), ...)`) rather than the file.
/// A light lexer skips comments and literals and tracks brackets, so an include anywhere inside
/// a `doc = ...` attribute entry is documentation however deeply it nests. `doc =` is an entry
/// only at an attribute's top level or a top-level entry of its `cfg_attr(...)`, so a `doc`
/// binding inside, say, a procedural attribute's expression hides nothing.
fn data_includes(source: &str) -> Vec<(bool, String)> {
	let bytes = source.as_bytes();
	let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || !b.is_ascii();
	let mut found = Vec::new();
	// Each open bracket, and whether it is inside a `doc = ...` entry it holds.
	let mut open: Vec<(Frame, bool)> = Vec::new();
	let metadata = |open: &[(Frame, bool)]| matches!(open.last(), Some((Frame::Attribute | Frame::CfgAttr, _)));
	let mut i = 0;
	while i < bytes.len() {
		let rest = &source[i..];
		match bytes[i] {
			b'/' if rest.starts_with("//") => i += rest.find('\n').unwrap_or(rest.len()),
			b'/' if rest.starts_with("/*") => i += block_comment(rest),
			b'"' => i += quoted(rest),
			b'\'' => i += char_or_lifetime(rest),
			b'#' => {
				let after = rest[1..].strip_prefix('!').unwrap_or(&rest[1..]).trim_start();
				if after.starts_with('[') {
					open.push((Frame::Attribute, false));
					i = source.len() - after.len() + 1;
				} else {
					i += 1;
				}
			}
			b'[' | b'(' | b'{' => {
				open.push((Frame::Other, false));
				i += 1;
			}
			// The next `cfg_attr` entry starts outside the last one's `doc`.
			b',' => {
				if let Some((Frame::CfgAttr, doc)) = open.last_mut() {
					*doc = false;
				}
				i += 1;
			}
			b']' | b')' | b'}' => {
				open.pop();
				i += 1;
			}
			b if ident(b) => {
				let len = rest.bytes().position(|b| !ident(b)).unwrap_or(rest.len());
				let (word, after) = rest.split_at(len);
				i += len;
				// A raw, byte, or C string literal's prefix.
				if matches!(word, "r" | "br" | "cr") && after.trim_start_matches('#').starts_with('"') {
					i += raw(after);
				} else if matches!(word, "b" | "c") && after.starts_with('"') {
					i += quoted(after);
				} else if word == "b" && after.starts_with('\'') {
					i += char_or_lifetime(after);
				} else if word == "cfg_attr"
					&& metadata(&open)
					&& let Some(args) = after.trim_start().strip_prefix('(')
				{
					open.push((Frame::CfgAttr, false));
					i = source.len() - args.len();
				} else if word == "doc"
					&& metadata(&open)
					&& after.trim_start().starts_with('=')
					&& !after.trim_start().starts_with("==")
				{
					if let Some((_, doc)) = open.last_mut() {
						*doc = true;
					}
				} else if matches!(word, "include_str" | "include_bytes")
					&& let Some(args) = after.trim_start().strip_prefix('!')
					&& !open.iter().any(|&(_, doc)| doc)
				{
					found.extend(include_path(args));
				}
			}
			_ => i += 1,
		}
	}
	found
}

/// A bracket `data_includes` tracks.
#[derive(Clone, Copy)]
enum Frame {
	/// The `[` of `#[` or `#![`.
	Attribute,
	/// The `(` of a `cfg_attr` in attribute metadata.
	CfgAttr,
	Other,
}

/// The path an include's arguments (after its `!`) name, and whether it is crate-relative.
fn include_path(args: &str) -> Option<(bool, String)> {
	let arg = args.trim_start().strip_prefix(['(', '[', '{'])?.trim_start();
	if let Some(path) = literal(arg) {
		return Some((false, path));
	}
	// `concat!(env!("CARGO_MANIFEST_DIR"), "/data.md")`.
	fn open(s: &str) -> &str {
		s.trim_start().trim_start_matches(['(', '[', '{']).trim_start()
	}
	let inner = open(arg.strip_prefix("concat!")?);
	let inner = open(inner.strip_prefix("env!")?);
	let inner = inner.strip_prefix("\"CARGO_MANIFEST_DIR\"")?;
	let inner = inner.trim_start().trim_start_matches([')', ']', '}']).trim_start();
	let path = literal(inner.strip_prefix(',')?.trim_start())?;
	Some((true, path))
}

/// The length of the (possibly nested) block comment `text` starts with.
fn block_comment(text: &str) -> usize {
	let bytes = text.as_bytes();
	let (mut depth, mut i) = (0usize, 0);
	while i < bytes.len() {
		if bytes[i..].starts_with(b"/*") {
			depth += 1;
			i += 2;
		} else if bytes[i..].starts_with(b"*/") {
			depth -= 1;
			i += 2;
			if depth == 0 {
				return i;
			}
		} else {
			i += 1;
		}
	}
	text.len()
}

/// The length of the escaped string literal `text` starts with, quotes included.
fn quoted(text: &str) -> usize {
	let bytes = text.as_bytes();
	let mut i = 1;
	while i < bytes.len() {
		match bytes[i] {
			b'\\' => i += 2,
			b'"' => return i + 1,
			_ => i += 1,
		}
	}
	text.len()
}

/// The length of the raw string literal `text` starts with, after its `r`.
fn raw(text: &str) -> usize {
	let hashes = text.len() - text.trim_start_matches('#').len();
	let close = format!("\"{}", "#".repeat(hashes));
	text[hashes + 1..]
		.find(&close)
		.map_or(text.len(), |end| hashes + 1 + end + close.len())
}

/// The length of the character literal `text` starts with, or 1 for a lifetime's quote.
fn char_or_lifetime(text: &str) -> usize {
	let rest = &text[1..];
	if rest.starts_with('\\') {
		return rest
			.bytes()
			.skip(2)
			.position(|b| b == b'\'')
			.map_or(text.len(), |end| 1 + 2 + end + 1);
	}
	match rest.chars().next() {
		Some(c) if rest[c.len_utf8()..].starts_with('\'') => 1 + c.len_utf8() + 1,
		_ => 1,
	}
}

/// The value of the string literal `text` starts with, plain or raw.
fn literal(text: &str) -> Option<String> {
	if let Some(raw) = text.strip_prefix('r') {
		let hashes = raw.len() - raw.trim_start_matches('#').len();
		let body = raw[hashes..].strip_prefix('"')?;
		let end = body.find(&format!("\"{}", "#".repeat(hashes)))?;
		return Some(body[..end].to_string());
	}
	let mut chars = text.strip_prefix('"')?.chars();
	let mut value = String::new();
	loop {
		match chars.next()? {
			'"' => return Some(value),
			'\\' => match chars.next()? {
				'n' => value.push('\n'),
				't' => value.push('\t'),
				'0' => value.push('\0'),
				// A Unicode, byte, or line-continuation escape is no path anyone writes.
				'u' | 'x' | '\n' => return None,
				c => value.push(c),
			},
			c => value.push(c),
		}
	}
}

/// `path`, written relative to the crate directory `from`, as a path relative to the crate; none
/// outside it.
fn normalize(from: &str, path: &str) -> Option<String> {
	let mut parts: Vec<&str> = from.split('/').filter(|p| !p.is_empty()).collect();
	for part in path.split('/') {
		match part {
			"" | "." => {}
			".." => {
				parts.pop()?;
			}
			part => parts.push(part),
		}
	}
	Some(parts.join("/"))
}

/// The tag that marks where `name` at `version` was published from.
fn tag(name: &str, version: &Version) -> String {
	format!("{name}-v{version}")
}

/// The manifest in `dir`, both relative to the repository.
fn manifest_path(dir: &str) -> String {
	if dir.is_empty() {
		"Cargo.toml".to_string()
	} else {
		format!("{dir}/Cargo.toml")
	}
}

/// The `readme` and `license-file` a normalized manifest names, which Cargo copies into the
/// package's root from wherever they live.
fn copied_in(manifest: &Path) -> Result<BTreeSet<String>> {
	let text = std::fs::read_to_string(manifest).with_context(|| format!("reading {}", manifest.display()))?;
	let table: toml::Table = text
		.parse()
		.with_context(|| format!("parsing {}", manifest.display()))?;
	let package = table.get("package").and_then(toml::Value::as_table);
	Ok(["readme", "license-file"]
		.iter()
		.filter_map(|k| package?.get(*k)?.as_str())
		.map(str::to_string)
		.collect())
}

/// `[workspace.package]` and `[workspace.dependencies]` in Cargo's terms: a key's `_` and
/// `-` spellings alike, a bare requirement as `{ version }`, each requirement as Cargo reads
/// it, and omitted `default-features` and `features` as `true` and `[]`.
fn workspace_fields(root: &str) -> Result<BTreeMap<Field, toml::Value>> {
	let table: toml::Table = root.parse().context("parsing the root manifest")?;
	let workspace = table.get("workspace").and_then(toml::Value::as_table);
	let section = |name: &str| workspace.and_then(|w| w.get(name)).and_then(toml::Value::as_table);
	let mut fields = BTreeMap::new();
	for (key, value) in section("package").into_iter().flatten() {
		fields.insert(Field::Package(key.replace('_', "-")), value.clone());
	}
	for (name, value) in section("dependencies").into_iter().flatten() {
		let mut dep = match value {
			toml::Value::String(version) => toml::Table::from_iter([("version".to_string(), version.clone().into())]),
			toml::Value::Table(t) => t.iter().map(|(k, v)| (k.replace('_', "-"), v.clone())).collect(),
			other => toml::Table::from_iter([("invalid".to_string(), other.clone())]),
		};
		if let Some(toml::Value::String(version)) = dep.get_mut("version")
			&& let Ok(req) = VersionReq::parse(version)
		{
			*version = range(&req);
		}
		dep.entry("default-features").or_insert(true.into());
		if let toml::Value::Array(features) = dep.entry("features").or_insert(toml::Value::Array(Vec::new())) {
			features.sort_by_key(|f| f.to_string());
		}
		// A path never ships; the archive holds only the requirement.
		dep.remove("path");
		fields.insert(Field::Dep(name.clone()), dep.into());
	}
	Ok(fields)
}

/// The fields a member manifest inherits with `workspace = true`.
fn inherited(manifest: &str) -> Result<Inherits> {
	let table: toml::Table = manifest.parse().context("parsing the crate manifest")?;
	let inherits = |v: &toml::Value| v.get("workspace").and_then(toml::Value::as_bool) == Some(true);
	let mut found = Inherits::default();
	if let Some(package) = table.get("package").and_then(toml::Value::as_table) {
		found.package.extend(
			package
				.iter()
				.filter(|(_, v)| inherits(v))
				.map(|(k, _)| k.replace('_', "-")),
		);
	}
	fn deps(t: &toml::Table) -> Vec<&toml::Table> {
		["dependencies", "build-dependencies", "build_dependencies"]
			.iter()
			.filter_map(|k| t.get(*k).and_then(toml::Value::as_table))
			.collect()
	}
	let mut tables = deps(&table);
	for platform in table
		.get("target")
		.and_then(toml::Value::as_table)
		.into_iter()
		.flat_map(|t| t.values())
	{
		if let Some(platform) = platform.as_table() {
			tables.extend(deps(platform));
		}
	}
	for t in tables {
		found
			.deps
			.extend(t.iter().filter(|(_, v)| inherits(v)).map(|(k, _)| k.clone()));
	}
	Ok(found)
}

/// A dependency spelled one way on both sides of the comparison.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Shipped {
	key: String,
	package: String,
	req: String,
	kind: String,
	optional: bool,
	default_features: bool,
	features: Vec<String>,
	target: Option<String>,
}

fn shipped(dep: &Dep) -> Shipped {
	let mut features = dep.features.clone();
	features.sort();
	Shipped {
		key: dep.rename.clone().unwrap_or_else(|| dep.package.clone()),
		package: dep.package.clone(),
		req: VersionReq::parse(&dep.req).map_or_else(|_| dep.req.clone(), |r| range(&r)),
		kind: dep.kind.clone(),
		optional: dep.optional,
		default_features: dep.default_features,
		features,
		target: dep.target.as_deref().map(cfg),
	}
}

/// How the current crate's published manifest differs from what shipped, as Cargo reads both:
/// a description of each change, and the inheritable fields among them.
pub fn compare(now: &Crate, was: &Crate) -> (Vec<String>, BTreeSet<Field>) {
	let mut changes = Vec::new();
	let mut fields = BTreeSet::new();
	for (field, a, b) in [
		("edition", Some(&now.edition), Some(&was.edition)),
		("rust-version", now.rust_version.as_ref(), was.rust_version.as_ref()),
		("links", now.links.as_ref(), was.links.as_ref()),
	] {
		if a != b {
			changes.push(format!("{field} now {}", a.map_or("unset", |v| v.as_str())));
			fields.insert(Field::Package(field.into()));
		}
	}
	let deps = |c: &Crate| -> BTreeSet<Shipped> { c.deps.iter().filter(|d| d.kind != "dev").map(shipped).collect() };
	let (current, before) = (deps(now), deps(was));
	for dep in current.symmetric_difference(&before) {
		let (what, side) = if current.contains(dep) {
			("now", now)
		} else {
			("was", was)
		};
		let target = dep.target.as_deref().map(|t| format!(" for {t}")).unwrap_or_default();
		// The requirement as the manifest spells it, not the range it compares as.
		let req = side
			.deps
			.iter()
			.find(|d| shipped(d) == *dep)
			.map_or(dep.req.as_str(), |d| d.req.as_str());
		changes.push(format!("dependency {} {what} {req} ({}{target})", dep.key, dep.kind));
		fields.insert(Field::Dep(dep.key.clone()));
	}
	let features = |c: &Crate| -> BTreeMap<String, Vec<String>> {
		c.features
			.iter()
			.map(|(k, v)| {
				let mut v = v.clone();
				v.sort();
				(k.clone(), v)
			})
			.collect()
	};
	let (current, before) = (features(now), features(was));
	for name in current.keys().chain(before.keys()).collect::<BTreeSet<_>>() {
		if current.get(name) != before.get(name) {
			changes.push(format!("feature {name}"));
		}
	}
	if now.targets != was.targets {
		let names = |t: &BTreeSet<Target>| t.iter().map(|t| t.name.clone()).collect::<BTreeSet<_>>();
		let mut moved: Vec<String> = names(&now.targets)
			.symmetric_difference(&names(&was.targets))
			.cloned()
			.collect();
		if moved.is_empty() {
			moved = now
				.targets
				.symmetric_difference(&was.targets)
				.map(|t| t.name.clone())
				.collect::<BTreeSet<_>>()
				.into_iter()
				.collect();
		}
		changes.push(format!("targets {}", moved.join(", ")));
	}
	changes.sort();
	changes.dedup();
	(changes, fields)
}

/// `path` relative to `root`, with `/` separators.
pub fn relative(root: &Path, path: &Path) -> Result<String> {
	let inner = crate::workspace::strip_prefix(path, root)
		.with_context(|| format!("{} is outside the repository {}", path.display(), root.display()))?;
	Ok(inner
		.components()
		.filter_map(|c| match c {
			Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
			_ => None,
		})
		.collect::<Vec<_>>()
		.join("/"))
}

/// Whether a packaged path, relative to its crate, is code: not docs, tests, benches,
/// examples, a lockfile, or a release record.
pub fn code(path: &str) -> bool {
	let first = path.split('/').next().unwrap_or_default();
	let base = path.rsplit('/').next().unwrap_or_default();
	let doc = ["README", "CHANGELOG", "MIGRATE"].iter().any(|p| base.starts_with(p)) || base.ends_with(".md");
	!doc && !matches!(first, "tests" | "benches" | "examples" | crate::run::RECORDS) && base != "Cargo.lock"
}

/// A conventional-commit breaking marker: `type!:`, `type(scope)!:`, or a `BREAKING CHANGE:` footer.
pub fn breaking(subject: &str, body: &str) -> bool {
	let head = subject.split_once(':').map(|(head, _)| head).unwrap_or_default();
	let typed = head.strip_suffix('!').is_some_and(|kind| {
		let kind = kind
			.split_once('(')
			.map_or(Some(kind), |(kind, scope)| scope.ends_with(')').then_some(kind));
		kind.is_some_and(|k| !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
	});
	typed
		|| body
			.lines()
			.any(|line| line.starts_with("BREAKING CHANGE:") || line.starts_with("BREAKING-CHANGE:"))
}

/// The `N` of a trailing `(#N)`.
pub fn pr(subject: &str) -> Option<u64> {
	subject.trim_end().strip_suffix(')')?.rsplit_once("(#")?.1.parse().ok()
}

/// A target `cfg(...)` without the whitespace Cargo's versions spell differently.
fn cfg(target: &str) -> String {
	let mut quoted = false;
	target
		.chars()
		.filter(|&c| {
			quoted ^= c == '"';
			quoted || !c.is_whitespace()
		})
		.collect()
}

#[cfg(test)]
mod test;
