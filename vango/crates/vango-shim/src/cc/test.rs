use super::*;

fn plan(args: &[&str]) -> Plan {
	Plan::of(&args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>())
}

#[test]
fn plans_cc_crate_compiles() {
	// What the `cc` crate passes for a bundled C library.
	let args = [
		"-O0",
		"-ffunction-sections",
		"-fdata-sections",
		"-fPIC",
		"-gdwarf-4",
		"-fno-omit-frame-pointer",
		"-m64",
		"-I",
		"/w/target/debug/build/x-1/out/include",
		"-Wall",
		"-Wextra",
		"-DSQLITE_CORE",
		"-DNDEBUG=1",
		"-o",
		"/w/target/debug/build/x-1/out/0a-sqlite3.o",
		"-c",
		"/home/u/.cargo/registry/src/x/sqlite3/sqlite3.c",
	];
	assert_eq!(
		plan(&args),
		Plan::Compile {
			output: "/w/target/debug/build/x-1/out/0a-sqlite3.o".into(),
			debug: true,
		}
	);
	assert_eq!(
		plan(&["-c", "a.cpp", "-oa.o", "-std=c++17", "-xc++"]),
		Plan::Compile {
			output: "a.o".into(),
			debug: false,
		}
	);
	// The last `-g` level wins, and `-gz` only compresses debug info.
	assert_eq!(
		plan(&["-c", "a.c", "-o", "a.o", "-g", "-gz", "-g0"]),
		Plan::Compile {
			output: "a.o".into(),
			debug: false,
		}
	);
}

#[test]
fn probes_read_only_the_compiler() {
	assert_eq!(plan(&["-E", "/w/out/detect.c"]), Plan::Probe);
	assert_eq!(plan(&["--version"]), Plan::Probe);
	assert_eq!(plan(&["-print-search-dirs"]), Plan::Probe);
}

#[test]
fn refuses_what_it_cannot_observe() {
	for args in [
		// Links, and compiles of more or less than one source to one object.
		&["a.o", "-o", "a"][..],
		&["-c", "a.c", "b.c", "-o", "a.o"],
		&["-c", "a.c"],
		&["-c", "a.c", "-o", "-"],
		// Files of their own, beside the object.
		&["-c", "a.c", "-o", "a.o", "-gsplit-dwarf"],
		&["-c", "a.c", "-o", "a.o", "--coverage"],
		&["-c", "a.c", "-o", "a.o", "-fprofile-arcs"],
		&["-c", "a.c", "-o", "a.o", "-MD"],
		&["-c", "a.c", "-o", "a.o", "-Wp,-MD,a.d"],
		&["-c", "a.c", "-o", "a.o", "-save-temps"],
		&["-c", "a.c", "-o", "a.o", "@args"],
		&["-c", "a.c", "-o", "a.o", "-B/tools"],
		&["-c", "a.c", "-o"],
	] {
		assert!(matches!(plan(args), Plan::Unsupported(_)), "{args:?}");
	}
}
