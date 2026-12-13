use super::*;

#[test]
fn parses_both_directive_spellings() {
	let directives = Directives::parse(
		"cargo:rerun-if-changed=src/a.c\ncargo::rerun-if-env-changed=CC\nnot a directive\ncargo::rustc-link-lib=static=a\ncargo::rerun-if-changed=include\n",
	);
	assert_eq!(
		directives,
		Directives {
			changed: vec!["src/a.c".into(), "include".into()],
			env: vec!["CC".into()],
		}
	);
}

#[test]
fn finds_the_script_beside_its_trampoline() {
	let dir = tempfile::tempdir().unwrap();
	let build = dir.path().join("build/app-0a1b");
	fs::create_dir_all(&build).unwrap();
	fs::write(build.join("build_script_build-0a1b.real"), "").unwrap();
	let run = |name: &str| invoked(&[build.join(name).into_os_string()]);
	assert_eq!(
		run("build-script-build"),
		Some(build.join("build_script_build-0a1b.real"))
	);
	assert_eq!(
		run("build_script_build-0a1b"),
		Some(build.join("build_script_build-0a1b.real"))
	);
	assert_eq!(run("vango-shim"), None);
	// A Unix trampoline runs the shim with the path Cargo ran.
	let path = build.join("build-script-build").into_os_string();
	assert_eq!(
		invoked(&["/bin/vango-shim".into(), MARKER.into(), path]),
		Some(build.join("build_script_build-0a1b.real"))
	);
	// Arguments mean this is not Cargo running a build script.
	assert_eq!(invoked(&[build.join("build-script-build").into(), "x".into()]), None);
}

#[test]
fn keys_cargos_variables_but_not_its_jobserver() {
	assert_eq!(keyed_env("CARGO_MANIFEST_DIR"), Some(Keying::Located));
	assert_eq!(keyed_env("DEP_SQLITE3_INCLUDE"), Some(Keying::Located));
	assert_eq!(keyed_env("OPT_LEVEL"), Some(Keying::Embedded));
	assert_eq!(keyed_env("CARGO_MAKEFLAGS"), None);
	assert_eq!(keyed_env("NUM_JOBS"), None);
	assert_eq!(keyed_env("CC"), None, "left to the script's rerun-if-env-changed");
}

fn env(vars: &[(&str, &str)]) -> Env {
	vars.iter().map(|(name, value)| (name.into(), value.into())).collect()
}

fn compilers(env: &Env) -> BTreeMap<String, String> {
	serde_json::from_str(env[&OsString::from(cc::COMPILERS)].to_str().unwrap()).unwrap()
}

fn get<'a>(env: &'a Env, name: &str) -> Option<&'a str> {
	env.get(&OsString::from(name)).map(|value| value.to_str().unwrap())
}

#[test]
fn interposes_the_compilers_cc_would_pick() {
	let triple = "x86_64-unknown-linux-gnu";
	let mut native = env(&[("HOST", triple), ("TARGET", triple)]);
	interpose(&mut native).unwrap();
	let chosen = compilers(&native);
	// `cc`'s defaults, through the last variable `cc` looks at, so it names every one in its search.
	let cc = get(&native, "CC").unwrap();
	let cxx = get(&native, "CXX").unwrap();
	assert_eq!(get(&native, "HOST_CC"), None);
	let stem = |path: &str| Path::new(path).file_stem().unwrap().to_str().unwrap().to_owned();
	assert_eq!((stem(cc), stem(cxx)), ("cc".into(), "c++".into()));
	assert_eq!((chosen[cc].as_str(), chosen[cxx].as_str()), ("cc", "c++"));

	// A variable already set stays the one that wins, its wrapper and flags kept.
	let mut set = env(&[
		("HOST", triple),
		("TARGET", triple),
		("CC", "sccache gcc -m64"),
		("CXX_x86_64_unknown_linux_gnu", "clang++"),
	]);
	interpose(&mut set).unwrap();
	let chosen = compilers(&set);
	let cc = get(&set, "CC").unwrap();
	assert_eq!(stem(cc), "gcc");
	assert_eq!(chosen[cc], "sccache gcc -m64");
	assert_eq!(get(&set, "HOST_CC"), None);
	let cxx = get(&set, "CXX_x86_64_unknown_linux_gnu").unwrap();
	assert_eq!(chosen[cxx], "clang++");

	// Cross: the target's default is a prefixed compiler the shim does not guess, and LTO through the
	// linker plugin makes `cc` prefer clang.
	let mut cross = env(&[("HOST", triple), ("TARGET", "aarch64-unknown-linux-gnu")]);
	interpose(&mut cross).unwrap();
	assert!(get(&cross, "TARGET_CC").is_none() && get(&cross, "HOST_CC").is_some());
	let mut lto = env(&[
		("HOST", triple),
		("TARGET", triple),
		("CARGO_ENCODED_RUSTFLAGS", "-Clinker-plugin-lto"),
	]);
	interpose(&mut lto).unwrap();
	assert!(get(&lto, "HOST_CC").is_none() && get(&lto, cc::COMPILERS).is_none());
}

