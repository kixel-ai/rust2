//! Differential test: vango's unit graph must equal Cargo's own `--unit-graph` for the same command.

mod fixture;

use std::{
	collections::{BTreeMap, BTreeSet},
	process::Command,
};

use serde_json::Value;

type Key = (String, String, Vec<String>, String, Vec<String>, String);
type Units = BTreeMap<Key, BTreeSet<(Key, String)>>;

/// Units by identity, each with the set of `(dependency identity, extern name)` edges.
fn normalize(graph: &Value) -> (Units, BTreeSet<Key>) {
	let units = graph["units"].as_array().unwrap();
	let keys: Vec<Key> = units
		.iter()
		.map(|unit| {
			let mode = unit["mode"].as_str().unwrap().to_owned();
			let mut kinds: Vec<String> = serde_json::from_value(unit["target"]["kind"].clone()).unwrap();
			kinds.sort();
			let mut features: Vec<String> = serde_json::from_value(unit["features"].clone()).unwrap();
			features.sort();
			(
				unit["pkg_id"].as_str().unwrap().to_owned(),
				unit["target"]["name"].as_str().unwrap().to_owned(),
				kinds,
				mode.clone(),
				features,
				profile(&unit["profile"], &mode),
			)
		})
		.collect();
	let mut out = Units::new();
	for (key, unit) in keys.iter().zip(units) {
		let deps = out.entry(key.clone()).or_default();
		for dep in unit["dependencies"].as_array().unwrap() {
			let mut target = keys[dep["index"].as_u64().unwrap() as usize].clone();
			// An edge names the unit; its profile is already part of the unit's own key.
			target.5.clear();
			deps.insert((target, dep["extern_crate_name"].as_str().unwrap().to_owned()));
		}
	}
	let roots = graph["roots"]
		.as_array()
		.unwrap()
		.iter()
		.map(|r| keys[r.as_u64().unwrap() as usize].clone())
		.collect();
	(out, roots)
}

/// The profile fields both tools report, in one spelling. A build-script run reports only what it passes
/// to the script, which Cargo's graph does not describe the same way.
fn profile(profile: &Value, mode: &str) -> String {
	if mode == "run-custom-build" {
		return String::new();
	}
	let strip = match &profile["strip"] {
		Value::String(strip) => strip.clone(),
		Value::Object(strip) => match strip.get("resolved") {
			Some(Value::Object(named)) => named["Named"].as_str().unwrap().to_lowercase(),
			_ => "deferred".into(),
		},
		other => panic!("unexpected strip {other}"),
	};
	format!(
		"{} opt={} lto={} cgu={} debug={} assert={} overflow={} rpath={} incr={} panic={} strip={strip}",
		profile["name"],
		profile["opt_level"],
		profile["lto"],
		profile["codegen_units"],
		profile["debuginfo"],
		profile["debug_assertions"],
		profile["overflow_checks"],
		profile["rpath"],
		profile["incremental"],
		profile["panic"],
	)
}

fn graph(mut command: Command) -> Value {
	let output = command.output().unwrap();
	assert!(
		output.status.success(),
		"{command:?} failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn unit_graph_matches_cargo() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	let cases: &[(&str, &[&str])] = &[
		("build", &["--workspace"]),
		("check", &["--workspace"]),
		("test", &["--workspace"]),
		("build", &["--workspace", "--release"]),
		("test", &["--workspace", "--release"]),
		("build", &["-p", "app", "--no-default-features"]),
		("build", &["-p", "app", "--features", "extra"]),
		("build", &["-p", "app", "--features", "weak"]),
		("build", &["-p", "app", "--features", "weak,extra"]),
		("test", &["-p", "app"]),
		("test", &["-p", "app", "--all-features"]),
		("test", &["-p", "macros"]),
		("build", &["-p", "dep"]),
	];
	for (command, args) in cases {
		let mut cargo = fixture::cargo();
		cargo
			.args([command, "--unit-graph", "-Z", "unstable-options", "--locked"])
			.args(*args)
			.env("RUSTC_BOOTSTRAP", "1")
			.current_dir(&root);
		let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut vango);
		vango.args(["units", "--of", command]).args(*args).current_dir(&root);
		let (expected, expected_roots) = normalize(&graph(cargo));
		let (actual, actual_roots) = normalize(&graph(vango));
		let missing: Vec<_> = expected.keys().filter(|k| !actual.contains_key(*k)).collect();
		let extra: Vec<_> = actual.keys().filter(|k| !expected.contains_key(*k)).collect();
		assert!(
			missing.is_empty() && extra.is_empty(),
			"{command} {args:?}: units only Cargo has: {missing:#?}\nunits only vango has: {extra:#?}"
		);
		for (key, deps) in &expected {
			assert_eq!(&actual[key], deps, "{command} {args:?}: dependencies of {key:?}");
		}
		assert_eq!(actual_roots, expected_roots, "{command} {args:?}: roots");
	}
}
