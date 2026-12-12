//! Differential test: vango's unit graph must equal Cargo's own `--unit-graph` for the same command.

mod fixture;

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::Path,
	process::Command,
};

use serde_json::Value;

type Key = (String, String, Vec<String>, String, Vec<String>, String, Option<String>);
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
				unit["platform"].as_str().map(String::from),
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

/// Assert `vango units --of <command>` equals Cargo's `--unit-graph` for each case, both run with `env`.
fn assert_cases(root: &Path, cases: &[(&str, &[&str])], env: &[(&str, &str)]) {
	for (command, args) in cases {
		let mut cargo = fixture::cargo();
		cargo
			.args([command, "--unit-graph", "-Z", "unstable-options", "--locked"])
			.args(*args)
			.envs(env.iter().copied())
			.env("RUSTC_BOOTSTRAP", "1")
			.current_dir(root);
		let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut vango);
		vango
			.args(["units", "--of", command])
			.args(*args)
			.envs(env.iter().copied())
			.current_dir(root);
		let (expected, expected_roots) = normalize(&graph(cargo));
		let (actual, actual_roots) = normalize(&graph(vango));
		let missing: Vec<_> = expected.keys().filter(|k| !actual.contains_key(*k)).collect();
		let extra: Vec<_> = actual.keys().filter(|k| !expected.contains_key(*k)).collect();
		assert!(
			missing.is_empty() && extra.is_empty(),
			"{command} {args:?} {env:?}: units only Cargo has: {missing:#?}\nunits only vango has: {extra:#?}"
		);
		for (key, deps) in &expected {
			assert_eq!(
				&actual[key], deps,
				"{command} {args:?} {env:?}: dependencies of {key:?}"
			);
		}
		assert_eq!(actual_roots, expected_roots, "{command} {args:?} {env:?}: roots");
	}
}

#[test]
fn unit_graph_matches_cargo() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	let cases: &[(&str, &[&str])] = &[
		("build", &["--workspace"]),
		("build", &["--workspace", "-F", "extra"]),
		("build", &["--workspace", "-F", "renamed/extra"]),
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
	assert_cases(&root, cases, &[]);
}

/// With `--target`, host units stay apart from target units even for the host's own triple, and each
/// side resolves its platform's dependencies: the fixture's `cfg(windows)` dependency joins only the
/// Windows target's units, and `RUSTFLAGS` reach only target units.
#[test]
fn cross_target_graph_matches_cargo() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	let host = fixture::host();
	let cases: &[(&str, &[&str])] = &[
		("build", &["--workspace", "--target", &host]),
		("test", &["--workspace", "--target", &host]),
		("check", &["--workspace", "--target", "wasm32-wasip1"]),
		("build", &["--workspace", "--target", "x86_64-pc-windows-msvc"]),
		("test", &["--workspace", "--target", "x86_64-pc-windows-msvc"]),
		("test", &["-p", "macros", "--target", "wasm32-wasip1"]),
		(
			"build",
			&["--workspace", "--release", "--target", "i686-unknown-linux-gnu"],
		),
	];
	assert_cases(&root, cases, &[]);
	// Host units keep the profile's debuginfo rather than dropping it, since nothing is shared.
	assert_cases(
		&root,
		&[("build", &["--workspace", "--target", &host])],
		&[("CARGO_PROFILE_DEV_DEBUG", "1")],
	);

	let manifest = root.join("app/Cargo.toml");
	let text = fs::read_to_string(&manifest).unwrap();
	fs::write(manifest, text.replace("cfg(windows)", "cfg(my_platform)")).unwrap();
	let cases: &[(&str, &[&str])] = &[
		("build", &["-p", "app", "--target", &host]),
		("test", &["-p", "app", "--target", "wasm32-wasip1"]),
	];
	assert_cases(&root, cases, &[("RUSTFLAGS", "--cfg my_platform")]);
}

