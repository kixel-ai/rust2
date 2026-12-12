use std::path::Path;

use super::{collected, response_file, shim_symbol, single_thread};

#[test]
fn response_files_unescape_like_rustc_writes_them() {
	assert_eq!(response_file("-o\n/a\\ b/out\nC:\\\\x\n"), ["-o", "/a b/out", "C:\\x"]);
}

#[test]
fn only_lld_links_get_one_thread() {
	let cc = |args: &[&str]| single_thread(Path::new("cc"), &args.iter().map(|a| a.to_string()).collect::<Vec<_>>());
	assert_eq!(cc(&["-fuse-ld=lld", "x.o"]), Some("-Wl,--threads=1"));
	assert_eq!(cc(&["-fuse-ld=/nix/bin/ld.lld"]), Some("-Wl,--threads=1"));
	// GNU ld and gold reject `--threads=1`.
	assert_eq!(cc(&["x.o"]), None);
	assert_eq!(cc(&["-fuse-ld=gold"]), None);
	// The driver takes the last choice, so a user's later linker wins over rustc's lld.
	assert_eq!(cc(&["-fuse-ld=lld", "-fuse-ld=bfd"]), None);
	assert_eq!(cc(&["-fuse-ld=bfd", "-fuse-ld=lld"]), Some("-Wl,--threads=1"));
	assert_eq!(single_thread(Path::new("/usr/bin/ld.lld"), &[]), Some("--threads=1"));
	assert_eq!(single_thread(Path::new("rust-lld"), &[]), Some("--threads=1"));
	assert_eq!(single_thread(Path::new("link.exe"), &[]), None);
}

#[test]
fn constructors_and_encapsulated_sections_are_collected() {
	for name in [
		".init_array",
		".init_array.00100",
		".ctors",
		"linkme_SLICE",
		"__llvm_prf_cnts",
	] {
		assert!(collected(name), "{name}");
	}
	for name in [".text", ".text.main", ".data.rel.ro", ".init_arrayx", ".rodata..L1", ""] {
		assert!(!collected(name), "{name}");
	}
}

#[test]
fn allocator_shim_symbols() {
	assert!(shim_symbol("_RNvCs1njKG4L9aB3_7___rustc12___rust_alloc"));
	assert!(shim_symbol("__rust_alloc"));
	assert!(!shim_symbol("_RNvCs27ZzqpYMHB8_1a4main"));
	assert!(!shim_symbol("main"));
}
