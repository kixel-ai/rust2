//! Rustdoc JSON for each checked crate, from one shared `cargo doc` per side, and the
//! dependencies its public API exposes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

/// What `cargo-semver-checks` passes rustdoc, so its lints see the items they expect.
const FLAGS: &str =
	"-Z unstable-options --document-private-items --document-hidden-items --output-format=json --cap-lints=allow";

/// Names the wrapper Cargo's `RUSTC_WORKSPACE_WRAPPER` held (empty for none) when this binary
/// stands in for it to cap a baseline build's lints.
pub const CAP_LINTS: &str = "RUST2_RELEASE_CAP_LINTS";

/// Run as a workspace wrapper: `<rustc> <args>`, through `inner` if not empty, with lints capped.
/// An outer wrapper probing this one as a compiler (`-vV`) passes no rustc, so `$RUSTC` answers.
pub fn cap_lints(inner: std::ffi::OsString) -> ! {
	let mut args = std::env::args_os().skip(1).peekable();
	let probe = args.peek().is_none_or(|a| a.to_string_lossy().starts_with('-'));
	let mut rustc = if probe {
		Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
	} else if inner.is_empty() {
		Command::new(args.next().expect("a rustc path was peeked"))
	} else {
		Command::new(inner)
	};
	match rustc.args(args).arg("--cap-lints=allow").status() {
		Ok(status) => std::process::exit(status.code().unwrap_or(101)),
		Err(e) => {
			eprintln!("error: rust2-release running rustc: {e}");
			std::process::exit(101)
		}
	}
}

/// One crate to document.
pub struct Request<'a> {
	pub name: &'a str,
	pub version: &'a Version,
	/// The library target's name, which names its JSON.
	pub lib: String,
	pub features: &'a BTreeMap<String, Vec<String>>,
	/// The published archive's checksum, which keys a cached baseline.
	pub cksum: Option<&'a str>,
}

impl Request<'_> {
	/// The features to build with: every one, unless the crate defines a private `_` feature,
	/// which then stays off so workspace feature unification cannot leak its items into the API.
	fn features(&self) -> Option<Vec<&str>> {
		if !self.features.keys().any(|f| private(f)) {
			return None;
		}
		Some(
			self.features
				.keys()
				.map(String::as_str)
				.filter(|f| !private(f) && *f != "default")
				.collect(),
		)
	}
}

/// A feature named `_x` is internal, not part of the crate's API.
pub fn private(feature: &str) -> bool {
	feature.starts_with('_')
}

/// A package instance that built one of a crate's dependencies.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Instance {
	pub package: String,
	pub version: Version,
	/// Built from a local path, as a workspace member is, rather than a registry.
	pub path: bool,
}

/// Each artifact a side's build produced, by file name (unique by Cargo's hash), and the
/// package instance it came from, which is what rustdoc's `external_crates` paths point at.
pub type Artifacts = BTreeMap<String, Instance>;

/// One crate's documented API.
pub struct Doc {
	pub json: PathBuf,
	pub artifacts: Artifacts,
}

/// Where and how one side builds.
pub struct Side<'a> {
	/// The workspace root, where cargo runs so rustup picks the workspace's toolchain.
	pub root: &'a Path,
	pub manifest: PathBuf,
	pub target: PathBuf,
	/// Build from the lockfile as is.
	pub locked: bool,
}

impl Side<'_> {
	fn cargo(&self, args: &[&str]) -> Command {
		let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
		cargo
			.args(args)
			.arg("--manifest-path")
			.arg(&self.manifest)
			.current_dir(self.root);
		if self.locked {
			cargo.arg("--locked");
		}
		cargo
	}
}

