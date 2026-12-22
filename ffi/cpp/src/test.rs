use super::{Header, named, parameter};
use crate::ir::Traits;
use rust2_c::abi::cpp_escape as escape;

#[test]
fn a_trailing_backslash_ends_no_line_comment() {
	assert_eq!(super::docs("a\nb", "\t"), "\t/// a\n\t/// b\n");
	assert_eq!(super::docs("x \\\n\ny */", ""), "/**\n * x \\\n *\n * y * /\n */\n");
}

#[test]
fn methods_keep_apart_from_trait_members() {
	let traits = Traits {
		default: true,
		..Traits::default()
	};
	let taken = Header::made(traits, "Hasher");
	let method = |rust: &str| named(&[rust.to_string()], |n| taken.iter().any(|t| t == n)).remove(0);
	// rustc-hash's `FxHasher::default`, which C renames `_default_` beside `Default`'s
	// `_default`, while C++ escapes the keyword of both to `default_`.
	assert_eq!(method("default_"), "default_2");
	assert_eq!(method("default"), "default_2");
	assert_eq!(method("seed"), "seed");
}

#[test]
fn names_escaping_alike_stay_apart() {
	let names = |rust: &[&str], taken: &[&str]| {
		let rust: Vec<String> = rust.iter().map(|n| n.to_string()).collect();
		let taken: Vec<String> = taken.iter().map(|n| n.to_string()).collect();
		named(&rust, |n| taken.iter().any(|t| t == n))
	};
	// A name escaping leaves as it is keeps it, in either order.
	assert_eq!(names(&["delete", "delete_"], &[]), ["delete_2", "delete_"]);
	assert_eq!(names(&["delete_", "delete"], &[]), ["delete_", "delete_2"]);
	assert_eq!(
		names(&["class", "class_", "class__"], &[]),
		["class_2", "class_", "class_3"]
	);
	// Unless something else holds it, such as a trait's member.
	assert_eq!(names(&["debug", "debug_"], &["debug"]), ["debug_2", "debug_"]);
	assert_eq!(names(&["default", "seed"], &["default_"]), ["default_2", "seed"]);
	// And two that neither keeps move by Rust's order, not the source's.
	assert_eq!(
		names(&["default", "default_"], &["default_"]),
		["default_2", "default_3"]
	);
	assert_eq!(
		names(&["default_", "default"], &["default_"]),
		["default_3", "default_2"]
	);
	// The macros' family escapes apart already.
	assert_eq!(names(&["unix", "unix_"], &[]), ["unix_", "unix_2"]);
	// A reserved name stays apart from what it escapes to.
	assert_eq!(names(&["__all__", "all_", "all"], &[]), ["all_2", "all_", "all"]);
	// A function's parameters also stay clear of the header's own locals, such as `a_`.
	let rust = ["a_".to_string(), "a".to_string(), "new_".to_string(), "new".to_string()];
	assert_eq!(named(&rust, super::generated), ["a_2", "a", "new_", "new_2"]);
}

#[test]
fn macros_escape_apart() {
	// What a system header defines, whether a constant, a function, or a field.
	assert_eq!(escape("WEXITSTATUS"), "WEXITSTATUS_");
	assert_eq!(escape("NULL"), "NULL_");
	assert_eq!(escape("errno"), "errno_");
	assert_eq!(escape("h_addr"), "h_addr_");
	// Only C's `tgmath.h` defines `sin`, and only as a function-like macro.
	assert_eq!(escape("sin"), "sin");
	// A keyword C defines as a macro keeps its one escape, past which the rest move.
	assert_eq!(escape("bool"), "bool_");
	assert_eq!(escape("bool_"), "bool_2");
	// Predefined by GNU dialects.
	assert_eq!(escape("i386"), "i386_");
	assert_eq!(escape("unix"), "unix_");
	assert_eq!(escape("unix_"), "unix_2");
	assert_eq!(escape("unixes"), "unixes");
	assert_eq!(escape("offsetof_"), "offsetof_2");
	// A keyword keeps its single escape, so a field `type_` stays `type_`.
	assert_eq!(escape("type_"), "type_");
	// Past `ABDAY_2`, a macro `<langinfo.h>` defines.
	assert_eq!(escape("ABDAY"), "ABDAY");
	assert_eq!(escape("ABDAY_"), "ABDAY_");
	// A step moves past each of `ABDAY_2` to `ABDAY_7`.
	assert_eq!(
		named(&["ABDAY".into(), "ABDAY_".into()], |n| n == "ABDAY_"),
		["ABDAY", "ABDAY_8"]
	);
	// C's escapes, which keep each name apart with no scope to resolve them in, so a
	// keyword's own with `_` steps past its escape.
	assert_eq!(rust2_c::abi::escape("bool"), "bool_");
	assert_eq!(rust2_c::abi::escape("bool_"), "bool_2");
	assert_eq!(escape("bool_"), "bool_2");
	assert_eq!(rust2_c::abi::escape("type_"), "type_");
	assert_eq!(rust2_c::abi::escape("new_"), "new_2");
	assert_eq!(escape("new_"), "new_");
}

