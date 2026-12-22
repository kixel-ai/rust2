//! Differential test: vango's unit graph must equal Cargo's own `--unit-graph` for the same command.

mod fixture;

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::Path,
	process::Command,
};

use serde_json::Value;

type Key = (
	String,
	String,
	Vec<String>,
	String,
	Vec<String>,
	String,
	Option<String>,
	bool,
);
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
				unit["target"]["doc"].as_bool().unwrap(),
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
	assert_cases_with(root, cases, env, |_| {});
}

fn assert_cases_with(root: &Path, cases: &[(&str, &[&str])], env: &[(&str, &str)], setup: impl Fn(&mut Command)) {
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
		setup(&mut vango);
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
fn default_run_graph_matches_selected_binary() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write_with(dir.path(), |root| {
		let manifest = root.join("tools/gen/Cargo.toml");
		let text = fs::read_to_string(&manifest).unwrap();
		fs::write(manifest, text.replace("[package]", "[package]\ndefault-run='explicit'")).unwrap();
	});
	// Cargo run panics after printing its unit graph when it tries to launch a nonexistent artifact.
	// Compare against the same build and exercise actual launching separately.
	let mut cargo = fixture::cargo();
	cargo.current_dir(&root).env("RUSTC_BOOTSTRAP", "1").args([
		"build",
		"-p",
		"tools-gen",
		"--bin",
		"explicit",
		"--unit-graph",
		"-Zunstable-options",
		"--locked",
	]);
	let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut vango);
	vango.current_dir(&root).args(["units", "--of", "run"]);
	assert_eq!(normalize(&graph(cargo)), normalize(&graph(vango)));

	// A default selects a name across the workspace, which must still be unambiguous.
	fs::create_dir_all(root.join("app/src/bin")).unwrap();
	fs::write(root.join("app/src/bin/explicit.rs"), "fn main() {}").unwrap();
	let mut run = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut run);
	let output = run.current_dir(&root).args(["units", "--of", "run"]).output().unwrap();
	assert!(!output.status.success());
}

#[test]
fn explicit_doctests_override_discovery() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write_with(dir.path(), |root| {
		let path = root.join("tools/gen/Cargo.toml");
		let text = fs::read_to_string(&path).unwrap();
		fs::write(path, format!("{text}\n[lib]\ndoctest=false\n")).unwrap();
	});
	assert_cases(
		&root,
		&[("test", &["-p", "tools-gen", "--doc"]), ("test", &["-p", "tools-gen"])],
		&[],
	);
}

#[test]
fn dependency_features_gate_named_targets_and_integration_binaries() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write_with(dir.path(), |root| {
		let path = root.join("tools/gen/Cargo.toml");
		let text = fs::read_to_string(&path).unwrap();
		fs::write(
			path,
			format!(
				r#"{text}
required-features = ["my-helper/extra"]
[dependencies]
my-helper = {{ package = "helper", path = "../../helper" }}
"#
			),
		)
		.unwrap();
	});
	assert_cases(
		&root,
		&[
			("test", &["-p", "tools-gen", "--test", "check"]),
			("test", &["-p", "tools-gen", "--test", "check", "-F", "my-helper/extra"]),
			(
				"build",
				&["-p", "tools-gen", "--bin", "explicit", "-F", "my-helper/extra"],
			),
		],
		&[],
	);
}

#[test]
fn target_patterns_and_workspace_exclusions_match_cargo() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	assert_cases(
		&root,
		&[
			(
				"build",
				&["--workspace", "--exclude", "tools-*", "--exclude", "app@0.1.0"],
			),
			("test", &["--test", "c*"]),
			("check", &["--bin", "[fd]i*", "--example", "d?mo"]),
		],
		&[],
	);
}

