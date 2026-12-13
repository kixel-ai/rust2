use super::*;

fn imports(source: &str) -> Vec<String> {
	let tokens = lex(source).unwrap();
	let mut out = BTreeSet::new();
	names(&tokens, &mut out);
	out.into_iter().collect()
}

#[test]
fn only_a_path_s_first_segment_names_a_crate() {
	assert_eq!(imports("fn f() { a::b::c(); }"), ["a"]);
	assert_eq!(imports("use ::a::b; pub use ::c::d;"), ["a", "c"]);
	assert_eq!(
		imports("fn f() -> <T as a::Tr>::Out { Vec::<b::X>::new() }"),
		["Vec", "a", "b"]
	);
	assert_eq!(imports("type T = x::<y::Z>::W;"), ["x", "y"]);
	// `->` and `=>` end in `>` but close no generics.
	assert_eq!(imports("fn f() -> ::a::R { match x { _ => ::b::g() } }"), ["a", "b"]);
	assert_eq!(
		imports("use a; use b as c; use {d, e::f}; use ::g;"),
		["a", "b", "d", "e", "g"]
	);
	assert_eq!(imports("extern crate a; #[macro_use] extern crate b as c;"), ["a", "b"]);
	assert_eq!(imports("m! { inside::macro_args }"), ["inside"]);
	assert_eq!(
		imports(r#"#[serde(with = "humantime_serde", deserialize_with = "::a::b::c", rename = "x::y")] struct S;"#),
		["a", "humantime_serde"]
	);
}

#[test]
fn string_literals_read_as_rust_spells_them() {
	assert_eq!(
		string(r#""a\"b\\c\n\x41\u{1F600}""#).as_deref(),
		Some("a\"b\\c\nA\u{1F600}")
	);
	assert_eq!(string(r##"r#"raw "quoted""#"##).as_deref(), Some("raw \"quoted\""));
	assert_eq!(string("\"one \\\n    two\"").as_deref(), Some("one two"));
	assert_eq!(string("b\"bytes\""), None);
	assert_eq!(string("42"), None);
}

#[test]
fn rust_doc_tests_count_and_other_code_blocks_do_not() {
	let docs = " Text.\n ```\n # use hidden::A;\n let x = shown::f();\n ```\n ```text\n not::code\n ```\n\
	            ~~~no_run,edition2021\n tilde::g();\n ~~~\n ```toml\n a = 1\n ```\n";
	assert_eq!(
		doctests(docs),
		["use hidden::A;\n let x = shown::f();\n", " tilde::g();\n"]
	);
}

#[test]
fn modules_resolve_as_rustc_loads_them() {
	let dir = tempfile::tempdir().unwrap();
	let files = [
		(
			"lib.rs",
			"mod flat;\nmod nested;\nmod inline { mod deep; #[path = \"elsewhere.rs\"] mod moved; }\ninclude!(\"included.rs\");\n\
			 #[cfg_attr(windows, path = \"windows.rs\")]\nmod platform;\n",
		),
		// Each configuration's file: the `cfg_attr` path, and the default the others load.
		("windows.rs", "use windows_dep::A;\n"),
		("platform.rs", "use platform_dep::A;\n"),
		("flat.rs", "mod child;\nuse flat_dep::A;\n"),
		("flat/child.rs", "use child_dep::A;\n"),
		("nested/mod.rs", "mod sibling;\n"),
		("nested/sibling.rs", "use sibling_dep::A;\n"),
		("inline/deep.rs", "use deep_dep::A;\n"),
		("inline/elsewhere.rs", "mod beside;\n"),
		// A `#[path]` file's own modules resolve beside it, as `mod.rs`'s do.
		("inline/beside.rs", "use beside_dep::A;\n"),
		("included.rs", "use included_dep::A;\n"),
		("unreached.rs", "use unreached_dep::A;\n"),
	];
	for (path, text) in files {
		let path = dir.path().join(path);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, text).unwrap();
	}
	let found = Scanner::default().imports(&dir.path().join("lib.rs")).unwrap();
	assert_eq!(
		found.into_iter().collect::<Vec<_>>(),
		[
			"beside_dep",
			"child_dep",
			"deep_dep",
			"flat_dep",
			"included_dep",
			"platform_dep",
			"sibling_dep",
			"windows_dep"
		]
	);
}
