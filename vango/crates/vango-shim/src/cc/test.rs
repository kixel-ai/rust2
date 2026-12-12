use super::*;

fn plan(args: &[&str]) -> Plan {
	Plan::of(Driver::Gnu, &args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>())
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
			source: "/home/u/.cargo/registry/src/x/sqlite3/sqlite3.c".into(),
			output: "/w/target/debug/build/x-1/out/0a-sqlite3.o".into(),
			debug: true,
		}
	);
	assert_eq!(
		plan(&["-c", "a.cpp", "-oa.o", "-std=c++17", "-xc++"]),
		Plan::Compile {
			source: "a.cpp".into(),
			output: "a.o".into(),
			debug: false,
		}
	);
	// The last `-g` level wins, and `-gz` only compresses debug info.
	assert_eq!(
		plan(&["-c", "a.c", "-o", "a.o", "-g", "-gz", "-g0"]),
		Plan::Compile {
			source: "a.c".into(),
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

fn msvc(clang: bool, args: &[&str]) -> Plan {
	Plan::of(
		Driver::Msvc { clang },
		&args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>(),
	)
}

#[test]
fn picks_the_driver_by_file_name() {
	assert_eq!(
		Driver::of(r"C:\VS\bin\HostX64\x64\cl.exe"),
		Driver::Msvc { clang: false }
	);
	assert_eq!(Driver::of("CL"), Driver::Msvc { clang: false });
	assert_eq!(Driver::of("clang-cl.exe"), Driver::Msvc { clang: true });
	assert_eq!(Driver::of("clang"), Driver::Gnu);
	assert_eq!(Driver::of("/usr/bin/cc"), Driver::Gnu);
}

#[test]
fn plans_cc_crate_msvc_compiles() {
	// What the `cc` crate passes `cl` for a bundled C library, and a `.cc` source it marks with `-Tp`.
	let args = [
		"-nologo",
		"-MD",
		"-O2",
		"-Z7",
		"-Brepro",
		"-I",
		r"C:\w\target\debug\build\x-1\out\include",
		"-W4",
		"-DNDEBUG=1",
		r"-FoC:\w\target\debug\build\x-1\out\0a-x.o",
		"-c",
		r"C:\w\x\src\x.c",
	];
	assert_eq!(
		msvc(false, &args),
		Plan::Compile {
			source: r"C:\w\x\src\x.c".into(),
			output: r"C:\w\target\debug\build\x-1\out\0a-x.o".into(),
			debug: true,
		}
	);
	assert_eq!(
		msvc(
			false,
			&["/nologo", "/EHsc", "/std:c++17", "/Fo:", "a.obj", "/c", "-Tpa.cc"]
		),
		Plan::Compile {
			source: "a.cc".into(),
			output: "a.obj".into(),
			debug: false,
		}
	);
	// `clang-cl` takes GCC-style flags too, and `--` ends the options before a path that looks like one.
	assert_eq!(
		msvc(
			true,
			&[
				"-nologo",
				"-fno-omit-frame-pointer",
				"-m64",
				"--target=x86_64-pc-windows-msvc",
				"-Xclang",
				"-gno-codeview-command-line",
				"-Foa.o",
				"-c",
				"--",
				"/src/a.cc"
			]
		),
		Plan::Compile {
			source: "/src/a.cc".into(),
			output: "a.o".into(),
			debug: false,
		}
	);
}

#[test]
fn msvc_probes_read_only_the_compiler() {
	assert_eq!(msvc(false, &["-E", r"C:\w\out\detect.c"]), Plan::Probe);
	assert_eq!(msvc(true, &["--version"]), Plan::Probe);
}

#[test]
fn refuses_msvc_compiles_it_cannot_observe() {
	for (clang, args) in [
		// A link, a compile with no named object, and two sources.
		(false, &["a.c", "/Fea.exe"][..]),
		(false, &["/c", "a.c"]),
		(false, &["/c", "a.c", "b.c", "/Foa.obj"]),
		// An object directory, a shared PDB, a precompiled header, a listing, and a response file.
		(false, &["/c", "a.c", r"/Foout\"]),
		(false, &["/c", "a.c", "/Foa.obj", "/Zi"]),
		(false, &["/c", "a.c", "/Foa.obj", "/Yuh.h"]),
		(false, &["/c", "a.c", "/Foa.obj", "/FAs"]),
		(false, &["/c", "a.c", "/Foa.obj", "@args.rsp"]),
		// `cl` links any file it cannot compile, and takes no GCC-style flags.
		(false, &["/c", "a.cc", "/Foa.obj"]),
		(false, &["/c", "a.c", "/Foa.obj", "-fno-builtin"]),
		// A side file through `clang-cl`'s own spellings.
		(true, &["/c", "a.c", "/Foa.obj", "-Xclang", "-ftime-trace"]),
		(true, &["/c", "a.c", "/Foa.obj", "/clang:-MD"]),
		(true, &["/c", "a.c", "/Foa.obj", "-fprofile-instr-generate"]),
	] {
		assert!(matches!(msvc(clang, args), Plan::Unsupported(_)), "{args:?}");
	}
}

#[test]
fn splits_show_includes_from_stdout() {
	let stdout = b"x.c\r\nNote: including file: C:\\w\\src\\hdr.h\r\nNote: including file:  C:\\Program Files\\inc\\stdio.h\r\nx.c(3): warning C4101: 'v': unreferenced local variable\r\n";
	let (headers, rest) = includes(stdout, b"Note: including file:");
	assert_eq!(
		headers.unwrap(),
		[
			PathBuf::from(r"C:\w\src\hdr.h"),
			PathBuf::from(r"C:\Program Files\inc\stdio.h")
		]
	);
	assert_eq!(
		rest,
		b"x.c\r\nx.c(3): warning C4101: 'v': unreferenced local variable\r\n"
	);
	let (headers, rest) = includes(b"Note: including file: \xff.h\n", b"Note: including file:");
	assert!(headers.is_err());
	assert!(rest.is_empty());
}

#[test]
fn splits_msvc_values_from_their_options() {
	assert_eq!(joined(r"-FoC:\w\a.o", false), ("-Fo", r"C:\w\a.o"));
	assert_eq!(joined(r"/Fo:C:\w\a.o", false), ("/Fo:", r"C:\w\a.o"));
	assert_eq!(joined(r"-IC:\w\inc", false), ("-I", r"C:\w\inc"));
	assert_eq!(
		joined("/clang:-ffile-prefix-map=a=b", true),
		("/clang:", "-ffile-prefix-map=a=b")
	);
	assert_eq!(joined("/clang:-O2", false), ("", "/clang:-O2"));
	assert_eq!(joined("-O2", false), ("", "-O2"));
	assert_eq!(joined(r"src\a.c", false), ("", r"src\a.c"));
}
