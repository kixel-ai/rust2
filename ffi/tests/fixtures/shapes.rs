//! Generated type shapes, round-tripped through every language: a seeded sampler builds
//! value types from what the exporter's IR holds, nested to a bounded depth, and emits a
//! crate of `make_N(seed)`, `echo_N(v)`, and `digest_N(&v)` per shape, with the shape in a
//! closure's parameter and return and a future's output besides. The census of that crate
//! says which items export, so a shape the exporter refuses by design, a construct
//! `BY_DESIGN` names, is left out rather than failed, and any other refusal fails the test;
//! each language's driver is a generated flat list of calls whose printed digests must
//! match the crate's own, run natively.

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::step::{self, Step};
use super::{cargo, manifest_dir, run, scratch};

/// The integer types of the IR's `Int`.
const INTS: [&str; 10] = ["u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize"];

/// A value type the sampler builds, after the IR's `Type`.
#[derive(Clone, Debug)]
enum Shape {
	Bool,
	Int(&'static str),
	NonZero(&'static str),
	U128,
	I128,
	F32,
	F64,
	Char,
	String,
	/// `Vec<u8>`
	Bytes,
	/// `bytes::Bytes`
	Buf,
	Duration,
	Array(usize),
	PathBuf,
	/// `SocketAddr`, `SocketAddrV4`, or `SocketAddrV6`.
	SocketAddr(&'static str),
	/// `IpAddr`, `Ipv4Addr`, or `Ipv6Addr`.
	IpAddr(&'static str),
	Range(&'static str),
	Bound(&'static str),
	/// `serde_json::Value`
	Json,
	/// `serde_json::Map<String, Value>`
	JsonMap,
	/// `url::Url`
	Url,
	Option(Box<Shape>),
	Vec(Box<Shape>),
	Set(Box<Shape>),
	Map(Box<Shape>, Box<Shape>),
	/// `HashSet<T>`
	HashSet(Box<Shape>),
	/// `HashMap<K, V>`
	HashMap(Box<Shape>, Box<Shape>),
	/// `VecDeque<T>`
	Deque(Box<Shape>),
	/// `BinaryHeap<T>`
	Heap(Box<Shape>),
	/// `smallvec::SmallVec<[T; 2]>`
	SmallVec(Box<Shape>),
	/// `Result<T, E>` inside a value.
	Result(Box<Shape>, Box<Shape>),
	/// `[T; N]` of any `T`.
	Fixed(Box<Shape>, usize),
	Box(Box<Shape>),
	Tuple(Vec<Shape>),
	/// A struct of `pub` fields: a record.
	Record(Vec<Shape>),
	/// An enum of a unit variant, a tuple variant, and a struct variant.
	Enum(Box<Shape>),
	/// A struct of a private field: an object.
	Object(Box<Shape>),
}

/// Each variant of the IR's `Type` (`ir/src/ir.rs`), and how the shapes cover it: the
/// [`Shape`] that builds it, or why none does. A new variant fails [`ir_covered`] until it
/// is named here.
const COVERED: &[(&str, &str)] = &[
	("Unit", "none: no value, so a function returning it returns nothing"),
	("Bool", "Bool"),
	("Int", "Int, of each width"),
	("NonZero", "NonZero, of each width"),
	("U128", "U128"),
	("I128", "I128"),
	("NonZeroU128", "NonZero of u128"),
	("NonZeroI128", "NonZero of i128"),
	("F32", "F32"),
	("F64", "F64"),
	("Char", "Char"),
	("Str", "String, which digest_N and peek_N's closure borrow as &str"),
	("String", "String"),
	("Slice", "Bytes, which digest_N and peek_N's closure borrow as &[u8]"),
	("Vec", "Bytes"),
	("Bytes", "Buf"),
	("Duration", "Duration"),
	("Array", "Array"),
	("Path", "PathBuf, which digest_N and peek_N's closure borrow as &Path"),
	("PathBuf", "PathBuf"),
	("SocketAddr", "SocketAddr, of each family"),
	("IpAddr", "IpAddr, of each family"),
	(
		"List",
		"Vec, Set, Map, HashSet, HashMap, Deque, Heap, SmallVec, Fixed, and JsonMap",
	),
	("Waker", "none: a waker holds no value"),
	("Future", "none: a foreign future is of (), which holds no value"),
	(
		"PayloadFuture",
		"none: a foreign future of a payload, which `within` in the api fixture and its payloads example prove",
	),
	(
		"ValueFuture",
		"none: a foreign future of a concrete output, which the api fixture's `outputs` example proves in each binding",
	),
	(
		"Payload",
		"none: what a foreign future produced, which only a future returns and the api fixture's `within` proves",
	),
	("Reader", "none: a foreign reader is lent for a call and holds no value"),
	("Jni", "none: lent for a Kotlin call, which api.kt passes"),
	("Option", "Option, of an Option too"),
	("Result", "Result"),
	(
		"Arc",
		"none: an object's handle, which the api fixture's shared_pinboard and is_shared_pinboard prove in each binding",
	),
	("Box", "Box"),
	("Ref", "every shape, which digest_N and peek_N's closure borrow"),
	("Record", "Record"),
	("Enum", "Enum"),
	("Object", "Object, and Json and Url, which the export maps to objects"),
	("Callback", "none: a foreign trait implementation holds no value"),
	("Closure", "the positions lent_N, peek_N, and made_N"),
	("Range", "Range"),
	("Bound", "Bound"),
	(
		"Bounds",
		"none: the form of an impl RangeBounds parameter, which no value has",
	),
	("Tuple", "Tuple"),
	("Const", "none: a const argument, which no value has"),
];

/// Every leaf, once for each integer type and address family.
fn leaves() -> Vec<Shape> {
	let mut leaves = vec![Shape::Bool];
	leaves.extend(INTS.map(Shape::Int));
	leaves.extend(INTS.map(Shape::NonZero));
	leaves.extend([
		Shape::NonZero("u128"),
		Shape::NonZero("i128"),
		Shape::U128,
		Shape::I128,
		Shape::F32,
		Shape::F64,
		Shape::Char,
		Shape::String,
		Shape::Bytes,
		Shape::Buf,
		Shape::Duration,
		Shape::Array(1),
		Shape::Array(16),
		Shape::PathBuf,
		Shape::SocketAddr("SocketAddr"),
		Shape::SocketAddr("SocketAddrV4"),
		Shape::SocketAddr("SocketAddrV6"),
		Shape::IpAddr("IpAddr"),
		Shape::IpAddr("Ipv4Addr"),
		Shape::IpAddr("Ipv6Addr"),
		Shape::Range("u32"),
		Shape::Range("i64"),
		Shape::Bound("u8"),
		Shape::Bound("isize"),
		Shape::Json,
		Shape::JsonMap,
		Shape::Url,
	]);
	leaves
}

/// splitmix64: a fixed seed samples the same shapes and values on every host.
struct Rng(u64);

impl Rng {
	fn next(&mut self) -> u64 {
		self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
		let mut z = self.0;
		z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
		z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
		z ^ (z >> 31)
	}

	fn below(&mut self, n: usize) -> usize {
		(self.next() % n as u64) as usize
	}
}

/// A shape of at most `depth` levels: a leaf, or a wrapper of shapes one level shallower.
fn sample(rng: &mut Rng, leaves: &[Shape], depth: u32) -> Shape {
	if depth == 0 || rng.below(3) == 0 {
		return leaves[rng.below(leaves.len())].clone();
	}
	let wrapper = rng.below(16);
	let mut inner = || Box::new(sample(rng, leaves, depth - 1));
	match wrapper {
		0 => Shape::Option(inner()),
		1 => Shape::Vec(inner()),
		2 => Shape::Box(inner()),
		3 => Shape::Enum(inner()),
		4 => Shape::Object(inner()),
		5 => {
			let element = ordered(rng, leaves);
			Shape::Set(Box::new(element))
		}
		6 => {
			let key = ordered(rng, leaves);
			Shape::Map(Box::new(key), Box::new(sample(rng, leaves, depth - 1)))
		}
		7 => {
			let n = 1 + rng.below(3);
			Shape::Tuple((0..n).map(|_| sample(rng, leaves, depth - 1)).collect())
		}
		8 => Shape::HashSet(Box::new(ordered(rng, leaves))),
		9 => {
			let key = ordered(rng, leaves);
			Shape::HashMap(Box::new(key), Box::new(sample(rng, leaves, depth - 1)))
		}
		10 => Shape::Deque(inner()),
		11 => Shape::Heap(Box::new(ordered(rng, leaves))),
		12 => Shape::SmallVec(inner()),
		13 => {
			// In an Option, since a function's `Result` is its error, not a value.
			let ok = inner();
			Shape::Option(Box::new(Shape::Result(ok, Box::new(sample(rng, leaves, depth - 1)))))
		}
		14 => {
			let item = inner();
			Shape::Fixed(item, 1 + rng.below(3))
		}
		_ => {
			let n = 1 + rng.below(3);
			Shape::Record((0..n).map(|_| sample(rng, leaves, depth - 1)).collect())
		}
	}
}

/// A leaf that is `Ord`, to key a set or a map.
fn ordered(rng: &mut Rng, leaves: &[Shape]) -> Shape {
	loop {
		let leaf = &leaves[rng.below(leaves.len())];
		if is_ord(leaf) {
			return leaf.clone();
		}
	}
}

fn is_ord(shape: &Shape) -> bool {
	!matches!(
		shape,
		Shape::F32 | Shape::F64 | Shape::Json | Shape::JsonMap | Shape::Bound(_) | Shape::Range(_)
	)
}

/// The fixed set: each leaf alone, each leaf in each wrapper, then `extra`
/// sampled to depth 3 from a fixed seed.
fn shapes(extra: usize) -> Vec<Shape> {
	let leaves = leaves();
	let mut shapes = leaves.clone();
	for leaf in &leaves {
		let inner = || Box::new(leaf.clone());
		shapes.extend([
			Shape::Option(inner()),
			Shape::Vec(inner()),
			Shape::Box(inner()),
			Shape::Tuple(vec![leaf.clone(), Shape::Bool]),
			Shape::Record(vec![leaf.clone()]),
			Shape::Enum(inner()),
			Shape::Object(inner()),
			Shape::Option(Box::new(Shape::Option(inner()))),
			Shape::Deque(inner()),
			Shape::SmallVec(inner()),
			Shape::Option(Box::new(Shape::Result(inner(), Box::new(Shape::String)))),
			Shape::Fixed(inner(), 2),
		]);
		if is_ord(leaf) {
			shapes.push(Shape::Set(inner()));
			shapes.push(Shape::Map(inner(), Box::new(Shape::String)));
			shapes.push(Shape::HashSet(inner()));
			shapes.push(Shape::HashMap(inner(), Box::new(Shape::String)));
			shapes.push(Shape::Heap(inner()));
		}
	}
	shapes.extend(drawn(0x5eed, extra));
	shapes
}

/// `n` shapes sampled to depth 3 from `seed`.
fn drawn(seed: u64, n: usize) -> Vec<Shape> {
	let leaves = leaves();
	let mut rng = Rng(seed);
	(0..n).map(|_| sample(&mut rng, &leaves, 3)).collect()
}

/// The seed the nightly draws its new shapes from: `RUST2_SHAPES_SEED`, to reproduce a run,
/// else the day's UTC date as the digits `YYYYMMDD`, so each night explores new shapes.
fn day_seed() -> u64 {
	if let Some(seed) = std::env::var_os("RUST2_SHAPES_SEED") {
		let seed = seed.to_str().and_then(|s| s.parse().ok());
		return seed.expect("RUST2_SHAPES_SEED is a u64");
	}
	let secs = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.expect("the clock is past 1970")
		.as_secs();
	let (year, month, day) = civil((secs / 86_400) as i64);
	(year * 10_000 + month * 100 + day) as u64
}

/// The proleptic Gregorian date of `days` since 1970-01-01, after Howard Hinnant's
/// `civil_from_days`.
fn civil(days: i64) -> (i64, i64, i64) {
	let z = days + 719_468;
	let era = z.div_euclid(146_097);
	let doe = z.rem_euclid(146_097);
	let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
	let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
	let mp = (5 * doy + 2) / 153;
	let day = doy - (153 * mp + 2) / 5 + 1;
	let month = if mp < 10 { mp + 3 } else { mp - 9 };
	(yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// The gate's subset: each leaf alone, and each wrapper around a buffer, a
/// record field, and an object.
fn gate() -> Vec<Shape> {
	let mut shapes = leaves();
	for inner in [Shape::String, Shape::Int("i16"), Shape::Object(Box::new(Shape::U128))] {
		let boxed = || Box::new(inner.clone());
		shapes.extend([
			Shape::Option(boxed()),
			Shape::Vec(boxed()),
			Shape::Box(boxed()),
			Shape::Tuple(vec![inner.clone(), Shape::F64]),
			Shape::Record(vec![inner.clone(), Shape::Char]),
			Shape::Enum(boxed()),
		]);
	}
	shapes.push(Shape::Map(Box::new(Shape::String), Box::new(Shape::Bytes)));
	// An object record holding a record that is not Clone, a field the census refuses.
	let object = || Shape::Object(Box::new(Shape::U128));
	shapes.push(Shape::Record(vec![object(), Shape::Record(vec![Shape::Int("u8")])]));
	shapes.push(Shape::Set(Box::new(Shape::Int("u64"))));
	shapes.extend([
		Shape::HashMap(Box::new(Shape::String), Box::new(Shape::Bytes)),
		Shape::HashSet(Box::new(Shape::Int("u64"))),
		Shape::Deque(Box::new(Shape::String)),
		Shape::Deque(Box::new(Shape::Int("i16"))),
		// Bytes in a collection other than a `Vec`, a list of numbers rather than bytes.
		Shape::Deque(Box::new(Shape::Int("u8"))),
		Shape::Heap(Box::new(Shape::Int("i16"))),
		Shape::SmallVec(Box::new(Shape::String)),
		Shape::Vec(Box::new(Shape::Result(
			Box::new(Shape::String),
			Box::new(Shape::Int("i16")),
		))),
		Shape::Option(Box::new(Shape::Result(
			Box::new(Shape::Object(Box::new(Shape::U128))),
			Box::new(Shape::String),
		))),
		Shape::Fixed(Box::new(Shape::String), 2),
		Shape::Fixed(Box::new(Shape::Int("i16")), 3),
		Shape::Option(Box::new(Shape::Option(Box::new(Shape::String)))),
		Shape::Option(Box::new(Shape::Option(Box::new(Shape::Int("i16"))))),
	]);
	shapes
}

/// The Rust source of the shapes' crate.
struct Emit {
	/// Each record, enum, and object the shapes define.
	items: String,
	/// How many it has defined, which names the next.
	defined: usize,
}

impl Emit {
	/// The Rust type of `shape`, and an expression making one from `r`, a `&mut Rng`.
	fn shape(&mut self, shape: &Shape) -> (String, String) {
		match shape {
			Shape::Bool => ("bool".into(), "r.next() % 2 == 0".into()),
			Shape::Int(int) => (int.to_string(), format!("r.int() as {int}")),
			Shape::NonZero(int) => (
				format!("std::num::NonZero<{int}>"),
				format!("std::num::NonZero::new(r.int() as {int}).unwrap_or(std::num::NonZero::<{int}>::MAX)"),
			),
			Shape::U128 => ("u128".into(), "(r.int() as u128) << 64 | r.int() as u128".into()),
			Shape::I128 => (
				"i128".into(),
				"((r.int() as u128) << 64 | r.int() as u128) as i128".into(),
			),
			Shape::F32 => ("f32".into(), "r.f32()".into()),
			Shape::F64 => ("f64".into(), "r.f64()".into()),
			Shape::Char => ("char".into(), "r.char()".into()),
			Shape::String => ("String".into(), "r.string()".into()),
			Shape::Bytes => ("Vec<u8>".into(), "r.bytes()".into()),
			Shape::Buf => ("bytes::Bytes".into(), "bytes::Bytes::from(r.bytes())".into()),
			Shape::Duration => ("std::time::Duration".into(), "r.duration()".into()),
			Shape::Array(n) => (format!("[u8; {n}]"), "std::array::from_fn(|_| r.next() as u8)".into()),
			Shape::PathBuf => ("std::path::PathBuf".into(), "r.path()".into()),
			Shape::SocketAddr(family) | Shape::IpAddr(family) => {
				(format!("std::net::{family}"), format!("r.{}()", family.to_lowercase()))
			}
			Shape::Range(int) => (
				format!("std::ops::Range<{int}>"),
				format!("(r.int() as {int})..(r.int() as {int})"),
			),
			Shape::Bound(int) => (
				format!("std::ops::Bound<{int}>"),
				format!(
					"match r.below(3) {{ 0 => std::ops::Bound::Included(r.int() as {int}), 1 => std::ops::Bound::Excluded(r.int() as {int}), _ => std::ops::Bound::Unbounded }}"
				),
			),
			Shape::Json => ("serde_json::Value".into(), "r.json(2)".into()),
			Shape::JsonMap => (
				"serde_json::Map<String, serde_json::Value>".into(),
				"(0..r.below(3)).map(|_| (r.string(), r.json(1))).collect()".into(),
			),
			Shape::Url => ("url::Url".into(), "r.url()".into()),
			Shape::Option(inner) => {
				let (ty, make) = self.shape(inner);
				(
					format!("Option<{ty}>"),
					format!("match r.below(4) {{ 0 => None, _ => Some({make}) }}"),
				)
			}
			Shape::Vec(inner) => {
				let (ty, make) = self.shape(inner);
				(
					format!("Vec<{ty}>"),
					format!("(0..r.below(4)).map(|_| {make}).collect()"),
				)
			}
			Shape::Set(inner) => {
				let (ty, make) = self.shape(inner);
				(
					format!("std::collections::BTreeSet<{ty}>"),
					format!("(0..r.below(4)).map(|_| {make}).collect()"),
				)
			}
			Shape::Map(key, value) => {
				let (key, make_key) = self.shape(key);
				let (value, make_value) = self.shape(value);
				(
					format!("std::collections::BTreeMap<{key}, {value}>"),
					format!("(0..r.below(4)).map(|_| ({make_key}, {make_value})).collect()"),
				)
			}
			Shape::HashSet(inner) => {
				let (ty, make) = self.shape(inner);
				(
					format!("std::collections::HashSet<{ty}>"),
					format!("(0..r.below(4)).map(|_| {make}).collect()"),
				)
			}
			Shape::HashMap(key, value) => {
				let (key, make_key) = self.shape(key);
				let (value, make_value) = self.shape(value);
				(
					format!("std::collections::HashMap<{key}, {value}>"),
					format!("(0..r.below(4)).map(|_| ({make_key}, {make_value})).collect()"),
				)
			}
			Shape::Deque(inner) => {
				let (ty, make) = self.shape(inner);
				(
					format!("std::collections::VecDeque<{ty}>"),
					format!("(0..r.below(4)).map(|_| {make}).collect()"),
				)
			}
			Shape::Heap(inner) => {
				let (ty, make) = self.shape(inner);
				(
					format!("std::collections::BinaryHeap<{ty}>"),
					format!("(0..r.below(4)).map(|_| {make}).collect()"),
				)
			}
			Shape::SmallVec(inner) => {
				let (ty, make) = self.shape(inner);
				(
					format!("smallvec::SmallVec<[{ty}; 2]>"),
					format!("(0..r.below(4)).map(|_| {make}).collect()"),
				)
			}
			Shape::Result(ok, err) => {
				let (ok, make_ok) = self.shape(ok);
				let (err, make_err) = self.shape(err);
				(
					format!("Result<{ok}, {err}>"),
					format!("match r.below(2) {{ 0 => Ok({make_ok}), _ => Err({make_err}) }}"),
				)
			}
			Shape::Fixed(inner, n) => {
				let (ty, make) = self.shape(inner);
				(format!("[{ty}; {n}]"), format!("std::array::from_fn(|_| {make})"))
			}
			Shape::Box(inner) => {
				let (ty, make) = self.shape(inner);
				(format!("Box<{ty}>"), format!("Box::new({make})"))
			}
			Shape::Tuple(elements) => {
				let (types, makes): (Vec<_>, Vec<_>) = elements.iter().map(|e| self.shape(e)).unzip();
				(format!("({},)", types.join(", ")), format!("({},)", makes.join(", ")))
			}
			Shape::Record(fields) => {
				let (types, makes): (Vec<_>, Vec<_>) = fields.iter().map(|f| self.shape(f)).unzip();
				let name = self.name("Record");
				let _ = writeln!(self.items, "#[derive(Debug)]\npub struct {name} {{");
				for (i, ty) in types.iter().enumerate() {
					let _ = writeln!(self.items, "\tpub f{i}: {ty},");
				}
				let _ = writeln!(self.items, "}}\n");
				let fed: String = (0..types.len()).map(|i| format!(" self.f{i}.feed(h);")).collect();
				let _ = writeln!(
					self.items,
					"impl Feed for {name} {{\n\tfn feed(&self, h: &mut Fnv) {{\n\t\th.put(\"{name}{{\");{fed}\n\t\th.put(\"}}\");\n\t}}\n}}\n"
				);
				let fields: Vec<String> = makes.iter().enumerate().map(|(i, m)| format!("f{i}: {m}")).collect();
				(name.clone(), format!("{name} {{ {} }}", fields.join(", ")))
			}
			Shape::Enum(inner) => {
				let (ty, make) = self.shape(inner);
				let name = self.name("Enum");
				let _ = writeln!(
					self.items,
					"#[derive(Debug)]\npub enum {name} {{\n\tUnit,\n\tTuple({ty}),\n\tStruct {{ value: {ty} }},\n}}\n\n\
					impl Feed for {name} {{\n\tfn feed(&self, h: &mut Fnv) {{\n\t\tmatch self {{\n\t\t\tSelf::Unit => h.put(\"Unit;\"),\n\
					\t\t\tSelf::Tuple(v) => {{\n\t\t\t\th.put(\"Tuple(\");\n\t\t\t\tv.feed(h);\n\t\t\t\th.put(\")\");\n\t\t\t}}\n\
					\t\t\tSelf::Struct {{ value }} => {{\n\t\t\t\th.put(\"Struct{{\");\n\t\t\t\tvalue.feed(h);\n\t\t\t\th.put(\"}}\");\n\t\t\t}}\n\
					\t\t}}\n\t}}\n}}\n"
				);
				(
					name.clone(),
					format!(
						"match r.below(3) {{ 0 => {name}::Unit, 1 => {name}::Tuple({make}), _ => {name}::Struct {{ value: {make} }} }}"
					),
				)
			}
			Shape::Object(inner) => {
				let (ty, make) = self.shape(inner);
				let name = self.name("Object");
				let _ = writeln!(
					self.items,
					"#[derive(Debug)]\npub struct {name}({ty});\n\n\
					impl Feed for {name} {{\n\tfn feed(&self, h: &mut Fnv) {{\n\t\th.put(\"{name}(\");\n\t\tself.0.feed(h);\n\t\th.put(\")\");\n\t}}\n}}\n"
				);
				(name.clone(), format!("{name}({make})"))
			}
		}
	}

	fn name(&mut self, kind: &str) -> String {
		self.defined += 1;
		format!("{kind}{}", self.defined)
	}
}

/// The borrowed form `digest_N` takes of a value of `ty`.
fn borrowed(shape: &Shape, ty: &str) -> String {
	match shape {
		Shape::String => "&str".into(),
		Shape::Bytes => "&[u8]".into(),
		Shape::PathBuf => "&std::path::Path".into(),
		Shape::Vec(_) => format!("&[{}]", &ty[4..ty.len() - 1]),
		_ => format!("&{ty}"),
	}
}

/// What `make_N` draws values from, and `digest`, which every `digest_N` calls.
const RUNTIME: &str = r#"
/// splitmix64, with edge values drawn often.
struct Rng(u64);

impl Rng {
	fn new(seed: u64) -> Self {
		Rng(seed)
	}

	fn next(&mut self) -> u64 {
		self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
		let mut z = self.0;
		z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
		z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
		z ^ (z >> 31)
	}

	fn below(&mut self, n: u64) -> u64 {
		self.next() % n
	}

	/// Bits for an integer of any width, each edge of every width among them.
	fn int(&mut self) -> u64 {
		match self.below(8) {
			0 => 0,
			1 => u64::MAX,
			// The sign bit of a width, and the most a signed one holds.
			2 => 1 << ((8 << self.below(4)) - 1),
			3 => (1 << ((8 << self.below(4)) - 1)) - 1,
			_ => self.next(),
		}
	}

	/// Any bits, a NaN's payload and sign among them: a signaling NaN, which a load that
	/// quiets it would change, and a quiet one. The gate's seed 1 draws the first, and the
	/// other seed `swap`, `pair`, and `held` make of 0xdead_beef the second.
	fn f32(&mut self) -> f32 {
		let (class, bits) = (self.below(4), self.next() as u32);
		match class {
			1 => f32::from_bits(bits & 1 << 31 | 0x7f80_0000 | (1 + bits % 0x3f_ffff)),
			2 => f32::from_bits(bits | 0x7fc0_0000),
			_ => f32::from_bits(self.int() as u32),
		}
	}

	fn f64(&mut self) -> f64 {
		let (class, bits) = (self.below(4), self.next());
		match class {
			1 => f64::from_bits(bits & 1 << 63 | 0x7ff0_0000_0000_0000 | (1 + bits % 0x7_ffff_ffff_ffff)),
			2 => f64::from_bits(bits | 0x7ff8_0000_0000_0000),
			_ => f64::from_bits(self.int()),
		}
	}

	fn char(&mut self) -> char {
		char::from_u32(self.next() as u32 % 0x11_0000).unwrap_or('\u{10ffff}')
	}

	fn string(&mut self) -> String {
		const PARTS: [&str; 6] = ["a", "é", "😀", "\0", "Z", "語"];
		(0..self.below(5)).map(|_| PARTS[self.below(6) as usize]).collect()
	}

	fn bytes(&mut self) -> Vec<u8> {
		(0..self.below(6)).map(|_| self.next() as u8).collect()
	}

	/// Any, the longest and those past what a nanosecond or millisecond `i64` holds
	/// among them.
	fn duration(&mut self) -> std::time::Duration {
		let nanos = match self.below(4) {
			0 => 0,
			1 => 999_999_999,
			_ => (self.next() % 1_000_000_000) as u32,
		};
		std::time::Duration::new(self.int(), nanos)
	}

	/// Text, or on Unix bytes that are not UTF-8, as a path there may hold.
	fn path(&mut self) -> std::path::PathBuf {
		#[cfg(unix)]
		if self.below(3) == 0 {
			use std::os::unix::ffi::OsStringExt;
			let mut bytes = self.string().into_bytes();
			bytes.push(0x80 | self.next() as u8 & 0x3f);
			return std::ffi::OsString::from_vec(bytes).into();
		}
		self.string().into()
	}

	fn socketaddrv4(&mut self) -> std::net::SocketAddrV4 {
		std::net::SocketAddrV4::new(self.ipv4addr(), self.next() as u16)
	}

	fn socketaddrv6(&mut self) -> std::net::SocketAddrV6 {
		std::net::SocketAddrV6::new(self.ipv6addr(), self.next() as u16, self.next() as u32, self.next() as u32)
	}

	fn ipv4addr(&mut self) -> std::net::Ipv4Addr {
		(self.next() as u32).into()
	}

	fn ipv6addr(&mut self) -> std::net::Ipv6Addr {
		((self.next() as u128) << 64 | self.next() as u128).into()
	}

	fn ipaddr(&mut self) -> std::net::IpAddr {
		match self.below(2) {
			0 => self.ipv4addr().into(),
			_ => self.ipv6addr().into(),
		}
	}

	fn socketaddr(&mut self) -> std::net::SocketAddr {
		match self.below(2) {
			0 => self.socketaddrv4().into(),
			_ => self.socketaddrv6().into(),
		}
	}

	fn json(&mut self, depth: u32) -> serde_json::Value {
		match self.below(if depth == 0 { 4 } else { 6 }) {
			0 => serde_json::Value::Null,
			1 => (self.next() % 2 == 0).into(),
			2 => (self.int() as i64).into(),
			3 => self.string().into(),
			4 => (0..self.below(3)).map(|_| self.json(depth - 1)).collect(),
			_ => (0..self.below(3)).map(|_| (self.string(), self.json(depth - 1))).collect(),
		}
	}

	fn url(&mut self) -> url::Url {
		let text = format!("https://h{}.test:{}/p/{}?q={}", self.below(100), self.next() as u16, self.below(10), self.next());
		url::Url::parse(&text).unwrap()
	}
}

/// FNV-1a of what a value feeds it.
struct Fnv(u64);

impl Fnv {
	fn put(&mut self, text: &str) {
		for b in text.bytes() {
			self.0 = (self.0 ^ b as u64).wrapping_mul(0x100_0000_01b3);
		}
	}
}

impl std::fmt::Write for Fnv {
	fn write_str(&mut self, text: &str) -> std::fmt::Result {
		self.put(text);
		Ok(())
	}
}

/// Every bit of a value: `Debug`'s, but a float's bits, since `Debug` prints any NaN alike.
trait Feed {
	fn feed(&self, h: &mut Fnv);
}

macro_rules! debug {
	($($ty:ty),*) => {$(
		impl Feed for $ty {
			fn feed(&self, h: &mut Fnv) {
				use std::fmt::Write;
				let _ = write!(h, "{self:?};");
			}
		}
	)*};
}

debug!(
	bool, u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, u128, i128, char, str, String,
	std::num::NonZero<u128>, std::num::NonZero<i128>,
	std::num::NonZero<u8>, std::num::NonZero<u16>, std::num::NonZero<u32>, std::num::NonZero<u64>,
	std::num::NonZero<usize>, std::num::NonZero<i8>, std::num::NonZero<i16>, std::num::NonZero<i32>,
	std::num::NonZero<i64>, std::num::NonZero<isize>, bytes::Bytes, std::time::Duration, std::path::Path,
	std::path::PathBuf, std::net::SocketAddr, std::net::SocketAddrV4, std::net::SocketAddrV6, std::net::IpAddr,
	std::net::Ipv4Addr, std::net::Ipv6Addr, std::ops::Range<u32>, std::ops::Range<i64>, std::ops::Bound<u8>,
	std::ops::Bound<isize>, serde_json::Value, serde_json::Map<String, serde_json::Value>, url::Url
);

impl Feed for f32 {
	fn feed(&self, h: &mut Fnv) {
		use std::fmt::Write;
		let _ = write!(h, "f32 {:#x};", self.to_bits());
	}
}

impl Feed for f64 {
	fn feed(&self, h: &mut Fnv) {
		use std::fmt::Write;
		let _ = write!(h, "f64 {:#x};", self.to_bits());
	}
}

impl<T: Feed + ?Sized> Feed for &T {
	fn feed(&self, h: &mut Fnv) {
		(**self).feed(h);
	}
}

impl<T: Feed + ?Sized> Feed for Box<T> {
	fn feed(&self, h: &mut Fnv) {
		(**self).feed(h);
	}
}

impl<T: Feed> Feed for Option<T> {
	fn feed(&self, h: &mut Fnv) {
		match self {
			None => h.put("None;"),
			Some(v) => {
				h.put("Some(");
				v.feed(h);
				h.put(")");
			}
		}
	}
}

/// The items of a list, between `open` and `]`.
fn feed_all<'a, T: Feed + 'a>(h: &mut Fnv, open: &str, items: impl IntoIterator<Item = &'a T>) {
	h.put(open);
	for item in items {
		item.feed(h);
	}
	h.put("]");
}

impl<T: Feed> Feed for [T] {
	fn feed(&self, h: &mut Fnv) {
		feed_all(h, "[", self);
	}
}

impl<T: Feed> Feed for Vec<T> {
	fn feed(&self, h: &mut Fnv) {
		feed_all(h, "[", self);
	}
}

impl<T: Feed, const N: usize> Feed for [T; N] {
	fn feed(&self, h: &mut Fnv) {
		feed_all(h, "[", self);
	}
}

impl<T: Feed> Feed for std::collections::BTreeSet<T> {
	fn feed(&self, h: &mut Fnv) {
		feed_all(h, "{", self);
	}
}

/// The digests of a collection's items, in order, between `open` and `}`: its order is no
/// part of its value, as a hash collection's or a heap's is not.
fn feed_unordered<'a, T: Feed + 'a>(h: &mut Fnv, open: &str, items: impl IntoIterator<Item = &'a T>) {
	use std::fmt::Write;
	let mut digests: Vec<u64> = items.into_iter().map(|item| digest(item)).collect();
	digests.sort_unstable();
	h.put(open);
	for d in digests {
		let _ = write!(h, "{d:x};");
	}
	h.put("}");
}

impl<T: Feed> Feed for std::collections::HashSet<T> {
	fn feed(&self, h: &mut Fnv) {
		feed_unordered(h, "{", self);
	}
}

impl<K: Feed, V: Feed> Feed for std::collections::HashMap<K, V> {
	fn feed(&self, h: &mut Fnv) {
		let pairs: Vec<(&K, &V)> = self.iter().collect();
		feed_unordered(h, "{", &pairs);
	}
}

impl<T: Feed> Feed for std::collections::BinaryHeap<T> {
	fn feed(&self, h: &mut Fnv) {
		feed_unordered(h, "{", self);
	}
}

impl<T: Feed> Feed for std::collections::VecDeque<T> {
	fn feed(&self, h: &mut Fnv) {
		feed_all(h, "[", self);
	}
}

impl<T: Feed, const N: usize> Feed for smallvec::SmallVec<[T; N]> {
	fn feed(&self, h: &mut Fnv) {
		feed_all(h, "[", self.iter());
	}
}

impl<T: Feed, E: Feed> Feed for Result<T, E> {
	fn feed(&self, h: &mut Fnv) {
		match self {
			Ok(v) => {
				h.put("Ok(");
				v.feed(h);
				h.put(")");
			}
			Err(e) => {
				h.put("Err(");
				e.feed(h);
				h.put(")");
			}
		}
	}
}

impl<K: Feed, V: Feed> Feed for std::collections::BTreeMap<K, V> {
	fn feed(&self, h: &mut Fnv) {
		h.put("{");
		for (k, v) in self {
			k.feed(h);
			v.feed(h);
		}
		h.put("}");
	}
}

macro_rules! tuple {
	($($t:ident $i:tt),*) => {
		impl<$($t: Feed),*> Feed for ($($t,)*) {
			fn feed(&self, h: &mut Fnv) {
				h.put("(");
				$(self.$i.feed(h);)*
				h.put(")");
			}
		}
	};
}

tuple!(A 0);
tuple!(A 0, B 1);
tuple!(A 0, B 1, C 2);

/// FNV-1a of every bit of `value`.
fn digest<T: Feed + ?Sized>(value: &T) -> u64 {
	let mut h = Fnv(0xcbf2_9ce4_8422_2325);
	value.feed(&mut h);
	h.0
}
"#;

/// What each shape `N` exports, which the census may refuse one by one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Item {
	Make,
	Echo,
	Digest,
	/// `lent_N(seed, f)`: calls `f` with the made value, by value.
	Lent,
	/// `peek_N(seed, f)`: calls `f` with the made value, borrowed as `digest_N` takes it.
	Peek,
	/// `made_N(seed, f)`: digests what `f` returns for the seed.
	Made,
	/// `later_N(v)`: a future of `v`.
	Later,
	/// `try_N(seed)`: the made value, `Ok` for an even seed and `Err` for an odd one.
	Try,
	/// `swap_N(&mut v, seed)`: the digest of `v`, which it replaces with the seed's value.
	Swap,
	/// `pair_N(a, seed, &b)`: a digest of all three.
	Pair,
	/// `maybe_N(v)`: the digest of an `Option` of a borrow.
	Maybe,
	/// `HolderN`: an object of the value, and its methods by each receiver.
	Holder,
	/// `sink_N(seed, s)`: the digest of what the foreign `SinkN::echo` returns of the
	/// made value.
	Sink,
}

impl Item {
	/// The paths the census names it by, any of which it may refuse.
	fn paths(self, n: usize) -> Vec<String> {
		let function = |name: &str| vec![format!("{name}_{n}")];
		match self {
			Item::Make => function("make"),
			Item::Echo => function("echo"),
			Item::Digest => function("digest"),
			Item::Lent => function("lent"),
			Item::Peek => function("peek"),
			Item::Made => function("made"),
			Item::Later => function("later"),
			Item::Try => function("try"),
			Item::Swap => function("swap"),
			Item::Pair => function("pair"),
			Item::Maybe => function("maybe"),
			Item::Holder => ["", "::new", "::digest", "::swap", "::into_inner"]
				.map(|method| format!("Holder{n}{method}"))
				.into(),
			Item::Sink => vec![format!("Sink{n}"), format!("sink_{n}")],
		}
	}

	/// The function's name, or the type's.
	fn name(self, n: usize) -> String {
		self.paths(n).swap_remove(0)
	}

	/// The Rust source of its items for shape `n` of type `ty`, which `digest_N` borrows
	/// as `lent`.
	fn source(self, n: usize, ty: &str, lent: &str, make: &str) -> String {
		match self {
			Item::Make => {
				format!("pub fn make_{n}(seed: u64) -> {ty} {{\n\tlet r = &mut Rng::new(seed);\n\t{make}\n}}\n")
			}
			Item::Echo => format!("pub fn echo_{n}(v: {ty}) -> {ty} {{\n\tv\n}}\n"),
			Item::Digest => format!("pub fn digest_{n}(v: {lent}) -> u64 {{\n\tdigest(&v)\n}}\n"),
			Item::Lent => {
				format!("pub fn lent_{n}(seed: u64, f: impl FnOnce({ty}) -> u64) -> u64 {{\n\tf(make_{n}(seed))\n}}\n")
			}
			Item::Peek => format!(
				"pub fn peek_{n}(seed: u64, f: impl FnOnce({lent}) -> u64) -> u64 {{\n\tf(&make_{n}(seed))\n}}\n"
			),
			Item::Made => {
				format!("pub fn made_{n}(seed: u64, f: impl FnOnce(u64) -> {ty}) -> u64 {{\n\tdigest(&f(seed))\n}}\n")
			}
			Item::Later => format!("pub async fn later_{n}(v: {ty}) -> {ty} {{\n\tv\n}}\n"),
			Item::Try => format!(
				"pub fn try_{n}(seed: u64) -> Result<{ty}, {ty}> {{\n\tlet v = make_{n}(seed);\n\tif seed % 2 == 0 {{ Ok(v) }} else {{ Err(v) }}\n}}\n"
			),
			Item::Swap => format!(
				"pub fn swap_{n}(v: &mut {ty}, seed: u64) -> u64 {{\n\tlet d = digest(&*v);\n\t*v = make_{n}(seed);\n\td\n}}\n"
			),
			Item::Pair => format!(
				"pub fn pair_{n}(a: {ty}, seed: u64, b: {lent}) -> u64 {{\n\tdigest(&(digest(&a), seed, digest(&b)))\n}}\n"
			),
			Item::Maybe => format!("pub fn maybe_{n}(v: Option<{lent}>) -> u64 {{\n\tdigest(&v)\n}}\n"),
			Item::Holder => format!(
				"pub struct Holder{n}({ty});\n\n\
				impl Holder{n} {{\n\
				\tpub fn new(v: {ty}) -> Self {{\n\t\tSelf(v)\n\t}}\n\n\
				\tpub fn digest(&self) -> u64 {{\n\t\tdigest(&self.0)\n\t}}\n\n\
				\tpub fn swap(&mut self, v: {ty}) -> {ty} {{\n\t\tstd::mem::replace(&mut self.0, v)\n\t}}\n\n\
				\tpub fn into_inner(self) -> {ty} {{\n\t\tself.0\n\t}}\n\
				}}\n"
			),
			Item::Sink => format!(
				"pub trait Sink{n}: Send + Sync {{\n\tfn echo(&self, v: {ty}) -> {ty};\n}}\n\n\
				pub fn sink_{n}(seed: u64, s: impl Sink{n}) -> u64 {{\n\tdigest(&s.echo(make_{n}(seed)))\n}}\n"
			),
		}
	}
}

/// What a line of the script calls, each the item it is named after, of its shape and seed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
enum Kind {
	/// `digest_N(echo_N(make_N(seed)))`
	Echo,
	/// `lent_N(seed, digest_N)`
	Lent,
	/// `peek_N(seed, digest_N)`
	Peek,
	/// `made_N(seed, make_N)`
	Made,
	/// `digest_N(await later_N(make_N(seed)))`
	Later,
	/// `try_N(seed)`, printing `ok` or `err` and the digest of its value.
	Try,
	/// `swap_N(&mut v, seed ^ 1)` of `v = make_N(seed)`, printing what it returns and
	/// `digest_N(v)` after.
	Swap,
	/// `pair_N(make_N(seed), seed, make_N(seed ^ 1))`
	Pair,
	/// `maybe_N(make_N(seed))` for an odd seed, else `maybe_N(None)`.
	Maybe,
	/// `HolderN::new(make_N(seed))`, `swap(make_N(seed ^ 1))`, printing the digests of
	/// what that returns, of `digest()`, and of `into_inner()`.
	Held,
	/// `sink_N(seed, s)` of an `s` whose `echo` returns what it takes, printing `echoed` in a
	/// foreign driver so its line shows the callback ran.
	Sink,
}

impl Kind {
	/// What the shape must export for the line, besides `make_N` and `digest_N`.
	fn item(self) -> Item {
		match self {
			Kind::Echo => Item::Echo,
			Kind::Lent => Item::Lent,
			Kind::Peek => Item::Peek,
			Kind::Made => Item::Made,
			Kind::Later => Item::Later,
			Kind::Try => Item::Try,
			Kind::Swap => Item::Swap,
			Kind::Pair => Item::Pair,
			Kind::Maybe => Item::Maybe,
			Kind::Held => Item::Holder,
			Kind::Sink => Item::Sink,
		}
	}
}

/// Every [`Kind`], in the order a shape's lines run.
const KINDS: [Kind; 11] = [
	Kind::Echo,
	Kind::Lent,
	Kind::Peek,
	Kind::Made,
	Kind::Later,
	Kind::Try,
	Kind::Swap,
	Kind::Pair,
	Kind::Maybe,
	Kind::Held,
	Kind::Sink,
];

/// Every [`Item`], in the order the crate declares them.
const ITEMS: [Item; 13] = [
	Item::Make,
	Item::Echo,
	Item::Digest,
	Item::Lent,
	Item::Peek,
	Item::Made,
	Item::Later,
	Item::Try,
	Item::Swap,
	Item::Pair,
	Item::Maybe,
	Item::Holder,
	Item::Sink,
];

/// A line of the script each driver runs, printing `kind n seed value`.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
struct Call {
	kind: Kind,
	/// Its shape's `N`.
	n: usize,
	seed: u64,
}

impl Call {
	fn label(self) -> String {
		let kind = format!("{:?}", self.kind).to_lowercase();
		format!("{kind} {} {}", self.n, self.seed)
	}

	/// The other seed, which `swap`, `pair`, and `held` make a second value from.
	fn other(self) -> u64 {
		self.seed ^ 1
	}
}

/// The seeds each shape is made from: even, which `try_N` returns `Ok` for, and odd.
const SEEDS: [u64; 3] = [0, 1, 0xdead_beef];

/// The shapes' crate, as the census left it: which shapes export, and the script.
#[derive(serde::Serialize, serde::Deserialize)]
struct Crate {
	dir: PathBuf,
	/// The seed the shapes past the fixed set are drawn from, if any.
	drawn: Option<u64>,
	/// Each shape's Rust type, by `N`.
	types: Vec<String>,
	calls: Vec<Call>,
	/// The digests the script prints natively.
	transcript: String,
}

/// Write the crate of `shapes` named `name` in the scratch directory, ask the exporter what
/// exports, and run its script natively.
fn emit(name: &str, shapes: &[Shape], drawn: Option<u64>) -> Crate {
	let dir = scratch().join(name);
	let mut emit = Emit {
		items: String::new(),
		defined: 0,
	};
	let mut functions = String::new();
	let mut types = Vec::new();
	let mut lents = Vec::new();
	for (n, shape) in shapes.iter().enumerate() {
		let (ty, make) = emit.shape(shape);
		let lent = borrowed(shape, &ty);
		for item in ITEMS {
			let _ = writeln!(functions, "{}", item.source(n, &ty, &lent, &make));
		}
		types.push(ty);
		lents.push(lent);
	}
	let lib = format!(
		"//! Generated by `tests/fixtures/shapes.rs`: each shape's items.\n\
		#![allow(clippy::all, dead_code, reason = \"generated\")]\n{RUNTIME}\n{}{functions}",
		emit.items
	);
	let manifest = format!(
		"[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n\
		[dependencies]\nbytes = \"1\"\nserde_json = \"1\"\nsmallvec = \"1\"\nurl = \"2\"\n\n[workspace]\n"
	);
	// The api fixture's versions, resolved offline.
	let lock = super::workspace_dir().join("Cargo.lock");
	// The census reads every item from a crate of its own, so the crate's own source is
	// written only when what it keeps changes, and cargo finds its builds fresh.
	let all = scratch().join(format!("{name}-census"));
	super::write_all(&all, &[("Cargo.toml", &manifest), ("src/lib.rs", &lib)]);
	super::step::copy(&lock, &all.join("Cargo.lock"));

	// What the census refuses, the crate leaves out, as the export would fail on it.
	let refused = refused(&all, name);
	let exported = |item: Item, n: usize| item.paths(n).iter().all(|path| !refused.absent.contains(path));
	let mut kept = lib;
	for path in &refused.refused {
		kept = cfg_out(&kept, path);
		// sink_N names no shape, so the census leaves it out with its trait rather than
		// refusing it, yet it calls make_N.
		if let Some(n) = path.strip_prefix("make_")
			&& let sink = format!("sink_{n}")
			&& !refused.refused.contains(&sink)
		{
			kept = cfg_out(&kept, &sink);
		}
	}
	super::write_all(&dir, &[("Cargo.toml", &manifest), ("src/lib.rs", &kept)]);
	super::step::copy(&lock, &dir.join("Cargo.lock"));

	let mut calls = Vec::new();
	for n in 0..shapes.len() {
		if ![Item::Make, Item::Digest].iter().all(|item| exported(*item, n)) {
			continue;
		}
		for seed in SEEDS {
			for kind in KINDS {
				if exported(kind.item(), n) {
					calls.push(Call { kind, n, seed });
				}
			}
		}
	}

	let mut sinks = String::new();
	let lines = by_shape(&calls, |call| {
		let Call { n, seed, .. } = call;
		let other = call.other();
		let value = match call.kind {
			Kind::Echo => format!("digest_{n}(&echo_{n}(make_{n}({seed})))"),
			Kind::Lent => format!("lent_{n}({seed}, |v| digest_{n}(&v))"),
			Kind::Peek => format!("peek_{n}({seed}, digest_{n})"),
			Kind::Made => format!("made_{n}({seed}, make_{n})"),
			Kind::Later => format!("digest_{n}(&later(later_{n}(make_{n}({seed}))))"),
			Kind::Try => format!(
				"match try_{n}({seed}) {{ Ok(v) => format!(\"ok {{}}\", digest_{n}(&v)), Err(e) => format!(\"err {{}}\", digest_{n}(&e)) }}"
			),
			Kind::Swap => format!(
				"{{ let mut v = make_{n}({seed}); let d = swap_{n}(&mut v, {other}); format!(\"{{d}} {{}}\", digest_{n}(&v)) }}"
			),
			Kind::Pair => format!("pair_{n}(make_{n}({seed}), {seed}, &make_{n}({other}))"),
			Kind::Maybe => match seed % 2 {
				1 => format!("maybe_{n}(Some::<{}>(&make_{n}({seed})))", lents[n]),
				_ => format!("maybe_{n}(None)"),
			},
			Kind::Held => format!(
				"{{ let mut h = Holder{n}::new(make_{n}({seed})); let old = h.swap(make_{n}({other})); \
				format!(\"{{}} {{}} {{}}\", digest_{n}(&old), h.digest(), digest_{n}(&h.into_inner())) }}"
			),
			Kind::Sink => {
				if seed == SEEDS[0] {
					let _ = writeln!(
						sinks,
						"struct Echo{n};\n\nimpl Sink{n} for Echo{n} {{\n\tfn echo(&self, v: {ty}) -> {ty} {{\n\t\tv\n\t}}\n}}\n",
						ty = types[n]
					);
				}
				format!("sink_{n}({seed}, Echo{n})")
			}
		};
		format!("\tprintln!(\"{} {{}}\", {value});", call.label())
	});
	// Each shape's calls in a function of its own, past whose locals wasm's limit no
	// function grows.
	let mut script = format!("//! The shapes' script, run natively.\n\nuse {name}::*;\n{NATIVE}");
	for (n, _) in &lines {
		let _ = writeln!(script, "\tshape_{n}();");
	}
	script.push_str("}\n\n");
	for (n, lines) in &lines {
		let _ = writeln!(script, "fn shape_{n}() {{\n{lines}}}\n");
	}
	script.push_str(&sinks);
	super::write_all(&dir, &[("examples/transcript.rs", &script)]);
	// Apart from the exporter's build, which cleans the crate each time.
	let transcript = run(cargo()
		.args(["run", "--quiet", "--example", "transcript"])
		.env("CARGO_TARGET_DIR", dir.join("native"))
		.current_dir(&dir));
	Crate {
		dir,
		drawn,
		types,
		calls,
		transcript: String::from_utf8_lossy(&transcript.stdout).into_owned(),
	}
}

/// The native script's head: `later` polls a future that is ready at once.
const NATIVE: &str = "
fn later<T>(f: impl Future<Output = T>) -> T {
	match std::pin::pin!(f).poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
		std::task::Poll::Ready(v) => v,
		std::task::Poll::Pending => unreachable!(),
	}
}

fn main() {
";

/// What the census of the crate `name` in `dir` says does not export: what it refuses, Swift's
/// refusals included, and what leaves itself out. Replayed while the crate is unchanged.
fn refused(dir: &Path, name: &str) -> Refused {
	let census = dir.join("census");
	let reads = super::package_reads(dir);
	let reads: Vec<&Path> = reads.iter().map(PathBuf::as_path).collect();
	Step {
		stamp: &step::stamp(&census),
		reads: &reads,
		writes: &[&census],
	}
	.run(
		super::rust2_ffi()
			.arg("--manifest-path")
			.arg(dir.join("Cargo.toml"))
			.arg("--census")
			.arg(&census)
			.env("CARGO_TARGET_DIR", dir.join("build")),
	);
	let report = std::fs::read_to_string(census.join(format!("{name}.md"))).unwrap();
	let mut unexpected = Vec::new();
	// `checked` sections fail on a construct BY_DESIGN does not name; what C can never hold
	// follows from what else is left out.
	let mut section = |heading: &str, checked: bool| -> Vec<String> {
		let Some((_, list)) = report.split_once(heading) else {
			return Vec::new();
		};
		let mut paths = Vec::new();
		for line in (list.lines().skip(1)).take_while(|line| !line.starts_with("## ")) {
			let Some((_, rest)) = line.split_once('`') else {
				continue;
			};
			let (path, rest) = rest.split_once('`').unwrap();
			let (_, reasons) = rest.split_once(": ").unwrap();
			if checked
				&& constructs(reasons)
					.iter()
					.any(|construct| !BY_DESIGN.contains(construct))
			{
				unexpected.push(line.to_string());
			}
			paths.push(path.to_string());
		}
		paths
	};
	let mut refused = section("## Refused items", true);
	refused.sort();
	refused.dedup();
	// The traits C cannot implement, and what C can never hold, leave themselves out.
	let mut absent = refused.clone();
	absent.extend(section("## Traits left out, since C cannot implement them", true));
	absent.extend(section("## What C can never hold, left out", false));
	assert!(
		unexpected.is_empty(),
		"the census refuses a shape's items for a construct BY_DESIGN does not name:\n{}",
		unexpected.join("\n")
	);
	Refused { refused, absent }
}

/// The constructs the census refuses a shape's items for by design: positions a binding
/// cannot spell for some values. Any other refusal fails the test, so a value type the
/// exporter stops taking fails here rather than leaving out every shape that holds it.
const BY_DESIGN: &[&str] = &[
	// A closure crosses only primitives, strings, and objects; lent_N and made_N.
	"closure signature",
	// A foreign trait's methods likewise; SinkN.
	"callback signature",
	// A borrow of an object inside an Option, Box, or collection, which would move it
	// out of the caller's handle; digest_N and its kin of such shapes.
	"reference to a handle inside a value",
	// An optional borrow of an option, which C would lend as a null; maybe_N of an Option of
	// an Option shape.
	"nested Option of a reference",
	// A borrowed return crosses as a clone; a record field holding a record not Clone.
	"borrowed return that is not Clone",
	// Swift.Error must be copyable; try_N of an object shape.
	"error holding an object Swift cannot copy",
];

/// The constructs of a census line's reasons, `construct` or ``construct `detail` ``,
/// joined by `; `, where a detail such as `[u8; 16]` may hold `; ` itself.
fn constructs(reasons: &str) -> Vec<&str> {
	let mut constructs = Vec::new();
	let mut rest = reasons;
	while !rest.is_empty() {
		let end = rest.find(['`', ';']).unwrap_or(rest.len());
		constructs.push(rest[..end].trim());
		rest = &rest[end..];
		if let Some(detail) = rest.strip_prefix('`') {
			rest = detail.split_once('`').unwrap().1;
		}
		rest = rest.strip_prefix(';').unwrap_or(rest).trim_start();
	}
	constructs
}

/// What the census of the shapes' crate says does not export.
struct Refused {
	/// The paths it refuses, which the crate leaves out, as the export would fail on them.
	refused: Vec<String>,
	/// Those, and what leaves itself out.
	absent: Vec<String>,
}

/// `lib` with the item at `path` configured out: a function or type, or a method by its
/// type's path. A record's field loses its `pub` instead, which leaves its accessors out
/// while the crate's own literals still name it.
fn cfg_out(lib: &str, path: &str) -> String {
	if let Some((ty, field)) = path.split_once("::")
		&& let Some(start) = lib.find(&format!("pub struct {ty} {{"))
	{
		let end = start + lib[start..].find("\n}").expect("a record's body ends");
		let at = (lib[start..end].find(&format!("\tpub {field}: ")))
			.unwrap_or_else(|| panic!("the census refuses `{path}`, which is no field of the crate's"));
		let at = start + at + 1;
		return format!("{}{}", &lib[..at], &lib[at + "pub ".len()..]);
	}
	let (from, name) = match path.split_once("::") {
		Some((ty, method)) => {
			let from = lib
				.find(&format!("impl {ty} "))
				.unwrap_or_else(|| panic!("the census refuses `{path}`, which is no item of the crate's"));
			(from, method)
		}
		None => (0, path),
	};
	let at = ["pub fn ", "pub async fn ", "pub struct ", "pub enum "]
		.iter()
		.filter_map(|head| {
			let rest = &lib[from..];
			[
				format!("{head}{name}("),
				format!("{head}{name} "),
				format!("{head}{name}<"),
			]
			.iter()
			.filter_map(|item| rest.find(item.as_str()))
			.min()
		})
		.min()
		.unwrap_or_else(|| panic!("the census refuses `{path}`, which is no item of the crate's"));
	let at = from + at;
	format!("{}#[cfg(any())]\n{}", &lib[..at], &lib[at..])
}

/// Each variant of the IR's `Type`, from its source.
fn ir_variants() -> Vec<String> {
	let ir = std::fs::read_to_string(manifest_dir().join("ir").join("src").join("ir.rs")).unwrap();
	// The declaration whatever its visibility, which only the crate needs.
	let body = ir.split_once("enum Type {").expect("ir.rs declares Type").1;
	let body = &body[..body.find("\n}").unwrap()];
	body.lines()
		.map(str::trim)
		.filter(|line| !line.starts_with("//") && !line.is_empty())
		.map(|line| line.split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string())
		.collect()
}

/// Every variant of the IR's `Type` is sampled or named as unsampled, once.
#[test]
fn ir_covered() {
	let variants = ir_variants();
	let covered: Vec<&str> = COVERED.iter().map(|(name, _)| *name).collect();
	assert_eq!(
		variants, covered,
		"COVERED in tests/fixtures/shapes.rs names each variant of the IR's Type, in order"
	);
}

/// The shapes' crate, exported and built once for each language's test.
#[derive(serde::Serialize, serde::Deserialize)]
struct Built {
	krate: Crate,
	/// The export.
	out: PathBuf,
	/// The Python module beside its extension.
	python: PathBuf,
	/// Where cargo built the static library and the shared one Kotlin and Dart load.
	lib: PathBuf,
	/// What a program linking the static library links besides, as rustc prints it.
	native: Vec<String>,
	/// The web binding's module and native transcript, built for the web test alone.
	#[serde(skip)]
	web: std::sync::OnceLock<(PathBuf, String)>,
}

/// Emit, census, export, and build the crate of `shapes` named `name`, those past the fixed
/// set drawn from the seed `drawn`, if any.
fn build(name: &str, shapes: &[Shape], drawn: Option<u64>) -> Built {
	let krate = emit(name, shapes, drawn);
	let out = krate.dir.join("out");
	super::package_exported(
		super::rust2_ffi()
			.arg("--manifest-path")
			.arg(krate.dir.join("Cargo.toml"))
			.arg("--out")
			.arg(&out)
			// One binding for the targets the api fixture's serves.
			.args(
				super::binding_targets()
					.into_iter()
					.flat_map(|target| ["--target", target]),
			)
			.env("CARGO_TARGET_DIR", krate.dir.join("build")),
		&krate.dir,
		&out,
	);
	let target = krate.dir.join("glue");
	let build = |target: &Path, feature: &str| {
		run(cargo()
			.args(["build", "--quiet", "--locked", "--manifest-path"])
			.arg(out.join("Cargo.toml"))
			.arg("--target-dir")
			.arg(target)
			.args(["--features", feature])
			.env("RUSTFLAGS", "-D warnings --print=native-static-libs"))
	};
	// As the api fixture's: the CPython extension builds apart, in a target directory of its
	// own, and is copied beside a copy of the Python, as the export's directory holds only
	// what it wrote, which its stamp digests.
	let glue_python = krate.dir.join("glue-python");
	build(&glue_python, "python");
	let lib = super::shared(name);
	let python = krate.dir.join("python");
	step::copy(&glue_python.join("debug").join(&lib), &python.join(&lib));
	super::copy_python(&out, name, &python);
	let built = build(&target, "kotlin,dart");
	let native = super::native_libs(&built);
	Built {
		krate,
		out,
		python,
		lib: target.join("debug"),
		native,
		web: std::sync::OnceLock::new(),
	}
}

impl Built {
	fn name(&self) -> String {
		self.krate.dir.file_name().unwrap().to_string_lossy().into_owned()
	}

	/// The module the export's `web` feature builds for wasm32-wasip1, and what the native
	/// script prints there, run under Node's WASI: its `usize` is 32 bits, and a path there
	/// is text.
	fn web(&self) -> &(PathBuf, String) {
		self.web.get_or_init(|| {
			let name = self.name();
			let glue = self.krate.dir.join("glue-web");
			run(cargo()
				.args(["build", "--quiet", "--locked", "--manifest-path"])
				.arg(self.out.join("Cargo.toml"))
				.arg("--target-dir")
				.arg(&glue)
				.args(["--target", super::WEB, "--features", "web"])
				.env("RUSTFLAGS", "-D warnings"));
			let native = self.krate.dir.join("native-web");
			run(cargo()
				.args(["build", "--quiet", "--example", "transcript"])
				.args(["--target", super::WEB])
				.env("CARGO_TARGET_DIR", &native)
				.current_dir(&self.krate.dir));
			let wasm = native
				.join(super::WEB)
				.join("debug")
				.join("examples")
				.join("transcript.wasm");
			let transcript = run(Command::new("node")
				.args(["--no-warnings", "--input-type=module", "-e", super::WASI_MAIN])
				.arg(wasm));
			let module = glue.join(super::WEB).join("debug").join(format!("{name}.wasm"));
			(module, String::from_utf8_lossy(&transcript.stdout).into_owned())
		})
	}

	fn wasm_transcript(&self) -> &str {
		&self.web().1
	}

	fn staticlib(&self) -> PathBuf {
		let name = self.name();
		self.lib.join(match cfg!(target_env = "msvc") {
			true => format!("{name}.lib"),
			false => format!("lib{name}.a"),
		})
	}

	/// A directory of its own for `language`'s driver.
	fn dir(&self, language: &str) -> PathBuf {
		self.krate.dir.join("drivers").join(language)
	}

	/// The calls a driver runs, each with the line native Rust printed for it in `transcript`.
	fn expected<'a>(&self, transcript: &'a str) -> Vec<(Call, &'a str)> {
		let lines: Vec<&str> = transcript.lines().collect();
		assert_eq!(
			lines.len(),
			self.krate.calls.len(),
			"the native script printed a line per call"
		);
		self.krate.calls.iter().copied().zip(lines).collect()
	}

	/// Asserts `language`'s driver printed what native Rust did for each of `expected`,
	/// naming each line that differs by its shape's Rust type.
	fn check(&self, language: &str, expected: &[(Call, &str)], output: &std::process::Output) {
		let got = String::from_utf8_lossy(&output.stdout);
		let mut wrong = String::new();
		let lines: Vec<&str> = got.lines().collect();
		// A sink's foreign `echo` prints `echoed` once, before its call's line.
		let expected: Vec<(Call, &str)> = (expected.iter())
			.flat_map(|&(call, want)| {
				(call.kind == Kind::Sink)
					.then_some((call, "echoed"))
					.into_iter()
					.chain([(call, want)])
			})
			.collect();
		for (i, (call, want)) in expected.iter().enumerate() {
			let line = lines.get(i).copied().unwrap_or("<missing>");
			if line != *want {
				let _ = writeln!(wrong, "  {want} ({}), got {line}", self.krate.types[call.n]);
			}
		}
		let drawn = match self.krate.drawn {
			Some(seed) => format!("; shapes past the fixed set drawn from RUST2_SHAPES_SEED={seed}"),
			None => String::new(),
		};
		assert!(
			wrong.is_empty() && lines.len() == expected.len(),
			"{language}'s round trips differ from native Rust's in {} of {} lines, {} printed{drawn}:\n{wrong}{}",
			wrong.lines().count(),
			expected.len(),
			lines.len(),
			String::from_utf8_lossy(&output.stderr)
		);
	}
}

/// A function the C header declares: each parameter's type and name.
struct Proto {
	params: Vec<(String, String)>,
}

/// The prototype of `function` in the C header.
fn prototype(header: &str, function: &str) -> Proto {
	let declared = format!("{function}(");
	let at = header
		.match_indices(&declared)
		.map(|(at, _)| at)
		.find(|&at| header[..at].ends_with([' ', '*']))
		.unwrap_or_else(|| panic!("the header declares {function}"));
	let rest = &header[at + declared.len()..];
	let list = &rest[..rest.find(");").unwrap()];
	// Split at the commas outside a function pointer's parentheses.
	let (mut params, mut depth, mut from) = (Vec::new(), 0, 0);
	for (i, c) in list.char_indices() {
		match c {
			'(' => depth += 1,
			')' => depth -= 1,
			',' if depth == 0 => {
				params.push(&list[from..i]);
				from = i + 1;
			}
			_ => {}
		}
	}
	params.push(&list[from..]);
	let params = params
		.into_iter()
		.map(|param| {
			let param = param.trim();
			match param.find("(*") {
				// A function pointer: `R (*f)(void *data, P)`, named `f`.
				Some(at) => (
					param.to_string(),
					param[at + 2..at + 2 + param[at + 2..].find(')').unwrap()].to_string(),
				),
				None => {
					let split = param.rfind([' ', '*']).unwrap() + 1;
					(param[..split].trim().to_string(), param[split..].to_string())
				}
			}
		})
		.collect();
	Proto { params }
}

impl Proto {
	/// The type of the parameter named `name`.
	fn param(&self, name: &str) -> &str {
		&self.params.iter().find(|(_, n)| n == name).unwrap().0
	}

	/// Statements calling it with `args` that declare `var` of type `ty`: its return, or
	/// what it writes through its out pointers, a returned tuple's gathered into the struct
	/// `ty`. A poll's call must return `ready`.
	fn call(&self, function: &str, args: &[String], ty: &str, var: &str, ready: Option<&str>) -> String {
		let args = args.join(", ");
		let Some(Outs { decls, pointers, value }) = self.gather(ty, var) else {
			return format!("\t\t{ty} {var} = {function}({args}{});\n", self.tail());
		};
		let mut out = decls;
		let call = format!("{function}({args}, {pointers}{})", self.tail());
		let _ = match ready {
			Some(ready) => writeln!(out, "\t\tif ({call} != {ready}) abort();"),
			None => writeln!(out, "\t\t{call};"),
		};
		let _ = writeln!(out, "\t\t{ty} {var} = {value};");
		out
	}

	/// The out pointers it writes its output through, `out`, or `out0` on for a returned
	/// tuple's elements, declared as `var_K`, and their value as `ty`.
	fn gather(&self, ty: &str, var: &str) -> Option<Outs> {
		let is_out = |name: &str| name == "out" || name.strip_prefix("out").is_some_and(|k| k.parse::<usize>().is_ok());
		let outs: Vec<&(String, String)> = self.params.iter().filter(|(_, name)| is_out(name)).collect();
		if outs.is_empty() {
			return None;
		}
		let mut decls = String::new();
		let mut pointers = Vec::new();
		let mut values = Vec::new();
		for (k, (pointer, _)) in outs.iter().enumerate() {
			let _ = writeln!(decls, "\t\t{} {var}_{k};", pointer.strip_suffix('*').unwrap().trim());
			pointers.push(format!("&{var}_{k}"));
			values.push(format!("{var}_{k}"));
		}
		let value = match outs[0].1 == "out" {
			true => format!("{var}_0"),
			false => format!("({ty}){{{}}}", values.join(", ")),
		};
		Some(Outs {
			decls,
			pointers: pointers.join(", "),
			value,
		})
	}

	/// Whether it takes a trailing status, for a check one of its handles can fail.
	fn status(&self) -> bool {
		self.params.last().is_some_and(|(_, name)| name == "status")
	}

	/// What follows its other arguments: NULL for a status, aborting on a failed check.
	fn tail(&self) -> &'static str {
		match self.status() {
			true => ", NULL",
			false => "",
		}
	}

	/// What a function pointer parameter `(*name)` returns and takes after its data.
	fn pointer(&self, name: &str) -> (String, String) {
		let ty = self.param(name);
		let (ret, rest) = ty.split_once(&format!(" (*{name})(")).unwrap();
		let param = rest.strip_prefix("void *data, ").unwrap().strip_suffix(')').unwrap();
		(ret.to_string(), param.to_string())
	}
}

/// The type of the value an option struct `ty` holds, if `ty` is one.
fn option_value(header: &str, ty: &str) -> Option<String> {
	let body = header
		.split(&format!("typedef struct {ty} {{\n\tbool some;\n\t"))
		.nth(1)?;
	let field = body.lines().next()?;
	Some(field.strip_suffix(" value;")?.to_string())
}

/// What a C function writes its output through: the declarations of its out pointers, the
/// pointers to pass, and the value they gather.
struct Outs {
	decls: String,
	pointers: String,
	value: String,
}

/// The C driver: each call's value in a block of its own, typed by the header's prototypes.
fn c(built: &Built, calls: &[Call]) -> String {
	let name = built.name();
	let header = std::fs::read_to_string(built.out.join("include").join(format!("{name}.h"))).unwrap();
	let proto = |item: Item, n: usize| prototype(&header, &format!("{name}_{}", item.name(n)));
	let mut closures = String::new();
	let mut defined = std::collections::BTreeSet::new();
	let shapes = by_shape(calls, |call| {
		let label = call.label();
		let Call { n, seed, .. } = call;
		let make = proto(Item::Make, n);
		let digest = proto(Item::Digest, n);
		let digested = digest.param("v").to_string();
		let fname = |item: Item| format!("{name}_{}", item.name(n));
		// The digest of the value `v` holds.
		let digested_of = |v: &str| format!("{}({v}{})", fname(Item::Digest), digest.tail());
		let mut block = String::new();
		match call.kind {
			Kind::Try => {
				let tried = proto(Item::Try, n);
				let err = tried.param("err").strip_suffix('*').unwrap().trim().to_string();
				let Outs { decls, pointers, value } = tried.gather(&digested, "a").expect("try_N writes its value out");
				block += &decls;
				let _ = writeln!(
					block,
					"\t\t{err} e;\n\t\tif ({}({seed}u, {pointers}, &e)) {{\n\t\t\t{digested} v = {value};\n\
					\t\t\tprintf(\"{label} ok %\" PRIu64 \"\\n\", {});\n\t\t}} else {{\n\
					\t\t\tprintf(\"{label} err %\" PRIu64 \"\\n\", {});\n\t\t}}",
					fname(Item::Try),
					digested_of("v"),
					digested_of("e"),
				);
			}
			Kind::Swap => {
				let swap = proto(Item::Swap, n);
				block += &make.call(&fname(Item::Make), &[format!("{seed}u")], swap.param("v"), "a", None);
				let other = call.other();
				// A value is written back through `v_out`; an object's handle is borrowed.
				let after = match swap.params.iter().any(|(_, name)| name == "v_out") {
					true => {
						let ty = swap.param("v_out").strip_suffix('*').unwrap().trim().to_string();
						let _ = writeln!(
							block,
							"\t\t{ty} b;\n\t\tuint64_t d = {}(a, {other}u, &b{});",
							fname(Item::Swap),
							swap.tail()
						);
						"b"
					}
					false => {
						let _ = writeln!(
							block,
							"\t\tuint64_t d = {}(a, {other}u{});",
							fname(Item::Swap),
							swap.tail()
						);
						"a"
					}
				};
				let _ = writeln!(
					block,
					"\t\tprintf(\"{label} %\" PRIu64 \" %\" PRIu64 \"\\n\", d, {});",
					digested_of(after)
				);
			}
			Kind::Pair => {
				let pair = proto(Item::Pair, n);
				block += &make.call(&fname(Item::Make), &[format!("{seed}u")], pair.param("a"), "a", None);
				block += &make.call(
					&fname(Item::Make),
					&[format!("{}u", call.other())],
					pair.param("b"),
					"b",
					None,
				);
				let _ = writeln!(
					block,
					"\t\tprintf(\"{label} %\" PRIu64 \"\\n\", {}(a, {seed}u, b{}));",
					fname(Item::Pair),
					pair.tail()
				);
			}
			Kind::Maybe => {
				let maybe = proto(Item::Maybe, n);
				let ty = maybe.param("v").to_string();
				// An option of a value is a struct of it; of a buffer or handle, null is None.
				let option = option_value(&header, &ty);
				let v = match (seed % 2, &option) {
					(0, Some(_)) => format!("({ty}){{0}}"),
					(0, None) if ty.ends_with('*') => "NULL".into(),
					(0, None) => format!("({ty}){{0}}"),
					(_, Some(value)) => {
						block += &make.call(&fname(Item::Make), &[format!("{seed}u")], value, "a", None);
						format!("({ty}){{true, a}}")
					}
					(_, None) => {
						block += &make.call(&fname(Item::Make), &[format!("{seed}u")], &ty, "a", None);
						"a".into()
					}
				};
				let _ = writeln!(
					block,
					"\t\tprintf(\"{label} %\" PRIu64 \"\\n\", {}({v}{}));",
					fname(Item::Maybe),
					maybe.tail()
				);
			}
			Kind::Held => {
				let holder = format!("{name}_Holder{n}");
				let new = prototype(&header, &format!("{holder}_new"));
				let swap = prototype(&header, &format!("{holder}_swap"));
				let held = prototype(&header, &format!("{holder}_digest"));
				let inner = prototype(&header, &format!("{holder}_into_inner"));
				block += &make.call(&fname(Item::Make), &[format!("{seed}u")], new.param("v"), "a", None);
				block += &new.call(
					&format!("{holder}_new"),
					&["a".into()],
					&format!("{holder} *"),
					"h",
					None,
				);
				block += &make.call(
					&fname(Item::Make),
					&[format!("{}u", call.other())],
					swap.param("v"),
					"b",
					None,
				);
				block += &swap.call(
					&format!("{holder}_swap"),
					&["h".into(), "b".into()],
					&digested,
					"old",
					None,
				);
				let _ = writeln!(block, "\t\tuint64_t d = {holder}_digest(h{});", held.tail());
				block += &inner.call(&format!("{holder}_into_inner"), &["h".into()], &digested, "c", None);
				let _ = writeln!(
					block,
					"\t\t{holder}_free(h);\n\t\tprintf(\"{label} %\" PRIu64 \" %\" PRIu64 \" %\" PRIu64 \"\\n\", {}, d, {});",
					digested_of("old"),
					digested_of("c")
				);
			}
			Kind::Sink => {
				let sink = format!("{name}_Sink{n}");
				if defined.insert(format!("Sink{n}")) {
					let vtable = header
						.split(&format!("typedef struct {sink}_vtable {{"))
						.nth(1)
						.expect("the header declares the sink's vtable");
					let echo = vtable.lines().find(|line| line.contains("(*echo)")).unwrap();
					let echo = Proto {
						params: vec![(echo.trim().trim_end_matches(';').to_string(), "echo".into())],
					};
					let (ret, param) = echo.pointer("echo");
					// Its parameter, named in the vtable.
					let param = &param[..param.rfind([' ', '*']).unwrap() + 1];
					let _ = writeln!(
						closures,
						"static {ret} sink{n}_echo(void *data, {param}v) {{\n\t(void)data;\n\tprintf(\"echoed\\n\");\n\treturn v;\n}}\n\n\
						static void sink{n}_free(void *data) {{\n\t(void)data;\n}}\n\n\
						static const {sink}_vtable sink{n} = {{.free = sink{n}_free, .echo = sink{n}_echo}};\n"
					);
				}
				let _ = writeln!(
					block,
					"\t\tprintf(\"{label} %\" PRIu64 \"\\n\", {name}_sink_{n}({seed}u, ({sink}){{&sink{n}, NULL}}));"
				);
			}
			Kind::Echo => {
				let echo = proto(Item::Echo, n);
				block += &make.call(&fname(Item::Make), &[format!("{seed}u")], echo.param("v"), "a", None);
				block += &echo.call(&fname(Item::Echo), &["a".into()], &digested, "b", None);
				let _ = writeln!(
					block,
					"\t\tprintf(\"{label} %\" PRIu64 \"\\n\", {}(b{}));",
					fname(Item::Digest),
					digest.tail()
				);
			}
			Kind::Lent | Kind::Peek => {
				let item = if call.kind == Kind::Lent {
					Item::Lent
				} else {
					Item::Peek
				};
				if defined.insert(item.name(n)) {
					let (_, param) = proto(item, n).pointer("f");
					let _ = writeln!(
						closures,
						"static uint64_t {}(void *data, {param} v) {{\n\t(void)data;\n\treturn {}(v{});\n}}\n",
						item.name(n),
						fname(Item::Digest),
						digest.tail()
					);
				}
				let _ = writeln!(
					block,
					"\t\tprintf(\"{label} %\" PRIu64 \"\\n\", {}({seed}u, {}, NULL));",
					fname(item),
					item.name(n)
				);
			}
			Kind::Made => {
				if defined.insert(Item::Made.name(n)) {
					let (ret, _) = proto(Item::Made, n).pointer("f");
					let made = make.call(&fname(Item::Make), &["seed".into()], &ret, "v", None);
					// A buffer C hands Rust is one buf_copy made.
					let value = match ret == "std_buf" {
						true => format!("{name}_buf_copy(v)"),
						false => "v".into(),
					};
					let _ = writeln!(
						closures,
						"static {ret} {}(void *data, uint64_t seed) {{\n\t(void)data;\n\t{{\n{made}\t\treturn {value};\n\t}}\n}}\n",
						Item::Made.name(n)
					);
				}
				let _ = writeln!(
					block,
					"\t\tprintf(\"{label} %\" PRIu64 \"\\n\", {}({seed}u, {}, NULL));",
					fname(Item::Made),
					Item::Made.name(n)
				);
			}
			Kind::Later => {
				let later = proto(Item::Later, n);
				let future = format!("{}_future", fname(Item::Later));
				let poll = prototype(&header, &format!("{}_poll", fname(Item::Later)));
				block += &make.call(&fname(Item::Make), &[format!("{seed}u")], later.param("v"), "a", None);
				let _ = writeln!(block, "\t\t{future} *f = {}(a{});", fname(Item::Later), later.tail());
				// Ready at once: an async fn that awaits nothing.
				let ready = "STD_POLL_READY".to_string();
				let polled = poll.call(
					&format!("{}_poll", fname(Item::Later)),
					&["f".into(), "(std_waker){0}".into()],
					&digested,
					"b",
					Some(&ready),
				);
				block += &polled;
				let _ = writeln!(block, "\t\t{future}_free(f);");
				let _ = writeln!(
					block,
					"\t\tprintf(\"{label} %\" PRIu64 \"\\n\", {}(b{}));",
					fname(Item::Digest),
					digest.tail()
				);
			}
		}
		format!("\t{{\n{block}\t}}")
	});
	let mut out = format!(
		"#include <inttypes.h>\n#include <stdio.h>\n#include <stdlib.h>\n\n#include \"{name}.h\"\n\n{closures}"
	);
	for (n, lines) in &shapes {
		let _ = writeln!(out, "static void shape{n}(void) {{\n{lines}}}\n");
	}
	out.push_str("int main(void) {\n");
	for (n, _) in &shapes {
		let _ = writeln!(out, "\tshape{n}();");
	}
	out.push_str("\treturn 0;\n}\n");
	out
}

/// The C++ driver, over the header's own types and futures: each call a statement of its
/// own, since some declare what they print.
fn cpp(built: &Built, calls: &[Call]) -> String {
	let name = built.name();
	let header = std::fs::read_to_string(built.out.join("include").join(&name).join(format!("{name}.hpp"))).unwrap();
	let mut sinks = String::new();
	// Each sink's class, defined by its first call the driver runs.
	let mut echoes = std::collections::BTreeSet::new();
	let shapes = by_shape(calls, |call| {
		let Call { n, seed, .. } = call;
		let other = call.other();
		let label = call.label();
		let make = |seed: u64| format!("{name}::make_{n}({seed}u)");
		let digest = |v: &str| format!("{name}::digest_{n}({v})");
		let print = |value: String| format!("\tstd::cout << \"{label} \" << {value} << '\\n';");
		match call.kind {
			Kind::Echo => print(digest(&format!("{name}::echo_{n}({})", make(seed)))),
			Kind::Lent => print(format!(
				"{name}::lent_{n}({seed}u, [](auto v) {{ return {}; }})",
				digest("std::move(v)")
			)),
			Kind::Peek => print(format!(
				"{name}::peek_{n}({seed}u, [](auto &&v) {{ return {}; }})",
				digest("v")
			)),
			Kind::Made => print(format!(
				"{name}::made_{n}({seed}u, [](std::uint64_t s) {{ return {name}::make_{n}(s); }})"
			)),
			Kind::Later => print(digest(&format!("{name}::later_{n}({}).get()", make(seed)))),
			Kind::Try => format!(
				"\t{{\n\t\tauto r = {name}::try_{n}({seed}u);\n\
				\t\tif (r) std::cout << \"{label} ok \" << {} << '\\n';\n\
				\t\telse std::cout << \"{label} err \" << {} << '\\n';\n\t}}",
				digest("std::move(r.value())"),
				digest("std::move(r.error())")
			),
			Kind::Swap => format!(
				"\t{{\n\t\tauto v = {};\n\t\tauto d = {name}::swap_{n}(v, {other}u);\n\
				\t\tstd::cout << \"{label} \" << d << ' ' << {} << '\\n';\n\t}}",
				make(seed),
				digest("std::move(v)")
			),
			Kind::Pair => print(format!("{name}::pair_{n}({}, {seed}u, {})", make(seed), make(other))),
			Kind::Maybe => {
				// An object's option is a pointer to it; anything else's an optional.
				let pointer = declaration(&header, &format!("maybe_{n}(")).contains(" *v)");
				match (seed % 2, pointer) {
					(0, true) => print(format!("{name}::maybe_{n}(nullptr)")),
					(0, false) => print(format!("{name}::maybe_{n}(std::nullopt)")),
					(_, true) => format!(
						"\t{{\n\t\tauto v = {};\n\t\tstd::cout << \"{label} \" << {name}::maybe_{n}(&v) << '\\n';\n\t}}",
						make(seed)
					),
					(_, false) => print(format!("{name}::maybe_{n}({})", make(seed))),
				}
			}
			Kind::Held => format!(
				"\t{{\n\t\tauto h = {name}::Holder{n}::new_({});\n\t\tauto old = h.swap({});\n\
				\t\tauto d = h.digest();\n\t\tauto c = std::move(h).into_inner();\n\
				\t\tstd::cout << \"{label} \" << {} << ' ' << d << ' ' << {} << '\\n';\n\t}}",
				make(seed),
				make(other),
				digest("std::move(old)"),
				digest("std::move(c)")
			),
			Kind::Sink => {
				if echoes.insert(n) {
					let class = header
						.split(&format!("\nclass Sink{n} {{"))
						.nth(1)
						.expect("the header declares the sink");
					let echo = class.lines().find(|l| l.contains(" echo(")).unwrap().trim();
					let echo = echo.strip_prefix("virtual ").unwrap().strip_suffix(" = 0;").unwrap();
					let _ = writeln!(
						sinks,
						"struct Echo{n} final : {name}::Sink{n} {{\n\t{echo} override {{\n\t\tstd::cout << \"echoed\\n\";\n\t\treturn v;\n\t}}\n}};\n"
					);
				}
				// Its result first, since C++ streams the label before evaluating the next operand.
				format!(
					"\t{{\n\t\tauto d = {name}::sink_{n}({seed}u, std::make_unique<Echo{n}>());\n\t\tstd::cout << \"{label} \" << d << '\\n';\n\t}}"
				)
			}
		}
	});
	let mut out = format!(
		"#include <cstdint>\n#include <iostream>\n#include <memory>\n#include <optional>\n#include <utility>\n\n\
		#include \"{name}.hpp\"\n\n{sinks}"
	);
	for (n, lines) in &shapes {
		let _ = writeln!(out, "static void shape{n}() {{\n{lines}}}\n");
	}
	out.push_str("int main() {\n");
	for (n, _) in &shapes {
		let _ = writeln!(out, "\tshape{n}();");
	}
	out.push_str("}\n");
	out
}

/// The line of `source` that declares `function`, a prefix of its name and `(`.
fn declaration<'a>(source: &'a str, function: &str) -> &'a str {
	let at = source
		.match_indices(function)
		.map(|(at, _)| at)
		.find(|&at| at == 0 || source[..at].ends_with(['\n', '\t', ' ', ':']))
		.unwrap_or_else(|| panic!("the source declares {function}"));
	let start = source[..at].rfind('\n').map_or(0, |i| i + 1);
	source[start..].lines().next().unwrap()
}

/// Each shape's calls in a function of its own, `(n, lines)`: some compilers limit a
/// function's size, and the rest take time and memory growing faster than it, which in
/// one `main` of the nightly's shapes outgrew a hosted runner's.
fn by_shape(calls: &[Call], mut line: impl FnMut(Call) -> String) -> Vec<(usize, String)> {
	let mut shapes: Vec<(usize, String)> = Vec::new();
	for call in calls {
		let n = call.n;
		if shapes.last().is_none_or(|(last, _)| *last != n) {
			shapes.push((n, String::new()));
		}
		let _ = writeln!(shapes.last_mut().unwrap().1, "{}", line(*call));
	}
	shapes
}

/// The Kotlin driver, on the JVM with kotlinx-coroutines.
fn kotlin(built: &Built, calls: &[Call]) -> String {
	// Each file of the binding: `{name}.kt`, and the parts it splits into past what one file's
	// class holds.
	let source: String = (std::fs::read_dir(built.out.join("kotlin")).unwrap())
		.map(|entry| entry.unwrap().path())
		.filter(|path| path.extension().is_some_and(|ext| ext == "kt"))
		.map(|path| std::fs::read_to_string(path).unwrap())
		.collect();
	// Each exception a `Result`'s error is thrown as, by the type of its `error`.
	let thrown: std::collections::HashMap<&str, &str> = (source.lines())
		.filter_map(|line| {
			let rest = line.strip_prefix("class ")?;
			let (class, rest) = rest.split_once('(')?;
			// An unsigned or opaque `error` pins its getter's JVM name ahead of the `val`.
			let rest = rest.split_once("val error: ")?.1;
			Some((rest.strip_suffix(") : Exception() {")?, class))
		})
		.collect();
	let shapes = by_shape(calls, |call| {
		let Call { n, seed, .. } = call;
		let other = call.other();
		let value = match call.kind {
			Kind::Echo => format!("digest{n}(echo{n}(make{n}({seed}uL)))"),
			Kind::Lent => format!("lent{n}({seed}uL) {{ digest{n}(it) }}"),
			Kind::Peek => format!("peek{n}({seed}uL) {{ digest{n}(it) }}"),
			Kind::Made => format!("made{n}({seed}uL) {{ make{n}(it) }}"),
			Kind::Later => format!("digest{n}(later{n}(make{n}({seed}uL)))"),
			Kind::Try => {
				let declared = declaration(&source, &format!("fun try{n}("));
				let ty = declared.split_once("): ").unwrap().1.split_once(" = ").unwrap().0;
				let class = thrown.get(ty).unwrap_or_else(|| panic!("no exception holds a {ty}"));
				format!(
					"try {{ \"ok ${{digest{n}(try{n}({seed}uL))}}\" }} catch (e: {class}) {{ \"err ${{digest{n}(e.error)}}\" }}"
				)
			}
			// A value is passed in a `Mut`, which Rust writes back; an object's handle is borrowed.
			Kind::Swap => match declaration(&source, &format!("fun swap{n}(")).contains("v: _Mut<") {
				true => format!(
					"run {{ val v = Mut(make{n}({seed}uL)); val d = swap{n}(v, {other}uL); \"$d ${{digest{n}(v.value)}}\" }}"
				),
				false => format!(
					"run {{ val v = make{n}({seed}uL); val d = swap{n}(v, {other}uL); \"$d ${{digest{n}(v)}}\" }}"
				),
			},
			Kind::Pair => format!("pair{n}(make{n}({seed}uL), {seed}uL, make{n}({other}uL))"),
			Kind::Maybe => {
				// An option shape inside the `Option` is a `rust2.std.Option`, which a third
				// level makes hold a nullable.
				let declared = declaration(&source, &format!("fun maybe{n}("));
				let made = format!("make{n}({seed}uL)");
				let wrapped = (declared.split_once("(v: _Option<"))
					.and_then(|(_, rest)| rest.split_once(">?): "))
					.map(|(value, _)| value);
				let some = match wrapped {
					Some(value) if value.ends_with('?') => {
						format!("{made}.let {{ x -> if (x == null) Option.None else Option.Some(x.getOrNull()) }}")
					}
					Some(_) => format!("Option.of({made})"),
					None => made,
				};
				match seed % 2 {
					0 => format!("maybe{n}(null)"),
					_ => format!("maybe{n}({some})"),
				}
			}
			Kind::Held => format!(
				"Holder{n}.new(make{n}({seed}uL)).use {{ h -> val old = h.swap(make{n}({other}uL)); val d = h.digest(); \
				\"${{digest{n}(old)}} $d ${{digest{n}(h.intoInner())}}\" }}"
			),
			Kind::Sink => {
				let interface = source
					.split(&format!("\ninterface Sink{n} {{\n"))
					.nth(1)
					.expect("the Kotlin declares the sink");
				let mut echo = interface.lines().next().unwrap().trim().to_string();
				// The binding names std's types by the aliases it imports, such as `_Scalar`; importing
				// those here would hide the star import's own names.
				for alias in source
					.lines()
					.filter_map(|line| line.strip_prefix("import rust2.std.")?.split_once(" as _"))
				{
					echo = echo.replace(&format!("_{}", alias.1), alias.0);
				}
				format!("sink{n}({seed}uL, object : Sink{n} {{ override {echo} {{ println(\"echoed\"); return v }} }})")
			}
		};
		format!("\tprintln(\"{} ${{{value}}}\")", call.label())
	});
	// A block of unsigned numbers is an experimental unsigned array, such as `UIntArray`.
	let mut out = format!(
		"@file:OptIn(ExperimentalUnsignedTypes::class)\n\nimport {}.*\nimport rust2.std.*\nimport kotlinx.coroutines.runBlocking\n\n",
		built.name()
	);
	// Each in a class of its own, whose constants a file's one class of every shape outgrows.
	for (n, lines) in &shapes {
		let lines = lines.replace("\n\t", "\n\t\t");
		let _ = writeln!(
			out,
			"object ShapeCalls{n} {{\n\tsuspend fun run() {{\n\t{lines}\t}}\n}}\n"
		);
	}
	out.push_str("fun main() = runBlocking {\n");
	for (n, _) in &shapes {
		let _ = writeln!(out, "\tShapeCalls{n}.run()");
	}
	out.push_str("}\n");
	out
}

/// The Python driver, awaiting futures on asyncio.
fn python(built: &Built, calls: &[Call]) -> String {
	let name = built.name();
	let source = std::fs::read_to_string(built.out.join("python").join(format!("{name}.py"))).unwrap();
	let mut sinks = String::new();
	// Each sink's class, defined by its first call the driver runs.
	let mut echoes = std::collections::BTreeSet::new();
	let mut body = String::new();
	for call in calls {
		let Call { n, seed, .. } = *call;
		let other = call.other();
		let value = match call.kind {
			Kind::Echo => format!("s.digest_{n}(s.echo_{n}(s.make_{n}({seed})))"),
			Kind::Lent => format!("s.lent_{n}({seed}, s.digest_{n})"),
			Kind::Peek => format!("s.peek_{n}({seed}, s.digest_{n})"),
			Kind::Made => format!("s.made_{n}({seed}, s.make_{n})"),
			Kind::Later => format!("s.digest_{n}(await s.later_{n}(s.make_{n}({seed})))"),
			Kind::Try => format!("tried(lambda: s.try_{n}({seed}), s.digest_{n})"),
			// A value is passed in a `Mut`, which Rust writes back; an object is borrowed.
			Kind::Swap => {
				let boxed = declaration(&source, &format!("def swap_{n}(")).contains("v: Mut[");
				let boxed = if boxed { "True" } else { "False" };
				format!("swapped(s.make_{n}, s.swap_{n}, s.digest_{n}, {seed}, {other}, {boxed})")
			}
			Kind::Pair => format!("s.pair_{n}(s.make_{n}({seed}), {seed}, s.make_{n}({other}))"),
			Kind::Maybe => match seed % 2 {
				0 => format!("s.maybe_{n}(None)"),
				// An `Option` inside one is the runtime's.
				_ if declaration(&source, &format!("def maybe_{n}(")).contains("(v: _std.Option[") => {
					format!("s.maybe_{n}(rust2_std.Option(s.make_{n}({seed})))")
				}
				_ => format!("s.maybe_{n}(s.make_{n}({seed}))"),
			},
			Kind::Held => format!("held(s.Holder{n}, s.make_{n}, s.digest_{n}, {seed}, {other})"),
			Kind::Sink => {
				if echoes.insert(n) {
					let _ = writeln!(
						sinks,
						"class Echo{n}(s.Sink{n}):\n\tdef echo(self, v: typing.Any) -> typing.Any:\n\t\tprint(\"echoed\")\n\t\treturn v\n\n"
					);
				}
				format!("s.sink_{n}({seed}, Echo{n}())")
			}
		};
		let _ = writeln!(body, "\tprint(f\"{} {{{value}}}\")", call.label());
	}
	format!(
		"import asyncio\nimport typing\n\nimport rust2_std\n\nimport {name} as s\n\n\n{PYTHON_HELPERS}{sinks}async def main() -> None:\n{body}\n\nasyncio.run(main())\n"
	)
}

/// What the Python driver's lines call: `tried` digests a `Result`'s value or its error,
/// which only the binding's own exceptions hold; `swapped` a value before and after `&mut`;
/// `held` an object's values through each of its methods.
const PYTHON_HELPERS: &str = "def tried(f: typing.Any, digest: typing.Any) -> str:
	try:
		return f\"ok {digest(f())}\"
	except Exception as e:
		if type(e).__module__ != s.__name__:
			raise
		return f\"err {digest(typing.cast(typing.Any, e).error)}\"


def swapped(make: typing.Any, swap: typing.Any, digest: typing.Any, seed: int, other: int, boxed: bool) -> str:
	v = s.Mut(make(seed)) if boxed else make(seed)
	d = swap(v, other)
	return f\"{d} {digest(v.value if boxed else v)}\"


def held(holder: typing.Any, make: typing.Any, digest: typing.Any, seed: int, other: int) -> str:
	h = holder.new(make(seed))
	old = h.swap(make(other))
	d = h.digest()
	return f\"{digest(old)} {d} {digest(h.into_inner())}\"


";

/// The Swift driver, in the generated module's `main.swift`: each shape's calls in a
/// function of its own, since type-checking them as one body of top-level code takes
/// tens of gigabytes, and `lend`, which lends bytes or an array to a `digest_N` borrowing
/// a slice as the span it takes.
fn swift(calls: &[Call], source: &str) -> String {
	// Whether the generated `func` throws, as one taking a checked handle does.
	let throws = |function: &str| {
		let at = source
			.find(&format!("public func {function}("))
			.unwrap_or_else(|| panic!("the Swift declares {function}"));
		source[at..].lines().next().unwrap().contains(" throws ")
	};
	// `try` where an expression's call throws: a closure, which cannot, aborts instead.
	let tr = |functions: &[String]| match functions.iter().any(|f| throws(f)) {
		true => "try ",
		false => "",
	};
	let closed = |function: String| match throws(&function) {
		true => "try! ",
		false => "",
	};
	let mut sinks = String::new();
	// Each sink's class, defined by its first call the driver runs.
	let mut echoes = std::collections::BTreeSet::new();
	let shapes = by_shape(calls, |call| {
		let Call { n, seed, .. } = call;
		let other = call.other();
		let label = call.label();
		let make = |seed: u64| format!("{}make{n}({seed})", tr(&[format!("make{n}")]));
		// Whether `function` borrows its last argument, a slice, as a span.
		let spans = |function: &str| {
			let at = source.find(&format!("public func {function}(")).unwrap();
			source[at..].lines().next().unwrap().contains("borrowing Swift.Span<")
		};
		let lent = spans(&format!("digest{n}"));
		// `digest_N` of `v`, lent as a span where it borrows a slice.
		let digested = |v: &str| match lent {
			true => format!("lend({v}) {{ {}digest{n}($0) }}", tr(&[format!("digest{n}")])),
			false => format!("digest{n}({v})"),
		};
		let digest = |v: &str| format!("{}{}", tr(&[format!("digest{n}")]), digested(v));
		let value = match call.kind {
			Kind::Try => {
				// What it throws: an error holding the value, or the value, which is one.
				let at = source.find(&format!("public func try{n}(")).unwrap();
				let body = &source[at..at + source[at..].find("\n}\n").unwrap()];
				let thrown = body.split_once("\n\tthrow ").expect("try_N throws").1;
				let (thrown, error) = match thrown.split_once("(error: ") {
					Some((thrown, _)) if !thrown.contains([' ', '(']) => (thrown, "e.error"),
					_ => {
						let declared = body.lines().next().unwrap();
						(declared.split_once("throws -> ").unwrap().1.trim_end_matches(" {"), "e")
					}
				};
				return format!(
					"\tdo {{\n\t\tlet v = try try{n}({seed})\n\t\tprint(\"{label} ok \\({})\")\n\
					\t}} catch let e as {thrown} {{\n\t\tprint(\"{label} err \\({})\")\n\t}}",
					digest("v"),
					digest(error)
				);
			}
			Kind::Swap => {
				// A value is `inout`; an object's handle is borrowed.
				let at = source.find(&format!("public func swap{n}(")).unwrap();
				let (var, arg) = match source[at..].lines().next().unwrap().contains("inout") {
					true => ("var", "&v"),
					false => ("let", "v"),
				};
				return format!(
					"\tdo {{\n\t\t{var} v = {}\n\t\tlet d = {}swap{n}({arg}, {other})\n\t\tprint(\"{label} \\(d) \\({})\")\n\t}}",
					make(seed),
					tr(&[format!("swap{n}")]),
					digest("v")
				);
			}
			Kind::Pair if spans(&format!("pair{n}")) => format!(
				"{}lend({}) {{ {}pair{n}({}, {seed}, $0) }}",
				tr(&[format!("pair{n}"), format!("make{n}")]),
				make(other),
				tr(&[format!("pair{n}")]),
				make(seed)
			),
			Kind::Pair => format!(
				"{}pair{n}({}, {seed}, {})",
				tr(&[format!("pair{n}")]),
				make(seed),
				make(other)
			),
			Kind::Maybe => match seed % 2 {
				0 => format!("{}maybe{n}(nil)", tr(&[format!("maybe{n}")])),
				_ if spans(&format!("maybe{n}")) => format!(
					"{}lend({}) {{ {}maybe{n}($0) }}",
					tr(&[format!("maybe{n}"), format!("make{n}")]),
					make(seed),
					tr(&[format!("maybe{n}")])
				),
				// An `Option` shape's value, inside the `Option` it takes, is the runtime's.
				_ if source.contains(&format!("public func maybe{n}(_ v: Option<")) => {
					format!("{}maybe{n}(Option({}))", tr(&[format!("maybe{n}")]), make(seed))
				}
				_ => format!("{}maybe{n}({})", tr(&[format!("maybe{n}")]), make(seed)),
			},
			Kind::Held => {
				// Its methods, which throw where they take its checked handle; a struct's
				// `swap` is `mutating`.
				let at = source
					.find(&format!(" Holder{n}: "))
					.unwrap_or_else(|| panic!("the Swift declares Holder{n}"));
				let block = &source[at..at + source[at..].find("\n}\n").unwrap()];
				let method = |name: &str| {
					let line = block.lines().find(|l| l.contains(&format!(" func {name}("))).unwrap();
					(line.contains(" throws "), line.contains(" mutating "))
				};
				let t = |name: &str| if method(name).0 { "try " } else { "" };
				let var = if method("swap").1 { "var" } else { "let" };
				return format!(
					"\tdo {{\n\t\t{var} h = {}Holder{n}.new({})\n\t\tlet old = {}h.swap({})\n\t\tlet d = {}h.digest()\n\
					\t\tlet c = {}h.intoInner()\n\t\tprint(\"{label} \\({}) \\(d) \\({})\")\n\t}}",
					t("new"),
					make(seed),
					t("swap"),
					make(other),
					t("digest"),
					t("intoInner"),
					digest("old"),
					digest("c")
				);
			}
			Kind::Sink => {
				if echoes.insert(n) {
					let protocol = source
						.split(&format!("public protocol Sink{n}: Sendable {{\n"))
						.nth(1)
						.expect("the Swift declares the sink");
					let echo = protocol.lines().next().unwrap().trim();
					let _ = writeln!(
						sinks,
						"struct Echo{n}: Sink{n} {{\n\t{echo} {{\n\t\tprint(\"echoed\")\n\t\treturn v\n\t}}\n}}\n"
					);
				}
				format!("{}sink{n}({seed}, Echo{n}())", tr(&[format!("sink{n}")]))
			}
			Kind::Echo => format!(
				"{}{}",
				tr(&[format!("digest{n}"), format!("echo{n}"), format!("make{n}")]),
				digested(&format!("echo{n}(make{n}({seed}))"))
			),
			Kind::Lent => {
				format!(
					"{}lent{n}({seed}) {{ {}{} }}",
					tr(&[format!("lent{n}")]),
					closed(format!("digest{n}")),
					digested("$0")
				)
			}
			Kind::Peek => {
				format!(
					"{}peek{n}({seed}) {{ {}digest{n}($0) }}",
					tr(&[format!("peek{n}")]),
					closed(format!("digest{n}"))
				)
			}
			Kind::Made => {
				format!(
					"{}made{n}({seed}) {{ {}make{n}($0) }}",
					tr(&[format!("made{n}")]),
					closed(format!("make{n}"))
				)
			}
			// The future throws, so `try` always marks the call.
			Kind::Later => format!("try await {}", digested(&format!("later{n}(make{n}({seed}))"))),
		};
		format!("\tprint(\"{} \\({value})\")", call.label())
	});
	let mut out = String::from(
		"func lend<R>(_ bytes: Bytes, _ body: (Swift.Span<UInt8>) throws -> R) rethrows -> R {\n\ttry bytes.withSpan(body)\n}\n\n\
		func lend<T, R>(_ items: [T], _ body: (Swift.Span<T>) throws -> R) rethrows -> R {\n\tlet slice = items[...]\n\treturn try body(slice.span)\n}\n\n",
	);
	out.push_str(&sinks);
	for (n, lines) in &shapes {
		let _ = writeln!(out, "func shape{n}() async throws {{\n{lines}}}\n");
	}
	// Awaited in a loop: top-level code awaiting each shape in turn is one async function
	// of an await per shape, whose codegen took 8 GB for the nightly's.
	out.push_str("let shapes: [@Sendable () async throws -> Void] = [\n");
	for (n, _) in &shapes {
		let _ = writeln!(out, "\tshape{n},");
	}
	out.push_str("]\nfor shape in shapes {\n\ttry await shape()\n}\n");
	out
}

/// The Go driver: `one` takes the value of a call returning it alone or with an error,
/// `tupleK` gathers a returned tuple's values into the `rt.TupleK` Go takes, `lift` makes a
/// closure of a function of either form, and `bytesIn` and `bytesOptIn` adapt one taking an
/// `rt.Bytes` to the `[]byte` a callback is lent.
fn go(built: &Built, calls: &[Call], source: &str, rt: &str) -> String {
	// How the generated `func` returns: its values, and whether an error follows them. A
	// method is named after its receiver, as `(self *T) M`.
	let result_types = |function: &str| -> (Vec<String>, bool) {
		let at = source
			.find(&format!("\nfunc {function}("))
			.unwrap_or_else(|| panic!("the Go declares {function}"));
		let line = source[at + 1..].lines().next().unwrap();
		let mut depth = 0;
		let mut close = 0;
		for (i, c) in line.char_indices().skip(5 + function.len()) {
			match c {
				'(' | '[' => depth += 1,
				')' | ']' => depth -= 1,
				_ => {}
			}
			if depth == 0 {
				close = i;
				break;
			}
		}
		let result = line[close + 1..].trim().trim_end_matches('{').trim();
		let Some(list) = result.strip_prefix('(').and_then(|r| r.strip_suffix(')')) else {
			return (vec![result.to_string()], false);
		};
		let (mut types, mut depth) = (vec![String::new()], 0);
		for c in list.chars() {
			match c {
				'(' | '[' => depth += 1,
				')' | ']' => depth -= 1,
				',' if depth == 0 => {
					types.push(String::new());
					continue;
				}
				_ => {}
			}
			types.last_mut().unwrap().push(c);
		}
		let error = types.last().unwrap().trim() == "error";
		if error {
			types.pop();
		}
		(types.into_iter().map(|t| t.trim().to_string()).collect(), error)
	};
	let results = |function: &str| -> (usize, bool) {
		let (types, error) = result_types(function);
		(types.len(), error)
	};
	// The value of a call of `function`, in the form a parameter takes it.
	let value = |function: &str, call: String| match results(function) {
		(1, _) => format!("one({call})"),
		(k, false) => format!("tuple{k}({call})"),
		(k, true) => format!("tuple{k}e({call})"),
	};
	// A gatherer for each arity of tuple the runtime declares, which is each the API uses.
	let mut tuples = String::new();
	for k in 2..=9 {
		if !rt.contains(&format!("type Tuple{k}[")) {
			continue;
		}
		let params: Vec<String> = (0..k).map(|i| format!("T{i}")).collect();
		let types = params.join(", ");
		let args: Vec<String> = (0..k).map(|i| format!("v{i} T{i}")).collect();
		let fields: Vec<String> = (0..k).map(|i| format!("V{i}: v{i}")).collect();
		let values: Vec<String> = (0..k).map(|i| format!("v{i}")).collect();
		let _ = write!(
			tuples,
			"func tuple{k}[{types} any]({args}) rt.Tuple{k}[{types}] {{\n\treturn rt.Tuple{k}[{types}]{{{fields}}}\n}}\n\n\
			func tuple{k}e[{types} any]({args}, err error) rt.Tuple{k}[{types}] {{\n\treturn one(tuple{k}({values}), err)\n}}\n\n",
			args = args.join(", "),
			fields = fields.join(", "),
			values = values.join(", "),
		);
	}
	// The parameter types of a `func`, after its name.
	let params = |function: &str| -> String {
		let at = source
			.find(&format!("\nfunc {function}("))
			.unwrap_or_else(|| panic!("the Go declares {function}"));
		let line = &source[at + 7 + function.len()..];
		line[..line.find(") ").unwrap()].to_string()
	};
	let mut sinks = String::new();
	// Each sink's class, defined by its first call the driver runs.
	let mut echoes = std::collections::BTreeSet::new();
	let shapes = by_shape(calls, |call| {
		let Call { n, seed, .. } = call;
		let other = call.other();
		let label = call.label();
		let made = |seed: u64| value(&format!("Make{n}"), format!("s.Make{n}({seed})"));
		let digest = |v: &str| format!("one(s.Digest{n}({v}))");
		// The parameter `v` of `function` takes a value where `Digest` takes it as is: an
		// object's handle, which it borrows.
		let handle = |function: &str| {
			let digested = params(&format!("Digest{n}"));
			go_params(&params(function))
				.into_iter()
				.any(|p| p.starts_with("v ") && p == digested)
		};
		let printed = match call.kind {
			Kind::Try => {
				let (k, _) = results(&format!("Try{n}"));
				let (values, v) = match k {
					1 => ("v".to_string(), "v".to_string()),
					k => {
						let names: Vec<String> = (0..k).map(|i| format!("v{i}")).collect();
						(names.join(", "), format!("tuple{k}({})", names.join(", ")))
					}
				};
				let lift = if results(&format!("Digest{n}")).1 {
					"liftErr"
				} else {
					"lift"
				};
				return format!(
					"\t{{\n\t\t{values}, err := s.Try{n}({seed})\n\t\tif err == nil {{\n\
					\t\t\tfmt.Println(\"{label} ok\", {})\n\t\t}} else {{\n\
					\t\t\tfmt.Println(\"{label} err\", failed({lift}(s.Digest{n}), err))\n\t\t}}\n\t}}",
					digest(&v)
				);
			}
			Kind::Swap => {
				let arg = if handle(&format!("Swap{n}")) { "v" } else { "&v" };
				return format!(
					"\t{{\n\t\tv := {}\n\t\td := one(s.Swap{n}({arg}, {other}))\n\t\tfmt.Println(\"{label}\", d, {})\n\t}}",
					made(seed),
					digest("v")
				);
			}
			Kind::Pair => format!("one(s.Pair{n}({}, {seed}, {}))", made(seed), made(other)),
			Kind::Maybe => match (seed % 2, handle(&format!("Maybe{n}"))) {
				(0, _) => format!("one(s.Maybe{n}(nil))"),
				(_, true) => format!("one(s.Maybe{n}({}))", made(seed)),
				(_, false) => {
					// An `Option` of an `Option` wraps its inner level in a `std.Option`, of
					// what `Make` returns as its own `Option`: a pointer, a handle, or a
					// `std.Option` itself.
					let param = params(&format!("Maybe{n}"));
					let param = go_params(&param)
						.into_iter()
						.find_map(|p| p.strip_prefix("v "))
						.expect("Maybe takes v");
					let wrap = match param.split_once("std.Option[") {
						Some((_, held)) => {
							let held = held.strip_suffix(']').unwrap();
							let made = &result_types(&format!("Make{n}")).0[0];
							match () {
								_ if *made == format!("*{held}") => "someOf",
								// An `Option` of an `Option` of a handle, spelled as its own
								// `Option` is.
								_ if made == param => "someOfNestedHandle",
								_ if made.contains("std.Option[") => "someOfNested",
								_ => "someOfHandle",
							}
						}
						None => "",
					};
					format!("one(s.Maybe{n}(ptr({wrap}({}))))", made(seed))
				}
			},
			Kind::Held => {
				let holder = format!("(self *Holder{n})");
				let swapped = value(&format!("{holder} Swap"), format!("h.Swap({})", made(other)));
				let inner = value(&format!("{holder} IntoInner"), "h.IntoInner()".into());
				return format!(
					"\t{{\n\t\th := one(s.NewHolder{n}({}))\n\t\told := {swapped}\n\t\td := one(h.Digest())\n\
					\t\tc := {inner}\n\t\tif err := h.Close(); err != nil {{\n\t\t\tpanic(err)\n\t\t}}\n\
					\t\tfmt.Println(\"{label}\", {}, d, {})\n\t}}",
					made(seed),
					digest("old"),
					digest("c")
				);
			}
			Kind::Sink => {
				if echoes.insert(n) {
					let interface = source
						.split(&format!("\ntype Sink{n} interface {{\n"))
						.nth(1)
						.expect("the Go declares the sink");
					let echo = interface
						.lines()
						.next()
						.unwrap()
						.trim()
						.replace("p_rt.", "rt.")
						.replace("p_std.", "std.");
					let _ = writeln!(
						sinks,
						"type echo{n} struct{{}}\n\nfunc (echo{n}) {echo} {{\n\tfmt.Println(\"echoed\")\n\treturn v\n}}\n"
					);
				}
				format!("one(s.Sink{n}_({seed}, echo{n}{{}}))")
			}
			Kind::Echo => {
				let made = value(&format!("Make{n}"), format!("s.Make{n}({seed})"));
				let echoed = value(&format!("Echo{n}"), format!("s.Echo{n}({made})"));
				format!("one(s.Digest{n}({echoed}))")
			}
			Kind::Lent | Kind::Peek => {
				let item = if call.kind == Kind::Lent { "Lent" } else { "Peek" };
				let lift = if results(&format!("Digest{n}")).1 {
					"liftErr"
				} else {
					"lift"
				};
				// A callback takes the bytes Rust lends it as a `[]byte`, which `Digest` takes
				// as a `std.Bytes`.
				let at = source.find(&format!("\nfunc {item}{n}(")).unwrap();
				let line = source[at + 1..].lines().next().unwrap();
				let adapt = match () {
					_ if line.contains("func([]byte)") => "bytesIn",
					_ if line.contains("func(*[]byte)") => "bytesOptIn",
					_ => "",
				};
				format!("s.{item}{n}({seed}, {adapt}({lift}(s.Digest{n})))")
			}
			Kind::Made => {
				let lift = if results(&format!("Make{n}")).1 {
					"liftErr"
				} else {
					"lift"
				};
				format!("s.Made{n}({seed}, {lift}(s.Make{n}))")
			}
			Kind::Later => {
				let made = value(&format!("Make{n}"), format!("s.Make{n}({seed})"));
				let later = value(&format!("Later{n}"), format!("s.Later{n}(ctx, {made})"));
				format!("one(s.Digest{n}({later}))")
			}
		};
		format!("\tfmt.Println(\"{label}\", {printed})")
	});
	let mut out = format!(
		"package main\n\nimport (\n\t\"context\"\n\t\"fmt\"\n\t\"reflect\"\n\t\"strings\"\n\n\ts \"{name}/{name}\"\n\t\"{name}/rt\"\n\tstd \"{std}\"\n)\n\n\
		{sinks}{GO_HELPERS}\
		func one[T any](v T, err ...error) T {{\n\tif len(err) > 0 && err[0] != nil {{\n\t\tpanic(err[0])\n\t}}\n\treturn v\n}}\n\n\
		{tuples}func lift[A, B any](f func(A) B) func(A) B {{\n\treturn f\n}}\n\n\
		func liftErr[A, B any](f func(A) (B, error)) func(A) B {{\n\treturn func(a A) B {{ return one(f(a)) }}\n}}\n\n\
		func bytesIn[B any](f func(std.Bytes) B) func([]byte) B {{\n\treturn func(v []byte) B {{ return f(std.NewBytes(v)) }}\n}}\n\n\
		func bytesOptIn[B any](f func(*std.Bytes) B) func(*[]byte) B {{\n\treturn func(v *[]byte) B {{\n\t\tif v == nil {{\n\t\t\treturn f(nil)\n\t\t}}\n\t\tb := std.NewBytes(*v)\n\t\treturn f(&b)\n\t}}\n}}\n\n\
		// Only some shapes name the runtime.\nvar _ rt.Slot_\n\n\
		",
		name = built.name(),
		std = super::go_std_module(),
	);
	for (n, lines) in &shapes {
		let _ = writeln!(out, "func shape{n}(ctx context.Context) {{\n{lines}}}\n");
	}
	out.push_str("func main() {\n\tctx := context.Background()\n");
	for (n, _) in &shapes {
		let _ = writeln!(out, "\tshape{n}(ctx)");
	}
	out.push_str("}\n");
	out
}

/// What the Go driver's lines call besides: `ptr` points at a value, as an `Option<&T>`
/// takes it; `someOf` and its kin are an `Option` a call returned as the `std.Option` an
/// `Option` of it holds; `failed` is what `f` returns of the value a `Result`'s error holds,
/// an object that is the error or the `Value` of the runtime's error of it.
const GO_HELPERS: &str = "func ptr[T any](v T) *T {
	return &v
}

func someOf[T any](v *T) std.Option[T] {
	if v == nil {
		return std.None[T]()
	}
	return std.Some(*v)
}

func someOfHandle[T any](v *T) std.Option[*T] {
	if v == nil {
		return std.None[*T]()
	}
	return std.Some(v)
}

func someOfNested[T any](v *std.Option[T]) std.Option[*T] {
	if v == nil {
		return std.None[*T]()
	}
	if t, ok := v.Get(); ok {
		return std.Some(&t)
	}
	return std.Some[*T](nil)
}

func someOfNestedHandle[T any](v *std.Option[*T]) std.Option[*T] {
	if v == nil {
		return std.None[*T]()
	}
	t, _ := v.Get()
	return std.Some(t)
}

func failed[A, B any](f func(A) B, err error) B {
	if v, ok := err.(A); ok {
		return f(v)
	}
	e := reflect.ValueOf(err)
	if e.Kind() != reflect.Struct || !strings.HasSuffix(e.Type().Name(), \"Error\") {
		panic(err)
	}
	return f(e.FieldByName(\"Value\").Interface().(A))
}

";

/// `value`, of the C# type `from`, as the type `to` of the same Rust option: an option inside
/// another is an `Option<T>`, as `maybe_N`'s `Option<&T>` takes an option shape, and stands
/// alone as a nullable. Each pattern's variable is named apart by `fresh`.
fn csharp_option(value: &str, from: &str, to: &str, fresh: &std::cell::Cell<usize>) -> String {
	if from == to {
		return value.to_string();
	}
	fresh.set(fresh.get() + 1);
	let z = format!("z{}_", fresh.get());
	// A nullable, as the `Option<T>` an outer option holds it as.
	if let Some(inner) = to.strip_prefix("Option<").and_then(|t| t.strip_suffix(">?")) {
		let from = from
			.strip_suffix('?')
			.unwrap_or_else(|| panic!("{from} is no nullable"));
		let some = csharp_option(&z, from, inner, fresh);
		return format!("({value} is {{}} {z} ? Option<{inner}>.Some({some}) : Option<{inner}>.None)");
	}
	// An `Option<T>`, as the nullable it stands alone as.
	if let (Some(to_some), Some(from_some)) = (
		to.strip_suffix('?'),
		from.strip_prefix("Option<").and_then(|f| f.strip_suffix('>')),
	) {
		let some = csharp_option(&format!("{value}.Value"), from_some, to_some, fresh);
		return format!("({value}.IsSome ? ({to})({some}) : null)");
	}
	panic!("no C# conversion of {from} to {to}")
}

/// The C# driver, on .NET: each shape's calls an `async` method of their own, awaited in
/// turn by `Main`. A `Vec<u8>` or `&[u8]` parameter takes a `ReadOnlySpan<byte>`, which the
/// `Bytes` Rust returns reads as its `Span`.
fn csharp(built: &Built, calls: &[Call]) -> String {
	let name = built.name();
	let source = std::fs::read_to_string(built.out.join("csharp").join(format!("{name}.cs"))).unwrap();
	// The declaration of `member` in the class `class`: its return type and its parameters'
	// types, split at the commas outside brackets.
	let declared = |class: &str, member: &str| -> (String, Vec<String>) {
		let body = [" ", "\n"]
			.iter()
			.find_map(|after| source.split_once(&format!(" class {class}{after}")))
			.unwrap_or_else(|| panic!("the C# declares {class}"))
			.1;
		let line = (body.lines())
			.map(str::trim)
			.find(|line| line.starts_with("public ") && line.contains(&format!(" {member}(")))
			.unwrap_or_else(|| panic!("the C# declares {class}.{member}"));
		let (head, params) = line.split_once(&format!(" {member}(")).unwrap();
		// The return type may hold spaces, as a tuple's does: all past the modifiers.
		let ret = head
			.trim_start_matches("public ")
			.trim_start_matches("static ")
			.to_string();
		let params = params.strip_suffix(')').unwrap();
		let (mut split, mut depth) = (vec![String::new()], 0);
		for c in params.chars() {
			match c {
				'(' | '<' | '[' => depth += 1,
				')' | '>' | ']' => depth -= 1,
				',' if depth == 0 => {
					split.push(String::new());
					continue;
				}
				_ => {}
			}
			split.last_mut().unwrap().push(c);
		}
		let types = (split.iter())
			.filter(|p| !p.trim().is_empty())
			.map(|p| {
				let p = p.trim().split(" = ").next().unwrap();
				p[..p.rfind(' ').unwrap()].to_string()
			})
			.collect();
		(ret, types)
	};
	let lib = |member: &str| declared("Lib", member);
	// `value`, of type `ty`, as a parameter of type `param` takes it.
	let fresh = std::cell::Cell::new(0);
	let pass = |value: String, ty: &str, param: &str| match (ty, param.trim_start_matches("ref ")) {
		("Bytes", "ReadOnlySpan<byte>") => format!("({value}).Span"),
		(ty, param) if ty != param && param.starts_with("Option<") => csharp_option(&value, ty, param, &fresh),
		_ => value,
	};
	// The type of a `Func<A, B>`'s parameter.
	let func_arg = |param: &str| -> String {
		let inner = &param["Func<".len()..param.len() - 1];
		let (mut depth, mut end) = (0, inner.len());
		for (i, c) in inner.char_indices() {
			match c {
				'(' | '<' | '[' => depth += 1,
				')' | '>' | ']' => depth -= 1,
				',' if depth == 0 => {
					end = i;
					break;
				}
				_ => {}
			}
		}
		inner[..end].to_string()
	};
	let mut sinks = String::new();
	let mut echoes = std::collections::BTreeSet::new();
	let shapes = by_shape(calls, |call| {
		let Call { n, seed, .. } = call;
		let other = call.other();
		let label = call.label();
		let (made, _) = lib(&format!("Make{n}"));
		let (_, digest) = lib(&format!("Digest{n}"));
		// The digest of `value`, of type `ty`.
		let digest = |value: String, ty: &str| format!("Lib.Digest{n}({})", pass(value, ty, &digest[0]));
		let make = |seed: u64, param: &str| pass(format!("Lib.Make{n}({seed})"), &made, param);
		let value = match call.kind {
			Kind::Echo => {
				let (echoed, params) = lib(&format!("Echo{n}"));
				digest(format!("Lib.Echo{n}({})", make(seed, &params[0])), &echoed)
			}
			Kind::Lent | Kind::Peek => {
				let item = if call.kind == Kind::Lent { "Lent" } else { "Peek" };
				let (_, params) = lib(&format!("{item}{n}"));
				let arg = func_arg(&params[1]);
				format!("Lib.{item}{n}({seed}, v => {})", digest("v".into(), &arg))
			}
			Kind::Made => format!("Lib.Made{n}({seed}, s => Lib.Make{n}(s))"),
			Kind::Later => {
				let (later, params) = lib(&format!("Later{n}"));
				let output = later
					.strip_prefix("ValueTask<")
					.and_then(|t| t.strip_suffix('>'))
					.unwrap_or_else(|| panic!("Later{n} returns a ValueTask<T>, not {later}"));
				return format!(
					"\t\t{{\n\t\t\tvar v = await Lib.Later{n}({});\n\t\t\tConsole.WriteLine($\"{label} {{{}}}\");\n\t\t}}",
					make(seed, &params[0]),
					digest("v".into(), output)
				);
			}
			Kind::Try => {
				let (tried, _) = lib(&format!("Try{n}"));
				// The class `Try{n}` throws: two error types, such as `Vec<u8>` and `Bytes`, may
				// share one C# type.
				let at = source.find(&format!(" Try{n}(ulong seed)\n")).unwrap();
				let body = &source[at..at + source[at..].find("\n\t\t}\n").unwrap()];
				let thrown = body.split_once("if (r_ == 0)").expect("Try_N fails").1;
				let thrown = thrown.split_once("throw new ").expect("Try_N throws").1;
				let class = &thrown[..thrown.find('(').unwrap()];
				return format!(
					"\t\ttry\n\t\t{{\n\t\t\tvar v = Lib.Try{n}({seed});\n\t\t\tConsole.WriteLine($\"{label} ok {{{}}}\");\n\t\t}}\n\
					\t\tcatch ({class} e)\n\t\t{{\n\t\t\tConsole.WriteLine($\"{label} err {{{}}}\");\n\t\t}}",
					digest("v".into(), &tried),
					digest("e.Error".into(), &tried)
				);
			}
			// A value is passed by `ref`, which Rust writes back; an object is borrowed.
			Kind::Swap => {
				let (_, params) = lib(&format!("Swap{n}"));
				let by = if params[0].starts_with("ref ") { "ref " } else { "" };
				let ty = params[0].trim_start_matches("ref ");
				return format!(
					"\t\t{{\n\t\t\t{ty} v = Lib.Make{n}({seed});\n\t\t\tvar d = Lib.Swap{n}({by}v, {other});\n\
					\t\t\tConsole.WriteLine($\"{label} {{d}} {{{}}}\");\n\t\t}}",
					digest("v".into(), ty)
				);
			}
			Kind::Pair => {
				let (_, params) = lib(&format!("Pair{n}"));
				format!(
					"Lib.Pair{n}({}, {seed}, {})",
					make(seed, &params[0]),
					make(other, &params[2])
				)
			}
			Kind::Maybe => match seed % 2 {
				0 => format!("Lib.Maybe{n}(null)"),
				_ => {
					let (_, params) = lib(&format!("Maybe{n}"));
					format!("Lib.Maybe{n}({})", make(seed, &params[0]))
				}
			},
			Kind::Held => {
				let holder = format!("Holder{n}");
				let (_, new) = declared(&holder, "New");
				let (swapped, swap) = declared(&holder, "Swap");
				let (inner, _) = declared(&holder, "IntoInner");
				return format!(
					"\t\tusing (var h = {holder}.New({}))\n\t\t{{\n\t\t\tvar old = h.Swap({});\n\t\t\tvar d = h.Digest();\n\
					\t\t\tvar inner = h.IntoInner();\n\t\t\tConsole.WriteLine($\"{label} {{{}}} {{d}} {{{}}}\");\n\t\t}}",
					make(seed, &new[0]),
					make(other, &swap[0]),
					digest("old".into(), &swapped),
					digest("inner".into(), &inner)
				);
			}
			Kind::Sink => {
				if echoes.insert(n) {
					let interface = source
						.split(&format!("\tpublic interface Sink{n}\n\t{{\n"))
						.nth(1)
						.expect("the C# declares the sink");
					let echo = interface.lines().next().unwrap().trim().trim_end_matches(';');
					let _ = writeln!(
						sinks,
						"sealed class Echo{n} : Sink{n}\n{{\n\tpublic {echo}\n\t{{\n\t\tConsole.WriteLine(\"echoed\");\n\t\treturn v;\n\t}}\n}}\n"
					);
				}
				format!("Lib.Sink{n}({seed}, new Echo{n}())")
			}
		};
		format!("\t\tConsole.WriteLine($\"{label} {{{value}}}\");")
	});
	// The namespace is the crate's name in Pascal case, and a shape with no future awaits
	// nothing.
	let namespace = name[..1].to_uppercase() + &name[1..];
	let mut out = format!(
		"#nullable enable\n#pragma warning disable CS1998\n\nusing System;\nusing System.Collections.Generic;\nusing System.Threading.Tasks;\nusing {namespace};\nusing Rust2.Std;\n\n\
		{sinks}static class Program\n{{\n"
	);
	for (n, lines) in &shapes {
		let _ = writeln!(out, "\tstatic async Task Shape{n}()\n\t{{\n{lines}\t}}\n");
	}
	out.push_str("\tstatic async Task Main()\n\t{\n");
	for (n, _) in &shapes {
		let _ = writeln!(out, "\t\tawait Shape{n}();");
	}
	out.push_str("\t}\n}\n");
	out
}

/// The Dart driver, which prints each digest, a `U64`, unsigned. Each shape's calls are
/// a function of their own: in one `main` of the nightly set's 37,000 lines, the VM let
/// a `try350` exception its `on` clause names go uncaught, which alone it catches.
fn dart(built: &Built, calls: &[Call]) -> String {
	let name = built.name();
	let source = std::fs::read_to_string(built.out.join("dart/lib").join(format!("{name}.dart"))).unwrap();
	let mut sinks = String::new();
	// Each sink's class, defined by its first call the driver runs.
	let mut echoes = std::collections::BTreeSet::new();
	let mut body = String::new();
	let mut shapes = Vec::new();
	for call in calls {
		if shapes.last() != Some(&call.n) {
			if !shapes.is_empty() {
				body.push_str("}\n\n");
			}
			let _ = writeln!(body, "Future<void> shape{}() async {{", call.n);
			shapes.push(call.n);
		}
		// A seed as the `int` of its bits.
		let u = |seed: u64| format!("s.U64.fromBits({})", seed as i64);
		let Call { n, seed, .. } = *call;
		let other = call.other();
		let label = call.label();
		let make = |seed: u64| format!("s.make{n}({})", u(seed));
		let digest = |v: &str| format!("${{s.digest{n}({v}).toRadixString(10)}}");
		let value = match call.kind {
			Kind::Echo => format!("s.digest{n}(s.echo{n}({}))", make(seed)),
			Kind::Lent => format!("s.lent{n}({}, s.digest{n})", u(seed)),
			Kind::Peek => format!("s.peek{n}({}, s.digest{n})", u(seed)),
			Kind::Made => format!("s.made{n}({}, s.make{n})", u(seed)),
			Kind::Later => format!("s.digest{n}(await s.later{n}({}))", make(seed)),
			Kind::Try => {
				// What it throws: an exception holding the value, or the value, which is one.
				let declared = declaration(&source, &format!("try{n}("));
				let ty = declared.split_once(" try").unwrap().0;
				let at = source.find(declared).unwrap();
				let body_ = &source[at..at + source[at..].find("\n}\n").unwrap()];
				let thrown = body_.split_once("throw ").expect("try_N throws").1;
				let thrown = &thrown[..thrown.find(['(', '.']).unwrap()];
				let wraps = source.contains(&format!("\nfinal class {thrown} implements Exception {{\n\tfinal "));
				let (thrown, error) = match wraps {
					true => (thrown, "e.error"),
					false => (ty, "e"),
				};
				let _ = writeln!(
					body,
					"  try {{\n    final v = s.try{n}({});\n    print('{label} ok {}');\n  }} on s.{thrown} catch (e) {{\n    print('{label} err {}');\n  }}",
					u(seed),
					digest("v"),
					digest(error)
				);
				continue;
			}
			Kind::Swap => {
				// A value is passed in a `Mut`, which Rust writes back; an object is borrowed.
				let boxed = declaration(&source, &format!("swap{n}(")).contains("(Mut<");
				let (v, after) = match boxed {
					true => (format!("s.Mut({})", make(seed)), "v.value"),
					false => (make(seed), "v"),
				};
				let _ = writeln!(
					body,
					"  {{\n    final v = {v};\n    final d = s.swap{n}(v, {});\n    print('{label} ${{d.toRadixString(10)}} {}');\n  }}",
					u(other),
					digest(after)
				);
				continue;
			}
			Kind::Pair => format!("s.pair{n}({}, {}, {})", make(seed), u(seed), make(other)),
			Kind::Maybe => match seed % 2 {
				0 => format!("s.maybe{n}(null)"),
				_ => {
					// An `Option` shape's value is wrapped in the runtime's `Option`, as `maybe` takes
					// it inside another.
					let made = declaration(&source, &format!("make{n}("));
					let made = made.split_once(&format!(" make{n}(")).unwrap().0;
					match dart_options(made) {
						0 => format!("s.maybe{n}({})", make(seed)),
						k => format!("s.maybe{n}({})", dart_wrapped(k, &make(seed), 0)),
					}
				}
			},
			Kind::Held => {
				let _ = writeln!(
					body,
					"  {{\n    final h = s.Holder{n}({});\n    final old = h.swap({});\n    final d = h.digest();\n\
					\x20   final c = h.intoInner();\n    h.close();\n    print('{label} {} ${{d.toRadixString(10)}} {}');\n  }}",
					make(seed),
					make(other),
					digest("old"),
					digest("c")
				);
				continue;
			}
			Kind::Sink => {
				if echoes.insert(n) {
					let class = source
						.split(&format!("\nabstract class Sink{n} {{\n"))
						.nth(1)
						.expect("the Dart declares the sink");
					// Its types, the binding's own prefixed.
					let echo = class.lines().next().unwrap().trim().trim_end_matches(';');
					let mut prefixed = String::new();
					for (i, c) in echo.char_indices() {
						let starts = !echo[..i].ends_with(|p: char| p.is_alphanumeric() || p == '_' || p == '.');
						// `dart:core`'s, such as the `Map` a `HashMap` of `String` keys is.
						let core = ["String", "List", "Map", "Set"].iter().any(|core| {
							(echo[i..].strip_prefix(core))
								.is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
						});
						if starts && c.is_uppercase() && !core {
							prefixed.push_str("s.");
						}
						prefixed.push(c);
					}
					let echo = prefixed;
					let _ = writeln!(
						sinks,
						"final class Echo{n} extends s.Sink{n} {{\n  @override\n  {echo} {{\n    print('echoed');\n    return v;\n  }}\n}}\n"
					);
				}
				format!("s.sink{n}({}, Echo{n}())", u(seed))
			}
		};
		let _ = writeln!(body, "  print('{label} ${{({value}).toRadixString(10)}}');");
	}
	if !shapes.is_empty() {
		body.push_str("}\n\n");
	}
	let main: String = shapes.iter().map(|n| format!("  await shape{n}();\n")).collect();
	format!("import 'package:{name}/{name}.dart' as s;\n\n{sinks}{body}Future<void> main() async {{\n{main}}}\n")
}

/// How many `Option`s deep the Dart type `dt` is, as the binding spells `Option<T>` as `T?`,
/// and one inside another as a nullable of the runtime's `Option`, of the inner one's value.
fn dart_options(dt: &str) -> usize {
	match (
		dt.strip_prefix("Option<").and_then(|rest| rest.strip_suffix(">?")),
		dt.strip_suffix('?'),
	) {
		(Some(inner), _) => dart_options(inner) + 2,
		(None, Some(_)) => 1,
		(None, None) => 0,
	}
}

/// The Dart expression of the runtime's `Option` of `e`, a value of `k` `Option`s as the
/// binding spells them: its value is that of `k - 1` of them.
fn dart_wrapped(k: usize, e: &str, depth: usize) -> String {
	let v = format!("v{depth}");
	let some = match k {
		1 => v.clone(),
		// A nullable of the runtime's `Option` of `k - 2`, which is `k - 1` as the binding
		// spells them: a `None` its null.
		_ => {
			let x = format!("x{depth}");
			let value = match k {
				2 => x.clone(),
				_ => dart_wrapped(k - 2, &x, depth + 1),
			};
			format!("switch ({v}) {{ s.None() => null, s.Some(value: final {x}) => {value} }}")
		}
	};
	format!("switch ({e}) {{ final {v}? => s.Some({some}), _ => s.None() }}")
}

/// The web driver, run by Node over the module the export's `web` feature builds, which it
/// loads from `RUST2_WASM`: each digest, a `u64`, in decimal.
fn web(built: &Built, calls: &[Call]) -> String {
	let source = std::fs::read_to_string(built.out.join("web").join("index.ts")).unwrap();
	let mut holders = std::collections::BTreeSet::new();
	let mut body = String::new();
	for call in calls {
		let Call { n, seed, .. } = *call;
		let other = call.other();
		let label = call.label();
		let u = |seed: u64| format!("std.u64FromBig({seed}n)");
		let make = |seed: u64| format!("s.make{n}({})", u(seed));
		let digest = |v: &str| format!("${{dec(s.digest{n}({v}))}}");
		let value = match call.kind {
			Kind::Echo => format!("s.digest{n}(s.echo{n}({}))", make(seed)),
			Kind::Lent => format!("s.lent{n}({}, (v) => s.digest{n}(v))", u(seed)),
			Kind::Peek => format!("s.peek{n}({}, (v) => s.digest{n}(v))", u(seed)),
			Kind::Made => format!("s.made{n}({}, (seed) => s.make{n}(seed))", u(seed)),
			Kind::Later => format!("s.digest{n}(await s.later{n}({}))", make(seed)),
			Kind::Try => {
				let _ = writeln!(
					body,
					"{{\n\tconst r = s.try{n}({});\n\tprint(r.ok ? `{label} ok {}` : `{label} err {}`);\n}}",
					u(seed),
					digest("r.value"),
					digest("r.error")
				);
				continue;
			}
			Kind::Swap => {
				// A value is passed in a place, which Rust writes back; an object is borrowed.
				let declared = declaration(&source, &format!("swap{n}("));
				let (v, after) = match declared.contains("v: std.Place<") {
					// Typed as the parameter, so a `std.None` inside keeps its `unique symbol`.
					true => (
						format!(
							"{{ v: plain({}) }} satisfies Parameters<typeof s.swap{n}>[0]",
							make(seed)
						),
						"v.v",
					),
					false => (make(seed), "v"),
				};
				let _ = writeln!(
					body,
					"{{\n\tconst v = {v};\n\tconst d = s.swap{n}(v, {});\n\tprint(`{label} ${{dec(d)}} {}`);\n}}",
					u(other),
					digest(after)
				);
				continue;
			}
			Kind::Pair => format!("s.pair{n}({}, {}, {})", make(seed), u(seed), make(other)),
			Kind::Maybe => match (seed % 2, options(&built.krate.types[n])) {
				(0, _) => format!("s.maybe{n}(undefined)"),
				(_, 0) => format!("s.maybe{n}({})", make(seed)),
				// An option inside another is a `std.Option`, so `Some` of one holds it so.
				(_, k) => format!(
					"s.maybe{n}(some({}, {k}) as Parameters<typeof s.maybe{n}>[0])",
					make(seed)
				),
			},
			Kind::Held => {
				holders.insert(n);
				let _ = writeln!(
					body,
					"{{\n\tconst h = Holder{n}.new({});\n\tconst old = Holder{n}.swap(h, {});\n\tconst d = Holder{n}.digest(h);\n\
					\tconst c = Holder{n}.intoInner(h);\n\th[Symbol.dispose]();\n\tprint(`{label} {} ${{dec(d)}} {}`);\n}}",
					make(seed),
					make(other),
					digest("old"),
					digest("c")
				);
				continue;
			}
			Kind::Sink => format!(
				"s.sink{n}({}, {{ echo: (v) => {{ print(\"echoed\"); return v; }} }})",
				u(seed)
			),
		};
		let _ = writeln!(body, "print(`{label} ${{dec({value})}}`);");
	}
	let imports: String = holders
		.iter()
		.map(|n| format!("import * as Holder{n} from \"./web/Holder{n}.ts\";\n"))
		.collect();
	format!(
		"{WEB_HEAD}{imports}\nawait s.load(process.getBuiltinModule(\"node:fs\").readFileSync(process.env.RUST2_WASM!));\n\n{body}"
	)
}

/// How many options deep the Rust type `ty` is, through the boxes the binding sees through.
fn options(mut ty: &str) -> usize {
	let mut k = 0;
	loop {
		if let Some(rest) = ty.strip_prefix("Option<") {
			k += 1;
			ty = rest;
		} else if let Some(rest) = ty.strip_prefix("Box<") {
			ty = rest;
		} else {
			return k;
		}
	}
}

/// The web driver's head: what it imports, and Node's globals, which the binding's types
/// leave out.
const WEB_HEAD: &str = "import * as std from \"@rust2/std\";
import * as s from \"./web/index.ts\";

declare const process: {
	readonly env: Record<string, string | undefined>;
	getBuiltinModule(id: \"node:fs\"): { readFileSync(path: string): Uint8Array<ArrayBuffer> };
};

const print = (line: string) => console.log(line);

/** A `u64` in decimal. */
const dec = (v: std.u64) => (typeof v === \"number\" ? `${v}` : `${std.u64ToBig(v)}`);

/** `v` as a place holds it: the bytes Rust returned copied into arrays. */
type Plain<T> = T extends std.Bytes
	? Uint8Array<ArrayBuffer>
	: T extends readonly unknown[]
		? { -readonly [K in keyof T]: Plain<T[K]> }
		: T;

function plain<T>(v: T): Plain<T> {
	if (v instanceof std.Bytes) return v.slice() as Plain<T>;
	if (Array.isArray(v)) return v.map(plain) as Plain<T>;
	return v as Plain<T>;
}

/** `Some(v)` of `v`, an option `k` deep as the binding holds it: `undefined` is the `None`
 * of one, and an option inside another is a `std.Option`. */
function some(v: unknown, k: number): unknown {
	if (k === 0) return v;
	if (v === undefined) return std.None;
	if (k === 1) return { value: v };
	return { value: v === std.None ? undefined : some((v as { value: unknown }).value, k - 2) };
}

";

/// Build and run `language`'s driver of `built`, checking it against the native transcript.
fn round_trip(built: &Built, language: &str) {
	// The test that drew the shapes may have passed, its message captured: each failing one
	// names the seed again.
	if let Some(seed) = built.krate.drawn {
		eprintln!("shapes past the fixed set drawn from RUST2_SHAPES_SEED={seed}");
	}
	let name = built.name();
	let dir = built.dir(language);
	let exe = dir.join(format!("shapes{}", std::env::consts::EXE_SUFFIX));
	let transcript = match language {
		"web" => built.wasm_transcript(),
		_ => &built.krate.transcript,
	};
	let expected = built.expected(transcript);
	let calls: Vec<Call> = expected.iter().map(|(call, _)| *call).collect();
	let calls = &calls[..];
	let output = match language {
		"c" => {
			let main = dir.join("main.c");
			step::write(&main, c(built, calls));
			let include = built.out.join("include");
			let step = Step {
				stamp: &step::stamp(&exe),
				reads: &[&main, &include, &built.staticlib()],
				writes: &[&exe],
			};
			step.run(
				super::cc()
					.args(["-std=c23", "-pedantic", "-Wall", "-Wextra", "-Werror", "-I"])
					.arg(&include)
					.arg(&main)
					.arg(built.staticlib())
					.args(super::c_native(&built.native))
					.arg("-o")
					.arg(&exe),
			);
			run(&mut Command::new(&exe))
		}
		"cpp" => {
			let main = dir.join("main.cpp");
			step::write(&main, cpp(built, calls));
			// The api fixture's build, so MSVC's runner builds it with cl.
			let link = super::Link {
				include: built.out.join("include"),
				staticlib: built.staticlib(),
				native: &built.native,
				generated: None,
			};
			super::cxx(&link, 17, false, &main, &exe);
			run(&mut Command::new(&exe))
		}
		"kotlin" => {
			let main = dir.join("main.kt");
			step::write(&main, kotlin(built, calls));
			let classes = dir.join("classes");
			// The generated Kotlin, each of its files and the rust2.std package beside them.
			let generated = built.out.join("kotlin");
			let jar = PathBuf::from(super::coroutines());
			let step = Step {
				stamp: &step::stamp(&classes),
				reads: &[&main, &generated, &jar],
				writes: &[&classes],
			};
			step.run(
				// The nightly's binding is past what kotlinc's default heap of 512 MB compiles.
				super::kotlin_tool("kotlinc")
					.args(["-J-Xmx4g", "-Werror", "-cp"])
					.arg(&jar)
					.arg(&generated)
					.arg(&main)
					.arg("-d")
					.arg(&classes),
			);
			let mut classpath = classes.into_os_string();
			classpath.push(if cfg!(windows) { ";" } else { ":" });
			classpath.push(super::coroutines());
			run(super::kotlin_run()
				.arg(format!("-Djava.library.path={}", built.lib.display()))
				.arg("-cp")
				.arg(&classpath)
				.arg("MainKt"))
		}
		"python" => {
			let main = dir.join("main.py");
			step::write(&main, python(built, calls));
			run(
				Command::new(std::env::var_os("PYTHON").unwrap_or_else(|| "python3".into()))
					.args(["-P", "-X", "dev", "-W", "error"])
					.arg(&main)
					.env("PYTHONPATH", &built.python),
			)
		}
		"swift" => {
			let module = built.out.join("swift");
			let (generated, main) = (dir.join(format!("{name}.swift")), dir.join("main.swift"));
			step::copy(&module.join(format!("{name}.swift")), &generated);
			let source = std::fs::read_to_string(&generated).unwrap();
			step::write(&main, swift(calls, &source));
			let collections = super::swift_libs();
			let include = built.out.join("include");
			let step = Step {
				stamp: &step::stamp(&exe),
				reads: &[
					&generated,
					&main,
					&module,
					&include,
					&super::collections_dir(),
					&super::std_swift_dir(),
					&built.staticlib(),
				],
				writes: &[&exe],
			};
			step.run(
				super::swiftc(&module, 15)
					.args(["-swift-version", "6", "-module-name", "Shapes"])
					.arg(&generated)
					.arg(&main)
					.args(collections)
					.arg(built.staticlib())
					.args(&built.native)
					.arg("-o")
					.arg(&exe),
			);
			run(&mut Command::new(&exe))
		}
		"go" => {
			// The module apart from the program, which its build would otherwise read.
			let module = dir.join("module");
			let export = module.join("export");
			step::mirror(&built.out.join("go"), &export);
			let lib = super::go_staticlib(&built.out, &built.krate.dir.join("glue-go"), &name, built.staticlib());
			super::go_library(&lib, &export);
			let source = std::fs::read_to_string(export.join(&name).join(format!("{name}.go"))).unwrap();
			let rt = std::fs::read_to_string(export.join("rt").join("types.go")).unwrap_or_default();
			step::write(&module.join("main.go"), go(built, calls, &source, &rt));
			step::write(
				&module.join("go.mod"),
				format!("module shapestest\n\ngo 1.24\n\nrequire {name} v0.0.0\n\nreplace {name} => ./export\n"),
			);
			step::mirror(&super::go_std(), &module.join("std"));
			step::write(
				&module.join("go.work"),
				"go 1.24\n\nuse (\n\t.\n\t./export\n\t./std\n)\n",
			);
			let step = Step {
				stamp: &step::stamp(&exe),
				reads: &[&module, &lib],
				writes: &[&exe],
			};
			step.run(
				Command::new("go")
					.args(["build", "-o"])
					.arg(&exe)
					.current_dir(&module)
					.env("CGO_ENABLED", "1")
					.env("GOFLAGS", "-buildvcs=false")
					.env("GOTOOLCHAIN", "local"),
			);
			run(&mut Command::new(&exe))
		}
		"dart" => {
			let main = dir.join("main.dart");
			step::write(&main, dart(built, calls));
			let lib = built.lib.join(super::shared(&name));
			let dill = super::dart_compile(&name, &dir, &built.out.join("dart/lib"), &lib, &main, &[]);
			run(&mut super::dart_run(&dill, &[]))
		}
		"csharp" => {
			let main = dir.join("main.cs");
			step::write(&main, csharp(built, calls));
			let binding = built.out.join("csharp").join(format!("{name}.cs"));
			// As Unity's code, on CoreCLR: its callbacks delegates and its arithmetic checked.
			// Not the native library's name, `shapes.dll` on Windows, which .NET would find first.
			let unity = dir.join("net-unity").join("test.dll");
			let stubs = manifest_dir().join("tests/unity.cs");
			super::csc(super::Dotnet::NetUnity, &unity, &[&binding, &main, &stubs]);
			let ran = run(&mut super::dotnet_run(&unity, &[], &built.lib));
			built.check("C# as Unity's", &expected, &ran);
			let net = dir.join("net").join("test.dll");
			super::csc(super::Dotnet::Net, &net, &[&binding, &main]);
			run(&mut super::dotnet_run(&net, &[], &built.lib))
		}
		"web" => {
			let (module, _) = built.web();
			let main = dir.join("main.ts");
			step::mirror(&built.out.join("web"), &dir.join("web"));
			super::install_std(&dir);
			step::write(&main, web(built, calls));
			// Type-checked as a caller's project would be, then run by Node.
			let config = dir.join("tsconfig.json");
			step::write(&config, super::TSCONFIG.replace("\"api.ts\"", "\"main.ts\""));
			let checked = dir.join("checked");
			let web = dir.join("web");
			let std = dir.join("node_modules").join("@rust2").join("std");
			let step = Step {
				stamp: &step::stamp(&checked),
				reads: &[&main, &web, &config, &std],
				writes: &[],
			};
			step.run(Command::new("tsc").arg("-p").arg(&dir));
			run(Command::new("node")
				.arg("main.ts")
				.current_dir(&dir)
				.env("RUST2_WASM", module))
		}
		_ => unreachable!("no driver for {language}"),
	};
	built.check(language, &expected, &output);
}

/// The gate's subset of shapes, built once.
fn gated() -> &'static Built {
	static BUILT: std::sync::OnceLock<Built> = std::sync::OnceLock::new();
	super::step::once(&BUILT, "shapes", || build("shapes", &gate(), None))
}

/// The nightly's shapes, built once: the fixed set, then as many again drawn from the
/// day's seed.
fn sampled() -> &'static Built {
	static BUILT: std::sync::OnceLock<Built> = std::sync::OnceLock::new();
	super::step::once(&BUILT, "sampled", || {
		let mut all = shapes(SAMPLES);
		let seed = day_seed();
		eprintln!("the nightly's new shapes are drawn from seed {seed}: RUST2_SHAPES_SEED={seed} reproduces them");
		all.extend(drawn(seed, SAMPLES));
		build("sampled", &all, Some(seed))
	})
}

/// How many shapes the nightly samples from each seed.
const SAMPLES: usize = 64;

macro_rules! languages {
	($($language:ident),*) => {
		mod gate {
			$(
				#[test]
				fn $language() {
					super::round_trip(super::gated(), stringify!($language));
				}
			)*
		}

		mod nightly {
			$(
				#[test]
				#[ignore = "the nightly's: every sampled shape, just ffi shapes"]
				fn $language() {
					super::round_trip(super::sampled(), stringify!($language));
				}
			)*
		}
	};
}

languages!(c, cpp, kotlin, python, swift, go, dart, csharp, web);

/// A Go parameter list's parameters, split at the commas outside any brackets, as a generic
/// type's arguments hold commas of their own.
fn go_params(params: &str) -> Vec<&str> {
	let mut out = Vec::new();
	let (mut depth, mut start) = (0usize, 0);
	for (i, c) in params.char_indices() {
		match c {
			'[' | '(' => depth += 1,
			']' | ')' => depth -= 1,
			',' if depth == 0 => {
				out.push(params[start..i].trim());
				start = i + 1;
			}
			_ => {}
		}
	}
	out.push(params[start..].trim());
	out
}