#[test]
fn unit_graph_matches_cargo() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	let cases: &[(&str, &[&str])] = &[
		("build", &["-p", "dep", "-F", "helper/extra"]),
		("test", &["-p", "tools-gen", "--lib"]),
		("test", &["-p", "tools-gen", "--test", "check"]),
		("test", &["--doc", "-p", "app"]),
		("test", &["-p", "tools-gen", "--examples"]),
		("build", &["--bin", "explicit"]),
		("build", &["--example", "demo"]),
		("build", &["--workspace", "--exclude", "tools-gen"]),
		("build", &["-p", "tools-gen", "--all-targets"]),
		("check", &["-p", "app", "--tests"]),
		("check", &["-p", "tools-gen", "--all-targets"]),
		("bench", &["-p", "tools-gen"]),
		("bench", &["--bench", "speed"]),
		("build", &["--workspace"]),
		("build", &["--workspace", "-F", "extra"]),
		("build", &["--workspace", "-F", "renamed/extra"]),
		("check", &["--workspace"]),
		("test", &["--workspace"]),
		("build", &["--workspace", "--release"]),
		("test", &["--workspace", "--release"]),
		("build", &["--workspace", "--profile", "fast"]),
		("check", &["--workspace", "--profile", "fast"]),
		("test", &["--workspace", "--profile", "fast"]),
		("build", &["--workspace", "--profile", "shipped"]),
		("test", &["--workspace", "--profile", "shipped"]),
		("build", &["-p", "app", "--no-default-features"]),
		("build", &["-p", "app", "--features", "extra"]),
		("build", &["-p", "app", "--features", "weak"]),
		("build", &["-p", "app", "--features", "weak,extra"]),
		("test", &["-p", "app"]),
		("test", &["-p", "app", "--all-features"]),
		("test", &["-p", "macros"]),
		("build", &["-p", "dep"]),
	];
	// Only this matrix keeps the workspace, target and compiler environment fixed.
	// Cache Vango's three host probes inside the fixture. Cargo runs independently.
	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;

		let wrapper = root.join("probe");
		fs::write(
			&wrapper,
			r#"#!/bin/sh
set -eu
case "$#:$1:${2-}" in
    1:-vV:) file=version ;;
    2:--print:cfg) file=cfg ;;
    2:--print:sysroot) file=sysroot ;;
    *) exec "$VANGO_TEST_RUSTC" "$@" ;;
esac
if [ ! -f "$file" ]; then
    "$VANGO_TEST_RUSTC" "$@" > "$file"
fi
exec cat "$file"
"#,
		)
		.unwrap();
		fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700)).unwrap();
		let compiler = std::env::var_os("RUSTC")
			.or_else(|| std::env::var_os("CARGO_BUILD_RUSTC"))
			.unwrap_or_else(|| "rustc".into());
		assert_cases_with(&root, cases, &[], |vango| {
			vango.env("RUSTC", &wrapper).env("VANGO_TEST_RUSTC", &compiler);
		});
	}
	#[cfg(not(unix))]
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

/// How a run sets Cargo's `panic-abort-tests` switch.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Switch {
	Off,
	Env,
	Config,
}

