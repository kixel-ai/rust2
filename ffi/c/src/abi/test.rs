use super::{apart, defined, distinct, escape, named, named_apart, past_cycles, shortest, underscored, unique};
use crate::ir::{Function, Int, Type};

/// Whether C or C++ reserves `name` in any scope: one holding `__`, or starting with `_`
/// and a capital.
fn reserved(name: &str) -> bool {
	name.contains("__") || super::reserved(name)
}

/// Each macro's stem, and it with one `_`, escape apart, to neither a macro nor a name C
/// or C++ reserves. More `_`s make a reserved name, which unreserves onto one of these two.
#[test]
fn escapes_keep_apart_from_every_macro() {
	let macros = include_str!("../macros.txt")
		.lines()
		.filter(|line| !line.starts_with('#'));
	for stem in macros.map(|m| m.trim_end_matches('_')) {
		let escaped = [escape(stem), escape(&format!("{stem}_"))];
		assert_ne!(escaped[0], escaped[1], "{stem}'s names escape alike");
		for e in &escaped {
			assert!(!defined(e) && !reserved(e), "{stem} escapes to {e}");
		}
	}
}

#[test]
fn escapes_step_past_keywords_and_macros() {
	// A keyword, or a name the ABI's own parameters take, takes `_`, past which the name
	// with `_` steps.
	assert_eq!(escape("new"), "new_");
	assert_eq!(escape("new_"), "new_2");
	assert_eq!(escape("out"), "out_");
	assert_eq!(escape("out0"), "out0_");
	assert_eq!(escape("out0_"), "out0_2");
	// C defines `bool` as a macro too, which takes one `_` all the same.
	assert_eq!(escape("bool"), "bool_");
	assert_eq!(escape("bool_"), "bool_2");
	// Any other name keeps its own, a macro's moving to the next of its stem's names.
	assert_eq!(escape("value_"), "value_");
	assert_eq!(escape("unix"), "unix_");
	assert_eq!(escape("unix_"), "unix_2");
	assert_eq!(escape("errno"), "errno_");
	// Past `ABDAY_2`, ..., `ABDAY_7`, which `<langinfo.h>` defines.
	assert_eq!(escape("ABDAY_1"), "ABDAY_1_");
	assert_eq!(escape("ABDAY_1_"), "ABDAY_1_2");
	// A table's member takes Rust's keywords and `free` as keywords too.
	let method = super::member_named;
	assert_eq!(method("free"), "free_");
	assert_eq!(method("free_"), "free_2");
	assert_eq!(method("type"), "type_");
	assert_eq!(method("type_"), "type_2");
	assert_eq!(method("delete"), "delete_");
	// A union's member takes `tag`, the enum's own, as a keyword too.
	let variant = super::variant_member;
	assert_eq!(variant("Tag"), "tag_");
	assert_eq!(variant("Tag_"), "tag_2");
	assert_eq!(variant("Tags"), "tags");
	assert_eq!(variant("New"), "new_");
}

#[test]
fn reserved_names_escape_unreserved() {
	// serde's derived `Deserialize::deserialize` parameter.
	assert_eq!(escape("__deserializer"), "deserializer");
	assert_eq!(escape("_Bool"), "Bool");
	assert_eq!(escape("__cplusplus"), "cplusplus");
	assert_eq!(escape("__cplusplus_"), "cplusplus_");
	assert_eq!(escape("a__b"), "a_b");
	// `_` alone is a wildcard to Rust's glue and most bindings, so it steps on.
	assert_eq!(escape("__"), "_2");
	assert_eq!(escape("___"), "_2");
	assert_eq!(super::member_named("__"), "_2");
	assert_eq!(super::variant_member("__"), "_2");
	assert_eq!(escape("__1"), "_1");
	// Unreserved, it escapes as any other name, keywords and macros included.
	assert_eq!(escape("__new"), "new_");
	assert_eq!(escape("EOF__"), "EOF_2");
	assert_eq!(escape("_STRING_H"), "STRING_H");
	// C++ reserves a lowercase `_x` only in the global namespace, which holds no field or
	// parameter, and C only at file scope.
	assert_eq!(escape("_bool"), "_bool");
	assert_eq!(escape("_1"), "_1");
}

