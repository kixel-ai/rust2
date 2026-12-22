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

#[test]
fn nested_tuple_is_one_value_beside_a_loan() {
	use crate::ir::{Api, Arg, Function, Loan, Mutability, Type};
	let mut f = Function::bare("nested");
	f.ok = Type::Tuple(vec![
		Type::Ref(Mutability::Not, Box::new(Type::Str)),
		Type::Tuple(vec![Type::Bool, Type::Bool]),
	]);
	f.loans = vec![
		Loan {
			lenders: vec![Arg::Static],
			converted: false,
			strict: false,
		},
		Loan {
			lenders: vec![],
			converted: false,
			strict: false,
		},
	];
	let api = Api::of(vec![f]);
	let output = super::generate(&rust2_c::abi::Abi::new(&api, "ns"), "ns", 0).unwrap();
	assert!(
		output.kotlin[0]
			.1
			.contains("kotlin.Pair<BorrowedStr, kotlin.Pair<kotlin.Boolean, kotlin.Boolean>>")
	);
	assert!(output.kotlin[0].1.contains(" = kotlin.run { val loan0"));
}

#[test]
fn one_element_borrowed_tuple_is_reconstructed_once() {
	use crate::ir::{Api, Arg, Function, Loan, Mutability, Type};
	let mut f = Function::bare("one");
	f.ok = Type::Tuple(vec![Type::Ref(Mutability::Not, Box::new(Type::Str))]);
	f.loans = vec![Loan {
		lenders: vec![Arg::Static],
		converted: false,
		strict: false,
	}];
	let output = super::generate(&rust2_c::abi::Abi::new(&Api::of(vec![f]), "ns"), "ns", 0).unwrap();
	let kotlin = &output.kotlin[0].1;
	assert!(output.glue.contains("_one_ref(o_out0.as_mut_ptr()"));
	assert!(kotlin.contains("fun one(): _Tuple1<BorrowedStr> = kotlin.run { val loan0"));
	assert!(kotlin.contains("Tuple1(BorrowedStr(loan0"));
}

fn book_result(unit: bool) -> super::Output {
	use crate::ir::{Arg, Function, Int, Loan, Type};
	let mut f = Function::bare("check");
	let book = param("book", Type::Object(0));
	let loan = |lenders| Loan {
		lenders,
		converted: false,
		strict: false,
	};
	if unit {
		f.err = Some(book.ty.clone());
		f.loans = vec![loan(vec![]), loan(vec![Arg::Param(0)])];
	} else {
		f.ok = Type::Tuple(vec![book.ty.clone()]);
		f.err = Some(Type::Int(Int::U32));
		f.loans = vec![loan(vec![Arg::Param(0)]), loan(vec![])];
	}
	f.params.push(book);
	books_with(f)
}

#[test]
fn borrowed_result_constructs_one_tuple() {
	let output = book_result(false);
	let body = output.kotlin[0]
		.1
		.split_once("(book: _BookRef)")
		.unwrap()
		.1
		.split_once("\n}")
		.unwrap()
		.0;
	assert!(body.contains("Tuple1(_BorrowedBook("), "{body}");
	assert_eq!(body.matches("Tuple1(").count(), 1, "{body}");
}

#[test]
fn unit_success_does_not_consume_borrowed_error_slot() {
	let glue = book_result(true).glue;
	assert!(glue.contains("_clone_ref(o_err.assume_init()"));
	assert_eq!(glue.matches("o_err.assume_init()").count(), 1);
}

#[test]
fn byte_loan_releases_input_after_copy() {
	use crate::ir::{Api, Arg, Function, Mutability, Param, Type};
	let mut f = Function::bare("head");
	f.ok = Type::Ref(Mutability::Not, Box::new(Type::Slice));
	f.params.push(Param {
		name: "bytes".into(),
		ty: f.ok.clone(),
		interned: false,
	});
	let mut view = Function::bare("inspect");
	view.params.clone_from(&f.params);
	f.lenders.push(Arg::Param(0));
	let api = Api::of(vec![f, view]);
	let glue = super::generate(&rust2_c::abi::Abi::new(&api, "ns"), "ns", 0)
		.unwrap()
		.glue;
	let (_, copy) = glue.split_once("_ref_bytes(source,").unwrap();
	assert!(copy.split_once("w.array(env)").unwrap().0.contains(".free();"));
	let (_, view) = glue.split_once("_inspect_ref(").unwrap();
	assert!(view.split_once("return rt::refuse").unwrap().0.contains(".free();"));
}