/// A `panic = "abort"` profile reaches the tests only under Cargo's own switch, `[unstable]
/// panic-abort-tests` or `CARGO_UNSTABLE_PANIC_ABORT_TESTS`, where rustc accepts unstable flags, so
/// the tests link the same dependency units as `build`. Otherwise tests unwind, as `cargo test`
/// builds them, even where rustc would accept the abort flags.
#[test]
fn abort_profile_reaches_tests_only_under_cargos_switch() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	let units = |of: &str, release: bool, switch: Switch, bootstrap: bool| {
		let panic = if release {
			"CARGO_PROFILE_RELEASE_PANIC"
		} else {
			"CARGO_PROFILE_DEV_PANIC"
		};
		let config = root.join(".cargo/config.toml");
		if switch == Switch::Config {
			std::fs::create_dir_all(config.parent().unwrap()).unwrap();
			std::fs::write(&config, "[unstable]\npanic-abort-tests = true\n").unwrap();
		} else if config.exists() {
			std::fs::remove_file(&config).unwrap();
		}
		let mut cargo = fixture::cargo();
		cargo
			.args([of, "--unit-graph", "-Z", "unstable-options", "--locked", "-p", "app"])
			.env("RUSTC_BOOTSTRAP", "1")
			.env(panic, "abort")
			.current_dir(&root);
		let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut vango);
		vango
			.args(["units", "--of", of, "-p", "app"])
			.env("RUSTC_BOOTSTRAP", if bootstrap { "1" } else { "-1" })
			.env(panic, "abort")
			.current_dir(&root);
		if release {
			cargo.arg("--release");
			vango.arg("--release");
		}
		if switch == Switch::Env {
			vango.env("CARGO_UNSTABLE_PANIC_ABORT_TESTS", "true");
		}
		// The reference: Cargo with its switch on exactly when vango should take it.
		if switch != Switch::Off && bootstrap {
			cargo.args(["-Z", "panic-abort-tests"]);
		}
		let actual = graph(vango);
		assert_eq!(
			normalize(&actual),
			normalize(&graph(cargo)),
			"{of} release={release} switch={switch:?} bootstrap={bootstrap}"
		);
		normalize(&actual).0
	};
	// Lib units, without the profile's name, which only names the output directory both commands
	// share.
	let libs = |units: &Units| -> BTreeSet<Key> {
		units
			.keys()
			.filter(|k| k.3 == "build" && k.2.iter().any(|kind| kind == "lib"))
			.map(|k| {
				let mut k = k.clone();
				k.5 = k.5.split_once(' ').unwrap().1.to_owned();
				k
			})
			.collect()
	};
	let build = libs(&units("build", false, Switch::Env, true));
	let abort = libs(&units("test", false, Switch::Env, true));
	// On Windows helper is both a normal and a dev dependency. Cargo unifies their features.
	for lib in &build {
		let mut expected = lib.clone();
		if cfg!(windows) && lib.1 == "helper" && lib.4 == ["windows-only"] {
			expected.4.insert(0, "testing".into());
		}
		assert!(abort.contains(&expected), "missing {expected:?} in {abort:#?}");
	}
	assert_eq!(libs(&units("test", false, Switch::Config, true)), abort);
	// Unwinding tests link a second copy of each library their binaries also link.
	let unwind = libs(&units("test", false, Switch::Off, true));
	assert!(unwind.len() > abort.len());
	assert_eq!(libs(&units("test", false, Switch::Env, false)), unwind);
	assert_eq!(libs(&units("build", false, Switch::Off, false)), build);
	// A release abort profile with unstable flags available still unwinds without the switch.
	let release = libs(&units("test", true, Switch::Off, true));
	assert!(release.len() > libs(&units("build", true, Switch::Off, true)).len());
}

/// `CI` or `TF_BUILD`, even empty, turns incremental compilation off over a profile's own setting, but
/// not over `build.incremental` or its variables.
#[test]
fn ci_disables_incremental_as_cargo_does() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write_with(dir.path(), |root| {
		let workspace = root.join("Cargo.toml");
		let text = fs::read_to_string(&workspace).unwrap();
		let text = text.replace("[profile.release]\n", "[profile.release]\nincremental = true\n");
		fs::write(workspace, text).unwrap();
	});
	let config = root.join(".cargo/config.toml");
	let check = |envs: &[(&str, &str)], release: bool, expected: bool| {
		let mut cargo = fixture::cargo();
		cargo
			.args([
				"build",
				"--unit-graph",
				"-Z",
				"unstable-options",
				"--locked",
				"-p",
				"app",
			])
			.env("RUSTC_BOOTSTRAP", "1");
		let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut vango);
		vango.args(["units", "-p", "app"]);
		for command in [&mut cargo, &mut vango] {
			command.envs(envs.iter().copied()).current_dir(&root);
			if release {
				command.arg("--release");
			}
		}
		let actual = normalize(&graph(vango));
		assert_eq!(actual, normalize(&graph(cargo)), "{envs:?} release={release}");
		let incremental = actual.0.keys().any(|key| key.5.contains("incr=true"));
		assert_eq!(incremental, expected, "{envs:?} release={release}");
	};
	for release in [false, true] {
		check(&[], release, true);
		for ci in [("CI", "true"), ("CI", ""), ("TF_BUILD", "True")] {
			check(&[ci], release, false);
			check(&[ci, ("CARGO_INCREMENTAL", "1")], release, true);
			check(&[ci, ("CARGO_BUILD_INCREMENTAL", "true")], release, true);
		}
	}
	fs::create_dir_all(config.parent().unwrap()).unwrap();
	fs::write(&config, "[build]\nincremental = true\n").unwrap();
	check(&[("CI", "true")], false, true);
	check(&[("CI", "true"), ("CARGO_INCREMENTAL", "0")], false, false);
}

