use std::path::{Path, PathBuf};

use super::*;

#[test]
fn dll_path_puts_cargo_then_the_sysroot_first() {
	let rest = std::env::join_paths([Path::new("/usr/bin")]).unwrap();
	let joined = dll_path(Path::new("/cargo/bin"), Path::new("/sysroot"), Some(&rest)).unwrap();
	let dirs = std::env::split_paths(&joined).collect::<Vec<_>>();
	assert_eq!(dirs, ["/cargo/bin", "/sysroot/bin", "/usr/bin"].map(PathBuf::from));
}
