use std::path::Path;

use super::{Crate, Group, Line};

fn group(files: &[&str]) -> Group {
	Group {
		key: "k".into(),
		crates: files
			.iter()
			.map(|f| Crate {
				file: (*f).into(),
				deps: Vec::new(),
			})
			.collect(),
	}
}

fn args(list: &[&str]) -> Vec<String> {
	list.iter().map(|a| (*a).to_owned()).collect()
}

const LINE: &[&str] = &[
	"-m64",
	"/p/deps/rustcAbC/symbols.o",
	"/p/deps/app-1.app.abc-cgu.0.rcgu.o",
	"-Wl,--as-needed",
	"-Wl,-Bstatic",
	"/p/deps/libapp-1.rlib",
	"/p/deps/libfar-2.rlib",
	"/sysroot/lib/libstd-3.rlib",
	"-Wl,-Bdynamic",
	"-lc",
	"-L",
	"/p/deps/rustcAbC/raw-dylibs",
	"-fuse-ld=lld",
	"-L",
	"/p/build/far-4/out",
	"-o",
	"/p/deps/app-1",
	"-pie",
];

#[test]
fn only_lld_executables_naming_the_group_prelink() {
	let g = group(&["libfar-2.rlib"]);
	let line = args(LINE);
	assert!(Line::new(Path::new("cc"), &line, &g).unwrap().is_some());
	// GNU ld may not pull archive members for a shared library's references.
	let bfd: Vec<String> = line.iter().filter(|a| *a != "-fuse-ld=lld").cloned().collect();
	assert!(Line::new(Path::new("cc"), &bfd, &g).unwrap().is_none());
	let mut fully_static = line.clone();
	fully_static.push("-static-pie".into());
	assert!(Line::new(Path::new("cc"), &fully_static, &g).unwrap().is_none());
	assert!(Line::new(Path::new("ld.lld"), &line, &g).unwrap().is_none());
	assert!(
		Line::new(Path::new("cc"), &line, &group(&["libother-5.rlib"]))
			.unwrap()
			.is_none()
	);
}

#[test]
fn the_name_ignores_the_program_and_its_worktree() {
	let g = group(&["libfar-2.rlib"]);
	let line = args(LINE);
	let name = Line::new(Path::new("cc"), &line, &g).unwrap().unwrap().name(&g);
	// Another compile of the program, in another worktree, with another workspace crate.
	let moved: Vec<String> = line
		.iter()
		.map(|a| {
			a.replace("rustcAbC", "rustcXyZ")
				.replace("cgu.0", "cgu.1")
				.replace("libapp-1", "libapp-9")
				.replace("/p/", "/q/")
		})
		.collect();
	assert_eq!(Line::new(Path::new("cc"), &moved, &g).unwrap().unwrap().name(&g), name);
	// A native library the group may resolve against is part of it.
	let mut more = line.clone();
	more.push("-lssl".into());
	assert_ne!(Line::new(Path::new("cc"), &more, &g).unwrap().unwrap().name(&g), name);
}

#[test]
fn executables_linking_different_crates_of_a_group_name_different_libraries() {
	let g = group(&["libfar-2.rlib", "libnear-6.rlib"]);
	let line = args(LINE);
	let mut both = line.clone();
	both.insert(6, "/p/deps/libnear-6.rlib".into());
	assert_ne!(
		Line::new(Path::new("cc"), &line, &g).unwrap().unwrap().name(&g),
		Line::new(Path::new("cc"), &both, &g).unwrap().unwrap().name(&g)
	);
}

#[test]
fn the_library_takes_the_chosen_crates_whole_and_leaves_the_toolchain_to_the_executable() {
	let g = group(&["libfar-2.rlib"]);
	let line = args(LINE);
	let line = Line::new(Path::new("cc"), &line, &g).unwrap().unwrap();
	assert_eq!(
		line.shared(&["libfar-2.rlib"]),
		[
			"-m64",
			"-Wl,--as-needed",
			"-Wl,-Bstatic",
			"-Wl,--whole-archive",
			"/p/deps/libfar-2.rlib",
			"-Wl,--no-whole-archive",
			"-Wl,-Bdynamic",
			"-lc",
			"-fuse-ld=lld",
			"-L",
			"/p/build/far-4/out",
		]
	);
}

#[test]
fn the_library_replaces_the_chosen_crates_in_the_proof_and_the_executable() {
	let g = group(&["libfar-2.rlib"]);
	let line = args(LINE);
	let line = Line::new(Path::new("cc"), &line, &g).unwrap().unwrap();
	let library = Path::new("/p/deps/x.so");
	// The proof links nothing of the program's own.
	assert_eq!(
		line.substitute(&["libfar-2.rlib"], library, false).unwrap(),
		[
			"-m64",
			"-Wl,--as-needed",
			"-Wl,-Bstatic",
			"-Wl,-Bdynamic",
			"/p/deps/x.so",
			"-Wl,-Bstatic",
			"/sysroot/lib/libstd-3.rlib",
			"-Wl,-Bdynamic",
			"-lc",
			"-fuse-ld=lld",
			"-L",
			"/p/build/far-4/out",
			"-pie",
		]
	);
	let mut expected = args(LINE);
	expected.splice(6..7, args(&["-Wl,-Bdynamic", "/p/deps/x.so", "-Wl,-Bstatic"]));
	assert_eq!(line.substitute(&["libfar-2.rlib"], library, true).unwrap(), expected);
}
