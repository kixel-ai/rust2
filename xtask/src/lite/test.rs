use std::path::{Path, PathBuf};

use super::*;

#[test]
fn executable_is_the_artifact_cargo_reports() {
	let stdout = concat!(
		r#"{"reason":"compiler-artifact","package_id":"serde","executable":null}"#,
		"\n",
		r#"{"reason":"compiler-artifact","package_id":"rust2-lite","executable":"/target/release/rust2-lite"}"#,
		"\n",
		r#"{"reason":"build-finished","success":true}"#,
		"\n",
	);
	assert_eq!(
		executable(stdout.as_bytes()).unwrap(),
		PathBuf::from("/target/release/rust2-lite")
	);
}

#[test]
fn executable_fails_without_one() {
	let stdout = concat!(r#"{"reason":"build-finished","success":true}"#, "\n");
	assert!(executable(stdout.as_bytes()).is_err());
	assert!(executable(b"not json\n").is_err());
}

#[test]
fn dll_path_puts_cargo_then_the_sysroot_first() {
	let rest = std::env::join_paths([Path::new("/usr/bin")]).unwrap();
	let joined = dll_path(Path::new("/cargo/bin"), Path::new("/sysroot"), Some(&rest)).unwrap();
	let dirs = std::env::split_paths(&joined).collect::<Vec<_>>();
	assert_eq!(dirs, ["/cargo/bin", "/sysroot/bin", "/usr/bin"].map(PathBuf::from));
}