/// Every identifier of up to five of `_`, `a`, `A`, `1`, and the keywords' and macros' with
/// trailing `_`s, escapes to a name neither C nor C++ reserves or defines, nor `_`; and two escape
/// alike only where one is reserved or ends in `_` and a number, which a scope refuses.
#[test]
fn no_escape_is_reserved() {
	let mut rust: Vec<String> = vec![String::new()];
	let mut all = Vec::new();
	for _ in 0..5 {
		rust = (rust.iter())
			.flat_map(|name| "_aA1".chars().map(move |c| format!("{name}{c}")))
			.collect();
		all.extend(rust.iter().filter(|n| !n.starts_with('1') && *n != "_").cloned());
	}
	for stem in ["new", "out", "out0", "data", "bool", "unix", "errno", "EOF", "ABDAY_1"] {
		all.extend((0..3).map(|n| format!("{stem}{}", "_".repeat(n))));
	}
	let mut by: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
	for name in &all {
		let e = escape(name);
		assert!(!reserved(&e) && !defined(&e) && e != "_", "{name} escapes to {e}");
		let numbered = |name: &str| name.rsplit_once('_').is_some_and(|(_, n)| n.parse::<u32>().is_ok());
		let plain = |name: &str| !reserved(name) && !numbered(name);
		if let Some(other) = by.insert(e.clone(), name.clone()) {
			assert!(!plain(name) || !plain(&other), "{other} and {name} both escape to {e}");
		}
	}
}

/// The C names of `functions`, each free and named as its string, with `params` given
/// to the first.
fn c_names(functions: &[&str], params: &[&str]) -> (Vec<String>, Vec<super::Clash>) {
	let mut functions: Vec<Function> = functions.iter().map(|name| Function::bare(name)).collect();
	functions[0].params = (params.iter())
		.map(|name| crate::ir::Param {
			name: name.to_string(),
			ty: Type::Int(Int::U8),
			interned: false,
		})
		.collect();
	let api = crate::ir::Api::of(functions);
	let abi = super::Abi::new(&api, "ns");
	let names = (api.functions.iter()).map(|f| abi.export(f, None).call.name).collect();
	(names, abi.clashes)
}

/// Each output a future C implements takes a stem of its own, as its setter writes the
/// very type the call reads: `Vec<u8>` apart from `Bytes`, and two nestings of tuples a
/// key spells alike apart from each other.
#[test]
fn outputs_keep_apart() {
	let u8_ = || Type::Int(Int::U8);
	let outputs = [
		Type::Vec,
		Type::Bytes,
		Type::Box(Box::new(u8_())),
		u8_(),
		Type::Tuple(vec![Type::Tuple(vec![u8_()]), u8_()]),
		Type::Tuple(vec![Type::Tuple(vec![u8_(), u8_()])]),
	];
	let output = |ok: &Type| crate::ir::FutureOutput {
		ok: ok.clone(),
		err: None,
	};
	let functions = (outputs.iter().enumerate())
		.map(|(i, ok)| {
			let mut function = Function::bare(&format!("f{i}"));
			function.params = vec![crate::ir::Param {
				name: "future".to_string(),
				ty: Type::ValueFuture(Box::new(output(ok))),
				interned: false,
			}];
			function
		})
		.collect();
	let api = crate::ir::Api::of(functions);
	let abi = super::Abi::new(&api, "ns");
	let stems: std::collections::BTreeSet<String> = outputs.iter().map(|ok| abi.output(&output(ok))).collect();
	assert_eq!(stems.len(), outputs.len(), "{stems:?}");
	assert!(stems.contains("ns_vec_u8") && stems.contains("ns_bytes"), "{stems:?}");
}