#[test]
fn reserved_names_escape_unreserved() {
	// The api fixture's, and serde's derived `Deserialize::deserialize` parameter.
	assert_eq!(escape("__all__"), "all_");
	assert_eq!(escape("__deserializer"), "deserializer");
	assert_eq!(escape("_Bool"), "Bool");
	assert_eq!(escape("a__b"), "a_b");
	// Unreserved, it escapes as any other name, macros included.
	assert_eq!(escape("__class"), "class_");
	assert_eq!(escape("linux__"), "linux_2");
	assert_eq!(escape("EOF__"), "EOF_2");
	assert_eq!(escape("__cplusplus"), "cplusplus");
	assert_eq!(escape("__GNUC__"), "GNUC_");
	assert_eq!(escape("_STRING_H"), "STRING_H");
	assert_eq!(escape("_STRING_H_"), "STRING_H_");
	assert_eq!(escape("__1"), "_1");
	assert_eq!(escape("__"), "_");
	// C++ reserves a lowercase `_x` only in the global namespace, which holds no name of
	// the API.
	assert_eq!(escape("_bool"), "_bool");
}

/// Every identifier of up to five of `_`, `a`, `A`, and `1`, with the keywords and
/// macros and their trailing `_`s, escapes to a name C++ leaves to programs, and a scope
/// of all of them names each apart, still unreserved.
#[test]
fn no_name_is_reserved() {
	let mut rust: Vec<String> = vec![String::new()];
	let mut all = Vec::new();
	for _ in 0..5 {
		rust = (rust.iter())
			.flat_map(|name| "_aA1".chars().map(move |c| format!("{name}{c}")))
			.collect();
		all.extend(rust.iter().filter(|n| !n.starts_with('1') && *n != "_").cloned());
	}
	for stem in ["class", "new", "unix", "errno", "raw", "c_out"] {
		all.extend((0..3).map(|n| format!("{stem}{}", "_".repeat(n))));
	}
	all.sort();
	all.dedup();
	for name in &all {
		assert!(!super::reserved(&escape(name)), "{name} escapes to {}", escape(name));
		assert!(!super::reserved(&parameter(name, |_| false)), "{name} as a parameter");
	}
	let names = named(&all, super::generated);
	assert!(!names.iter().any(|n| super::reserved(n)), "a scope names one reserved");
	let distinct: std::collections::BTreeSet<&String> = names.iter().collect();
	assert_eq!(distinct.len(), names.len(), "a scope names two alike");
}

/// Each macro's stem, and it with one `_`, escape apart, to neither a macro nor a name C++
/// reserves. More `_`s make a reserved name, which unreserves onto one of these two.
#[test]
fn escapes_keep_apart_from_every_macro() {
	let macros = include_str!("../../c/src/macros.txt")
		.lines()
		.filter(|line| !line.starts_with('#'));
	for stem in macros.map(|m| m.trim_end_matches('_')) {
		let escaped = [escape(stem), escape(&format!("{stem}_"))];
		// A keyword's one escape merges it with its own `_`, which each scope keeps apart.
		let keyword = |e: &str| e.strip_suffix('_').is_some_and(|k| escape(k) == e);
		assert!(
			escaped[0] != escaped[1] || keyword(&escaped[0]),
			"{stem}'s names escape alike"
		);
		for e in &escaped {
			assert!(
				!rust2_c::abi::defined(e) && !super::reserved(e),
				"{stem} escapes to {e}"
			);
		}
	}
}

