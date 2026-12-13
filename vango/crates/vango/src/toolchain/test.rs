use super::Platform;

fn platform(cfg: &[&str]) -> Platform {
	Platform {
		triple: String::new(),
		cfg: cfg.iter().map(|c| c.parse().unwrap()).collect(),
		rustflags: Vec::new(),
		linker: None,
		resolved: Default::default(),
	}
}

/// Executable names follow Cargo's `TargetInfo::file_types` per platform.
#[test]
fn executables_are_named_per_platform() {
	let cases = [
		(&["target_os=\"linux\"", "target_arch=\"x86_64\""][..], "app"),
		(&["target_os=\"windows\"", "target_arch=\"x86_64\""], "app.exe"),
		(&["target_os=\"uefi\"", "target_arch=\"x86_64\""], "app.efi"),
		(&["target_os=\"emscripten\"", "target_arch=\"wasm32\""], "app.js"),
		(&["target_os=\"wasi\"", "target_arch=\"wasm32\""], "app.wasm"),
		(&["target_arch=\"wasm32\""], "app.wasm"),
	];
	for (cfg, name) in cases {
		let platform = platform(cfg);
		assert_eq!(platform.exe("app"), name, "{cfg:?}");
		let files = ["deps/app.d".into(), format!("deps/{name}").into()];
		assert_eq!(platform.find_exe(&files), Some(&files[1]), "{cfg:?}");
	}
}

/// Library file names follow Cargo's `TargetInfo::file_types` per platform.
#[test]
fn libraries_are_named_per_platform() {
	use crate::package::CrateType::{self, *};
	let name = |cfg: &[&str], crate_type: CrateType| -> Vec<String> {
		platform(cfg)
			.lib_files(crate_type)
			.iter()
			.map(|(prefix, suffix)| format!("{prefix}lib{suffix}"))
			.collect()
	};
	let linux = ["target_os=\"linux\"", "target_arch=\"x86_64\""];
	let macos = [
		"target_os=\"macos\"",
		"target_vendor=\"apple\"",
		"target_arch=\"aarch64\"",
	];
	let msvc = ["target_os=\"windows\"", "target_env=\"msvc\"", "target_arch=\"x86_64\""];
	let gnu = ["target_os=\"windows\"", "target_env=\"gnu\"", "target_arch=\"x86_64\""];
	let wasi = ["target_os=\"wasi\"", "target_arch=\"wasm32\""];
	let cases: [(&[&str], CrateType, &[&str]); 13] = [
		(&linux, Bin, &[]),
		(&linux, Lib, &["liblib.rlib"]),
		(&linux, CDyLib, &["liblib.so"]),
		(&linux, StaticLib, &["liblib.a"]),
		(&macos, DyLib, &["liblib.dylib"]),
		(&macos, StaticLib, &["liblib.a"]),
		(&msvc, CDyLib, &["lib.dll", "lib.dll.lib"]),
		(&msvc, StaticLib, &["lib.lib"]),
		(&msvc, ProcMacro, &["lib.dll"]),
		(&gnu, DyLib, &["lib.dll", "liblib.dll.a"]),
		(&gnu, StaticLib, &["liblib.a"]),
		(&wasi, CDyLib, &["lib.wasm"]),
		(&wasi, RLib, &["liblib.rlib"]),
	];
	for (cfg, crate_type, names) in cases {
		assert_eq!(name(cfg, crate_type), names, "{cfg:?} {crate_type:?}");
	}
}