#[test]
fn takes_cl_as_the_default_only_in_its_developer_shell() {
	let dir = tempfile::tempdir().unwrap();
	fs::write(dir.path().join("cl.exe"), "").unwrap();
	let path = dir.path().to_str().unwrap();
	let triple = "x86_64-pc-windows-msvc";
	let shell = [
		("VCINSTALLDIR", r"C:\VS\VC\"),
		("VSCMD_ARG_TGT_ARCH", "x64"),
		("PATH", path),
	];
	assert_eq!(
		default_compiler(triple, &env(&shell), &mut Vec::new()),
		Some(DefaultCompiler::Msvc)
	);
	assert_eq!(
		default_compiler("x86_64-unknown-linux-gnu", &env(&[]), &mut Vec::new()),
		Some(DefaultCompiler::Gnu)
	);
	// Outside the shell, for another architecture, or without `cl.exe` on `PATH`, `cc` finds Visual
	// Studio itself.
	for vars in [
		&shell[1..],
		&[shell[0], ("VSCMD_ARG_TGT_ARCH", "x86"), shell[2]][..],
		&[shell[0], shell[1], ("PATH", "/nowhere")],
	] {
		assert_eq!(default_compiler(triple, &env(vars), &mut Vec::new()), None, "{vars:?}");
	}
	assert_eq!(
		default_compiler("x86_64-pc-windows-gnu", &env(&shell), &mut Vec::new()),
		None
	);
}

#[test]
fn keys_and_nests_on_the_compiler_the_build_chose() {
	let triple = "x86_64-unknown-linux-gnu";
	let given = env(&[("HOST", triple), ("TARGET", triple), ("CC", "gcc -O2")]);
	let (keyed, interposed, _) = environments(given);
	// `rerun-if-env-changed=CC` hashes the compiler chosen, not the trampoline that stands in for it.
	assert_eq!(get(&keyed, "CC"), Some("gcc -O2"));
	let trampoline = get(&interposed, "CC").unwrap().to_owned();
	assert_ne!(trampoline, "gcc -O2");

	// A nested `cargo` inherits the outer run's trampoline and map, and its script keys and runs the
	// same compiler rather than a trampoline wrapping itself.
	let (keyed, interposed, _) = environments(interposed);
	assert_eq!(get(&keyed, "CC"), Some("gcc -O2"));
	assert_eq!(get(&keyed, cc::COMPILERS), None);
	assert_eq!(compilers(&interposed)[get(&interposed, "CC").unwrap()], "gcc -O2");
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod traced {
	use super::*;

	fn cacheable(program: &str, args: &[&str], disappear: bool) -> bool {
		let dir = tempfile::tempdir().unwrap();
		let file = dir.path().join("data");
		fs::write(&file, "input\n").unwrap();
		std::os::unix::fs::symlink("data", dir.path().join("alias")).unwrap();
		let out = dir.path().join("out");
		let action = Action::new(env(&[("OUT_DIR", out.to_str().unwrap())])).unwrap();
		let run = Run {
			action: &action,
			started: SystemTime::now(),
			stdout: &[],
			stderr: &[],
			report: &out,
			chose: &[],
			reads: None,
		};
		let mut command = Command::new(program);
		command.current_dir(dir.path()).args(args).stdout(Stdio::null());
		let (mut child, trace) = Trace::spawn(command).unwrap();
		assert!(child.wait().unwrap().success());
		let reads = trace.finish().unwrap();
		if disappear {
			fs::remove_file(file).unwrap();
		}
		run.traced(&reads, &out, &mut BTreeMap::new()).unwrap()
	}

	#[test]
	fn stable_read() {
		assert!(cacheable("cat", &["data"], false));
	}

	#[test]
	fn deleted_by_script() {
		assert!(!cacheable("sh", &["-c", "read value <data && rm data"], false));
	}

	#[test]
	fn virtual_read() {
		assert!(!cacheable("cat", &["/proc/cpuinfo"], false));
	}

	#[test]
	fn disappeared_before_submission() {
		assert!(!cacheable("cat", &["data"], true));
	}

	#[test]
	fn link_text() {
		assert!(!cacheable("readlink", &["alias"], false));
	}

	#[test]
	fn link_metadata() {
		assert!(!cacheable("test", &["-L", "alias"], false));
	}
}
