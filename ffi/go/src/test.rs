use super::*;

#[test]
fn package_names_are_identifiers() {
	let mut api = ir::Api::of(vec![]);
	// A crate's package keeps the prefix where stripping it leaves no identifier, and one Go,
	// cgo, or the runtime takes gains a trailing `_`.
	let names = [
		("lock", "lock"),
		("lock_", "lock_"),
		("lock_2d", "lock2d"),
		("lock_rt", "rt_"),
		("lock_func", "func_"),
		("lock_main", "main_"),
	];
	api.crates = names.map(|(krate, _)| krate.into()).to_vec();
	let generated = generate(&Abi::new(&api, "lock"), "lock", 0, "lock").unwrap();
	for (krate, name) in names {
		assert_eq!(generated.names[&format!("crate {krate}")], name);
	}
}

/// A constant only some of the targets Go links have is in a file only those compile, and
/// one only a target Go links none of has is in none.
#[test]
fn gates_constants_by_build_constraint() {
	// An API serving each of these, as `(triple, pointer width, arch, os, env)`, as rust2-c's
	// gate tests build theirs.
	let mut api = crate::ir::Api::of(vec![]);
	api.targets.clear();
	for (triple, width, arch, os, env) in [
		("x86_64-unknown-linux-gnu", "64", "x86_64", "linux", "gnu"),
		("x86_64-linux-android", "64", "x86_64", "android", ""),
		("wasm32-wasip1", "32", "wasm32", "wasi", "p1"),
	] {
		api.targets.push(triple.to_string());
		let cfgs = [
			("TARGET_POINTER_WIDTH", width),
			("TARGET_ARCH", arch),
			("TARGET_OS", os),
			("TARGET_ENV", env),
			("TARGET_ABI", ""),
		];
		let profile = crate::ir::Profile {
			root: "debug".into(),
			dir: Some("debug".into()),
			opt_level: "0".into(),
			debug_assertions: true,
			panic: "unwind".into(),
			debug: true,
			cfgs: vec![cfgs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()],
			vars: Default::default(),
		};
		api.profiles.insert(triple.to_string(), profile);
	}
	api.crates = vec!["gated".into()];
	api.links = (api.targets.iter()).map(|t| (t.clone(), vec![])).collect();
	let constant = |name: &str, on: u64| crate::ir::Constant {
		path: vec!["gated".into(), name.into()],
		home: Home {
			krate: "gated".into(),
			outside: 1,
		},
		span: rust2_ir::SourceSpan::DUMMY,
		on: crate::ir::On(on),
		docs: String::new(),
		deprecated: None,
		value: Literal::Bool(true),
	};
	api.constants = vec![
		constant("BOTH", 0b011),
		constant("LINUX", 0b001),
		constant("ANDROID", 0b010),
		constant("ALSO_ANDROID", 0b110),
		constant("WASM", 0b100),
	];
	let output = generate(&Abi::new(&api, "gated"), "gated", 0, "gated").unwrap();
	let file = |path: &str| &output.files.iter().find(|(p, _)| p == path).expect(path).1;
	let main = file("gated/gated.go");
	assert!(
		main.contains("const BOTH bool = true") && !main.contains("const LINUX"),
		"{main}"
	);
	assert!(!main.contains("WASM"), "{main}");
	let linux = file("gated/ffi_gated0.go");
	assert!(
		linux.contains("//go:build (linux && !android)\n\npackage gated\n"),
		"{linux}"
	);
	assert!(
		linux.contains("const LINUX bool = true") && !linux.contains("ANDROID"),
		"{linux}"
	);
	let android = file("gated/ffi_gated1.go");
	assert!(android.contains("//go:build android\n"), "{android}");
	assert!(
		android.contains("const ANDROID bool = true") && android.contains("const ALSO_ANDROID bool = true"),
		"{android}"
	);
	assert!(!output.files.iter().any(|(p, _)| p == "gated/ffi_gated2.go"));
}

