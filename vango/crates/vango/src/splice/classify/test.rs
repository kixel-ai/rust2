fn compare(old: &str, new: &str) -> Result<Option<super::Target>, String> {
	super::compare(old, new, &[], true)
}

/// The edit `after` makes to `before`, as the classifier judges it.
fn judge(before: &str, after: &str) -> Result<(), String> {
	compare(before, after).map(|_| ())
}

fn refused(before: &str, after: &str, because: &str) {
	let error = judge(before, after).expect_err("refused");
	assert!(error.contains(because), "{error:?} does not say {because:?}");
}

#[test]
fn a_body_edit_splices() {
	judge(
		"pub fn greet() -> u32 { 1 }\nfn helper() {}\n",
		"pub fn greet() -> u32 { 2 }\nfn helper() {}\n",
	)
	.unwrap();
}

#[test]
fn unchanged_text_splices() {
	judge("fn a() {}\n", "fn a() {}\n").unwrap();
}

#[test]
fn a_body_edit_may_move_plain_items_below_it() {
	judge(
		"fn a() { let x = 1; }\nstruct S;\nfn b() {}\nimpl S { fn c(&self) {} }\nuse std::fmt;\n",
		"fn a() {\n\tlet x = 1;\n\tlet y = 2;\n}\nstruct S;\nfn b() {}\nimpl S { fn c(&self) {} }\nuse std::fmt;\n",
	)
	.unwrap();
}

#[test]
fn only_macro_bangs_pin_declarations() {
	for item in [
		"fn diverge() -> ! { loop {} }",
		"type Flag = [(); (1 != 2) as usize];",
		"struct S; impl !Send for S {}",
	] {
		judge(&format!("fn a() {{}}\n{item}"), &format!("fn a() {{\n}}\n{item}")).unwrap();
	}
	refused(
		"fn a() {}\ntype Size = [u8; std::line!() as usize];",
		"fn a() {\n}\ntype Size = [u8; std::line!() as usize];",
		"changed the type `Size`",
	);
}

#[test]
fn moving_what_downstream_crates_compile_is_refused() {
	let tail = [
		(
			"pub fn g<T>(t: T) -> T { t }",
			"moved the function `g`, which is generic",
		),
		(
			"#[inline] pub fn i() {}",
			"moved the function `i`, which is `#[inline]`",
		),
		("pub const fn c() {}", "is a `const fn`"),
		("pub async fn a() {}", "is an `async fn`"),
		("#[derive(Clone)] pub struct D;", "moved the struct `D`"),
		("pub trait T { fn d(&self) {} }", "moved the trait `T`"),
		(
			"impl<T> From<T> for Box2 { fn from(_: T) -> Self { Box2 } }",
			"moved the impl of `Box2`",
		),
		("pub static S: u32 = 1;", "moved the static `S`"),
	];
	for (item, because) in tail {
		refused(
			&format!("fn a() {{}}\n{item}\n"),
			&format!("fn a() {{\n}}\n{item}\n"),
			because,
		);
	}
}

#[test]
fn what_downstream_crates_compile_may_stay_put_below_an_edit() {
	judge(
		"fn a() { 1; }\npub fn g<T>(t: T) -> T { t }\n",
		"fn a() { 2; }\npub fn g<T>(t: T) -> T { t }\n",
	)
	.unwrap();
}

#[test]
fn editing_what_downstream_crates_compile_is_refused() {
	refused(
		"pub fn g<T>(t: T) -> T { t }",
		"pub fn g<T>(t: T) -> T { let u = t; u }",
		"edited the function `g`, which is generic",
	);
	refused(
		"#[inline] pub fn i() -> u8 { 1 }",
		"#[inline] pub fn i() -> u8 { 2 }",
		"is `#[inline]`",
	);
	refused(
		"pub async fn a() -> u8 { 1 }",
		"pub async fn a() -> u8 { 2 }",
		"is an `async fn`",
	);
	refused(
		"pub fn r() -> impl Fn() { || {} }",
		"pub fn r() -> impl Fn() { || { 1; } }",
		"`impl Trait`",
	);
	refused(
		"pub fn r(_: impl Fn()) {}",
		"pub fn r(_: impl Fn()) { 1; }",
		"`impl Trait`",
	);
	refused("pub const C: u8 = 1;", "pub const C: u8 = 2;", "edited the const `C`");
	refused(
		"#[tracing::instrument] fn t() { 1; }",
		"#[tracing::instrument] fn t() { 2; }",
		"may rewrite it",
	);
	refused(
		"struct S<T>(T); impl<T> S<T> { fn m(&self) { 1; } }",
		"struct S<T>(T); impl<T> S<T> { fn m(&self) { 2; } }",
		"impl of `S < T >`",
	);
	refused(
		"trait T { fn d(&self) { 1; } }",
		"trait T { fn d(&self) { 2; } }",
		"edited the trait `T`",
	);
}

