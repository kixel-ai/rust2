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

/// Each library crate type's file is the one rustc names for the target, followed by Cargo's Windows
/// import and export files.
#[test]
fn libraries_are_named_like_rustc() {
	use crate::package::CrateType::*;
	let rustc = |args: &[&str]| -> Vec<String> {
		let output = std::process::Command::new("rustc")
			.args(args)
			.stdin(std::process::Stdio::null())
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		String::from_utf8(output.stdout)
			.unwrap()
			.lines()
			.map(String::from)
			.collect()
	};
	let targets = [
		("x86_64-unknown-linux-gnu", &[][..]),
		("aarch64-apple-darwin", &[]),
		("x86_64-pc-windows-msvc", &["lib.dll.lib", "lib.dll.exp"]),
		("x86_64-pc-windows-gnu", &["liblib.dll.a"]),
		("wasm32-wasip1", &[]),
	];
	for (triple, auxiliary) in targets {
		let cfg = rustc(&["--print", "cfg", "--target", triple]);
		let platform = Platform {
			triple: triple.into(),
			cfg: cfg.iter().map(|c| c.parse().unwrap()).collect(),
			..platform(&[])
		};
		let wasm = triple.starts_with("wasm");
		assert!(platform.lib_files(Bin).is_empty());
		for crate_type in [Lib, RLib, DyLib, CDyLib, StaticLib, ProcMacro] {
			// rustc drops these for wasm.
			if wasm && matches!(crate_type, DyLib | ProcMacro) {
				continue;
			}
			let names: Vec<String> = (platform.lib_files(crate_type).iter())
				.map(|(prefix, suffix)| format!("{prefix}lib{suffix}"))
				.collect();
			let mut expected = rustc(&[
				"--print",
				"file-names",
				"--crate-type",
				&crate_type.to_string(),
				"--crate-name",
				"lib",
				"--target",
				triple,
				"-",
			]);
			if matches!(crate_type, DyLib | CDyLib | ProcMacro) {
				expected.extend(auxiliary.iter().map(|n| n.to_string()));
			}
			assert_eq!(names, expected, "{triple} {crate_type:?}");
		}
	}
}
