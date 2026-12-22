use std::{fs, path::Path};

#[cfg(target_os = "linux")]
use super::Driver;
use super::{Crate, Group, Line, runtime_only};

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
	let mut opaque = line.clone();
	opaque.push("-Wl,@native.rsp".into());
	assert!(Line::new(Path::new("cc"), &opaque, &g).unwrap().is_none());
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
			"-Wl,--push-state,-Bdynamic",
			"/p/deps/x.so",
			"-Wl,--pop-state",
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
	expected.splice(
		6..7,
		args(&["-Wl,--push-state,-Bdynamic", "/p/deps/x.so", "-Wl,--pop-state"]),
	);
	assert_eq!(line.substitute(&["libfar-2.rlib"], library, true).unwrap(), expected);
}

#[test]
fn forwarded_search_paths_and_static_state() {
	let g = group(&["libfar-2.rlib"]);
	let mut a = args(LINE);
	a.splice(
		4..5,
		args(&[
			"-Wl,-Bstatic",
			"-L/p/deps/rustcABC/tmp",
			"-Xlinker",
			"-L",
			"-Xlinker",
			"/p/deps/rustcABC/native",
			"-Wl,-L,/p/deps/rustcABC/dir",
			"-L/keep",
			"-Xlinker",
			"-Bstatic",
		]),
	);
	let line = Line::new(Path::new("cc"), &a, &g).unwrap().unwrap();
	let proof = line
		.substitute(&["libfar-2.rlib"], Path::new("/p/lib.so"), false)
		.unwrap();
	for args in [&proof, &line.shared(&["libfar-2.rlib"])] {
		assert!(!args.iter().any(|a| a.contains("rustcABC")), "{args:?}");
		assert!(args.iter().any(|a| a == "-L/keep"));
	}
	assert!(
		proof
			.windows(3)
			.any(|w| w == ["-Wl,--push-state,-Bdynamic", "/p/lib.so", "-Wl,--pop-state"])
	);
}

#[test]
fn explicit_native_and_opaque_inputs_decline_prelinking() {
	let g = group(&["libfar-2.rlib"]);
	for option in [
		"-Wl,--whole-archive",
		"-Wl,-whole-archive",
		"-Xlinker /lib/with,comma.a",
		"/lib/direct.o",
		"/p/build/app/out/native.o",
		"-Wl,/p/deps/native.o",
		"lib.a",
		"-l:archive",
		"-l:foo.so.1",
		"-l :lib.a",
		"-lfoo.o",
		"-Wl,--library=:foo",
		"@opts",
		"-Wl,-T,script",
		"-Tscript",
		"--script=foo",
		"-Wl,--default-script,foo",
		"-Wl,--start-lib",
		"--end-lib",
		"-Wl,--wrap,sym",
		"--defsym=sym=1",
	] {
		let mut a = args(LINE);
		a.extend(option.split_whitespace().map(String::from));
		assert!(Line::new(Path::new("cc"), &a, &g).unwrap().is_none(), "{option}");
	}
}

#[test]
fn paired_operands_are_not_native_inputs() {
	let g = group(&["libfar-2.rlib"]);
	let mut a = args(LINE);
	a.extend(args(&[
		"-Wl,-rpath,dir.a,--soname,name.o",
		"-l:libfoo.so",
		"/p/incremental/app/file.o",
	]));
	let line = Line::new(Path::new("cc"), &a, &g).unwrap().unwrap();
	assert!(line.objects.contains(&Path::new("/p/incremental/app/file.o")));
	assert!(line.auxiliary.ends_with(&args(&[
		"-Wl,-rpath",
		"-Wl,dir.a",
		"-Wl,--soname",
		"-Wl,name.o",
		"-l:libfoo.so"
	])));
}

const HEADER: &str = "reference\textracted\tsymbol\n";

fn extraction(path: &Path) -> String {
	format!("{HEADER}source.o\t{}(helper.o)\thelper\n", path.display())
}

#[test]
fn runtime_only_accepts_compiler_and_c_helpers() {
	let dir = tempfile::tempdir().unwrap();
	assert!(runtime_only(HEADER, &["missing"], dir.path()));
	fs::create_dir(dir.path().join("project")).unwrap();
	for name in [
		"libgcc.a",
		"libc_nonshared.a",
		"libclang_rt.builtins-aarch64.a",
		"libclang_rt.builtins.a",
	] {
		let archive = dir.path().join(name);
		fs::write(&archive, []).unwrap();
		assert!(
			runtime_only(&extraction(Path::new(name)), &["project"], dir.path()),
			"{name}"
		);
	}
}

