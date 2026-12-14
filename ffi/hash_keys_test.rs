//! Exercise both generators with the same IR, including shapes Rust can name but cannot hash.
use crate::ir::{Api, Collection as C, Function, Int, Record, Traits, Type};
use rust2_ir::{SourceSpan, span::Location};

fn list(c: C, t: Type) -> Type {
	Type::List(c, Box::new(t))
}

fn generate(api: &Api) -> Result<crate::Output, String> {
	crate::generate(&rust2_c::abi::Abi::new(api, "ns"), "ns", 0)
}

fn export(ty: Type) -> Api {
	let mut f = Function::bare("keys");
	f.ok = ty;
	f.span = SourceSpan::at(Location {
		root: None,
		file: "lib.rs".into(),
		lo: 11,
		hi: 19,
		len: 30,
	});
	Api::of(vec![f])
}

#[test]
fn refuse_only_in_key_positions() {
	let tree = list(C::BTreeMap, Type::Tuple(vec![Type::Int(Int::U32), Type::F64]));
	for ty in [
		Type::F32,
		Type::F64,
		tree.clone(),
		list(C::HashMap, Type::Tuple(vec![Type::Bool, Type::Bool])),
		list(C::JsonMap, Type::Tuple(vec![Type::String, Type::Bool])),
		list(C::HashSet, Type::Bool),
		list(C::BinaryHeap, Type::Bool),
		list(C::BTreeSet, Type::F64),
	] {
		let api = export(list(C::HashSet, ty));
		let message = generate(&api).err().expect("refused key");
		assert!(
			message.contains("lib.rs:11..19") && message.contains("unsupported hash key"),
			"{message}"
		);
	}
	let api = export(list(C::HashMap, Type::Tuple(vec![Type::Int(Int::U32), tree])));
	generate(&api).unwrap();
}

#[test]
fn array_key_names_and_record_representation_are_locked() {
	let uint = Type::Int(Int::U32);
	let key = Type::Tuple(vec![
		Type::Record(0),
		Type::PathBuf,
		list(C::Array(3), list(C::Array(2), uint.clone())),
		list(C::Array(3), list(C::Vec, uint.clone())),
		list(C::Array(3), list(C::BTreeSet, uint)),
	]);
	let mut api = export(list(C::HashSet, key));
	for name in ["Key", "PathKey", "BTreeSetKey", "BTreeMapKey", "ArrayU32x2"] {
		api.records.push(record(name));
	}
	let output = generate(&api).unwrap();
	for name in ["Key", "PathKey", "BTreeSetKey", "BTreeMapKey", "ArrayU32x2"] {
		assert_eq!(output.names[&format!("type ns::{name}")], name);
	}
	assert_eq!(output.names["key array [Int(U32); 2]"], "ArrayU32x2_");
	for name in ["ArrayArrayU32x2x3", "ArrayVecU32x3", "ArrayBTreeSetU32x3"] {
		assert!(output.names.values().any(|v| v == name), "{name}");
	}
	assert_eq!(
		output.names["type ns::Key / hash key"],
		if crate::KOTLIN { "native" } else { "Key" }
	);
	api.records[0].traits.derived_eq = false;
	api.records[0].traits.derived_hash = false;
	api.records[0].fields.push(field("ignored", Type::F64));
	assert_eq!(generate(&api).unwrap().names["type ns::Key / hash key"], "Key");
}

fn record(name: &str) -> Record {
	let path = vec!["ns".to_string(), name.to_string()];
	let f = Function::bare("unused");
	Record {
		path: path.clone(),
		shown: path,
		home: f.home,
		span: f.span,
		on: f.on,
		args: vec![],
		docs: String::new(),
		deprecated: None,
		fields: vec![],
		tuple: false,
		methods: vec![],
		traits: Traits {
			eq: true,
			hash: true,
			derived_eq: true,
			derived_hash: true,
			..Default::default()
		},
		opaque: None,
		sizes: Default::default(),
	}
}

fn field(name: &str, ty: Type) -> crate::ir::Field {
	crate::ir::Field {
		name: name.into(),
		docs: String::new(),
		deprecated: None,
		ty,
	}
}

#[test]
fn shared_subtrees_and_recursive_roots() {
	use crate::keys::{Cache, Kind};
	let mut api = export(Type::Unit);
	let mut cache = Cache::default();
	// Expanding the two references separately would visit the leaf 2^40 times.
	api.records.push(record("Leaf"));
	for i in 0..40 {
		let mut parent = record(&format!("Parent{i}"));
		let child = list(C::Vec, Type::Record(i));
		parent.fields = vec![field("left", child.clone()), field("right", child)];
		api.records.push(parent);
	}
	assert_eq!(cache.classify(&api, &Type::Record(40)), Kind::Wrapped);

	// The inner visit of B cuts A's back edge before seeing its unhashable field.
	let mut api = export(Type::Unit);
	let mut a = record("A");
	let mut b = record("B");
	a.fields = vec![field("b", list(C::Vec, Type::Record(1))), field("bad", Type::F64)];
	b.fields = vec![field("a", list(C::Vec, Type::Record(0)))];
	api.records = vec![a, b];
	let mut cache = Cache::default();
	for i in [0, 1] {
		assert_eq!(cache.classify(&api, &Type::Record(i)), Kind::Refused);
	}
}
