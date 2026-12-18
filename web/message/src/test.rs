use std::fmt::Debug;

use super::*;

/// The value as JSON would show it, `bigint`s suffixed `n`, so a test can name its shape.
fn show(value: &Value) -> String {
	match value {
		Value::Undefined => "undefined".into(),
		Value::Null => "null".into(),
		Value::Bool(b) => b.to_string(),
		Value::Number(n) => n.to_string(),
		Value::BigInt(n) => format!("{}{}n", if n.is_negative() { "-" } else { "" }, n.magnitude()),
		Value::String(s) => format!("{s:?}"),
		Value::Bytes(b) => format!("Uint8Array{b:?}").replace(' ', ""),
		Value::Array(items) => format!("[{}]", items.iter().map(show).collect::<Vec<_>>().join(",")),
		Value::Object(fields) => format!(
			"{{{}}}",
			(fields.iter())
				.map(|(k, v)| format!("{k:?}:{}", show(v)))
				.collect::<Vec<_>>()
				.join(",")
		),
		Value::Handle(_) => "handle".into(),
	}
}

/// `value` through the bytes `host.ts` reads and writes, as a value with no handles.
fn crossed(value: Value) -> Value {
	let mut bytes = Vec::new();
	let mut tokens = Vec::new();
	value::encode(&value, 0, &mut bytes, &mut tokens).unwrap();
	assert!(tokens.is_empty());
	value::decode(&bytes, Vec::new())
}

/// That `message` packs as `shape`, and returns as itself through the bytes.
#[track_caller]
fn round<T: Message + Clone + PartialEq + Debug>(message: T, shape: &str) {
	let value = message.clone().into_value();
	assert_eq!(show(&value), shape);
	assert_eq!(T::from_value(crossed(value)).unwrap(), message);
}

/// That `value` is no `T`, for the reason `error` shows.
#[track_caller]
fn refused<T: Message + Debug>(value: Value, error: &str) {
	assert_eq!(T::from_value(value).unwrap_err().to_string(), error);
}

#[derive(Message, Clone, Debug, PartialEq)]
struct Config {
	width: u32,
	height: u32,
	r#type: String,
}

#[derive(Message, Clone, Debug, PartialEq)]
struct Pair(u8, Option<String>);

#[derive(Message, Clone, Debug, PartialEq)]
struct Wrapped(Config);

#[derive(Message, Clone, Debug, PartialEq)]
struct Unit;

#[derive(Message, Clone, Debug, PartialEq)]
enum Command {
	Connect { url: String },
	Config(Config),
	Close,
	Dimensions(u32, u64),
}

#[derive(Message, Clone, Debug, PartialEq)]
struct Maybe(Option<u8>);

#[derive(Message, Clone, Debug, PartialEq)]
struct Generic<T> {
	items: Vec<T>,
}

#[test]
fn primitives_return_exactly() {
	round(true, "true");
	round(u8::MAX, "255");
	round(i8::MIN, "-128");
	round(u32::MAX, "4294967295");
	round(i32::MIN, "-2147483648");
	round(u64::MAX, "18446744073709551615n");
	round(i64::MIN, "-9223372036854775808n");
	round(u128::MAX, "340282366920938463463374607431768211455n");
	round(i128::MIN, "-170141183460469231731687303715884105728n");
	round(0.1f32, &f64::from(0.1f32).to_string());
	round(f64::MIN_POSITIVE, &f64::MIN_POSITIVE.to_string());
	round(String::from("héllo"), "\"héllo\"");
	round('😀', "\"😀\"");
	round(Some(3u8), "3");
	round(None::<u8>, "null");
	round(vec![1i16, -2], "[1,-2]");
	round(vec![0u8, 255], "Uint8Array[0,255]");
	round(Vec::<u8>::new(), "Uint8Array[]");
	round(vec![vec![1u8]], "[Uint8Array[1]]");
	round(Box::new(7u16), "7");
	assert!(f32::from_value(crossed(f32::NAN.into_value())).unwrap().is_nan());
}

#[test]
fn values_outside_the_type_are_refused() {
	refused::<u8>(Value::Number(256.0), "expected an integer a u8 holds");
	refused::<i32>(Value::Number(1.5), "expected an integer a i32 holds");
	refused::<u32>(Value::Number(-1.0), "expected an integer a u32 holds");
	refused::<u32>(Value::Number(f64::NAN), "expected an integer a u32 holds");
	refused::<f32>(Value::Number(0.1), "expected a number an f32 holds");
	refused::<u64>(Value::Number(1.0), "expected a bigint");
	refused::<u64>(Value::BigInt(BigInt::new(true, 1)), "expected a bigint a u64 holds");
	refused::<i64>(
		Value::BigInt(BigInt::from(u128::from(u64::MAX))),
		"expected a bigint a i64 holds",
	);
	refused::<i128>(
		Value::BigInt(BigInt::new(true, 1 << 127 | 1)),
		"expected a bigint a i128 holds",
	);
	refused::<char>(Value::String("ab".into()), "expected a string of one character");
	refused::<Option<u8>>(Value::Undefined, "expected a number");
	refused::<Vec<u16>>(
		Value::Array(vec![Value::Number(1.0), Value::Bool(true)]),
		"at [1]: expected a number",
	);
	// Bytes are a `Uint8Array`, never an array of numbers, and only bytes are one.
	refused::<Vec<u8>>(Value::Array(vec![Value::Number(1.0)]), "expected a Uint8Array");
	refused::<Vec<u16>>(Value::Bytes(vec![1]), "expected an array");
	// Zero has one sign.
	assert!(!BigInt::new(true, 0).is_negative());
	assert_eq!(BigInt::from(i128::MIN).to_i128(), Some(i128::MIN));
}

