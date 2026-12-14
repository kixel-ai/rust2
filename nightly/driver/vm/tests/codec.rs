//! Run the same Cargo test crate through libtest and all three VM modes.
use std::path::{Path, PathBuf};
use std::process::Command;

fn run(command: &mut Command) -> String {
	let output = command.output().unwrap();
	let stdout = String::from_utf8(output.stdout).unwrap();
	assert!(
		output.status.success(),
		"{command:?}\n{stdout}\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	stdout
}

fn prepare(args: &Path) -> String {
	let dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../ts/fixtures/codec");
	let native = run(Command::new("cargo")
		.current_dir(&dir)
		.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS")
		.args(["test", "--locked", "--lib", "--", "--test-threads=1"]));
	run(Command::new(env!("CARGO_BIN_EXE_rust2-vm"))
		.current_dir(&dir)
		.args(["check", "--save-args"])
		.arg(args));
	native
}

#[test]
#[ignore = "just driver test builds both Cargo graphs before nextest"]
fn prebuild() {
	let dir = PathBuf::from(std::env::var_os("RUST2_VM_PREBUILT").unwrap());
	let native = prepare(&dir.join("args.json"));
	std::fs::write(dir.join("native"), native).unwrap();
}

#[test]
fn codec() {
	let (args, native) = if let Some(dir) = std::env::var_os("RUST2_VM_PREBUILT") {
		let dir = PathBuf::from(dir);
		(
			dir.join("args.json"),
			std::fs::read_to_string(dir.join("native")).unwrap(),
		)
	} else {
		let args = std::env::temp_dir().join(format!("rust2-vm-codec-{}.json", std::process::id()));
		let native = prepare(&args);
		(args, native)
	};
	let outcomes: Vec<_> = native
		.lines()
		.filter_map(|line| {
			let case = line.strip_prefix("test ")?.strip_suffix(" ... ok")?;
			let name = case.trim_end_matches(" - should panic");
			Some(serde_json::json!({"name":name,"result":"pass","should_panic":name!=case}))
		})
		.collect();
	assert_eq!(outcomes.len(), 8, "{native}");
	assert!(native.contains("test::truncated - should panic ... ok"), "{native}");
	for (options, tier) in [
		(&["--args-file"][..], "mir"),
		(&["--yolo", "--args-file"], "yolo"),
		(&["--yolo", "--prove", "--args-file"], "mir"),
	] {
		let output = run(Command::new(env!("CARGO_BIN_EXE_rust2-vm"))
			.args(["test", "--json"])
			.args(options)
			.arg(&args));
		let report: serde_json::Value = serde_json::from_str(&output).unwrap();
		assert_eq!(
			report,
			serde_json::json!({"tier":tier,"tests":8,"result":"pass","outcomes":outcomes,"error":null})
		);
	}
	std::fs::remove_file(args).unwrap();
}
