use super::super::{Abi, Lent};
use super::{CallClass, Glue};
use crate::ir::{Access, Api, Arg, Function, Home, Mutability, Object, On, Receiver, Traits, Type};
use rust2_ir::SourceSpan;

fn function(name: &str, receiver: Option<Receiver>, ok: Type) -> Function {
	Function {
		path: vec!["lib".into(), name.into()],
		shown: vec!["lib".into(), name.into()],
		span: SourceSpan::DUMMY,
		on: On::ALL,
		docs: String::new(),
		deprecated: None,
		receiver,
		params: Vec::new(),
		units: Vec::new(),
		ok,
		err: None,
		future: false,
		eager: false,
		holds: false,
		task: None,
		send: true,
		collect: false,
		lends: false,
		lends_mut: false,
		derefs: 0,
		no_foreign_callback: true,
		no_block: true,
		ties: false,
		lenders: Vec::new(),
		loans: Vec::new(),
		strict: false,
		access: Access::Call,
		instance: None,
		home: Home::default(),
	}
}

fn object(name: &str, send: bool, methods: Vec<Function>) -> Object {
	Object {
		path: vec!["lib".into(), name.into()],
		shown: vec!["lib".into(), name.into()],
		home: Home {
			krate: "lib".into(),
			outside: 1,
		},
		args: Vec::new(),
		span: SourceSpan::DUMMY,
		on: On::ALL,
		docs: String::new(),
		deprecated: None,
		sync: true,
		send,
		copy: false,
		shared: false,
		trivial_drop: false,
		lifetimes: 0,
		methods,
		traits: Traits {
			eq: true,
			leaf_eq: true,
			..Traits::default()
		},
		variants: Vec::new(),
		foreign: false,
		opaque: None,
	}
}

fn api(objects: Vec<Object>) -> Api {
	Api {
		records: Vec::new(),
		enums: Vec::new(),
		objects,
		callbacks: Vec::new(),
		functions: Vec::new(),
		constants: Vec::new(),
		crates: vec!["lib".into()],
		reached: Vec::new(),
		targets: Vec::new(),
		links: Default::default(),
		profiles: Default::default(),
		system_allocator: true,
	}
}

/// `fn lent(&self) -> &Part`, whose lender no twin names, so C holds what it returns as a
/// handle lent from its receiver's.
fn lends(part: usize) -> Function {
	let borrow = Type::Ref(Mutability::Not, Box::new(Type::Object(part)));
	Function {
		lends: true,
		lenders: vec![Arg::Unpassed],
		..function("lent", Some(Receiver::Ref), borrow)
	}
}

/// The class of `count(&self) -> u64` on object `i`, and of its `==`.
fn classes(api: &Api, i: usize) -> [CallClass; 2] {
	let abi = Abi::new(api, "lib");
	let ty = Type::Object(i);
	let owner = abi.ty(&ty);
	let count = function("count", Some(Receiver::Ref), Type::Bool);
	let twin = abi.twin(&count, Some(&owner));
	assert!(twin.is_some(), "a borrowed receiver crosses as a `std_ref`");
	[
		abi.call_class(&count, Some(&ty), twin.as_ref()),
		abi.trait_class(&ty, false),
	]
}

/// A use of a value that is not `Send` may drop what other threads queued to its thread, and
/// so may one of a borrow whose lender's handle such a value lent, of whatever type.
#[test]
fn a_lender_on_one_thread_opens_every_borrow() {
	let apart = api(vec![object("Part", true, vec![]), object("Local", false, vec![])]);
	assert_eq!(classes(&apart, 0), [CallClass::Bounded; 2]);
	assert_eq!(classes(&apart, 1), [CallClass::Open; 2]);

	let lent = api(vec![
		object("Part", true, vec![]),
		object("Local", false, vec![lends(0)]),
		object("Other", true, vec![]),
	]);
	for i in 0..3 {
		assert_eq!(classes(&lent, i), [CallClass::Open; 2], "object {i}");
	}
}

/// A chain of lenders as long as the caller makes it bounds no use of a borrow, which still
/// runs no code of a crate's.
#[test]
fn a_chain_of_lenders_bounds_no_borrow() {
	let chained = api(vec![
		object("Link", true, vec![lends(0)]),
		object("Other", true, vec![]),
	]);
	for i in 0..2 {
		assert_eq!(classes(&chained, i), [CallClass::Quiet; 2], "object {i}");
	}
}

/// A `String` error may be another crate's message, made by its `Display`, where a `String`
/// returned beside one is Rust's own.
#[test]
fn only_an_error_is_displayed() {
	let api = api(vec![]);
	let abi = Abi::new(&api, "lib");
	let pair = Type::Tuple(vec![Type::String, Type::String]);
	let class = |ok: &Type, err: Option<Type>| {
		let function = Function {
			err,
			..function("f", None, ok.clone())
		};
		abi.call_class(&function, None, None)
	};
	assert_eq!(class(&pair, None), CallClass::Allocating);
	assert_eq!(class(&pair, Some(Type::Bool)), CallClass::Allocating);
	assert_eq!(class(&Type::Bool, Some(Type::String)), CallClass::Open);
}

/// What allocates is open where a crate sets the allocator.
#[test]
fn a_crates_allocator_opens_what_allocates() {
	let mut api = api(vec![object("Part", true, vec![])]);
	let class = |api: &Api, ok: Type| Abi::new(api, "lib").call_class(&function("f", None, ok), None, None);
	assert_eq!(class(&api, Type::Object(0)), CallClass::Allocating);
	assert_eq!(class(&api, Type::Bool), CallClass::Bounded);
	api.system_allocator = false;
	assert_eq!(class(&api, Type::Object(0)), CallClass::Open);
	assert_eq!(class(&api, Type::Bool), CallClass::Bounded);
}

/// The glue drops a value it lends the call, which runs the `Drop` of any it holds that is
/// not `Copy`, but not one it moves in.
#[test]
fn glue_drops_what_it_lends() {
	let api = api(vec![object("Part", true, vec![])]);
	let abi = Abi::new(&api, "lib");
	let held = Type::Option(Box::new(Type::Object(0)));
	assert!(!Glue::new(&abi, false).lift(&held, true));
	assert!(Glue::new(&abi, false).lift(&held, false));
	assert!(Glue::new(&abi, true).lent(&Lent::Object(0)));
}