#[test]
fn derived_messages_pack_as_typescript_names_them() {
	let config = Config {
		width: 1,
		height: 2,
		r#type: "a".into(),
	};
	round(config.clone(), r#"{"width":1,"height":2,"type":"a"}"#);
	round(Pair(1, Some("b".into())), r#"[1,"b"]"#);
	round(Pair(1, None), "[1,null]");
	round(Wrapped(config.clone()), r#"{"width":1,"height":2,"type":"a"}"#);
	round(Unit, "null");
	round(Command::Close, r#""Close""#);
	round(Command::Connect { url: "u".into() }, r#"{"Connect":{"url":"u"}}"#);
	round(
		Command::Config(config),
		r#"{"Config":{"width":1,"height":2,"type":"a"}}"#,
	);
	round(Command::Dimensions(1, 2), r#"{"Dimensions":[1,2n]}"#);
	round(Generic { items: vec![1u16, 2] }, r#"{"items":[1,2]}"#);
	round(Generic { items: vec![1u8, 2] }, r#"{"items":Uint8Array[1,2]}"#);
}

#[test]
fn what_packs_as_null_is_nullable() {
	// An `Option` of each of these is a compile error, as `Some` of it would return as `None`.
	const {
		assert!(Unit::NULLABLE && Maybe::NULLABLE && <Option<u8>>::NULLABLE && <Box<Unit>>::NULLABLE);
		assert!(!Config::NULLABLE && !Wrapped::NULLABLE && !Pair::NULLABLE && !Command::NULLABLE);
	}
	round(Maybe(None), "null");
}

#[test]
fn derived_messages_refuse_other_shapes() {
	let object = |fields: Vec<(&str, Value)>| Value::Object(fields.into_iter().map(|(k, v)| (k.into(), v)).collect());
	refused::<Config>(
		object(vec![("width", Value::Number(1.0)), ("type", Value::String("a".into()))]),
		"missing field `height`",
	);
	refused::<Config>(
		object(vec![
			("width", Value::Number(1.0)),
			("height", Value::String("2".into())),
			("type", Value::String("a".into())),
		]),
		"at `height`: expected a number",
	);
	// A key the struct lacks is another sender's, which unpacking leaves.
	let extra = object(vec![
		("width", Value::Number(1.0)),
		("height", Value::Number(2.0)),
		("type", Value::String("a".into())),
		("depth", Value::Number(3.0)),
	]);
	assert_eq!(Config::from_value(extra).unwrap().height, 2);
	refused::<Pair>(Value::Array(vec![Value::Number(1.0)]), "expected 2 elements, found 1");
	refused::<Unit>(Value::Undefined, "expected null");
	refused::<Command>(Value::String("Open".into()), "no variant `Open` of this form");
	// A unit variant is its bare name, and a variant with fields never is.
	refused::<Command>(object(vec![("Close", Value::Null)]), "no variant `Close` of this form");
	refused::<Command>(Value::String("Connect".into()), "no variant `Connect` of this form");
	refused::<Command>(
		object(vec![("Connect", object(vec![]))]),
		"in `Connect`: missing field `url`",
	);
	refused::<Command>(
		object(vec![("Close", Value::Null), ("Connect", Value::Null)]),
		"expected a variant's name or an object of one key",
	);
}

#[test]
fn values_cross_the_host_encoding() {
	let value = Value::Object(vec![
		("u".into(), Value::Undefined),
		("n".into(), Value::Number(-0.0)),
		("b".into(), Value::BigInt(BigInt::new(true, 5))),
		(
			"a".into(),
			Value::Array(vec![Value::Null, Value::Bool(false), Value::Array(vec![])]),
		),
		("".into(), Value::String(String::new())),
		("y".into(), Value::Bytes(vec![0, 255])),
		("e".into(), Value::Bytes(Vec::new())),
	]);
	let shown = show(&value);
	let crossed = crossed(value);
	assert_eq!(show(&crossed), shown);
	let Value::Object(fields) = crossed else { panic!() };
	let Value::Number(n) = fields[1].1 else { panic!() };
	assert!(n.is_sign_negative());
}

#[test]
fn values_nest_as_deep_as_a_receiver_reads() {
	let nested = |depth| (0..depth).fold(Value::Null, |inside, _| Value::Array(vec![inside]));
	let encode = |value: &Value| value::encode(value, 0, &mut Vec::new(), &mut Vec::new());
	assert_eq!(encode(&nested(DEPTH)), Ok(()));
	assert_eq!(encode(&nested(DEPTH + 1)), Err(Unreadable::Depth));
	// What is no array or object nests nothing.
	assert_eq!(
		encode(&Value::Array(vec![nested(DEPTH - 1), Value::Bytes(vec![1])])),
		Ok(())
	);
}

#[test]
fn classes_are_named_as_their_constructors() {
	assert_eq!(ArrayBuffer::NAME, "ArrayBuffer");
	assert_eq!(Worker::NAME, "Worker");
	assert_eq!(DedicatedWorkerGlobalScope::NAME, "DedicatedWorkerGlobalScope");
	const { assert!(!ImageBitmap::CLOSE) };
	// Outside a web module no worker runs one.
	assert!(scope().is_none());
}