#[test]
fn inert_attributes_and_lifetimes_keep_a_function_spliceable() {
	judge(
		"#[inline(never)] #[must_use] #[doc = \"x\"] #[unsafe(no_mangle)] pub extern \"C\" fn f<'a>(x: &'a u8) -> u8 { *x }",
		"#[inline(never)] #[must_use] #[doc = \"x\"] #[unsafe(no_mangle)] pub extern \"C\" fn f<'a>(x: &'a u8) -> u8 { *x + 1 }",
	)
	.unwrap();
	judge(
		"#[test] fn t() { assert!(true); }",
		"#[test] fn t() { assert!(false); }",
	)
	.unwrap();
}

#[test]
fn structural_edits_are_refused() {
	refused(
		"pub fn f() {}",
		"pub fn f() {}\npub fn g() {}",
		"added or removed an item",
	);
	refused(
		"pub fn f(x: u8) {}",
		"pub fn f(x: u16) {}",
		"signature or attributes of `f`",
	);
	refused("pub fn f() {}", "fn f() {}", "signature or attributes of `f`");
	refused(
		"pub struct S { a: u8 }",
		"pub struct S { a: u16 }",
		"changed the struct `S`",
	);
	refused(
		"#[test] fn a() {}",
		"#[test] fn a() {}\n#[test] fn b() {}",
		"added or removed an item",
	);
	refused("fn a() {}\nstruct S;", "struct S;\nfn a() {}", "reordered");
	refused(
		"impl S { fn a(&self) {} }",
		"impl S { fn a(&self) {} fn b(&self) {} }",
		"impl of `S`",
	);
	refused("#![allow(dead_code)]\nfn a() {}", "fn a() {}", "inner attributes");
	refused("mod m;", "mod n;", "module `n`");
}

#[test]
fn methods_of_plain_impls_splice() {
	judge(
		"struct S;\nimpl S { pub fn m(&self) -> u8 { 1 } }\nimpl std::fmt::Display for S { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, \"a\") } }\n",
		"struct S;\nimpl S { pub fn m(&self) -> u8 { 2 } }\nimpl std::fmt::Display for S { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, \"b\") } }\n",
	)
	.unwrap();
}

#[test]
fn nested_modules_are_compared_item_by_item() {
	judge(
		"mod m { pub fn f() -> u8 { 1 } }\n#[cfg(test)] mod tests { #[test] fn t() { assert_eq!(super::m::f(), 1); } }\n",
		"mod m { pub fn f() -> u8 { 2 } }\n#[cfg(test)] mod tests { #[test] fn t() { assert_eq!(super::m::f(), 2); } }\n",
	)
	.unwrap();
	refused(
		"mod m { pub fn f() {} }",
		"mod m { pub fn f() {} pub fn g() {} }",
		"added or removed an item",
	);
}

#[test]
fn a_body_may_declare_nothing_visible_outside_it() {
	refused(
		"fn f() {}",
		"fn f() { impl S { fn new() {} } }",
		"declares an `impl` block",
	);
	refused(
		"fn f() {}",
		"fn f() { macro_rules! m { () => {} } }",
		"declares a macro",
	);
	judge(
		"fn f() {}",
		"fn f() { fn inner() {} struct Local; static X: u8 = 1; inner(); }",
	)
	.unwrap();
}

#[test]
fn a_body_may_invoke_only_expression_macros() {
	judge(
		"fn f() {}",
		"fn f() { ::std::println!(\"{}\", ::std::format!(\"{}\", ::std::line!())); ::std::assert_ne!(1, 2); }",
	)
	.unwrap();
	refused("fn f() {}", "fn f() { tracing::info!(1); }", "invokes `info!`");
	refused("fn f() {}", "fn f() { other::make!(); }", "invokes `make!`");
	// A macro nested in another's arguments counts too, but `!=` does not.
	refused(
		"fn f() {}",
		"fn f() { ::std::println!(\"{}\", make!()); }",
		"invokes `make!`",
	);
	judge("fn f() {}", "fn f() { ::std::println!(\"{}\", 1 != 2); }").unwrap();
}