/// Document `crates` on `side`: one `cargo doc` for every crate building with all features, and
/// one for each crate keeping its private features off, recording which package built each artifact.
pub fn build(side: &Side, crates: &[Request]) -> Result<BTreeMap<String, Doc>> {
	let artifacts = std::cell::RefCell::new(Artifacts::new());
	let wrapper = match side.locked {
		true => std::ffi::OsString::new(),
		false => workspace_wrapper(side.root)?,
	};
	let doc = |packages: &[&Request], features: Option<&[&str]>| -> Result<()> {
		let mut cargo = side.cargo(&["doc", "--lib", "--no-deps", "--message-format=json-render-diagnostics"]);
		cargo
			.arg("--target-dir")
			.arg(&side.target)
			.env("RUSTC_BOOTSTRAP", "1")
			.env("RUSTDOCFLAGS", FLAGS)
			.stdout(Stdio::piped())
			.stderr(Stdio::piped());
		if !side.locked {
			// Published code built anew, whose warnings a newer toolchain or `-D warnings` must not
			// fail. A workspace wrapper reaches exactly the unpacked members, which Cargo does not
			// cap as it does registry packages, whatever rustflags configuration is in effect.
			cargo
				.env(
					"RUSTC_WORKSPACE_WRAPPER",
					std::env::current_exe().context("locating rust2-release")?,
				)
				.env(CAP_LINTS, &wrapper);
		}
		for krate in packages {
			cargo.arg("-p").arg(format!("{}@{}", krate.name, krate.version));
		}
		match features {
			None => cargo.arg("--all-features"),
			Some(features) => cargo
				.arg("--no-default-features")
				.arg("--features")
				.arg(features.join(",")),
		};
		let output = cargo.output().context("running cargo doc")?;
		let names: Vec<&str> = packages.iter().map(|k| k.name).collect();
		ensure!(
			output.status.success(),
			"cargo doc failed for {}:\n{}",
			names.join(", "),
			String::from_utf8_lossy(&output.stderr)
		);
		for line in output.stdout.split(|&b| b == b'\n') {
			// Build scripts and proc macros may print their own lines among Cargo's messages.
			let Ok(message) = serde_json::from_slice::<Message>(line) else {
				continue;
			};
			if message.reason != "compiler-artifact" {
				continue;
			}
			let instance = instance(message.package_id.as_deref().context("an artifact names no package")?)?;
			for file in message.filenames {
				if let Some(name) = Path::new(&file).file_name().and_then(|n| n.to_str()) {
					artifacts.borrow_mut().insert(name.to_string(), instance.clone());
				}
			}
		}
		Ok(())
	};
	let shared: Vec<&Request> = crates.iter().filter(|k| k.features().is_none()).collect();
	if !shared.is_empty() {
		doc(&shared, None)?;
	}
	for krate in crates {
		if let Some(features) = krate.features() {
			doc(&[krate], Some(&features))?;
		}
	}
	let artifacts = artifacts.into_inner();
	let mut built = BTreeMap::new();
	for krate in crates {
		let json = side.target.join("doc").join(format!("{}.json", krate.lib));
		ensure!(json.is_file(), "cargo doc wrote no {}", json.display());
		built.insert(
			krate.name.to_string(),
			Doc {
				json,
				artifacts: artifacts.clone(),
			},
		);
	}
	Ok(built)
}

#[derive(Deserialize)]
struct Message {
	reason: String,
	package_id: Option<String>,
	#[serde(default)]
	filenames: Vec<String>,
}

/// The package a Cargo package ID names: `<source>#<name>@<version>`, or `<source>#<version>`
/// when the name is the source's last path segment.
fn instance(id: &str) -> Result<Instance> {
	let (source, fragment) = id
		.rsplit_once('#')
		.with_context(|| format!("package ID {id} has no fragment"))?;
	let (name, version) = match fragment.rsplit_once('@') {
		Some((name, version)) => (name.to_string(), version),
		None => (
			source
				.trim_end_matches('/')
				.rsplit('/')
				.next()
				.with_context(|| format!("package ID {id} names no package"))?
				.to_string(),
			fragment,
		),
	};
	Ok(Instance {
		package: name,
		version: Version::parse(version).with_context(|| format!("package ID {id}'s version"))?,
		path: source.starts_with("path+"),
	})
}