/// Two outputs whose stems differ only by a trailing `_`, as a tuple of a record `X_` and
/// a record `tuple_u8_X` spell, which every name joined to them would share, step apart.
#[test]
fn outputs_keep_apart_past_a_trailing_underscore() {
	let record = |name: &str| crate::ir::Record {
		path: vec!["ns".into(), name.into()],
		home: crate::ir::Home {
			krate: "ns".into(),
			outside: 1,
		},
		shown: vec!["ns".into(), name.into()],
		args: vec![],
		span: rust2_ir::SourceSpan::DUMMY,
		on: crate::ir::On::ALL,
		docs: String::new(),
		deprecated: None,
		fields: vec![],
		tuple: false,
		methods: vec![],
		traits: Default::default(),
		opaque: None,
		sizes: Default::default(),
	};
	let outputs = [Type::Tuple(vec![Type::Int(Int::U8), Type::Record(0)]), Type::Record(1)];
	let output = |ok: &Type| crate::ir::FutureOutput {
		ok: ok.clone(),
		err: None,
	};
	let functions = (outputs.iter().enumerate())
		.map(|(i, ok)| {
			let mut function = Function::bare(&format!("f{i}"));
			function.params = vec![crate::ir::Param {
				name: "future".to_string(),
				ty: Type::ValueFuture(Box::new(output(ok))),
				interned: false,
			}];
			function
		})
		.collect();
	let mut api = crate::ir::Api::of(functions);
	api.records = vec![record("X_"), record("tuple_u8_X")];
	let abi = super::Abi::new(&api, "ns");
	let futures: std::collections::BTreeSet<String> = (outputs.iter())
		.map(|ok| super::Abi::output_future(&abi.output(&output(ok))))
		.collect();
	assert_eq!(futures.len(), outputs.len(), "{futures:?}");
}

/// A name a join respells steps past those Rust spells so, and past each name a step
/// already took, never making `__`.
#[test]
fn a_respelled_name_steps_past_rusts_own() {
	let (names, clashes) = c_names(&["__x", "x", "x_", "_x_", "a__b"], &[]);
	assert_eq!(names, ["ns_x_2", "ns_x", "ns_x_", "ns_x_3", "ns_a_b"]);
	assert!(clashes.is_empty(), "{clashes:?}");
}

/// Two names of one scope that escape alike are refused, which C would otherwise read as
/// one parameter declared twice.
#[test]
fn a_scope_refuses_names_that_escape_alike() {
	let (_, clashes) = c_names(&["pick"], &["_A", "A"]);
	let refused: Vec<_> = clashes
		.iter()
		.map(|(name, (first, _), (second, _))| (name.as_str(), first.as_str(), second.as_str()))
		.collect();
	assert_eq!(
		refused,
		[("A", "parameter `_A` of fn `ns::pick`", "parameter `A` of fn `ns::pick`")]
	);
	// A keyword and it with `_` escape apart.
	let (_, clashes) = c_names(&["pick"], &["new", "new_", "out"]);
	assert!(clashes.is_empty(), "{clashes:?}");
}

#[test]
fn joins_keep_one_underscore_of_each_run() {
	assert_eq!(super::join("api_Status_", "eq"), "api_Status_eq");
	assert_eq!(super::join("api_Status", "eq"), "api_Status_eq");
	assert_eq!(super::join("api", "__all__"), "api_all_");
	assert_eq!(super::join("by_", "data"), "by_data");
	assert_eq!(super::stem("api_Status_"), "api_Status");
	assert_eq!(
		format!("{}_eq", super::stem("api_Status_")),
		super::join("api_Status_", "eq")
	);
}

#[test]
fn a_prefix_keeps_whole_and_unreserved() {
	for (lib, prefix) in [
		("moq", "moq"),
		("a__b", "a_b"),
		("api__", "api"),
		("_Api", "Api"),
		("_x_1", "x_1"),
	] {
		assert_eq!(super::prefix(lib).as_deref(), Some(prefix), "{lib}");
	}
	for lib in ["_", "__", "_1a"] {
		assert_eq!(super::prefix(lib), None, "{lib}");
	}
	// Every name made of a library `api__`'s items starts with its prefix and `_`.
	let api = crate::ir::Api::of(vec![Function::bare("f")]);
	let abi = super::Abi::new(&api, "api__");
	assert_eq!(abi.prefix, "api");
	assert_eq!(abi.export(&api.functions[0], None).call.name, "api_f");
}

#[test]
fn past_cycles_marks_what_a_cycle_reaches() {
	// 0 lends itself and 1; 2 lends 3 and 3 lends 2, which lends 4; 5 lends 6.
	let edges = [vec![0, 1], vec![], vec![3, 4], vec![2], vec![], vec![6], vec![]];
	assert_eq!(past_cycles(&edges), [true, true, true, true, true, false, false]);
}

/// Each item's [`apart`] name, by its path's segments.
fn names(items: &[&[&str]]) -> Vec<String> {
	let items: Vec<Vec<String>> = (items.iter())
		.map(|segments| segments.iter().map(|s| s.to_string()).collect())
		.collect();
	apart(items.iter().map(Vec::as_slice))
}

