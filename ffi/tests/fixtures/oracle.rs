//! rust2-ffi's facts, checked against what the functions and drops they are proven of really
//! do: see `nightly/extract/oracle/mod.rs`.

use std::collections::BTreeSet;

use serde_json::Value;

use super::step;
use super::{cargo, package, run, scratch_export};

#[path = "../../../nightly/extract/oracle/mod.rs"]
mod generated;
use generated::Claim;

/// The export checks overflow whatever the profile says, so the native build does too.
const PROFILE: &str = "[profile.release]\noverflow-checks = true\n";

#[test]
fn gate() {
	facts("oracle", generated::GATE);
}

#[test]
#[ignore = "the nightly's fresh seed: `just ffi oracle`"]
fn nightly() {
	facts("oracle_nightly", step::day_seed(generated::SEED));
}

fn facts(name: &str, seed: u64) {
	println!("oracle seed {seed}");
	let generated = generated::package(seed, PROFILE);
	let files: Vec<(&str, &str)> = (generated.files.iter())
		.map(|(path, text)| (*path, text.as_str()))
		.collect();
	let dir = package(name, &files);
	let mut native = cargo();
	generated::run(&mut native, &dir);
	native
		.arg("--release")
		.env("CARGO_TARGET_DIR", dir.join("native"))
		// Codegen's alone, which changes nothing the proof reads, and most of the build's time.
		.env("CARGO_PROFILE_RELEASE_OPT_LEVEL", "0");
	let (out, printed) = std::thread::scope(|scope| {
		let printed = scope.spawn(|| run(&mut native));
		let out = scratch_export(&dir, &["probe"], &[]);
		(out, printed.join().unwrap())
	});
	let json: Value = serde_json::from_slice(&std::fs::read(out.join("api.json")).unwrap()).unwrap();
	let objects = array(&json["api"]["objects"]);
	let mut functions = array(&json["api"]["functions"]);
	functions.extend(objects.iter().flat_map(|object| array(&object["methods"])));
	let proven = |items: &[Value], fact: &str| {
		let proven = items.iter().filter(|item| item[fact].as_bool().unwrap());
		names(proven)
	};
	// Every function pure checks is exported too, so a name that stops matching a row fails.
	let exported: BTreeSet<String> = names(&functions);
	let absent: Vec<_> = generated.roots.difference(&exported).collect();
	assert!(absent.is_empty(), "not exported: {absent:?}");
	let claims = [
		// A panic runs the program's hook, which may do anything.
		Claim {
			fact: "no_block",
			hazards: &["lock", "spin", "call", "panic"],
			proven: proven(&functions, "no_block"),
		},
		Claim {
			fact: "no_foreign_callback",
			hazards: &["call", "panic"],
			proven: proven(&functions, "no_foreign_callback"),
		},
		Claim {
			fact: "trivial_drop",
			hazards: &["lock", "spin", "call", "panic"],
			proven: proven(&objects, "trivial_drop"),
		},
	];
	generated::check(
		seed,
		"just ffi oracle",
		&String::from_utf8(printed.stdout).unwrap(),
		&claims,
	);
}

fn array(value: &Value) -> Vec<Value> {
	value.as_array().unwrap().clone()
}

/// The path of each item within its crate.
fn names<'a>(items: impl IntoIterator<Item = &'a Value>) -> BTreeSet<String> {
	let name = |item: &Value| {
		let path = array(&item["path"]);
		let path: Vec<&str> = path[1..].iter().map(|name| name.as_str().unwrap()).collect();
		path.join("::")
	};
	items.into_iter().map(name).collect()
}