/// Document each published baseline in the unpacked archives' workspace at `scratch`, whose
/// members resolve each other through `[patch.crates-io]`, reusing a copy (and its artifacts)
/// cached in `cache` per crate, version, archive, toolchain, and feature set. Cargo still runs
/// from the workspace root, so both sides build with one toolchain.
pub fn baselines(
	side: &Side,
	scratch: &Path,
	dirs: &BTreeMap<String, PathBuf>,
	cache: &Path,
	toolchain: &str,
	crates: &[Request],
) -> Result<BTreeMap<String, Doc>> {
	std::fs::create_dir_all(cache).with_context(|| format!("creating {}", cache.display()))?;
	let cached = |krate: &Request| {
		let mut hash = Sha256::new();
		for part in [
			krate.name,
			&krate.version.to_string(),
			krate.cksum.unwrap_or_default(),
			toolchain,
			FLAGS,
			&format!("{:?}", krate.features()),
		] {
			hash.update(part.as_bytes());
			hash.update([0]);
		}
		let key: String = hash.finalize()[..8].iter().map(|b| format!("{b:02x}")).collect();
		let json = cache.join(format!("{}-{}-{key}.json", krate.name, krate.version));
		(json.with_extension("artifacts.json"), json)
	};
	let mut out = BTreeMap::new();
	let mut missing = Vec::new();
	for krate in crates {
		let (artifacts, json) = cached(krate);
		if json.is_file() && artifacts.is_file() {
			let artifacts = std::fs::read(&artifacts).with_context(|| format!("reading {}", artifacts.display()))?;
			let artifacts = serde_json::from_slice(&artifacts).context("parsing cached artifacts")?;
			out.insert(krate.name.to_string(), Doc { json, artifacts });
		} else {
			missing.push(krate);
		}
	}
	if missing.is_empty() {
		return Ok(out);
	}
	let members: Vec<String> = dirs
		.values()
		.map(|d| format!("{:?}", d.strip_prefix(scratch).unwrap_or(d)))
		.collect();
	let patches: Vec<String> = dirs
		.iter()
		.map(|(name, dir)| format!("{name:?} = {{ path = {:?} }}", dir.strip_prefix(scratch).unwrap_or(dir)))
		.collect();
	std::fs::write(
		&side.manifest,
		format!(
			"[workspace]\nmembers = [{}]\nresolver = \"3\"\n\n[patch.crates-io]\n{}\n",
			members.join(", "),
			patches.join("\n")
		),
	)?;
	let requests: Vec<Request> = missing
		.iter()
		.map(|k| Request {
			name: k.name,
			version: k.version,
			lib: k.lib.clone(),
			features: k.features,
			cksum: k.cksum,
		})
		.collect();
	let mut built = build(side, &requests)?;
	for krate in missing {
		let (artifacts, json) = cached(krate);
		let doc = built.remove(krate.name).expect("every crate was built");
		// Each written aside and renamed, so a concurrent plan never reads half a file.
		let partial = |path: &Path| path.with_extension(format!("{}.partial", std::process::id()));
		std::fs::write(partial(&artifacts), serde_json::to_vec(&doc.artifacts)?)?;
		std::fs::rename(partial(&artifacts), &artifacts)?;
		std::fs::copy(&doc.json, partial(&json)).with_context(|| format!("caching {}", json.display()))?;
		std::fs::rename(partial(&json), &json)?;
		out.insert(
			krate.name.to_string(),
			Doc {
				json,
				artifacts: doc.artifacts,
			},
		);
	}
	Ok(out)
}

/// The toolchain `cargo` builds with in `dir`, as `rustc -vV` reports it.
pub fn toolchain(dir: &Path) -> Result<String> {
	let output = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
		.arg("-vV")
		.current_dir(dir)
		.output()
		.context("running rustc -vV")?;
	ensure!(output.status.success(), "rustc -vV failed");
	Ok(String::from_utf8(output.stdout)?)
}

/// The external artifacts named at one public signature position.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Exposure {
	pub files: BTreeSet<String>,
	alternate: Option<String>,
}

/// External artifacts named at each public signature position.
pub type Exposed = BTreeMap<String, Exposure>;

/// Pair otherwise unmatched positions by their written names if both signatures name them once.
/// A dependency can move a type to a different defining module while retaining its public path.
pub fn align(published: &Exposed, current: &mut Exposed) {
	fn unique(exposed: &Exposed) -> BTreeMap<&str, Option<&str>> {
		let mut out = BTreeMap::new();
		for (key, exposure) in exposed {
			if let Some(alternate) = exposure.alternate.as_deref() {
				out.entry(alternate)
					.and_modify(|key| *key = None)
					.or_insert(Some(key.as_str()));
			}
		}
		out
	}

	let current_names = unique(current);
	let mut pairs = Vec::new();
	for (name, then) in unique(published) {
		if let Some(then) = then
			&& let Some(Some(now)) = current_names.get(name)
			&& !current.contains_key(then)
			&& !published.contains_key(*now)
		{
			pairs.push((then, now.to_string()));
		}
	}
	for (then, now) in pairs {
		let exposure = current
			.remove(&now)
			.expect("each alternate selects one current position");
		current.insert(then.to_string(), exposure);
	}
}