#[test]
fn splits_only_names_that_join_alike() {
	// The split comes after the segments the clashing names share, so one whose rest is
	// a single segment keeps its name.
	assert_eq!(
		names(&[
			&["tokio", "ConnectError"],
			&["tokio", "connect", "Error"],
			&["tokio", "Client"]
		]),
		["TokioConnectError", "TokioConnect_Error", "TokioClient"]
	);
	// Both split where neither's rest is a single segment.
	assert_eq!(names(&[&["a", "b_c", "Dx"], &["a", "b", "CDx"]]), ["ABC_Dx", "AB_CDx"]);
	// Segments apart only by case still match, for the claim to refuse.
	assert_eq!(
		names(&[&["connect", "X"], &["Connect", "X"]]),
		["Connect_X", "Connect_X"]
	);
}

#[test]
fn unique_keeps_names_their_own() {
	let names =
		|names: &[&str], taken: &[&str]| unique(names.iter().map(|n| n.to_string()).collect(), |n| taken.contains(&n));
	// A later alike one, or one taken, takes a `_`, past any that is another's own.
	assert_eq!(names(&["A", "A", "A_"], &[]), ["A", "A__", "A_"]);
	assert_eq!(names(&["String", "B"], &["String"]), ["String_", "B"]);
}

#[test]
fn named_keeps_names_apart_in_either_order() {
	// Camel case, which drops a trailing `_`: a name reads back as its Rust if it is that
	// Rust's own snake case.
	let names = |rust: &[&str], taken: &[&str]| {
		let spelled = rust.iter().map(|name| name.trim_end_matches('_').to_string()).collect();
		let own = |rust: &str, name: &str| name == rust;
		named(rust, spelled, own, |_, name| taken.contains(&name), underscored)
	};
	// The name spelled as Rust's keeps it, and the other recovers Rust's `_`, in either order.
	assert_eq!(names(&["new_", "new"], &[]), ["new_", "new"]);
	assert_eq!(names(&["new", "new_"], &[]), ["new", "new_"]);
	// Those that move go in Rust's name order, whatever the scope's.
	assert_eq!(names(&["a__", "a", "a_"], &[]), ["a__", "a", "a_"]);
	// Where none is spelled as Rust's, the first in Rust's order takes the spelling.
	assert_eq!(names(&["a__", "a_"], &[]), ["a_", "a"]);
	// A name taken moves even where it is Rust's own.
	assert_eq!(names(&["a_", "a"], &["a"]), ["a__", "a_"]);
	// Two that read back alike as Rust's own both move, in the scope's order where Rust's
	// names are alike too.
	let spelled = vec!["x".to_string(), "x".to_string()];
	assert_eq!(
		named(&["x", "x"], spelled, |_, _| true, |_, _| false, underscored),
		["x", "x_"]
	);
}

#[test]
fn named_apart_keeps_a_name_where_nothing_clashes() {
	// Each item's space: 0 and 1 apart, 2 in both.
	let names = |rust: &[&str], spaces: &[u8]| {
		let spelled = rust.iter().map(|name| name.trim_end_matches('_').to_string()).collect();
		let clash = |k: usize, a: &str, j: usize, b: &str| {
			a == b && (spaces[k] == spaces[j] || spaces[k] == 2 || spaces[j] == 2)
		};
		named_apart(
			rust,
			spelled,
			|rust, name| name == rust,
			|_, _| false,
			underscored,
			clash,
		)
	};
	// Apart, both keep `open`, in either order.
	assert_eq!(names(&["open_", "open"], &[1, 0]), ["open", "open"]);
	assert_eq!(names(&["open", "open_"], &[0, 1]), ["open", "open"]);
	// One in both spaces clashes with each, and Rust's own keeps the name.
	assert_eq!(names(&["open_", "open"], &[2, 0]), ["open_", "open"]);
	assert_eq!(names(&["open", "open_"], &[1, 2]), ["open", "open_"]);
	// One whose spelling only it finds taken, as a Swift function's is where an enum case
	// holds one of its overloads, moves, and leaves the spelling to the other that reads
	// back as its Rust, not to `FOO_BAR`, which comes first in Rust's order.
	let spelled = vec!["fooBar".to_string(); 3];
	let clash = |_: usize, a: &str, _: usize, b: &str| a == b;
	let taken = |k: usize, name: &str| k == 0 && name == "fooBar";
	let own = |rust: &str, _: &str| rust != "FOO_BAR";
	let rust = ["foo_bar", "fooBar", "FOO_BAR"];
	let names = named_apart(&rust, spelled, own, taken, underscored, clash);
	assert_eq!(names, ["fooBar__", "fooBar", "fooBar_"]);
}

