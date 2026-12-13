//! Cargo workspace wrapper and atomic wire lock commands.
#![feature(rustc_private)]
extern crate rustc_ast;
extern crate rustc_ast_pretty;
extern crate rustc_attr_ir;
extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_span;

mod adapters;
mod collect;
mod lower;
mod time;

use rust2_driver::{cargo, rustc::Invocation};
use rust2_wire::{Definition, Direction, Lock, Shape};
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
	dependencies: BTreeMap<String, String>,
	schema: Result<Definition, String>,
}

#[derive(Serialize, Deserialize)]
struct Sidecar {
	primary: bool,
	types: BTreeMap<Direction, BTreeMap<String, Entry>>,
}

fn main() -> ExitCode {
	let args: Vec<_> = env::args().collect();
	if let Some(invocation) = Invocation::detect(&args) {
		return invocation.run("rust2-wire", args, |args, _| {
			if args
				.windows(2)
				.any(|a| a[0] == "--crate-name" && a[1].starts_with("build_script_"))
				|| !args.iter().any(|a| a == "--crate-name")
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
	let mut entries = BTreeMap::new();
	let mut roots = BTreeSet::new();
	for file in fs::read_dir(run.path())? {
		let side: Sidecar = serde_json::from_slice(&fs::read(file?.path())?)?;
		for (dir, types) in side.types {
			for (name, entry) in types {
				let key = (dir, name);
				if side.primary {
					roots.insert(key.clone());
				}
				if let Some(previous) = entries.get(&key) {
					if previous == &entry {
						continue;
					}
					return Err(format!("ambiguous workspace type {key:?}").into());
				}
				entries.insert(key, entry);
			}
		}
	}
	if roots.is_empty() {
		return Err("no serde roots in the selected targets".into());
	}
	let mut lock = Lock::new();
	let mut sites = BTreeMap::new();
	let mut errors = BTreeSet::new();
	while let Some((dir, name)) = roots.pop_first() {
		let Some(entry) = entries.remove(&(dir, name.clone())) else {
			continue;
		};
		sites.insert((dir, name.clone()), entry.site);
		for (dep, site) in entry.dependencies {
			let key = (dir, dep.clone());
			if !sites.contains_key(&key)
				&& !entries.contains_key(&key)
				&& let Some(entry) = time::definition(&dep, &site, &modes)
			{
				entries.insert(key.clone(), entry);
			}
			if entries.contains_key(&key) {
				roots.insert(key);
			} else if !sites.contains_key(&key) {
				errors.insert(format!("{site}: no workspace {dir:?} schema for {dep}"));
			}
		}
		match entry.schema {
			Ok(schema) => {
				lock.entry(dir).or_default().insert(name, schema);
			}
			Err(e) => {
				errors.insert(e);
			}
		}
	}
	if !errors.is_empty() {
		return Err(errors.into_iter().collect::<Vec<_>>().join("\n").into());
	}
	let mut diverted = BTreeMap::new();
	for (&dir, types) in &lock {
		for (name, def) in types {
			let key = (dir, name.clone());
			let keys = def
				.shape
				.flattened_keys(types)
				.map_err(|e| format!("{}: {name} {dir:?} {e}", sites[&key]))?;
			diverted.insert(key, keys);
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
				for (variant, key) in diverted[&(dir, name.clone())].difference(&old.shape.flattened_keys(&types)?) {
					if let (Some(variant), Shape::Enum(_, tagged)) = (variant, &old.shape)
						&& !tagged.variants.contains_key(*variant)
					{
						continue;
					}
					breaks.push(format!("{site}: {name} {dir:?} key {key} shadows flattened data"));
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