/// The external crates the crate's public API names, by the file name of the artifact rustdoc
/// read each from (see [`Artifacts`]), for each public item that names them: reachable from its
/// root through public items, their signatures, fields, variants, trait items, and every
/// non-blanket impl on them. An item is keyed by its path, or under the item that reached it when
/// it has none, as a field, an impl (`S::<impl Trait>`), or its items do, and a crate its
/// signature names by where it names it (`f at sig.inputs.1.1.resolved_path`).
pub fn exposed(doc: &Value) -> Result<Exposed> {
	let index = doc["index"].as_object().context("rustdoc JSON has no index")?;
	let paths = doc["paths"].as_object().context("rustdoc JSON has no paths")?;
	let crates = doc["external_crates"]
		.as_object()
		.context("rustdoc JSON has no external_crates")?;
	let root = doc["root"].as_u64().context("rustdoc JSON has no root")?;
	let names = Names { paths, crates };
	let mut seen = BTreeSet::new();
	// Each item to visit, with the key of the item that reached it and where in that item's
	// signature, if it was named there.
	let mut stack = vec![(root, String::new(), Position::default())];
	let mut found = Exposed::new();
	while let Some((id, from, at)) = stack.pop() {
		let key = id.to_string();
		// An item from another crate, named by its path summary or inlined where this crate
		// re-exports it: it counts at each item that reaches it.
		let krate = match index.get(&key) {
			Some(item) => item["crate_id"].as_u64(),
			None => paths.get(&key).and_then(|p| p["crate_id"].as_u64()),
		};
		if let Some(krate) = krate.filter(|&k| k != 0) {
			if let Some(name) = artifact(crates, krate) {
				let alternate = at.alternate.map(|at| format!("{from} at {at}"));
				let key = if at.exact.is_empty() {
					from
				} else {
					format!("{from} at {}", at.exact)
				};
				found
					.entry(key)
					.and_modify(|exposure| {
						if exposure.alternate != alternate {
							exposure.alternate = None;
						}
					})
					.or_insert_with(|| Exposure {
						alternate,
						files: BTreeSet::new(),
					})
					.files
					.insert(name);
			}
			continue;
		}
		let Some(item) = index.get(&key) else { continue };
		if !seen.insert(id) {
			continue;
		}
		let Some((kind, inner)) = item["inner"].as_object().and_then(|o| o.iter().next()) else {
			continue;
		};
		let name = match kind.as_str() {
			"impl" => match inner["trait"]["path"].as_str() {
				Some(t) => format!("<impl {t}>"),
				None => "<impl>".to_string(),
			},
			_ => item["name"]
				.as_str()
				.or_else(|| inner["name"].as_str())
				.unwrap_or_default()
				.to_string(),
		};
		let path = paths
			.get(&key)
			.and_then(|p| p["path"].as_array())
			.map(|p| p.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("::"))
			.unwrap_or_else(|| match (from.is_empty(), name.is_empty()) {
				(true, _) => name,
				(false, true) => from,
				(false, false) => format!("{from}::{name}"),
			});
		// Children of this item that are part of the API: public module members, public
		// fields and inherent methods, and every variant, trait item, and trait impl item.
		let mut children: Vec<u64> = Vec::new();
		match kind.as_str() {
			"module" => children.extend(ids(&inner["items"])),
			"struct" | "union" => {
				children.extend(ids(&inner["kind"]));
				children.extend(ids(&inner["fields"]));
				children.extend(impls(index, &inner["impls"]));
			}
			"enum" => {
				children.extend(ids(&inner["variants"]));
				children.extend(impls(index, &inner["impls"]));
			}
			"variant" => children.extend(ids(&inner["kind"])),
			"trait" | "impl" => children.extend(ids(&inner["items"])),
			"use" => children.extend(inner["id"].as_u64()),
			_ => {}
		}
		for child in children {
			match index.get(&child.to_string()) {
				Some(c) if !matches!(c["visibility"].as_str(), Some("public" | "default")) => {}
				_ => stack.push((child, path.clone(), Position::default())),
			}
		}
		let mut named = Vec::new();
		references(&names, inner, &Position::default(), &mut named);
		stack.extend(named.into_iter().map(|(id, at)| (id, path.clone(), at)));
	}
	Ok(found)
}

/// The file name of the artifact rustdoc read external crate `id` from.
fn artifact(crates: &serde_json::Map<String, Value>, id: u64) -> Option<String> {
	let path = crates.get(&id.to_string())?["path"].as_str()?;
	Some(Path::new(path).file_name()?.to_str()?.to_string())
}

