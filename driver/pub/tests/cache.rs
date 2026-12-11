//! A compiler cache in `RUSTC_WRAPPER`, as mbx's Cargo shim keeps it when it defers to the
//! audit's wrapper, compiles every crate the audit does not collect, with the driver as its
//! compiler, while the driver collects each local crate itself. The driver neither hands a
//! compile to itself nor to a cache that runs it as a wrapper again.

#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[test]
fn cache_compiles_what_the_audit_does_not_collect() {
	let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("cache-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&dir);
	for package in ["local", "registry"] {
		std::fs::create_dir_all(dir.join(package).join("src")).unwrap();
		std::fs::write(dir.join(package).join("src/lib.rs"), "pub fn f() -> u32 {\n\t1\n}\n").unwrap();
	}
	std::fs::create_dir_all(dir.join("facts")).unwrap();
	let local = std::fs::canonicalize(dir.join("local")).unwrap();
	std::fs::write(dir.join("local.json"), serde_json::to_vec(&[&local]).unwrap()).unwrap();
	let log = dir.join("cache.log");
	// Records each compile it gets, then runs it as mbx does, or, with `REENTER`, runs its
	// compiler as that compiler's own wrapper, as a cache would that defers to it again.
	let cache = dir.join("cache.sh");
	std::fs::write(
		&cache,
		"#!/bin/sh\nprintf '%s %s\\n' \"$CARGO_MANIFEST_DIR\" \"$1\" >> \"$LOG\"\n\
		[ -n \"$REENTER\" ] && exec \"$1\" \"$@\"\nexec \"$@\"\n",
	)
	.unwrap();
	std::fs::set_permissions(&cache, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
	let driver = env!("CARGO_BIN_EXE_rust2-pub");

	let compile = |package: &str, wrapper: &Path, reenter: bool| -> Output {
		let mut cmd = Command::new(driver);
		cmd.args(["rustc", "--edition", "2024", "--crate-type", "lib", "--emit=metadata"])
			.args(["--crate-name", package, "src/lib.rs", "-o"])
			.arg(dir.join(format!("{package}.rmeta")))
			.current_dir(dir.join(package))
			.env("CARGO_MANIFEST_DIR", dir.join(package))
			.env("RUST2_PUB_FACTS", dir.join("facts"))
			.env("RUST2_PUB_LOCAL", dir.join("local.json"))
			.env("RUSTC_WRAPPER", wrapper)
			.env("LOG", &log)
			.env_remove("RUST2_DRIVER_RUSTC")
			.env_remove("RUST2_DRIVER_FORWARDED")
			.env_remove("CARGO_CFG_TARGET_ARCH");
		if reenter {
			cmd.env("REENTER", "1");
		} else {
			cmd.env_remove("REENTER");
		}
		cmd.output().unwrap()
	};
	let succeeded = |output: Output| assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	let logged = || std::fs::read_to_string(&log).unwrap_or_default();
	let facts = || std::fs::read_dir(dir.join("facts")).unwrap().count();

	succeeded(compile("registry", &cache, false));
	let line = logged();
	let (package, compiler) = line.trim_end().split_once(' ').unwrap();
	assert_eq!(Path::new(package), dir.join("registry"));
	assert_eq!(
		std::fs::canonicalize(compiler).unwrap(),
		std::fs::canonicalize(driver).unwrap(),
		"the cache's compiler"
	);
	assert_eq!(facts(), 0);
	assert!(dir.join("registry.rmeta").is_file());

	succeeded(compile("local", &cache, false));
	assert_eq!(logged().lines().count(), 1, "the cache compiled a local crate");
	assert_eq!(facts(), 1, "the local crate's facts");

	// The audit's own wrapper, when no cache took its place.
	std::fs::remove_file(dir.join("registry.rmeta")).unwrap();
	succeeded(compile("registry", Path::new(driver), false));
	assert!(dir.join("registry.rmeta").is_file());

	let reentered = compile("registry", &cache, true);
	let stderr = String::from_utf8_lossy(&reentered.stderr);
	assert!(
		!reentered.status.success() && stderr.contains("ran this driver as its wrapper"),
		"{stderr}"
	);
	assert_eq!(logged().lines().count(), 2, "the driver handed the compile over again");
	std::fs::remove_dir_all(&dir).unwrap();
}
