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
