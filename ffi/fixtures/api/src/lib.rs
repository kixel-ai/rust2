//! Each construct rust2-ffi exports, for `tests/api.c` to drive through the C ABI.

use std::borrow::Cow;
use std::fmt;
use std::num::NonZero;
use std::ops::{Bound, Range, RangeBounds};
use std::sync::{Arc, Mutex, Weak};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use bytes::Bytes;
// Another crate's items, which the export follows this glob of its root to.
pub use dep::*;

/// The largest value a [`Counter`] reaches.
pub const LIMIT: u64 = 1000;

/// The largest `i64`, past what a binding's float holds exactly.
pub const FAR: i64 = i64::MAX;

/// The largest `usize` of a 64-bit target, past what a binding's float holds exactly: no
/// binding for a 32-bit target compiles it or reads it.
#[cfg(target_pointer_width = "64")]
pub const WORD: usize = usize::MAX;

/// The bytes of a WebAssembly page: a constant only wasm32 has, which a binding compiled
/// for another target lacks and one serving several refuses to read on another.
#[cfg(target_arch = "wasm32")]
pub const WASM_PAGE: u32 = 65536;

/// A point: a record, since every field is `pub`. Its docs reach the header, where a
/// comment such as `/* this */` must not close the header's own.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Point {
	pub x: i32,
	pub y: i32,
}

impl Point {
	/// The point moved by `dx` and `dy`.
	pub fn offset(&self, dx: i32, dy: i32) -> Point {
		Point {
			x: self.x + dx,
			y: self.y + dy,
		}
	}

	/// The origin's `x`: a static whose Kotlin name, `getX`, is also the JVM name of `x`'s
	/// getter, which a companion's `@JvmStatic` function would clash with.
	pub fn get_x() -> i32 {
		0
	}
}

/// A record that owns memory: its `free` releases the name.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
	pub name: String,
	pub at: Option<Point>,
	pub ttl: Option<Duration>,
}

impl Label {
	/// The name's first word and what follows it, if anything does, or the whole name where it
	/// has no word: each lent from the label.
	pub fn words(&self) -> Result<(&str, Option<&str>), &String> {
		match self.name.split_once(' ') {
			Some((first, rest)) => Ok((first, Some(rest))),
			None if self.name.is_empty() => Err(&self.name),
			None => Ok((&self.name, None)),
		}
	}
}

/// A note whose text may be present but empty, which crosses as itself, not as none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Note {
	pub text: Option<String>,
}

/// Whether `note` has text, even empty.
pub fn has_text(note: Note) -> bool {
	note.text.is_some()
}

/// A mark's count, its checked parameter named as its own C function, which no shim calling
/// it may hide.
pub fn marked(api_marked: &Mark) -> u64 {
	api_marked.count
}

/// A reading: a field of each scalar kind at the edge of its range, a nested record, and
/// text, so a binding that passes a record's scalars apart from its other fields passes each
/// exactly.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
	pub ok: bool,
	pub level: f32,
	pub ratio: f64,
	pub mark: char,
	pub shape: Shape,
	pub at: Point,
	pub note: String,
	pub count: u64,
	pub offset: i8,
	pub len: usize,
	pub tag: u16,
}

impl Reading {
	/// The reading after this one, by its `tag`.
	pub fn next(&self) -> Option<Reading> {
		reading(u32::from(u16::MAX - self.tag) + 1)
	}
}

/// The reading `n`, or none for 0.
pub fn reading(n: u32) -> Option<Reading> {
	(n != 0).then(|| Reading {
		ok: n % 2 == 1,
		level: -(n as f32) / 2.0,
		ratio: f64::MAX / f64::from(n),
		mark: char::from_u32(0x10FFFF - n).unwrap_or(char::REPLACEMENT_CHARACTER),
		shape: match n % 2 {
			1 => Shape::Circle,
			_ => Shape::Square,
		},
		at: Point {
			x: i32::MIN + n as i32,
			y: -(n as i32),
		},
		note: format!("reading {n}"),
		count: u64::MAX - u64::from(n),
		offset: i8::MIN.wrapping_add(n as i8),
		len: usize::MAX - n as usize,
		tag: u16::MAX - n as u16,
	})
}

/// The `Debug` form of `reading(n)`, or empty for none, which a binding compares its own
/// copy's with.
pub fn reading_debug(n: u32) -> String {
	reading(n).map_or_else(String::new, |r| format!("{r:?}"))
}

/// `reading`, or none, passed through Rust and back.
pub fn reading_echo(reading: Option<Reading>) -> Option<Reading> {
	reading
}

/// Counts `reading` up one and notes it, if there is one.
pub fn reading_bump(reading: &mut Option<Reading>) {
	if let Some(r) = reading {
		r.count = r.count.wrapping_add(1);
		r.note.push('+');
	}
}

/// Declares `crowded`, whose parameters take 243 of a JVM method's 255 slots, so flattening
/// its `Reading` would take 15 more: a binding that counts a `Stamp` as one slot, not the
/// two of the `long` it crosses as, flattens it past the limit.
macro_rules! crowded {
	($($n:ident)*) => {
		/// The sum of the reading's count, both stamps' millis, and every number.
		pub fn crowded(reading: Reading, a: Stamp, b: Stamp, $($n: u64),*) -> u64 {
			reading.count.wrapping_add(a.millis).wrapping_add(b.millis)$(.wrapping_add($n))*
		}
	};
}

crowded!(n0 n1 n2 n3 n4 n5 n6 n7 n8 n9 n10 n11 n12 n13 n14 n15 n16 n17 n18 n19 n20 n21 n22 n23 n24 n25 n26 n27 n28 n29 n30 n31 n32 n33 n34 n35 n36 n37 n38 n39 n40 n41 n42 n43 n44 n45 n46 n47 n48 n49 n50 n51 n52 n53 n54 n55 n56 n57 n58 n59 n60 n61 n62 n63 n64 n65 n66 n67 n68 n69 n70 n71 n72 n73 n74 n75 n76 n77 n78 n79 n80 n81 n82 n83 n84 n85 n86 n87 n88 n89 n90 n91 n92 n93 n94 n95 n96 n97 n98 n99 n100 n101 n102 n103 n104 n105 n106 n107 n108 n109 n110 n111 n112 n113 n114 n115 n116 n117 n118);

/// A plain enumeration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
	Circle = 1,
	Square = 4,
}

/// An enum with data.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
	Moved(Point),
	Named { name: String },
	Done,
}

/// An enum whose variants are named as types its Kotlin sealed class names: builtins,
/// the runtime's, and exported types, each of which a nested variant class would shadow.
#[derive(Clone, Debug, PartialEq)]
pub enum Clash {
	Point(Point),
	Shape(Shape),
	Event(Event),
	Double(f64),
	Float(f32),
	String(String),
	Int(i32),
	Boolean(bool),
	Native(u32),
	Bytes(Vec<u8>),
	Any,
	Unit,
	Waker,
	Mut,
	Pair(u8, u8),
	Stamp(i64),
	Moment(Moment),
}

impl Clash {
	/// The clash's point, if it has one.
	pub fn point(&self) -> Option<Point> {
		match self {
			Clash::Point(p) => Some(*p),
			_ => None,
		}
	}

	/// A double variant of `value`.
	pub fn of(value: f64) -> Clash {
		Clash::Double(value)
	}

	/// Its bytes, its text's or its own.
	pub fn bytes(&self) -> Vec<u8> {
		match self {
			Clash::Bytes(b) => b.clone(),
			Clash::String(s) => s.as_bytes().to_vec(),
			_ => Vec::new(),
		}
	}

	/// The reading of `kotlin`, whose float fields the sealed class reads back from their bits
	/// under a parameter named as the package of Kotlin's builtins.
	pub fn reading(&self, kotlin: u32) -> Reading {
		reading(kotlin).unwrap()
	}

	/// `java` with `kotlin` appended, and its old length through `kotlin`, under parameters
	/// named as the packages that qualify Kotlin's builtins and the JDK.
	pub fn listed(mut java: Vec<u32>, kotlin: &mut u32) -> Vec<Vec<u32>> {
		java.push(*kotlin);
		*kotlin = java.len() as u32 - 1;
		vec![java]
	}

	/// The double clash of `kotlin`, once `first` finishes in the caller's context, which the
	/// sealed class's body reaches under a parameter named as the package of Kotlin's builtins.
	pub async fn after(first: impl Future<Output = ()> + Send, kotlin: f64) -> Clash {
		first.await;
		Clash::Double(kotlin)
	}

	/// `lent` then `owned`, each of the byte parameters a sealed class's body names.
	pub fn joined(&self, lent: &[u8], owned: Vec<u8>, maybe: Option<Vec<u8>>) -> Vec<u8> {
		[lent, &owned, &maybe.unwrap_or_default()].concat()
	}

	/// `tag` with this clash's form, from a future that borrows both.
	#[expect(clippy::manual_async_fn, reason = "the non-`async` form a borrowing future takes")]
	pub fn tagged<'a>(&'a self, tag: &'a str) -> impl Future<Output = String> + 'a {
		async move { format!("{tag} {self:?}") }
	}

	/// A stamp `kotlin` milliseconds in, a value only Rust makes in a word, which the sealed
	/// class's body builds from its `Long` beside a `Stamp` variant that also takes one.
	pub fn stamp(&self, kotlin: u64) -> Stamp {
		Stamp::from_millis(kotlin)
	}

	/// Its moment, or `kotlin` ticks at a millisecond's rate: a value only Rust makes, past a
	/// word, which the sealed class's body builds beside its `Moment` variant.
	pub fn moment(&self, kotlin: u64) -> Moment {
		match self {
			Clash::Moment(m) => *m,
			_ => Moment::new(kotlin, 1000).unwrap(),
		}
	}

	/// A point clash at `api`, a parameter named as the Kotlin package that qualifies its type.
	pub fn at(api: Point) -> Clash {
		Clash::Point(api)
	}

	/// `text` with this clash's form and `n`, and `n` doubled through `out`.
	pub fn describe(&self, text: &str, n: u32, shape: Shape, out: &mut u32) -> String {
		*out = n * 2;
		format!("{text} {self:?} {n} {shape:?}")
	}
}

/// The counter's value once `first` finishes.
pub async fn after_counter(counter: &Counter, first: impl Future<Output = ()> + Send) -> u64 {
	first.await;
	counter.get()
}

/// A record whose field is named as the Kotlin package, which a qualifier in its methods'
/// bodies would resolve to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Packaged {
	pub api: u32,
}

impl Packaged {
	/// The point at `api` on both axes.
	pub fn point(&self) -> Point {
		Point {
			x: self.api as i32,
			y: self.api as i32,
		}
	}

	/// The shape of `api`'s parity.
	pub fn shape(&self) -> Shape {
		match self.api % 2 {
			0 => Shape::Square,
			_ => Shape::Circle,
		}
	}
}

/// An enum whose variant `Init` names an initializer in Swift, and the C union member
/// holding its data.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
	Init(u32),
	Done,
}

/// The stage after `stage`: `Init` counts down to `Done`.
pub fn advance(stage: Stage) -> Stage {
	match stage {
		Stage::Init(0) | Stage::Done => Stage::Done,
		Stage::Init(n) => Stage::Init(n - 1),
	}
}

/// The error a [`Counter`] returns.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
	Underflow { by: u64 },
	Overflow,
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Error::Underflow { by } => write!(f, "underflow by {by}"),
			Error::Overflow => write!(f, "overflow"),
		}
	}
}

/// A counter: an object, since its field is private. Clones share nothing.
#[derive(Clone, Debug, Default)]
pub struct Counter {
	value: u64,
	name: String,
}

impl Counter {
	pub fn new(name: &str, start: u64) -> Self {
		Self {
			value: start,
			name: name.to_string(),
		}
	}

	pub fn get(&self) -> u64 {
		self.value
	}

	/// The value plus ten `handle`s and `h`: parameters named as a binding's receiver and
	/// its held handle might be.
	pub fn offset(&self, handle: u64, h: u64) -> u64 {
		self.value + handle * 10 + h
	}

	/// The value plus `close`, consuming the counter: a parameter named as the method a
	/// binding closes it with might be.
	pub fn into_sum(self, close: u64) -> u64 {
		self.value + close
	}

	pub fn name(&self) -> &str {
		&self.name
	}

	pub fn add(&mut self, n: u64) -> Result<u64, Error> {
		match self.value.checked_add(n) {
			Some(v) if v <= LIMIT => {
				self.value = v;
				Ok(v)
			}
			_ => Err(Error::Overflow),
		}
	}

	pub fn sub(&mut self, n: u64) -> Result<u64, Error> {
		match self.value.checked_sub(n) {
			Some(v) => {
				self.value = v;
				Ok(v)
			}
			None => Err(Error::Underflow { by: n - self.value }),
		}
	}

	/// Whether this is the counter [`Registry::edit`] lends, by its address, which a handle
	/// lent for the call keeps.
	pub fn edited(&self) -> bool {
		std::ptr::from_ref(self) as usize == EDITING.load(std::sync::atomic::Ordering::Relaxed)
	}

	/// This count plus `other`'s, if any: an optional handle, lent shared.
	pub fn plus(&self, other: Option<&Counter>) -> u64 {
		self.value + other.map_or(0, |other| other.value)
	}

	/// This count, raised to `low`'s and lowered to `high`'s, each if any: two optional
	/// handles, lent shared.
	pub fn clamped(&self, low: Option<&Counter>, high: Option<&Counter>) -> u64 {
		let low = low.map_or(self.value, |low| self.value.max(low.value));
		high.map_or(low, |high| low.min(high.value))
	}

	/// [`Self::plus`], once [`yielded`] finishes: a future borrowing both handles meanwhile.
	pub async fn plus_later(&self, other: Option<&Counter>) -> u64 {
		yielded(0).await;
		self.plus(other)
	}

	/// Adds this count to `other`, if any: an optional handle, lent exclusively.
	pub fn add_to(&self, other: Option<&mut Counter>) -> bool {
		other.map(|other| other.value += self.value).is_some()
	}

	/// Consumes the counter.
	pub fn into_label(self, at: Option<Point>) -> Label {
		Label {
			name: self.name,
			at,
			ttl: None,
		}
	}

	pub fn rename(&mut self, name: impl Into<String>) {
		self.name = name.into();
	}

	/// Consumes the counter into two, the second holding what is above `at`: a tuple
	/// returns through one out pointer per element.
	pub fn split(self, at: u64) -> (Counter, Counter) {
		let above = self.value.saturating_sub(at);
		let below = Counter::new(&self.name, self.value - above);
		(below, Counter::new(&format!("{}+", self.name), above))
	}

	/// The counter and its value's low and high halves: a tuple of an object and an array
	/// of an element other than `u8`.
	pub fn halves(self) -> (Counter, [u32; 2]) {
		let halves = [self.value as u32, (self.value >> 32) as u32];
		(self, halves)
	}

	/// The counter and its value's halves in a list: a tuple whose C name `halves`' shares,
	/// though its Swift type differs.
	pub fn halves_listed(self) -> (Counter, Vec<u32>) {
		let (counter, halves) = self.halves();
		(counter, halves.to_vec())
	}
}

/// `named`'s counter and names, sorted: tuples of an object and a map whose C names share
/// one stem, though Swift holds one as a `Dictionary` and the other as a list.
pub fn names_sorted(
	named: (Counter, std::collections::HashMap<u32, String>),
) -> (Counter, std::collections::BTreeMap<u32, String>) {
	(named.0, named.1.into_iter().collect())
}

/// `named`'s counter and names as pairs, in order, if any: tuples beside `names_sorted`'s
/// that C names alike, in an `Option`, so each is a C struct.
pub fn names_listed(
	named: Option<(Counter, std::collections::BTreeMap<u32, String>)>,
) -> Option<(Counter, Vec<(u32, String)>)> {
	named.map(|(counter, names)| (counter, names.into_iter().collect()))
}

/// `outer`'s counters around its count, regrouped: tuples of objects nested in one another,
/// each of its own arity.
pub fn regroup(outer: (Counter, (Counter, u32))) -> (u32, (u32, Counter), Counter) {
	let (a, (b, n)) = outer;
	(n, (n, b), a)
}

/// What only Kotlin exports: a method taking the env of the Java thread calling.
impl Counter {
	/// The value plus `n` if `object` is a Java string, else the value, or an error for a
	/// null `object`: an env between parameters Kotlin passes.
	pub fn plus_if_string(&self, n: u64, env: &mut ::jni::Env, object: ::jni::objects::JObject) -> Result<u64, String> {
		if object.is_null() {
			return Err("the object is null".to_string());
		}
		let string = (env.is_instance_of(&object, ::jni::jni_str!("java/lang/String"))).map_err(|e| e.to_string())?;
		Ok(if string { self.value + n } else { self.value })
	}
}

/// Whether `a` and `b` are the same Java object, or both null: only Kotlin exports it,
/// passing the env of the thread calling.
pub fn same_object(
	a: ::jni::objects::JObject,
	env: &mut ::jni::Env,
	b: ::jni::objects::JObject,
) -> Result<bool, String> {
	env.is_same_object(&a, &b).map_err(|e| e.to_string())
}

/// Throws Java's `IllegalStateException("thrown")`, then returns `fail`'s error or a value:
/// either way, Kotlin gets the exception left pending, as a native method's caller does.
pub fn thrown(env: &mut ::jni::Env, fail: bool) -> Result<u64, String> {
	(env.throw_new(
		::jni::jni_str!("java/lang/IllegalStateException"),
		::jni::jni_str!("thrown"),
	))
	.map_err(|e| e.to_string())?;
	match fail {
		true => Err("failed".to_string()),
		false => Ok(1),
	}
}

/// A [`Logger`] for `sink`, after throwing Java's `IllegalStateException("logger")`: the
/// logger drops, closing `sink` in Kotlin, as Kotlin gets the exception.
pub fn thrown_logger(env: &mut ::jni::Env, sink: Box<dyn Log>) -> Result<Logger, String> {
	let thrown = env.throw_new(
		::jni::jni_str!("java/lang/IllegalStateException"),
		::jni::jni_str!("logger"),
	);
	// jni reports the exception it threw as an error.
	if let Err(e) = thrown
		&& !matches!(e, ::jni::errors::Error::JavaException)
	{
		return Err(e.to_string());
	}
	Ok(Logger::new(sink))
}

/// A facade module named as the jni crate is, whose items the glue reaches through the
/// facade, not jni.
pub mod jni {
	/// One, through a path whose first segment names the jni crate.
	pub fn one() -> u32 {
		1
	}
}

/// An impl lifetime its type does not take is the call's, as a method's own is.
impl<'a> Counter {
	/// Whether the counter is named `name`, which borrows C's text for the call.
	pub fn is(&self, name: &'a str) -> bool {
		self.name == name
	}
}

/// A tuple of one: its out pointer holds the counter, not the tuple.
pub fn only(counter: Counter) -> (Counter,) {
	(counter,)
}

/// `n` narrowed to each width, a tuple longer than any a language may name.
pub fn widths(n: u64) -> (u8, i16, u32, u64) {
	(n as u8, n as i16, n as u32, n)
}

/// The quotient and remainder, failing on a zero divisor.
pub fn divide(a: u64, b: u64) -> Result<(u64, u64), Error> {
	match b {
		0 => Err(Error::Overflow),
		b => Ok((a / b, a % b)),
	}
}

/// The unit corner, borrowed for good, failing unless `unit`: a borrowed tuple returns as
/// one value, not an out per element.
pub fn corner(unit: bool) -> Result<&'static (u32, u32), Error> {
	match unit {
		true => Ok(&(1, 1)),
		false => Err(Error::Overflow),
	}
}

/// [`corner`]'s, from a future.
pub async fn corner_later() -> &'static (u32, u32) {
	&(1, 1)
}

/// `n` narrowed as [`widths`] does, unless 0: a tuple inside an `Option` is a struct.
pub fn spread(n: u64) -> Option<(u8, i16, u32, u64)> {
	(n != 0).then(|| widths(n))
}

/// Where `needle` first starts in `haystack`, and its length, as moq-mux's
/// `find_start_code` returns it.
pub fn find(haystack: &[u8], needle: &[u8]) -> Option<(usize, usize)> {
	(haystack.windows(needle.len()))
		.position(|window| window == needle)
		.map(|at| (at, needle.len()))
}

/// Each point named by its index, with its shape: rows of tuples, as moq-net's stats
/// snapshots return them.
pub fn rows(points: &[Point]) -> Vec<(String, Shape, Point)> {
	(points.iter().enumerate())
		.map(|(i, p)| {
			let shape = match p.x == p.y {
				true => Shape::Square,
				false => Shape::Circle,
			};
			(format!("p{i}"), shape, *p)
		})
		.collect()
}

/// Counters by name, which takes each counter's handle in a tuple.
pub struct Board {
	counters: std::collections::BTreeMap<String, Counter>,
}

impl Board {
	pub fn new(counters: Vec<(String, Counter)>) -> Self {
		Self {
			counters: counters.into_iter().collect(),
		}
	}

	/// Each name and its counter in name order, each handle moved out of the board.
	pub fn into_counters(self) -> Vec<(String, Counter)> {
		self.counters.into_iter().collect()
	}

	/// Each name and its counter, highest first, as hang's `ranked`: each pair borrowed,
	/// so each crosses as a clone.
	pub fn ranked(&self) -> impl Iterator<Item = (&String, &Counter)> {
		let mut ranked: Vec<_> = self.counters.iter().collect();
		ranked.sort_by_key(|(_, counter)| std::cmp::Reverse(counter.get()));
		ranked.into_iter()
	}

	/// Its highest counter, through an `impl Trait` that captures no borrow of the board, so
	/// it crosses as the counter's handle.
	pub fn best(&self) -> impl Into<Counter> + use<> {
		(self.counters.values().max_by_key(|counter| counter.get()).cloned()).unwrap_or_default()
	}
}

/// Points by name and the ids in use, as hang's renditions and moq-mux's selections: a map
/// and a set, which cross as their items in order, each key once.
#[derive(Clone, Debug, PartialEq)]
pub struct Atlas {
	pub points: std::collections::BTreeMap<String, Point>,
	pub ids: std::collections::BTreeSet<u32>,
}

impl Atlas {
	/// It with `at` named `name`, replacing any point of that name.
	pub fn with(mut self, name: &str, at: Point) -> Self {
		self.points.insert(name.to_string(), at);
		self
	}
}

/// `text` as a port: another crate's error crosses as its message.
pub fn port(text: &str) -> Result<u16, std::num::ParseIntError> {
	text.parse()
}

/// A span: a record whose fields are tuples, one holding text.
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
	pub bounds: (u32, u32),
	pub named: Option<(String, Shape)>,
}

/// How far a span from `start` to `end` reaches: a function named as a type of its crate
/// that does not return it.
pub fn span(start: u32, end: u32) -> u32 {
	end - start
}

/// The span's two halves, each a tuple inside the tuple returned.
pub fn halves(span: &Span) -> ((u32, u32), (u32, u32)) {
	let (start, end) = span.bounds;
	let mid = start + (end - start) / 2;
	((start, mid), (mid, end))
}

/// `value` doubled: a tuple of one inside an `Option` keeps `None` apart from
/// `Some((None,))`.
pub fn doubled(value: Option<(Option<u32>,)>) -> Option<(Option<u32>,)> {
	value.map(|(n,)| (n.map(|n| n * 2),))
}

/// A title, for formal speech: a tuple of one borrowed string, whose C struct one of an
/// owned string shares.
pub fn title(formal: bool) -> Option<(&'static str,)> {
	formal.then_some(("Dr",))
}

/// `name`, unless empty: a tuple of one owned string.
pub fn named(name: &str) -> Option<(String,)> {
	(!name.is_empty()).then(|| (name.to_string(),))
}

/// `value` lent back: a borrowed tuple of one, returned as a clone, is a tuple, not its
/// element, as only a tuple returned whole is.
pub fn lent_back(value: &(Vec<u8>,)) -> &(Vec<u8>,) {
	value
}

/// `bytes` in a boxed tuple of one, which is a tuple too.
pub fn boxed_tuple(bytes: Vec<u8>) -> Box<(Vec<u8>,)> {
	Box::new((bytes,))
}

/// `pair` with its sides swapped: a tuple taken by value.
pub fn swapped(pair: (String, u32)) -> (u32, String) {
	(pair.1, pair.0)
}

/// A meter that is deliberately not `Clone`, as moq's group writers are, so a borrowed
/// return of one is lent from its owner's handle rather than cloned.
#[derive(Default)]
pub struct Meter(std::sync::atomic::AtomicU64);

impl Meter {
	/// Adds `n`, returning the new count: through `&self`, as a lent handle allows.
	pub fn add(&self, n: u64) -> u64 {
		self.0.fetch_add(n, std::sync::atomic::Ordering::Relaxed) + n
	}

	pub fn count(&self) -> u64 {
		self.0.load(std::sync::atomic::Ordering::Relaxed)
	}

	/// Sums both counts after yielding: a future holding two meters, which one lender may
	/// have lent.
	pub async fn sum_later(&self, other: &Meter) -> u64 {
		yielded(0).await;
		self.count() + other.count()
	}

	/// Zeroes the count: through `&mut self`, which a lent handle refuses.
	pub fn reset(&mut self) {
		*self.0.get_mut() = 0;
	}
}

/// Owns a meter it lends, and one in a field, lent as the method's is, and an optional one,
/// lent as `Some` of it.
#[derive(Default)]
pub struct Meters {
	first: Meter,
	pub last: Meter,
	pub spare: Option<Meter>,
}

impl Meters {
	pub fn new() -> Self {
		Self::default()
	}

	/// The first meter, lent: a handle to it lives until these meters are borrowed
	/// exclusively, moved out, or freed.
	pub fn first(&self) -> &Meter {
		&self.first
	}

	/// Replaces the first meter, borrowing these exclusively, which ends what `first` lent.
	pub fn clear(&mut self) {
		self.first = Meter::default();
	}
}

/// Holds counters and lends them: each borrowed return is a new handle to a clone.
#[derive(Default)]
pub struct Registry {
	pub first: Counter,
	last: Option<Counter>,
}

impl Registry {
	pub fn new(first: Counter) -> Self {
		Self { first, last: None }
	}

	pub fn last(&self) -> Option<&Counter> {
		self.last.as_ref()
	}

	pub fn push(&mut self, counter: Counter) {
		self.last = Some(counter);
	}

	/// The first counter lent to `edit` for the call, returning what `edit` does: a closure
	/// called only during the call, which C lends as a function.
	pub fn edit(&mut self, edit: impl FnOnce(&mut Counter) -> bool) -> bool {
		EDITING.store(
			std::ptr::from_ref(&self.first) as usize,
			std::sync::atomic::Ordering::Relaxed,
		);
		edit(&mut self.first)
	}
}

/// The address of the counter [`Registry::edit`] lends.
static EDITING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// A sheet a [`Draft`] edits in place: [`Ledger::edit`] lends the ledger exclusively until
/// the draft drops, as moq-mux's `catalog::Producer::modify` lends its catalog.
#[derive(Default)]
pub struct Ledger {
	sheet: Mutex<Sheet>,
	published: u32,
	sealed: bool,
}

impl Ledger {
	pub fn new() -> Self {
		Self::default()
	}

	/// A draft of the sheet, which borrows this ledger exclusively until it drops: fails
	/// once sealed.
	pub fn edit(&mut self) -> Result<Draft<'_>, Error> {
		if self.sealed {
			return Err(Error::Overflow);
		}
		Ok(Draft {
			sheet: self.sheet.lock().expect("a draft never panics holding the lock"),
			published: &mut self.published,
			edited: false,
		})
	}

	/// How many drafts published an edit.
	pub fn published(&self) -> u32 {
		self.published
	}

	/// The sheet's title, read through its lock.
	pub fn title(&self) -> String {
		self.sheet
			.lock()
			.expect("a draft never panics holding the lock")
			.title
			.clone()
	}

	/// Refuses every later draft.
	pub fn seal(&mut self) {
		self.sealed = true;
	}

	/// What this ledger published, which borrows it exclusively while any copy of the
	/// receipt lives, as a `&mut self` method's borrowing return does in Rust.
	pub fn receipt(&mut self) -> Receipt<'_> {
		Receipt(&self.published)
	}

	/// A receipt from a method bounded on its own borrow, by a trait that holds at every
	/// lifetime, so the lend still exports.
	pub fn noted<'a>(&'a mut self) -> Receipt<'a>
	where
		&'a mut Self: noted::Noted<'a>,
	{
		Receipt(&self.published)
	}

	/// Files `item` beside what the ledger published, generic over what counts itself.
	pub fn file<T: Totaled>(&mut self, item: T) -> Filed<'_, T> {
		Filed {
			published: &self.published,
			item,
		}
	}

	/// A tab on this ledger, holding its exclusive borrow in a field, as rustls's
	/// `ClientConfig::dangerous` does.
	pub fn tab(&mut self) -> Tab<'_> {
		Tab {
			ledger: self,
			label: "ledger",
		}
	}

	pub fn slip(&mut self) -> Slip<'_> {
		Slip {
			receipt: Receipt(&self.published),
			global: Receipt(&7),
			here: std::marker::PhantomData,
		}
	}
}

/// What [`Ledger::tab`] lends: fields holding borrows, which C reads through and never
/// assigns, lent where what they borrow is not `Clone`, and copied where it is.
#[non_exhaustive]
pub struct Tab<'a> {
	pub ledger: &'a mut Ledger,
	pub label: &'a str,
}

mod noted {
	/// Implemented for a borrow of a ledger of any lifetime.
	pub trait Noted<'a> {}

	impl<'a> Noted<'a> for &'a mut super::Ledger {}
}

/// A receipt kept on the thread that took it: `Clone` and not `Send`, with a field that
/// borrows what the slip borrows, so reading it would carry the ledger's borrow out, and
/// one that borrows only what lives as long as the program.
#[derive(Clone)]
pub struct Slip<'a> {
	pub receipt: Receipt<'a>,
	pub global: Receipt<'static>,
	here: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl Slip<'_> {
	pub fn count(&self) -> u32 {
		self.receipt.count()
	}
}

/// What a [`Ledger`] published, borrowed from it: `Send` and `Clone`, unlike a [`Draft`].
pub struct Receipt<'a>(&'a u32);

/// Bounded by what always holds, so proving `Receipt<'a>: Clone` asks nothing of `'a`.
impl<'a> Clone for Receipt<'a>
where
	Receipt<'a>: 'a,
{
	fn clone(&self) -> Self {
		Self(self.0)
	}
}

impl Receipt<'_> {
	pub fn count(&self) -> u32 {
		*self.0
	}
}

/// What a [`Draft`] derefs to: a title, and the lines written under it.
#[derive(Clone, Debug, Default)]
pub struct Sheet {
	pub title: String,
	lines: Vec<String>,
}

