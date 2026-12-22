use super::*;

#[test]
fn only_the_final_crate_reports_its_link_arguments_and_a_fresh_build_replays_them() {
	let dir = tempfile::tempdir().unwrap();
	let write = |path: &str, text: &str| {
		let path = dir.path().join(path);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, text).unwrap();
	};
	write(
		"Cargo.toml",
		r#"[package]
name = "app"
version = "0.0.0"
edition = "2024"
[lib]
crate-type = ["cdylib", "staticlib"]
[dependencies]
dep = { path = "dep" }
[workspace]
"#,
	);
	write("src/lib.rs", "pub use dep::unit;\n");
	write(
		"dep/Cargo.toml",
		"[package]\nname = \"dep\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
	);
	write("dep/src/lib.rs", "pub fn unit() {}\n");
	let target = dir.path().join("target");
	let build = || {
		let mut cmd = Command::new("cargo");
		cmd.current_dir(dir.path())
			.env("RUSTFLAGS", RUSTFLAGS)
			.env_remove("CARGO_ENCODED_RUSTFLAGS")
			.env_remove("CARGO_BUILD_TARGET")
			.args(["rustc", "--verbose", "--color=never", "--offline", "--release", "--lib"])
			.arg("--target-dir")
			.arg(&target);
		let native = native(&mut cmd, Some(&target)).unwrap();
		assert_eq!(
			fs::read_to_string(target.join("moq-native")).unwrap(),
			format!("{native}\n")
		);
		(native, fs::read_to_string(target.join("moq-build.log")).unwrap())
	};
	fs::create_dir(&target).unwrap();

	let (native, log) = build();
	let command = |name: &str| {
		let name = format!("--crate-name {name} ");
		log.lines()
			.find(|line| line.contains("Running") && line.contains(&name))
			.unwrap()
	};
	assert!(!command("dep").contains("--print"));
	assert!(command("app").contains("--print=native-static-libs"));
	let lib = if cfg!(target_env = "msvc") {
		"app.lib"
	} else {
		"libapp.a"
	};
	assert!(target.join("release").join(lib).is_file());

	let (replay, log) = build();
	assert!(!log.contains("Running"));
	assert_eq!(replay, native);
}
