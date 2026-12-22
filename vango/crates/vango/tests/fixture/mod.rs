//! A small path-only workspace exercising features, build scripts, `links` metadata, proc macros,
//! profiles, every target kind, member globs, `default-members`, `[workspace.package]` and
//! `[workspace.dependencies]` inheritance, auto-discovered targets, and a path dependency on a
//! package of another workspace, written to a fresh directory.

use std::{
	fs,
	path::{Path, PathBuf},
	process::Command,
};

const FILES: &[(&str, &str)] = &[
	(
		"Cargo.toml",
		r#"[workspace]
members = ["app", "macros", "dep", "sys", "codegen", "helper", "optional", "tools/*"]
default-members = ["app", "tools/*"]
exclude = ["outer"]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"

[workspace.dependencies]
helper = { path = "helper", default-features = false }

[workspace.lints.rust]
unsafe_code = "forbid"

[profile.dev.package.dep]
opt-level = 1

[profile.dev.build-override]
opt-level = 1

[profile.release]
codegen-units = 4
lto = "thin"

[profile.fast]
inherits = "dev"
opt-level = 1
debug = false

[profile.shipped]
inherits = "release"
opt-level = "s"
"#,
	),
	(
		"app/Cargo.toml",
		r#"[package]
name = "app"
version = "0.1.0"
edition = "2024"
build = "build.rs"

[[test]]
name = "custom"
harness = false

[features]
default = ["fast"]
fast = ["dep/speed"]
extra = ["dep/extra", "dep:renamed"]
weak = ["renamed?/extra"]

[dependencies]
dep = { path = "../dep", optional = false }
macros = { path = "../macros" }
renamed = { package = "optional-pkg", path = "../optional", optional = true }
sys = { path = "../sys" }
outer-lib = { path = "../outer/lib" }

[target.'cfg(windows)'.dependencies]
helper = { path = "../helper", features = ["windows-only"] }

[build-dependencies]
codegen = { path = "../codegen" }

[dev-dependencies]
helper = { path = "../helper", features = ["testing"] }

[lints]
workspace = true
"#,
	),
	(
		"app/build.rs",
		r#"fn main() {
	println!("cargo::rerun-if-changed=build.rs");
	println!("cargo::rerun-if-env-changed=APP_GREETING");
	println!("cargo::rustc-check-cfg=cfg(app_generated)");
	println!("cargo::rustc-cfg=app_generated");
	let greeting = std::env::var("APP_GREETING").unwrap_or_else(|_| "hello".into());
	println!("cargo::rustc-env=APP_GREETING={greeting}");
	let sys = std::env::var("DEP_FIXTURESYS_VALUE").expect("sys passes metadata through links");
	let out = std::env::var("OUT_DIR").unwrap();
	std::fs::write(format!("{out}/generated.rs"), codegen::source(&sys)).unwrap();
}
"#,
	),
	(
		"app/src/lib.rs",
		r#"//! The fixture's library.

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

/// The line the binary prints.
pub fn line() -> String {
	let cfg = cfg!(app_generated);
	format!(
		"{} {} {} {} cfg={cfg} speed={}",
		env!("APP_GREETING"),
		GENERATED,
		macros::answer!(),
		sys::VALUE,
		dep::speed()
	)
}

/// Doubles a number.
///
/// ```
/// assert_eq!(app::double(2), 4);
/// ```
pub fn double(value: u32) -> u32 {
	value * 2
}

#[cfg(test)]
mod test {
	#[test]
	fn doubles() {
		assert_eq!(super::double(3), 6);
		assert!(helper::testing());
	}
}
"#,
	),
	(
		"app/src/main.rs",
		r#"fn main() {
	println!("{}", app::line());
}
"#,
	),
	(
		"app/tests/run.rs",
		r#"#[test]
fn binary_prints_the_line() {
	let output = std::process::Command::new(env!("CARGO_BIN_EXE_app")).output().unwrap();
	assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), app::line());
	assert_eq!(std::env::var("CARGO_BIN_EXE_app").unwrap(), env!("CARGO_BIN_EXE_app"));
	// Cargo sets the scratch directory only while compiling the test.
	assert!(!env!("CARGO_TARGET_TMPDIR").is_empty());
	assert!(std::env::var_os("CARGO_TARGET_TMPDIR").is_none());
}
"#,
	),
	(
		"app/tests/custom.rs",
		r#"#[cfg(test)]
fn main() {
	assert_eq!(app::double(3), 6);
	println!("custom harness ran");
}
"#,
	),
	(
		"macros/tests/expand.rs",
		"#[test] fn expands() { assert_eq!(macros::answer!(), 42); let _ = helper::testing(); }",
	),
	(
		"macros/Cargo.toml",
		r#"[package]
name = "macros"
version = "0.1.0"
edition = "2024"

[lib]
proc-macro = true

[dev-dependencies]
helper = { path = "../helper" }
"#,
	),
	(
		"macros/src/lib.rs",
		r#"//! A proc macro.

use proc_macro::TokenStream;

/// Expands to `42`.
#[proc_macro]
pub fn answer(_: TokenStream) -> TokenStream {
	"42".parse().unwrap()
}
"#,
	),
	(
		"dep/Cargo.toml",
		r#"[package]
name = "dep"
version = "0.1.0"
edition = "2024"

[features]
speed = []
extra = ["helper/extra"]

[dependencies]
helper = { workspace = true, optional = true }

# Only a test of `dep` itself may unify these features.
[dev-dependencies]
helper = { workspace = true, features = ["windows-only"] }
"#,
	),
	(
		"dep/src/lib.rs",
		r#"//! Features under test.

/// Whether `speed` is on.
pub fn speed() -> bool {
	cfg!(feature = "speed")
}
"#,
	),
	(
		"sys/Cargo.toml",
		r#"[package]
name = "sys"
version = "0.1.0"
edition = "2024"
links = "fixturesys"
"#,
	),
	(
		"sys/build.rs",
		r#"fn main() {
	println!("cargo::rerun-if-changed=build.rs");
	println!("cargo::metadata=value=7");
	let out = std::env::var("OUT_DIR").unwrap();
	std::fs::create_dir_all(format!("{out}/nested/empty")).unwrap();
	std::fs::write(format!("{out}/nested/value.txt"), "7").unwrap();
}
"#,
	),
	(
		"sys/src/lib.rs",
		r#"//! A `links` package.

/// Read from the build script's output.
pub const VALUE: &str = include_str!(concat!(env!("OUT_DIR"), "/nested/value.txt"));
"#,
	),
	(
		"codegen/Cargo.toml",
		r#"[package]
name = "codegen"
version = "0.1.0"
edition = "2024"
"#,
	),
	(
		"codegen/src/lib.rs",
		r#"//! A build dependency.

/// Rust source defining `GENERATED`.
pub fn source(value: &str) -> String {
	format!("/// Generated.\npub const GENERATED: &str = \"gen{value}\";\n")
}
"#,
	),
	(
		"optional/Cargo.toml",
		r#"[package]
name = "optional-pkg"
version = "0.1.0"
edition = "2024"

[lib]
name = "optional_lib"

[features]
extra = []
"#,
	),
	(
		"optional/src/lib.rs",
		"//! A renamed optional dependency whose lib is named apart from its package.\n",
	),
	(
		"helper/Cargo.toml",
		r#"[package]
name = "helper"
version.workspace = true
edition.workspace = true

[features]
testing = []
extra = []
windows-only = []
"#,
	),
	(
		"helper/src/lib.rs",
		r#"//! A dependency whose features vary by dependent.

/// Whether `testing` is on.
pub fn testing() -> bool {
	cfg!(feature = "testing")
}
"#,
	),
	(
		"tools/gen/Cargo.toml",
		r#"[package]
name = "tools-gen"
version.workspace = true
edition.workspace = true

[[bin]]
name = "explicit"
path = "src/explicit.rs"
"#,
	),
	("tools/gen/src/lib.rs", "//! Auto-discovered library.\n"),
	("tools/gen/src/main.rs", "fn main() {}\n"),
	("tools/gen/src/explicit.rs", "fn main() {}\n"),
	("tools/gen/src/bin/file.rs", "fn main() {}\n"),
	("tools/gen/src/bin/dir/main.rs", "fn main() {}\n"),
	("tools/gen/examples/demo.rs", "fn main() {}\n"),
	("tools/gen/examples/nested/main.rs", "fn main() {}\n"),
	("tools/gen/tests/check.rs", "#[test] fn passes() {}\n"),
	("tools/gen/benches/speed.rs", "fn main() {}\n"),
	(
		"outer/Cargo.toml",
		r#"[workspace]
members = ["lib"]
resolver = "3"

[workspace.package]
version = "0.2.0"
edition = "2021"
"#,
	),
	(
		"outer/lib/Cargo.toml",
		r#"[package]
name = "outer-lib"
version.workspace = true
edition.workspace = true
"#,
	),
	(
		"outer/lib/src/lib.rs",
		"//! A path dependency inheriting from a workspace of its own.\n",
	),
];