impl Sheet {
	pub fn new() -> Self {
		Self::default()
	}

	/// How many lines it holds.
	pub fn lines(&self) -> u32 {
		self.lines.len() as u32
	}

	/// Adds a line.
	pub fn write(&mut self, line: &str) {
		self.lines.push(line.to_string());
	}

	/// The sheet in a word, which a draft's own `describe` shadows, as in Rust.
	pub fn describe(&self) -> String {
		format!("sheet {}", self.title)
	}
}

/// An edit of a [`Ledger`]'s sheet, reached through `Deref` and `DerefMut`, and published
/// once it commits or drops if a `DerefMut` marked it, as moq-mux's `catalog::Guard` does.
/// Not `Send`, as the lock it holds is not.
pub struct Draft<'a> {
	sheet: std::sync::MutexGuard<'a, Sheet>,
	published: &'a mut u32,
	edited: bool,
}

impl Draft<'_> {
	/// Whether a `DerefMut` marked it, which a read through `Deref` does not.
	pub fn edited(&self) -> bool {
		self.edited
	}

	/// The draft in a word, shadowing its sheet's.
	pub fn describe(&self) -> String {
		format!("draft of {} lines", self.sheet.lines())
	}

	/// Publishes the edit, if any, returning how many the ledger published: the drop then
	/// publishes nothing.
	pub fn commit(mut self) -> u32 {
		self.publish();
		*self.published
	}

	fn publish(&mut self) {
		if std::mem::take(&mut self.edited) {
			*self.published += 1;
		}
	}
}

impl std::ops::Deref for Draft<'_> {
	type Target = Sheet;

	fn deref(&self) -> &Sheet {
		&self.sheet
	}
}

impl std::ops::DerefMut for Draft<'_> {
	fn deref_mut(&mut self) -> &mut Sheet {
		self.edited = true;
		&mut self.sheet
	}
}

impl Drop for Draft<'_> {
	fn drop(&mut self) {
		self.publish();
	}
}

/// Whether `draft` is marked: it must live as long as the program, which a draft
/// [`Ledger::edit`] lends never does, so passing one fails, as Rust refuses it.
pub fn lasting(draft: &Draft<'static>) -> bool {
	draft.edited
}

/// What `receipt` counts: its bound lets it live as long as the program, so passing one a
/// [`Ledger`] lends fails, as Rust refuses it.
pub fn stored<'a: 'static>(receipt: Receipt<'a>) -> u32 {
	receipt.count()
}

/// What `receipt` counts, through a bound that holds for any lifetime, so a [`Ledger`]'s
/// lent receipt moves in, and the ledger is free once it returns.
pub fn tallied<'a>(receipt: Receipt<'a>) -> u32
where
	Receipt<'a>: Clone,
{
	receipt.clone().count()
}

/// An item filed with a ledger, whose `Clone` asks that it outlive its borrow, as it always
/// does: an instance's erased lifetime stands beside the lend's.
pub struct Filed<'a, T> {
	published: &'a u32,
	item: T,
}

impl<'a, T: Clone> Clone for Filed<'a, T>
where
	Filed<'a, T>: 'a,
{
	fn clone(&self) -> Self {
		Self {
			published: self.published,
			item: self.item.clone(),
		}
	}
}

impl<T: Totaled + Clone> Filed<'_, T> {
	pub fn count(&self) -> u32 {
		*self.published + self.item.clone().total()
	}
}

/// What counts itself, implemented only for a receipt that lives as long as the program.
pub trait Totaled {
	fn total(self) -> u32;
}

impl Totaled for Receipt<'static> {
	fn total(self) -> u32 {
		self.count()
	}
}

/// What `totaled` counts: the instance a binding calls takes a receipt that lives as long
/// as the program, so passing one a [`Ledger`] lends fails.
pub fn summed_up<T: Totaled>(totaled: T) -> u32 {
	totaled.total()
}

/// What `receipt` counts: its bound implies it lives as long as the program, as `Any`'s
/// does, so passing one a [`Ledger`] lends fails too.
pub fn erased<'a>(receipt: Receipt<'a>) -> u32
where
	Receipt<'a>: std::any::Any,
{
	receipt.count()
}

/// A sheet with a tag, which derefs to the sheet: only `Pad<u8>` has a `describe` of its
/// own, which hides the sheet's, while `Pad<u16>`'s is the sheet's, as in Rust.
pub struct Pad<T> {
	sheet: Sheet,
	tag: T,
}

impl<T> std::ops::Deref for Pad<T> {
	type Target = Sheet;

	fn deref(&self) -> &Sheet {
		&self.sheet
	}
}

impl Pad<u8> {
	pub fn small() -> Self {
		Self {
			sheet: Sheet::new(),
			tag: 1,
		}
	}

	pub fn describe(&self) -> String {
		format!("pad {}", self.tag)
	}
}

impl Pad<u16> {
	pub fn wide() -> Self {
		Self {
			sheet: Sheet::new(),
			tag: 2,
		}
	}

	pub fn tag(&self) -> u16 {
		self.tag
	}

	/// A method named as the sheet's field, which hides no field: `title` still reaches the
	/// sheet's, as Rust's field access does.
	pub fn title(&self) -> u16 {
		self.tag
	}
}

mod layers {
	/// Between a layered sheet and its sheet: no path from the crate root names it, so it
	/// does not export, yet its `describe` hides the sheet's, as in Rust.
	pub struct Middle(pub(crate) super::Sheet);

	impl Middle {
		pub fn describe(&self) -> String {
			"middle".to_string()
		}
	}

	impl std::ops::Deref for Middle {
		type Target = super::Sheet;

		fn deref(&self) -> &super::Sheet {
			&self.0
		}
	}
}

/// A sheet behind a layer, which forwards what the layer does not hide.
pub struct Layered(layers::Middle);

impl Layered {
	pub fn new() -> Self {
		Self(layers::Middle(Sheet::new()))
	}
}

impl std::ops::Deref for Layered {
	type Target = layers::Middle;

	fn deref(&self) -> &layers::Middle {
		&self.0
	}
}

/// A named point, which derefs mutably to a record, whose fields it reaches.
pub struct Marker {
	point: Point,
	label: String,
}

impl Marker {
	pub fn new(label: &str, x: i32, y: i32) -> Self {
		Self {
			point: Point { x, y },
			label: label.to_string(),
		}
	}

	pub fn label(&self) -> String {
		self.label.clone()
	}

	/// A method sharing its path with the point's field, which the config leaves out alone.
	pub fn x(&self) -> i32 {
		self.point.x
	}

	/// A function without `self` sharing its path with the point's field, which the config
	/// leaves out alone too.
	pub fn y() -> i32 {
		0
	}
}

impl std::ops::Deref for Marker {
	type Target = Point;

	fn deref(&self) -> &Point {
		&self.point
	}
}

impl std::ops::DerefMut for Marker {
	fn deref_mut(&mut self) -> &mut Point {
		&mut self.point
	}
}

/// A name that may borrow its text: its only generic parameter is a lifetime, so a
/// handle holds `Name<'static>`, which borrows nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct Name<'a>(Cow<'a, str>);

impl Name<'_> {
	pub fn owned(text: String) -> Name<'static> {
		Name(Cow::Owned(text))
	}

	pub fn as_str(&self) -> &str {
		&self.0
	}

	/// `other` after this name, as a name that borrows neither.
	pub fn join(&self, other: &Name<'_>) -> Name<'static> {
		Name(Cow::Owned(format!("{}/{}", self.0, other.0)))
	}

	/// A name borrowing text that lives as long as the program, which a binding's string
	/// does once interned.
	pub fn borrowed(text: &'static str) -> Name<'static> {
		Name(Cow::Borrowed(text))
	}

	/// Whether both names borrow the same text, where it lies, not only equal text.
	pub fn shares(&self, other: &Name<'_>) -> bool {
		matches!((&self.0, &other.0), (Cow::Borrowed(a), Cow::Borrowed(b)) if std::ptr::eq(*a, *b))
	}

	/// Takes a parameter that must outlive the call, so a `String`, not a borrow of C's.
	pub fn rename(&mut self, text: impl AsRef<str> + Send + 'static) {
		self.0 = Cow::Owned(text.as_ref().to_string());
	}
}

/// The longer name: it takes only the lifetime of the names given, `'static` in a handle.
pub fn longer<'a>(a: Name<'a>, b: &Name<'a>) -> Name<'a> {
	match b.0.len() > a.0.len() {
		true => b.clone(),
		false => a,
	}
}

/// A name of no text. A lifetime only the return takes is the caller's to pick, so the
/// handle's `'static`.
pub fn unnamed<'a>() -> Name<'a> {
	Name(Cow::Borrowed(""))
}

/// The sum of a range.
pub fn total(range: Range<u64>) -> u64 {
	range.sum()
}

/// How far `start` reaches to `end`, past a `()` C does not pass.
pub fn reach(start: u32, _: (), end: u32) -> u32 {
	end - start
}

/// `v` times `by`, unless past `u128::MAX`.
pub fn scaled(v: u128, by: u64) -> Option<u128> {
	v.checked_mul(by.into())
}

/// Up to `N` numbers, as moq's `frame::Buffer` holds up to `N` frames: a const parameter
/// with a default, which exports at it and at each other value a signature names.
pub struct Batch<const N: usize = 4>(Vec<u32>);

impl<const N: usize> Batch<N> {
	/// An empty batch.
	pub fn new() -> Self {
		Self(Vec::new())
	}

	/// Append `v`, unless the batch already holds `N`.
	pub fn push(&mut self, v: u32) -> bool {
		let room = self.0.len() < N;
		if room {
			self.0.push(v);
		}
		room
	}

	/// How many numbers it holds at most.
	pub fn capacity(&self) -> usize {
		N
	}
}

/// A batch of two, an instance at a const argument other than the default.
pub fn pair() -> Batch<2> {
	Batch::new()
}

/// The sum of a batch's numbers, draining it: a const parameter at each instance's value.
pub fn drain<const N: usize>(batch: &mut Batch<N>) -> u64 {
	batch.0.drain(..).map(u64::from).sum()
}

/// Both batches' capacities: two const parameters, each at every instance's value.
pub fn capacities<const N: usize, const M: usize>(a: &Batch<N>, b: &Batch<M>) -> usize {
	a.capacity() + b.capacity()
}

/// Fill a batch with `v` until it holds `N`, lending what it holds: a future whose result
/// borrows a parameter, as moq's `group::Consumer::read_frames` does.
pub async fn fill<const N: usize>(batch: &mut Batch<N>, v: u32) -> &mut [u32] {
	while batch.push(v) {}
	&mut batch.0
}

/// A range, widened by `by` at each end.
pub fn widen(range: Range<u64>, by: u64) -> Range<u64> {
	range.start.saturating_sub(by)..range.end + by
}

/// The indices of a slice of `len`: a range of `usize`, a value class's fields Java reads
/// through getters.
pub fn indices(len: usize) -> Range<usize> {
	0..len
}

/// The bound just past `n`: a bound of `isize`.
pub fn beyond(n: isize) -> Bound<isize> {
	Bound::Excluded(n)
}

/// How many of `0..10` a range takes, in any of the forms `RangeBounds` takes.
pub fn count(range: impl RangeBounds<u64>) -> usize {
	(0..10).filter(|n| range.contains(n)).count()
}

/// The end a limit puts on a range: none for 0.
pub fn end(limit: u64) -> Bound<u64> {
	match limit {
		0 => Bound::Unbounded,
		limit => Bound::Excluded(limit),
	}
}

/// A range's two bounds, up to the end `limit` puts on it: returned whole, a tuple, not
/// the pair a `RangeBounds` parameter takes.
pub fn ends(limit: u64) -> (Bound<u64>, Bound<u64>) {
	(Bound::Included(0), end(limit))
}

/// `n` if below `limit`, or else the bounds it falls outside: an error is the pair a
/// `RangeBounds` parameter takes, not a tuple.
pub fn below(n: u64, limit: u64) -> Result<u64, (Bound<u64>, Bound<u64>)> {
	match n < limit {
		true => Ok(n),
		false => Err(ends(limit)),
	}
}

/// A record of a range and a bound, which C holds after the structs they are.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
	pub range: Range<u64>,
	pub end: Bound<u64>,
}

impl Window {
	pub fn contains(&self, n: u64) -> bool {
		self.range.contains(&n) && (Bound::Unbounded, self.end).contains(&n)
	}
}

/// A one-slot channel: its receive is a future that waits for a send.
#[derive(Clone, Default)]
pub struct Channel {
	state: Arc<Mutex<(Option<Bytes>, Option<Waker>, Option<Weak<Waker>>)>>,
}

/// What a poll registers, made from a task's waker: it wakes the task only while it lives,
/// as kio's `Waiter` does, so a future polling with one must keep it between polls.
pub struct Waiter(Arc<Waker>);

impl Waiter {
	pub fn new(waker: Waker) -> Self {
		Self(Arc::new(waker))
	}

	/// The waker it was made from: returned as a clone, which wakes the same task.
	pub fn waker(&self) -> &Waker {
		&self.0
	}

	/// A context of its waker: returned as that waker's clone.
	pub fn context(&self) -> Context<'_> {
		Context::from_waker(&self.0)
	}

	/// Poll `future` with its waker, as kio's `Waiter::poll_future` does: a poll of the
	/// waiter it is a method of, and of a future the caller lends, which exports as a future
	/// owning it.
	pub fn poll_future<F: Future + ?Sized>(&self, future: std::pin::Pin<&mut F>) -> Poll<F::Output> {
		future.poll(&mut self.context())
	}
}

/// Calls `poll` until it fails, returning its error: with `start`, then with each instant
/// it asks for, as if the clock reached it at once, or once its waiter is woken, with the
/// last one again. A closure its future keeps, as kio's `clock::drive` keeps one, over a
/// moment as kio's is over its own padding-free instant.
pub async fn drive<E>(start: Moment, mut poll: impl FnMut(Moment, &Waiter) -> Result<Option<Moment>, E> + Unpin) -> E {
	let mut now = start;
	std::future::poll_fn(move |cx| {
		let waiter = Waiter::new(cx.waker().clone());
		loop {
			match poll(now, &waiter) {
				Ok(Some(at)) => now = at,
				Ok(None) => return Poll::Pending,
				Err(err) => return Poll::Ready(err),
			}
		}
	})
	.await
}

#[cfg(not(target_arch = "wasm32"))]
/// A thread running a closure it keeps past the call that made it, which
/// [`Spawned::join`] waits on.
pub struct Spawned {
	thread: std::thread::JoinHandle<u32>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Spawned {
	pub fn new(task: impl FnOnce() -> u32 + Send + 'static) -> Self {
		Self {
			thread: std::thread::spawn(task),
		}
	}

	/// What the closure returned.
	pub fn join(self) -> u32 {
		self.thread.join().expect("the thread finishes")
	}
}

/// What `make` returns for `n`, as kio's `Waiter::batch` returns its closure's: a type
/// parameter no bound fixes.
pub fn made<R>(n: u32, make: impl FnOnce(u32) -> R) -> R {
	make(n)
}

/// How many times a [`Ticket`]'s `Clone` ran.
static TICKET_CLONES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// A `Copy` value whose `Clone` counts its calls, which a closure taking or returning one
/// never runs, as Rust copies it instead.
#[derive(Copy, Debug, PartialEq)]
pub struct Ticket {
	number: u32,
}

#[expect(clippy::expl_impl_clone_on_copy, reason = "the count shows a copy never clones")]
impl Clone for Ticket {
	fn clone(&self) -> Self {
		TICKET_CLONES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
		*self
	}
}

impl Ticket {
	pub fn new(number: u32) -> Self {
		Self { number }
	}

	pub fn number(&self) -> u32 {
		self.number
	}

	/// Named as `Object`'s final `wait()`, which Kotlin's value class member, a static of
	/// another name on the JVM, keeps without `@JvmName`, which it cannot take, as Java's
	/// static `wait(Ticket)` does.
	pub fn wait(&self) {}

	/// How many times any ticket's `Clone` ran.
	pub fn clones() -> u32 {
		TICKET_CLONES.load(std::sync::atomic::Ordering::Relaxed)
	}
}

/// Each name and its ticket, as given, so a binding passes back what it returned.
pub fn tickets(entries: Vec<(String, Ticket)>) -> Vec<(String, Ticket)> {
	entries
}

/// The ticket `swap` returns for `ticket`.
pub fn reissue(ticket: Ticket, swap: impl Fn(Ticket) -> Ticket) -> Ticket {
	swap(ticket)
}

/// The ticket `swap` returns for a lent `ticket`, which Go spells as `reissue`'s closure.
pub fn reissue_lent(ticket: &Ticket, swap: impl Fn(&Ticket) -> Ticket) -> Ticket {
	swap(ticket)
}

/// A record holding a `Copy` handle, so its `PartialEq` and `Debug` check that handle.
#[derive(Clone, Debug, PartialEq)]
pub struct Seat {
	pub mark: Mark,
	pub row: u32,
}

/// The seat in `row` for `mark`.
pub fn seat(mark: Mark, row: u32) -> Seat {
	Seat { mark, row }
}

/// The seat of the first row, lent from the seats: a list holding checked `Copy` handles.
pub fn front_seat(seats: &[Seat]) -> Option<&Seat> {
	seats.iter().min_by_key(|seat| seat.row)
}

impl Seat {
	/// Its mark's count: a record's method whose receiver holds a checked object.
	pub fn count(&self) -> u64 {
		self.mark.count
	}
}

/// The counter's value plus the count of each mark beside it: a counter moved in beside
/// copied checked objects, alone and held in a record and an enum.
pub fn admit(entry: (Counter, Mark, Seat, Choice)) -> u64 {
	let (counter, mark, seat, choice) = entry;
	counter
		.value
		.wrapping_add(mark.count)
		.wrapping_add(seat.mark.count)
		.wrapping_add(choose(choice))
}

/// A mark picked, or none: a data enum with an empty variant beside a checked object.
pub enum Choice {
	Empty,
	Picked(Mark),
}

/// The count of the mark picked, or 0.
pub fn choose(choice: Choice) -> u64 {
	match choice {
		Choice::Empty => 0,
		Choice::Picked(mark) => mark.count,
	}
}

/// A mark and a payload: a record holding a checked handle beside a buffer.
pub struct Parcel {
	pub mark: Mark,
	pub payload: Bytes,
}

/// Each count and each payload's length, summed: a checked mark beside bytes in a tuple
/// and in a record lent, and bytes beside a moved counter, so a call a failed check
/// refuses frees every buffer it was given.
pub fn heft(marked: (Mark, Bytes), lent: &Parcel, moved: (Counter, Bytes)) -> u64 {
	let (mark, bytes) = marked;
	let (counter, more) = moved;
	let lengths = bytes.len() + lent.payload.len() + more.len();
	mark.count + lent.mark.count + counter.value + lengths as u64
}

/// Both counters' values, or an error once they overflow: moved parameters named as what
/// a binding's own cleanup might bind, an exception `e` and a lambda's `it`.
pub fn spend(e: Counter, it: Counter) -> Result<u64, String> {
	e.value.checked_add(it.value).ok_or_else(|| "overflow".to_string())
}

/// An enum named as the runtime's status, whose constants C would name as its statuses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
	Moved,
	Kept,
}

/// Whether `status` is `Kept`.
pub fn is_kept(status: Status) -> bool {
	status == Status::Kept
}

/// What `check` returns, a closure with no value but its error.
pub fn attempt(check: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
	check()
}

/// The last `len` bytes of `file`, and where they start, which it seeks back to: a reader
/// the caller implements, lent for the call, as moq-mux's `container::mp4::repair` takes.
pub fn tail<F: std::io::Read + std::io::Seek>(file: &mut F, len: u64) -> std::io::Result<(Vec<u8>, u64)> {
	use std::io::SeekFrom;
	let end = file.seek(SeekFrom::End(0))?;
	file.seek(SeekFrom::Start(end.saturating_sub(len)))?;
	let mut tail = Vec::new();
	file.read_to_end(&mut tail)?;
	let start = file.seek(SeekFrom::Current(-(tail.len() as i64)))?;
	Ok((tail, start))
}

/// Where seeking `file` to `at` from its start lands: any `u64`, as `Cursor` takes.
pub fn seek_to<F: std::io::Read + std::io::Seek>(file: &mut F, at: u64) -> std::io::Result<u64> {
	file.seek(std::io::SeekFrom::Start(at))
}

impl Channel {
	pub fn new() -> Self {
		Self::default()
	}

	/// Drop any payload not yet received. Exclusive, so it cannot run while a receive
	/// borrows the channel.
	pub fn clear(&mut self) {
		self.state.lock().unwrap().0 = None;
	}

	pub fn send(&self, payload: Bytes) {
		let mut state = self.state.lock().unwrap();
		state.0 = Some(payload);
		if let Some(waker) = state.1.take() {
			waker.wake();
		}
		if let Some(waiter) = state.2.take().and_then(|waiter| waiter.upgrade()) {
			waiter.wake_by_ref();
		}
	}

	/// Sends from another thread, before it returns, so the wake lands from that thread, as
	/// an async runtime's worker wakes a task.
	#[cfg(not(target_arch = "wasm32"))]
	pub fn send_from_thread(&self, payload: Bytes) {
		std::thread::scope(|scope| {
			scope.spawn(|| self.send(payload));
		});
	}

	/// The next payload sent, waiting for it.
	pub async fn recv(&self) -> Bytes {
		std::future::poll_fn(|cx| {
			let mut state = self.state.lock().unwrap();
			match state.0.take() {
				Some(payload) => Poll::Ready(payload),
				None => {
					state.1 = Some(cx.waker().clone());
					Poll::Pending
				}
			}
		})
		.await
	}

	/// Wakes `waker` on the next send, keeping it until then, as a driver's poll keeps the
	/// waker it is given.
	pub fn notify(&self, waker: Waker) {
		self.state.lock().unwrap().1 = Some(waker);
	}

	/// Sends at once, as a function that is not `async` runs when called, and returns a
	/// future that borrows nothing.
	pub fn send_later(&self, payload: Bytes) -> impl Future<Output = ()> + use<> {
		self.send(payload);
		std::future::ready(())
	}

	/// Sends `tag` at once, as a function that is not `async` runs when called, and returns a
	/// future that borrows this channel and `tag`: what it next receives, after `tag`.
	pub fn tagged<'a>(&'a self, tag: &'a str) -> impl Future<Output = String> + 'a {
		self.send(Bytes::copy_from_slice(tag.as_bytes()));
		async move {
			let payload = self.recv().await;
			format!("{tag} {}", String::from_utf8_lossy(&payload))
		}
	}

	/// Sends the sum of `items`, if any, at once, and returns a future that borrows them:
	/// their count once this channel next receives.
	pub fn itemized<'a>(&'a self, items: Option<&'a [u32]>) -> impl Future<Output = usize> + 'a {
		let sum: u32 = items.unwrap_or_default().iter().sum();
		self.send(Bytes::copy_from_slice(&sum.to_le_bytes()));
		async move {
			self.recv().await;
			items.map_or(0, <[u32]>::len)
		}
	}

	/// `recv`'s poll, which does not map: left out, since `recv` exports as a future.
	pub fn poll_recv(&self, cx: &mut std::task::Context<'_>) -> Poll<Bytes> {
		let mut state = self.state.lock().unwrap();
		match state.0.take() {
			Some(payload) => Poll::Ready(payload),
			None => {
				state.1 = Some(cx.waker().clone());
				Poll::Pending
			}
		}
	}

	/// The next payload, waiting for it through `waiter`: a poll with no async twin, which
	/// exports as a future.
	pub fn poll_take(&self, waiter: &Waiter) -> Poll<Bytes> {
		let mut state = self.state.lock().unwrap();
		match state.0.take() {
			Some(payload) => Poll::Ready(payload),
			None => {
				state.2 = Some(Arc::downgrade(&waiter.0));
				Poll::Pending
			}
		}
	}

	/// The next payload's length past `extra`, failing once it is empty: a poll through a
	/// context, of `&mut self`, which passes `extra` again at each poll.
	pub fn poll_measure(&mut self, cx: &mut Context<'_>, extra: usize) -> Poll<Result<usize, Error>> {
		let mut state = self.state.lock().unwrap();
		match state.0.take() {
			Some(payload) if payload.is_empty() => Poll::Ready(Err(Error::Underflow { by: 1 })),
			Some(payload) => Poll::Ready(Ok(payload.len() + extra)),
			None => {
				state.1 = Some(cx.waker().clone());
				Poll::Pending
			}
		}
	}

	/// Wakes the context's task on the next send, as `notify` wakes its waker: C passes the
	/// waker the context is made of, and nothing for the `()` before it.
	pub fn listen(&self, _: (), cx: &Context<'_>) {
		self.state.lock().unwrap().1 = Some(cx.waker().clone());
	}

	/// The next payload and its length: a future's tuple is written through its poll's
	/// out pointers.
	pub async fn recv_sized(&self) -> (Bytes, usize) {
		let payload = self.recv().await;
		let len = payload.len();
		(payload, len)
	}

	/// Fails once the payload is empty.
	pub async fn recv_nonempty(&self) -> Result<Bytes, Error> {
		match self.recv().await {
			payload if payload.is_empty() => Err(Error::Underflow { by: 1 }),
			payload => Ok(payload),
		}
	}

	/// What this channel receives from now on, as a stream.
	pub fn feed(&self) -> Feed {
		Feed(self.clone())
	}
}

/// What a channel receives, as a stream each binding iterates in its language's own
/// protocol: each payload, ending at an empty one and failing at `!`.
pub struct Feed(Channel);

impl Feed {
	/// The next payload, waiting for it: `None` at an empty one, and an error at `!`.
	/// Dropped while it waits, it loses nothing, since only the poll returning a payload
	/// takes it.
	pub async fn next(&mut self) -> Result<Option<Bytes>, Error> {
		match self.0.recv().await {
			payload if payload.is_empty() => Ok(None),
			payload if payload == "!" => Err(Error::Overflow),
			payload => Ok(Some(payload)),
		}
	}
}

/// Counts down to 1, then ends: a stream each binding iterates in its language's own
/// protocol, whose every count pends once first.
pub struct Countdown {
	left: u32,
	told: Option<Box<dyn Log>>,
}

impl Countdown {
	pub fn new(from: u32) -> Self {
		Self { left: from, told: None }
	}

	/// A countdown telling `log` each count in the poll that returns it, so a binding's
	/// adapter sees a callback in the poll that finishes its call.
	pub fn told(from: u32, log: Box<dyn Log>) -> Self {
		Self {
			left: from,
			told: Some(log),
		}
	}

	/// The next count, or `None` past 1: each pends once and wakes itself first, so the
	/// adapter waits on a wake between items.
	pub async fn next(&mut self) -> Option<u32> {
		let mut pended = false;
		std::future::poll_fn(|cx| {
			if !std::mem::replace(&mut pended, true) {
				cx.waker().wake_by_ref();
				return Poll::Pending;
			}
			Poll::Ready(())
		})
		.await;
		let count = self.left;
		self.left = count.saturating_sub(1);
		if let Some(log) = &self.told {
			log.log(0, &format!("count {count}"));
		}
		(count > 0).then_some(count)
	}
}

/// A countdown whose `next` is deprecated, as is each binding's adapter calling it, so a
/// binding that refuses a use of what is deprecated still builds.
pub struct Retired(Countdown);

impl Retired {
	pub fn new(from: u32) -> Self {
		Self(Countdown::new(from))
	}

	/// The next count, or `None` past 1.
	#[deprecated(note = "count with [`Countdown`]")]
	pub async fn next(&mut self) -> Option<u32> {
		self.0.next().await
	}
}

/// `n` halved if even, at once: a future whose output may be `None`.
pub async fn halved(n: u32) -> Option<u32> {
	n.is_multiple_of(2).then_some(n / 2)
}

/// `value`, on its third poll: each before wakes its waker before it returns pending, so
/// the wake lands before the poller waits for one, even past a first poll Kotlin makes
/// with no waker.
pub async fn yielded(value: u32) -> u32 {
	let mut polls = 0;
	std::future::poll_fn(|cx| {
		polls += 1;
		if polls == 3 {
			return Poll::Ready(());
		}
		cx.waker().wake_by_ref();
		Poll::Pending
	})
	.await;
	value
}

/// `value` doubled once `first` finishes: an `async fn` polling a future the caller
/// implements until it is done.
pub async fn after(first: impl Future<Output = ()> + Send, value: u32) -> u32 {
	first.await;
	value * 2
}

/// What `future` produces, awaited: an infallible `async fn` whose output is its input's.
pub async fn awaited<F: IntoFuture>(future: F) -> F::Output {
	future.await
}

/// As `awaited`, with a bound restating what `IntoFuture` holds of the future `future`
/// becomes, besides that it is `Send`.
pub async fn awaited_send<F: IntoFuture>(future: F) -> F::Output
where
	F::IntoFuture: Future<Output = F::Output> + Send,
{
	future.await
}

/// What `future` counted, widened and doubled: a future of a primitive the caller implements,
/// whose output Rust reads.
pub async fn widened(future: impl Future<Output = u32> + Send) -> u64 {
	u64::from(future.await) * 2
}

/// The text `future` produces, quoted with its length: a future of a string the caller hands
/// Rust, through a bound on `IntoFuture`.
pub async fn quoted<F: IntoFuture<Output = String>>(future: F) -> String {
	let text = future.await;
	format!("{text:?} ({})", text.len())
}

/// Where and for how long the label `future` produces holds: a future of a record that owns
/// memory.
pub async fn located(future: impl Future<Output = Label> + Send) -> String {
	let label = future.await;
	format!("{} at {:?} for {:?}", label.name, label.at, label.ttl)
}

/// The name and count of the counter `future` produces: a future of an object, whose handle
/// the caller moves into Rust.
pub async fn adopted(future: impl Future<Output = Counter> + Send) -> String {
	let counter = future.await;
	format!("{} {}", counter.name(), counter.get())
}

/// Where `future` placed a point, or why it could not: a future of a `Result`, whose error
/// Rust reads too.
pub async fn placed(future: impl Future<Output = Result<Point, Error>> + Send) -> String {
	match future.await {
		Ok(point) => format!("({}, {})", point.x, point.y),
		Err(error) => format!("error {error}"),
	}
}

/// One, once `future` succeeded, or its error: a future of a `Result` of `()`, whose error
/// Rust hands back.
pub async fn verified(future: impl Future<Output = Result<(), Error>> + Send) -> Result<u32, Error> {
	future.await?;
	Ok(1)
}

/// How many bytes `future` produced and their sum: a future of a byte buffer the caller hands
/// Rust.
pub async fn framed(future: impl Future<Output = Vec<u8>> + Send) -> String {
	let bytes = future.await;
	format!(
		"{} bytes summing {}",
		bytes.len(),
		bytes.iter().map(|&b| u32::from(b)).sum::<u32>()
	)
}