#[test]
fn distinct_params_number_the_one_not_spelled_as_rust() {
	let params = |names: &[&str]| -> Vec<crate::ir::Param> {
		(names.iter())
			.map(|name| crate::ir::Param {
				name: name.to_string(),
				ty: crate::ir::Type::Bool,
				interned: false,
			})
			.collect()
	};
	let camel = |name: &str| name.trim_end_matches('_').to_string();
	let names = |names: &[&str]| distinct(&params(names), camel, |_| false);
	// Rust's `new` keeps `new` in either order, and a number never ends a name in `_`.
	assert_eq!(names(&["new_", "new"]), ["new2", "new"]);
	assert_eq!(names(&["new", "new_"]), ["new", "new2"]);
	// A step skips a name another keeps, and one taken.
	assert_eq!(names(&["a_", "a", "a2"]), ["a3", "a", "a2"]);
	let receiving = distinct(&params(&["self_"]), camel, |name| name == "self");
	assert_eq!(receiving, ["self2"]);
}

#[test]
fn underscored_steps_before_labels() {
	assert_eq!(underscored("delete", 1), "delete_");
	assert_eq!(underscored("delete(_:_:)", 2), "delete__(_:_:)");
}

/// Each instance's arguments, each by its path's segments, whose forms are their
/// suffixes, shortest first.
fn group(instances: &[&[&[&str]]]) -> Vec<Vec<Vec<String>>> {
	(instances.iter())
		.map(|args| {
			(args.iter())
				.map(|segments| {
					(1..=segments.len())
						.map(|len| segments[segments.len() - len..].join("_"))
						.collect()
				})
				.collect()
		})
		.collect()
}

#[test]
fn lengthens_only_where_instances_clash() {
	// Only the clashing arguments lengthen, a segment a round, until they differ.
	let names = shortest(&group(&[
		&[&["a", "x", "foo"], &["u8"]],
		&[&["b", "x", "foo"], &["u8"]],
		&[&["foo"], &["u16"]],
		&[&["c", "bar"], &["u8"]],
	]));
	assert_eq!(names, ["a_x_foo_u8", "b_x_foo_u8", "foo_u16", "bar_u8"]);
	// One with no more segments keeps its name while the other lengthens.
	assert_eq!(
		shortest(&group(&[&[&["foo"]], &[&["polar", "foo"]]])),
		["foo", "polar_foo"]
	);
}

#[test]
fn names_apart_from_order() {
	let instances: [&[&[&str]]; 3] = [&[&["x", "foo"]], &[&["y", "foo"]], &[&["bar"]]];
	let forward = shortest(&group(&instances));
	let mut reversed = shortest(&group(&[instances[2], instances[1], instances[0]]));
	reversed.reverse();
	assert_eq!(forward, ["x_foo", "y_foo", "bar"]);
	assert_eq!(forward, reversed);
}

#[test]
fn holders_name_what_keeps_the_borrow() {
	let named = |future: bool, eager: bool, holds: bool, lends_mut: bool| {
		let function = Function {
			future,
			eager,
			holds,
			lends_mut,
			..Function::bare("make")
		};
		super::holder(&function, "Counter.make")
	};
	assert_eq!(named(true, false, false, false), "an unfinished future of Counter.make");
	assert_eq!(named(true, true, true, false), "an unfinished future of Counter.make");
	// An eager future that keeps no argument borrowed them only for its call.
	assert_eq!(named(true, true, false, false), "a running call of Counter.make");
	assert_eq!(named(false, false, false, true), "the value Counter.make returned");
	assert_eq!(named(false, false, false, false), "a running call of Counter.make");
}

fn object(name: &str, send: bool) -> crate::ir::Object {
	use crate::ir::{Home, Object, On, Traits};
	use rust2_ir::SourceSpan;
	Object {
		path: vec!["ns".into(), name.into()],
		shown: vec!["ns".into(), name.into()],
		home: Home {
			krate: "ns".into(),
			outside: 1,
		},
		args: vec![],
		span: SourceSpan::DUMMY,
		on: On::ALL,
		docs: String::new(),
		deprecated: None,
		sync: send,
		send,
		copy: false,
		shared: false,
		trivial_drop: false,
		lifetimes: 0,
		methods: vec![],
		traits: Traits::default(),
		variants: vec![],
		foreign: false,
		opaque: None,
	}
}

