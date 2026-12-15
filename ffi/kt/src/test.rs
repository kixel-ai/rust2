/// A getter's JVM name, and the name an earlier `@JvmName` gave, both count as taken.
#[test]
fn jvm_names_read_getters_and_renames() {
	assert_eq!(super::jvm_name("val x"), "getX");
	assert_eq!(super::jvm_name("val isOpen"), "isOpen");
	assert_eq!(super::jvm_name("val island"), "getIsland");
	assert_eq!(super::jvm_name("fun foo"), "foo");
	assert_eq!(super::jvm_name("val éclair"), "getéclair");
	let code = [
		"\tfun foo(n: Int) = 1\n".to_string(),
		"\t\t@kotlin.jvm.JvmStatic\n\t\t@kotlin.jvm.JvmName(\"foo_\")\n\t\tfun foo_(): Int = 1\n".to_string(),
		"\t\t/** Doc. */\n\t\t@get:kotlin.jvm.JvmName(\"getZ_\")\n\t\tval z: Int\n".to_string(),
	];
	assert_eq!(super::jvm_names(&code).collect::<Vec<_>>(), ["foo", "foo_", "getZ_"]);
}

/// A constant only some targets have is a property whose JVM getter, `getX`, a function
/// named alike keeps clear of.
#[test]
fn gated_constant_getter_is_taken() {
	let mut api = crate::ir::Api::of(vec![crate::ir::Function::bare("get_x")]);
	api.targets = vec!["a".into(), "b".into()];
	api.constants = vec![crate::ir::Constant {
		path: vec!["ns".into(), "X".into()],
		home: crate::ir::Home {
			krate: "ns".into(),
			outside: 1,
		},
		span: rust2_ir::SourceSpan::DUMMY,
		on: crate::ir::On(0b01),
		docs: String::new(),
		deprecated: None,
		value: crate::ir::Literal::Bool(true),
	}];
	let [(_, kotlin)] = &super::generate(&rust2_c::abi::Abi::new(&api, "ns"), "ns", 0)
		.unwrap()
		.kotlin[..]
	else {
		panic!("one file");
	};
	assert!(kotlin.contains("val X: Boolean\n\tget() {"), "{kotlin}");
	assert!(kotlin.contains("@kotlin.jvm.JvmName(\"getX_\")\nfun getX("), "{kotlin}");
}

/// Top-level declarations stay in one file until they pass [`super::PART`] bytes, then
/// fill parts of whole declarations in order, one past it alone in a part of its own.
#[test]
fn parts_split_past_a_part() {
	let lens = |top: &[String]| super::parts(top).iter().map(|part| part.len()).collect::<Vec<_>>();
	let half = "x".repeat(super::PART / 2);
	assert_eq!(lens(&[]), [0]);
	assert_eq!(lens(&[half.clone(), half.clone()]), [2]);
	assert_eq!(lens(&[half.clone(), half.clone(), "y".into()]), [2, 1]);
	let over = "x".repeat(super::PART + 1);
	assert_eq!(lens(&[over.clone(), over, half]), [1, 1, 1]);
	assert_eq!(super::facade("sampled"), "SampledKt");
}

/// A `usize` constant is no `const`, so its JVM getter, which Java calls, takes its name
/// from a function's, as a gated constant's does.
#[test]
fn wrapped_constant_getter_is_taken() {
	let mut api = crate::ir::Api::of(vec![crate::ir::Function::bare("get_x")]);
	api.constants = vec![crate::ir::Constant {
		path: vec!["ns".into(), "X".into()],
		home: crate::ir::Home {
			krate: "ns".into(),
			outside: 1,
		},
		span: rust2_ir::SourceSpan::DUMMY,
		on: crate::ir::On(0b1),
		docs: String::new(),
		deprecated: None,
		value: crate::ir::Literal::Int(crate::ir::Int::Usize, 1),
	}];
	let kotlin = super::generate(&rust2_c::abi::Abi::new(&api, "ns"), "ns", 0)
		.unwrap()
		.kotlin
		.remove(0)
		.1;
	assert!(kotlin.contains("@kotlin.jvm.JvmName(\"getX_\")\nfun getX("), "{kotlin}");
}

/// The writeback array is a parameter of its own, which an out pointer's zero slots
/// leave out.
#[test]
fn room_reserves_writeback() {
	assert_eq!(super::room(3, false, false), 252);
	assert_eq!(super::room(3, false, true), 251);
	assert_eq!(super::room(3, true, true), 250);
}

/// Every class the runtime declares takes a leading `__`, which neither an exported type's
/// Pascal-case name nor its `_<Name>` import alias has, so none shadows one inside `_Native`.
#[test]
fn runtime_classes_prefixed() {
	for line in super::RUNTIME.lines() {
		let words: Vec<&str> = line.split_whitespace().collect();
		let Some(at) = words
			.iter()
			.position(|w| matches!(*w, "class" | "interface" | "object"))
		else {
			continue;
		};
		if line.starts_with(['\t', ' ']) {
			continue;
		}
		let name: String = words[at + 1]
			.chars()
			.take_while(|c| c.is_alphanumeric() || *c == '_')
			.collect();
		if words[..at].iter().all(|w| {
			matches!(
				*w,
				"abstract" | "private" | "internal" | "open" | "data" | "sealed" | "fun"
			)
		}) && !name.is_empty()
		{
			assert!(
				name.starts_with("__"),
				"the runtime's class {name} takes no leading `__`"
			);
		}
	}
}

#[path = "../../hash_keys_test.rs"]
mod hash_keys;

#[test]
fn path_loader_yields_to_a_user_function() {
	use crate::ir::{Api, Collection, Function, Type};
	let mut f = Function::bare("load_ns_path_keys");
	f.ok = Type::List(Collection::HashSet, Box::new(Type::PathBuf));
	let api = Api::of(vec![f]);
	let output = super::generate(&rust2_c::abi::Abi::new(&api, "ns"), "ns", 0).unwrap();
	assert_eq!(output.names["fn ns::load_ns_path_keys"], "loadNsPathKeys");
	assert_eq!(output.names["path key loader"], "loadNsPathKeys_");
}