/// The same of `bytes::Bytes`, which C passes as it passes a `Vec<u8>`, yet is a type of its
/// own.
pub async fn chunked(future: impl Future<Output = bytes::Bytes> + Send) -> String {
	let bytes = future.await;
	format!(
		"{} bytes summing {}",
		bytes.len(),
		bytes.iter().map(|&b| u32::from(b)).sum::<u32>()
	)
}

/// The bounds and length of the range `future` produced, boxed: a future of a box, whose
/// output is a type apart from the range's own.
pub async fn spanned(future: impl Future<Output = Box<std::ops::Range<u32>>> + Send) -> String {
	let range = future.await;
	format!("{}..{} of {}", range.start, range.end, range.len())
}

/// A needle's level: a generic record whose only instance a future's output names.
pub struct Needle<T> {
	pub level: T,
}

/// Half the level of the needle `future` produced: a future of an instance no other export
/// names, holding an `f32`.
pub async fn gauged(future: impl Future<Output = Needle<f32>> + Send) -> String {
	let needle = future.await;
	format!("{}", needle.level / 2.0)
}

static STARTS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// `future`, counted in `starts` as the call is made, before any poll: a function that is
/// not `async` starting work the caller cannot take back.
pub fn started<F: IntoFuture>(future: F) -> impl Future<Output = F::Output> {
	STARTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
	future.into_future()
}

/// How many calls of `started` were made.
pub fn starts() -> u32 {
	STARTS.load(std::sync::atomic::Ordering::Relaxed)
}

/// What `future` produces, under `label`, which the call lends: an infallible `async fn`
/// whose output is its input's, beside an argument a binding wraps for the call.
pub async fn labeled<F: IntoFuture>(label: &str, future: F) -> F::Output {
	let _ = label.len();
	future.await
}

/// What `second` produces, once `first` finished, whose output Rust drops: two inputs of
/// outputs of their own.
pub async fn both<A: IntoFuture, B: IntoFuture>(first: A, second: B) -> B::Output {
	first.await;
	second.await
}

/// How many futures ran: one, taking `fallback` of the same output, so the future produces
/// what Rust also takes from the caller.
pub async fn consume<F: Future>(future: F, fallback: F::Output) -> u32 {
	drop(fallback);
	future.await;
	1
}

/// Runs `future` until it pends more than `polls` times, which fails with `Overflow`: a
/// function that is not `async` returning a future made of the caller's, as kio's
/// `clock::timeout` is.
pub fn within<F: IntoFuture>(polls: u32, future: F) -> Within<F::IntoFuture> {
	within_at(Stamp::from_millis(0), Stamp::from_millis(u64::from(polls)), future)
}

/// Run the input until the deadline on a test clock that advances one millisecond per pending poll.
pub fn within_at<F: IntoFuture>(now: Stamp, deadline: Stamp, future: F) -> Within<F::IntoFuture> {
	Within {
		future: Box::pin(future.into_future()),
		left: deadline.millis.saturating_sub(now.millis),
	}
}

/// The future [`within`] returns.
pub struct Within<F> {
	future: std::pin::Pin<Box<F>>,
	left: u64,
}

impl<F: Future> Future for Within<F> {
	type Output = Result<F::Output, Error>;

	fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
		if let Poll::Ready(output) = self.future.as_mut().poll(cx) {
			return Poll::Ready(Ok(output));
		}
		if self.left == 0 {
			return Poll::Ready(Err(Error::Overflow));
		}
		self.left -= 1;
		Poll::Pending
	}
}

/// A time: `Copy` with a private field, so a value only Rust makes, copied across, and
/// ordered with a default, as moq's `Timescale` is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Stamp {
	millis: u64,
}

/// `at` where it is past `deadline`, or else an error of `deadline`, which only Rust makes,
/// as moq's `clock::Elapsed` is.
pub fn past(at: Stamp, deadline: Stamp) -> Result<Stamp, Stamp> {
	match at > deadline {
		true => Ok(at),
		false => Err(deadline),
	}
}

/// `n` where it is odd, or else an error of `n`.
pub fn odd(n: u32) -> Result<u32, u32> {
	match n % 2 {
		1 => Ok(n),
		_ => Err(n),
	}
}

impl Stamp {
	pub fn from_millis(millis: u64) -> Self {
		Self { millis }
	}

	pub fn secs(self) -> u64 {
		self.millis / 1000
	}

	/// It rounded down to whole seconds, through an `impl Trait`, so it crosses as its bytes.
	pub fn whole(self) -> impl Into<Stamp> + use<> {
		Self {
			millis: self.millis / 1000 * 1000,
		}
	}

	pub fn later(self, other: Stamp) -> bool {
		self.millis > other.millis
	}
}

/// A time on a clock of its own rate, as moq's `Timestamp`: `Copy` with private fields, past
/// a word on every target, and never all zero bytes, so only a value Rust made may cross.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
	ticks: u64,
	rate: std::num::NonZero<u64>,
}

impl Moment {
	/// `ticks` of `rate` a second, or none at a rate of zero.
	pub fn new(ticks: u64, rate: u64) -> Option<Self> {
		std::num::NonZero::new(rate).map(|rate| Self { ticks, rate })
	}

	/// Whole milliseconds since zero.
	pub fn millis(&self) -> u64 {
		(u128::from(self.ticks) * 1000 / u128::from(self.rate.get())) as u64
	}

	/// The moment `ticks` later, at the same rate, wrapping as `u64` does.
	pub fn after(self, ticks: u64) -> Self {
		Self {
			ticks: self.ticks.wrapping_add(ticks),
			..self
		}
	}
}

/// `ticks` of `rate` a second, failing at a rate of zero: a value past a word in a `Result`.
pub fn moment_at(ticks: u64, rate: u64) -> Result<Moment, String> {
	Moment::new(ticks, rate).ok_or_else(|| "a rate of zero".to_string())
}

/// The stamp `millis` from zero, failing at zero: a value of a word in a `Result`.
pub fn stamp_at(millis: u64) -> Result<Stamp, String> {
	match millis {
		0 => Err("zero".to_string()),
		millis => Ok(Stamp::from_millis(millis)),
	}
}

/// The moment `shift` returns for `moment`, which C copies in and out.
pub fn shifted(moment: Moment, shift: impl Fn(Moment) -> Moment) -> Moment {
	shift(moment)
}

/// A `Copy` value with padding, after its `u8`, which crosses as a handle, since the glue's
/// `rustc` may order its fields to put the padding anywhere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gap {
	wide: u64,
	narrow: u8,
}

impl Gap {
	pub fn new(wide: u64, narrow: u8) -> Self {
		Self { wide, narrow }
	}

	pub fn sum(&self) -> u64 {
		self.wide.wrapping_add(u64::from(self.narrow))
	}
}

/// A value named as Kotlin's `LongArray`, which holds a returned value's words, with methods named
/// as C++'s member holding its bytes and Kotlin's `also`, which makes a value past a word: each
/// generator keeps its own apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LongArray {
	words: [u64; 2],
}

impl LongArray {
	pub fn new(low: u64, high: u64) -> Self {
		LongArray { words: [low, high] }
	}

	pub fn c_(&self) -> u64 {
		self.words[0].wrapping_add(self.words[1])
	}

	/// Calls `f` with its low word.
	pub fn also(&self, f: impl Fn(u64)) {
		f(self.words[0])
	}
}

/// A type named as the annotation Kotlin's fields take, which the binding qualifies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JvmField {
	pub n: u32,
}

/// A type named as the annotation Kotlin's static methods take, which the binding qualifies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JvmStatic {
	pub n: u32,
}

/// A type named as the annotation Kotlin opts in to an API with, which the binding qualifies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OptIn {
	pub n: u32,
}

/// The sum of a `JvmField`, a `JvmStatic`, and an `OptIn`.
pub fn jvm_sum(field: JvmField, method: JvmStatic, opt: OptIn) -> u32 {
	field.n.wrapping_add(method.n).wrapping_add(opt.n)
}

/// A value of 128 words, past what a JVM method's 255 slots hold as `long`s: Kotlin makes
/// one with no constructor of a parameter each, and passes one encoded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wide {
	words: [u64; 128],
}

impl Wide {
	/// Words `seed`, `seed + 1`, and on, wrapping.
	pub fn new(seed: u64) -> Self {
		Self {
			words: std::array::from_fn(|k| seed.wrapping_add(k as u64)),
		}
	}

	pub fn sum(&self) -> u64 {
		self.words.iter().fold(0, |a, w| a.wrapping_add(*w))
	}
}

/// A moment and a count: a record holding a value past a word, flattened as its words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clocked {
	pub at: Moment,
	pub count: u32,
}

/// `clocked`, its moment `ticks` later and its count one more.
pub fn clocked_after(clocked: Clocked, ticks: u64) -> Clocked {
	Clocked {
		at: clocked.at.after(ticks),
		count: clocked.count + 1,
	}
}

/// Declares `crammed`, whose numbers take 248 of a JVM method's 255 slots, so its first
/// moment crosses as its words and its second, past the limit, encoded.
macro_rules! crammed {
	($($n:ident)*) => {
		/// Both moments' millis and every number, summed.
		pub fn crammed(a: Moment, b: Moment, $($n: u64),*) -> u64 {
			a.millis().wrapping_add(b.millis())$(.wrapping_add($n))*
		}
	};
}

crammed!(n0 n1 n2 n3 n4 n5 n6 n7 n8 n9 n10 n11 n12 n13 n14 n15 n16 n17 n18 n19 n20 n21 n22 n23 n24 n25 n26 n27 n28 n29 n30 n31 n32 n33 n34 n35 n36 n37 n38 n39 n40 n41 n42 n43 n44 n45 n46 n47 n48 n49 n50 n51 n52 n53 n54 n55 n56 n57 n58 n59 n60 n61 n62 n63 n64 n65 n66 n67 n68 n69 n70 n71 n72 n73 n74 n75 n76 n77 n78 n79 n80 n81 n82 n83 n84 n85 n86 n87 n88 n89 n90 n91 n92 n93 n94 n95 n96 n97 n98 n99 n100 n101 n102 n103 n104 n105 n106 n107 n108 n109 n110 n111 n112 n113 n114 n115 n116 n117 n118 n119 n120 n121 n122 n123);

/// A `Copy` type whose `None` leaves its payload's bytes uninitialized, so no padding table
/// covers it: a handle, rather than a value.
#[derive(Clone, Copy, Debug)]
pub struct Berth {
	at: Option<u32>,
}

impl Berth {
	pub fn new(at: Option<u32>) -> Self {
		Self { at }
	}

	pub fn at(&self) -> Option<u32> {
		self.at
	}
}

/// A count at a scale that may be absent: `Copy` with private fields, whose `None` writes
/// its niche's whole `u64`, so a value whatever it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rated {
	count: u64,
	scale: Option<NonZero<u64>>,
}

impl Rated {
	/// `count` at `scale` a second, or unscaled at a scale of zero.
	pub fn new(count: u64, scale: u64) -> Self {
		Self {
			count,
			scale: NonZero::new(scale),
		}
	}

	/// Its scale, or zero when unscaled.
	pub fn scale(&self) -> u64 {
		self.scale.map_or(0, NonZero::get)
	}
}

/// A running count, as moq's `stats::Traffic`: `Copy` with private fields, changed in place
/// through `&mut self`, so a value whose every copy changes alone.
#[derive(Clone, Copy, Debug)]
pub struct Score {
	count: u64,
}

impl Score {
	pub fn of(count: u64) -> Self {
		Self { count }
	}

	pub fn count(&self) -> u64 {
		self.count
	}

	/// Adds `other`'s count to this one, as Rust copies `other`.
	pub fn add(&mut self, other: Score) {
		self.count = self.count.wrapping_add(other.count);
	}

	/// Twice the count, as Rust copies `self`.
	pub fn doubled(self) -> Score {
		Self {
			count: self.count.wrapping_mul(2),
		}
	}

	/// The count, leaving zero in its place.
	pub fn take(&mut self) -> u64 {
		std::mem::take(&mut self.count)
	}

	/// Adds `mark`'s count to this one, returning the count before: a value's `&mut self`
	/// beside a checked handle, so a call a failed check refuses leaves the value as it was.
	pub fn note(&mut self, mark: &Mark) -> u64 {
		let before = self.count;
		self.count = self.count.wrapping_add(mark.count);
		before
	}

	/// Moves `other`'s count into this one, as `&mut` of a value Rust writes back too, and
	/// returns both counts before, as a tuple.
	pub fn absorb(&mut self, other: &mut Score) -> (u64, u64) {
		let before = (self.count, other.count);
		self.count = self.count.wrapping_add(std::mem::take(&mut other.count));
		before
	}
}

/// A count beside a slot whose `None` leaves its bytes uninitialized, so a `Copy` handle
/// rather than a value, which `&mut self` makes checked. A call taking one by value copies
/// it out of its handle, leaving the caller's as it was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
	count: u64,
	slot: Option<u32>,
}

impl Mark {
	pub fn of(count: u64) -> Self {
		Self { count, slot: None }
	}

	pub fn count(&self) -> u64 {
		self.count
	}

	/// Adds `by` to the count, in place.
	pub fn add(&mut self, by: u64) {
		self.count = self.count.wrapping_add(by);
		self.slot = Some(0);
	}
}

/// A tally, as moq's `stats::Presence`: `Copy`, its fields `pub` but `#[non_exhaustive]`,
/// so a value whose fields read and write through accessors, each a `u64`, so it has no
/// padding.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Hits {
	pub hits: u64,
	pub misses: u64,
}

impl Hits {
	pub fn of(hits: u64, misses: u64) -> Self {
		Self { hits, misses }
	}

	/// Adds `other` into this one, as moq's `add` does.
	pub fn add(&mut self, other: Hits) {
		self.hits = self.hits.wrapping_add(other.hits);
		self.misses = self.misses.wrapping_add(other.misses);
	}

	/// Whether `other` equals this one, counting it a hit: named as `PartialEq`'s C
	/// function, which the clash renames.
	pub fn eq(&mut self, other: Hits) -> bool {
		let same = *self == other;
		self.hits = self.hits.wrapping_add(1);
		same
	}
}

/// A packed value, as redox_syscall's `FloatRegisters` is: its fields lie unaligned, which
/// rustc lets no reference point at, so a getter copies out its `u16`, `u64`, and record,
/// and borrows the `u8`, which no packing misaligns.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C, packed)]
pub struct Regs {
	pub fcw: u16,
	pub wide: u64,
	pub at: Point,
	pub tag: u8,
	seed: u8,
}

impl Regs {
	pub fn new(fcw: u16, wide: u64, at: Point) -> Self {
		Self {
			fcw,
			wide,
			at,
			tag: 7,
			seed: 1,
		}
	}

	pub fn seed(&self) -> u8 {
		self.seed
	}
}

/// A packed object: its `String` and `Option` lie unaligned, so a getter clones what it
/// reads out of the field without dropping the original, its hasp, aligned to 1, is
/// lent from the folio in place, and its dock is lent through the reference it holds, which
/// is copied out.
#[repr(C, packed)]
pub struct Folio {
	pub page: u16,
	pub title: String,
	pub note: Option<String>,
	pub hasp: Hasp,
	pub dock: &'static Hasp,
	seed: u8,
}

static DOCK: Hasp = Hasp(std::sync::atomic::AtomicBool::new(false));

impl Folio {
	pub fn new(page: u16, title: &str) -> Self {
		Self {
			page,
			title: title.to_string(),
			note: None,
			hasp: Hasp::default(),
			dock: &DOCK,
			seed: 3,
		}
	}

	pub fn seed(&self) -> u8 {
		self.seed
	}
}

/// Holds a flag it alone may write, through a `&'static mut`: a getter's borrow of it is lent
/// from the holder, which a write through it ends, though the flag lives as long as the
/// program.
pub struct Moor {
	pub hasp: &'static mut Hasp,
}

impl Moor {
	/// A holder of a flag, set as `set` says.
	pub fn new(set: bool) -> Self {
		// The field can escape its holder. Keep each allocation reachable for the
		// process lifetime without retaining a second reference or ever reusing it.
		static FLAGS: Mutex<Vec<std::sync::atomic::AtomicPtr<Hasp>>> = Mutex::new(Vec::new());
		let hasp = Box::leak(Box::new(Hasp(std::sync::atomic::AtomicBool::new(set))));
		FLAGS.lock().unwrap().push(std::sync::atomic::AtomicPtr::new(hasp));
		Self { hasp }
	}

	/// Replaces the flag with an unset one, borrowing this exclusively.
	pub fn reset(&mut self) {
		*self.hasp = Hasp::default();
	}
}

/// A flag that is not `Clone` and one byte wide, so aligned wherever it lies.
#[derive(Default)]
pub struct Hasp(std::sync::atomic::AtomicBool);

impl Hasp {
	/// Sets the flag, returning whether it was set already.
	pub fn set(&self) -> bool {
		self.0.swap(true, std::sync::atomic::Ordering::Relaxed)
	}
}

/// A span whose `pub` start sits beside a private length, which no record could hold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extent {
	pub start: u64,
	len: u64,
}

impl Extent {
	pub fn new(start: u64, len: u64) -> Self {
		Self { start, len }
	}

	pub fn end(&self) -> u64 {
		self.start.wrapping_add(self.len)
	}

	/// Moves the window `by` later, returning its old start.
	pub fn slide(&mut self, by: u64) -> u64 {
		let start = self.start;
		self.start = start.wrapping_add(by);
		start
	}
}

/// A score and its weight: a record holding an opaque value.
pub struct Weighted {
	pub score: Score,
	pub weight: u32,
}

impl Weighted {
	pub fn total(&self) -> u64 {
		self.score.count.wrapping_mul(u64::from(self.weight))
	}
}

/// A stamp and a count: a record holding a value only Rust makes, whose method reads it.
pub struct Stamped {
	pub at: Stamp,
	pub count: u32,
}

impl Stamped {
	/// Whole seconds at the stamp, plus the count.
	pub fn total(&self) -> u64 {
		self.at.secs() + u64::from(self.count)
	}
}

/// A message: an object, since one field is private and it is not `Copy`, whose `pub`
/// fields read as getters.
#[derive(Clone, Debug)]
pub struct Message {
	pub stamp: Option<Stamp>,
	pub payload: Bytes,
	sent: bool,
}

impl Message {
	pub fn new(stamp: Option<Stamp>, payload: Bytes) -> Self {
		Self {
			stamp,
			payload,
			sent: false,
		}
	}

	pub fn sent(&self) -> bool {
		self.sent
	}
}

/// A sink: a callback interface, implemented in C.
pub trait Log: Send + Sync {
	/// Whether the line was kept.
	fn log(&self, level: u8, line: &str) -> bool;
}

/// Each line to `log` as a type parameter takes it, returning how many it kept.
pub fn emit(log: impl Log, lines: Vec<u8>) -> u32 {
	lines.iter().filter(|&&n| log.log(n, &format!("line {n}"))).count() as u32
}

/// A sensor Rust reads, then stops by a method of its own named as a binding's closing is,
/// on a bus named as a keyword is.
pub trait Sensor: Send + Sync {
	/// The sensor's reading.
	fn read(&self) -> u32;
	/// The bus the sensor reads through.
	fn interface(&self) -> u8;
	/// Stops the sensor.
	fn close(&self);
}

/// `sensor`'s reading offset by its bus, taken before stopping it.
pub fn sensed(sensor: impl Sensor) -> u32 {
	let read = sensor.read().wrapping_add(u32::from(sensor.interface()));
	sensor.close();
	read
}

#[cfg(not(target_arch = "wasm32"))]
/// [`emit`] on another thread, which the call waits on.
pub fn emit_from_thread(log: impl Log, lines: Vec<u8>) -> u32 {
	on_thread(&log, &lines)
}

#[cfg(not(target_arch = "wasm32"))]
/// [`emit_from_thread`] before it returns its future, and again once polled.
pub fn emit_later(log: Box<dyn Log>, lines: Vec<u8>) -> impl Future<Output = u32> + use<> {
	let eager = on_thread(&*log, &lines);
	async move { eager + on_thread(&*log, &lines) }
}

#[cfg(not(target_arch = "wasm32"))]
fn on_thread(log: &(impl Log + ?Sized), lines: &[u8]) -> u32 {
	std::thread::scope(|scope| {
		scope
			.spawn(|| lines.iter().filter(|&&n| log.log(n, &format!("line {n}"))).count() as u32)
			.join()
			.expect("the thread finishes")
	})
}

/// A record named as Swift's own error a cancelled task throws, which the binding renames.
pub struct CancellationError {
	pub code: u32,
}

/// Each of `0..n` to `count` before it returns its future, then `n` doubled once polled,
/// or `Overflow`: an eager, fallible future that lends a closure.
pub fn counted(n: u32, mut count: impl FnMut(u32)) -> std::future::Ready<Result<u32, Error>> {
	(0..n).for_each(&mut count);
	std::future::ready(n.checked_mul(2).ok_or(Error::Overflow))
}

/// Each line to `keep` on another thread, returning how many it kept: a lent closure may
/// run on any thread until the call returns.
pub fn filter(lines: Vec<u8>, mut keep: impl FnMut(u8, &str) -> bool + Send) -> u32 {
	let kept = move || lines.iter().filter(|&&n| keep(n, &format!("line {n}"))).count() as u32;
	// wasm32 has no other thread, so it runs there on the caller's.
	#[cfg(target_arch = "wasm32")]
	return { kept }();
	#[cfg(not(target_arch = "wasm32"))]
	std::thread::scope(|scope| scope.spawn(kept).join().expect("the thread finishes"))
}

/// Logs a line once polled, returning whether it was kept: the future holds `log` until it
/// is dropped.
pub fn log_later(log: Box<dyn Log>) -> impl Future<Output = bool> + use<> {
	async move { log.log(0, "later") }
}

/// Logs the count of `counter`, then of each of `more`, to `log` at `level`, returning how
/// many it kept.
pub fn log_counts(log: Box<dyn Log>, level: u8, counter: &Counter, more: Vec<Counter>) -> u32 {
	let counts = std::iter::once(counter).chain(&more).map(Counter::get);
	counts.filter(|n| log.log(level, &n.to_string())).count() as u32
}

/// Whether this runs on the thread its first call ran on.
pub fn on_first_thread() -> bool {
	static FIRST: std::sync::OnceLock<std::thread::ThreadId> = std::sync::OnceLock::new();
	let here = std::thread::current().id();
	*FIRST.get_or_init(|| here) == here
}

/// Holds a foreign implementation as a trait object, dropping it with itself.
pub struct Logger {
	sink: Box<dyn Log>,
}

impl Logger {
	pub fn new(sink: Box<dyn Log>) -> Self {
		Self { sink }
	}

	pub fn write(&self, line: &str) -> bool {
		self.sink.log(0, line)
	}

	/// [`Logger::write`] on another thread, which the call waits on.
	#[cfg(not(target_arch = "wasm32"))]
	pub fn write_from_thread(&self, line: &str) -> bool {
		std::thread::scope(|scope| scope.spawn(|| self.write(line)).join().expect("the thread finishes"))
	}
}

/// A [`Logger`] its `&mut self` method makes checked, so a binding's close drops it through
/// Rust, running its implementation's close inside that drop.
pub struct Journal {
	sink: Box<dyn Log>,
}

impl Journal {
	pub fn new(sink: Box<dyn Log>) -> Self {
		Self { sink }
	}

	/// Log to `sink` from now on, dropping the implementation before it.
	pub fn redirect(&mut self, sink: Box<dyn Log>) {
		self.sink = sink;
	}

	pub fn write(&self, line: &str) -> bool {
		self.sink.log(0, line)
	}
}

/// A checked value that logs a last line to its sink as it drops, which a foreign
/// implementation may fail by throwing: a drop that unwinds, after a binding's close
/// committed it, and still drops its token.
pub struct Epilogue {
	sink: Box<dyn Log>,
	_token: Token,
}

impl Epilogue {
	pub fn new(sink: Box<dyn Log>, id: u32) -> Self {
		Self {
			sink,
			_token: Token::new(id),
		}
	}

	/// Log to `sink` from now on, which a drop's last line then goes to.
	pub fn redirect(&mut self, sink: Box<dyn Log>) {
		self.sink = sink;
	}
}

impl Drop for Epilogue {
	fn drop(&mut self) {
		self.sink.log(0, "closed");
	}
}

#[cfg(not(target_arch = "wasm32"))]
/// A thread logging a line to a foreign implementation, which [`LogThread::join`] waits on.
pub struct LogThread {
	thread: std::thread::JoinHandle<bool>,
}

#[cfg(not(target_arch = "wasm32"))]
impl LogThread {
	pub fn new(log: Box<dyn Log>, line: String) -> Self {
		Self {
			thread: std::thread::spawn(move || log.log(0, &line)),
		}
	}

	/// Whether the line was kept.
	pub fn join(self) -> bool {
		self.thread.join().expect("the thread finishes")
	}
}

#[cfg(not(target_arch = "wasm32"))]
/// Whether [`log_released`]'s threads may log, which [`release_logs`] sets.
static RELEASED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(not(target_arch = "wasm32"))]
/// Log `line` to `log` from a thread nothing joins, once [`release_logs`] runs: a call
/// into the binding that no call from it waits on.
pub fn log_released(log: Box<dyn Log>, line: String) {
	std::thread::spawn(move || {
		while !RELEASED.load(std::sync::atomic::Ordering::Acquire) {
			std::thread::yield_now();
		}
		log.log(0, &line);
	});
}

#[cfg(not(target_arch = "wasm32"))]
/// Let each [`log_released`] thread log.
pub fn release_logs() {
	RELEASED.store(true, std::sync::atomic::Ordering::Release);
}

#[cfg(not(target_arch = "wasm32"))]
/// A future that never finishes, whose drop logs a line to `log` on another thread it
/// waits on.
pub fn log_on_drop(log: Box<dyn Log>) -> impl Future<Output = ()> + use<> {
	let guard = LogOnDrop(log);
	async move {
		let _guard = guard;
		std::future::pending().await
	}
}

