//! Differential tests: every type here derives serde's impls and `reflect!`'s table under the
//! same attributes, and lite-json must write what serde_json writes and accept exactly what it
//! accepts, with equal values, over generated values, their JSON's mutations, and random JSON.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Debug;
use std::num::NonZeroU64;

use lite_json::{Adapter, Reflect, reflect};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A splitmix64 generator, so every run covers the same cases.
struct Rng(u64);

impl Rng {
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

	fn chance(&mut self, n: u64) -> bool {
		self.below(n) == 0
	}

	fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
		&items[self.below(items.len() as u64) as usize]
	}
}

trait Arb: Sized {
	fn arb(rng: &mut Rng) -> Self;
}

impl Arb for bool {
	fn arb(rng: &mut Rng) -> Self {
		rng.chance(2)
	}
}

macro_rules! arb_int {
	($($ty:ty),*) => {$(
		impl Arb for $ty {
			fn arb(rng: &mut Rng) -> Self {
				match rng.below(4) {
					0 => *rng.pick(&[<$ty>::MIN, <$ty>::MAX, 0 as $ty]),
					1 => rng.below(10) as $ty,
					_ => rng.next() as $ty,
				}
			}
		}
	)*};
}

arb_int!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);

impl Arb for f64 {
	fn arb(rng: &mut Rng) -> Self {
		match rng.below(6) {
			0 => *rng.pick(&[
				0.0,
				-0.0,
				1.0,
				0.1,
				1e16,
				1e15,
				1e-5,
				1e-6,
				123456789.125,
				f64::MAX,
				f64::MIN_POSITIVE,
				5e-324,
			]),
			1 => rng.below(1000) as f64 / 8.0,
			2 => f64::from_bits(rng.next()),
			_ => (rng.next() as i64 as f64) * 10f64.powi(rng.below(60) as i32 - 30),
		}
	}
}

impl Arb for f32 {
	fn arb(rng: &mut Rng) -> Self {
		match rng.below(4) {
			0 => *rng.pick(&[0.0, -0.0, 1.0, 0.1, 1e13, 1e12, 1e-6, 1e-7, f32::MAX, f32::MIN_POSITIVE]),
			1 => f32::from_bits(rng.next() as u32),
			_ => (rng.next() as i32 as f32) * 10f32.powi(rng.below(30) as i32 - 15),
		}
	}
}

impl Arb for char {
	fn arb(rng: &mut Rng) -> Self {
		*rng.pick(&['a', '"', '\\', '\n', '\u{1}', '\u{7f}', 'é', '😀', '\u{2028}'])
	}
}

impl Arb for String {
	fn arb(rng: &mut Rng) -> Self {
		(0..rng.below(6)).map(|_| char::arb(rng)).collect()
	}
}

impl<T: Arb> Arb for Option<T> {
	fn arb(rng: &mut Rng) -> Self {
		(!rng.chance(3)).then(|| T::arb(rng))
	}
}

impl<T: Arb> Arb for Vec<T> {
	fn arb(rng: &mut Rng) -> Self {
		(0..rng.below(4)).map(|_| T::arb(rng)).collect()
	}
}

impl<T: Arb> Arb for Box<T> {
	fn arb(rng: &mut Rng) -> Self {
		Box::new(T::arb(rng))
	}
}

impl<K: Arb + Ord, V: Arb> Arb for BTreeMap<K, V> {
	fn arb(rng: &mut Rng) -> Self {
		(0..rng.below(4)).map(|_| (K::arb(rng), V::arb(rng))).collect()
	}
}

impl<A: Arb, B: Arb> Arb for (A, B) {
	fn arb(rng: &mut Rng) -> Self {
		(A::arb(rng), B::arb(rng))
	}
}

fn is_zero(value: &u64) -> bool {
	*value == 0
}

