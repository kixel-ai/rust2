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
	let unit = Unit::plan(&os(CARGO)).unwrap();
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
	assert_eq!(Unit::plan(&os(&linked)).unwrap().link, Some(Some("/y/cc".into())));
}

#[test]
fn passes_non_compiles() {
	assert!(Unit::plan(&os(&["-vV"])).is_err());
	assert!(Unit::plan(&os(&["-", "--crate-name", "___", "--print=file-names"])).is_err());
	let mut printing = CARGO.to_vec();
	printing.push("--print=cfg");
	assert!(Unit::plan(&os(&printing)).is_err());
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
	assert!(Unit::plan(&os(&check)).is_err());
}

#[test]
fn reads_argfiles() {
	let dir = tempfile::tempdir().unwrap();
	let argfile = dir.path().join("args");
	fs::write(&argfile, CARGO[2..].join("\n")).unwrap();
	let unit = Unit::plan(&os(&["--crate-name", "app", &format!("@{}", argfile.display())])).unwrap();
	assert_eq!(unit.stem, "app-0a1b");
}

#[test]
fn keys_linker_arguments_as_written() {
	let mut args = CARGO.to_vec();
	args.extend([
		"-C",
		"link-arg=-Wl,-rpath,/w/lib",
		"-Clink-args=-Wl,-rpath,/w/x",
		"-C",
		"opt-level=3",
	]);
	let unit = Unit::plan(&os(&args)).unwrap();
	let embedded: Vec<&str> = unit
		.args
		.iter()
		.filter(|(keying, _)| *keying == Keying::Embedded)
		.map(|(_, arg)| arg.as_str())
		.collect();
	assert_eq!(embedded, ["link-arg=-Wl,-rpath,/w/lib", "-Clink-args=-Wl,-rpath,/w/x"]);
	assert!(unit.args.contains(&(Keying::Located, "--out-dir".into())));
}

#[test]
fn keys_every_archive_in_native_search_directories() {
	let dir = tempfile::tempdir().unwrap();
	for name in ["libb.a", "a.lib", "liba.so", "notes.txt"] {
		fs::write(dir.path().join(name), name).unwrap();
	}
	let mut args = CARGO.to_vec();
	let native = format!("native={}", dir.path().display());
	args.extend(["-L", &native, "-L", "dependency=/nowhere", "-L", "native=/nowhere"]);
	let unit = Unit::plan(&os(&args)).unwrap();
	assert_eq!(unit.statics, [dir.path().join("a.lib"), dir.path().join("libb.a")]);
}

#[test]
fn knows_only_some_default_linkers() {
	assert_eq!(default_linker("x86_64-unknown-linux-gnu"), Some("cc"));
	assert_eq!(default_linker("aarch64-apple-darwin"), Some("cc"));
	assert_eq!(default_linker("wasm32-wasip1"), Some("rust-lld"));
	assert_eq!(default_linker("wasm32-wasip2"), Some("wasm-component-ld"));
	for target in [
		"x86_64-pc-windows-gnu",
		"x86_64-pc-windows-msvc",
		"thumbv7em-none-eabihf",
		"x86_64-unknown-uefi",
		"wasm32-unknown-emscripten",
	] {
		assert_eq!(default_linker(target), None, "{target}");
	}
}