/// `build.target` and `CARGO_BUILD_TARGET` select the target as `--target` does.
#[test]
fn configured_target_matches_cargo() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	assert_cases(
		&root,
		&[("build", &["--workspace"])],
		&[("CARGO_BUILD_TARGET", "x86_64-pc-windows-msvc")],
	);
	fs::create_dir(root.join(".cargo")).unwrap();
	fs::write(
		root.join(".cargo/config.toml"),
		"[build]\ntarget = [\"x86_64-pc-windows-msvc\"]\n[target.x86_64-pc-windows-msvc]\nrunner = \"unused\"\n",
	)
	.unwrap();
	assert_cases(&root, &[("test", &["--workspace"])], &[]);
	assert_cases(&root, &[("check", &["--workspace", "--target", "wasm32-wasip1"])], &[]);

	// Several configured targets need `--target` to pick the one vango builds.
	fs::write(
		root.join(".cargo/config.toml"),
		"[build]\ntarget = [\"x86_64-pc-windows-msvc\", \"wasm32-wasip1\"]\n",
	)
	.unwrap();
	assert_cases(&root, &[("check", &["--workspace", "--target", "wasm32-wasip1"])], &[]);
	let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut vango);
	let output = vango
		.args(["units", "--of", "check"])
		.current_dir(&root)
		.output()
		.unwrap();
	assert!(!output.status.success());
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(stderr.contains("one `build.target` at a time"), "{stderr}");
}

#[test]
fn host_and_target_with_different_dependencies_stay_distinct() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	let workspace = root.join("Cargo.toml");
	let manifest = fs::read_to_string(&workspace).unwrap();
	fs::write(workspace, manifest.split("[profile.").next().unwrap()).unwrap();
	let manifest = root.join("app/Cargo.toml");
	let text = fs::read_to_string(&manifest).unwrap();
	fs::write(
		manifest,
		text.replace(
			"[dev-dependencies]",
			"[dev-dependencies]\ncodegen = { path = '../codegen' }",
		),
	)
	.unwrap();
	fs::write(
		root.join("codegen/Cargo.toml"),
		"[package]\nname='codegen'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nhelper={path='../helper'}\n",
	)
	.unwrap();
	let mut cargo = fixture::cargo();
	cargo
		.args([
			"test",
			"--unit-graph",
			"-Z",
			"unstable-options",
			"--offline",
			"-p",
			"app",
		])
		.env("RUSTC_BOOTSTRAP", "1")
		.current_dir(&root);
	let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut vango);
	vango.args(["units", "--of", "test", "-p", "app"]).current_dir(&root);
	let expected = graph(cargo);
	let actual = graph(vango);
	let count = |graph: &Value| {
		graph["units"]
			.as_array()
			.unwrap()
			.iter()
			.filter(|u| u["target"]["name"] == "codegen")
			.count()
	};
	assert_eq!(count(&expected), 2);
	assert_eq!(count(&actual), count(&expected));
	assert_eq!(normalize(&actual), normalize(&expected));
}

#[test]
fn rejects_missing_features_and_zero_jobs_before_building() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	for flags in [["-F", "missing"], ["-j", "0"]] {
		let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut vango);
		assert!(
			!vango
				.args(["units", "--workspace"])
				.args(flags)
				.current_dir(&root)
				.output()
				.unwrap()
				.status
				.success()
		);
	}
}

#[test]
fn effective_cfg_selects_dependencies() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	let manifest = root.join("app/Cargo.toml");
	let text = fs::read_to_string(&manifest).unwrap();
	fs::write(manifest, text.replace("cfg(windows)", "cfg(my_platform)")).unwrap();
	fs::create_dir(root.join(".cargo")).unwrap();
	fs::write(
		root.join(".cargo/config.toml"),
		r#"
[target.wasm32-unknown-unknown]
runner = "wasm-bindgen-test-runner"
[doc]
browser = "unused"
[build]
rustc = "unused"
"#,
	)
	.unwrap();
	let mut cargo = fixture::cargo();
	cargo
		.env("RUSTC", "rustc")
		.args([
			"build",
			"--unit-graph",
			"-Z",
			"unstable-options",
			"--offline",
			"-p",
			"app",
		])
		.env("RUSTC_BOOTSTRAP", "1")
		.env("RUSTFLAGS", "--cfg my_platform")
		.current_dir(&root);
	let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut vango);
	vango
		.args(["units", "-p", "app"])
		.env("RUSTC", "rustc")
		.env("RUSTFLAGS", "--cfg my_platform")
		.current_dir(&root);
	assert_eq!(normalize(&graph(cargo)), normalize(&graph(vango)));
}
