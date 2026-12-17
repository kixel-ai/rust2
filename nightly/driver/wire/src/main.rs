//! Cargo workspace wrapper and atomic wire lock commands.
#![feature(rustc_private)]
extern crate rustc_ast;
extern crate rustc_ast_pretty;
extern crate rustc_attr_ir;
extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_lexer;
extern crate rustc_middle;
extern crate rustc_span;

mod adapters;
mod auth;
mod collect;
mod hang;
mod http;
mod lower;
mod names;
mod object;
mod openapi;
mod time;
mod verify;

use rust2_driver::{cargo, rustc::Invocation};
use rust2_wire::{
	Definition, Direction, Lock,
	http::{Api, Routes},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs, io::Write};

const KEY: &str = "RUST2_WIRE_RUN";
const ROUTER: &str = "RUST2_WIRE_ROUTER";
const WEBHOOKS: &str = "RUST2_WIRE_WEBHOOKS";
const USAGE: &str = "usage: rust2-wire (lock|check|openapi) [--manifest-path Cargo.toml] [--router crate::routes [--webhooks crate::deliveries]] [-- <cargo check arguments>]";

#[derive(PartialEq, Serialize, Deserialize)]
struct Entry {
	site: String,
	dependencies: Vec<(String, Dependency)>,
	schema: Result<Definition, String>,
}

// Compiler identities are local to this run. Only display names enter the lock.
#[derive(PartialEq, Serialize, Deserialize)]
struct Dependency {
	site: String,
	origin: Origin,
}

#[derive(PartialEq, Serialize, Deserialize)]
enum Origin {
	Local,
	External(u64),
	Contract(u64),
	Time(Vec<PathBuf>),
}

#[derive(Serialize, Deserialize)]
struct Boundary {
	errors: BTreeSet<String>,
	routes: Routes,
	deps: BTreeMap<Direction, BTreeMap<String, Dependency>>,
	url_deps: BTreeMap<String, Dependency>,
	extractors: BTreeMap<String, http::Extractors>,
}

#[derive(Serialize, Deserialize)]
struct Sidecar {
	boundaries: BTreeMap<String, Result<Boundary, String>>,
	krate: u64,
	primary: bool,
	contracts: BTreeSet<String>,
	types: BTreeMap<Direction, BTreeMap<String, Entry>>,
}

fn main() -> ExitCode {
	let args: Vec<_> = env::args().collect();
	if let Some(invocation) = Invocation::detect(&args) {
		return invocation.run("rust2-wire", args, |args, _| {
			// In cargo check, build scripts are linked host binaries. Cargo sets
			// CARGO_BIN_NAME for ordinary binaries, including build_script_*.
			let build_script = env::var_os("CARGO_BIN_NAME").is_none()
				&& args.windows(2).any(|a| a[0] == "--crate-type" && a[1] == "bin")
				&& args.iter().any(|a| {
					a.strip_prefix("--emit=")
						.is_some_and(|kinds| kinds.split(',').any(|kind| kind == "link"))
				});
			if build_script || !args.iter().any(|a| a == "--crate-name") {
				return Ok(None);
			}
			if env::var_os(ROUTER).is_some()
				&& env::var_os("CARGO_PRIMARY_PACKAGE").is_none()
				&& !args.windows(2).any(|a| a == ["--crate-name", "moq_auth"])
				&& !env::var_os("CARGO_MANIFEST_DIR")
					.zip(env::var_os("RUST2_WIRE_WORKSPACE"))
					.is_some_and(|(dir, root)| PathBuf::from(dir).starts_with(root))
			{
				return Ok(None);
			}
			Ok(Some(Box::new(collect::Collector::default())))
		});
	}
	match run(&args[1..]) {
		Ok(()) => ExitCode::SUCCESS,
		Err(e) => {
			eprintln!("rust2-wire: {e}");
			ExitCode::FAILURE
		}
	}
}