#[cfg(not(target_arch = "wasm32"))]
/// A thread keeping a foreign implementation, which it drops as it stops, until its owner
/// drops, which stops and joins it and counts in [`dropped`], as a token's drop does.
pub struct LogKeeper {
	stop: Arc<std::sync::atomic::AtomicBool>,
	thread: Option<std::thread::JoinHandle<()>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl LogKeeper {
	pub fn new(log: Box<dyn Log>) -> Self {
		let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
		let stopped = stop.clone();
		let thread = std::thread::spawn(move || {
			while !stopped.load(std::sync::atomic::Ordering::Acquire) {
				std::thread::park();
			}
			drop(log);
		});
		Self {
			stop,
			thread: Some(thread),
		}
	}
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for LogKeeper {
	fn drop(&mut self) {
		self.stop.store(true, std::sync::atomic::Ordering::Release);
		if let Some(thread) = self.thread.take() {
			thread.thread().unpark();
			thread.join().expect("the thread finishes");
		}
		DROPPED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
	}
}

#[cfg(not(target_arch = "wasm32"))]
/// A future that never finishes, holding `token` until it drops.
pub async fn pend_holding(token: Token) {
	let _token = token;
	std::future::pending().await
}

#[cfg(not(target_arch = "wasm32"))]
/// A waker whose wake and drop each log a line to `log` on another thread they wait on.
pub fn log_waker(log: Box<dyn Log>) -> Waker {
	Waker::from(Arc::new(LogWake(log)))
}

#[cfg(not(target_arch = "wasm32"))]
struct LogWake(Box<dyn Log>);

#[cfg(not(target_arch = "wasm32"))]
impl std::task::Wake for LogWake {
	fn wake(self: Arc<Self>) {
		self.wake_by_ref();
	}

	fn wake_by_ref(self: &Arc<Self>) {
		on_thread(&*self.0, &[1]);
	}
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for LogWake {
	fn drop(&mut self) {
		on_thread(&*self.0, &[0]);
	}
}

#[cfg(not(target_arch = "wasm32"))]
struct LogOnDrop(Box<dyn Log>);

#[cfg(not(target_arch = "wasm32"))]
impl Drop for LogOnDrop {
	fn drop(&mut self) {
		on_thread(&*self.0, &[0]);
	}
}

/// A list: every field is `pub`, but it holds itself, which C cannot hold in place, so it
/// is an object.
#[derive(Debug)]
pub struct Node {
	pub value: u64,
	pub next: Option<Box<Node>>,
}

impl Node {
	pub fn new(value: u64, next: Option<Box<Node>>) -> Self {
		Self { value, next }
	}

	/// Prepend `value`.
	pub fn push(&mut self, value: u64) {
		let rest = std::mem::replace(self, Node { value, next: None });
		self.next = Some(Box::new(rest));
	}

	pub fn sum(&self) -> u64 {
		self.value + self.next.as_ref().map_or(0, |next| next.sum())
	}
}

/// A tally: `Send` but not `Sync`, so even `&self` borrows it exclusively, and comparing
/// a handle with itself is one borrow.
#[derive(Debug, Default, PartialEq)]
pub struct Tally {
	count: std::cell::Cell<u32>,
}

impl Tally {
	pub fn new() -> Self {
		Self::default()
	}

	/// Counts through `&self`, which only an exclusive borrow makes sound across threads.
	pub fn bump(&self) -> u32 {
		self.count.set(self.count.get() + 1);
		self.count.get()
	}
}

#[cfg(not(target_arch = "wasm32"))]
impl Tally {
	/// Drops `log` while this tally stays borrowed, until `barrier` opens: a binding running
	/// the call on a thread of its own closes `log` on the caller's meanwhile, which may
	/// use this tally only as another thread, as the borrow still runs.
	pub fn hold_dropping(&self, log: Box<dyn Log>, barrier: &Barrier) -> u32 {
		drop(log);
		barrier.wait();
		self.count.get()
	}
}

#[cfg(not(target_arch = "wasm32"))]
/// A barrier one call waits on until another opens it.
#[derive(Default)]
pub struct Barrier {
	open: std::sync::Mutex<bool>,
	opened: std::sync::Condvar,
}

#[cfg(not(target_arch = "wasm32"))]
impl Barrier {
	pub fn new() -> Self {
		Self::default()
	}

	/// Let each wait return.
	pub fn open(&self) {
		*self.open.lock().unwrap() = true;
		self.opened.notify_all();
	}

	/// Wait until opened, failing loud rather than hanging if nothing does.
	fn wait(&self) {
		let open = self.open.lock().unwrap();
		let (open, _) = self
			.opened
			.wait_timeout_while(open, std::time::Duration::from_secs(60), |open| !*open)
			.unwrap();
		assert!(*open, "the barrier opened");
	}
}

/// Owns a tally it lends, and so is not `Sync` either: its handle lends on one thread at a
/// time.
#[derive(Default)]
pub struct Tallies {
	first: Tally,
	meters: Meters,
}

impl Tallies {
	pub fn new() -> Self {
		Self::default()
	}

	/// The first tally, lent, as [`Meters::first`] lends its meter.
	pub fn first(&self) -> &Tally {
		&self.first
	}

	/// Lends meters, whose own lent meters a `Send` future may hold.
	pub fn meters(&self) -> &Meters {
		&self.meters
	}
}

impl Tally {
	/// Counts once its future, which holds an `Rc` across a yield and so is not `Send`, is
	/// polled a second time: what a binding polling on a pool runs on a home.
	pub async fn bump_later(&self) -> u32 {
		let held = std::rc::Rc::new(());
		yielded(0).await;
		drop(held);
		self.bump()
	}
}

/// A count its handles share through an `Rc`, so not `Send`: it stays on the thread that
/// made it, which alone calls, polls, and drops it, as each method checks.
#[derive(Clone)]
pub struct Local {
	count: std::rc::Rc<std::cell::Cell<u32>>,
	thread: std::thread::ThreadId,
}

impl Default for Local {
	fn default() -> Self {
		Self::new()
	}
}

impl Local {
	/// Lend this count without cloning its handle.
	pub fn view(&self) -> &Self {
		self.here();
		self
	}

	/// Lend this count exclusively on its own thread.
	pub fn view_mut(&mut self) -> &mut Self {
		self.here();
		self
	}

	pub fn new() -> Self {
		Self {
			count: std::rc::Rc::new(std::cell::Cell::new(0)),
			thread: std::thread::current().id(),
		}
	}

	/// Counts once, on its own thread.
	pub fn bump(&self) -> u32 {
		self.here();
		self.count.set(self.count.get() + 1);
		self.count.get()
	}

	/// Another handle to the same count.
	pub fn share(&self) -> Local {
		self.here();
		Local {
			count: self.count.clone(),
			thread: self.thread,
		}
	}

	/// Counts once its future, which is not `Send`, is polled a third time.
	pub async fn later(&self) -> u32 {
		yielded(0).await;
		self.bump()
	}

	/// What `f` returns, called on this local's thread, where it may use the local again.
	pub fn visit(&self, f: impl Fn() -> u32) -> u32 {
		self.here();
		f()
	}

	/// Counts once, as a poll: its future holds the local, so is not `Send` either.
	pub fn poll_count(&self, cx: &mut std::task::Context<'_>) -> std::task::Poll<u32> {
		let _ = cx;
		std::task::Poll::Ready(self.bump())
	}

	/// Which thread it lives on, numbered from 1 in the order each first asked.
	pub fn thread_number(&self) -> u64 {
		self.here();
		static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
		thread_local!(static NUMBER: u64 = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
		NUMBER.with(|number| *number)
	}

	/// Whether this runs on its own thread, which every use of it must.
	pub fn on_own_thread(&self) -> bool {
		std::thread::current().id() == self.thread
	}

	fn here(&self) {
		assert!(self.on_own_thread(), "a Local is used off its own thread");
	}
}

/// Equal to another handle to the same count.
impl PartialEq for Local {
	fn eq(&self, other: &Self) -> bool {
		self.here();
		std::rc::Rc::ptr_eq(&self.count, &other.count)
	}
}

impl Eq for Local {}

/// Hashed by the count it shares, as its equality compares.
impl std::hash::Hash for Local {
	fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
		self.here();
		std::rc::Rc::as_ptr(&self.count).hash(state);
	}
}

impl Drop for Local {
	fn drop(&mut self) {
		// A drop elsewhere would panic, which aborts through the C ABI.
		self.here();
		LOCALS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
	}
}

static LOCALS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// How many locals have dropped, each on its own thread.
pub fn locals_dropped() -> u32 {
	LOCALS.load(std::sync::atomic::Ordering::Relaxed)
}

/// A badge of the thread that made it: `Copy`, and not `Send` by its marker, so a record or
/// enum may hold it.
#[derive(Clone, Copy, PartialEq)]
pub struct Badge {
	thread: std::thread::ThreadId,
	here: std::marker::PhantomData<*const ()>,
}

impl Default for Badge {
	fn default() -> Self {
		Self {
			thread: std::thread::current().id(),
			here: std::marker::PhantomData,
		}
	}
}

impl Badge {
	/// Whether this runs on the thread that made it, which every use of it must.
	pub fn on_own_thread(&self) -> bool {
		std::thread::current().id() == self.thread
	}
}

/// A record holding a [`Badge`], whose derived `Default` makes one: on a home, where its
/// calls then run, rather than on the thread that asked.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Badged {
	pub badge: Badge,
}

impl Badged {
	/// Whether this runs on its badge's thread, as a call on a record holding it must.
	pub fn on_own_thread(&self) -> bool {
		self.badge.on_own_thread()
	}
}

/// Whether this runs on the thread of every badge in `badges`, which a call taking them
/// runs on the first's thread for.
pub fn badges_on_own_thread(badges: Vec<Badged>) -> bool {
	badges.iter().all(Badged::on_own_thread)
}

/// How many `badges` there are, if any: a null list is `None` whatever length a C caller
/// left beside it, both where the call reads which thread to run on and where it converts.
pub fn badges_held(badges: Option<Vec<Badged>>) -> Option<u32> {
	badges.map(|badges| u32::try_from(badges.len()).expect("fewer badges than u32::MAX"))
}

/// Whether `slot`'s badged record, made now if it holds none, is on its badge's thread: a
/// new one is made on a home, as a call making one from none is, and a kept one is used where
/// its badge stays.
pub fn badged_fill(slot: &mut Option<Badged>) -> bool {
	slot.get_or_insert_with(Badged::default).on_own_thread()
}

/// An enum whose `Default` makes the variant holding a [`Badge`], on a home as
/// [`Badged`]'s: a derived one could select only a unit variant.
#[derive(Clone, Copy)]
pub enum Badging {
	Blank,
	Badge(Badge),
}

impl Default for Badging {
	fn default() -> Self {
		Self::Badge(Badge::default())
	}
}

impl Badging {
	/// Its badge, if it holds one.
	pub fn badge(&self) -> Option<Badge> {
		match self {
			Self::Blank => None,
			Self::Badge(badge) => Some(*badge),
		}
	}

	/// Whether this runs on its badge's thread, if it holds one, as a call on an enum
	/// holding it must.
	pub fn on_own_thread(&self) -> bool {
		self.badge().is_none_or(|badge| badge.on_own_thread())
	}

	/// A new local, made where its badge stays, or on a home if it holds none, as one made
	/// from none is.
	pub fn local(&self) -> Local {
		assert!(self.on_own_thread(), "a call on a badging runs off its badge's thread");
		Local::new()
	}
}

/// A record that may hold a [`Badge`].
#[derive(Clone, Copy, Default)]
pub struct MaybeBadged {
	pub badge: Option<Badge>,
}

/// A new local, made where the first badge `badges` holds stays, or on a home with none, as
/// one made from none is: a call taking a value that may hold no handle that is not `Send`
/// leaves where it runs to the twin. Each badge must be on the thread it runs on.
pub fn local_by_badges(badges: Vec<Badged>) -> Local {
	assert!(
		badges.iter().all(Badged::on_own_thread),
		"a call runs off a badge's thread"
	);
	Local::new()
}

/// A new local, made where `badging`'s badge stays, or on a home if it holds none.
pub fn local_by_badging(badging: &Badging) -> Local {
	badging.local()
}

/// A new local, made where `maybe`'s badge stays, or on a home if it holds none.
pub fn local_by_maybe(maybe: MaybeBadged) -> Local {
	assert!(
		maybe.badge.is_none_or(|badge| badge.on_own_thread()),
		"a call runs off its badge's thread"
	);
	Local::new()
}

/// A new local, made where `pair`'s badge stays, or on a home if it holds none.
pub fn local_by_pair(pair: (u32, Option<Badge>)) -> Local {
	assert!(
		pair.1.is_none_or(|badge| badge.on_own_thread()),
		"a call runs off its badge's thread"
	);
	Local::new()
}

/// What [`Hooked`]'s and [`Forged`]'s `PartialEq` and [`Pinned`]'s drop run, on another thread they wait
/// for: a call reaching either deadlocks if its binding kept its lock or its thread across
/// it, as one taken for a leaf call would.
#[cfg(not(target_arch = "wasm32"))]
static HOOK: std::sync::Mutex<Option<Box<dyn Fn() + Send>>> = std::sync::Mutex::new(None);

/// Have each [`Hooked`] or [`Forged`] compared and each [`Pinned`] dropped call `f` from another thread.
#[cfg(not(target_arch = "wasm32"))]
pub fn hook(f: impl Fn() + Send + 'static) {
	let old = HOOK.lock().unwrap().replace(Box::new(f));
	drop(old);
}

/// Let go of the hook [`hook`] set.
#[cfg(not(target_arch = "wasm32"))]
pub fn unhook() {
	let old = HOOK.lock().unwrap().take();
	drop(old);
}

/// Call the hook, if set, from another thread, failing loud rather than deadlocking if the
/// call it runs in kept what that thread waits on.
#[cfg(not(target_arch = "wasm32"))]
fn run_hook() {
	let Some(f) = HOOK.lock().unwrap().take() else {
		return;
	};
	let (done, ran) = std::sync::mpsc::channel();
	std::thread::spawn(move || {
		f();
		let _ = done.send(f);
	});
	let f = ran
		.recv_timeout(std::time::Duration::from_secs(60))
		.expect("the hook ran: a binding that kept its lock or thread across the call deadlocked");
	*HOOK.lock().unwrap() = Some(f);
}

/// A count whose `PartialEq`, written by hand, runs the hook.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
struct Gated(u64);

#[cfg(not(target_arch = "wasm32"))]
impl PartialEq for Gated {
	fn eq(&self, other: &Self) -> bool {
		run_hook();
		self.0 == other.0
	}
}

/// A value whose `PartialEq` is derived over a field whose own is written by hand, so a
/// comparison runs user code though it looks derived.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, PartialEq)]
pub struct Hooked {
	pub n: u64,
	gated: Gated,
}

#[cfg(not(target_arch = "wasm32"))]
impl Hooked {
	pub fn new(n: u64) -> Self {
		Self { n, gated: Gated(n) }
	}

	/// Its count, by a method that runs the hook first: no leaf call, though it returns
	/// what a leaf would.
	pub fn count(&self) -> u64 {
		run_hook();
		self.n
	}
}

/// A value whose `PartialEq`, written by hand, claims to be derived, as a procedural
/// macro's may: what claims it proves nothing, so a comparison is no leaf call.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub struct Forged {
	pub n: u64,
	pinned: u8,
}

#[cfg(not(target_arch = "wasm32"))]
#[automatically_derived]
impl PartialEq for Forged {
	fn eq(&self, other: &Self) -> bool {
		run_hook();
		self.n == other.n && self.pinned == other.pinned
	}
}

#[cfg(not(target_arch = "wasm32"))]
impl Forged {
	pub fn new(n: u64) -> Self {
		Self { n, pinned: 0 }
	}
}

/// A count whose `Clone`, written by hand, claims to be derived and counts one more: what
/// claims it proves nothing, so copies never share one handle, and a clone runs it.
#[derive(Debug)]
pub struct Fudged {
	n: u64,
}

#[automatically_derived]
impl Clone for Fudged {
	fn clone(&self) -> Self {
		Self { n: self.n + 1 }
	}
}

impl Fudged {
	pub fn new(n: u64) -> Self {
		Self { n }
	}

	pub fn n(&self) -> u64 {
		self.n
	}
}

/// A borrowed list whose element exposes every clone by incrementing its number.
pub fn fudged_slice() -> &'static [Fudged] {
	&[Fudged { n: 1 }]
}

/// A `Copy` value whose `PartialEq`, written by hand, claims to be derived and ignores its
/// tag: what claims it proves nothing, so a binding compares it through Rust, never by its
/// bytes.
#[derive(Clone, Copy, Debug)]
pub struct Loose {
	n: u32,
	tag: u32,
}

#[automatically_derived]
impl PartialEq for Loose {
	fn eq(&self, other: &Self) -> bool {
		self.n == other.n
	}
}

impl Loose {
	pub fn new(n: u32, tag: u32) -> Self {
		Self { n, tag }
	}

	pub fn tag(&self) -> u32 {
		self.tag
	}
}

/// A value kept on its thread, whose drop runs the hook: a getter of its field runs the
/// drops other threads queued of its thread's values first.
#[cfg(not(target_arch = "wasm32"))]
pub struct Pinned {
	pub value: u64,
	part: Part,
	tally: Tally,
	_here: std::rc::Rc<()>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Pinned {
	pub fn new(value: u64) -> Self {
		Self {
			value,
			part: Part { value, kept: 0 },
			tally: Tally::new(),
			_here: std::rc::Rc::new(()),
		}
	}

	/// A shared borrow of the tally stays on this lender's thread.
	pub fn tally(&self) -> &Tally {
		&self.tally
	}

	/// Its part can be shared while the lender stays pinned.
	pub fn part(&self) -> &Part {
		&self.part
	}
}

/// A `Send` value a [`Pinned`] lends, whose field and derived traits would be leaves but
/// for its lender.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, PartialEq, Hash)]
pub struct Part {
	pub value: u64,
	kept: u8,
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for Pinned {
	fn drop(&mut self) {
		run_hook();
	}
}

/// A value whose `PartialEq` and `Hash` are derived over primitives alone, so comparing or
/// hashing one is a leaf call, as is reading or writing its field.
#[derive(Debug, PartialEq, Hash)]
pub struct Plain {
	pub n: u64,
	pub on: bool,
	pinned: (i8, char),
}

impl Plain {
	pub fn new(n: u64, on: bool) -> Self {
		Self {
			n,
			on,
			pinned: (-1, 'p'),
		}
	}

	/// Its count, by a method whose body only reads it: a leaf call.
	pub fn count(&self) -> u64 {
		self.n
	}

	/// Set its count, by a method whose body only writes it: a leaf call.
	pub fn recount(&mut self, n: u64) {
		self.n = n;
	}

	/// Count up to its count: a loop as long as the caller makes it, so no leaf call.
	pub fn steps(&self) -> u64 {
		let mut i = 0u64;
		while i < self.n {
			i = i.wrapping_add(1);
		}
		i
	}

	/// How many locals have dropped. An atomic's load panics on an ordering it does not take,
	/// which its MIR does not show it never meets: no leaf call.
	pub fn locals(&self) -> u32 {
		LOCALS.load(std::sync::atomic::Ordering::Relaxed)
	}

	/// How many times this was called before, a static's count: a leaf call, as an atomic
	/// waits on no thread.
	pub fn visit(&self) -> u32 {
		static VISITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
		VISITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	}

	/// Another like it: a leaf call whose glue allocates a handle.
	pub fn again(&self) -> Self {
		Self { ..*self }
	}

	/// Another like it if it is on, as [`Self::again`] returns one.
	pub fn again_if_on(&self) -> Option<Self> {
		match self.on {
			true => Some(self.again()),
			false => None,
		}
	}

	/// Its fields, a record by value.
	pub fn fields(&self) -> PlainFields {
		PlainFields { n: self.n, on: self.on }
	}

	/// Another like it if it is on, else its count: an enum holding a handle.
	pub fn state(&self) -> PlainState {
		match self.on {
			true => PlainState::On { plain: self.again() },
			false => PlainState::Off { n: self.n },
		}
	}

	/// Its count and `text`'s length in bytes, which the glue lends.
	pub fn beside(&self, text: &str) -> [u64; 2] {
		[self.n, text.len() as u64]
	}
}

/// What [`Plain::fields`] reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlainFields {
	pub n: u64,
	pub on: bool,
}

/// What [`Plain::state`] returns.
#[derive(Debug, PartialEq)]
pub enum PlainState {
	On { plain: Plain },
	Off { n: u64 },
}

/// A [`Plain`] behind a `Deref` and `DerefMut` that only borrow it, so its fields and
/// methods are leaf calls through it too.
pub struct Wrapped(Plain);

impl Wrapped {
	pub fn new(n: u64) -> Self {
		Self(Plain::new(n, false))
	}
}

impl std::ops::Deref for Wrapped {
	type Target = Plain;

	fn deref(&self) -> &Plain {
		&self.0
	}
}

impl std::ops::DerefMut for Wrapped {
	fn deref_mut(&mut self) -> &mut Plain {
		&mut self.0
	}
}

/// A [`Plain`] behind a `Deref` that runs the hook, so nothing reached through it is a
/// leaf call.
#[cfg(not(target_arch = "wasm32"))]
pub struct Guarded(Plain);

#[cfg(not(target_arch = "wasm32"))]
impl Guarded {
	pub fn new(n: u64) -> Self {
		Self(Plain::new(n, false))
	}
}

#[cfg(not(target_arch = "wasm32"))]
impl std::ops::Deref for Guarded {
	type Target = Plain;

	fn deref(&self) -> &Plain {
		run_hook();
		&self.0
	}
}

/// A value whose derived `PartialEq` and `Hash` reach no user code but walk a string as
/// long as the caller makes it: a leaf in Python, which keeps the GIL across it.
#[derive(Debug, PartialEq, Hash)]
pub struct Labeled {
	label: String,
}

impl Labeled {
	pub fn new(label: String) -> Self {
		Self { label }
	}

	/// Its label, lent: a leaf call.
	pub fn label(&self) -> &str {
		&self.label
	}
}

/// What lends a [`Labeled`], whose uses are leaf calls as its handle's own are.
pub struct Relabeled(Labeled);

impl Relabeled {
	pub fn new(label: String) -> Self {
		Self(Labeled::new(label))
	}

	pub fn labeled(&self) -> &Labeled {
		&self.0
	}
}

/// A value whose `Clone` and `Drop` each run the hook: a call that reads one is a leaf only
/// while its glue runs neither.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub struct Tolled {
	n: u64,
}

#[cfg(not(target_arch = "wasm32"))]
impl Tolled {
	pub fn new(n: u64) -> Self {
		Self { n }
	}

	pub fn n(&self) -> u64 {
		self.n
	}

	/// It, in an array no binding holds a borrow in, so the glue clones it.
	pub fn alone(&self) -> [&Self; 1] {
		[self]
	}

	/// How many `rungs` there are, which the glue sorts into their set.
	pub fn rungs(rungs: &std::collections::BTreeSet<Rung>) -> u64 {
		rungs.len() as u64
	}
}

#[cfg(not(target_arch = "wasm32"))]
impl Clone for Tolled {
	fn clone(&self) -> Self {
		run_hook();
		Self { n: self.n }
	}
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for Tolled {
	fn drop(&mut self) {
		run_hook();
	}
}

/// A key whose order, written by hand, runs the hook.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rung {
	pub n: u64,
}

#[cfg(not(target_arch = "wasm32"))]
impl PartialOrd for Rung {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

#[cfg(not(target_arch = "wasm32"))]
impl Ord for Rung {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		run_hook();
		self.n.cmp(&other.n)
	}
}

/// Bytes as many as the caller asks for.
pub struct Buffer {
	bytes: Vec<u8>,
}

impl Buffer {
	/// A buffer of `len` ones.
	pub fn new(len: u32) -> Self {
		Self {
			bytes: vec![1; len as usize],
		}
	}

	/// Zero its bytes: a fill as long as the caller makes it, with no loop in its MIR, so no
	/// leaf call.
	pub fn blank(&mut self) {
		self.bytes.fill(0);
	}

	/// Whether every byte is zero.
	pub fn zeroed(&self) -> bool {
		self.bytes.iter().all(|&b| b == 0)
	}
}

/// A handle to `local`'s count if there is one, else a new local: made where `local`
/// stays, or, with none, wherever a local made from nothing would be.
pub fn local_or_new(local: Option<&Local>) -> Local {
	local.map_or_else(Local::new, Local::share)
}

/// `local_or_new` after a yield: a future that is not `Send`, made where `local` stays,
/// or, with none, wherever a local made from nothing would be.
pub async fn local_or_new_later(local: Option<&Local>) -> Local {
	yielded(0).await;
	local_or_new(local)
}

/// The first local's count bumped if there is one, else the second's.
pub fn bump_either(first: Option<&Local>, second: &Local) -> u32 {
	first.unwrap_or(second).bump()
}

/// What `f` returns of a new local lent it, which it may use as the thread that made it
/// could: a closure Rust calls runs as its caller.
pub fn with_local(f: impl Fn(&Local) -> u32) -> u32 {
	f(&Local::new())
}

thread_local!(static MARK: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });

/// What `f` returns while this thread's mark is `mark`: a closure Rust calls runs as its
/// caller, so a call into Rust it makes sees the mark.
pub fn with_mark(mark: u32, f: impl Fn() -> u32) -> u32 {
	let was = MARK.replace(mark);
	let out = f();
	MARK.set(was);
	out
}

/// This thread's mark: what a [`with_mark`] running on it set, else 0.
pub fn thread_mark() -> u32 {
	MARK.get()
}

/// `with_local` after a yield: the future is `Send`, but the local it lends `f` is made by a
/// later poll, so the future polls where it was made, which a home keeps.
pub async fn with_local_later(f: impl Fn(&Local) -> u32 + Send + 'static) -> u32 {
	yielded(0).await;
	f(&Local::new())
}

/// A new local, made after a yield: the future is `Send`, but its output is not, so it is
/// made where the future is polled.
pub async fn local_after() -> Local {
	yielded(0).await;
	Local::new()
}

/// `n` doubled after a yield, through an `Rc` it holds across it: a future that is not
/// `Send`, though nothing it takes is not.
pub async fn local_later(n: u32) -> u32 {
	let n = std::rc::Rc::new(n);
	yielded(0).await;
	*n * 2
}

/// `n` doubled after a yield, or, when `n` is 0, a `NotFound` I/O error: a future whose
/// error is an object handle, which a poll writes.
pub async fn found_later(n: u32) -> std::io::Result<u32> {
	yielded(0).await;
	match n {
		0 => Err(std::io::Error::new(std::io::ErrorKind::NotFound, "none")),
		n => Ok(n * 2),
	}
}

/// What a poll registers that is not `Send`, as `Waiter` is but through an `Rc`: a future
/// polling with one keeps it between polls, so is not `Send` either.
pub struct LocalWaiter(std::rc::Rc<Waker>);

impl LocalWaiter {
	pub fn new(waker: Waker) -> Self {
		Self(std::rc::Rc::new(waker))
	}

	/// `n` at once: a poll of the waiter it is a method of, which exports as a future
	/// making and keeping it.
	pub fn poll_ready(&self, n: u32) -> Poll<u32> {
		let _ = &self.0;
		Poll::Ready(n)
	}
}

/// `n` tripled at once: a poll through a waiter that is not `Send`, which exports as a
/// future making and keeping it.
pub fn poll_tripled(waiter: &LocalWaiter, n: u32) -> Poll<u32> {
	let _ = &waiter.0;
	Poll::Ready(n * 3)
}

static DROPPED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// A level its clones share through an `Arc`, with no `&mut self` method: a clone no call
/// tells apart from the original, so copies may share one handle.
#[derive(Clone)]
pub struct Gauge {
	level: Arc<Level>,
}

/// What a gauge's clones share, whose drop counts in [`dropped`], as a token's does.
struct Level(std::sync::atomic::AtomicU64);

impl Drop for Level {
	fn drop(&mut self) {
		DROPPED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
	}
}

impl Gauge {
	pub fn new(level: u64) -> Self {
		Self {
			level: Arc::new(Level(level.into())),
		}
	}

	/// Set the level each clone reads.
	pub fn set(&self, level: u64) {
		self.level.0.store(level, std::sync::atomic::Ordering::Relaxed);
	}

	pub fn level(&self) -> u64 {
		self.level.0.load(std::sync::atomic::Ordering::Relaxed)
	}

	/// The level, moving this clone out, which leaves the others.
	pub fn into_level(self) -> u64 {
		self.level()
	}

	/// The level, read once [`yielded`] finishes: a future borrowing this clone meanwhile.
	pub async fn later(&self) -> u64 {
		yielded(0).await;
		self.level()
	}

	/// Whether the level reaches `this`, read once [`yielded`] finishes: a parameter named
	/// as a binding might name the receiver.
	pub async fn reaches(&self, this: u64) -> bool {
		yielded(0).await;
		self.level() >= this
	}
}

/// The gauge lent shared to `watch` for the call.
pub fn watch(gauge: &Gauge, watch: impl FnOnce(&Gauge) -> u64) -> u64 {
	watch(gauge)
}

/// A value set once, through `&self`: its lock sits behind a `Box`, so the type is `Freeze`,
/// yet each clone copies it into a lock of its own, which the clone then sets apart.
#[derive(Clone, Default)]
pub struct Latch {
	value: Box<std::sync::OnceLock<u32>>,
}

impl Latch {
	/// Set the value, unless it was set.
	pub fn set(&self, value: u32) -> bool {
		self.value.set(value).is_ok()
	}

	pub fn get(&self) -> Option<u32> {
		self.value.get().copied()
	}
}

/// A token: every field is `pub`, but its `Drop` must run when C frees it, so it is an
/// object rather than a record.
#[derive(Clone)]
pub struct Token {
	pub id: u32,
}

impl Token {
	pub fn new(id: u32) -> Self {
		Self { id }
	}

	/// The token twice, borrowed: C gets a clone of each, which the array frees.
	pub fn twice(&self) -> Vec<&Token> {
		vec![self, self]
	}
}

impl Drop for Token {
	fn drop(&mut self) {
		DROPPED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
	}
}

/// `len` bytes of `id`'s low byte, whose drop counts in [`dropped`], as a token's does.
pub fn token_bytes(id: u32, len: u32) -> Bytes {
	// The token is held only for its drop.
	struct Owner(#[allow(dead_code)] Token, Vec<u8>);

	impl AsRef<[u8]> for Owner {
		fn as_ref(&self) -> &[u8] {
			&self.1
		}
	}

	Bytes::from_owner(Owner(Token::new(id), vec![id as u8; len as usize]))
}

/// The first `len` of the `of` bytes [`token_bytes`] makes: a slice that keeps its whole
/// buffer.
pub fn token_slice(id: u32, len: u32, of: u32) -> Bytes {
	token_bytes(id, of).slice(..len as usize)
}

/// A payload and its sequence number: a record, whose bytes cross in both ways.
#[derive(Clone)]
pub struct Packet {
	pub seq: u32,
	pub payload: Bytes,
}

impl Packet {
	/// Change a record whose old payload the caller still holds.
	pub fn advance(&mut self) {
		self.seq += 1;
	}
}

/// Each position in a value that can carry an immutable buffer.
#[derive(Clone)]
pub struct ByteFields {
	pub payload: Bytes,
	pub extra: Option<Bytes>,
	pub parts: Vec<Bytes>,
	pub item: ByteItem,
}

/// Bytes in a tagged union.
#[derive(Clone)]
pub enum ByteItem {
	Empty,
	Data(Bytes),
}

static FIELD: [u8; 128] = [37; 128];

/// A full lend or a short copy, all from the same allocation.
pub fn byte_fields(full: bool) -> ByteFields {
	let payload = Bytes::from_static(if full { &FIELD } else { &FIELD[..16] });
	ByteFields {
		payload: payload.clone(),
		extra: Some(payload.clone()),
		parts: vec![payload.clone()],
		item: ByteItem::Data(payload),
	}
}

/// Check the buffer identities Rust gave the caller, including items behind list pointers.
pub fn check_fields(value: ByteFields, borrowed: &ByteFields, batch: Vec<ByteFields>, slice: &[ByteFields]) -> usize {
	let mut total = 0;
	for fields in [&value, borrowed, &batch[0], &slice[0]] {
		let ByteItem::Data(item) = &fields.item else {
			panic!("missing bytes")
		};
		for bytes in [&fields.payload, fields.extra.as_ref().unwrap(), &fields.parts[0], item] {
			// Go copies small returns. Its fixture supplies the same large Rust
			// subrange in every position, including behind both list pointers.
			if value.payload.len() > FIELD.len() {
				assert_eq!(bytes.as_ptr(), value.payload.as_ptr(), "a lent range was copied");
				assert_eq!(bytes.len(), value.payload.len());
			} else {
				assert_eq!(bytes.as_ref(), &FIELD[..bytes.len()]);
				if bytes.len() == FIELD.len() {
					assert_eq!(bytes.as_ptr(), FIELD.as_ptr(), "a lent field was copied");
				}
			}
			total += bytes.len();
		}
	}
	total
}

/// Rust lends both buffers only during the call, including the one inside two options.
pub fn read_field(read: impl FnOnce(Bytes, Option<Option<Bytes>>) -> usize) -> usize {
	read(Bytes::from_static(&FIELD), Some(Some(Bytes::copy_from_slice(&FIELD))))
}

/// Read each packet after its producer returns, calling it twice with separate slots.
pub fn call_packet(make: impl Fn() -> Packet) -> usize {
	let first = make();
	let second = make();
	[first, second]
		.into_iter()
		.map(|packet| {
			if packet.payload.len() == FIELD.len() {
				assert_eq!(packet.payload.as_ptr(), FIELD.as_ptr(), "a closure copied a lend");
			}
			packet.seq as usize + packet.payload.len() + usize::from(packet.payload[0])
		})
		.sum()
}

/// Check that the setter copies the checked handle and takes the payload.
pub fn call_parcel(make: impl FnOnce() -> Parcel) -> u64 {
	let parcel = make();
	parcel.mark.count.wrapping_add(parcel.payload.len() as u64)
}

/// A nested payload and collection followed by a checked fixed-length array.
pub struct PacketBatch {
	pub packet: Packet,
	pub parts: Vec<String>,
	pub tail: [u16; 3],
}

/// A kept closure with both a missing value and a string error.
pub fn call_batch(make: impl FnOnce(u32) -> Result<Option<PacketBatch>, String> + Send + 'static) -> usize {
	let _held = Unwound;
	match make(7) {
		Ok(Some(batch)) => {
			batch.packet.seq as usize
				+ batch.packet.payload.len()
				+ usize::from(batch.packet.payload[0])
				+ batch.parts.join("-").len()
				+ usize::from(batch.tail[2])
		}
		Ok(None) => 0,
		Err(error) => error.len(),
	}
}

/// Check the packet a foreign future gives Rust, after its producer has returned.
pub async fn return_packet(make: impl Future<Output = Packet> + Send) -> usize {
	let packet = make.await;
	if packet.payload.len() == FIELD.len() {
		assert_eq!(packet.payload.as_ptr(), FIELD.as_ptr(), "a future copied a lend");
	}
	packet.payload.len() + usize::from(packet.payload[0])
}

/// The packet after `packet`, which carries its payload on.
pub fn next_packet(packet: Packet) -> Packet {
	Packet {
		seq: packet.seq + 1,
		payload: packet.payload,
	}
}

/// Retry settings: each field is unset until C sets it, and the method of its name
/// resolves it, as Rust's accessors do, and `set_limit` sets it, as Rust's setters do: C
/// names each apart from the field's accessors. Not exhaustive, so an object with getters.
#[non_exhaustive]
pub struct Retry {
	pub limit: Option<u32>,
	pub delay: Option<u32>,
}

impl Retry {
	pub fn new(limit: Option<u32>) -> Self {
		Self { limit, delay: None }
	}

	pub fn limit(&self) -> u32 {
		self.limit.unwrap_or(3)
	}

	pub fn delay(&self) -> u32 {
		self.delay.unwrap_or(100)
	}

	pub fn set_limit(&mut self, limit: u32) {
		self.limit = Some(limit);
	}
}

/// A digest, as moq's FLAC config holds its MD5: an object, whose array field C reads and
/// assigns by value.
#[non_exhaustive]
pub struct Digest {
	pub sum: [u8; 4],
}

impl Digest {
	pub fn new() -> Self {
		Self { sum: [0; 4] }
	}

	/// The sum with each byte flipped: an array taken and returned by value.
	pub fn flipped(&self, mask: [u8; 4]) -> [u8; 4] {
		std::array::from_fn(|i| self.sum[i] ^ mask[i])
	}
}

/// The 4 bytes that 8 hex digits spell, as moq parses a certificate's fingerprint into 32.
pub fn fingerprint(hex: &str) -> Result<[u8; 4], String> {
	if hex.len() != 8 {
		return Err(format!("{} hex digits, not 8", hex.len()));
	}
	let mut sum = [0; 4];
	for (i, byte) in sum.iter_mut().enumerate() {
		*byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).map_err(|e| e.to_string())?;
	}
	Ok(sum)
}