/// A `package."*"` override reaches a non-member's target unit but not its host unit, which keeps
/// the `build-override` profile.
#[test]
fn wildcard_override_skips_host_units() {
	let dir = tempfile::tempdir().unwrap();
	let outside = tempfile::tempdir().unwrap();
	fs::create_dir(outside.path().join("src")).unwrap();
	fs::write(
		outside.path().join("Cargo.toml"),
		"[package]\nname='shared'\nversion='0.1.0'\nedition='2024'\n",
	)
	.unwrap();
	fs::write(outside.path().join("src/lib.rs"), "").unwrap();
	let root = fixture::write(dir.path());
	let path = outside.path().to_str().unwrap();
	let workspace = root.join("Cargo.toml");
	let text = fs::read_to_string(&workspace).unwrap();
	fs::write(
		workspace,
		format!("{text}\n[profile.dev.package.\"*\"]\nopt-level = 2\n"),
	)
	.unwrap();
	let manifest = root.join("app/Cargo.toml");
	let text = fs::read_to_string(&manifest).unwrap();
	let dep = format!("shared = {{ path = {path:?} }}");
	fs::write(
		manifest,
		text.replace("[dependencies]", &format!("[dependencies]\n{dep}"))
			.replace("[build-dependencies]", &format!("[build-dependencies]\n{dep}")),
	)
	.unwrap();
	fixture::run(
		fixture::cargo()
			.args(["generate-lockfile", "--offline"])
			.current_dir(&root),
	);
	let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut vango);
	vango.args(["units", "-p", "app"]).current_dir(&root);
	let mut levels: Vec<String> = graph(vango)["units"]
		.as_array()
		.unwrap()
		.iter()
		.filter(|u| u["target"]["name"] == "shared")
		.map(|u| u["profile"]["opt_level"].as_str().unwrap().to_owned())
		.collect();
	levels.sort();
	// The host unit keeps `build-override`'s level; the target unit takes the wildcard.
	assert_eq!(levels, ["1", "2"]);
}

#[test]
fn cargo_feature_activation() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write_with(dir.path(), |root| {
		let dep = root.join("dep/Cargo.toml");
		let text = fs::read_to_string(&dep).unwrap();
		fs::write(
			dep,
			format!(
				r#"{text}
[build-dependencies]
codegen = {{ path = "../codegen", features = ["shared"] }}
[target.'cfg(any())'.dependencies]
optional-pkg = {{ path = "../optional", optional = true }}
"#
			),
		)
		.unwrap();
		let codegen = root.join("codegen/Cargo.toml");
		let text = fs::read_to_string(&codegen).unwrap();
		fs::write(codegen, format!("{text}\n[features]\nshared = []\n")).unwrap();
	});
	assert_cases(
		&root,
		&[("build", &["-p", "app", "-p", "dep", "-F", "optional-pkg/extra"])],
		&[],
	);
}

#[test]
fn cargo_hidden_features() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write_with(dir.path(), |root| {
		let dep = root.join("dep/Cargo.toml");
		let text = fs::read_to_string(&dep).unwrap();
		fs::write(dep, text.replace("[features]", "[features]\nenable = [\"dep:helper\"]")).unwrap();
	});
	for feature in ["renamed", "app/renamed", "dep/helper"] {
		let mut cargo = fixture::cargo();
		cargo
			.args(["build", "--locked", "--unit-graph", "-Zunstable-options"])
			.env("RUSTC_BOOTSTRAP", "1");
		let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut vango);
		vango.arg("units");
		for command in [&mut cargo, &mut vango] {
			let output = command
				.args(["-p", "app", "-F", feature])
				.current_dir(&root)
				.output()
				.unwrap();
			let error = String::from_utf8_lossy(&output.stderr);
			assert!(
				!output.status.success() && error.contains(feature.split('/').next_back().unwrap()),
				"{command:?}: {error}"
			);
		}
	}
}