/// Write the workspace into `dir` and lock it.
pub fn write(dir: &Path) -> PathBuf {
	write_with(dir, |_| {})
}

/// Customize the workspace before Cargo resolves its members.
pub fn write_with(dir: &Path, prepare: impl FnOnce(&Path)) -> PathBuf {
	for (path, contents) in FILES {
		let path = dir.join(path);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, contents).unwrap();
	}
	prepare(dir);
	run(cargo().args(["generate-lockfile", "--offline"]).current_dir(dir));
	dir.to_owned()
}

/// Run `command` to success, capturing its output: a child that shares the test binary's stderr
/// interleaves with libtest's `test <name> ... ok` lines, which hides tests from log parsers.
pub fn run(command: &mut Command) {
	let output = command.output().unwrap();
	assert!(
		output.status.success(),
		"{command:?} failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
}

/// The `cargo` that runs the tests, without wrappers or warning policy from the caller's environment.
pub fn cargo() -> Command {
	let mut command = Command::new(std::env::var_os("CARGO").unwrap_or("cargo".into()));
	scrub(&mut command);
	command
}

/// The triple `rustc` builds for by default.
pub fn host() -> String {
	let output = Command::new("rustc").arg("-vV").output().unwrap();
	assert!(output.status.success());
	String::from_utf8(output.stdout)
		.unwrap()
		.lines()
		.find_map(|line| line.strip_prefix("host: "))
		.unwrap()
		.to_owned()
}

/// Clear variables that would change how either tool builds the fixture.
pub fn scrub(command: &mut Command) {
	// Even offline path-only commands take Cargo's exclusive package-cache lock.
	// Resolve it under the child's temporary workspace so unrelated builds can't stall it.
	command.env("CARGO_HOME", "target/cargo-home");
	for name in [
		"CI",
		"TF_BUILD",
		"CARGO_INCREMENTAL",
		"CARGO_BUILD_INCREMENTAL",
		"VANGO_SUMMARY_DIR",
		"RUSTC_WRAPPER",
		"RUSTC_WORKSPACE_WRAPPER",
		"CARGO_BUILD_WARNINGS",
		"CARGO_TARGET_DIR",
		"CARGO_BUILD_TARGET",
		"CARGO_BUILD_TARGET_DIR",
		"RUSTFLAGS",
		"CARGO_ENCODED_RUSTFLAGS",
		"CARGO_MAKEFLAGS",
		"MAKEFLAGS",
		"MFLAGS",
	] {
		command.env_remove(name);
	}
	for (name, _) in std::env::vars() {
		if name.starts_with("CARGO_PROFILE_")
			|| name.starts_with("CARGO_PKG_")
			|| name.starts_with("CARGO_UNSTABLE_")
			|| name == "CARGO_MANIFEST_DIR"
		{
			command.env_remove(name);
		}
	}
}