#[test]
fn read_back_clones_the_arc_without_cloning_its_contents() {
	let mut api = crate::ir::Api::of(vec![]);
	api.objects.push(object("Book", true));
	let abi = super::Abi::new(&api, "ns");
	let book = Type::Object(0);
	let shared = Type::Arc(Box::new(book.clone()));
	assert!(abi.clone_value(&Type::Option(Box::new(shared.clone()))));
	assert!(!abi.clone_value(&Type::Tuple(vec![shared, book])));
}

#[test]
fn object_borrows_keep_their_names() {
	let mut api = crate::ir::Api::of(vec![Function::bare("Book_ref"), Function::bare("Book_mut")]);
	api.objects.push(object("Book", true));
	let abi = super::Abi::new(&api, "ns");
	assert!(abi.clashes.is_empty(), "{:?}", abi.clashes);
	assert_eq!(abi.object(0), "ns_Book");
	assert_eq!(abi.export(&api.functions[0], None).call.name, "ns_Book_ref_");
	assert_eq!(abi.export(&api.functions[1], None).call.name, "ns_Book_mut_");
}

/// A call runs on a home when a value that is not `Send` may escape it: one it returns,
/// one a callback it takes is handed, or one a `&mut` place it takes holds, unless a
/// handle it takes that must be present decides its thread.
#[test]
fn homes_calls_a_value_that_is_not_send_may_escape() {
	use crate::ir::{Callback, Closure, Dyn, Home, Mutability, On, Param};
	use rust2_ir::SourceSpan;

	let param = |ty: Type| Param {
		name: "p".into(),
		ty,
		interned: false,
	};
	let local = || Type::Object(0);
	let counter = || Type::Object(1);
	let boxed = Box::new;
	let lent = |ty: Type| Type::Ref(Mutability::Not, boxed(ty));
	let place = |ty: Type| Type::Ref(Mutability::Mut, boxed(ty));
	let closure = |params: Vec<Type>| {
		Type::Closure(Box::new(Closure {
			params,
			ok: Type::Int(Int::U32),
			err: None,
			kept: false,
		}))
	};
	let mut api = crate::ir::Api::of(vec![]);
	api.objects = vec![object("Local", false), object("Counter", true)];
	let mut visit = Function::bare("visit");
	visit.params = vec![param(lent(local()))];
	api.callbacks = vec![Callback {
		path: vec!["ns".into(), "Visitor".into()],
		home: Home {
			krate: "ns".into(),
			outside: 1,
		},
		span: SourceSpan::DUMMY,
		on: On::ALL,
		deprecated: None,
		docs: String::new(),
		methods: vec![visit],
	}];
	let abi = super::Abi::new(&api, "ns");
	let homed = |params: Vec<Type>| {
		let mut function = Function::bare("f");
		function.params = params.into_iter().map(param).collect();
		abi.homed(&function, None)
	};

	// Handed to a closure, lent or owned, directly or nested, or to a callback trait's method.
	assert!(homed(vec![closure(vec![lent(local())])]));
	assert!(homed(vec![closure(vec![local()])]));
	assert!(homed(vec![closure(vec![Type::Option(boxed(lent(local())))])]));
	assert!(homed(vec![Type::Option(boxed(closure(vec![lent(local())])))]));
	assert!(homed(vec![Type::Callback(0, Dyn::Impl)]));
	// A closure handed only `Send` values, or none, keeps the call where it is.
	assert!(!homed(vec![closure(vec![lent(counter())])]));
	assert!(!homed(vec![closure(vec![])]));
	// A `&mut` place that may be empty runs where its handle stays if it holds one, else
	// on a home: the twin decides.
	assert!(homed(vec![place(Type::Option(boxed(local())))]));
	// One that must hold a handle, or a handle taken beside the closure, decides the thread.
	assert!(!homed(vec![place(local())]));
	assert!(!homed(vec![lent(local()), closure(vec![lent(local())])]));
	assert!(homed(vec![place(Type::Option(boxed(Type::Tuple(vec![
		local(),
		counter()
	]))))]));
	// A `&mut` place of `Send` values only escapes nothing.
	assert!(!homed(vec![place(Type::Option(boxed(counter())))]));

	// A call making a value that is not `Send` runs on a home unless a handle it takes must
	// be present: a list may be empty, and a tuple holds one only if an element must.
	let make = |params: Vec<Type>| {
		let mut function = Function::bare("make");
		function.ok = local();
		function.params = params.into_iter().map(param).collect();
		abi.homed(&function, None)
	};
	let list = |ty: Type| Type::List(crate::ir::Collection::Vec, boxed(ty));
	assert!(make(vec![]));
	assert!(make(vec![list(local())]));
	assert!(make(vec![lent(list(lent(local())))]));
	assert!(make(vec![Type::Tuple(vec![counter(), Type::Option(boxed(local()))])]));
	assert!(make(vec![Type::Result(boxed(local()), boxed(counter()))]));
	assert!(!make(vec![list(local()), lent(local())]));
	assert!(!make(vec![Type::Tuple(vec![counter(), local()])]));
	assert!(!make(vec![Type::Box(boxed(Type::Result(
		boxed(local()),
		boxed(lent(local()))
	)))]));
	// `Send` handles alone decide nothing.
	assert!(make(vec![counter()]));
	// A `Send` future handing its callback such a value polls where it was made, as one
	// that is not `Send` does.
	let mut later = Function::bare("later");
	later.future = true;
	later.params = vec![param(closure(vec![lent(local())]))];
	assert!(abi.unsent_future(&later) && abi.homed(&later, None));
	later.params = vec![param(closure(vec![lent(counter())]))];
	assert!(!abi.unsent_future(&later) && !abi.homed(&later, None));
}