reflect! {
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
	#[serde(rename_all = "snake_case")]
	#[reflect(rename_all = "snake_case")]
	enum Reason {
		Forbidden = 0,
		Expired = 1,
		#[serde(rename = "bad-input", alias = "malformed")]
		#[reflect(rename = "bad-input", alias = "malformed")]
		Malformed = 3,
		#[serde(other)]
		#[reflect(other)]
		Refused = 2,
	}

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	#[serde(rename_all = "camelCase")]
	#[reflect(rename_all = "camelCase")]
	struct Claims {
		root_path: String,
		#[serde(default, skip_serializing_if = "Vec::is_empty")]
		#[reflect(default, skip_serializing_if = Vec::is_empty)]
		publish: Vec<String>,
		#[serde(rename = "exp", default, skip_serializing_if = "Option::is_none")]
		#[reflect(rename = "exp", default, skip_serializing_if = Option::is_none)]
		expires: Option<u64>,
		#[serde(alias = "subs")]
		#[reflect(alias = "subs")]
		subscribe: Option<Vec<String>>,
		reason: Reason,
		ratio: f64,
		half: f32,
		small: i8,
		big: u64,
		neg: i64,
		flag: bool,
		letter: char,
		map: BTreeMap<String, u32>,
		keyed: BTreeMap<i16, Option<bool>>,
		nested: Option<Box<Inner>>,
		pair: (u8, String),
		maybe: Option<Option<u8>>,
		#[serde(skip)]
		#[reflect(skip)]
		cache: u32,
		r#type: u16,
	}

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	struct Inner {
		a: u32,
		#[serde(skip_serializing)]
		#[reflect(skip_serializing)]
		hidden: Option<u8>,
		#[serde(skip_deserializing)]
		#[reflect(skip_deserializing)]
		shown: u8,
	}

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	enum External {
		Unit,
		#[serde(rename = "nt")]
		#[reflect(rename = "nt")]
		Newtype(u32),
		Tuple(u8, String),
		Struct {
			a: u8,
			#[serde(default)]
			#[reflect(default)]
			b: Option<String>,
		},
		Empty {},
	}

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	#[serde(tag = "event", rename_all = "lowercase")]
	#[reflect(tag = "event", rename_all = "lowercase")]
	enum Event {
		Connect,
		Revalidate {
			#[serde(default, skip_serializing_if = "Option::is_none")]
			#[reflect(default, skip_serializing_if = Option::is_none)]
			auth: Option<String>,
		},
		#[serde(rename_all = "UPPERCASE")]
		#[reflect(rename_all = "UPPERCASE")]
		Close {
			code: u32,
			why: String,
		},
		Wrapped(Inner),
	}

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	struct Request {
		id: u64,
		#[serde(flatten)]
		#[reflect(flatten)]
		event: Event,
		#[serde(default)]
		#[reflect(default)]
		note: String,
	}

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	struct Loose {
		name: String,
		#[serde(flatten)]
		#[reflect(flatten)]
		inner: Inner,
		#[serde(flatten)]
		#[reflect(flatten)]
		rest: BTreeMap<String, u32>,
	}

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	#[serde(untagged)]
	#[reflect(untagged)]
	enum Legacy {
		Nothing,
		One(String),
		Many(Vec<String>),
		Pair(u8, u8),
		Struct { a: u8 },
	}

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	#[serde(default)]
	#[reflect(default)]
	struct Stats {
		a: u64,
		#[serde(skip_serializing_if = "is_zero")]
		#[reflect(skip_serializing_if = is_zero)]
		b: u64,
		c: Option<u8>,
		#[serde(skip)]
		#[reflect(skip)]
		d: String,
		#[serde(default = "seven")]
		#[reflect(default = seven)]
		e: u64,
	}

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	#[serde(deny_unknown_fields)]
	#[reflect(deny_unknown_fields)]
	struct Strict {
		a: u8,
		b: Option<u8>,
	}

	#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
	#[serde(try_from = "u64", into = "u64")]
	#[reflect(try_from = u64, into = u64)]
	struct Rate(NonZeroU64);

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	struct Id(u32);

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	struct Pair(u8, String);

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	struct Marker;

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	struct Key {
		#[serde(with = "hex")]
		#[reflect(with = Hex)]
		x: Vec<u8>,
		rate: Rate,
		id: Id,
		pair: Pair,
		marker: Marker,
		legacy: Legacy,
		external: Vec<External>,
	}

	#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
	struct Tree {
		value: u8,
		children: Vec<Tree>,
	}
}

impl Default for Stats {
	fn default() -> Self {
		Self {
			a: 1,
			b: 2,
			c: Some(3),
			d: "d".into(),
			e: 4,
		}
	}
}

fn seven() -> u64 {
	7
}

impl TryFrom<u64> for Rate {
	type Error = &'static str;

	fn try_from(value: u64) -> Result<Self, Self::Error> {
		NonZeroU64::new(value).map(Self).ok_or("zero rate")
	}
}

