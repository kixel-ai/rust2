use super::*;

#[test]
fn rustc_dep_info() {
	let text = "/t/deps/m-abc.d: src/main.rs src/a\\ b.rs /o/out/gen.rs\n\n/t/deps/m-abc: src/main.rs src/a\\ b.rs /o/out/gen.rs\n\nsrc/main.rs:\nsrc/a\\ b.rs:\n/o/out/gen.rs:\n\n# env-dep:HOME=/home/u\n# env-dep:OPTIONAL\n# env-dep:HOME=/home/u\n";
	assert_eq!(
		Depfile::parse(text, Escaping::Rustc).unwrap(),
		Depfile {
			inputs: vec!["src/main.rs".into(), "src/a b.rs".into(), "/o/out/gen.rs".into()],
			env: vec!["HOME".into(), "OPTIONAL".into()],
		}
	);
}

/// rustc escapes only spaces, so every other backslash, `#`, `$$`, and tab is part of the path.
#[test]
fn rustc_keeps_windows_paths() {
	let text = "C:\\t\\m.d: \\\\?\\C:\\src\\lib.rs C:\\my\\ dir\\a.rs C:\\x\\#y$$z.rs C:\\tab\there.rs\n";
	assert_eq!(
		Depfile::parse(text, Escaping::Rustc).unwrap().inputs,
		[
			"\\\\?\\C:\\src\\lib.rs",
			"C:\\my dir\\a.rs",
			"C:\\x\\#y$$z.rs",
			"C:\\tab\there.rs"
		]
	);
}

/// A tracked directory ending in a separator lists as its own rule, `C:\data\:`, since rustc never
/// escapes a colon.
#[test]
fn rustc_directory_rule() {
	let text = "C:\\t\\m.d: C:\\data\\\n\nC:\\data\\:\n";
	assert_eq!(Depfile::parse(text, Escaping::Rustc).unwrap().inputs, ["C:\\data\\"]);
}

#[test]
fn lld_dependency_file() {
	let text = "out/m: \\\n  /lib/crt1.o \\\n  C:\\lib\\x$$y.a \\\n  /a\\#b.o\n\n/lib/crt1.o:\n";
	assert_eq!(
		Depfile::parse(text, Escaping::Make).unwrap().inputs,
		["/lib/crt1.o", "C:\\lib\\x$y.a", "/a#b.o"]
	);
}

#[test]
fn malformed_line_fails() {
	for escaping in [Escaping::Rustc, Escaping::Make] {
		assert!(matches!(
			Depfile::parse("out: a.rs\nnot a rule\n", escaping),
			Err(DepfileError::Malformed(line)) if line == "not a rule"
		));
	}
}

#[test]
fn ld64_dependency_info() {
	let bytes = b"\x00ld64-951\x00\x10/usr/lib/libSystem.tbd\x00\x11/missing.a\x00\x10/o/a.o\x00\x40/out/bin\x00";
	assert_eq!(
		Depfile::ld64(bytes).unwrap().inputs,
		["/usr/lib/libSystem.tbd", "/o/a.o"]
	);
	assert!(matches!(
		Depfile::ld64(b"\x10/unterminated"),
		Err(DepfileError::Unterminated)
	));
}
