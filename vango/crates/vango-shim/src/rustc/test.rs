use super::*;

fn os(args: &[&str]) -> Vec<OsString> {
	args.iter().map(OsString::from).collect()
}

#[test]
fn splits_workspace_wrapper() {
	let call = Call::split(os(&["shim", "clippy-driver", "/bin/rustc", "--crate-name", "x"])).unwrap();
	assert_eq!(call.programs, os(&["clippy-driver", "/bin/rustc"]));
	assert_eq!(call.args, os(&["--crate-name", "x"]));
	let call = Call::split(os(&["shim", "rustc", "-", "--crate-name", "___"])).unwrap();
	assert_eq!(call.programs, os(&["rustc"]));
	let call = Call::split(os(&["shim", "rustc", "-vV"])).unwrap();
	assert_eq!(call.args, os(&["-vV"]));
	let call = Call::split(os(&["shim", "rustc", "src/main.rs", "--crate-name", "x"])).unwrap();
	assert_eq!(call.programs, os(&["rustc"]));
}

const CARGO: &[&str] = &[
	"--crate-name",
	"app",
	"--edition=2021",
	"src/main.rs",
	"--error-format=json",
	"--crate-type",
	"bin",
	"--emit=dep-info,link",
	"-C",
	"extra-filename=-0a1b",
	"--out-dir",
	"/w/target/debug/deps",
	"-L",
	"dependency=/w/target/debug/deps",
	"--extern",
	"dep=/w/target/debug/deps/libdep-9f.rlib",
	"--extern",
	"noprelude:alloc",
];

#[test]
fn plans_cargo_bin() {
	let unit = Unit::plan(&os(CARGO), None).unwrap();
	assert_eq!(unit.stem, "app-0a1b");
	assert_eq!(unit.out_dir, PathBuf::from("/w/target/debug/deps"));
	assert_eq!(unit.link, Some(None));
	assert_eq!(unit.externs, [PathBuf::from("/w/target/debug/deps/libdep-9f.rlib")]);
	assert!(unit.owns("app-0a1b"));
	assert!(unit.owns("app-0a1b.d"));
	assert!(unit.owns("libapp-0a1b.rlib"));
	assert!(!unit.owns("app-0a1bc"));
	assert!(!unit.owns("libdep-9f.rlib"));

	let mut linked = CARGO.to_vec();
	linked.extend(["-C", "linker=/x/clang", "-Clinker=/y/cc"]);
	assert_eq!(Unit::plan(&os(&linked), None).unwrap().link, Some(Some("/y/cc".into())));
}

#[test]
fn passes_non_compiles() {
	assert!(Unit::plan(&os(&["-vV"]), None).is_err());
	assert!(Unit::plan(&os(&["-", "--crate-name", "___", "--print=file-names"]), None).is_err());
	let mut printing = CARGO.to_vec();
	printing.push("--print=cfg");
	assert!(Unit::plan(&os(&printing), None).is_err());
	let check: Vec<&str> = CARGO
		.iter()
		.map(|arg| {
			if *arg == "--emit=dep-info,link" {
				"--emit=metadata"
			} else {
				arg
			}
		})
		.collect();
	assert!(Unit::plan(&os(&check), None).is_err());
}

#[test]
fn reads_argfiles() {
	let dir = tempfile::tempdir().unwrap();
	let argfile = dir.path().join("args");
	fs::write(&argfile, CARGO[2..].join("\n")).unwrap();
	let unit = Unit::plan(&os(&["--crate-name", "app", &format!("@{}", argfile.display())]), None).unwrap();
	assert_eq!(unit.stem, "app-0a1b");
}

#[test]
fn keys_linker_arguments_as_written() {
	let mut args = CARGO.to_vec();
	args.extend([
		"-C",
		"link-arg=-Wl,-rpath,/w/lib",
		"-Clink-args=-Wl,-rpath,/w/x",
		"-Clink_arg=-Wl,-rpath,/w/y",
		"-C",
		"link_args=-Wl,-rpath,/w/z",
		"-Zpre-link-args=-Wl,-rpath,/w/p",
		"-C",
		"opt-level=3",
	]);
	let unit = Unit::plan(&os(&args), None).unwrap();
	let embedded: Vec<&str> = unit
		.args
		.iter()
		.filter(|(keying, _)| *keying == Keying::Embedded)
		.map(|(_, arg)| arg.as_str())
		.collect();
	assert_eq!(
		embedded,
		[
			"link-arg=-Wl,-rpath,/w/lib",
			"-Clink-args=-Wl,-rpath,/w/x",
			"-Clink_arg=-Wl,-rpath,/w/y",
			"link_args=-Wl,-rpath,/w/z",
			"-Zpre-link-args=-Wl,-rpath,/w/p",
		]
	);
	assert!(unit.args.contains(&(Keying::Located, "--out-dir".into())));
}