/// The workspace wrapper Cargo runs from `root`, empty for none: `RUSTC_WORKSPACE_WRAPPER`, or
/// else `build.rustc-workspace-wrapper`, which, as a path with a `/`, is relative to the directory
/// holding the `.cargo` that defines it (or `root`, for an environment variable or `--config`).
fn workspace_wrapper(root: &Path) -> Result<std::ffi::OsString> {
	if let Some(wrapper) = std::env::var_os("RUSTC_WORKSPACE_WRAPPER") {
		return Ok(wrapper);
	}
	let output = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
		.args(["-Zunstable-options", "config", "get", "--show-origin"])
		.env("RUSTC_BOOTSTRAP", "1")
		.current_dir(root)
		.output()
		.context("running cargo config get")?;
	ensure!(
		output.status.success(),
		"cargo config get failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	let text = String::from_utf8(output.stdout).context("cargo config get printed invalid UTF-8")?;
	let Some(line) = text.lines().find(|l| l.starts_with("build.rustc-workspace-wrapper = ")) else {
		return Ok(Default::default());
	};
	let (setting, origin) = line
		.rsplit_once(" # ")
		.with_context(|| format!("cargo config get printed no origin: {line}"))?;
	let setting: toml::Table = toml::from_str(setting).with_context(|| format!("parsing {setting}"))?;
	let value = setting["build"]["rustc-workspace-wrapper"]
		.as_str()
		.context("build.rustc-workspace-wrapper is not a string")?;
	if !value.contains('/') {
		return Ok(value.into());
	}
	let base = match Path::new(origin).parent().and_then(Path::parent) {
		Some(dir) if Path::new(origin).is_absolute() => dir,
		_ => root,
	};
	Ok(base.join(value).into_os_string())
}

/// Every integer under `value`, which holds only item ids where this reads it.
fn ids(value: &Value) -> Vec<u64> {
	match value {
		Value::Number(n) => n.as_u64().into_iter().collect(),
		Value::Array(a) => a.iter().flat_map(ids).collect(),
		Value::Object(o) => o.values().flat_map(ids).collect(),
		_ => Vec::new(),
	}
}

/// The impls in `list` a caller writes against: not auto-trait or blanket ones, which the
/// compiler or another crate provides for every type.
fn impls(index: &serde_json::Map<String, Value>, list: &Value) -> Vec<u64> {
	ids(list)
		.into_iter()
		.filter(|id| {
			let imp = &index.get(&id.to_string()).map_or(&Value::Null, |i| &i["inner"]["impl"]);
			imp["is_synthetic"] != true && imp["blanket_impl"].is_null()
		})
		.collect()
}

struct Names<'a> {
	paths: &'a Map<String, Value>,
	crates: &'a Map<String, Value>,
}

#[derive(Clone, Default)]
struct Position {
	exact: String,
	alternate: Option<String>,
}

impl Position {
	fn step(&self, exact: &dyn std::fmt::Display, alternate: Option<&str>) -> Self {
		let append = |path: &str, step: &dyn std::fmt::Display| {
			if path.is_empty() {
				step.to_string()
			} else {
				format!("{path}.{step}")
			}
		};
		Self {
			exact: append(&self.exact, exact),
			alternate: match alternate {
				Some(step) => Some(append(self.alternate.as_deref().unwrap_or(&self.exact), &step)),
				None => self.alternate.as_deref().map(|path| append(path, exact)),
			},
		}
	}
}

/// Every path this item's own signature names (a type, trait, or bound), with where it names it
/// (such as `sig.inputs.1.1`), skipping the child lists the walk follows itself.
fn references(names: &Names, value: &Value, at: &Position, out: &mut Vec<(u64, Position)>) {
	match value {
		Value::Array(a) => {
			for (i, v) in a.iter().enumerate() {
				let child = match unordered(names, &at.exact, v) {
					Some(key) => at.step(&key.exact, key.alternate.as_deref()),
					None => at.step(&i, None),
				};
				references(names, v, &child, out);
			}
		}
		Value::Object(o) => {
			if o.get("path").is_some_and(Value::is_string)
				&& let Some(id) = o.get("id").and_then(Value::as_u64)
			{
				out.push((id, at.clone()));
			}
			for (key, v) in o {
				if !matches!(
					key.as_str(),
					"items" | "impls" | "variants" | "fields" | "implementations"
				) {
					references(names, v, &at.step(key, None), out);
				}
			}
		}
		_ => {}
	}
}