#[test]
fn runtime_only_rejects_stateful_and_unknown_archives() {
	let dir = tempfile::tempdir().unwrap();
	for name in ["libgcc_eh.a", "libproject.a", "libclang_rt.builtins-fake.so"] {
		let archive = dir.path().join(name);
		fs::write(&archive, []).unwrap();
		assert!(!runtime_only(&extraction(&archive), &[], dir.path()), "{name}");
	}
}

#[test]
fn runtime_only_requires_a_complete_trace() {
	let dir = tempfile::tempdir().unwrap();
	let archive = dir.path().join("libgcc.a");
	let trace = extraction(&archive);
	assert!(!runtime_only(&trace, &[], dir.path()));
	fs::write(archive, []).unwrap();
	for bad in [
		String::new(),
		trace.replace("extracted", "other"),
		trace.replace("source.o", ""),
		trace.replace("(helper.o)", "(helper.o"),
		trace.replace("\thelper\n", "\n"),
		trace.replace("\thelper\n", "\thelper\textra\n"),
		format!("{trace}bad\n"),
	] {
		assert!(!runtime_only(&bad, &[], dir.path()), "{bad:?}");
	}
}

#[test]
fn runtime_only_rejects_archives_under_explicit_paths() {
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path();
	let sub = root.join("native");
	fs::create_dir(&sub).unwrap();
	let archive = sub.join("libgcc.a");
	fs::write(&archive, []).unwrap();
	let trace = extraction(&archive);
	for path in [
		"native",
		"native/../native",
		".",
		"missing",
		"=/native",
		"$SYSROOT/native",
	] {
		assert!(!runtime_only(&trace, &[path], root), "{path:?}");
	}
	#[cfg(unix)]
	{
		let outside = root.join("outside");
		fs::create_dir(&outside).unwrap();
		fs::write(outside.join("libgcc.a"), []).unwrap();
		std::os::unix::fs::symlink(&outside, sub.join("escape")).unwrap();
		assert!(!runtime_only(
			&extraction(Path::new("native/escape/libgcc.a")),
			&["native"],
			root
		));
		let alias = root.join("alias");
		std::os::unix::fs::symlink(&sub, &alias).unwrap();
		assert!(!runtime_only(&trace, &["alias"], root));
		assert!(!runtime_only(&extraction(&alias.join("libgcc.a")), &["native"], root));
		let link = root.join("libgcc.a");
		std::os::unix::fs::symlink(&archive, &link).unwrap();
		assert!(!runtime_only(&extraction(&link), &["native"], root));
		let unwinder = root.join("libgcc_eh.a");
		fs::write(&unwinder, []).unwrap();
		let redirected = sub.join("libclang_rt.builtins.a");
		std::os::unix::fs::symlink(unwinder, &redirected).unwrap();
		assert!(!runtime_only(&extraction(&redirected), &["native"], root));
		assert!(!runtime_only(&extraction(&redirected), &[], root));
	}
}

#[test]
fn search_paths_survive_static_mode_and_archive_suffixes() {
	let g = group(&["libfar-2.rlib"]);
	let dir = tempfile::tempdir().unwrap();
	let native = dir.path().join("native.a");
	fs::create_dir(&native).unwrap();
	let archive = native.join("libgcc.a");
	fs::write(&archive, []).unwrap();
	let path = native.to_str().unwrap();
	for flag in ["-L", "-library-path", "--library-path"] {
		let join = if flag == "-L" { "" } else { "=" };
		for option in [format!("-Wl,{flag}{join}{path}"), format!("-Wl,{flag},{path}")] {
			let mut a = args(&[
				"-fuse-ld=lld",
				"/p/deps/libfar-2.rlib",
				"-o",
				"/p/deps/app",
				"-Wl,-Bstatic",
			]);
			a.push(option.clone());
			let line = Line::new(Path::new("cc"), &a, &g).unwrap().unwrap();
			assert!(
				!runtime_only(&extraction(&archive), &line.search, dir.path()),
				"{option}"
			);
			for args in [
				line.shared(&["libfar-2.rlib"]),
				line.substitute(&["libfar-2.rlib"], Path::new("/p/lib.so"), false)
					.unwrap(),
			] {
				assert!(args.iter().any(|arg| arg.ends_with(path)), "{option}: {args:?}");
			}
		}
	}
}