/// An enum whose variant a binding could name as the class of `[u8; 4]`, which keeps them apart.
pub enum Array {
	U8x4(u8),
}

/// A type named as Swift's, which an array's `Hashable` conformance must not take for it.
pub struct Hasher {
	pub seed: u8,
}

/// How many tokens have dropped.
pub fn dropped() -> u32 {
	DROPPED.load(std::sync::atomic::Ordering::Relaxed)
}

/// Both tallies bumped: C may pass one handle twice, which Rust allows of `&`.
pub fn bump_both(a: &Tally, b: &Tally) -> u32 {
	a.bump() + b.bump()
}

/// What `by` returns, plus `by_data`: a closure taking nothing, whose data C names apart.
pub fn offset(by: impl Fn() -> u32, by_data: u32) -> u32 {
	by() + by_data
}

/// What `by_` returns, plus `c_by_`: names C++ gives a closure's trampoline and a parameter
/// renamed apart from a generated name, which must stay apart.
pub fn shift(by_: impl Fn() -> u32, c_by_: u32) -> u32 {
	by_() + c_by_
}

/// A position, which C reaches only as [`walk`] lends it.
pub struct Cursor {
	at: u64,
}

impl Cursor {
	pub fn at(&self) -> u64 {
		self.at
	}
}

/// A cursor at each of `0..steps` lent shared to `visit`, summing what it returns.
pub fn walk(steps: u64, mut visit: impl FnMut(&Cursor) -> u64) -> u64 {
	(0..steps).map(|at| visit(&Cursor { at })).sum()
}

/// An enum without variants: no value is one, so C never holds one, as an object no export
/// returns, and the bindings leave it out.
pub enum Void {}

/// An object no export returns but its own method, so C never holds one: left out of the
/// bindings, with what takes it, and listed in the census.
pub struct Lease(u8);

impl Lease {
	pub fn split(&mut self) -> Lease {
		Lease(self.0)
	}
}

/// What C can never call, since it never holds a `Lease`.
pub fn release(lease: Lease) -> u8 {
	lease.0
}

/// A generic type no export instantiates, so C never holds one either.
pub struct Unnamed<T>(pub T);

/// Each of `0..steps` passed to `visit`, which returns nothing; how many it visited.
pub fn each(steps: u32, mut visit: impl FnMut(u32)) -> u32 {
	(0..steps).for_each(&mut visit);
	steps
}

/// The tally lent shared to `peek` for the call, on one thread, as it is not `Sync`.
pub fn peek(tally: &Tally, peek: impl FnOnce(&Tally) -> u32) -> u32 {
	peek(tally)
}

/// The length of a payload, borrowed for the call.
pub fn len(payload: &[u8]) -> usize {
	payload.len()
}

/// Converts into owned bytes, as moq's `IntoBytes` does: text implements it too, but its
/// supertrait makes a parameter it bounds bytes, and owned ones, as it must be `'static`.
pub trait Payload: AsRef<[u8]> + 'static {
	fn into_bytes(self) -> Bytes;
}

impl Payload for Bytes {
	fn into_bytes(self) -> Bytes {
		self
	}
}

impl Payload for Vec<u8> {
	fn into_bytes(self) -> Bytes {
		self.into()
	}
}

impl Payload for String {
	fn into_bytes(self) -> Bytes {
		self.into()
	}
}

impl Payload for &'static str {
	fn into_bytes(self) -> Bytes {
		Bytes::from_static(self.as_bytes())
	}
}

impl Payload for &'static [u8] {
	fn into_bytes(self) -> Bytes {
		Bytes::from_static(self)
	}
}

/// A payload's bytes in hex, which need not be UTF-8.
pub fn hex(payload: impl Payload) -> String {
	payload.into_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

/// A value and when it was stamped, as moq's `Timed` is, which bytes convert into. Hidden,
/// so a parameter that converts into one takes what converts instead.
#[doc(hidden)]
pub struct Timed<P> {
	pub value: P,
	pub at: Option<Stamp>,
}

impl<B: AsRef<[u8]>> From<B> for Timed<Bytes> {
	fn from(value: B) -> Self {
		Self {
			value: Bytes::copy_from_slice(value.as_ref()),
			at: None,
		}
	}
}

/// A timed payload's bytes in hex, which need not be UTF-8, owned as it is `'static`.
pub fn timed_hex(payload: impl Into<Timed<Bytes>> + 'static) -> String {
	hex(payload.into().value)
}

/// A timed payload on a track, which what converts into one converts into.
pub struct Sample(Timed<Bytes>);

impl<T: Into<Timed<Bytes>>> From<T> for Sample {
	fn from(value: T) -> Self {
		Self(value.into())
	}
}

/// A sample's bytes in hex, which need not be UTF-8, two conversions from what C lends.
pub fn sample_hex(sample: impl Into<Sample>) -> String {
	hex(sample.into().0.value)
}

/// A sample queued past the conversion, so what converts into it is owned.
pub struct Queued(Sample);

impl<T: Into<Sample> + 'static> From<T> for Queued {
	fn from(value: T) -> Self {
		Self(value.into())
	}
}

/// A queued sample's bytes in hex, which need not be UTF-8, three conversions from owned bytes.
pub fn queued_hex(queued: impl Into<Queued>) -> String {
	hex(queued.into().0.0.value)
}

/// A name from a label, or from what converts into a `Tock`, which converts from what
/// converts into a `Tick`: a cycle, which only the label leaves.
pub struct Tick(String);

impl From<Label> for Tick {
	fn from(label: Label) -> Self {
		Self(label.name)
	}
}

impl<T: Into<Tock> + Copy> From<T> for Tick {
	fn from(value: T) -> Self {
		Self(value.into().0)
	}
}

/// What converts into a `Tick` converts into a `Tock`.
pub struct Tock(String);

impl<T: Into<Tick> + Copy> From<T> for Tock {
	fn from(value: T) -> Self {
		Self(value.into().0)
	}
}

/// The name a `Tick` takes.
pub fn tick_name(tick: impl Into<Tick>) -> String {
	tick.into().0
}

/// A label's name, scoped to a lifetime it borrows nothing for.
pub struct Scoped<'a>(String, std::marker::PhantomData<&'a ()>);

impl From<Label> for Scoped<'_> {
	fn from(label: Label) -> Self {
		Self(label.name, std::marker::PhantomData)
	}
}

/// What converts into a `Scoped<'static>`, which an owned label does.
pub struct Rooted(Scoped<'static>);

impl<T: Into<Scoped<'static>>> From<T> for Rooted {
	fn from(value: T) -> Self {
		Self(value.into())
	}
}

/// The name a `Rooted` takes, through a target whose lifetime is `'static`.
pub fn rooted_name(rooted: impl Into<Rooted>) -> String {
	rooted.into().0.0
}

/// Text copied from a borrow, so `'static` whatever it borrowed.
pub struct Copied<'a>(String, std::marker::PhantomData<&'a ()>);

impl<'a> From<&'a str> for Copied<'static> {
	fn from(text: &'a str) -> Self {
		Self(text.to_string(), std::marker::PhantomData)
	}
}

/// What converts into a `Copied<'static>`, which a borrow C lends does.
pub struct Stored(Copied<'static>);

impl<T: Into<Copied<'static>>> From<T> for Stored {
	fn from(value: T) -> Self {
		Self(value.into())
	}
}

/// The text a `Stored` takes, through a target whose lifetime its source does not borrow for.
pub fn stored_text(stored: impl Into<Stored>) -> String {
	stored.into().0.0
}

/// A label's name, layered over a `Vec` of its first type once more for each conversion,
/// until its second type is no longer `u8`.
pub struct Layer<T, U>(String, std::marker::PhantomData<(T, U)>);

impl From<Label> for Layer<u8, u8> {
	fn from(label: Label) -> Self {
		Self(label.name, std::marker::PhantomData)
	}
}

impl<T, S: Into<Layer<Vec<T>, T>> + Copy> From<S> for Layer<T, u8> {
	fn from(value: S) -> Self {
		Self(value.into().0, std::marker::PhantomData)
	}
}

/// The name a `Layer<u8, u8>` takes, through a chain that grows twice and ends.
pub fn layer_name(layer: impl Into<Layer<u8, u8>>) -> String {
	layer.into().0
}

pub fn greet(name: impl Into<String>, shape: Shape) -> String {
	format!("hello {}, a {shape:?}", name.into())
}

pub fn describe(event: &Event) -> String {
	format!("{event:?}")
}

/// Two values: a generic record, which exports at each instance it infers. Its second
/// parameter defaults to its first, as an instance's name leaves it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair<L, R = L> {
	pub left: L,
	pub right: R,
}

impl<L: Copy, R: Copy> Pair<L, R> {
	/// The pair swapped: another instance, unless both are of one type.
	pub fn swap(&self) -> Pair<R, L> {
		Pair {
			left: self.right,
			right: self.left,
		}
	}

	/// Whether the sides are equal: a method of only the instances whose sides compare.
	pub fn even(&self) -> bool
	where
		L: PartialEq<R>,
	{
		self.left == self.right
	}
}

/// An impl of one instance, whose methods no other instance has, and which infers it.
impl Pair<u32> {
	pub fn sum(&self) -> u32 {
		self.left + self.right
	}

	/// The left value as a byte, beside `right`: the one instance that names the result
	/// fills the type parameter, with `Size`, and names this instance.
	pub fn beside<T: Copy>(&self, right: T) -> Pair<u8, T> {
		Pair {
			left: self.left as u8,
			right,
		}
	}
}

/// A size tagged with a byte: a signature that names an instance, which infers it, and
/// its `swap` the other way around.
pub fn tag(size: Size, tag: u8) -> Pair<Size, u8> {
	Pair { left: size, right: tag }
}

/// A stack: a generic object, at its default of objects, whose handles move in and out.
#[derive(Debug, Default)]
pub struct Stack<T = Counter> {
	items: Vec<T>,
}

impl<T> Stack<T> {
	pub fn new() -> Self {
		Self { items: Vec::new() }
	}

	pub fn push(&mut self, item: T) {
		self.items.push(item);
	}

	pub fn pop(&mut self) -> Option<T> {
		self.items.pop()
	}

	pub fn depth(&self) -> usize {
		self.items.len()
	}

	/// The depth past `from`'s seed: a generic type's generic method.
	pub fn depth_past(&self, from: impl Seed<u64>) -> u64 {
		self.items.len() as u64 + from.seed()
	}
}

/// What a [`Counter`] can start from: generic, so no foreign implementation takes it, and a
/// parameter it bounds exports at each type the exports implement it for, by reference,
/// which also implements it, so C keeps its handle.
pub trait Seed<T> {
	fn seed(&self) -> T;
}

/// A weight, implemented for `Point` and for `&Point` apart, which both choose `&Point`:
/// one instance of a parameter it bounds.
impl Seed<u32> for Point {
	fn seed(&self) -> u32 {
		self.x.unsigned_abs() + self.y.unsigned_abs()
	}
}

impl Seed<u32> for &Point {
	fn seed(&self) -> u32 {
		Seed::<u32>::seed(*self)
	}
}

/// Two generic records whose instances name each other, as `Left<Right<u8>>` and
/// `Right<Left<u8>>` do: each instance is named without the other's name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Left<T> {
	pub value: T,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Right<T> {
	pub value: T,
}

/// The sum of what each holds inside.
pub fn cross(left: Left<Right<u8>>, right: Right<Left<u8>>) -> u8 {
	left.value.value + right.value.value
}

/// A handle made only by an impl of an instance holding another, which nothing else
/// names: inferring the outer instance infers the inner one.
pub struct Outer<T>(T);

impl Outer<Inner<u8>> {
	pub fn new(value: u8) -> Self {
		Self(Inner { value })
	}

	pub fn get(&self) -> u8 {
		self.0.value
	}
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inner<T> {
	pub value: T,
}

/// `from`'s seed, which outlives the call, so a reference to a value C passes cannot be
/// it: each instance takes its value.
pub fn kept(from: impl Seed<u64> + 'static) -> u64 {
	from.seed()
}

/// Outlives what it is called with, as its supertrait says, and consumes itself, so no
/// callback implements it.
pub trait Kept: 'static {
	fn kept(self) -> i32;
}

impl Kept for Point {
	fn kept(self) -> i32 {
		self.x - self.y
	}
}

impl Kept for &'static Point {
	fn kept(self) -> i32 {
		self.y - self.x
	}
}

/// As `kept`, with the bound that outlives the call implied by `Kept`: it takes a value.
pub fn keep(kept: impl Kept) -> i32 {
	kept.kept()
}

/// `kept`'s, or 0 without one: `K` exports at each type implementing `Kept`, and the
/// parameter naming it at the option of each.
pub fn kept_or<K: Kept>(kept: impl Into<Option<K>>) -> i32 {
	kept.into().map_or(0, Kept::kept)
}

/// Implemented for what `Kept` is, as moq's `Boxable` is for each `Session`: a blanket impl,
/// which C cannot implement apart, so a parameter it bounds exports at each type implementing
/// what the impl requires.
pub trait Keeper: Kept + Copy {}

impl<K: Kept + Copy> Keeper for K {}

/// As `keep`, through the blanket impl.
pub fn keeper(keeper: impl Keeper) -> i32 {
	keeper.kept()
}

/// A generic record only a constant names, which infers its instance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boxed<T> {
	pub value: T,
}

pub const BOXED: Boxed<u16> = Boxed { value: 42 };

/// Whether `log` kept a line, boxed: an instance only a function taking a foreign
/// implementation names.
pub fn keeps(log: impl Log) -> Boxed<u8> {
	Boxed {
		value: u8::from(log.log(2, "keeps")),
	}
}

/// `from`'s weight.
pub fn weigh(from: impl Seed<u32>) -> u32 {
	from.seed()
}

impl<S: Seed<u64>> Seed<u64> for &S {
	fn seed(&self) -> u64 {
		(**self).seed()
	}
}

impl Seed<u64> for Counter {
	fn seed(&self) -> u64 {
		self.value
	}
}

impl Seed<u64> for Point {
	fn seed(&self) -> u64 {
		u64::from(self.x.unsigned_abs()) + u64::from(self.y.unsigned_abs())
	}
}

/// A point scales an area of dep-fixture's by its distance from the origin along each axis.
impl dep::Factor<u32> for Point {
	fn factor(&self) -> u32 {
		self.x.unsigned_abs() + self.y.unsigned_abs()
	}
}

impl Seed<u64> for Size {
	fn seed(&self) -> u64 {
		u64::from(self.width) * u64::from(self.height)
	}
}

/// Each side of `pair` through `f`, summed: a function inferred at each instance of
/// `Pair` whose sides are alike, taking a lent closure of the inferred type.
pub fn apply<T: Copy, F: Fn(T) -> u32>(pair: Pair<T>, f: F) -> u32 {
	f(pair.left) + f(pair.right)
}

/// Each side of `pair` to `log`, returning how many it kept: inferred as `apply` is,
/// taking a foreign implementation.
pub fn report<T: Copy + fmt::Debug, L: Log>(pair: Pair<T>, log: L) -> u32 {
	[pair.left, pair.right]
		.iter()
		.filter(|side| log.log(1, &format!("{side:?}")))
		.count() as u32
}

/// What a log kept, made from any log.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogCount {
	pub kept: u32,
}

/// A count, which C cannot implement as it needs `Copy`: a parameter it bounds exports at
/// each type implementing it.
pub trait Tallied: Copy {
	fn tally(self) -> u32;
}

impl Tallied for LogCount {
	fn tally(self) -> u32 {
		self.kept
	}
}

impl Tallied for Point {
	fn tally(self) -> u32 {
		self.x.unsigned_abs()
	}
}

impl<L: Log> From<L> for LogCount {
	fn from(log: L) -> Self {
		Self {
			kept: u32::from(log.log(3, "tally")),
		}
	}
}

/// What `log` kept, as each tally that converts from a log: `LogCount`, and not `Point`,
/// which is `Tallied` too but converts from no log.
pub fn tally<T: Tallied + From<L>, L: Log>(log: L) -> u32 {
	T::from(log).tally()
}

/// A wrapped value, which only its impl of `Seed<u64>` at `Wrap<u32>` names: each
/// function taking a seed infers that instance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wrap<T> {
	pub value: T,
}

impl Seed<u64> for Wrap<u32> {
	fn seed(&self) -> u64 {
		u64::from(self.value) * 10
	}
}

/// A second `Point`, whose last segment clashes with the crate root's: an instance named
/// by it takes its module too, and one named by the other keeps the shorter name.
pub mod polar {
	/// A point by its angle in turns and its distance from the origin.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub struct Point {
		pub turns: u8,
		pub distance: u32,
	}

	impl super::Seed<u64> for Point {
		fn seed(&self) -> u64 {
			u64::from(self.turns) + u64::from(self.distance)
		}
	}

	/// The point `distance` out at turn zero, or none at the origin, which has no angle: a
	/// function named as the type it returns.
	pub fn point(distance: u32) -> Option<Point> {
		(distance > 0).then_some(Point { turns: 0, distance })
	}

	/// A part of a turn, in 256ths.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub struct Turn {
		pub part: u8,
	}
}

/// A count of whole turns, whose name joins in Pascal case as `polar::Turn`'s does: a
/// language that joins them keeps where the other's path splits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolarTurn {
	pub whole: u8,
}

/// `whole` and `part` turns together, in 256ths: two types whose paths join alike.
pub fn wind(whole: PolarTurn, part: polar::Turn) -> u32 {
	u32::from(whole.whole) * 256 + u32::from(part.part)
}

/// The area of `size`: a function named as a type it does not return.
pub fn area(size: Size) -> u64 {
	u64::from(size.width) * u64::from(size.height)
}

impl Counter {
	/// A counter named `name` at `from`'s seed: an `impl Trait` argument, at an instance
	/// for each implementation.
	pub fn seeded(name: &str, from: impl Seed<u64>) -> Counter {
		Counter::new(name, from.seed())
	}
}

/// The seed of `T`'s default and `from`'s: a type parameter no argument names, which the
/// call names, beside an `impl Trait` one.
pub fn seeds<T: Seed<u64> + Default>(from: impl Seed<u64>) -> u64 {
	T::default().seed() + from.seed()
}

/// An area grown by `by` on each side: another export's types, across crates.
pub fn grow(area: &Area, by: u32) -> Area {
	let size = area.size();
	Area::new(Size {
		width: size.width + by,
		height: size.height + by,
	})
}

/// A slot whose method `value` only `Slot<u8>` has, so its path alone names `Slot<u32>`'s
/// field and `Slot<u8>`'s method. Not exhaustive, so an object with getters.
#[non_exhaustive]
pub struct Slot<T> {
	pub value: T,
}

impl<T> Slot<T> {
	pub fn new(value: T) -> Self {
		Self { value }
	}
}

impl Slot<u8> {
	/// The value widened and doubled, apart from the field.
	pub fn value(&self) -> u16 {
		u16::from(self.value) * 2
	}
}

/// A wide slot: a signature that names `Slot<u32>`, which infers it.
pub fn wide(value: u32) -> Slot<u32> {
	Slot::new(value)
}

/// A peer: a record of a socket address and its names, which holds a `Vec`.
#[derive(Clone, Debug, PartialEq)]
pub struct Peer {
	pub addr: std::net::SocketAddr,
	pub names: Vec<String>,
}

impl Peer {
	/// Its names, each borrowed.
	pub fn aliases(&self) -> Vec<&str> {
		self.names.iter().map(String::as_str).collect()
	}

	/// The peer at the next port, also named `name`.
	pub fn next(&self, name: &str) -> Peer {
		let mut addr = self.addr;
		addr.set_port(addr.port() + 1);
		let mut names = self.names.clone();
		names.push(name.to_string());
		Peer { addr, names }
	}
}

/// `url`'s host, if it has one.
pub fn host(url: &url::Url) -> Option<String> {
	url.host_str().map(str::to_string)
}

/// `path` resolved against `base`, or why it does not resolve.
pub fn resolve(base: url::Url, path: &str) -> Result<url::Url, String> {
	base.join(path).map_err(|err| err.to_string())
}

/// Each address's port.
pub fn ports(addrs: Vec<std::net::SocketAddr>) -> Vec<u16> {
	addrs.iter().map(std::net::SocketAddr::port).collect()
}

/// `ttl` doubled, saturating, so `Duration::MAX` stays forever.
pub fn doubled_ttl(ttl: Duration) -> Duration {
	ttl.saturating_mul(2)
}

/// `name` in `dir`.
pub fn file(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
	dir.join(name)
}

/// A path whose bytes are not UTF-8, as a Unix or WASI path may be.
#[cfg(any(unix, target_os = "wasi"))]
pub fn stray() -> std::path::PathBuf {
	#[cfg(unix)]
	use std::os::unix::ffi::OsStringExt;
	#[cfg(target_os = "wasi")]
	use std::os::wasi::ffi::OsStringExt;
	std::path::PathBuf::from(std::ffi::OsString::from_vec(vec![0xff]))
}

/// Lends [`stray`]'s path to `visit`.
#[cfg(any(unix, target_os = "wasi"))]
pub fn visit_stray(visit: impl Fn(&std::path::Path)) {
	visit(&stray());
}

/// The Unicode scalar after `c`, if any.
pub fn next_char(c: char) -> Option<char> {
	char::from_u32(c as u32 + 1)
}

/// `duration` plus `by`, unless past [`Duration::MAX`]: Rust's seconds are a `u64`.
pub fn extended(duration: Duration, by: Duration) -> Option<Duration> {
	duration.checked_add(by)
}

/// Each path's parent, if it has one.
pub fn parents(paths: Vec<std::path::PathBuf>) -> Vec<Option<std::path::PathBuf>> {
	paths
		.iter()
		.map(|path| path.parent().map(std::path::Path::to_path_buf))
		.collect()
}

/// The words of `text`.
pub fn words(text: &str) -> Vec<String> {
	text.split_whitespace().map(str::to_string).collect()
}

/// `words` joined by spaces, or `none` for none.
pub fn sentence(words: Option<Vec<String>>) -> String {
	words.map_or_else(|| "none".to_string(), |words| words.join(" "))
}

/// Appends `value` in decimal and a comma to `buf`, as moq's encoders append to an
/// `impl BufMut`, which takes a `Vec<u8>`: C passes the bytes in, and Rust writes back
/// what the call left in them.
pub fn put_number(value: u32, buf: &mut impl bytes::BufMut) {
	buf.put_slice(format!("{value},").as_bytes());
}

/// `w235` a second later: a parameter named as Kotlin's generated writer of it would be,
/// whose name the writer must take apart from it.
pub fn second_later(w235: Duration) -> Duration {
	w235.saturating_add(Duration::from_secs(1))
}

/// Takes the first byte of `r` as a decimal digit, as moq's decoders take from an
/// `impl Buf`, which takes `Bytes`. It takes the byte even when it fails, and Rust writes
/// back what the call left on either path. Named `r`, as moq's `varint::decode_quic`'s
/// is, the name a binding's reader of what Rust wrote back might take.
pub fn digit(r: &mut impl bytes::Buf) -> Result<u8, Error> {
	match r.has_remaining() {
		false => Err(Error::Underflow { by: 1 }),
		true => match r.get_u8() {
			digit @ b'0'..=b'9' => Ok(digit - b'0'),
			_ => Err(Error::Overflow),
		},
	}
}

/// Appends `byte` to an entry's bytes and counts it, returning the count: a tuple holding
/// bytes, written back beside the value C returns.
pub fn push_counted(entry: &mut (Vec<u8>, u32), byte: u8) -> u32 {
	entry.0.push(byte);
	entry.1 += 1;
	entry.1
}

/// Moves `point` by `by` on each axis: a record, written back.
pub fn nudge(point: &mut Point, by: i32) {
	point.x += by;
	point.y += by;
}

/// Nudge `point` by the length of `refusal`'s reason: a value Rust writes back beside an
/// object a check of can fail.
pub fn nudge_by(point: &mut Point, refusal: &Refusal) {
	nudge(point, i32::try_from(refusal.reason.len()).unwrap_or(i32::MAX));
}

/// A config of a crate the facade re-exports nothing from, behind an `Arc`, as moq-tokio's
/// listener returns rustls's: an opaque handle, which Rust takes back.
pub fn secure(alpn: &str) -> Arc<tls::Config> {
	Arc::new(tls::Config::new(alpn))
}

/// The ALPN of a config [`secure`] made, taken back by value.
pub fn alpn(config: Arc<tls::Config>) -> String {
	config.alpn().to_string()
}

/// [`alpn`], lent.
pub fn alpn_lent(config: &Arc<tls::Config>) -> String {
	config.alpn().to_string()
}

/// A certificate of a crate the facade re-exports nothing from, by value, with no public
/// path there, as moq-tokio's rustls root certificates: an opaque handle, which Rust takes
/// back or borrows.
pub fn certify(der: &[u8]) -> tls::held::Cert {
	tls::held::Cert::new(der)
}

/// The length of `bytes`, through another crate's future that borrows them but resolves
/// to an owned count: a future, not an opaque handle.
pub fn byte_len(bytes: &[u8]) -> tls::held::Pending<'_> {
	tls::held::Pending(bytes)
}

/// The length of a certificate [`certify`] made, lent.
pub fn cert_len(cert: &tls::held::Cert) -> usize {
	cert.der().len()
}

/// The bytes of a certificate [`certify`] made, taken back by value.
pub fn cert_der(cert: tls::held::Cert) -> Vec<u8> {
	cert.der().to_vec()
}

/// The total length of a chain of certificates, each taken back by value.
pub fn chain_len(chain: Vec<tls::held::Cert>) -> usize {
	chain.iter().map(|cert| cert.der().len()).sum()
}

/// Another crate's session with no public path there, which no export returns: left out, since C can never
/// hold one.
pub fn handover(session: tls::held::Handoff) -> u32 {
	session.id
}

/// A certificate's length, or why it is refused: another crate's error, which crosses as
/// its message though `blame` names it as a handle no export returns.
pub fn verify(cert: &tls::held::Cert) -> Result<u32, tls::held::Invalid> {
	match cert.der().len() {
		0 => Err(tls::held::Invalid {
			reason: "empty".to_string(),
		}),
		len => Ok(len as u32),
	}
}

/// `text`'s length, or why it is no certificate: another crate's error borrowing `text`,
/// which crosses as its message, so nothing outlives the call.
pub fn parse_cert(text: &str) -> Result<u32, tls::held::Malformed<'_>> {
	match text.is_empty() {
		true => Err(tls::held::Malformed(text)),
		false => Ok(text.len() as u32),
	}
}

/// `parse_cert` as a future: its error borrows `text`, which the future owns, so the glue
/// makes it its message before the future ends.
pub async fn parse_later(text: &str) -> Result<u32, tls::held::Malformed<'_>> {
	parse_cert(text)
}

/// Another crate's error taken back by value, which no export returns: left out.
pub fn blame(err: tls::held::Invalid) -> String {
	err.to_string()
}

/// Another crate's trait object behind an `Arc`: an opaque handle, taken back as the `Arc`.
pub fn resolver(name: &str) -> Arc<dyn tls::held::Resolver> {
	Arc::new(tls::held::Named(name.to_string()))
}

/// The name a resolver resolves, from its handle.
pub fn resolved(resolver: Arc<dyn tls::held::Resolver>) -> String {
	resolver.name()
}

/// A resolver as a tuple struct's field, whose accessors each binding names as its `_0`.
pub struct Resolving(pub Arc<dyn tls::held::Resolver>);

impl Resolving {
	pub fn new(name: &str) -> Self {
		Self(resolver(name))
	}
}

/// Codecs, each another crate's `&'static dyn Codec`, held by value in an opaque handle.
pub struct Codecs {
	pub list: Vec<&'static dyn tls::held::Codec>,
	seen: u8,
}

impl Codecs {
	pub fn new() -> Self {
		Self {
			list: vec![&tls::held::ZLIB, &tls::held::BROTLI],
			seen: 0,
		}
	}

	/// The ids of the listed codecs, in order, as one number of a digit each.
	pub fn ids(&mut self) -> u32 {
		self.seen += 1;
		self.list.iter().fold(0, |n, codec| n * 10 + u32::from(codec.id()))
	}
}

impl Default for Codecs {
	fn default() -> Self {
		Self::new()
	}
}

/// An I/O error, which `IoError` maps by its role.
pub fn failure(message: &str) -> std::io::Error {
	std::io::Error::other(message.to_string())
}

/// The failure's message, borrowed from its handle.
pub fn failure_message(error: &std::io::Error) -> String {
	error.to_string()
}

/// The failure's kind, taken back by value.
pub fn failure_kind(error: std::io::Error) -> String {
	format!("{:?}", error.kind())
}

/// The failure's OS code, if any, taken back by value.
pub fn failure_code(error: std::io::Error) -> Option<i32> {
	error.raw_os_error()
}

