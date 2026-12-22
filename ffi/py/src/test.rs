use super::{DEPRECATOR, IMPORTS, RUNTIME, TAKEN, member, param_name, param_names, value_names, variant_classes};
use crate::ir::{Param, Type};

/// Every alias the module imports, and every `_` name the runtime binds at module level,
/// is taken, so no export rebinds one the generated code reads.
#[test]
fn module_names_taken() {
	let aliases = IMPORTS
		.lines()
		.filter_map(|line| line.split_once(" as ").map(|(_, name)| name));
	let bound = RUNTIME.lines().filter_map(|line| {
		let line = (line.strip_prefix("async def ").or_else(|| line.strip_prefix("def ")))
			.or_else(|| line.strip_prefix("class "))
			.unwrap_or(line);
		let end = line
			.find(|c: char| !(c == '_' || c.is_alphanumeric()))
			.unwrap_or(line.len());
		Some(&line[..end]).filter(|name| name.starts_with('_') && name.len() > 1)
	});
	for name in aliases.chain(bound) {
		assert!(TAKEN.contains(&name), "the module's `{name}` is not in TAKEN");
	}
}

#[test]
fn public_borrow_types_are_reserved() {
	for name in ["Loan", "Ref", "RefMut"] {
		assert!(
			TAKEN.contains(&name),
			"the public runtime type `{name}` is not reserved"
		);
	}
	assert_eq!(member("Loan", &[]), "Loan_");
	assert_eq!(member("Ref", &[]), "Ref_");
	assert_eq!(member("RefMut", &[]), "RefMut_");
}

/// `rust2_std`'s ABI is the one the glue's runtime crate is, which each module checks.
#[test]
fn std_abi_matches() {
	assert!(
		super::STD.contains(&format!("\nABI = {}\n", rust2_c::glue::STD_ABI)),
		"runtime/std.py's ABI is not rust2_std::ABI"
	);
}

/// Every name the deprecation helper binds is taken, so no export shadows it.
#[test]
fn deprecator_names_taken() {
	for line in DEPRECATOR.lines() {
		let line = line.trim_start();
		let name = (line.strip_prefix("def ").map(|rest| rest.split('(').next().unwrap()))
			.or_else(|| line.split_once(" as ").map(|(_, name)| name))
			.or_else(|| line.split_once(" = ").map(|(name, _)| name));
		if let Some(name) = name {
			assert!(TAKEN.contains(&name), "the helper's `{name}` is not in TAKEN");
		}
	}
}

#[test]
fn params_keep_apart() {
	let params = |names: &[&str]| {
		let params: Vec<Param> = names
			.iter()
			.map(|n| Param {
				name: n.to_string(),
				ty: Type::Bool,
				interned: false,
			})
			.collect();
		param_names(&params)
	};
	// `_any` is read only by `_load`, which has no parameter, so it keeps its name.
	assert_eq!(param_name("_any"), "_any");
	assert_eq!(param_name("_all"), "_all_");
	// Rust's `_all_` keeps its name in either order.
	assert_eq!(params(&["_all", "_all_"]), ["_all__", "_all_"]);
	assert_eq!(params(&["_all_", "_all"]), ["_all_", "_all__"]);
	assert_eq!(params(&["a", "b"]), ["a", "b"]);
}

#[test]
fn variant_classes_keep_apart() {
	assert_eq!(
		variant_classes(&["FooBar", "Foo_Bar", "None", "Late"]),
		["FooBar", "FooBar_", "None_", "Late"]
	);
	// Pascal case spells `FooBar` as its Rust whichever comes first.
	assert_eq!(variant_classes(&["Foo_Bar", "FooBar"]), ["FooBar_", "FooBar"]);
}

#[test]
fn values_are_members_of_an_enum() {
	assert_eq!(
		value_names(&["_Hidden_", "__Hidden__", "__Hidden", "___Shown__", "Plain"]),
		["_HIDDEN__", "__HIDDEN____", "__HIDDEN___", "___SHOWN__", "PLAIN"]
	);
}

#[test]
fn member_keeps_clear_of_the_runtime_aliases() {
	assert_eq!(member("_int", &[]), "_int_");
	assert_eq!(member("_int", &["_int_"]), "_int__");
	assert_eq!(member("joined", &[]), "joined");
	assert_eq!(member("bytes", &[]), "bytes");
	assert_eq!(member("name", &["name"]), "name_");
	// A callback's `_int` then `_int_` keep apart: the second reserves the first's name.
	assert_eq!(member("_int_", &[member("_int", &[]).as_str()]), "_int__");
	// A callback's `async_` then `async` (raw `r#async`) keep apart: the keyword's `_` is added before the check.
	assert_eq!(member("async", &[member("async_", &[]).as_str()]), "async__");
	assert_eq!(member("async_", &[member("async", &[]).as_str()]), "async__");
}

#[path = "../../hash_keys_test.rs"]
mod hash_keys;

fn generated(abi: &rust2_c::abi::Abi) -> Result<crate::Output, String> {
	let facade = rust2_ir::Package {
		name: "keys".into(),
		lib: "keys".into(),
		version: "0.1.0".into(),
		dir: "keys".into(),
		features: vec![],
	};
	super::generate(abi, "ns", &facade, 0)
}