fn param(name: &str, ty: crate::ir::Type) -> crate::ir::Param {
	crate::ir::Param {
		name: name.into(),
		ty: crate::ir::Type::Ref(crate::ir::Mutability::Not, Box::new(ty)),
		interned: false,
	}
}

#[test]
fn compound_text_borrow_stays_owned() {
	use crate::ir::{Api, Arg, Function, Loan, Mutability, Type};
	let mut f = Function::bare("split");
	let text = Type::Ref(Mutability::Not, Box::new(Type::Str));
	f.ok = Type::Tuple(vec![text.clone(), text]);
	f.params.push(param("text", Type::Str));
	let loan = Loan {
		lenders: vec![Arg::Param(0)],
		converted: false,
		strict: false,
	};
	f.loans = vec![loan.clone(), loan];
	let output = super::generate(&rust2_c::abi::Abi::new(&Api::of(vec![f]), "ns"), "ns", 0).unwrap();
	assert!(!output.kotlin[0].1.contains("BorrowedStr>"));
}

#[test]
fn borrowed_bytes_value_frees_input() {
	use crate::ir::{Api, Function};
	let mut f = Function::bare("inspect");
	f.params.push(param("bytes", crate::ir::Type::Vec));
	let glue = super::generate(&rust2_c::abi::Abi::new(&Api::of(vec![f]), "ns"), "ns", 0)
		.unwrap()
		.glue;
	let (_, body) = glue.split_once("Java_ns__1Native_inspect_1ref(").unwrap();
	let body = body.split_once("\n}").unwrap().0;
	assert!(body.contains("_as_ref("));
	assert!(body.contains(".free();"));
}

#[test]
fn unrelated_text_key_keeps_the_borrow() {
	use crate::ir::{Arg, Function, Mutability, Type};
	let mut f = Function::bare("pick");
	f.params.push(param("book", Type::Object(0)));
	f.params.push(param("key", Type::Str));
	f.ok = Type::Ref(Mutability::Not, Box::new(Type::Str));
	f.lenders.push(Arg::Param(0));
	assert!(
		books_with(f).kotlin[0]
			.1
			.contains("fun pick(book: _BookRef, key: _Str): BorrowedStr")
	);
}

fn books_with(f: crate::ir::Function) -> super::Output {
	super::generate(&rust2_c::abi::Abi::new(&book_api(f), "ns"), "ns", 0).unwrap()
}

fn book_api(f: crate::ir::Function) -> crate::ir::Api {
	use crate::ir::{Api, Function, Object};
	let mut api = Api::of(vec![f]);
	let book = Function::bare("Book");
	api.objects.push(Object {
		path: book.path,
		home: book.home,
		shown: book.shown,
		span: book.span,
		on: book.on,
		trivial_drop: false,
		args: vec![],
		docs: String::new(),
		deprecated: None,
		sync: true,
		send: true,
		copy: false,
		shared: false,
		lifetimes: 0,
		methods: vec![],
		traits: crate::ir::Traits {
			eq: true,
			hash: true,
			ord: crate::ir::Order::Total,
			..Default::default()
		},
		variants: vec![],
		foreign: false,
		opaque: None,
	});
	api
}

#[test]
fn shared_handles_never_move() {
	use crate::ir::{Collection, Function, Type};
	let mut f = Function::bare("count");
	f.params
		.push(param("books", Type::List(Collection::Vec, Box::new(Type::Object(0)))));
	let mut api = book_api(f);
	api.objects[0].copy = true;
	let glue = super::generate(&rust2_c::abi::Abi::new(&api, "ns"), "ns", 0)
		.unwrap()
		.glue;
	assert!(!glue.contains("_into_ref("));
}

