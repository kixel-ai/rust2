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
mod lower;
mod object;
mod time;
mod verify;

use rust2_driver::{cargo, rustc::Invocation};
use rust2_wire::{Definition, Direction, Lock};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs, io::Write};

const KEY: &str = "RUST2_WIRE_RUN";
const USAGE: &str = "usage: rust2-wire (lock|check) [--manifest-path Cargo.toml] [-- <cargo check arguments>]";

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
struct Sidecar {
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
		"lock" => false,
		"--help" | "-h" => {
			println!("{USAGE}");
			return Ok(());
		}
		_ => return Err(USAGE.into()),
	};
	let (manifest, rest) = match rest {
		[flag, file, tail @ ..] if flag == "--manifest-path" => (PathBuf::from(file), tail),
		_ => (PathBuf::from("Cargo.toml"), rest),
	};
	let extra = match rest {
		[] => rest,
		[sep, tail @ ..] if sep == "--" => tail,
		_ => return Err(USAGE.into()),
	};
	let manifest = manifest.canonicalize()?;
	let path = manifest.with_file_name("wire.json");
	let run = tempfile::tempdir()?;
	let mut cmd = cargo::command();
	cargo::Wrap::Workspace.apply(&mut cmd, &rust2_driver::launch::exe()?);
	let mut child = cmd
		.arg("check")
		.arg("--manifest-path")
		.arg(&manifest)
		.arg("--target-dir")
		.arg(cargo::target_dir("rust2-wire", Some(&manifest))?)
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
	for file in fs::read_dir(run.path())? {
		let side: Sidecar = serde_json::from_slice(&fs::read(file?.path())?)?;
		contracts.extend(side.contracts.into_iter().map(|name| (side.krate, name)));
		for (dir, types) in side.types {
			for (name, entry) in types {
				let key = (side.krate, dir, name);
				if side.primary {
					roots.insert(key.clone());
				}
				entries.entry(key).or_insert_with(Vec::new).push(entry);
			}
		}
	}
	if roots.is_empty() {
		return Err("no serde roots in the selected targets".into());
	}
	let mut lock = Lock::new();
	let mut sites = BTreeMap::new();
	let mut errors = BTreeSet::new();
	let mut visited = BTreeSet::new();
	while let Some(key) = roots.pop_first() {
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
			for (dep, Dependency { site, origin }) in entry.dependencies {
				let source = match origin {
					Origin::Local => *krate,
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
		}
	}
	if !errors.is_empty() {
		return Err(errors.into_iter().collect::<Vec<_>>().join("\n").into());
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
	if check {
		let old: Lock = serde_json::from_slice(&fs::read(&path)?)?;
		let mut breaks = Vec::new();
		for (dir, types) in old {
			for (name, old) in &types {
				let Some(new) = lock.get(&dir).and_then(|m| m.get(name)) else {
					breaks.push(format!("{}: removed {dir:?} {name}", path.display()));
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
		serde_json::to_writer_pretty(&mut file, &lock)?;
		writeln!(file)?;
		file.persist(path)?;
	}
	Ok(())
}