/// Functions whose names escape alike stay apart in the namespace, as every language
/// but Kotlin exports them.
#[test]
fn the_namespace_keeps_escapes_apart() {
	let api = crate::ir::Api {
		records: vec![],
		enums: vec![],
		objects: vec![],
		callbacks: vec![],
		functions: [
			"__all__",
			"all_",
			"all",
			"delete",
			"delete_",
			"__u128",
			"__duration",
			"a_b",
			"__",
			"___",
		]
		.map(crate::ir::Function::bare)
		.to_vec(),
		constants: ["__LIMIT", "LIMIT", "a_b"]
			.map(|name| crate::ir::Constant {
				path: vec!["ns".into(), name.into()],
				home: crate::ir::Home {
					krate: "ns".into(),
					outside: 1,
				},
				span: rust2_ir::SourceSpan::DUMMY,
				on: crate::ir::On::ALL,
				docs: String::new(),
				deprecated: None,
				value: crate::ir::Literal::Bool(true),
			})
			.to_vec(),
		crates: vec!["ns".into()],
		targets: vec!["host".into()],
		links: Default::default(),
		reached: Vec::new(),
		profiles: Default::default(),
		system_allocator: false,
	};
	let rest = api.only(crate::ir::Function::native);
	let abi = rust2_c::abi::Abi::new(&api, "ns");
	let abi = abi.only(&rest, crate::ir::Function::native);
	let output = super::generate(&abi, "ns").unwrap_or_else(|e| panic!("{e}"));
	let text: String = output.files.iter().map(|(_, text)| text.as_str()).collect();
	// C unreserves each name already, stepping past Rust's own spelling.
	for (cpp, c) in [
		("all_2", "ns_all_2"),
		("all_", "ns_all_"),
		("all", "ns_all"),
		("delete_2", "ns_delete"),
		("delete_", "ns_delete_"),
		// Past the runtime's.
		("u128_", "ns_u128_"),
		("duration_", "ns_duration_"),
		// Names of only `_`s, whose C names are the prefix and `_`, then stepped.
		("_", "ns_"),
		("_2", "ns_2"),
	] {
		let defined = format!("inline void {cpp}() {{\n\t::{c}();");
		assert!(text.contains(&defined), "{c} is not {cpp}:\n{text}");
	}
	// Constants, whose C names are in capitals, keep apart too.
	// A constant and a function of one C++ spelling, though C's case keeps them apart.
	assert!(text.contains("inline void a_b_() {\n\t::ns_a_b();"), "{text}");
	for (cpp, c) in [("LIMIT_", "NS_LIMIT_"), ("LIMIT", "NS_LIMIT"), ("a_b", "NS_A_B")] {
		let defined = format!("inline constexpr bool {cpp} = {c};");
		assert!(text.contains(&defined), "{c} is not {cpp}:\n{text}");
	}
}

#[test]
fn a_namespace_escapes_as_a_name() {
	for (lib, functions, ns, calls) in [
		("_class", &["f"][..], "class_", &[("f", "class_f")][..]),
		("unix", &["f"], "unix_", &[("f", "unix_f")]),
		("api", &["f"], "api", &[("f", "api_f")]),
		// The C function an item named only `_`s makes steps past it.
		("_class", &["f", "__"], "class_", &[("f", "class_f"), ("_2", "class_2")]),
	] {
		let api = crate::ir::Api::of(functions.iter().map(|f| crate::ir::Function::bare(f)).collect());
		let rest = api.only(crate::ir::Function::native);
		let abi = rust2_c::abi::Abi::new(&api, lib);
		let abi = abi.only(&rest, crate::ir::Function::native);
		let output = super::generate(&abi, "ns").unwrap_or_else(|e| panic!("{e}"));
		let text: String = output.files.iter().map(|(_, text)| text.as_str()).collect();
		assert!(text.contains(&format!("namespace {ns} {{")), "{lib}:\n{text}");
		for (cpp, c) in calls {
			let defined = format!("inline void {cpp}() {{\n\t::{c}();");
			assert!(text.contains(&defined), "{lib}: {c} is not {cpp}:\n{text}");
		}
	}
}

#[test]
fn parameters_keep_apart_from_what_they_would_hide() {
	let taken = |name: &str| ["a", "size", "size_"].contains(&name);
	// Past a namespace name, and past the arena `a_` the rename would reach.
	assert_eq!(parameter("a", taken), "a_2");
	// Past a name already taken by the first rename.
	assert_eq!(parameter("size", taken), "size_2");
	// A keyword escapes as before; a name like a generated one moves out of its way.
	assert_eq!(parameter("new", taken), "new_");
	assert_eq!(parameter("raw_", taken), "raw_2");
	assert_eq!(parameter("c_out_", taken), "c_out_2");
	assert_eq!(parameter("x1_", taken), "x1_2");
	assert_eq!(parameter("x_", taken), "x_");
}
