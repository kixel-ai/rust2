use std::path::{Path, PathBuf};

use super::*;

fn metadata(root: &Path, packages: &[(&str, &str)]) -> Metadata {
	Metadata {
		workspace_root: root.to_path_buf(),
		packages: packages
			.iter()
			.map(|(name, manifest)| Package {
				name: (*name).to_owned(),
				manifest_path: root.join(manifest),
			})
			.collect(),
	}
}

#[test]
fn packages_under_takes_the_directory_s_members() {
	let root = std::env::temp_dir().join("workspace");
	let metadata = metadata(
		&root,
		&[
			("rust2-driver", "driver/Cargo.toml"),
			("rust2-lite", "driver/lite/Cargo.toml"),
			("rust2-ts", "ts/Cargo.toml"),
			("driverish", "driver-two/Cargo.toml"),
		],
	);
	assert_eq!(
		packages_under(&metadata, Path::new("driver")),
		["rust2-driver", "rust2-lite"]
	);
	assert_eq!(packages_under(&metadata, Path::new("ffi")), Vec::<String>::new());
}

#[test]
fn metadata_parses_cargo_s_output() {
	let root = PathBuf::from("/workspace");
	let json = serde_json::json!({
		"workspace_root": root,
		"packages": [{"name": "vango", "manifest_path": root.join("vango/crates/vango/Cargo.toml"), "version": "0.0.0"}],
		"version": 1,
	});
	let metadata: Metadata = serde_json::from_value(json).unwrap();
	assert_eq!(packages_under(&metadata, Path::new("vango")), ["vango"]);
}

fn os(args: &[&str]) -> Vec<OsString> {
	args.iter().map(OsString::from).collect()
}

#[test]
fn exclude_keeps_the_arguments_when_nothing_is_refused() {
	let args = os(&["-E", "test(=a)", "--no-fail-fast"]);
	assert_eq!(exclude(&args, "").unwrap(), args);
}

#[test]
fn exclude_narrows_the_caller_s_filters_and_keeps_the_rest() {
	let refused = "m::slow\tneeds x\nfast\tneeds y\n";
	assert_eq!(
		exclude(&os(&["--no-fail-fast"]), refused).unwrap(),
		os(&["-E", "not (test(=m::slow) | test(=fast))", "--no-fail-fast"])
	);
	assert_eq!(
		exclude(
			&os(&[
				"-E",
				"test(a)",
				"-Etest(b)",
				"--filterset=test(c)",
				"--filter-expr",
				"test(d)",
				"--",
				"-E",
				"x"
			]),
			refused
		)
		.unwrap(),
		os(&[
			"-E",
			"((test(a)) or (test(b)) or (test(c)) or (test(d))) and not (test(=m::slow) | test(=fast))",
			"--",
			"-E",
			"x"
		])
	);
	assert!(exclude(&os(&["-E"]), refused).is_err());
}