/// Fails as an OS call does with `code`, or else, when `code` is 0, with `message` of
/// the kind `invalid` picks, so equal messages may carry different kinds.
pub fn attempt_io(code: i32, message: &str, invalid: bool) -> std::io::Result<u32> {
	use std::io::{Error, ErrorKind};
	match (code, invalid) {
		(0, true) => Err(Error::new(ErrorKind::InvalidData, message.to_string())),
		(0, false) => Err(Error::new(ErrorKind::NotFound, message.to_string())),
		(code, _) => Err(Error::from_raw_os_error(code)),
	}
}

/// [`attempt_io`] through `futures-io`'s re-export of `std::io::Result`, which a
/// dependency's own path must not name in the glue.
pub fn attempt_futures_io(code: i32) -> futures_io::Result<u32> {
	Err(futures_io::Error::from_raw_os_error(code))
}

/// A standard library value no exported type maps: an opaque handle held by value.
pub fn unparsed(text: &str) -> std::num::ParseIntError {
	text.parse::<u8>().expect_err("not a u8")
}

/// The parse error's message, borrowed from its handle.
pub fn unparsed_message(error: &std::num::ParseIntError) -> String {
	error.to_string()
}

/// The parse error's kind, taken back by value.
pub fn unparsed_kind(error: std::num::ParseIntError) -> String {
	format!("{:?}", error.kind())
}

/// The sum of what an iterator yields, which C passes as the array of its items.
pub fn sum_all(items: impl Iterator<Item = u32>) -> u32 {
	items.sum()
}

/// What a counter weighs, owned or borrowed, which C cannot implement for its constant.
pub trait Weigh {
	const SCALE: u64;
	fn weight(&self) -> u64;
}

impl Weigh for Counter {
	const SCALE: u64 = 1;
	fn weight(&self) -> u64 {
		self.get() * Self::SCALE
	}
}

impl Weigh for &Counter {
	const SCALE: u64 = 10;
	fn weight(&self) -> u64 {
		self.get() * Self::SCALE
	}
}

/// The heavier of two, `a` on a tie: at `&Counter`, lent from both, as its instance's erased
/// lifetime may be either's.
pub fn heavier<T: Weigh>(a: T, b: T) -> T {
	if b.weight() > a.weight() { b } else { a }
}

/// The weights of an iterator's items summed: C passes the array of its counters, each
/// moved in, so `&Counter`'s weight is not taken.
pub fn weigh_all<I: Iterator<Item = W>, W: Weigh>(items: I) -> u64 {
	items.map(|item| item.weight()).sum()
}

/// The total length of borrowed byte strings, as moq-tokio's TLS acceptor reads offered ALPNs.
pub fn offered_len<'a>(alpns: impl Iterator<Item = &'a [u8]>) -> usize {
	alpns.map(<[u8]>::len).sum()
}

/// Words joined with spaces: an `IntoIterator` of what converts to `&str`, as moq-tokio's
/// WebSocket listener takes its protocols.
pub fn join_words<I, S>(words: I) -> String
where
	I: IntoIterator<Item = S>,
	S: AsRef<str>,
{
	let words: Vec<String> = words.into_iter().map(|w| w.as_ref().to_string()).collect();
	words.join(" ")
}

/// Bytes that must outlive every handle, as rustls's `CertificateDer::from_slice` borrows
/// its DER: the glue interns them.
pub struct Der<'a>(&'a [u8]);

impl<'a> Der<'a> {
	pub fn from_slice(bytes: &'a [u8]) -> Self {
		Self(bytes)
	}

	/// Whether both values borrow the very same slice.
	pub fn shares(&self, other: &Self) -> bool {
		std::ptr::eq(self.0, other.0)
	}

	pub fn bytes(&self) -> Vec<u8> {
		self.0.to_vec()
	}
}

/// Reads a stream no type C holds implements: left out, as C never holds one.
pub fn pump<T: tls::held::Stream>(mut stream: T) -> u8 {
	stream.read()
}

/// A session of `alpn` lasting `seconds`, from a crate the facade re-exports nothing from:
/// its type exports by its path there, and its error crosses as its message.
pub fn resume(alpn: &str, seconds: u32) -> Result<tls::Session, tls::Error> {
	tls::resume(alpn, seconds)
}

/// `text`'s length, or 0 for none: an optional borrow, lent as the borrow alone is.
pub fn either(text: Option<&str>) -> usize {
	text.map_or(0, str::len)
}

/// [`either`], once [`yielded`] finishes: a future owning what it lends.
pub async fn either_later(text: Option<&str>) -> usize {
	yielded(0).await;
	either(text)
}

/// `payload` after `prefix`, if any.
pub fn prefixed(payload: &[u8], prefix: Option<&[u8]>) -> Vec<u8> {
	[prefix.unwrap_or_default(), payload].concat()
}

/// The sum of `a`, `b`, and `c`, if any: a list owned, then lent as a slice and as itself.
pub fn sum_lists(a: Vec<i32>, b: Option<&[i32]>, c: Option<&Vec<i32>>) -> i32 {
	a.iter()
		.chain(b.unwrap_or_default())
		.chain(c.into_iter().flatten())
		.sum()
}

/// `point`'s coordinates summed, or 0 for none: an optional value, lent shared.
pub fn coordinates(point: Option<&Point>) -> i32 {
	point.map_or(0, |point| point.x + point.y)
}

/// `bytes` in chunks of up to `size`, which is not 0.
pub fn chunks(bytes: &[u8], size: usize) -> Vec<Vec<u8>> {
	bytes.chunks(size).map(<[u8]>::to_vec).collect()
}

/// A counter for each name, at 1.
pub fn counters(names: Vec<String>) -> Vec<Counter> {
	names.iter().map(|name| Counter::new(name, 1)).collect()
}

/// The counters' values summed, none counting 0: each moves in, through an `Option` or a
/// `Box`.
pub fn worth(some: Option<Vec<Counter>>, boxed: Box<Vec<Counter>>) -> u64 {
	some.into_iter().flatten().chain(*boxed).map(|c| c.get()).sum()
}

/// The counter's value, unless none: an object's option in a tuple of one.
pub fn held_count(held: Option<(Counter,)>) -> Option<u64> {
	held.map(|(counter,)| counter.get())
}

/// A counter at 1 named `name`, unless none: options behind a `Box`, of text in and of an
/// object out.
pub fn boxed_counter(name: Box<Option<String>>) -> Box<Option<Counter>> {
	Box::new(name.map(|name| Counter::new(&name, 1)))
}

/// The counter's name, unless none: options behind a `Box`, of an object in and of text out.
pub fn boxed_name(boxed: Box<Option<Counter>>) -> Box<Option<String>> {
	Box::new(boxed.map(|counter| counter.name))
}

/// `value` less `_value`, wrapping: two parameters whose names differ only in an
/// underscore.
pub fn less(value: u32, _value: u32) -> u32 {
	value.wrapping_sub(_value)
}

/// Each row's sum.
pub fn sums(rows: Vec<Vec<u32>>) -> Vec<u32> {
	rows.iter().map(|row| row.iter().sum()).collect()
}

/// Each set's least item, from sets, which no block holds, nested as `sums`' rows are.
pub fn least(sets: Vec<std::collections::BTreeSet<u32>>) -> Vec<std::collections::BTreeSet<u32>> {
	sets.into_iter().map(|set| set.into_iter().take(1).collect()).collect()
}

/// `items` without its last, beside that last, or 0 when empty: a tuple holding a block.
pub fn split_last(mut items: Vec<i32>) -> (Vec<i32>, u32) {
	let last = items.pop().unwrap_or(0);
	(items, last.unsigned_abs())
}

/// A record whose field takes the name a language's `equals` gives its argument.
#[derive(Clone, Debug, PartialEq)]
pub struct Shadowed {
	pub other: Vec<i32>,
	pub a: u8,
	pub b: u8,
}

/// A list of each fixed-width integer and float type, each crossing as one block.
#[derive(Clone, Debug, PartialEq)]
pub struct Numbers {
	pub u16s: Vec<u16>,
	pub u32s: Box<[u32]>,
	pub u64s: Vec<u64>,
	pub i8s: Vec<i8>,
	pub i16s: Vec<i16>,
	pub i32s: Vec<i32>,
	pub i64s: Vec<i64>,
	pub f32s: Vec<f32>,
	pub f64s: Vec<f64>,
	pub some: Option<Vec<i32>>,
}

impl Numbers {
	/// Each type's edges: its least, 0, 1, and its greatest; for floats, also -0.0, the
	/// least subnormal, the infinities, and a NaN with a payload.
	pub fn edges() -> Self {
		Self {
			u16s: vec![0, 1, u16::MAX],
			u32s: Box::new([0, 1, u32::MAX]),
			u64s: vec![0, 1, u64::MAX],
			i8s: vec![i8::MIN, -1, 0, 1, i8::MAX],
			i16s: vec![i16::MIN, -1, 0, 1, i16::MAX],
			i32s: vec![i32::MIN, -1, 0, 1, i32::MAX],
			i64s: vec![i64::MIN, -1, 0, 1, i64::MAX],
			f32s: vec![
				f32::MIN,
				-0.0,
				f32::from_bits(1),
				f32::MAX,
				f32::NEG_INFINITY,
				f32::INFINITY,
				f32::from_bits(0x7fc0_0001),
			],
			f64s: vec![
				f64::MIN,
				-0.0,
				f64::from_bits(1),
				f64::MAX,
				f64::NEG_INFINITY,
				f64::INFINITY,
				f64::from_bits(0x7ff8_0000_0000_0001),
			],
			some: Some(Vec::new()),
		}
	}

	/// Only the float lists hold anything: one zero each, negative when `negative` is.
	pub fn zero(negative: bool) -> Self {
		let zero = if negative { -0.0 } else { 0.0 };
		Self {
			u16s: Vec::new(),
			u32s: Box::new([]),
			u64s: Vec::new(),
			i8s: Vec::new(),
			i16s: Vec::new(),
			i32s: Vec::new(),
			i64s: Vec::new(),
			f32s: vec![zero as f32],
			f64s: vec![zero],
			some: None,
		}
	}

	/// Each list reversed, and `some` too where present.
	pub fn reversed(mut self) -> Self {
		self.u16s.reverse();
		self.u32s.reverse();
		self.u64s.reverse();
		self.i8s.reverse();
		self.i16s.reverse();
		self.i32s.reverse();
		self.i64s.reverse();
		self.f32s.reverse();
		self.f64s.reverse();
		if let Some(some) = &mut self.some {
			some.reverse();
		}
		self
	}
}

/// A float beside a record of float lists, both compared as Rust's `==` compares floats.
#[derive(Clone, Debug, PartialEq)]
pub struct Measure {
	pub value: f64,
	pub numbers: Numbers,
}

impl Measure {
	/// `value` beside [`Numbers::zero`] of `negative`.
	pub fn new(value: f64, negative: bool) -> Self {
		Self {
			value,
			numbers: Numbers::zero(negative),
		}
	}
}

/// The sum of `items`, borrowed in place.
pub fn sum_u32(items: &[u32]) -> u64 {
	items.iter().map(|&v| u64::from(v)).sum()
}

/// `items` doubled, wrapping, from a borrowed slice.
pub fn doubled_i64(items: &[i64]) -> Vec<i64> {
	items.iter().map(|v| v.wrapping_mul(2)).collect()
}

/// What `visit` returns for each chunk of `payload` of up to `size` bytes, which is not 0,
/// each lent in place, then for none.
pub fn visit_chunks(payload: &[u8], size: usize, mut visit: impl FnMut(Option<&[u8]>) -> u64) -> Vec<u64> {
	let mut seen: Vec<u64> = payload.chunks(size).map(|chunk| visit(Some(chunk))).collect();
	seen.push(visit(None));
	seen
}

/// A reader of lent bytes: a callback interface, implemented in C.
pub trait Scan {
	/// A digest of `payload` and `rest`, if any, each lent for the call.
	fn scan(&self, payload: &[u8], rest: Option<&[u8]>) -> u64;
}

/// What `scan` returns for each half of `payload`, each lent in place, then for none.
pub fn scanned(scan: impl Scan, payload: Vec<u8>) -> u64 {
	let (head, tail) = payload.split_at(payload.len() / 2);
	scan.scan(head, Some(tail)) + scan.scan(&[], None)
}

/// `items` back as Rust took them, boxed.
pub fn boxed_floats(items: Box<[f64]>) -> Box<[f64]> {
	items
}

/// The points added up, from anything that iterates them.
pub fn summed(points: impl IntoIterator<Item = Point>) -> Point {
	points.into_iter().fold(Point::default(), |sum, p| sum.offset(p.x, p.y))
}

/// Bounds on a measure, as moq's `health::Limits<Duration>` is: a generic record whose
/// instances are of types that map by role.
#[derive(Clone, Debug, PartialEq)]
pub struct Limits<T> {
	pub low: T,
	pub high: T,
}

/// How far apart `limits` are: an instance at `Duration`, passed in.
pub fn breadth(limits: Limits<Duration>) -> Duration {
	limits.high.saturating_sub(limits.low)
}

/// `low` and `high` as limits: an instance at `Bytes`, returned.
pub fn byte_limits(low: Bytes, high: Bytes) -> Limits<Bytes> {
	Limits { low, high }
}

/// The parts joined, from anything that lends them for the call: a slice C lends.
pub fn joined<'a, I: IntoIterator<Item = &'a Bytes>>(parts: I) -> Bytes {
	parts.into_iter().flat_map(|part| part.iter().copied()).collect()
}

/// The first of `items`, a borrow of what C lends that is copied out before the call ends.
pub fn first_of<'a, I: IntoIterator<Item = &'a String>>(items: I) -> Option<&'a String> {
	items.into_iter().next()
}

/// How many bytes `reader` holds: bytes C lends for the call.
pub fn read_len(mut reader: impl std::io::Read) -> u64 {
	std::io::copy(&mut reader, &mut std::io::sink()).expect("a slice reads")
}

/// The length of the longest word, naming its iterator.
pub fn longest<I>(words: I) -> usize
where
	I: IntoIterator<Item = String>,
{
	words.into_iter().map(|word| word.len()).max().unwrap_or(0)
}

/// `value` as compact JSON text: a serde bound takes a JSON document.
pub fn encode<T: serde::Serialize>(value: &T) -> String {
	serde_json::to_string(value).expect("a JSON document serializes")
}

/// `doc` under `tag`, as a new document.
pub fn tagged(doc: serde_json::Value, tag: &str) -> serde_json::Value {
	serde_json::json!({ "tag": tag, "doc": doc })
}

/// `entries` with `tag` added, as hang's `extra` fields hold a JSON object's entries.
pub fn entries(
	mut entries: serde_json::Map<String, serde_json::Value>,
	tag: &str,
) -> serde_json::Map<String, serde_json::Value> {
	entries.insert("tag".to_string(), tag.into());
	entries
}

/// The entries of a JSON object, taken in key order, as serde_json's iterator yields them.
pub fn sections(entries: serde_json::Map<String, serde_json::Value>) -> serde_json::map::IntoIter {
	entries.into_iter()
}

/// The time now, on std's clock: only Rust makes an instant.
pub fn now() -> std::time::Instant {
	std::time::Instant::now()
}

/// The instant `by` after `at`.
pub fn later(at: std::time::Instant, by: Duration) -> std::time::Instant {
	at + by
}

/// The time from `earlier` to `later`, or zero if `later` is earlier.
pub fn since(later: std::time::Instant, earlier: std::time::Instant) -> Duration {
	later.saturating_duration_since(earlier)
}

/// Whether `at` holds an instant, lent inside an `Option`: an instant crosses as a `Copy`
/// object, so lending one inside a value takes no handle.
pub fn has_instant(at: &Option<std::time::Instant>) -> bool {
	at.is_some()
}

/// How much to log, as moq-tokio's `Log` holds it: a field of a foreign enum, and its filter.
#[non_exhaustive]
pub struct Verbosity {
	pub level: tracing::Level,
}

impl Verbosity {
	pub fn new(level: tracing::Level) -> Self {
		Self { level }
	}

	/// Its level as a filter, which is never `OFF`.
	pub fn filter(&self) -> tracing::level_filters::LevelFilter {
		tracing::level_filters::LevelFilter::from_level(self.level)
	}
}

/// The filter one level more verbose than `filter`: `OFF` lets errors through, and
/// `TRACE` stays.
pub fn louder(filter: tracing::level_filters::LevelFilter) -> tracing::level_filters::LevelFilter {
	use tracing::{Level, level_filters::LevelFilter};
	match filter.into_level() {
		None => LevelFilter::ERROR,
		Some(Level::ERROR) => LevelFilter::WARN,
		Some(Level::WARN) => LevelFilter::INFO,
		Some(Level::INFO) => LevelFilter::DEBUG,
		Some(_) => LevelFilter::TRACE,
	}
}

/// `filter` as tracing prints it: a level's name in lower case, or `off`.
pub fn spell(filter: tracing::level_filters::LevelFilter) -> String {
	filter.to_string()
}

/// A site: every field is `pub`, but a URL is a handle C cannot copy, so it is an object
/// whose getter returns a clone.
pub struct Site {
	pub home: url::Url,
}

impl Site {
	pub fn new(home: url::Url) -> Self {
		Self { home }
	}
}

impl Shape {
	/// The shape `name` names, if any: a static whose Kotlin name, `valueOf`, a Kotlin enum
	/// also declares on the JVM, which a companion's `@JvmStatic` function would clash with.
	pub fn value_of(name: &str) -> Option<Shape> {
		match name {
			"circle" => Some(Shape::Circle),
			"square" => Some(Shape::Square),
			_ => None,
		}
	}

	/// Every shape, as a constant slice.
	pub const ALL: &'static [Shape] = &[Shape::Circle, Shape::Square];

	/// Every shape, as a constant array, returned as the array of its elements.
	pub const BOTH: [Shape; 2] = [Shape::Circle, Shape::Square];
}

/// Greetings, as a constant slice of references, each returned as a clone.
pub const GREETINGS: &[&str] = &["hi", "hello"];

/// Primes, as a constant array of a block's element.
pub const PRIMES: [u32; 3] = [2, 3, 5];

/// A trail through points, each labeled: slices passed in and lent back out.
pub struct Trail {
	points: Vec<Point>,
	labels: Vec<Label>,
	route: String,
}

impl Trail {
	/// A trail through `points`, named by `names`, which it copies.
	pub fn new(points: &[Point], names: &[String]) -> Self {
		let labels = (points.iter().zip(names))
			.map(|(point, name)| Label {
				name: name.clone(),
				at: Some(*point),
				ttl: None,
			})
			.collect();
		Self {
			points: points.to_vec(),
			labels,
			route: names.join("/"),
		}
	}

	/// Its points.
	pub fn points(&self) -> &[Point] {
		&self.points
	}

	/// A label per point, each owning its name.
	pub fn labels(&self) -> &[Label] {
		&self.labels
	}

	/// Its points one by one, as moq's `Hops::iter` returns them: an array of copies.
	pub fn iter(&self) -> std::slice::Iter<'_, Point> {
		self.points.iter()
	}

	/// Each name, split from its route, through an iterator only its bounds name.
	pub fn names(&self) -> impl Iterator<Item = &str> {
		// Splitting the empty route would yield one empty name.
		(!self.route.is_empty())
			.then(|| self.route.split('/'))
			.into_iter()
			.flatten()
	}

	/// Its points past `x`, as hang's `enabled` filters its renditions: the predicate runs
	/// on every point at the call.
	pub fn beyond(&self, x: i32) -> impl Iterator<Item = &Point> {
		self.points.iter().filter(move |p| p.x > x)
	}

	/// The bytes of its route, which cross as a buffer.
	pub fn bytes(&self) -> std::str::Bytes<'_> {
		self.route.bytes()
	}

	/// Its labels, drained: every one is taken at the call, so none are left.
	pub fn drain(&mut self) -> std::vec::Drain<'_, Label> {
		self.labels.drain(..)
	}
}

/// A counter for each name, counting from its index, last first.
pub fn numbered(names: Vec<String>) -> impl Iterator<Item = Counter> {
	let counters: Vec<_> = (names.iter().enumerate())
		.map(|(i, name)| Counter::new(name, i as u64))
		.collect();
	counters.into_iter().rev()
}

/// Each address at the next port, one IPv4 and one IPv6.
pub fn nexts(
	v4: std::net::SocketAddrV4,
	mut v6: std::net::SocketAddrV6,
) -> (std::net::SocketAddrV4, std::net::SocketAddrV6) {
	v6.set_port(v6.port() + 1);
	(std::net::SocketAddrV4::new(*v4.ip(), v4.port() + 1), v6)
}

/// Each address one past, wrapping, one IPv4 and one IPv6.
pub fn next_ips(v4: std::net::Ipv4Addr, v6: std::net::Ipv6Addr) -> (std::net::Ipv4Addr, std::net::Ipv6Addr) {
	(
		u32::from(v4).wrapping_add(1).into(),
		u128::from(v6).wrapping_add(1).into(),
	)
}

/// The address in the other family: IPv4 as its IPv4-mapped IPv6, and an IPv4-mapped IPv6
/// as its IPv4; any other IPv6 stays as it is.
pub fn flip(ip: std::net::IpAddr) -> std::net::IpAddr {
	match ip {
		std::net::IpAddr::V4(v4) => v4.to_ipv6_mapped().into(),
		std::net::IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(ip, Into::into),
	}
}

/// Why [`refuse`] refused, which Rust returns only boxed.
#[derive(Debug)]
pub struct Refusal {
	reason: String,
}

impl fmt::Display for Refusal {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "refused: {}", self.reason)
	}
}

/// Each counter's name with its refusal, `last`'s too if any: an object Swift holds as a
/// struct beside one it holds as a class, moved in inside a list and an option.
pub fn reasons(pairs: Vec<(Counter, Refusal)>, last: Option<(Counter, Refusal)>) -> String {
	let pairs = pairs.iter().chain(&last);
	pairs
		.map(|(counter, refusal)| format!("{} {refusal}", counter.name))
		.collect::<Vec<_>>()
		.join(", ")
}

/// The length of the note, the bytes, and the reason: bytes beside a class Swift closes
/// once a move took it, so a call refused before Rust runs frees the bytes it gave Rust.
pub fn excuse(note: Bytes, entry: (Bytes, Refusal)) -> usize {
	note.len() + entry.0.len() + entry.1.reason.len()
}

/// How many of `refusals` `log` keeps, each logged at level 0: a callback the binding gives
/// before a list whose classes a move may have closed.
pub fn relay(log: Box<dyn Log>, refusals: Vec<Refusal>) -> u32 {
	refusals.iter().filter(|r| log.log(0, &r.to_string())).count() as u32
}

/// Always refuses, for `reason`.
pub fn refuse(reason: &str) -> Result<u32, Box<Refusal>> {
	Err(Box::new(Refusal {
		reason: reason.to_string(),
	}))
}

/// Why [`jam`] failed: an enum whose own `Drop` makes it an object, whose variants a
/// binding still tells apart, as Python raises each as its own subclass.
#[derive(Debug)]
pub enum Fault {
	/// Nothing is free.
	Busy,
	/// What was sent is lost.
	Lost(String),
	/// Too late, by this many.
	Late { by: u32 },
}

impl Drop for Fault {
	fn drop(&mut self) {}
}

impl fmt::Display for Fault {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Fault::Busy => write!(f, "busy"),
			Fault::Lost(what) => write!(f, "lost {what}"),
			Fault::Late { by } => write!(f, "late by {by}"),
		}
	}
}

/// Fails with the fault `n` picks: busy, lost, or late, and for any other `n`, returns it.
pub fn jam(n: u32) -> Result<u32, Fault> {
	match n {
		0 => Err(Fault::Busy),
		1 => Err(Fault::Lost("frame".to_string())),
		2 => Err(Fault::Late { by: 7 }),
		n => Ok(n),
	}
}

/// The kind of target the library was built for. One binding serves the host and wasm32,
/// so it has every target's variants, and a target refuses one it lacks. As wasm32's comes
/// first, `Native`'s Rust discriminant differs between the two, which its C tag does not.
pub enum Platform {
	/// wasm32, which only that target has.
	#[cfg(target_arch = "wasm32")]
	Wasm { bits: u32 },
	/// A native target, with its pointers' width in bits.
	Native(u32),
}

/// The library's target's platform.
pub fn platform() -> Platform {
	#[cfg(target_arch = "wasm32")]
	return Platform::Wasm { bits: usize::BITS };
	#[cfg(not(target_arch = "wasm32"))]
	Platform::Native(usize::BITS)
}

/// The width of `platform`'s pointers, in bits.
pub fn pointer_bits(platform: Platform) -> u32 {
	match platform {
		Platform::Native(bits) => bits,
		#[cfg(target_arch = "wasm32")]
		Platform::Wasm { bits } => bits,
	}
}

/// A variant whose field is named as a binding's tag naming the variant.
#[derive(Debug, PartialEq)]
pub enum Labelled {
	Tagged { tag: u32 },
	Bare,
}

/// `labelled`, as it came.
pub fn same_labelled(labelled: Labelled) -> Labelled {
	labelled
}

/// A core of a native target's CPU: a record wasm32 lacks.
#[cfg(not(target_arch = "wasm32"))]
pub struct Core {
	pub id: u32,
}

/// Where work runs, with a variant only native targets have holding a record only they
/// have, which wasm32's binding reads no field of.
pub enum Placement {
	/// Wherever the target runs it.
	Anywhere,
	/// On one core of a native target.
	#[cfg(not(target_arch = "wasm32"))]
	Pinned(Core),
}

/// Where the library's target runs work.
pub fn placement() -> Placement {
	Placement::Anywhere
}

/// The family of the library's target, a plain enum with a variant only wasm32 has.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
	Native,
	#[cfg(target_arch = "wasm32")]
	Wasm,
}

/// Whether `family` is the library's target's.
pub fn is_family(family: Family) -> bool {
	#[cfg(target_arch = "wasm32")]
	return family == Family::Wasm;
	#[cfg(not(target_arch = "wasm32"))]
	{
		family == Family::Native
	}
}

/// Only wasm32 has it: a call on another target fails.
#[cfg(target_arch = "wasm32")]
pub fn wasm_only() -> u32 {
	32
}

/// Only wasm32 has it, and it consumes `counter`: a refused call leaves it open.
#[cfg(target_arch = "wasm32")]
pub fn wasm_take(counter: Counter) -> Result<u64, Error> {
	Ok(counter.get())
}

/// Only wasm32 has it: a call on another target fails before it takes `log`.
#[cfg(target_arch = "wasm32")]
pub fn wasm_log(log: Box<dyn Log>) {
	log.log(0, "wasm");
}

/// A type only wasm32 has.
#[cfg(target_arch = "wasm32")]
pub struct Worker {
	id: u32,
}

#[cfg(target_arch = "wasm32")]
impl Worker {
	/// A worker numbered `id`.
	pub fn new(id: u32) -> Self {
		Self { id }
	}

	/// Its number.
	pub fn id(&self) -> u32 {
		self.id
	}
}

/// A record only wasm32 has, whose std traits fail on another target as its functions do.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Default, PartialEq)]
pub struct Page {
	pub size: u32,
}

/// A record only wasm32 has, holding a checked object, so its std traits take a status.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, PartialEq)]
pub struct Booth {
	pub mark: Mark,
}

/// The count of `booth`'s mark.
#[cfg(target_arch = "wasm32")]
pub fn booth_count(booth: Booth) -> u64 {
	booth.mark.count
}

/// wasm32's page.
#[cfg(target_arch = "wasm32")]
pub fn page() -> Page {
	Page { size: 65536 }
}

/// A callback only wasm32 has.
#[cfg(target_arch = "wasm32")]
pub trait Beat: Send + Sync {
	fn beat(&self) -> u32;
}

/// What `beat` counts.
#[cfg(target_arch = "wasm32")]
pub fn beats(beat: Box<dyn Beat>) -> u32 {
	beat.beat()
}

/// A cancellation at a step, named as a class a binding's runtime could declare.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cancelled {
	pub step: u8,
}

/// Items whose names clash in some language, each kept apart there and only there.
/// A tone's absence, whose variant Go names as `clash::audible`'s error.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VecClashTone {
	Error,
}

/// An offset, named as Kotlin's interface for a reader seeking past `Long.MAX_VALUE`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StartSeekable {
	pub at: u64,
}

/// The sum of what `f` and `f_unwind` return, wrapping: Kotlin's trampoline for `f_unwind`
/// is named as `f`'s would name its unwinding body if that were not scoped to it.
pub fn paired(f: impl Fn() -> u8, f_unwind: impl Fn() -> u8) -> u8 {
	f().wrapping_add(f_unwind())
}

/// Whether two floats are equal as `1`, named as the helper Kotlin's records compare through.
pub fn same(a: f64, b: f64) -> i32 {
	i32::from(a == b)
}

/// A count of doubles, named as Kotlin's primitive array of them: Kotlin's name takes a
/// trailing `_`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoubleArray {
	pub len: u32,
}

/// The value of `errno`, a macro `<cerrno>` defines: a C++ function of this name must not
/// be rewritten as `(*__errno_location ())`.
pub fn errno() -> i32 {
	7
}

/// A function named as `assert`, which `<cassert>` defines as a macro.
pub fn assert(holds: bool) -> bool {
	holds
}

/// A function named as `offsetof`, which `<cstddef>` defines as a macro.
pub fn offsetof(field: u8) -> u8 {
	field
}

/// A record of fields named as macros a C library's headers define, which each binding
/// keeps apart.
pub mod macros {
	/// A record of fields named as `stdin`, `stdout`, and `stderr`, macros on some C libraries.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub struct Streams {
		pub stdin: u8,
		pub stdout: u8,
		pub stderr: u8,
		pub errno: u8,
	}

	/// The sum of `streams`' fields, and `errno`, a parameter named as the macro.
	pub fn streamed(streams: Streams, errno: u8) -> u32 {
		u32::from(streams.stdin)
			+ u32::from(streams.stdout)
			+ u32::from(streams.stderr)
			+ u32::from(streams.errno)
			+ u32::from(errno)
	}
}