impl From<Rate> for u64 {
	fn from(rate: Rate) -> u64 {
		rate.0.get()
	}
}

struct Hex;

impl Adapter<Vec<u8>> for Hex {
	type Wire = String;

	fn encode(value: &Vec<u8>) -> String {
		value.iter().map(|byte| format!("{byte:02x}")).collect()
	}

	fn decode(wire: String) -> Result<Vec<u8>, lite_json::Error> {
		hex_decode(&wire).ok_or_else(|| lite_json::Error::custom("bad hex"))
	}
}

fn hex_decode(text: &str) -> Option<Vec<u8>> {
	if !text.len().is_multiple_of(2) || !text.is_ascii() {
		return None;
	}
	(0..text.len())
		.step_by(2)
		.map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
		.collect()
}

mod hex {
	use serde::{Deserialize, Deserializer, Serializer};

	pub fn serialize<S: Serializer>(value: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
		serializer.serialize_str(&value.iter().map(|byte| format!("{byte:02x}")).collect::<String>())
	}

	pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
		let text = String::deserialize(deserializer)?;
		super::hex_decode(&text).ok_or_else(|| serde::de::Error::custom("bad hex"))
	}
}

impl Arb for Reason {
	fn arb(rng: &mut Rng) -> Self {
		*rng.pick(&[Reason::Forbidden, Reason::Expired, Reason::Malformed, Reason::Refused])
	}
}

impl Arb for Inner {
	fn arb(rng: &mut Rng) -> Self {
		// `hidden` is never written and `shown` never read, so only their defaults round-trip.
		Inner {
			a: u32::arb(rng),
			hidden: None,
			shown: 0,
		}
	}
}

impl Arb for Claims {
	fn arb(rng: &mut Rng) -> Self {
		Claims {
			root_path: Arb::arb(rng),
			publish: Arb::arb(rng),
			expires: Arb::arb(rng),
			subscribe: Arb::arb(rng),
			reason: Arb::arb(rng),
			ratio: Arb::arb(rng),
			half: Arb::arb(rng),
			small: Arb::arb(rng),
			big: Arb::arb(rng),
			neg: Arb::arb(rng),
			flag: Arb::arb(rng),
			letter: Arb::arb(rng),
			map: Arb::arb(rng),
			keyed: Arb::arb(rng),
			nested: Arb::arb(rng),
			pair: Arb::arb(rng),
			maybe: Arb::arb(rng),
			cache: 0,
			r#type: Arb::arb(rng),
		}
	}
}

impl Arb for External {
	fn arb(rng: &mut Rng) -> Self {
		match rng.below(5) {
			0 => External::Unit,
			1 => External::Newtype(Arb::arb(rng)),
			2 => External::Tuple(Arb::arb(rng), Arb::arb(rng)),
			3 => External::Struct {
				a: Arb::arb(rng),
				b: Arb::arb(rng),
			},
			_ => External::Empty {},
		}
	}
}

impl Arb for Event {
	fn arb(rng: &mut Rng) -> Self {
		match rng.below(4) {
			0 => Event::Connect,
			1 => Event::Revalidate { auth: Arb::arb(rng) },
			2 => Event::Close {
				code: Arb::arb(rng),
				why: Arb::arb(rng),
			},
			_ => Event::Wrapped(Arb::arb(rng)),
		}
	}
}

impl Arb for Request {
	fn arb(rng: &mut Rng) -> Self {
		Request {
			id: Arb::arb(rng),
			event: Arb::arb(rng),
			note: Arb::arb(rng),
		}
	}
}

impl Arb for Loose {
	fn arb(rng: &mut Rng) -> Self {
		// Flattened keys must not collide with the named ones, or neither side round-trips.
		let rest = BTreeMap::<String, u32>::arb(rng)
			.into_iter()
			.map(|(k, v)| (format!("x{k}"), v))
			.collect();
		Loose {
			name: Arb::arb(rng),
			inner: Arb::arb(rng),
			rest,
		}
	}
}

impl Arb for Legacy {
	fn arb(rng: &mut Rng) -> Self {
		match rng.below(5) {
			0 => Legacy::Nothing,
			1 => Legacy::One(Arb::arb(rng)),
			2 => Legacy::Many(Arb::arb(rng)),
			3 => Legacy::Pair(Arb::arb(rng), Arb::arb(rng)),
			_ => Legacy::Struct { a: Arb::arb(rng) },
		}
	}
}