#[test]
fn local_definitions_do_not_prove_which_macro_resolves() {
	let safe = "macro_rules! double { ($e:expr) => { $e * 2 } }\n";
	refused(
		&format!("{safe}fn f() -> u8 {{ 1 }}"),
		&format!("{safe}fn f() -> u8 {{ double!(1) }}"),
		"invokes `double!`",
	);
	let item = "macro_rules! make { () => { impl S {} } }\n";
	refused(
		&format!("{item}fn f() {{}}"),
		&format!("{item}fn f() {{ make!(); }}"),
		"invokes `make!`",
	);
	// A macro that invokes an unknown one is unknown too, and a local one shadows a known name.
	let calls = "macro_rules! wrap { () => { other!() } }\n";
	refused(
		&format!("{calls}fn f() {{}}"),
		&format!("{calls}fn f() {{ wrap!(); }}"),
		"invokes `wrap!`",
	);
	let shadow = "macro_rules! vec { () => { impl S {} } }\n";
	refused(
		&format!("{shadow}fn f() {{}}"),
		&format!("{shadow}fn f() {{ vec!(); }}"),
		"invokes `vec!`",
	);
}

#[test]
fn moving_a_macro_definition_is_fine_but_editing_it_is_not() {
	judge(
		"fn a() { 1; }\nmacro_rules! m { () => { 1 } }\n",
		"fn a() {\n\t1;\n}\nmacro_rules! m { () => { 1 } }\n",
	)
	.unwrap();
	refused(
		"macro_rules! m { () => { 1 } }",
		"macro_rules! m { () => { 2 } }",
		"changed the macro `m`",
	);
}

/// A crate's files, written under a fresh directory.
fn crate_files(files: &[(&str, &str)]) -> tempfile::TempDir {
	let dir = tempfile::tempdir().unwrap();
	for (path, text) in files {
		let path = dir.path().join(path);
		std::fs::create_dir_all(path.parent().unwrap()).unwrap();
		std::fs::write(path, text).unwrap();
	}
	dir
}

#[test]
fn only_files_the_crate_declares_as_modules_compare_as_rust() {
	let files = [
		(
			"lib.rs",
			"mod a;\n#[path = \"other/b_file.rs\"]\nmod b;\nmod c {\n\tmod d;\n}\nmod e;\n#[cfg_attr(unix, path = \"x.rs\")]\nmod f;\ncfg_if::cfg_if! {\n\tif #[cfg(unix)] {\n\t\tmod m;\n\t}\n}\npub const ABI: usize = include_str!(\"data.rs\").len();\n",
		),
		("a.rs", "mod inner;\n"),
		("a/inner.rs", "fn inner() {}\n"),
		// Loaded by `#[path]`, so its modules are beside it, not under `other/b_file/`.
		("other/b_file.rs", "mod g;\n"),
		("other/g.rs", "fn g() {}\n"),
		("other/b_file/g.rs", "fn g() {}\n"),
		("c/d.rs", "fn d() {}\n"),
		("e/mod.rs", "mod r#h;\n"),
		("e/h.rs", "pub const SELF: &str = include_str!(\"h.rs\");\nfn h() {}\n"),
		("f.rs", "fn f() {}\n"),
		("x.rs", "fn f() {}\n"),
		("data.rs", "fn data() -> u32 { 1 }\n"),
		// A module a macro declares is not followed.
		("m.rs", "fn m() {}\n"),
	];
	let dir = crate_files(&files);
	let root = dir.path();
	let sources: Vec<_> = files.iter().map(|(path, _)| root.join(path)).collect();
	let judge = |path: &str| super::module(&root.join("lib.rs"), &root.join(path), &sources);
	for module in [
		"lib.rs",
		"a.rs",
		"a/inner.rs",
		"other/b_file.rs",
		"other/g.rs",
		"c/d.rs",
		"e/mod.rs",
	] {
		assert_eq!(judge(module), Ok(()), "{module}");
	}
	let refusal = |path: &str| judge(path).expect_err(path);
	// Read as data by `include_str!`, which a downstream copy of `ABI` carries.
	assert!(refusal("data.rs").contains("not a module"));
	assert!(refusal("other/b_file/g.rs").contains("not a module"));
	// A module whose file a `cfg_attr` may replace.
	assert!(refusal("f.rs").contains("not a module"));
	assert!(refusal("x.rs").contains("not a module"));
	assert!(refusal("m.rs").contains("not a module"));
	assert!(refusal("e/h.rs").contains("include macro"));
	assert!(refusal("missing.rs").contains("gone"));
}

#[test]
fn a_module_that_does_not_lex_refuses() {
	let dir = crate_files(&[
		("lib.rs", "mod b;\nmod a;\n"),
		("a.rs", "fn a() {\n"),
		("b.rs", "fn b() {}\n"),
		("c.rs", ""),
	]);
	let error = super::module(&dir.path().join("lib.rs"), &dir.path().join("c.rs"), &[]).expect_err("refused");
	assert!(error.contains("does not lex"), "{error}");
}

