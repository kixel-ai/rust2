//! Rustdoc JSON for each checked crate, from one shared `cargo doc` per side, and the
//! dependencies its public API exposes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use semver::Version;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// What `cargo-semver-checks` passes rustdoc, so its lints see the items they expect.
const FLAGS: &str =
	"-Z unstable-options --document-private-items --document-hidden-items --output-format=json --cap-lints=allow";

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

/// The packages a crate depends on through normal dependencies, transitively, as resolved:
/// for each library name rustdoc can report, each package defining it and its highest version.
pub type Graph = BTreeMap<String, BTreeMap<String, Version>>;

/// One crate's documented API.
pub struct Doc {
	pub json: PathBuf,
	pub graph: Graph,
}

/// Where and how one side builds.
pub struct Side<'a> {
	/// The workspace root, where cargo runs so rustup picks the workspace's toolchain.
	pub root: &'a Path,
	pub manifest: PathBuf,
	pub target: PathBuf,
	/// Build from the lockfile as is.
	pub locked: bool,
	/// The host triple, whose dependencies the graph follows.
	pub host: &'a str,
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
/// one for each crate keeping its private features off; then read each one's dependency graph.
pub fn build(side: &Side, crates: &[Request]) -> Result<BTreeMap<String, Doc>> {
	let doc = |packages: &[&Request], features: Option<&[&str]>| -> Result<()> {
		let mut cargo = side.cargo(&["doc", "--lib", "--no-deps"]);
		cargo
			.arg("--target-dir")
			.arg(&side.target)
			.env("RUSTC_BOOTSTRAP", "1")
			.env("RUSTDOCFLAGS", FLAGS)
			.stdout(Stdio::null());
		if !side.locked {
			// Published code built anew, whose warnings a newer toolchain or `-D warnings` must not fail.
			cargo.env("RUSTFLAGS", "--cap-lints=allow");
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
		let status = cargo.status().context("running cargo doc")?;
		let names: Vec<&str> = packages.iter().map(|k| k.name).collect();
		ensure!(status.success(), "cargo doc failed for {}", names.join(", "));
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
	let mut graphs = graphs(side, crates)?;
	let mut built = BTreeMap::new();
	for krate in crates {
		let json = side.target.join("doc").join(format!("{}.json", krate.lib));
		ensure!(json.is_file(), "cargo doc wrote no {}", json.display());
		let graph = graphs.remove(krate.name).expect("every crate has a graph");
		built.insert(krate.name.to_string(), Doc { json, graph });
	}
	Ok(built)
}

#[derive(Deserialize)]
struct Resolved {
	packages: Vec<ResolvedPackage>,
	workspace_members: Vec<String>,
	resolve: Resolve,
}

#[derive(Deserialize)]
struct ResolvedPackage {
	id: String,
	name: String,
	version: Version,
	targets: Vec<ResolvedTarget>,
}

#[derive(Deserialize)]
struct ResolvedTarget {
	name: String,
	kind: Vec<String>,
}

#[derive(Deserialize)]
struct Resolve {
	nodes: Vec<Node>,
}

#[derive(Deserialize)]
struct Node {
	id: String,
	deps: Vec<NodeDep>,
}

#[derive(Deserialize)]
struct NodeDep {
	pkg: String,
	dep_kinds: Vec<DepKind>,
}

#[derive(Deserialize)]
struct DepKind {
	kind: Option<String>,
}

/// Each crate's [`Graph`], from one resolving `cargo metadata` on `side`.
fn graphs(side: &Side, crates: &[Request]) -> Result<BTreeMap<String, Graph>> {
	let output = side
		.cargo(&["metadata", "--format-version", "1", "--filter-platform", side.host])
		.output()
		.context("running cargo metadata")?;
	ensure!(
		output.status.success(),
		"cargo metadata failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	let resolved: Resolved = serde_json::from_slice(&output.stdout).context("parsing cargo metadata")?;
	let packages: BTreeMap<&str, &ResolvedPackage> = resolved.packages.iter().map(|p| (p.id.as_str(), p)).collect();
	let nodes: BTreeMap<&str, &Node> = resolved.resolve.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
	let mut out = BTreeMap::new();
	for krate in crates {
		let start = resolved
			.workspace_members
			.iter()
			.find(|id| {
				packages
					.get(id.as_str())
					.is_some_and(|p| p.name == krate.name && p.version == *krate.version)
			})
			.with_context(|| format!("cargo metadata lists no {} {}", krate.name, krate.version))?;
		let mut seen = BTreeSet::from([start.as_str()]);
		let mut stack = vec![start.as_str()];
		let mut graph = Graph::new();
		while let Some(id) = stack.pop() {
			for dep in nodes.get(id).map_or(&[][..], |n| &n.deps[..]) {
				// Only normal dependencies reach an API; build scripts and tests do not.
				if !dep.dep_kinds.iter().any(|k| k.kind.is_none()) || !seen.insert(&dep.pkg) {
					continue;
				}
				stack.push(&dep.pkg);
				let package = packages[dep.pkg.as_str()];
				if let Some(lib) = package.targets.iter().find(|t| crate::api::has_api(&t.kind)) {
					let versions = graph.entry(lib.name.replace('-', "_")).or_default();
					let version = versions
						.entry(package.name.clone())
						.or_insert_with(|| package.version.clone());
					if package.version > *version {
						*version = package.version.clone();
					}
				}
			}
		}
		out.insert(krate.name.to_string(), graph);
	}
	Ok(out)
}

/// Document each published baseline in the unpacked archives' workspace at `scratch`, whose
/// members resolve each other through `[patch.crates-io]`, reusing a copy (and its graph)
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
		(json.with_extension("graph.json"), json)
	};
	let mut out = BTreeMap::new();
	let mut missing = Vec::new();
	for krate in crates {
		let (graph, json) = cached(krate);
		// The graph is written first, so a JSON present means both are.
		if json.is_file() {
			let graph = std::fs::read(&graph).with_context(|| format!("reading {}", graph.display()))?;
			let graph = serde_json::from_slice(&graph).context("parsing a cached graph")?;
			out.insert(krate.name.to_string(), Doc { json, graph });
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
		let (graph_path, json) = cached(krate);
		let doc = built.remove(krate.name).expect("every crate was built");
		// Each written aside and renamed, so a concurrent plan never reads half a file.
		let partial = |path: &Path| path.with_extension(format!("{}.partial", std::process::id()));
		std::fs::write(partial(&graph_path), serde_json::to_vec(&doc.graph)?)?;
		std::fs::rename(partial(&graph_path), &graph_path)?;
		std::fs::copy(&doc.json, partial(&json)).with_context(|| format!("caching {}", json.display()))?;
		std::fs::rename(partial(&json), &json)?;
		out.insert(krate.name.to_string(), Doc { json, graph: doc.graph });
	}
	Ok(out)
}

/// The toolchain `cargo` builds with in `dir`, as `rustc -vV` reports it, and its host triple.
pub fn toolchain(dir: &Path) -> Result<(String, String)> {
	let output = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
		.arg("-vV")
		.current_dir(dir)
		.output()
		.context("running rustc -vV")?;
	ensure!(output.status.success(), "rustc -vV failed");
	let text = String::from_utf8(output.stdout)?;
	let host = text
		.lines()
		.find_map(|l| l.strip_prefix("host: "))
		.context("rustc -vV names no host")?
		.to_string();
	Ok((text, host))
}

/// The external crates (by their extern name) whose items the crate's public API names:
/// reachable from its root through public items, their signatures, fields, variants, trait
/// items, and every non-blanket impl on them.
pub fn exposed(doc: &Value) -> Result<BTreeSet<String>> {
	let index = doc["index"].as_object().context("rustdoc JSON has no index")?;
	let paths = doc["paths"].as_object().context("rustdoc JSON has no paths")?;
	let crates = doc["external_crates"]
		.as_object()
		.context("rustdoc JSON has no external_crates")?;
	let root = doc["root"].as_u64().context("rustdoc JSON has no root")?;
	let mut seen = BTreeSet::new();
	let mut stack = vec![root];
	let mut found = BTreeSet::new();
	while let Some(id) = stack.pop() {
		if !seen.insert(id) {
			continue;
		}
		let key = id.to_string();
		let Some(item) = index.get(&key) else {
			// An item from another crate: its path summary names the crate.
			if let Some(krate) = paths.get(&key).and_then(|p| p["crate_id"].as_u64())
				&& krate != 0
				&& let Some(name) = crates.get(&krate.to_string()).and_then(|c| c["name"].as_str())
			{
				found.insert(name.to_string());
			}
			continue;
		};
		// An item another crate defines, inlined where this crate re-exports it.
		if let Some(krate) = item["crate_id"].as_u64().filter(|&k| k != 0) {
			if let Some(name) = crates.get(&krate.to_string()).and_then(|c| c["name"].as_str()) {
				found.insert(name.to_string());
			}
			continue;
		}
		let Some((kind, inner)) = item["inner"].as_object().and_then(|o| o.iter().next()) else {
			continue;
		};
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
				_ => stack.push(child),
			}
		}
		references(inner, &mut stack);
	}
	Ok(found)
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

/// Every path this item's own signature names (a type, trait, or bound), skipping the child
/// lists the walk follows itself.
fn references(value: &Value, out: &mut Vec<u64>) {
	match value {
		Value::Array(a) => a.iter().for_each(|v| references(v, out)),
		Value::Object(o) => {
			if o.get("path").is_some_and(Value::is_string)
				&& let Some(id) = o.get("id").and_then(Value::as_u64)
			{
				out.push(id);
			}
			for (key, v) in o {
				if !matches!(
					key.as_str(),
					"items" | "impls" | "variants" | "fields" | "implementations"
				) {
					references(v, out);
				}
			}
		}
		_ => {}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde_json::json;

	fn item(id: u64, visibility: &str, inner: Value) -> (String, Value) {
		(
			id.to_string(),
			json!({"id": id, "visibility": visibility, "inner": inner}),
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
				"100": {"crate_id": 1, "path": ["pubdep", "P"], "kind": "struct"},
				"101": {"crate_id": 2, "path": ["privdep", "Q"], "kind": "struct"},
				"102": {"crate_id": 3, "path": ["traitdep", "T"], "kind": "trait"},
				"103": {"crate_id": 4, "path": ["blanket", "B"], "kind": "trait"},
				"104": {"crate_id": 5, "path": ["reexported", "R"], "kind": "struct"},
				"105": {"crate_id": 6, "path": ["hidden", "H"], "kind": "struct"},
			},
			"external_crates": {
				"1": {"name": "pubdep"}, "2": {"name": "privdep"}, "3": {"name": "traitdep"},
				"4": {"name": "blanket"}, "5": {"name": "reexported"}, "6": {"name": "hidden"},
			},
		})
	}

	#[test]
	fn walks_only_what_callers_can_name() {
		let doc = doc(vec![
			item(0, "public", json!({"module": {"items": [1, 2, 3, 4, 9]}})),
			// pub struct S { pub p: pubdep::P, q: privdep::Q } with a trait impl and a blanket impl.
			item(
				1,
				"public",
				json!({"struct": {"kind": {"plain": {"fields": [10, 11]}}, "impls": [12, 13, 14]}}),
			),
			item(10, "public", json!({"struct_field": path(100)})),
			item(11, "crate", json!({"struct_field": path(101)})),
			item(
				12,
				"default",
				json!({"impl": {"trait": {"path": "T", "id": 102}, "for": path(1), "items": [], "is_synthetic": false, "blanket_impl": null}}),
			),
			item(
				13,
				"default",
				json!({"impl": {"trait": {"path": "B", "id": 103}, "for": path(1), "items": [], "is_synthetic": false, "blanket_impl": {"generic": "T"}}}),
			),
			// An inherent impl whose private method takes a privdep type.
			item(
				14,
				"default",
				json!({"impl": {"trait": null, "for": path(1), "items": [15], "is_synthetic": false, "blanket_impl": null}}),
			),
			item(
				15,
				"crate",
				json!({"function": {"sig": {"inputs": [["q", path(101)]]}}}),
			),
			// pub use reexported::R;
			item(2, "public", json!({"use": {"source": "reexported::R", "id": 104}})),
			// A private module whose `pub` items no caller can reach.
			item(3, "crate", json!({"module": {"items": [30]}})),
			item(
				30,
				"public",
				json!({"function": {"sig": {"inputs": [["q", path(101)]]}}}),
			),
			// pub fn f() -> Local, where Local is unnameable but reachable.
			item(4, "public", json!({"function": {"sig": {"output": path(40)}}})),
			item(
				40,
				"crate",
				json!({"struct": {"kind": {"plain": {"fields": [41]}}, "impls": []}}),
			),
			item(41, "public", json!({"struct_field": path(105)})),
			item(9, "public", json!({"constant": {"type": {"primitive": "u8"}}})),
		]);
		assert_eq!(
			exposed(&doc).unwrap(),
			BTreeSet::from(["pubdep", "traitdep", "reexported", "hidden"].map(String::from))
		);
	}
}