impl Arb for Stats {
	fn arb(rng: &mut Rng) -> Self {
		Stats {
			a: Arb::arb(rng),
			b: Arb::arb(rng),
			c: Arb::arb(rng),
			d: "d".into(),
			e: Arb::arb(rng),
		}
	}
}

impl Arb for Strict {
	fn arb(rng: &mut Rng) -> Self {
		Strict {
			a: Arb::arb(rng),
			b: Arb::arb(rng),
		}
	}
}

impl Arb for Rate {
	fn arb(rng: &mut Rng) -> Self {
		Rate(NonZeroU64::new(u64::arb(rng)).unwrap_or(NonZeroU64::MIN))
	}
}

impl Arb for Key {
	fn arb(rng: &mut Rng) -> Self {
		Key {
			x: Arb::arb(rng),
			rate: Arb::arb(rng),
			id: Id(Arb::arb(rng)),
			pair: Pair(Arb::arb(rng), Arb::arb(rng)),
			marker: Marker,
			legacy: Arb::arb(rng),
			external: Arb::arb(rng),
		}
	}
}

impl Arb for Tree {
	fn arb(rng: &mut Rng) -> Self {
		let children = if rng.chance(3) {
			(0..rng.below(3)).map(|_| Tree::arb(rng)).collect()
		} else {
			Vec::new()
		};
		Tree {
			value: Arb::arb(rng),
			children,
		}
	}
}

/// Asserts both codecs write `value` the same, and read it back equal.
fn writes_same<T: Reflect + Serialize + DeserializeOwned + PartialEq + Debug>(value: &T) -> String {
	let ours = lite_json::to_string(value);
	let theirs = serde_json::to_string(value).unwrap();
	assert_eq!(ours, theirs, "written differently: {value:?}");
	reads_same::<T>(&ours);
	ours
}

/// Asserts both codecs accept or refuse `json` alike, reading equal values.
fn reads_same<T: Reflect + DeserializeOwned + PartialEq + Debug>(json: &str) {
	match (lite_json::from_str::<T>(json), serde_json::from_str::<T>(json)) {
		(Ok(ours), Ok(theirs)) => assert_eq!(ours, theirs, "read differently: {json}"),
		(Err(_), Err(_)) => {}
		(ours, theirs) => panic!("disagree on {json}: lite-json {ours:?}, serde_json {theirs:?}"),
	}
}

/// Edits JSON text the way a fuzzer would: drops, duplicates, or swaps in a token's bytes.
fn mutate(rng: &mut Rng, json: &str) -> String {
	let mut bytes = json.as_bytes().to_vec();
	for _ in 0..=rng.below(3) {
		let at = rng.below(bytes.len() as u64 + 1) as usize;
		match rng.below(5) {
			0 if at < bytes.len() => {
				bytes.remove(at);
			}
			1 => {
				let snippet: &[u8] = rng.pick(&[
					&b","[..],
					b"}",
					b"]",
					b"{",
					b"[",
					b"\"",
					b"null",
					b"0",
					b"-1",
					b"1.5",
					b"1e400",
					b"true",
					b"\"x\":1,",
					b"\\u0000",
					b"\\ud800",
					b" ",
				]);
				bytes.splice(at..at, snippet.iter().copied());
			}
			2 if at < bytes.len() => {
				let end = (at + 1 + rng.below(12) as usize).min(bytes.len());
				let copy = bytes[at..end].to_vec();
				bytes.splice(at..at, copy);
			}
			_ if at < bytes.len() => bytes[at] = *rng.pick(b"0129-.eE\"{}[],:ntf "),
			_ => {}
		}
	}
	String::from_utf8_lossy(&bytes).into_owned()
}