#[test]
fn links_each_target_go_builds_for() {
	let targets = [
		"aarch64-apple-darwin",
		"aarch64-apple-ios",
		"aarch64-linux-android",
		"wasm32-wasip1",
		"x86_64-linux-android",
		"x86_64-pc-windows-gnu",
		"x86_64-pc-windows-msvc",
	];
	let api = crate::ir::Api {
		records: vec![],
		enums: vec![],
		objects: vec![],
		callbacks: vec![],
		functions: vec![],
		constants: vec![],
		crates: vec!["lock".into()],
		targets: targets.map(String::from).to_vec(),
		reached: Vec::new(),
		links: (targets.iter())
			.filter(|t| **t != "wasm32-wasip1")
			.map(|t| (t.to_string(), vec![format!("-l{}", &t[..3])]))
			.chain([("x86_64-linux-android".to_string(), vec!["-ldl".into(), "-llog".into()])])
			.collect(),
		profiles: Default::default(),
		system_allocator: false,
	};
	let (lines, platform) = link(&Abi::new(&api, "lock")).unwrap();
	// iOS also satisfies `darwin`; MSVC's library is none Go links; wasm32 runs no cgo.
	// Android's ends with the glue's log, which rustc does not repeat.
	assert_eq!(
		lines,
		"#cgo darwin,!ios,arm64 LDFLAGS: ${SRCDIR}/liblock_darwin_arm64.a -laar\n\
		#cgo ios,arm64 LDFLAGS: ${SRCDIR}/liblock_ios_arm64.a -laar\n\
		#cgo android,amd64 LDFLAGS: ${SRCDIR}/liblock_android_amd64.a -ldl -llog\n\
		#cgo android,arm64 LDFLAGS: ${SRCDIR}/liblock_android_arm64.a -laar -llog\n\
		#cgo windows,amd64 LDFLAGS: ${SRCDIR}/liblock_windows_amd64.a -lx86\n"
	);
	assert!(
		platform.contains(
			"//go:build !(darwin && !ios && arm64 || ios && arm64 || android && amd64 || android && arm64 || windows && amd64)\n"
		),
		"{platform}"
	);
	let mut stale = api.clone();
	stale.links.clear();
	assert!(
		link(&Abi::new(&stale, "lock"))
			.unwrap_err()
			.contains("aarch64-apple-darwin")
	);
}

#[test]
fn vet_reads_standard_methods_as_its_check_does() {
	// untrusted's `Reader::read_byte`: Go's `byte` is spelled `uint8` here, which vet tells apart.
	assert!(vetted("ReadByte", &[], &["uint8", "error"], false));
	assert!(!vetted("ReadByte", &[], &["byte", "error"], false));
	assert!(!vetted("UnreadByte", &[], &["error"], false));
	// anyhow's `Error::is`, checked only on an `error`.
	assert!(vetted("Is", &[], &["bool", "error"], true));
	assert!(!vetted("Is", &[], &["bool", "error"], false));
	assert!(!vetted("Is", &["error"], &["bool"], true));
	assert!(vetted("Unwrap", &[], &["uint8"], true));
	assert!(!vetted("Unwrap", &[], &["[]error"], true));
	// A `=` type that differs leaves the rest unchecked.
	assert!(!vetted("Seek", &["uint64"], &[], false));
	assert!(vetted("Seek", &["int64"], &[], false));
	assert!(!vetted("Format", &[], &[], false));
	// `WriteTo` of more than one argument implements nothing.
	assert!(!vetted("WriteTo", &["uint8", "uint8"], &[], false));
	assert!(vetted("GobEncode", &["uint8"], &["[]byte", "error"], false));
	assert!(!vetted("Read", &[], &[], false));
}

#[test]
fn distinct_slice_loans() {
	let read = |name: &str, item| {
		let mut f = ir::Function::bare(name);
		f.params.push(ir::Param {
			name: "items".into(),
			ty: Type::Ref(
				ir::Mutability::Not,
				Box::new(Type::List(Collection::Slice, Box::new(item))),
			),
			interned: false,
		});
		f
	};
	let api = ir::Api::of(vec![read("vectors", Type::Vec), read("buffers", Type::Bytes)]);
	let output = generate(&Abi::new(&api, "ns"), "ns", 0, "ns").unwrap();
	let source = &output.files.iter().find(|(p, _)| p == "ns/ns.go").unwrap().1;
	let argument = |name: &str| {
		source
			.split_once(&format!("func {name}(items "))
			.unwrap()
			.1
			.split_once(')')
			.unwrap()
			.0
	};
	assert_ne!(argument("Vectors"), argument("Buffers"));
}
