//! Lint reads Cargo's package sources independently of build settings.

use std::{fs, process::Command};

#[test]
fn lint_uses_replaced_registries_under_unsupported_build_settings() {
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path().join("workspace");
	for path in [".cargo", "src", "vendor/widget"] {
		fs::create_dir_all(root.join(path)).unwrap();
	}
	fs::write(
		root.join("Cargo.toml"),
		r#"[package]
name = "app"
version = "0.1.0"
edition = "2024"

[dependencies]
widget = { version = "1", registry = "mine" }
"#,
	)
	.unwrap();
	fs::write(root.join("src/lib.rs"), "use widgets::Widget;\n").unwrap();
	fs::write(
		root.join("Cargo.lock"),
		r#"version = 4

[[package]]
name = "app"
version = "0.1.0"
dependencies = ["widget"]

[[package]]
name = "widget"
version = "1.0.0"
source = "registry+https://example.invalid/index"
"#,
	)
	.unwrap();
	fs::write(
		root.join("vendor/widget/Cargo.toml"),
		"[package]\nname = \"widget\"\nversion = \"1.0.0\"\n\n[lib]\nname = \"widgets\"\n",
	)
	.unwrap();
	fs::write(root.join("vendor/widget/.cargo-checksum.json"), "{}").unwrap();
	fs::write(
		root.join(".cargo/config.toml"),
		r#"[build]
rustc-wrapper = "sccache"

[registries.mine]
index = "https://example.invalid/index"

[source.mine]
registry = "https://example.invalid/index"
replace-with = "vendor"

[source.vendor]
directory = "vendor"
"#,
	)
	.unwrap();
	let mut lint = Command::new(env!("CARGO_BIN_EXE_vango"));
	lint.current_dir(dir.path())
		.env("CARGO_HOME", root.join("home"))
		.env("RUSTC_WRAPPER", "vango-shim")
		.env_remove("CARGO_REGISTRIES_MINE_INDEX")
		.args(["lint", "workspace"]);
	let output = lint.output().unwrap();
	assert!(output.status.success(), "{output:?}");

	fs::remove_file(root.join(".cargo/config.toml")).unwrap();
	let output = lint.output().unwrap();
	assert!(!output.status.success());
	assert!(
		String::from_utf8_lossy(&output.stderr).contains("no `registries.mine.index` is configured"),
		"{output:?}"
	);
}