/// The key of an element of a list whose order means nothing, so reordering it moves no
/// position: a bound by its trait's path and normalized arguments, and a `where` predicate by the
/// generic it bounds.
fn unordered(names: &Names, at: &str, element: &Value) -> Option<Position> {
	let path = match at.rsplit('.').next()? {
		"bounds" | "impl_trait" => &element["trait_bound"]["trait"],
		"traits" => &element["trait"],
		"where_predicates" => {
			return element["bound_predicate"]["type"]["generic"]
				.as_str()
				.map(|g| Position {
					exact: format!("<{g}>"),
					alternate: None,
				});
		}
		_ => return None,
	};
	let name = path["path"].as_str()?;
	let key = |names| {
		let mut args = path["args"].clone();
		normalize_args(names, &mut args);
		let hash = Sha256::digest(args.to_string());
		format!("<{name}#{:02x}{:02x}{:02x}>", hash[0], hash[1], hash[2])
	};
	Some(if path["args"].is_null() {
		Position {
			exact: format!("<{name}>"),
			alternate: None,
		}
	} else {
		Position {
			exact: key(Some(names)),
			alternate: Some(key(None)),
		}
	})
}

/// Replace argument paths with their defining crate and module path. Neither item ids nor
/// the alias used to reach a type are stable across builds.
fn normalize_args(names: Option<&Names>, value: &mut Value) {
	match value {
		Value::Array(a) => a.iter_mut().for_each(|arg| normalize_args(names, arg)),
		Value::Object(o) => {
			let id = o.remove("id");
			if let Some(path @ Value::String(_)) = o.get_mut("path")
				&& let Some(names) = names
				&& let Some(id) = id.and_then(|id| id.as_u64())
				&& let Some(summary) = names.paths.get(&id.to_string())
				&& let Some((root, module_path)) = summary["path"].as_array().and_then(|p| p.split_first())
			{
				let defining_crate = summary["crate_id"]
					.as_u64()
					.and_then(|id| names.crates.get(&id.to_string()))
					.and_then(|krate| krate.get("name"))
					.unwrap_or(root);
				*path = serde_json::json!([defining_crate, module_path]);
			} else if names.is_none()
				&& let Some(Value::String(path)) = o.get_mut("path")
				&& let Some((_, last)) = path.rsplit_once("::")
			{
				*path = last.to_string();
			}
			o.values_mut().for_each(|arg| normalize_args(names, arg));
		}
		_ => {}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde_json::json;

	fn item(id: u64, name: Option<&str>, visibility: &str, inner: Value) -> (String, Value) {
		(
			id.to_string(),
			json!({"id": id, "crate_id": 0, "name": name, "visibility": visibility, "inner": inner}),
		)
	}

	fn path(id: u64) -> Value {
		json!({"resolved_path": {"path": "x", "id": id, "args": null}})
	}

	fn doc(items: Vec<(String, Value)>) -> Value {
		json!({
			"root": 0,
			"index": items.into_iter().collect::<serde_json::Map<_, _>>(),
			"paths": {
				"0": {"crate_id": 0, "path": ["lib"], "kind": "module"},
				"1": {"crate_id": 0, "path": ["lib", "S"], "kind": "struct"},
				"40": {"crate_id": 0, "path": ["lib", "Local"], "kind": "struct"},
				"50": {"crate_id": 0, "path": ["lib", "inbound", "Frame"], "kind": "struct"},
				"51": {"crate_id": 0, "path": ["lib", "outbound", "Frame"], "kind": "struct"},
				"100": {"crate_id": 1, "path": ["pubdep", "P"], "kind": "struct"},
				"110": {"crate_id": 7, "path": ["pubdep", "P"], "kind": "struct"},
				"111": {"crate_id": 7, "path": ["pubdep", "relocated", "P"], "kind": "struct"},
				"101": {"crate_id": 2, "path": ["privdep", "Q"], "kind": "struct"},
				"102": {"crate_id": 3, "path": ["traitdep", "T"], "kind": "trait"},
				"103": {"crate_id": 4, "path": ["blanket", "B"], "kind": "trait"},
				"104": {"crate_id": 5, "path": ["reexported", "R"], "kind": "struct"},
				"105": {"crate_id": 6, "path": ["hidden", "H"], "kind": "struct"},
			},
			"external_crates": {
				"1": {"name": "pubdep", "path": "/t/deps/libpubdep-1.rmeta"},
				"2": {"name": "privdep", "path": "/t/deps/libprivdep-2.rmeta"},
				"3": {"name": "traitdep", "path": "/t/deps/libtraitdep-3.rmeta"},
				"4": {"name": "blanket", "path": "/t/deps/libblanket-4.rmeta"},
				"5": {"name": "reexported", "path": "/t/deps/libreexported-5.rmeta"},
				"6": {"name": "hidden", "path": "/t/deps/libhidden-6.rmeta"},
				"7": {"name": "pubdep", "path": "/t/deps/libpubdep-7.rmeta"},
			},
		})
	}

	#[test]
	fn reads_package_ids() {
		let registry = instance("registry+https://github.com/rust-lang/crates.io-index#http@0.2.12").unwrap();
		assert_eq!(
			(registry.package.as_str(), registry.version.to_string(), registry.path),
			("http", "0.2.12".into(), false)
		);
		let named = instance("path+file:///w/crates/types#core-types@0.1.0").unwrap();
		assert_eq!((named.package.as_str(), named.path), ("core-types", true));
		let implied = instance("path+file:///w/core-types#0.1.0").unwrap();
		assert_eq!(
			(implied.package.as_str(), implied.version.to_string()),
			("core-types", "0.1.0".into())
		);
	}

	#[test]
	fn walks_only_what_callers_can_name() {
		let doc = doc(vec![
			item(
				0,
				Some("lib"),
				"public",
				json!({"module": {"items": [1, 2, 3, 4, 5, 6, 7, 9]}}),
			),
			// pub struct S { pub p: pubdep::P, q: privdep::Q } with a trait impl and a blanket impl.
			item(
				1,
				Some("S"),
				"public",
				json!({"struct": {"kind": {"plain": {"fields": [10, 11]}}, "impls": [12, 13, 14]}}),
			),
			item(10, Some("p"), "public", json!({"struct_field": path(100)})),
			item(11, Some("q"), "crate", json!({"struct_field": path(101)})),
			item(
				12,
				None,
				"default",
				json!({"impl": {"trait": {"path": "T", "id": 102}, "for": path(1), "items": [], "is_synthetic": false, "blanket_impl": null}}),
			),
			item(
				13,
				None,
				"default",
				json!({"impl": {"trait": {"path": "B", "id": 103}, "for": path(1), "items": [], "is_synthetic": false, "blanket_impl": {"generic": "T"}}}),
			),
			// An inherent impl whose private method takes a privdep type.
			item(
				14,
				None,
				"default",
				json!({"impl": {"trait": null, "for": path(1), "items": [15], "is_synthetic": false, "blanket_impl": null}}),
			),
			item(
				15,
				Some("m"),
				"crate",
				json!({"function": {"sig": {"inputs": [["q", path(101)]]}}}),
			),
			// pub use reexported::R;
			item(
				2,
				None,
				"public",
				json!({"use": {"source": "reexported::R", "name": "R", "id": 104}}),
			),
			// A private module whose `pub` items no caller can reach.
			item(3, Some("private"), "crate", json!({"module": {"items": [30]}})),
			item(
				30,
				Some("g"),
				"public",
				json!({"function": {"sig": {"inputs": [["q", path(101)]]}}}),
			),
			// pub fn f() -> Local, where Local is unnameable but reachable.
			item(
				4,
				Some("f"),
				"public",
				json!({"function": {"sig": {"output": path(40)}}}),
			),
			item(
				40,
				Some("Local"),
				"crate",
				json!({"struct": {"kind": {"plain": {"fields": [41]}}, "impls": []}}),
			),
			item(41, Some("h"), "public", json!({"struct_field": path(105)})),
			// pub fn send(p: pubdep::P), which names pubdep apart from S's field.
			item(
				5,
				Some("send"),
				"public",
				json!({"function": {"sig": {"inputs": [["p", path(100)]]}}}),
			),
			// pub fn encode(e: impl traitdep::T + pubdep::P), whose bounds key by trait path.
			item(
				7,
				Some("encode"),
				"public",
				json!({"function": {"sig": {"inputs": [["e", {"impl_trait": [
					{"trait_bound": {"trait": {"path": "traitdep::T", "id": 102}, "generic_params": [], "modifier": "none"}},
					{"trait_bound": {"trait": {"path": "pubdep::P", "id": 100}, "generic_params": [], "modifier": "none"}},
				]}]]}}}),
			),
			// pub fn merge(dst: pubdep::P, src: pubdep::P), whose two uses count apart.
			item(
				6,
				Some("merge"),
				"public",
				json!({"function": {"sig": {"inputs": [["dst", path(100)], ["src", path(100)]]}}}),
			),
			item(
				9,
				Some("C"),
				"public",
				json!({"constant": {"type": {"primitive": "u8"}}}),
			),
		]);
		let expected: BTreeMap<String, BTreeSet<String>> = [
			("lib::R", "libreexported-5.rmeta"),
			("lib::Local::h at resolved_path", "libhidden-6.rmeta"),
			("lib::S::<impl T> at trait", "libtraitdep-3.rmeta"),
			("lib::S::p at resolved_path", "libpubdep-1.rmeta"),
			("lib::send at sig.inputs.0.1.resolved_path", "libpubdep-1.rmeta"),
			(
				"lib::encode at sig.inputs.0.1.impl_trait.<traitdep::T>.trait_bound.trait",
				"libtraitdep-3.rmeta",
			),
			(
				"lib::encode at sig.inputs.0.1.impl_trait.<pubdep::P>.trait_bound.trait",
				"libpubdep-1.rmeta",
			),
			("lib::merge at sig.inputs.0.1.resolved_path", "libpubdep-1.rmeta"),
			("lib::merge at sig.inputs.1.1.resolved_path", "libpubdep-1.rmeta"),
		]
		.into_iter()
		.map(|(item, file)| (item.to_string(), BTreeSet::from([file.to_string()])))
		.collect();
		let files = exposed(&doc)
			.unwrap()
			.into_iter()
			.map(|(key, exposure)| (key, exposure.files))
			.collect::<BTreeMap<_, _>>();
		assert_eq!(expected, files);
	}

	#[test]
	fn reordered_bounds_keep_their_positions() {
		let bound = |path: &str, id: u64| json!({"trait_bound": {"trait": {"path": path, "id": id}, "generic_params": [], "modifier": "none"}});
		let encode = |bounds: Vec<Value>| {
			exposed(&doc(vec![
				item(0, Some("lib"), "public", json!({"module": {"items": [1]}})),
				item(
					1,
					Some("f"),
					"public",
					json!({"function": {
						"sig": {"inputs": [["e", {"impl_trait": bounds.clone()}]]},
						"generics": {"params": [], "where_predicates": [
							{"bound_predicate": {"type": {"generic": "U"}, "bounds": bounds.clone()}},
							{"bound_predicate": {"type": {"generic": "T"}, "bounds": bounds}},
						]},
					}}),
				),
			]))
			.unwrap()
		};
		let (a, b) = (bound("traitdep::T", 102), bound("pubdep::P", 100));
		assert_eq!(encode(vec![a.clone(), b.clone()]), encode(vec![b, a]));

		// Two instantiations of one trait stay apart even when the arguments share their last name.
		let handle = |marker: &str, id: u64| {
			json!({"trait_bound": {"trait": {"path": "Handle", "id": 103, "args": {"angle_bracketed": {"args": [
				{"type": {"resolved_path": {"path": marker, "id": id, "args": null}}},
				{"type": {"resolved_path": {"path": "P", "id": 100, "args": null}}},
			], "constraints": []}}}, "generic_params": [], "modifier": "none"}})
		};
		let (dst, src) = (handle("inbound::Frame", 50), handle("outbound::Frame", 51));
		let inbound_keys = encode(vec![dst.clone()]);
		let keys = encode(vec![dst.clone(), src.clone()]);
		assert_eq!(keys, encode(vec![src, dst]));
		let pubdep = keys
			.values()
			.filter(|exposure| exposure.files.contains("libpubdep-1.rmeta"))
			.count();
		// Each bound's `P` in the parameter and in both `where` predicates.
		assert_eq!(pubdep, 6);
		// The inbound bound's dependency moves versions and is respelled through an alias.
		let inbound = |id: u64| {
			let mut bound = handle("Frame", 50);
			bound["trait_bound"]["trait"]["args"]["angle_bracketed"]["args"][1]["type"]["resolved_path"] =
				json!({"path": "alternate::P", "id": id, "args": null});
			bound
		};

		// A type may move to a new defining module under the same public name.
		let mut relocated = encode(vec![inbound(111)]);
		assert_ne!(
			relocated.keys().collect::<Vec<_>>(),
			inbound_keys.keys().collect::<Vec<_>>()
		);
		align(&inbound_keys, &mut relocated);
		assert_eq!(
			relocated.keys().collect::<Vec<_>>(),
			inbound_keys.keys().collect::<Vec<_>>()
		);
		let mut ambiguous = encode(vec![inbound(111), handle("outbound::Frame", 51)]);
		let exact: Vec<_> = ambiguous.keys().cloned().collect();
		align(&keys, &mut ambiguous);
		assert_eq!(ambiguous.keys().cloned().collect::<Vec<_>>(), exact);

		let moved = encode(vec![inbound(110), handle("outbound::Frame", 51)]);
		let mut expected = keys;
		for (position, exposure) in &mut expected {
			if exposure.files.contains("libpubdep-1.rmeta") && inbound_keys.contains_key(position) {
				exposure.files = BTreeSet::from(["libpubdep-7.rmeta".into()]);
			}
		}
		assert_eq!(moved, expected);
	}
}