pub mod clash {
	/// A pitch in hertz, whose name Pascal case cannot tell from `TONE`'s.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub struct Tone {
		pub hz: u16,
	}

	/// A loudness in decibels, named as `Tone` but for case.
	#[allow(non_camel_case_types)]
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub struct TONE {
		pub db: u8,
	}

	/// A span `width` wide: its method `width`, which Swift and Go cannot name as the
	/// field, and its own `to_string`, which C cannot name as `Display`'s.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub struct Span {
		pub width: u32,
	}

	impl Span {
		/// Twice the width.
		pub fn width(&self) -> u32 {
			self.width * 2
		}

		/// The width in words.
		#[allow(clippy::inherent_to_string_shadow_display)]
		pub fn to_string(&self) -> String {
			format!("{} wide", self.width)
		}
	}

	impl std::fmt::Display for Span {
		fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
			write!(f, "{}", self.width)
		}
	}

	/// A message of any type, named as prost-types' is, which Swift reads as a keyword.
	#[derive(Clone, Debug, PartialEq, Eq, Hash)]
	pub struct Any {
		pub type_url: String,
	}

	/// An `Any` of `type_url`.
	pub fn any(type_url: String) -> Any {
		Any { type_url }
	}

	/// A candidate, whose variant `None` Python reads as a keyword, as aho-corasick's has.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub enum Candidate {
		None,
		Match(u8),
	}

	/// The candidate of `at`, none for zero.
	pub fn candidate(at: u8) -> Candidate {
		match at {
			0 => Candidate::None,
			at => Candidate::Match(at),
		}
	}

	/// `arg1`, beside a parameter named `_`, which no language can pass a value to, as
	/// utf8parse's has; the `_` is named apart from `arg1`.
	pub fn ignore(_: u8, arg1: u8, _: u8) -> u8 {
		arg1
	}

	/// A seed, whose own `default` C names apart from `Default`'s, as rustc-hash's `FxHasher`
	/// has, while C++ escapes both to `default_`.
	pub struct Seed {
		value: u32,
	}

	impl Seed {
		/// One.
		#[allow(clippy::should_implement_trait, reason = "the clash under test")]
		pub const fn default() -> Seed {
			Seed { value: 1 }
		}

		pub fn value(&self) -> u32 {
			self.value
		}

		/// Whether it is not zero, by the name of its result's type, as fastrand's `bool` is.
		pub fn bool(&self) -> bool {
			self.value != 0
		}
	}

	impl Default for Seed {
		/// Two.
		fn default() -> Self {
			Seed { value: 2 }
		}
	}

	/// A break, with an alias named as a constant but for case, as icu_properties'
	/// `SentenceBreak::SP` is `Sp`'s.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub struct Break(pub u8);

	#[allow(non_upper_case_globals, reason = "the clash under test")]
	impl Break {
		pub const Sp: Break = Break(8);
		pub const SP: Break = Break::Sp;
	}

	/// Nothing of `T`, as futures-util's `stream::Empty` is.
	pub struct Empty<T>(std::marker::PhantomData<T>);

	impl<T> Empty<T> {
		pub fn is_empty(&self) -> bool {
			true
		}
	}

	/// An `Empty` of a `T` no argument infers, which the call names, as futures-util's
	/// `stream::empty` takes.
	pub fn empty<T>() -> Empty<T> {
		Empty(std::marker::PhantomData)
	}

	/// A count, whose methods are named as what C and some languages give every handle.
	pub struct Store {
		count: u32,
	}

	impl Store {
		pub fn new(count: u32) -> Store {
			Store { count }
		}

		/// The count, named as the C function freeing the handle.
		pub fn free(&self) -> u32 {
			self.count
		}

		/// The count plus one, named as the method closing the handle.
		pub fn close(&self) -> u32 {
			self.count + 1
		}

		/// Nothing, named and typed as a final method of `java.lang.Object`, as parking_lot's
		/// `Once::wait` is.
		pub fn wait(&self) {}

		/// Nothing, named and typed as the method a JVM finalizer overrides.
		pub fn finalize(&self) {}

		/// The count plus `ticket`'s number, by a method taking an opaque value, which Kotlin
		/// names as the static `take_`.
		pub fn take(&self, ticket: crate::Ticket) -> u32 {
			self.count.wrapping_add(ticket.number())
		}

		/// `ticket`'s number, by a static function taking an opaque value, which Kotlin names
		/// as the method `take`.
		pub fn take_(ticket: crate::Ticket) -> u32 {
			ticket.number()
		}

		/// Seven, by a static function that camel case names as the method `count`.
		pub fn count_() -> u32 {
			7
		}

		/// The count, by a method that camel case names as the static `count_`.
		pub fn count(&self) -> u32 {
			self.count
		}

		/// A store of five, by a constructor that camel case names as the method `open`.
		pub fn open_() -> Store {
			Store { count: 5 }
		}

		/// The count plus two, wrapping past `u32::MAX`, by a method that camel case names as
		/// the constructor `open_`.
		pub fn open(&self) -> u32 {
			self.count.wrapping_add(2)
		}
	}

	/// A level, whose values are named as the members `Debug` and `Default` give a type, as
	/// log's `Level::Debug` and nu-ansi-term's `Color::Default` are.
	#[derive(Clone, Copy, Debug, Default, PartialEq)]
	pub enum Level {
		#[default]
		Default,
		Debug,
	}

	impl Level {
		/// Its place from one, as petgraph's `Direction::index` is.
		pub fn index(self) -> u8 {
			self as u8 + 1
		}
	}

	/// A tag, whose variants' field `number` its method of that name reads, as der's `Tag`'s
	/// are.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub enum Tag {
		Application { number: u32 },
		Private { number: u32 },
	}

	impl Tag {
		/// The number, and whether it is private in the next decimal place.
		pub fn number(&self) -> u32 {
			match *self {
				Tag::Application { number } => number,
				Tag::Private { number } => number + 10,
			}
		}
	}

	/// Malformed input at an offset, an error whose `is` go vet reads as `errors.Is`, as
	/// anyhow's `Error::is` is.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub struct Malformed {
		pub at: u8,
	}

	impl Malformed {
		/// Whether it is at `at`.
		pub fn is(&self, at: u8) -> bool {
			self.at == at
		}
	}

	impl std::fmt::Display for Malformed {
		fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
			write!(f, "malformed at {}", self.at)
		}
	}

	/// Digits whose fields are named as the members Swift's protocols for `Display` and `Debug`
	/// give a type.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub struct Described {
		pub description: u8,
		pub debug_description: u8,
	}

	impl std::fmt::Display for Described {
		fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
			write!(f, "{}{}", self.description, self.debug_description)
		}
	}

	/// `described`'s fields as decimal digits, from `description` up.
	pub fn described(described: Described) -> u32 {
		u32::from(described.description) * 10 + u32::from(described.debug_description)
	}

	/// Bytes read one at a time, whose methods go vet reads as `io.ByteScanner`'s, as
	/// untrusted's `Reader::read_byte` is.
	pub struct Reader {
		bytes: Vec<u8>,
		at: usize,
	}

	impl Reader {
		pub fn new(bytes: Vec<u8>) -> Reader {
			Reader { bytes, at: 0 }
		}

		/// The next byte, or the end as malformed: of another signature than vet's.
		pub fn read_byte(&mut self) -> Result<u8, Malformed> {
			let byte = *self.bytes.get(self.at).ok_or(Malformed { at: self.at as u8 })?;
			self.at += 1;
			Ok(byte)
		}

		/// Back a byte, or malformed at the start: of the signature vet's has.
		pub fn unread_byte(&mut self) -> Result<(), Malformed> {
			self.at = self.at.checked_sub(1).ok_or(Malformed { at: 0 })?;
			Ok(())
		}

		/// Nothing, typed on the JVM as `java.lang.Object`'s final `wait(long)`.
		pub fn wait(&self, ms: u64) {
			let _ = ms;
		}
	}

	/// What a caller waits on, whose methods are named as `java.lang.Object`'s final `wait`
	/// and as `io.ByteReader`'s `ReadByte`.
	pub trait Source {
		fn wait(&self);
		fn read_byte(&self) -> u8;
	}

	/// The byte `source` reads once it waited.
	pub fn waited(source: impl Source) -> u8 {
		source.wait();
		source.read_byte()
	}

	/// An error number, in a field named as `errno.h`'s macro.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub struct Errno {
		pub errno: i32,
	}

	impl Errno {
		/// None, named as `stddef.h`'s macro, as wasm-bindgen's `JsValue::NULL` is.
		pub const NULL: Errno = Errno { errno: 0 };
	}

	pub mod audio {
		/// One, named in C as `audio_encoder::finish` is but for where the paths split.
		pub fn encoder_finish() -> u8 {
			1
		}
	}

	pub mod audio_encoder {
		/// Two.
		pub fn finish() -> u8 {
			2
		}
	}

	/// A byte, whose methods `delete_` and `delete` C++ escapes alike, as `delete_`, and the
	/// rest name alike where their case drops the `_`.
	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
	pub struct Escaped {
		pub new: u8,
	}

	impl Escaped {
		/// `new` plus the arguments, by parameters C++ escapes alike.
		pub fn delete_(&self, new: u8, new_: u8) -> u8 {
			self.new + new * 10 + new_ * 100
		}

		/// `new`, by a method C++ escapes as `delete_`.
		pub fn delete(&self) -> u8 {
			self.new
		}
	}

	/// Digits whose fields differ only by trailing underscores, which camel case drops, and
	/// are named as the members `Debug` and `Default` give a type.
	#[derive(Clone, Copy, Debug, Default, PartialEq)]
	pub struct Underscored {
		pub new_: u8,
		pub new: u8,
		pub debug: u8,
		pub default: u8,
	}

	/// An edit, whose values differ only by a trailing underscore, which Swift's case drops.
	#[allow(non_camel_case_types, reason = "the clash under test")]
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub enum Op {
		Delete_,
		Delete,
	}

	/// A change, whose payload's fields differ only by a trailing underscore.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub enum Change {
		Set { new_: u8, new: u8 },
		Clear,
	}

	/// A tank with a variant named as a binding's type parameter of a call generic over its
	/// input's output could be, which `awaited`, written inside the enum's class, names apart.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub enum Tank {
		TOutput(u8),
		Empty,
	}

	impl Tank {
		/// What `future` produces, awaited.
		pub async fn awaited<F: IntoFuture>(future: F) -> F::Output {
			future.await
		}
	}

	/// `underscored`'s fields as decimal digits, from `new_` up, after `op`'s and `change`'s,
	/// to show each crossed to its own place.
	pub fn underscored(underscored: Underscored, op: Op, change: Change) -> u32 {
		let Underscored {
			new_,
			new,
			debug,
			default,
		} = underscored;
		let change = match change {
			Change::Set { new_, new } => u32::from(new_) * 10 + u32::from(new),
			Change::Clear => 0,
		};
		let digits = [new_, new, debug, default]
			.iter()
			.fold(0, |n, &d| n * 10 + u32::from(d));
		(op as u32 + 1) * 1_000_000 + change * 10_000 + digits
	}

	/// The underscored record with each field one more, wrapping past 255, and the change with
	/// each swapped.
	pub fn underscored_next(underscored: Underscored, change: Change) -> (Underscored, Change) {
		let Underscored {
			new_,
			new,
			debug,
			default,
		} = underscored;
		let next = Underscored {
			new_: new_.wrapping_add(1),
			new: new.wrapping_add(1),
			debug: debug.wrapping_add(1),
			default: default.wrapping_add(1),
		};
		let change = match change {
			Change::Set { new_, new } => Change::Set { new_: new, new: new_ },
			Change::Clear => Change::Clear,
		};
		(next, change)
	}

	/// An eraser, implemented in each binding, whose methods and parameters differ only by
	/// trailing underscores.
	pub trait Eraser {
		/// The arguments as decimal digits.
		fn delete_(&self, new_: u8, new: u8) -> u8;

		/// One.
		fn delete(&self) -> u8;
	}

	/// `eraser`'s `delete_(1, 2)`, then its `delete()`, as decimal digits.
	pub fn erased(eraser: impl Eraser) -> u32 {
		u32::from(eraser.delete_(1, 2)) * 10 + u32::from(eraser.delete())
	}

	/// A notch named with a trailing underscore, `api_clash_Notch_` in C, whose functions C
	/// names as its stem's, `api_clash_Notch_eq`, since C++ reserves every name holding `__`.
	#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub struct Notch_ {
		count: u32,
	}

	impl Notch_ {
		pub fn new(count: u32) -> Notch_ {
			Notch_ { count }
		}

		/// The count.
		pub fn count(&self) -> u32 {
			self.count
		}
	}

	impl std::fmt::Display for Notch_ {
		fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
			write!(f, "notch {}", self.count)
		}
	}

	/// Notches of each count below `n`, in a `Vec` C frees as `api_vec_clash_Notch_free`.
	pub fn notches(n: u32) -> Vec<Notch_> {
		(0..n).map(Notch_::new).collect()
	}

	/// A shift named with a trailing underscore, whose tag C names `api_clash_Shift_tag`.
	#[derive(Clone, Copy, Debug, PartialEq)]
	pub enum Shift_ {
		Up(u8),
		Down,
		/// Down by its count, by a name whose C union member would be the tag's own.
		Tag(u8),
	}

	/// `at` shifted, wrapping.
	pub fn shifted(at: u8, shift: Shift_) -> u8 {
		match shift {
			Shift_::Up(by) => at.wrapping_add(by),
			Shift_::Down => at.wrapping_sub(1),
			Shift_::Tag(by) => at.wrapping_sub(by),
		}
	}

	/// A count implemented in each binding, named with a trailing underscore, whose table C
	/// names `api_clash_Count_vtable`.
	pub trait Count_ {
		/// The next count.
		fn next(&self) -> u32;
	}

	/// `count`'s next, plus one, wrapping.
	pub fn counted(count: impl Count_) -> u32 {
		count.next().wrapping_add(1)
	}

	/// Two, by a name that differs only by a trailing underscore from `erase`'s.
	pub fn erase_() -> u8 {
		2
	}

	/// One.
	pub fn erase() -> u8 {
		1
	}

	/// One more than the store's count, or none without one, by a name that differs only by
	/// a trailing underscore from `lend`'s: Swift's overload leaving out `store` would be
	/// `lend()` too. The sum saturates at `u32::MAX`.
	pub fn lend_(store: Option<&Store>) -> u32 {
		store.map_or(0, |store| store.count.saturating_add(1))
	}

	/// Nine.
	pub fn lend() -> u32 {
		9
	}

	/// Ten times what `work_` returns, plus `work`, by parameters that differ only by a
	/// trailing underscore, the closure's first.
	pub fn run(work_: impl Fn() -> u8, work: u8) -> u32 {
		u32::from(work_()) * 10 + u32::from(work)
	}

	/// The tone, or no tones where it is silent: an error Go names as `VecClashTone`'s variant.
	pub fn audible(tone: Tone) -> Result<Tone, Vec<Tone>> {
		if tone.hz == 0 { Err(Vec::new()) } else { Ok(tone) }
	}

	/// The sum of both tuples, whose C names run their elements together alike.
	pub fn nested(a: Option<((u8, u16), u32)>, b: Option<((u8, u16, u32),)>) -> u32 {
		let a = a.map_or(0, |((x, y), z)| u32::from(x) + u32::from(y) + z);
		let b = b.map_or(0, |((x, y, z),)| u32::from(x) + u32::from(y) + z);
		a + b
	}
}

/// Changes both coordinates before returning mixed values or an error.
pub fn return_values(
	point: &mut Point,
	fail: bool,
) -> Result<(String, Option<(u8, i16, u32, u64)>, Vec<Vec<u8>>), Error> {
	point.x += 1;
	point.y -= 1;
	if fail {
		return Err(Error::Overflow);
	}
	Ok((
		"hé🙂\0".to_string(),
		Some(widths(u64::MAX)),
		vec![vec![0, 128, 255], (0..=255).cycle().take(10000).collect()],
	))
}

/// Moves the counter into the success value, or drops it on failure.
pub fn return_moved(counter: Counter, fail: bool) -> Result<Counter, Error> {
	if fail { Err(Error::Overflow) } else { Ok(counter) }
}

/// One `NonZero` of each integer, each crossing as its integer.
#[derive(Clone, Copy, Debug)]
pub struct NonZeros {
	pub u8: NonZero<u8>,
	pub u16: NonZero<u16>,
	pub u32: NonZero<u32>,
	pub u64: NonZero<u64>,
	pub usize: NonZero<usize>,
	pub i8: NonZero<i8>,
	pub i16: NonZero<i16>,
	pub i32: NonZero<i32>,
	pub i64: NonZero<i64>,
	pub isize: NonZero<isize>,
}

/// Each integer's extreme `NonZero`: its max, or a signed one's min.
pub fn non_zeros() -> NonZeros {
	NonZeros {
		u8: NonZero::<u8>::MAX,
		u16: NonZero::<u16>::MAX,
		u32: NonZero::<u32>::MAX,
		u64: NonZero::<u64>::MAX,
		usize: NonZero::<usize>::MAX,
		i8: NonZero::<i8>::MIN,
		i16: NonZero::<i16>::MIN,
		i32: NonZero::<i32>::MIN,
		i64: NonZero::<i64>::MIN,
		isize: NonZero::<isize>::MIN,
	}
}

/// `non_zeros` as Rust's `Debug` spells it, once it crossed back.
pub fn describe_non_zeros(non_zeros: NonZeros) -> String {
	format!("{non_zeros:?}")
}

/// The hop after `hop`, or `None` past the last, as moq's `Client::with_peer_hop` counts.
pub fn next_hop(hop: Option<NonZero<u64>>) -> Option<NonZero<u64>> {
	hop?.checked_add(1)
}

/// The farther of two hops, boxed: a `NonZero` as a generic instance's argument and
/// behind a `Box`.
pub fn farther_hop(hops: Pair<NonZero<u16>>) -> Box<NonZero<u16>> {
	Box::new(hops.left.max(hops.right))
}

/// The end of a stream, named as `stdio.h`'s macro, as libc's is.
pub const EOF: i32 = -1;

/// A wait status's exit code, named as `sys/wait.h`'s macro, as libc's is.
#[allow(non_snake_case, reason = "the clash under test")]
pub fn WEXITSTATUS(status: i32) -> i32 {
	(status >> 8) & 0xff
}

/// A record named as C++'s `==` names its first argument, which must not hide it.
#[allow(non_camel_case_types)]
#[derive(Clone, Debug, PartialEq)]
pub struct a {
	pub b: u8,
}

/// An enum named as C++'s `==` names its first argument.
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum b {
	One,
	Two(u8),
}

/// A handle named as C++'s `==` names its first argument.
#[allow(non_camel_case_types)]
#[derive(Debug, PartialEq)]
pub struct c {
	value: u8,
}

impl c {
	/// A handle holding `value`.
	pub fn new(value: u8) -> Self {
		c { value }
	}
}

/// An enum whose variants are named as what a Kotlin variant class's `equals` and
/// `hashCode` name, which must not take the variants for them.
#[derive(Clone, PartialEq)]
pub enum Builtin {
	Any(Vec<i32>),
	Boolean(f64),
	Int(f64),
	Native(f64),
}

/// A record whose fields are named as the package and as `kotlin`, which Kotlin's
/// generated `equals` and `hashCode` must not take for those.
#[derive(Clone, PartialEq)]
pub struct Qualifiers {
	pub api: f64,
	pub kotlin: f64,
}

/// An object named as a class of Kotlin's runtime once was, which keeps its name now the
/// runtime's take a leading `__`.
pub struct Handle {
	count: u32,
}

impl Handle {
	pub fn new(count: u32) -> Self {
		Handle { count }
	}

	pub fn count(&self) -> u32 {
		self.count
	}

	pub async fn later(count: u32) -> Self {
		Handle { count }
	}
}

// Lossless round trips: each returns what it is given, so a binding passes a type's edge
// values through Rust and back, and prints what it holds.

/// `v`, as given: the longest `Duration` included.
pub fn same_duration(v: Duration) -> Duration {
	v
}

/// `v`, as given: past `i64::MAX` included.
pub fn same_u64(v: u64) -> u64 {
	v
}

/// `v`, as given: past a 32-bit target's included.
pub fn same_usize(v: usize) -> usize {
	v
}

/// `v`, as given.
pub fn same_isize(v: isize) -> isize {
	v
}

/// `v`, as given.
pub fn same_u128(v: u128) -> u128 {
	v
}

/// `v`, as given.
pub fn same_char(v: char) -> char {
	v
}

/// `v`, as given.
pub fn same_string(v: String) -> String {
	v
}

/// `v`, as given: one whose bytes are not UTF-8 included, as a Unix path may be.
pub fn same_path(v: std::path::PathBuf) -> std::path::PathBuf {
	v
}

/// `v`, as given: a flow label and scope included.
pub fn same_socket_addr(v: std::net::SocketAddr) -> std::net::SocketAddr {
	v
}

/// `v`, as given.
pub fn same_socket_addr_v4(v: std::net::SocketAddrV4) -> std::net::SocketAddrV4 {
	v
}

/// `v`, as given: a flow label and scope included.
pub fn same_socket_addr_v6(v: std::net::SocketAddrV6) -> std::net::SocketAddrV6 {
	v
}

/// `v`, as given.
pub fn same_ip_addr(v: std::net::IpAddr) -> std::net::IpAddr {
	v
}

/// A version: a record whose derived `Ord` is a total order, `major` first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
	pub major: u16,
	pub minor: u16,
}

/// A quantity: an object whose hand-written `PartialOrd` leaves quantities of two units
/// unordered, as moq's timestamps of two scales are, so it has no `Ord`.
#[derive(Debug, PartialEq)]
pub struct Quantity {
	value: i64,
	unit: char,
}

impl Quantity {
	pub fn new(value: i64, unit: char) -> Quantity {
		Quantity { value, unit }
	}
}

impl PartialOrd for Quantity {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		(self.unit == other.unit).then(|| self.value.cmp(&other.value))
	}
}

/// A pass: an object whose derived `Ord` is a total order, and whose handle a call checks,
/// since `redeem` moves it out.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pass {
	number: u32,
}

impl Pass {
	pub fn new(number: u32) -> Pass {
		Pass { number }
	}

	/// Its number, using it up.
	pub fn redeem(self) -> u32 {
		self.number
	}
}

/// A rank: a data enum with `Ord` whose fields are named as the comparison methods a
/// binding gives it, which each binding's names for them must keep apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
	Unranked,
	Ranked {
		compare: u8,
		partial_compare: u8,
		compare_to: u8,
		partial_compare_to: u8,
	},
}

/// A tier: an enum whose derived `Ord` orders its variants as declared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
	Low,
	High,
	/// Named as a comparison method, which its constants keep apart.
	CompareTo,
	PartialCompareTo,
}

/// A key: an object whose `Hash` agrees with its `PartialEq`, so a binding hashes it by
/// Rust's, as a map keyed by it needs.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
	name: String,
}

impl Key {
	pub fn new(name: &str) -> Key {
		Key { name: name.to_string() }
	}

	/// Its hash by std's hasher, which a binding's own of it must equal, as both hash
	/// through Rust's `Hash` alike.
	pub fn hash_of(&self) -> u64 {
		std::hash::BuildHasher::hash_one(
			&std::hash::BuildHasherDefault::<std::hash::DefaultHasher>::default(),
			self,
		)
	}
}

/// `text` without its backslashes, borrowed where it has none, as moq-pattern's `unescape` is.
pub fn unescaped(text: &str) -> Cow<'_, str> {
	match text.contains('\\') {
		true => Cow::Owned(text.replace('\\', "")),
		false => Cow::Borrowed(text),
	}
}

/// [`unescaped`], later: the future owns the text it borrows, so what it returns is
/// owned before the future ends.
pub async fn unescaped_later(text: &str) -> Cow<'_, str> {
	unescaped(text)
}

/// [`unescaped`] of `text` if any, later.
pub async fn unescaped_maybe(text: Option<&str>) -> Option<Cow<'_, str>> {
	text.map(unescaped)
}

/// `bytes` without their zeros, borrowed where they have none.
pub fn unzeroed(bytes: &[u8]) -> Cow<'_, [u8]> {
	match bytes.contains(&0) {
		true => Cow::Owned(bytes.iter().copied().filter(|b| *b != 0).collect()),
		false => Cow::Borrowed(bytes),
	}
}

/// A spot that reads itself from any serde deserializer, as `#[serde(remote = "Self")]`
/// derives an inherent `deserialize`, which moq-mux's `Mpegts` has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
	pub x: u32,
	pub y: u32,
}

impl Spot {
	pub fn deserialize<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
		let (x, y) = <(u32, u32) as serde::Deserialize>::deserialize(deserializer)?;
		Ok(Self { x, y })
	}
}
/// A type named as Kotlin's deprecation annotation, which the bindings' own
/// annotations must not resolve to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Deprecated {
	pub on: bool,
	/// Named as the Swift record's own conversion, which its stored field must not be.
	#[deprecated]
	pub lower: u32,
	/// Named as a deprecation annotation, which its sibling's must not resolve to.
	pub deprecated: bool,
}

/// A function named as a deprecation annotation, which the deprecated items after it must not
/// resolve to.
pub fn deprecated(note: u8) -> u8 {
	note
}

/// One more than `note`, by a name starting with an underscore, which `pub` still exports,
/// and which Python's module takes for its own deprecation decorator.
pub fn _deprecated(note: u8) -> u8 {
	note + 1
}

/// Two more than `note`, by a name Python reserves, as the module's own `__all__` is.
pub fn __all__(note: u8) -> u8 {
	note + 2
}

/// Three more than `note`, wrapping past 255, by the name Python would give `__all__`, which
/// this one keeps.
pub fn __all___(note: u8) -> u8 {
	note.wrapping_add(3)
}

/// A dial, whose docs carry each rustdoc form a binding renders as its own: links to a
/// method [`Self::turn`], a field [`Dial::level`], a variant [`Error::Overflow`], a
/// function [`advance`], a constant [`LIMIT`], an object [`Counter`], a callback's method
/// [`Log::log`], [`Spawned`], which the web lacks, a method [`clash::Span::width`] and the
/// [field](field@clash::Span::width) of its name, [`Vec`], which no binding has, and
/// [a link with its own text](Self::turn).
///
/// # Examples
///
/// ```
/// let dial = api::Dial::default();
/// assert_eq!(dial.level, 0);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dial {
	/// How far it is turned, below [`LIMIT`].
	pub level: u64,
	/// What [`Self::level`] was before the last turn.
	#[deprecated(note = "keep the [`Dial`] from before the turn")]
	pub before: u64,
}

impl Dial {
	/// The dial turned `by` more.
	///
	/// # Errors
	///
	/// [`Error::Overflow`] past [`LIMIT`].
	///
	/// # Panics
	///
	/// When `by` is zero.
	#[allow(deprecated, reason = "it keeps the field it deprecates")]
	pub fn turn(self, by: u64) -> Result<Dial, Error> {
		assert!(by != 0, "a turn by nothing");
		match self.level.checked_add(by) {
			Some(level) if level <= LIMIT => Ok(Dial {
				level,
				before: self.level,
			}),
			_ => Err(Error::Overflow),
		}
	}

	/// The dial turned all the way: use [`Self::turn`].
	#[deprecated(since = "0.2.0", note = "turn it by [`LIMIT`] with [`Dial::turn`]")]
	pub fn max(self) -> Dial {
		#[allow(deprecated, reason = "it keeps the field it deprecates")]
		Dial {
			level: LIMIT,
			before: self.level,
		}
	}
}

/// A knob, deprecated as a whole: [`Dial`] replaces it.
#[deprecated(note = "use [`Dial`], whose 'level' is \"the same\" at $0\nand past it")]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Knob {
	pub level: u64,
}

#[allow(deprecated, reason = "it is the type it deprecates")]
impl Knob {
	/// Its level, twice.
	pub fn doubled(&self) -> u64 {
		self.level * 2
	}
}

/// A knob behind a handle, which reaches its deprecated type's methods, deprecated too.
#[allow(deprecated, reason = "it holds the type it deprecates")]
pub struct Holder {
	knob: Knob,
}

#[allow(deprecated, reason = "it holds the type it deprecates")]
impl Holder {
	/// A knob at `level`.
	pub fn new(level: u64) -> Self {
		Self { knob: Knob { level } }
	}
}

#[allow(deprecated, reason = "it holds the type it deprecates")]
impl std::ops::Deref for Holder {
	type Target = Knob;

	fn deref(&self) -> &Knob {
		&self.knob
	}
}

/// The knob of `dial`.
#[deprecated]
#[allow(deprecated, reason = "it returns the type it deprecates")]
pub fn knob(dial: Dial) -> Knob {
	Knob { level: dial.level }
}

/// The level of `dial`, from a future.
#[deprecated(note = "read its `level`")]
pub async fn level_later(dial: Dial) -> u64 {
	dial.level
}

/// What turns a [`Dial`], implemented in each binding.
pub trait Turner {
	/// How far to turn.
	fn by(&self) -> u64;

	/// How far to turn once.
	#[deprecated(note = "turn [`Turner::by`] instead")]
	fn once(&self) -> u64;
}

/// `dial` turned as `turner` says, and once more.
#[allow(deprecated, reason = "it calls the method it deprecates")]
pub fn turned(dial: Dial, turner: impl Turner) -> Result<Dial, Error> {
	dial.turn(turner.by())?.turn(turner.once())
}

/// An edit history, implemented in each binding, whose methods are named as a C++
/// keyword, a C table's own `free`, and a Rust keyword.
pub trait Undo {
	/// What deleting `n` edits leaves.
	fn delete(&self, n: u32) -> u32;

	/// How many edits it frees.
	fn free(&self) -> u32;

	/// Its kind of edit.
	fn r#type(&self) -> u8;
}

/// `undo`'s methods' results as decimal digits: `delete(n)`, `free()`, then `type()`.
pub fn undone(undo: impl Undo, n: u32) -> u32 {
	undo.delete(n) * 100 + undo.free() * 10 + u32::from(undo.r#type())
}

/// The most a [`Dial`] turns, a name the web's globals take too: [`URL`] links its own.
pub const URL: u64 = LIMIT;

/// The step a [`Dial`] turned by before [`Dial::turn`] took any, at most [`URL`].
#[deprecated(note = "pass a step to [`Dial::turn`], whose `}` or `{` alone stays in the note")]
pub const STEP: u64 = 1;

static UNWOUND: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// What a call holding it while a closure runs drops however the call ends, as a
/// closure's panic unwinding drops it.
struct Unwound;

impl Drop for Unwound {
	fn drop(&mut self) {
		UNWOUND.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
	}
}

/// How many calls of [`call_batch`], [`measured`], [`negated`], [`lettered`], [`bumped`], [`stretched`],
/// [`lettered_soon`], [`lettered_later`], and [`lettered_with_local`] dropped what they held.
pub fn unwound() -> u32 {
	UNWOUND.load(std::sync::atomic::Ordering::Relaxed)
}

/// One past the length `f` returns, wrapping.
pub fn measured(f: impl Fn() -> usize) -> usize {
	let _held = Unwound;
	f().wrapping_add(1)
}

/// The offset `f` returns, negated, wrapping.
pub fn negated(f: impl Fn() -> isize) -> isize {
	let _held = Unwound;
	f().wrapping_neg()
}

/// The letter `f` returns.
pub fn lettered(f: impl Fn() -> char) -> char {
	let _held = Unwound;
	f()
}

/// The letter `f` returns, called as the future is made: a future that is not `Send`, made
/// on a home, or where `local` stays, so a closure's failed check unwinds out of a home's make.
pub fn lettered_soon(local: Option<&Local>, f: impl Fn() -> char) -> impl Future<Output = char> + 'static {
	let _ = local;
	let _held = Unwound;
	let letter = std::rc::Rc::new(f());
	async move {
		yielded(0).await;
		*letter
	}
}