#[test]
fn shared_record_copies_handles() {
	use crate::ir::{Field, Function, Receiver, Record, Type};
	let mut api = book_api(Function::bare("empty"));
	api.objects[0].copy = true;
	let mut count = Function::bare("count");
	count.receiver = Some(Receiver::Ref);
	let shelf = Function::bare("Shelf");
	api.records.push(Record {
		path: shelf.path,
		shown: shelf.shown,
		home: shelf.home,
		span: shelf.span,
		on: shelf.on,
		args: vec![],
		docs: String::new(),
		deprecated: None,
		fields: vec![Field {
			name: "book".into(),
			ty: Type::Object(0),
			docs: String::new(),
			deprecated: None,
		}],
		tuple: false,
		methods: vec![count],
		traits: Default::default(),
		opaque: None,
		sizes: Default::default(),
	});
	let glue = super::generate(&rust2_c::abi::Abi::new(&api, "ns"), "ns", 0)
		.unwrap()
		.glue;
	assert_eq!(glue.matches("_Shelf_copy_ref(").count(), 1);
	assert!(glue.find("_Shelf_copy_ref(").unwrap() < glue.find("return rt::refuse(env, conversion_status").unwrap());
}

fn titled(tuple: bool, result: bool) {
	use crate::ir::{Arg, Function, Int, Loan, Type};
	let mut f = Function::bare("titled");
	let book = param("book", Type::Object(0));
	f.ok = book.ty.clone();
	f.params = vec![book, param("title", Type::Str)];
	let loan = |lenders| Loan {
		lenders,
		converted: false,
		strict: false,
	};
	f.loans.push(loan(vec![Arg::Param(0), Arg::Param(1)]));
	if tuple || result {
		f.ok = Type::Option(Box::new(f.ok));
	}
	if tuple {
		f.ok = Type::Tuple(vec![f.ok]);
	}
	if result {
		f.err = Some(Type::Int(Int::U32));
		f.loans.push(loan(vec![]));
	}
	let glue = books_with(f).glue;
	let body = glue.split_once("_titled_ref(").unwrap().1.split_once("\n}").unwrap().0;
	assert!(body.split_once("if status").unwrap().0.contains(".free();"), "{body}");
	assert_eq!(body.matches(".free();").count(), 1, "{body}");
	assert!(!body.contains("loan0.ptr.is_null()"), "{body}");
}

#[test]
fn object_loan_frees_title() {
	titled(false, false);
}

#[test]
fn optional_object_tuple_frees_title() {
	titled(true, false);
}

#[test]
fn optional_object_result_frees_title() {
	titled(false, true);
}

/// GC timing cannot reliably expose a missing reachability fence on the JVM.
#[test]
fn borrowed_traits_keep_lenders_through_jni() {
	let output = books_with(crate::ir::Function::bare("empty"));
	let kotlin = &output.kotlin[0].1;
	for op in ["eq", "cmp", "hash"] {
		let call = format!("_Native.Book_{op}_ref(");
		let calls: Vec<_> = kotlin.lines().filter_map(|line| line.split_once(&call)).collect();
		assert_eq!(calls.len(), 2);
		for (_, after) in calls {
			assert!(after.contains("fence(this)"));
			if op != "hash" {
				assert!(after.contains("fence(other)"));
			}
		}
	}
}

/// R8 9 merges two classes whose borrow interfaces default a method of one signature, and
/// a call of it then throws `IncompatibleClassChangeError`. `api_android` runs the result.
#[test]
fn rules_keep_borrows_unmerged() {
	let output = books_with(crate::ir::Function::bare("empty"));
	let interfaces: Vec<_> = (output.kotlin[0].1.lines())
		.filter_map(|line| line.strip_prefix("sealed interface ")?.strip_suffix(" {"))
		.filter(|name| !name.contains(" : "))
		.collect();
	assert!(!interfaces.is_empty());
	for name in interfaces {
		let rule = format!("\n-keep,allowshrinking,allowobfuscation class * implements ns.{name}\n");
		assert!(output.rules.contains(&rule), "{name}:\n{}", output.rules);
	}
}