/// A random JSON document whose keys come from `keys`, to reach every decode path.
fn random_json(rng: &mut Rng, keys: &[&str], depth: u32) -> Value {
	match rng.below(if depth == 0 { 5 } else { 8 }) {
		0 => Value::Null,
		1 => Value::Bool(rng.chance(2)),
		2 => {
			let n: &str = rng.pick(&[
				"0",
				"-0",
				"1",
				"-1",
				"255",
				"256",
				"-129",
				"1.0",
				"1e2",
				"18446744073709551615",
				"18446744073709551616",
				"-9223372036854775808",
				"-9223372036854775809",
				"0.1",
				"3",
			]);
			serde_json::from_str(n).unwrap()
		}
		3 | 4 => Value::String(
			rng.pick(&[
				"",
				"a",
				"connect",
				"close",
				"revalidate",
				"Unit",
				"nt",
				"Struct",
				"forbidden",
				"bad-input",
				"malformed",
				"zzz",
				"00ff",
				"0g",
				"x",
			])
			.to_string(),
		),
		5 | 6 => {
			let mut map = serde_json::Map::new();
			for _ in 0..rng.below(5) {
				map.insert(rng.pick(keys).to_string(), random_json(rng, keys, depth - 1));
			}
			Value::Object(map)
		}
		_ => Value::Array((0..rng.below(4)).map(|_| random_json(rng, keys, depth - 1)).collect()),
	}
}

const KEYS: &[&str] = &[
	"rootPath",
	"publish",
	"exp",
	"expires",
	"subscribe",
	"subs",
	"reason",
	"ratio",
	"half",
	"small",
	"big",
	"neg",
	"flag",
	"letter",
	"map",
	"keyed",
	"nested",
	"pair",
	"maybe",
	"cache",
	"type",
	"a",
	"b",
	"c",
	"d",
	"e",
	"hidden",
	"shown",
	"event",
	"auth",
	"CODE",
	"WHY",
	"code",
	"id",
	"note",
	"name",
	"Unit",
	"nt",
	"Tuple",
	"Struct",
	"Empty",
	"x",
	"rate",
	"marker",
	"legacy",
	"external",
	"value",
	"children",
	"1",
	"-1",
];

fn fuzz<T: Arb + Reflect + Serialize + DeserializeOwned + PartialEq + Debug>(seed: u64, cases: usize) {
	// Miri checks every partial write and drop guard on a sample, a hundred times slower.
	let cases = if cfg!(miri) { cases / 50 + 1 } else { cases };
	let mut rng = Rng(seed);
	for _ in 0..cases {
		let json = writes_same(&T::arb(&mut rng));
		for _ in 0..4 {
			reads_same::<T>(&mutate(&mut rng, &json));
		}
		let random = random_json(&mut rng, KEYS, 3).to_string();
		reads_same::<T>(&random);
		reads_same::<T>(&mutate(&mut rng, &random));
	}
}

#[test]
fn claims() {
	fuzz::<Claims>(1, 2000);
}

#[test]
fn enums() {
	fuzz::<Reason>(2, 500);
	fuzz::<External>(3, 1000);
	fuzz::<Event>(4, 1000);
	fuzz::<Legacy>(5, 1000);
}

#[test]
fn flatten() {
	fuzz::<Request>(6, 1000);
	fuzz::<Loose>(7, 1000);
}

#[test]
fn defaults_and_conversions() {
	fuzz::<Stats>(8, 1000);
	fuzz::<Strict>(9, 500);
	fuzz::<Key>(10, 1000);
	fuzz::<Tree>(11, 500);
}

#[test]
fn scalars() {
	fuzz::<f64>(12, 3000);
	fuzz::<f32>(13, 3000);
	fuzz::<i8>(14, 300);
	fuzz::<u64>(15, 300);
	fuzz::<String>(16, 300);
	fuzz::<Vec<Option<i64>>>(17, 300);
	fuzz::<BTreeMap<u8, String>>(18, 300);
}