type Error = Box<dyn std::error::Error>;
fn run(args: &[String]) -> Result<(), Error> {
	let Some((action, rest)) = args.split_first() else {
		return Err(USAGE.into());
	};
	let check = match action.as_str() {
		"check" => true,
		"lock" | "openapi" => false,
		"--help" | "-h" => {
			println!("{USAGE}");
			return Ok(());
		}
		_ => return Err(USAGE.into()),
	};
	let (mut manifest, mut router, mut webhooks) = (None, None, None);
	let mut extra = rest;
	while let [flag, tail @ ..] = extra {
		if flag == "--" {
			extra = tail;
			break;
		}
		let [value, tail @ ..] = tail else {
			return Err(USAGE.into());
		};
		match flag.as_str() {
			"--manifest-path" if manifest.is_none() => manifest = Some(PathBuf::from(value)),
			"--router" if router.is_none() => router = Some(value),
			"--webhooks" if webhooks.is_none() => webhooks = Some(value),
			_ => return Err(USAGE.into()),
		}
		extra = tail;
	}
	if router.is_none() && (webhooks.is_some() || action == "openapi") {
		return Err(USAGE.into());
	}
	let manifest = manifest.unwrap_or_else(|| PathBuf::from("Cargo.toml"));
	let manifest = manifest.canonicalize()?;
	let path = manifest.with_file_name("wire.json");
	let run = tempfile::tempdir()?;
	let mut cmd = cargo::command();
	if router.is_some() {
		// HTTP contracts can refer to path dependencies outside the selected workspace.
		cargo::Wrap::All.apply(&mut cmd, &rust2_driver::launch::exe()?);
		cmd.env("RUST2_WIRE_WORKSPACE", cargo::workspace_root(Some(&manifest))?);
	} else {
		cargo::Wrap::Workspace.apply(&mut cmd, &rust2_driver::launch::exe()?);
	}
	for (key, name) in [(ROUTER, router), (WEBHOOKS, webhooks)] {
		cmd.env_remove(key);
		if let Some(name) = name {
			cmd.env(key, name);
		}
	}
	let mut child = cmd
		.arg("check")
		.arg("--manifest-path")
		.arg(&manifest)
		.arg("--target-dir")
		.arg(cargo::target_dir(
			if router.is_some() {
				"rust2-wire-http"
			} else {
				"rust2-wire"
			},
			Some(&manifest),
		)?)
		.args(extra)
		.env(KEY, run.path())
		.arg("--message-format=json-render-diagnostics")
		.stdout(std::process::Stdio::piped())
		.spawn()?;
	let modes = time::features(std::io::BufReader::new(child.stdout.take().expect("piped")));
	let status = child.wait()?;
	let modes = modes?;
	if !status.success() {
		return Err("cargo check failed".into());
	}
	// A build dependency can have a different feature set. Follow the compiler
	// identity of each edge before coalescing the reachable wire names.
	let mut entries = BTreeMap::new();
	let mut contracts = BTreeSet::new();
	let mut roots = BTreeSet::new();
	let mut api = Api::default();
	let mut boundaries = BTreeMap::new();
	let mut extractors = BTreeMap::new();
	let mut url_pending = vec![];
	let mut pending = vec![];
	let mut errors = BTreeSet::new();
	for file in fs::read_dir(run.path())? {
		let side: Sidecar = serde_json::from_slice(&fs::read(file?.path())?)?;
		for (kind, boundary) in side.boundaries {
			if boundaries.insert(kind.clone(), (side.krate, boundary?)).is_some() {
				return Err(format!("ambiguous constructor {kind}").into());
			}
		}
		contracts.extend(side.contracts.into_iter().map(|name| (side.krate, name)));
		for (dir, types) in side.types {
			for (name, entry) in types {
				let key = (side.krate, dir, name);
				if side.primary && router.is_none() {
					roots.insert(key.clone());
				}
				entries.entry(key).or_insert_with(Vec::new).push(entry);
			}
		}
	}
	for (kind, selected, routes, dir) in [
		(ROUTER, router, &mut api.paths, Direction::Input),
		(WEBHOOKS, webhooks, &mut api.webhooks, Direction::Output),
	] {
		if let Some(name) = selected {
			let (krate, boundary) = boundaries
				.remove(kind)
				.ok_or_else(|| format!("no selected router function {name}"))?;
			*routes = boundary.routes;
			for (id, input) in boundary.extractors {
				if let Some(prev) = extractors.insert(id.clone(), input) {
					return Err(format!("{}: duplicate operationId {id}", prev.site).into());
				}
			}
			if !boundary.url_deps.is_empty() {
				url_pending.push((krate, dir, boundary.url_deps.into_iter().collect()));
			}
			errors.extend(boundary.errors);
			for (dir, deps) in boundary.deps {
				pending.push((krate, dir, deps.into_iter().collect::<Vec<_>>()));
			}
		}
	}
	if router.is_none() && roots.is_empty() {
		return Err("no serde roots in the selected targets".into());
	}
	let mut lock = Lock::new();
	let mut sites = BTreeMap::new();
	let mut visited = BTreeSet::new();
	let mut body_types = None;
	loop {
		if let Some((krate, dir, dependencies)) = pending.pop() {
			let types = lock.entry(dir).or_default();
			for (dep, Dependency { site, origin }) in dependencies {
				let source = match origin {
					Origin::Local => krate,
					Origin::External(id) => id,
					Origin::Contract(id) => {
						if !contracts.contains(&(id, dep.clone())) {
							errors.insert(format!("{site}: unverified workspace codec {dep}"));
						}
						continue;
					}
					Origin::Time(paths) => {
						let schema = paths
							.iter()
							.find_map(|path| modes.get(path))
							.and_then(|mode| time::definition(&dep, *mode, dir));
						let Some(schema) = schema else {
							errors.insert(format!("{site}: no compiled time schema for {dep}"));
							continue;
						};
						if types.get(&dep).is_some_and(|old| *old != schema) {
							errors.insert(format!("{site}: conflicting representations of {dep}"));
						} else {
							types.insert(dep.clone(), schema);
							sites.insert((dir, dep), site);
						}
						continue;
					}
				};
				let dependency = (source, dir, dep.clone());
				if entries.contains_key(&dependency) {
					roots.insert(dependency);
				} else if !visited.contains(&dependency) {
					errors.insert(format!("{site}: no workspace {dir:?} schema for {dep}"));
				}
			}
			continue;
		}
		let Some(key) = roots.pop_first() else {
			if url_pending.is_empty() {
				break;
			}
			// Retain JSON layouts only for definitions also reachable from a body.
			body_types = Some(sites.keys().cloned().collect::<BTreeSet<_>>());
			pending = std::mem::take(&mut url_pending);
			continue;
		};
		visited.insert(key.clone());
		let (krate, dir, name) = &key;
		let dir = *dir;
		for entry in entries.remove(&key).expect("only existing roots are queued") {
			let wire = (dir, name.clone());
			let schema = match entry.schema {
				Ok(schema) => schema,
				Err(e) => {
					errors.insert(e);
					continue;
				}
			};
			let types = lock.entry(dir).or_default();
			if let Some(previous) = types.get(name)
				&& (previous != &schema || sites[&wire] != entry.site)
			{
				errors.insert(format!("{}: ambiguous workspace type {wire:?}", entry.site));
				continue;
			}
			types.insert(name.clone(), schema);
			sites.insert(wire, entry.site);
			pending.push((*krate, dir, entry.dependencies));
		}
	}
	if !errors.is_empty() {
		return Err(errors.into_iter().collect::<Vec<_>>().join("\n").into());
	}
	http::resolve(&mut api, &lock, &extractors)?;
	if let Some(body_types) = body_types {
		for (&dir, types) in &mut lock {
			types.retain(|name, _| body_types.contains(&(dir, name.clone())));
		}
		lock.retain(|_, types| !types.is_empty());
	}
	let mut graphs = BTreeMap::new();
	for (&dir, types) in &lock {
		for (name, def) in types {
			let key = (dir, name.clone());
			let graph = def
				.shape
				.graph(types)
				.map_err(|e| format!("{}: {name} {dir:?} {e}", sites[&key]))?;
			graphs.insert(key, graph);
		}
	}
	let document = router
		.map(|_| openapi::document(&api, &lock, &extractors))
		.transpose()?;
	if action == "openapi" {
		println!("{}", serde_json::to_string_pretty(&document)?);
	} else if check {
		let bytes = fs::read(&path)?;
		let mut breaks = Vec::new();
		let old: Lock = if router.is_some() {
			let old: Api = serde_json::from_slice(&bytes)?;
			breaks.extend(
				old.changes(&api)
					.into_iter()
					.map(|change| format!("{}: {change}", path.display())),
			);
			old.schemas
		} else {
			serde_json::from_slice(&bytes)?
		};
		for (dir, types) in old {
			for (name, old) in &types {
				let Some(new) = lock.get(&dir).and_then(|m| m.get(name)) else {
					// HTTP roots are operations. Dropping a possible status can
					// make a whole response graph unreachable without a break.
					if router.is_none() {
						breaks.push(format!("{}: removed {dir:?} {name}", path.display()));
					}
					continue;
				};
				let site = &sites[&(dir, name.clone())];
				let graph = &graphs[&(dir, name.clone())];
				for change in old.shape.graph(&types)?.changes(graph, dir) {
					breaks.push(format!("{site}: {name} {dir:?} {change}"));
				}
				if old.parameters != new.parameters {
					breaks.push(format!("{site}: {name} changed parameters"));
				}
				for change in old.shape.changes(&new.shape, dir) {
					breaks.push(format!("{site}: {name} {dir:?} {change:?}"));
				}
			}
		}
		if !breaks.is_empty() {
			return Err(breaks.join("\n").into());
		}
	} else {
		let mut file = tempfile::NamedTempFile::new_in(path.parent().ok_or("missing manifest directory")?)?;
		if router.is_some() {
			api.schemas = lock;
			serde_json::to_writer_pretty(&mut file, &api)?;
		} else {
			serde_json::to_writer_pretty(&mut file, &lock)?;
		}
		writeln!(file)?;
		file.persist(path)?;
	}
	Ok(())
}