#[test]
fn future_twins_share_poll_and_free_and_require_send_loans() {
	use crate::ir::{Api, Mutability, Param};
	let mut read = Function::bare("read");
	read.future = true;
	read.params.push(Param {
		name: "book".into(),
		ty: Type::Ref(Mutability::Not, Box::new(Type::Object(0))),
		interned: false,
	});
	let mut api = Api::of(vec![read, Function::bare("read_start_ref")]);
	api.objects.push(object("Book", true));
	let abi = super::Abi::new(&api, "ns");
	let original = abi.export(&api.functions[0], None).future.unwrap();
	let twin = abi.twin(&api.functions[0], None).unwrap().export;
	let future = twin.future.unwrap();
	assert_eq!(future.handle, original.handle);
	assert_eq!(future.poll.name, original.poll.name);
	assert_eq!(future.free.name, original.free.name);
	assert_eq!(future.start.name, format!("{}_ref", original.start.name));
	assert_ne!(future.start.name, abi.export(&api.functions[1], None).call.name);
	assert!(twin.call.status().is_some() && future.start.status().is_some());
	api.objects[0].sync = false;
	let has_twin = |api: &Api| super::Abi::new(api, "ns").twin(&api.functions[0], None).is_some();
	assert!(!has_twin(&api));
	api.functions[0].params[0].ty = Type::Ref(Mutability::Mut, Box::new(Type::Object(0)));
	assert!(has_twin(&api));
	api.functions[0].send = false;
	assert!(!has_twin(&api));
}

#[test]
fn views_require_proof_for_every_slot() {
	use crate::ir::{Api, Arg, Loan, Mutability, Param};
	let mut f = Function::bare("read");
	let text = Type::Ref(Mutability::Not, Box::new(Type::Str));
	for name in ["unrelated", "second", "error"] {
		f.params.push(Param {
			name: name.into(),
			ty: text.clone(),
			interned: false,
		});
	}
	f.ok = Type::Tuple(vec![Type::Bool, text.clone()]);
	f.err = Some(text);
	f.loans = [vec![], vec![Arg::Param(1)], vec![Arg::Param(2)]]
		.map(|lenders| Loan {
			lenders,
			converted: false,
			strict: false,
		})
		.into();
	let api = Api::of(vec![f.clone(), Function::bare("str_arg")]);
	let abi = super::Abi::new(&api, "ns");
	let call = abi.twin(&api.functions[0], None).unwrap().export.call;
	assert_eq!(call.params[0].1, super::Ty::View("ns_str_arg".into()));
	assert_eq!(call.params[1].1, super::Ty::StrRef);
	assert_eq!(call.params[2].1, super::Ty::StrRef);
	assert_ne!(abi.export(&api.functions[1], None).call.name, "ns_str_arg");

	f.loans.pop();
	assert!(!api.call_view(&f, 2), "missing error information");
}