#[test]
fn edge_inputs() {
	let cases = [
		"",
		" ",
		"null",
		"{}",
		"[]",
		"{\"a\":1,}",
		"[1,]",
		"[,1]",
		"{,}",
		"01",
		"-",
		"1.",
		"1e",
		"1e+",
		".5",
		"+1",
		"1E5",
		"-0",
		"-0.0",
		"1e400",
		"-1e400",
		"1e-400",
		"0e99999999999999999999",
		"\"\\ud800\"",
		"\"\\ud800\\udc00\"",
		"\"\\udc00\"",
		"\"\\u00e9\"",
		"\"\\x\"",
		"\"\u{1}\"",
		"\"a\" x",
		"1 2",
		"tru",
		"nul",
		"[1] ",
		" {\"a\" : 1 } ",
		"{\"a\":1,\"a\":2}",
	];
	for json in cases {
		reads_same::<Value2>(json);
		reads_same::<f64>(json);
		reads_same::<u8>(json);
		reads_same::<String>(json);
		reads_same::<Strict>(json);
		reads_same::<Vec<u8>>(json);
	}
	reads_same::<Strict>("[1]");
	reads_same::<Strict>("[1,2]");
	reads_same::<Strict>("[1,2,3]");
	reads_same::<Stats>("[]");
	reads_same::<Stats>("[5]");
	reads_same::<Event>(r#"{"event":2,"CODE":1,"WHY":""}"#);
	reads_same::<Event>(r#"{"event":"close","event":"close"}"#);
	reads_same::<External>(r#"{"Unit":null}"#);
	reads_same::<External>(r#"{"Tuple":[1,"a","b"]}"#);
	reads_same::<External>(r#"{"nt":1,"nt":1}"#);
	reads_same::<Reason>(r#""whatever""#);
	reads_same::<Reason>(r#"{"forbidden":null}"#);
	reads_same::<BTreeMap<i8, u8>>(r#"{"-1":1,"1.0":2}"#);
	reads_same::<BTreeMap<i8, u8>>(r#"{"-1":1,"1":2,"1":3}"#);
	reads_same::<Key>(r#"{"x":"0g","rate":0,"id":1,"pair":[1,"a"],"marker":null,"legacy":null,"external":[]}"#);
}

#[test]
fn nesting_limit() {
	let depths: &[usize] = if cfg!(miri) {
		&[128, 129]
	} else {
		&[126, 127, 128, 129, 200]
	};
	for &depth in depths {
		let json = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
		reads_same::<Value2>(&json);
		let tree = format!("{}{}", r#"{"value":1,"children":["#.repeat(depth), "]}".repeat(depth));
		reads_same::<Tree>(&tree);
	}
}

#[test]
fn hash_maps_round_trip() {
	let mut rng = Rng(19);
	for _ in 0..if cfg!(miri) { 10 } else { 300 } {
		let map: HashMap<String, Vec<u16>> = (0..rng.below(5))
			.map(|_| (String::arb(&mut rng), Arb::arb(&mut rng)))
			.collect();
		let ours: Value = serde_json::from_str(&lite_json::to_string(&map)).unwrap();
		assert_eq!(ours, serde_json::to_value(&map).unwrap());
		assert_eq!(
			lite_json::from_str::<HashMap<String, Vec<u16>>>(&lite_json::to_string(&map)).unwrap(),
			map
		);
	}
}

reflect! {
	/// Any nesting of arrays, to compare the nesting limit and syntax on their own.
	#[derive(Debug, PartialEq, Serialize, Deserialize)]
	#[serde(untagged)]
	#[reflect(untagged)]
	enum Value2 {
		Null,
		Many(Vec<Value2>),
	}
}

reflect! {
	/// Panics in its conversion, after its sibling fields own heap memory.
	#[derive(Debug, Clone)]
	#[reflect(try_from = String, into = String)]
	struct Bomb(String);

	#[derive(Debug)]
	struct Holder {
		first: String,
		list: Vec<String>,
		bomb: Bomb,
		last: String,
	}
}

impl TryFrom<String> for Bomb {
	type Error = &'static str;

	fn try_from(value: String) -> Result<Self, Self::Error> {
		match value.as_str() {
			"panic" => panic!("bomb"),
			"refuse" => Err("refused"),
			_ => Ok(Bomb(value)),
		}
	}
}

impl From<Bomb> for String {
	fn from(bomb: Bomb) -> String {
		bomb.0
	}
}

/// A failed or panicking read drops exactly the fields it filled, which Miri checks for leaks
/// and double drops.
#[test]
fn partial_reads_drop() {
	let ok = r#"{"first":"a","list":["b","c"],"bomb":"d","last":"e"}"#;
	assert_eq!(lite_json::from_str::<Holder>(ok).unwrap().last, "e");
	let refused = ok.replace("\"d\"", "\"refuse\"");
	assert!(lite_json::from_str::<Holder>(&refused).is_err());
	let panics = ok.replace("\"d\"", "\"panic\"");
	assert!(std::panic::catch_unwind(|| lite_json::from_str::<Holder>(&panics)).is_err());
	let missing = r#"{"first":"a","list":["b"],"bomb":"d"}"#;
	assert!(lite_json::from_str::<Holder>(missing).is_err());
	let bad_list = r#"{"first":"a","list":["b",1]}"#;
	assert!(lite_json::from_str::<Holder>(bad_list).is_err());
}