#[test]
fn only_one_body_with_all_other_locations_preserved_can_be_cut() {
	let old = "fn a() { 1; } fn b() { panic!() }";
	let target = compare(old, &old.replace("1;", "2;")).unwrap().unwrap();
	assert_eq!((target.name.as_str(), target.line, target.column), ("a", 1, 3));
	assert!(target.shared);
	for edit in ["10;", "1;\n", "2;\n", "2; "] {
		assert!(compare(old, &old.replace("1;", edit)).unwrap().is_none());
	}
	let old = "impl T for S { fn f(&self) { 1; } }";
	assert!(compare(old, &old.replace("1;", "2;")).unwrap().is_none());
	let old = "mod inner { impl S { fn f(&self) { 1; } } }";
	assert_eq!(compare(old, &old.replace("1;", "2;")).unwrap().unwrap().name, "f");
}

#[test]
fn a_changed_body_may_change_the_test_build() {
	for body in [
		"::std::cfg!(test);",
		"#[cfg(test)] return;",
		"#[cfg_attr(test, allow(unused))] let x = 1;",
		"#[test] fn added() {}",
	] {
		let target = compare("fn f() {}", &format!("fn f() {{ {body} }}")).unwrap();
		assert!(target.is_none_or(|target| !target.shared), "{body}");
	}
}

#[test]
fn changing_uses_needs_whole_crate_lints() {
	for body in ["max(helper(), 1)", "other()", "obj.0", r#"::std::format!("{helper}")"#] {
		let old = format!("fn f() {{ {body}; }}");
		assert!(compare(&old, "fn f() { 1; }").unwrap().is_none());
		assert!(compare("fn f() { 1; }", &old).unwrap().is_none());
	}
}

#[test]
fn call_resolution_needs_whole_crate_lints() {
	for (before, after) in [
		("max(helper(), 3)", "10u32.max(helper())"),
		("1u32.is_positive()", "1i32.is_positive()"),
		("Item::<1>.code()", "Item::<2>.code()"),
		("Item::<{1 + 1}>.code()", "Item::<{2 + 1}>.code()"),
		("[0; 1].code()", "[0; 2].code()"),
		("b\"a\".code()", "b\"ab\".code()"),
		("x.0", "x.1"),
		(r#"::std::println!("plain")"#, r#"::std::println!("{helper}")"#),
	] {
		let wrap = |body| format!("fn f() {{ {body}; }}");
		assert!(compare(&wrap(before), &wrap(after)).unwrap().is_none(), "{after}");
	}
}

#[test]
fn opaque_expansions_cannot_hide_items() {
	for body in [
		"custom::json!()",
		"std::vec![1]",
		"::std::vec![{ struct Hidden; 1 }]",
		"::std::format!(\"{}\", other::info!())",
		"#[cfg_attr(unix, generate)] struct Inner;",
		"use other::info; info!()",
		"use x::vec; vec![]",
		"#[generate] fn inner() {}",
		"::std::vec![{ impl S { const X:u8 = 1; } S::X }]",
	] {
		assert!(compare("fn f() {}", &format!("fn f() {{ {body} }}")).is_err(), "{body}");
	}
}

#[test]
fn computed_includes_need_no_literal_basename() {
	let dir = tempfile::tempdir().unwrap();
	let source = dir.path().join("lib.rs");
	for arg in [r#"concat!("a", ".rs")"#, r#"env!("MODULE")"#] {
		std::fs::write(&source, format!("const DATA:&str=include_str!({arg});")).unwrap();
		assert!(super::unembedded(&dir.path().join("a.rs"), std::slice::from_ref(&source)).is_err());
	}
}

#[test]
fn prelude_requires_unshadowed_sources() {
	let old = "fn f() {}";
	let new = "fn f() { println!(\"{}\", vec![1; 10].len()); }";
	judge(old, new).unwrap();
	let dir = tempfile::tempdir().unwrap();
	let parent = dir.path().join("lib.rs");
	for source in [
		"use custom::say as println;",
		"#![no_implicit_prelude] use custom::*;",
		"#![no_std] use custom::*;",
		"#[cfg_attr(unix, macro_use)] extern crate custom;",
		"macro_rules! println {() => {} }",
		"#[macro_use] extern crate custom;",
	] {
		std::fs::write(&parent, source).unwrap();
		assert!(
			super::compare(old, new, std::slice::from_ref(&parent), true).is_err(),
			"{source}"
		);
	}
	for source in [
		"#[derive(Debug)] struct S;",
		"mod tests { use super::*; }",
		"thread_local! { static X: u32 = 0; }",
		"macro_rules! other { () => {} }",
	] {
		std::fs::write(&parent, source).unwrap();
		super::compare(old, new, std::slice::from_ref(&parent), true).unwrap();
	}
	assert!(super::compare(old, new, &[], false).is_err());
	assert!(super::compare(old, "fn f(){1;}", &[], false).is_ok());
}
