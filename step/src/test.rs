use super::{Tests, built};

/// A step running a driver's launcher keys on the driver beside it too, so an edit to the
/// translator alone, which leaves the launcher's bytes as they were, replays no stale stamp.
#[test]
fn a_launcher_keys_on_its_driver() {
	let root = std::env::temp_dir().join(format!("rust2-step-launcher-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&root);
	let bin = root.join("target/debug");
	std::fs::create_dir_all(root.join("target/tmp")).unwrap();
	std::fs::create_dir_all(&bin).unwrap();
	let tmp: &'static str = root.join("target/tmp").to_str().unwrap().to_string().leak();
	let tests = Tests::new("tool", "/unused", tmp);
	let exe = std::env::consts::EXE_SUFFIX;
	let launcher = bin.join(format!("tool{exe}"));
	let driver = bin.join(format!("tool-driver{exe}"));
	std::fs::write(&launcher, "launcher").unwrap();
	std::fs::write(&driver, "driver").unwrap();
	let launcher = std::fs::canonicalize(&launcher).unwrap();
	let before = built(&tests, &launcher).unwrap();
	// Another length, so the digest of this process's last build of it is not reused.
	std::fs::write(&driver, "the edited driver").unwrap();
	let after = built(&tests, &launcher).unwrap();
	assert_ne!(before, after, "an edit to the driver alone kept the launcher's key");
	std::fs::remove_dir_all(root).unwrap();
}