#[test]
fn reads_underscore_codegen_options() {
	let mut args = CARGO.to_vec();
	args.extend(["-C", "extra_filename=-ffff"]);
	assert_eq!(Unit::plan(&os(&args), None).unwrap().stem, "app-ffff");
}

#[test]
fn keys_archives_in_the_crates_own_out_dir() {
	let own = tempfile::tempdir().unwrap();
	let sys = tempfile::tempdir().unwrap();
	let out = own.path().join("out");
	fs::create_dir(&out).unwrap();
	for dir in [&out, &sys.path().to_owned()] {
		for name in ["libb.a", "a.lib", "liba.so", "notes.txt"] {
			fs::write(dir.join(name), name).unwrap();
		}
	}
	fs::write(sys.path().join("libnamed.a"), "").unwrap();
	let mut args = CARGO.to_vec();
	let native = format!("native={}", out.display());
	let all = sys.path().display().to_string();
	args.extend([
		"-L",
		&native,
		"-L",
		&all,
		"-L",
		"dependency=/nowhere",
		"-L",
		"native=/nowhere",
		"-l",
		"static=named",
	]);
	let unit = Unit::plan(&os(&args), Some(&out)).unwrap();
	// Another crate's search directory, as Cargo passes a `-sys` crate's to its dependents, adds only
	// the archive an `-l static` names.
	assert_eq!(
		unit.statics,
		[sys.path().join("libnamed.a"), out.join("a.lib"), out.join("libb.a")]
	);
	let unit = Unit::plan(&os(&args), None).unwrap();
	assert_eq!(unit.statics, [sys.path().join("libnamed.a")]);
}

#[test]
fn knows_only_some_default_linkers() {
	assert_eq!(default_linker("x86_64-pc-windows-msvc"), Some("link.exe"));
	assert_eq!(default_linker("x86_64-unknown-linux-gnu"), Some("cc"));
	assert_eq!(default_linker("aarch64-apple-darwin"), Some("cc"));
	assert_eq!(default_linker("wasm32-wasip1"), Some("rust-lld"));
	assert_eq!(default_linker("wasm32-wasip2"), Some("wasm-component-ld"));
	for target in [
		"x86_64-pc-windows-gnu",
		"thumbv7em-none-eabihf",
		"x86_64-unknown-uefi",
		"wasm32-unknown-emscripten",
	] {
		assert_eq!(default_linker(target), None, "{target}");
	}
}

#[test]
fn remaps_only_the_workspace_root() {
	assert!(Unit::plan(&os(CARGO), None).unwrap().remap_cwd);
	// Cargo runs a package outside the workspace from its own root and names its source absolutely.
	let outside: Vec<&str> = CARGO
		.iter()
		.map(|arg| {
			if *arg == "src/main.rs" {
				if cfg!(windows) {
					r"C:\elsewhere\src\main.rs"
				} else {
					"/elsewhere/src/main.rs"
				}
			} else {
				arg
			}
		})
		.collect();
	assert!(!Unit::plan(&os(&outside), None).unwrap().remap_cwd);
	for extra in [
		&["--remap-path-prefix", "/w=/src"][..],
		&["--remap-path-prefix=/w=/src"],
		&["--remap-path-scope=debuginfo"],
		&["-Zremap-cwd-prefix=."],
		&["-Z", "remap_cwd_prefix=."],
	] {
		let mut args = CARGO.to_vec();
		args.extend(extra);
		assert!(!Unit::plan(&os(&args), None).unwrap().remap_cwd, "{extra:?}");
	}
}

#[test]
fn mounts_only_compiler_locations() {
	let mut args = CARGO.to_vec();
	args.extend([
		"-Cincremental=/w/target/inc",
		"--extern=other=/outside/lib.rlib",
		"-Lnative=/w/target/native",
		"-Clink-arg=-Wl,-rpath,/w/target/lib",
	]);
	let args = Unit::plan(&os(&args), None)
		.unwrap()
		.mounted_args(Path::new("/w"), Some(Path::new("/w/target")));
	for expected in [
		"/vango/out",
		"dependency=/vango/target/debug/deps",
		"dep=/vango/target/debug/deps/libdep-9f.rlib",
		"-Cincremental=/vango/inc",
		"--extern=other=/outside/lib.rlib",
		"-Lnative=/vango/target/native",
		"-Clink-arg=-Wl,-rpath,/w/target/lib",
	] {
		assert!(args.iter().any(|arg| arg == expected), "{args:?}");
	}
}
