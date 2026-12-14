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

#[cfg(target_os = "linux")]
#[test]
fn late_archive_dependency_links_in_one_pass() {
	use std::{fs, process::Command};

	let dir = tempfile::tempdir().unwrap();
	let run = |program: &str, args: &[&str]| {
		let output = Command::new(program)
			.current_dir(dir.path())
			.args(args)
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	};
	for (name, source) in [
		("provider", "int provide(void) { return 42; }"),
		("anchor", "int anchor(void) { return 0; }"),
		("user", "int provide(void); int use_it(void) { return provide(); }"),
	] {
		fs::write(dir.path().join("lib.c"), source).unwrap();
		run("cc", &["-c", "lib.c", "-o", "lib.o"]);
		run("ar", &["crs", &format!("{name}.rlib"), "lib.o"]);
	}
	fs::write(
		dir.path().join("main.c"),
		"int use_it(void); int main(void) { return use_it() != 42; }",
	)
	.unwrap();
	let [provider, anchor, user] = ["provider.rlib", "anchor.rlib", "user.rlib"].map(|name| dir.path().join(name));
	// Independent crates can switch order. Only the last link introduces a user of provider.
	let members: &[&[_]] = &[
		&[&provider, &anchor],
		&[&anchor, &provider],
		&[&anchor, &user, &provider],
	];
	let merged = super::archives(members.iter().map(|member| member.iter().copied()));
	let mut args = vec!["-fuse-ld=bfd", "main.c"];
	args.extend(merged.iter().map(|path| path.to_str().unwrap()));
	run("cc", &args);
	run("./a.out", &[]);
}

#[test]
fn late_member_orders_shared_archives_without_losing_earlier_users_or_repeated_scans() {
	let [first, second, a, b] = ["first", "second", "a", "b"].map(std::path::PathBuf::from);
	let members: &[&[_]] = &[&[&first, &a, &b], &[&second, &b, &a], &[&b, &a, &b]];
	let merged = super::archives(members.iter().map(|member| member.iter().copied()));
	assert_eq!(merged, [&first, &second, &b, &a, &b]);
}
