//! Exercise the replacement compiler directly, including requests that the Vango classifier
//! would already have rejected. The emitted symbol must be the one the original crate defines.

use std::{
	fs,
	path::Path,
	process::{Command, Output},
};

const BASE: &str = r#"mod secret {
	pub struct Key(u32);
	pub fn make() -> Key { Key(2) }
	fn private() -> u32 { 3 }
}
macro_rules! inc { ($e:expr) => { $e + 1 }; }
pub mod nested {
	use super::secret;
	struct Value<T>(T);
	impl Value<u32> {
		fn get(&self, n: u32) -> u32 { if n == 0 { self.0 } else { inc!(self.get(n - 1)) } }
		fn width() -> usize { 4 }
	}
	impl Value<u64> {
		fn width() -> usize { 8 }
	}
	pub fn recurse(n: u32) -> u32 { if n == 0 { 0 } else { recurse(n - 1) + 1 } }
	pub fn run() -> u32 { Value(1u32).get(3) + recurse(2) }
	#[cfg(test)] impl Value<u32> { fn extra() {} }
}
"#;

fn compile(dir: &Path, source: &str, mode: &[&str]) -> Output {
	fs::write(dir.join("lib.rs"), source).unwrap();
	Command::new(env!("CARGO_BIN_EXE_vango-driver"))
		.current_dir(dir)
		.args(mode)
		.args([
			"--crate-name=sample",
			"--edition=2024",
			"--crate-type=lib",
			"-Ccodegen-units=1",
			"lib.rs",
		])
		.output()
		.unwrap()
}

fn success(output: Output) {
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

fn replacement(dir: &Path, source: &str, name: &str) -> Output {
	let at = source.find(&format!("fn {name}(")).unwrap() + 3;
	let before = &source[..at];
	let line = before.lines().count();
	let column = before.lines().last().unwrap().len();
	compile(
		dir,
		source,
		&[
			"splice",
			"lib.rs",
			&line.to_string(),
			&column.to_string(),
			"-Cmetadata=edit",
			"--extern=__vango_lib=libsample.rlib",
			"--emit=llvm-ir=edit.ll,obj=edit.o",
		],
	)
}

#[test]
fn replace_only_an_existing_instance_and_enforce_its_privacy() {
	let nonce = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.unwrap()
		.as_nanos();
	let dir = std::env::temp_dir().join(format!("vango-splice-{}-{nonce}", std::process::id()));
	fs::create_dir(&dir).unwrap();
	success(compile(&dir, BASE, &["lib", "-Cmetadata=base", "--emit=llvm-ir,link"]));
	let baseline = fs::read_to_string(dir.join("sample.ll")).unwrap();
	for (name, before, after) in [
		("get", "self.0", "Self(self.0 + 4).0"),
		("recurse", "else { recurse", "else { 1 + recurse"),
		("width", "{ 4 }", "{ 40 }"),
	] {
		let source = BASE.replace(before, after);
		success(replacement(&dir, &source, name));
		let ir = fs::read_to_string(dir.join("edit.ll")).unwrap();
		let symbols: Vec<_> = ir
			.lines()
			.filter(|line| line.starts_with("define "))
			.filter_map(|line| line.split_once('@')?.1.split_once('(').map(|(sym, _)| sym))
			.filter(|sym| sym.contains(name))
			.collect();
		assert_eq!(symbols.len(), 1, "{ir}");
		assert!(baseline.contains(symbols[0]), "{}", symbols[0]);
		assert!(fs::metadata(dir.join("edit.o")).unwrap().len() > 0);
	}
	for (name, source) in [
		("other", BASE.replace("fn width", "fn other")),
		("width", BASE.replacen("impl Value<u32>", "impl Value<u16>", 1)),
		("width", BASE.replacen("-> usize", "-> u64", 1)),
		("extra", BASE.to_owned()),
	] {
		let output = replacement(&dir, &source, name);
		assert_eq!(
			output.status.code(),
			Some(3),
			"{}",
			String::from_utf8_lossy(&output.stderr)
		);
	}
	for (access, code) in [
		("secret::private()", "E0603"),
		("secret::make().0", "E0616"),
		("secret::Key(1).0", "E0603"),
	] {
		let source = BASE.replace("self.0", access);
		for output in [
			compile(&dir, &source, &["--emit=metadata"]),
			replacement(&dir, &source, "get"),
		] {
			let stderr = String::from_utf8_lossy(&output.stderr);
			assert!(!output.status.success() && stderr.contains(code), "{stderr}");
		}
	}
	let lone = "pub fn lone() -> u32 { 1 }";
	success(compile(&dir, lone, &["lib", "-Cmetadata=lone"]));
	success(replacement(&dir, &lone.replace('1', "2"), "lone"));
	fs::remove_dir_all(dir).unwrap();
}
