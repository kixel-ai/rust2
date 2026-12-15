use super::*;

#[test]
fn wasi_lists_only_host_methods() {
	assert!(wasi().contains(&"fd_write"));
	assert!(!wasi().contains(&"path_open"));
	assert!(!wasi().contains(&"load"));
}