/// The letter `f` returns, called by the future's first poll: a future that is not `Send`,
/// made on a home, or where `local` stays, so a closure's failed check unwinds out of a
/// home's poll.
pub async fn lettered_later(local: Option<&Local>, f: impl Fn() -> char + 'static) -> char {
	let _ = local;
	let _here = std::rc::Rc::new(());
	std::future::ready(()).await;
	let _held = Unwound;
	f()
}

/// The letter `f` returns of a new local lent it, called by the future's first poll: the
/// future is `Send`, but the local it lends `f` is not, so it stays on the home that made it.
pub async fn lettered_with_local(f: impl Fn(&Local) -> char + Send + 'static) -> char {
	let _held = Unwound;
	f(&Local::new())
}

/// `n` bumped, then the letter `f` returns: a caller catching `f`'s failure sees the bump.
pub fn bumped(n: &mut u32, f: impl Fn() -> char) -> char {
	let _held = Unwound;
	*n += 1;
	f()
}

/// Letters a closure appends to, read back borrowed.
pub struct Tag(String);

impl Tag {
	/// An empty one.
	pub fn new() -> Self {
		Tag(String::new())
	}

	/// `n` bumped, then the letter `f` returns appended: a borrowed result beside a written argument.
	pub fn tagged(&mut self, n: &mut u32, f: impl Fn() -> char) -> &str {
		*n += 1;
		self.0.push(f());
		&self.0
	}
}

impl Default for Tag {
	fn default() -> Self {
		Self::new()
	}
}

/// What has a length, implemented in each binding.
pub trait Stretch {
	/// Its length.
	fn stretch(&self) -> usize;
}

/// One past `stretch`'s length, wrapping.
pub fn stretched(stretch: impl Stretch) -> usize {
	let _held = Unwound;
	stretch.stretch().wrapping_add(1)
}

/// A walk a `&mut self` method advances: a record written back to the caller's copy.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Walk {
	pub taken: u32,
	pub last: String,
}

impl Walk {
	/// `n` steps more, the last named `last`: how many were taken before.
	pub fn step(&mut self, n: u32, last: &str) -> u32 {
		let before = self.taken;
		self.taken += n;
		self.last = last.to_string();
		before
	}

	/// One step more, named the first word of `text`: what follows that word, lent from `text`.
	pub fn feed<'a>(&mut self, text: &'a str) -> &'a str {
		let (word, rest) = text.split_once(' ').unwrap_or((text, ""));
		self.step(1, word);
		rest
	}
}

/// A lamp a `&mut self` method switches: a data enum written back to the caller's copy.
#[derive(Clone, Debug, PartialEq)]
pub enum Lamp {
	Off,
	On { level: u8 },
}

impl Lamp {
	/// Switched on at level 1 if off, else off: whether it is on now.
	pub fn toggle(&mut self) -> bool {
		*self = match self {
			Lamp::Off => Lamp::On { level: 1 },
			Lamp::On { .. } => Lamp::Off,
		};
		matches!(self, Lamp::On { .. })
	}
}

/// `v` halved, or `()` for an odd `v`: an error with no value.
#[expect(clippy::result_unit_err, reason = "the error the binding raises for `()`")]
pub fn halve(v: u32) -> Result<u32, ()> {
	match v % 2 {
		0 => Ok(v / 2),
		_ => Err(()),
	}
}

/// A pinboard its holders share through an `Arc`.
#[derive(Debug, Default)]
pub struct Pinboard {
	posts: Mutex<Vec<String>>,
}

impl Pinboard {
	/// An empty pinboard of its own.
	pub fn new() -> Self {
		Self::default()
	}

	/// Pin `text` to it.
	pub fn post(&self, text: &str) {
		self.posts.lock().unwrap().push(text.to_string());
	}

	/// Its posts, joined by commas.
	pub fn posts(&self) -> String {
		self.posts.lock().unwrap().join(",")
	}

	/// Its posts, joined by commas, taken down, so a transcript run again in one process
	/// finds the shared pinboard as the first run did.
	pub fn take_posts(&self) -> String {
		std::mem::take(&mut *self.posts.lock().unwrap()).join(",")
	}

	/// Take every post down: refused through an `Arc`, which lends it only shared.
	pub fn clear(&mut self) {
		self.posts.get_mut().unwrap().clear();
	}
}

/// The one pinboard `shared_pinboard` shares.
fn the_pinboard() -> &'static Arc<Pinboard> {
	static PINBOARD: std::sync::OnceLock<Arc<Pinboard>> = std::sync::OnceLock::new();
	PINBOARD.get_or_init(Default::default)
}

/// The pinboard every call shares, which crosses as its `Arc`.
pub fn shared_pinboard() -> Arc<Pinboard> {
	Arc::clone(the_pinboard())
}

/// Whether `pinboard` is `shared_pinboard`'s, the same `Arc` rather than a copy, after pinning
/// `text` to it.
pub fn is_shared_pinboard(pinboard: Arc<Pinboard>, text: &str) -> bool {
	pinboard.post(text);
	Arc::ptr_eq(&pinboard, the_pinboard())
}

/// The one gauge `shared_gauge` shares.
fn the_gauge() -> &'static Arc<Gauge> {
	static GAUGE: std::sync::OnceLock<Arc<Gauge>> = std::sync::OnceLock::new();
	GAUGE.get_or_init(|| Arc::new(Gauge::new(0)))
}

/// The gauge every call shares, which crosses as its `Arc`: an object whose copies may share
/// one handle, as a pinboard's may not.
pub fn shared_gauge() -> Arc<Gauge> {
	Arc::clone(the_gauge())
}

/// Whether `gauge` is `shared_gauge`'s, the same `Arc` rather than a clone, after setting its
/// level, which each clone reads, to `level`.
pub fn is_shared_gauge(gauge: Arc<Gauge>, level: u64) -> bool {
	gauge.set(level);
	Arc::ptr_eq(&gauge, the_gauge())
}

/// Each `Ok` of `results` doubled, each `Err` kept: `Result`s inside a value.
pub fn doubled_results(results: Vec<Result<u32, String>>) -> Vec<Result<u32, String>> {
	results.into_iter().map(|r| r.map(|v| v * 2)).collect()
}

/// `n` results, each even index's its value and each odd one's an error.
pub fn results(n: u32) -> Vec<Result<u32, String>> {
	(0..n)
		.map(|i| if i % 2 == 0 { Ok(i) } else { Err(format!("odd {i}")) })
		.collect()
}

/// `results` as text, each `Ok` its value and each `Err` its error in brackets.
pub fn described(results: Vec<Result<u32, String>>) -> String {
	let each: Vec<String> = (results.into_iter())
		.map(|r| match r {
			Ok(v) => v.to_string(),
			Err(e) => format!("[{e}]"),
		})
		.collect();
	each.join(" ")
}

/// Whether `v` was given, and if so, whether it held a value: an `Option` inside another.
pub fn given(v: Option<Option<u32>>) -> String {
	match v {
		None => "absent".to_string(),
		Some(None) => "null".to_string(),
		Some(Some(v)) => format!("value {v}"),
	}
}

/// The name of `n` up to two, zero's blank: a returned `Option` inside another, of a
/// borrow, which crosses as its clone.
pub fn spelled(n: u32) -> Option<Option<&'static str>> {
	match n {
		0 => Some(None),
		1 => Some(Some("one")),
		2 => Some(Some("two")),
		_ => None,
	}
}

/// The sum of a `[u16; 3]`, whose length is its type's.
pub fn sum_three(v: [u16; 3]) -> u32 {
	v.iter().map(|&n| u32::from(n)).sum()
}

/// The sum of `v`'s pairs, each a `[u32; 2]` whose type is apart from
/// [`sum_triples`]'s, whose lists' C type is alike.
pub fn sum_pairs(v: Vec<[u32; 2]>) -> u64 {
	v.iter().flatten().map(|&n| u64::from(n)).sum()
}

/// The sum of `v`'s triples, each a `[u32; 3]` whose length is its type's.
pub fn sum_triples(v: Vec<[u32; 3]>) -> u64 {
	v.iter().flatten().map(|&n| u64::from(n)).sum()
}

/// `v` negated, as an `i128`.
pub fn negated_wide(v: i128) -> i128 {
	v.wrapping_neg()
}

/// How many times each word appears in `text`, in a `HashMap`.
pub fn word_counts(text: &str) -> std::collections::HashMap<String, u32> {
	let mut counts = std::collections::HashMap::new();
	for word in text.split_whitespace() {
		*counts.entry(word.to_string()).or_insert(0) += 1;
	}
	counts
}

/// How many times `word` appears among `counts`, a `HashMap` taken back.
pub fn count_of(counts: std::collections::HashMap<String, u32>, word: &str) -> u32 {
	counts.get(word).copied().unwrap_or(0)
}

/// A record key with structural equality.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cell {
	pub row: u32,
	pub col: u32,
}

/// What a grid marks: a data enum whose variant holds a hash set.
#[derive(Clone, Debug, PartialEq)]
pub enum Marks {
	Blank,
	Cells(std::collections::HashSet<Cell>),
}

/// A grid of hash collections of native and non-native keys, nested in each container a
/// record's field may hold them in, and an ordered list beside them, which Rust compares
/// whatever order its hash collections iterate in.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
	pub named: std::collections::HashMap<String, u32>,
	pub cells: std::collections::HashMap<Cell, u32>,
	pub marked: std::collections::HashSet<Cell>,
	pub links: std::collections::HashMap<u32, std::collections::HashSet<(u32, u32)>>,
	pub layers: Vec<std::collections::HashMap<Cell, u32>>,
	pub weights: std::collections::HashMap<Cell, f64>,
	pub spare: Option<std::collections::HashSet<Cell>>,
	pub layered: Option<Option<std::collections::HashSet<Cell>>>,
	pub outcome: Result<std::collections::HashSet<Cell>, String>,
	pub pair: (u32, std::collections::HashSet<Cell>),
	pub path: Vec<Cell>,
	pub marks: Marks,
}

/// A grid of `n` cells in each of its collections.
pub fn grid(n: u32) -> Grid {
	let cells = || (0..n).map(|i| Cell { row: i, col: i * 2 });
	Grid {
		named: (0..n).map(|i| (format!("n{i}"), i)).collect(),
		cells: cells().map(|c| (c, c.row + 1)).collect(),
		marked: cells().collect(),
		links: (0..n).map(|i| (i, (0..n).map(|j| (i, j)).collect())).collect(),
		layers: (0..2).map(|k| cells().map(|c| (c, c.row + k)).collect()).collect(),
		weights: cells().map(|c| (c, f64::from(c.row) / 2.0)).collect(),
		spare: Some(cells().collect()),
		layered: Some(Some(cells().collect())),
		outcome: Ok(cells().collect()),
		pair: (n, cells().collect()),
		path: cells().collect(),
		marks: Marks::Cells(cells().collect()),
	}
}

/// Whether `a` and `b` are equal as Rust's `==` compares them, which a binding's own equality
/// of grids must agree with.
pub fn same_grid(a: Grid, b: Grid) -> bool {
	a == b
}

/// Each of `counts` with its count doubled: a `HashMap` keyed by an integer, both ways.
pub fn doubled_counts(counts: std::collections::HashMap<u32, u32>) -> std::collections::HashMap<u32, u32> {
	counts.into_iter().map(|(k, v)| (k, v * 2)).collect()
}

/// A book, lent by reference from a [`Shelf`] or another book: an object, since a field is
/// private.
#[derive(Clone, Debug, PartialEq)]
pub struct Book {
	title: String,
	pages: u32,
}

impl Book {
	pub fn new(title: &str, pages: u32) -> Book {
		Book {
			title: title.to_string(),
			pages,
		}
	}

	/// Its title, lent from it.
	pub fn title(&self) -> &str {
		&self.title
	}

	pub fn pages(&self) -> u32 {
		self.pages
	}

	pub fn retitle(&mut self, title: &str) {
		self.title = title.to_string();
	}

	/// Whether `other` has its title.
	pub fn same(&self, other: &Book) -> bool {
		self.title == other.title
	}
}

/// Books under a label, each lent by reference.
pub struct Shelf {
	label: String,
	books: Vec<Book>,
	/// Its genre, a `'static` borrow its getter reads, which outlives the shelf.
	pub genre: &'static str,
}

impl Shelf {
	pub fn new(label: &str) -> Shelf {
		Shelf {
			label: label.to_string(),
			books: Vec::new(),
			genre: "novel",
		}
	}

	pub fn add(&mut self, book: Book) {
		self.books.push(book);
	}

	/// The book at `at`, lent from the shelf.
	pub fn book(&self, at: u32) -> &Book {
		&self.books[at as usize]
	}

	/// The book at `at`, lent mutably from the shelf.
	pub fn book_mut(&mut self, at: u32) -> &mut Book {
		&mut self.books[at as usize]
	}

	/// Its label, lent from it.
	pub fn label(&self) -> &str {
		&self.label
	}

	/// The book titled `title`, if it holds one, lent from the shelf alone.
	pub fn find(&self, title: &str) -> Option<&Book> {
		self.books.iter().find(|book| book.title == title)
	}

	/// The title of its first book, if it holds any, lent from the shelf.
	pub fn first_title(&self) -> Option<&str> {
		self.books.first().map(|book| book.title.as_str())
	}

	/// Its label, lent from it, dropping `first` and `second`, which it takes, as Rust drops
	/// a call's arguments.
	pub fn tuck(&self, first: Leaf, second: Leaf) -> &str {
		let _ = (&first, &second);
		&self.label
	}

	/// The book titled `title`, or its first, lent from the shelf and the title alike, as
	/// its signature names one lifetime for both.
	pub fn titled<'a>(&'a self, title: &'a str) -> &'a Book {
		(self.books.iter())
			.find(|book| book.title == title)
			.unwrap_or(&self.books[0])
	}
}

/// Bytes and text a call lends mutably.
pub struct Scratch {
	bytes: Vec<u8>,
	text: String,
}

impl Scratch {
	pub fn new(text: &str) -> Scratch {
		Scratch {
			bytes: text.as_bytes().to_vec(),
			text: text.to_string(),
		}
	}

	/// Its bytes, lent mutably from it.
	pub fn bytes_mut(&mut self) -> &mut [u8] {
		&mut self.bytes
	}

	/// Its text, lent mutably from it.
	pub fn text_mut(&mut self) -> &mut str {
		&mut self.text
	}

	/// Its bytes and text, if it holds any, lent mutably apart.
	pub fn parts_mut(&mut self) -> (Option<&mut [u8]>, Option<&mut str>) {
		(
			(!self.bytes.is_empty()).then_some(&mut self.bytes[..]),
			(!self.text.is_empty()).then_some(&mut self.text[..]),
		)
	}

	/// Its bytes past the first `mark`, or none, tied to `mark` as well.
	pub fn bytes_past<'a>(&'a mut self, mark: &'a str) -> &'a mut [u8] {
		let at = self.text.find(mark).map_or(self.bytes.len(), |at| at + mark.len());
		&mut self.bytes[at..]
	}

	/// Its text past the first `mark`, if it holds one, tied to `mark` as well.
	pub fn text_past<'a>(&'a mut self, mark: &'a str) -> Option<&'a mut str> {
		let at = self.text.find(mark)? + mark.len();
		Some(&mut self.text[at..])
	}
}

/// The names of the [`Leaf`]s dropped, in order, since this last read them.
static FALLEN: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// A leaf that notes its name as it drops, so the order a call drops its arguments in shows.
pub struct Leaf {
	name: String,
}

impl Leaf {
	pub fn new(name: &str) -> Leaf {
		Leaf { name: name.to_string() }
	}
}

impl Drop for Leaf {
	fn drop(&mut self) {
		FALLEN.lock().unwrap_or_else(|e| e.into_inner()).push(self.name.clone());
	}
}

/// The names of the leaves dropped since the last call, in the order they dropped.
pub fn fallen() -> String {
	std::mem::take(&mut *FALLEN.lock().unwrap_or_else(|e| e.into_inner())).join(" ")
}

/// `name` itself: its bound makes it live as long as the program, so a binding interns it,
/// and lends the interned copy back.
pub fn interned_name<'a: 'static>(name: &'a str) -> &'a str {
	name
}

/// The first word of `text`, lent from it.
pub fn first_word(text: &str) -> &str {
	text.split(' ').next().unwrap_or_default()
}

/// The first `n` of `bytes`, or all of them, lent from them.
pub fn head(bytes: &[u8], n: u32) -> &[u8] {
	&bytes[..bytes.len().min(n as usize)]
}

/// Two independent loans, or the second book alone on failure.
pub fn catalog<'a, 'b>(
	first: &'a Book,
	second: &'b Book,
	fail: bool,
) -> Result<(&'a Book, Option<&'b Book>, u32), &'b Book> {
	if fail {
		Err(second)
	} else {
		Ok((first, Some(second), first.pages()))
	}
}

/// Two disjoint mutable loans from one shelf.
pub fn pair_mut(shelf: &mut Shelf) -> (&mut Book, &mut Book) {
	let (a, b) = shelf.books.split_at_mut(1);
	(&mut a[0], &mut b[0])
}

/// The future borrows both books until dropped.
#[expect(clippy::manual_async_fn, reason = "exercise an eager future borrowing its arguments")]
pub fn read_later<'a>(
	book: &'a mut Book,
	other: &'a Book,
	first: &'a Leaf,
	second: &'a Leaf,
) -> impl Future<Output = u32> + 'a {
	async move {
		book.pages += yielded(other.pages).await + (first.name.len() + second.name.len()) as u32;
		book.pages
	}
}

/// The thicker of `a` and `b`, lent from both.
pub fn thicker<'a>(a: &'a Book, b: &'a Book) -> &'a Book {
	if b.pages > a.pages { b } else { a }
}

static CLASSIC: std::sync::LazyLock<Book> = std::sync::LazyLock::new(|| Book::new("iliad", 683));

/// A book that lives as long as the program, lent from no value.
pub fn classic() -> &'static Book {
	&CLASSIC
}

/// The first book of `shelf` thicker than `than`, or its first: lent from the shelf alone.
pub fn first_over<'a>(shelf: &'a Shelf, than: &Book) -> &'a Book {
	(shelf.books.iter())
		.find(|book| book.pages > than.pages)
		.unwrap_or(&shelf.books[0])
}

/// A book held unaligned, which its getter clones out of a copy it reads, as no borrow
/// reaches an unaligned field.
#[repr(C, packed)]
pub struct Satchel {
	seed: u8,
	pub book: Book,
}

impl Satchel {
	pub fn new(book: Book) -> Satchel {
		Satchel { seed: 0, book }
	}

	pub fn seed(&self) -> u8 {
		self.seed
	}
}

// Hash-key fixtures. The ordinary tree parameters below let callers compare
// duplicate handling with the binding's actual FromIterator conversion.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::net::{IpAddr, SocketAddr, SocketAddrV4, SocketAddrV6};
use std::path::PathBuf;

/// A label is payload only. Equal IDs sort together in descending order.
#[derive(Debug, Eq)]
pub struct Tagged {
	pub id: u32,
	pub label: String,
}

#[automatically_derived]
impl PartialEq for Tagged {
	fn eq(&self, other: &Self) -> bool {
		self.id == other.id
	}
}

#[automatically_derived]
impl std::hash::Hash for Tagged {
	fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
		std::hash::Hash::hash(&self.id, state);
	}
}

impl PartialOrd for Tagged {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

impl Ord for Tagged {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other.id.cmp(&self.id)
	}
}

/// A derived key calling its custom field's equality.
#[derive(PartialEq, Eq, Hash)]
pub struct TaggedOuter {
	pub tag: Tagged,
	pub count: u32,
}

/// A path and a count used before the export's first JVM call.
#[derive(PartialEq, Eq, Hash)]
pub struct PathEntry {
	pub path: PathBuf,
	pub count: u32,
}

/// A record with ordinary tree, path, socket, byte, and fixed-length array fields.
#[derive(PartialEq, Eq, Hash)]
pub struct KeyFields {
	pub paths: BTreeSet<PathBuf>,
	pub names: BTreeMap<PathBuf, u32>,
	pub point: [u32; 2],
	pub tags: BTreeSet<Tagged>,
	pub address: SocketAddr,
	pub bytes: Vec<u8>,
	pub elapsed: Duration,
}

/// Two variants with the same ID compare equal.
#[derive(Eq)]
pub enum TagChoice {
	Left(u32),
	Right(u32),
}
impl TagChoice {
	fn id(&self) -> u32 {
		match self {
			Self::Left(v) | Self::Right(v) => *v,
		}
	}
}
impl PartialEq for TagChoice {
	fn eq(&self, other: &Self) -> bool {
		self.id() == other.id()
	}
}
impl std::hash::Hash for TagChoice {
	fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
		std::hash::Hash::hash(&self.id(), state);
	}
}

/// Custom equality on a plain enum.
#[derive(Eq)]
pub enum TagAlias {
	First = 7,
	Second = 1,
}
impl PartialEq for TagAlias {
	fn eq(&self, _: &Self) -> bool {
		true
	}
}
impl std::hash::Hash for TagAlias {
	fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
		state.write_u8(0)
	}
}

/// A key that cannot be cloned even by Rust.
#[derive(PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UniqueKey(String);
impl UniqueKey {
	pub fn new(name: String) -> Self {
		Self(name)
	}
	pub fn name(&self) -> String {
		self.0.clone()
	}
}

/// A padded private type, passed as a Copy handle.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct CopyKey(u32, u8);
impl CopyKey {
	pub fn new(id: u32) -> Self {
		Self(id, 0)
	}
}

/// Only the ID participates in equality, even when the payload contains a handle.
pub struct IdKey {
	pub id: u32,
	pub ignored: f64,
	pub kotlin: PathBuf,
	pub handle: Option<CopyKey>,
}

impl PartialEq for IdKey {
	fn eq(&self, other: &Self) -> bool {
		self.id == other.id
	}
}
impl Eq for IdKey {}
impl std::hash::Hash for IdKey {
	fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
		std::hash::Hash::hash(&self.id, state);
	}
}

/// A record retaining a Copy handle.
#[derive(PartialEq, Eq, Hash)]
pub struct KeyRef {
	pub key: CopyKey,
}

/// A non-Copy nested handle makes this a handle too.
#[derive(PartialEq, Eq, Hash)]
pub struct KeyBag {
	pub key: Key,
}

impl KeyBag {
	pub fn new(key: Key) -> Self {
		Self { key }
	}
}

/// A borrowed lookup must leave both the bag and the query live.
pub struct KeyIndex(HashSet<Key>);

impl KeyIndex {
	pub fn new(keys: HashSet<Key>) -> Self {
		Self(keys)
	}

	pub fn contains(&self, key: &Key) -> bool {
		self.0.contains(key)
	}
}

macro_rules! key_round_trip {
	($($name:ident: $ty:ty),* $(,)?) => {$(
		#[doc = "Round-trip the exact keys through Rust."]
		pub fn $name(keys: $ty) -> $ty { keys }
	)*};
}

key_round_trip! {
	path_keys: HashSet<PathBuf>,
	path_entries: HashSet<PathEntry>,
	path_sets: HashSet<BTreeSet<PathBuf>>,
	path_maps: HashSet<BTreeMap<PathBuf, u32>>,
	path_tree: BTreeMap<PathBuf, u32>,
	path_members: BTreeSet<PathBuf>,
	key_fields: HashSet<KeyFields>,
	tagged_map: HashMap<Tagged, u32>,
	tagged_tree: BTreeSet<Tagged>,
	tagged_keys: HashSet<BTreeSet<Tagged>>,
	tagged_outers: HashSet<TaggedOuter>,
	tag_choices: HashSet<TagChoice>,
	tag_aliases: HashSet<TagAlias>,
	tag_pairs: HashSet<(Option<Tagged>, [Tagged; 2])>,
	key_arrays: HashSet<[u32; 2]>,
	key_points: HashSet<Vec<Option<[u32; 2]>>>,
	key_limits: HashSet<(Bound<u64>, Bound<u64>)>,
	key_nested: HashSet<BTreeSet<BTreeMap<[u32; 2], PathBuf>>>,
	key_trees: HashSet<BTreeSet<BTreeSet<u32>>>,
	key_vectors: HashSet<BTreeSet<Vec<u32>>>,
	key_sequences: HashSet<(BTreeSet<String>, Vec<String>)>,
	key_blocks: HashSet<Vec<u32>>,
	cell_map: HashMap<Cell, u32>,
	key_bytes: HashSet<Vec<u8>>,
	key_fixed: HashSet<[u8; 4]>,
	key_sockets: HashSet<SocketAddr>,
	key_sockets_v4: HashSet<SocketAddrV4>,
	key_sockets_v6: HashSet<SocketAddrV6>,
	key_ips: HashSet<IpAddr>,
	key_ranges: HashSet<Range<u32>>,
	key_bounds: HashSet<Bound<u64>>,
	key_numbers: HashSet<(Duration, NonZero<u32>, u128, i128)>,
	key_tuple: HashSet<(Vec<u32>, Option<Option<u32>>, Result<u32, String>, SocketAddr)>,
	key_handles: HashSet<Key>,
	key_handle_map: HashMap<Key, u32>,
	key_handle_lists: HashSet<Vec<Key>>,
	key_handle_pairs: HashSet<(Key, Vec<u32>)>,
	key_bags: HashSet<KeyBag>,
	copy_keys: HashSet<KeyRef>,
	id_keys: HashSet<IdKey>,
	unique_keys: HashSet<UniqueKey>,
	unique_map: HashMap<UniqueKey, u32>,
	unique_lists: HashSet<Vec<UniqueKey>>,
	unique_trees: HashSet<BTreeSet<UniqueKey>>,
}

/// An owning result can contain Arc handles.
pub fn shared_keys() -> HashSet<Arc<Key>> {
	HashSet::from([Arc::new(Key::new("shared"))])
}

/// An Arc returned as a map key also remains live.
pub fn shared_key_map() -> HashMap<Arc<Key>, u32> {
	HashMap::from([(Arc::new(Key::new("shared")), 7)])
}

/// Borrowing a collection of value keys leaves the caller's keys intact.
pub fn has_entry(keys: &HashSet<PathEntry>, key: PathEntry) -> bool {
	keys.contains(&key)
}

/// A single borrowed word, even though the wrapper is Copy.
#[derive(Clone, Copy)]
pub struct Word<'a>(&'a u32);

impl Word<'static> {
	pub fn fixed() -> Self {
		Self(&37)
	}
}

/// Read the borrowed word.
pub fn read_word(word: &Word<'_>) -> u32 {
	*word.0
}

/// The same view, for passing a checked borrow straight on.
pub fn word_view<'a>(word: &'a Word<'static>) -> &'a Word<'static> {
	word
}

/// Borrow the label's name without allocating.
pub fn label_name(label: &Label) -> &String {
	&label.name
}

/// A string's text.
#[expect(clippy::ptr_arg, reason = "a borrow of a String has its own C type")]
pub fn text_of(name: &String) -> &str {
	name.as_str()
}

/// The suffix after the first point.
pub fn suffix(points: &[Point]) -> &[Point] {
	points.get(1..).unwrap_or_default()
}

/// A slice borrowed from a vector with the same C layout.
#[expect(clippy::ptr_arg, reason = "distinguish a Vec from a slice")]
pub fn points_view(points: &Vec<Point>) -> &[Point] {
	points.as_slice()
}

/// A Cow must become a String before C can read the list as strings.
pub fn cow_words(label: &Label) -> &'static [Cow<'static, str>] {
	static WORDS: [Cow<'static, str>; 1] = [Cow::Borrowed("cedar")];
	if label.name.is_empty() { &[] } else { &WORDS }
}

/// Words borrowed inside what each method returns, which a binding owns before its borrow of
/// the lexicon ends.
pub struct Lexicon {
	words: Vec<&'static str>,
	cows: Vec<Cow<'static, str>>,
	last: Option<&'static str>,
}

impl Lexicon {
	pub fn new() -> Self {
		Self {
			words: vec!["ash", "birch"],
			cows: vec![Cow::Borrowed("cedar"), Cow::Owned("elm".to_string())],
			last: Some("fir"),
		}
	}

	pub fn words(&self) -> &[&str] {
		&self.words
	}

	pub fn cows(&self) -> &[Cow<'_, str>] {
		&self.cows
	}

	pub fn lent(&self) -> Vec<Cow<'_, str>> {
		self.cows.iter().map(|cow| Cow::Borrowed(&**cow)).collect()
	}

	/// The word at `n`, or else a cow.
	pub fn either(&self, n: u32) -> Option<Result<&str, Cow<'_, str>>> {
		match self.words.get(n as usize) {
			Some(word) => Some(Ok(word)),
			None => self
				.cows
				.get(n as usize - self.words.len())
				.map(|cow| Err(Cow::Borrowed(&**cow))),
		}
	}

	pub fn last(&self) -> &Option<&str> {
		&self.last
	}

	pub fn boxed(&self) -> Box<&str> {
		Box::new(self.words[0])
	}

	/// Each word's bytes.
	pub fn bytes(&self) -> Vec<Cow<'_, [u8]>> {
		self.words.iter().map(|word| Cow::Borrowed(word.as_bytes())).collect()
	}

	/// Each word by its cow.
	pub fn pairs(&self) -> std::collections::BTreeMap<Cow<'_, str>, &str> {
		self.lent().into_iter().zip(self.words.iter().copied()).collect()
	}
}

impl Default for Lexicon {
	fn default() -> Self {
		Self::new()
	}
}

/// Copying the chosen ticket must not call its custom Clone.
pub fn first_ticket<'a>(items: &'a [Ticket], fallback: &'a Ticket) -> &'a Ticket {
	items.first().unwrap_or(fallback)
}

/// Replace the label's name, invalidating any loan of the old string.
pub fn rename_label(label: &mut Label, name: String) {
	label.name = name;
}

/// Lend a slice of a Copy array, which needs a stable address until the slice expires.
pub fn array_view(input: &[u8; 3]) -> &[u8] {
	&input[1..]
}

/// Read the original byte vector.
#[expect(clippy::ptr_arg, reason = "a borrow of a Vec has its own C type")]
pub fn vec_view(input: &Vec<u8>) -> &[u8] {
	input.as_slice()
}

/// Read shared bytes.
pub fn bytes_view(input: &Bytes) -> &[u8] {
	input.as_ref()
}
