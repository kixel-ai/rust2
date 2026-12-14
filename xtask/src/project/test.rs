use std::path::{Path, PathBuf};

use super::*;
use crate::test::args;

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

#[test]
fn exclusions_intersect_the_union_and_preserve_libtest_arguments() {
	let refused = [("swift", "no swiftc"), ("android", "no SDK")];
	let words = args(&[
		"--test",
		"fixtures",
		"-E",
		"test(a)",
		"--filter-expr=test(b)",
		"-Etest(c)",
		"--",
		"--exact",
		"-E",
	]);
	assert_eq!(filters(&words, &[]).unwrap(), words);
	assert_eq!(
		filters(&words, &refused).unwrap(),
		args(&[
			"-E",
			"((test(a)) or (test(b)) or (test(c))) and not (test(=swift) | test(=android))",
			"--test",
			"fixtures",
			"--",
			"--exact",
			"-E",
		])
	);
	assert!(filters(&args(&["--filterset"]), &refused).is_err());
}