#[test]
fn static_library_operands_decline_prelinking() {
	let g = group(&["libfar-2.rlib"]);
	for on in ["Bstatic", "dn", "non_shared"] {
		for dash in ["-", "--"] {
			for lib in ["-lfoo", "-l,foo", "-library=bar", "--library,baz"] {
				let mut a = args(LINE);
				a.push(format!("-Wl,{dash}{on},--push-state,-Bdynamic,--pop-state,{lib}"));
				assert!(Line::new(Path::new("cc"), &a, &g).unwrap().is_none(), "{a:?}");
			}
		}
	}
}

/// An object `rustc` could emit as its allocator shim, defining `symbol`.
#[cfg(target_os = "linux")]
fn shim(deps: &Path, symbol: &str) -> std::path::PathBuf {
	let source = deps.join("shim.c");
	fs::write(&source, format!("void {symbol}(void) {{}}")).unwrap();
	let object = deps.join(format!("app.{symbol}.rcgu.o"));
	let status = std::process::Command::new("cc")
		.arg("-c")
		.arg(source)
		.arg("-o")
		.arg(&object)
		.status()
		.unwrap();
	assert!(status.success());
	object
}

#[cfg(target_os = "linux")]
#[test]
fn a_custom_allocator_declines_prelinking() {
	let dir = tempfile::tempdir().unwrap();
	let deps = dir.path().join("deps");
	fs::create_dir(&deps).unwrap();
	let marker = shim(&deps, "__rust_no_alloc_shim_is_unstable_v2");
	let g = group(&["libfar.rlib"]);
	let crates = deps.join("libfar.rlib");
	let out = deps.join("app");
	let line = args(&["-fuse-ld=lld", crates.to_str().unwrap(), "-o", out.to_str().unwrap()]);
	let mut marked = line.clone();
	marked.push(marker.to_str().unwrap().into());
	for line in [line, marked] {
		let driver = Driver {
			program: Path::new("cc"),
			cwd: Path::new("."),
		};
		let linked = super::apply(driver, line.clone(), &g, &mut |_, _| panic!("trial link")).unwrap();
		assert_eq!(linked, (line, None));
	}
}

#[cfg(target_os = "linux")]
#[test]
fn concurrent_links_and_a_staged_cache_hit_publish_once() {
	use std::{os::unix::process::ExitStatusExt, process::ExitStatus, sync::mpsc, thread};
	let dir = tempfile::tempdir().unwrap();
	let deps = dir.path().join("deps");
	fs::create_dir(&deps).unwrap();
	let search = dir.path().join("native.o");
	fs::create_dir(&search).unwrap();
	fs::write(deps.join("libfar.rlib"), b"!<arch>\n").unwrap();
	let shim = shim(&deps, "__rust_alloc");
	let g = group(&["libfar.rlib"]);
	let a = args(&[
		shim.to_str().unwrap(),
		"-fuse-ld=lld",
		deps.join("libfar.rlib").to_str().unwrap(),
		"-L",
		search.to_str().unwrap(),
		"-o",
		deps.join("app").to_str().unwrap(),
	]);
	let cc = Path::new("cc");
	let driver = || Driver {
		program: cc,
		cwd: Path::new("."),
	};
	let name = Line::new(cc, &a, &g).unwrap().unwrap().name(&g);
	let json = deps.join(format!("{name}.json"));
	let hit = tempfile::tempdir_in(&deps).unwrap();
	fs::write(
		hit.path().join(format!("{name}.json")),
		br#"{"crates":["libfar.rlib"]}"#,
	)
	.unwrap();
	fs::write(hit.path().join(format!("{name}.so")), b"cached").unwrap();
	let (started, wait) = mpsc::channel();
	let (ready, resume) = mpsc::channel();
	thread::scope(|scope| {
		let first = a.clone();
		let group = &g;
		scope.spawn(move || {
			super::apply(driver(), first, group, &mut |args, _| {
				if args.iter().any(|a| a == "-shared") {
					let out = args.windows(2).find(|w| w[0] == "-o").unwrap();
					fs::write(&out[1], b"local")?;
					let trace = args.iter().find_map(|a| a.strip_prefix("--why-extract=")).unwrap();
					fs::write(trace, b"reference\textracted\tsymbol\n")?;
					started.send(()).unwrap();
					resume.recv().unwrap();
				}
				Ok(ExitStatus::from_raw(0))
			})
			.unwrap();
		});
		wait.recv().unwrap();
		scope.spawn(|| super::publish(&json, hit.path()).unwrap());
		scope.spawn(|| super::apply(driver(), a.clone(), &g, &mut |_, _| panic!("duplicate link")).unwrap());
		ready.send(()).unwrap();
	});
	assert_eq!(fs::read(json.with_extension("so")).unwrap(), b"local");
	assert_eq!(super::read(&json).unwrap().unwrap().crates, ["libfar.rlib"]);
}
