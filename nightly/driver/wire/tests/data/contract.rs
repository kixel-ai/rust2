use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Header<T> {
	pub first_record: T,
	#[serde(default, skip_serializing_if = "Option::is_none", alias = "old")]
	pub start: Option<u64>,
	pub end: Option<u64>,
	#[serde(flatten)]
	pub extra: Extra,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Extra {
	pub offset: u64,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data", rename_all = "lowercase")]
pub enum Op {
	Push(Header<u32>),
	Pop(u64),
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum Either {
	Text(String),
	Number(u32),
}

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub struct Id(pub u64);

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Algorithm {
	HS256,
	EdDSA,
}

#[derive(Deserialize)]
pub enum Input {
	A,
}

#[derive(Deserialize)]
#[serde(tag = "kind", content = "data", deny_unknown_fields)]
pub enum StrictInput {
	A,
}

#[derive(Serialize)]
pub enum Output {
	A,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(try_from = "u64", into = "Bits")]
pub struct Rate(pub u64);
type Bits = u64;

impl TryFrom<Bits> for Rate {
	type Error = &'static str;
	fn try_from(value: Bits) -> Result<Self, Self::Error> {
		if (1..1 << 53).contains(&value) {
			Ok(Self(value))
		} else {
			Err("invalid rate")
		}
	}
}
impl From<Rate> for Bits {
	fn from(rate: Rate) -> Self {
		rate.0
	}
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
pub enum Event {
	Start {
		stream_id: u16,
	},
	#[serde(other)]
	Unknown,
}

#[derive(Serialize, Deserialize)]
pub struct Signed(pub i16);

#[derive(Deserialize)]
pub struct Pair(pub u32, #[serde(default)] pub u32);

#[derive(Serialize, Deserialize)]
pub struct Digest {
	#[serde(with = "hex")]
	pub bytes: [u8; 16],
}

#[derive(Deserialize)]
#[serde(tag = "kind")]
pub struct TaggedStruct {
	pub id: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", content = "data")]
pub enum Adjacent {
	A,
	#[serde(other)]
	Other,
}

#[derive(Deserialize)]
pub struct OpenMap {
	#[serde(flatten)]
	pub rest: std::collections::BTreeMap<String, String>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(from = "Bits", into = "Bits")]
pub struct Count(pub u64);

impl From<Bits> for Count {
	fn from(value: Bits) -> Self {
		Self(value)
	}
}
impl From<Count> for Bits {
	fn from(count: Count) -> Self {
		count.0
	}
}

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub struct Positive(pub std::num::NonZeroU64);

#[derive(Deserialize)]
pub struct Request<T> {
	pub limit: T,
}

#[derive(Deserialize)]
#[serde(from = "Option<u64>")]
pub struct Limit(pub Option<u64>);

impl From<Option<u64>> for Limit {
	fn from(value: Option<u64>) -> Self {
		Self(value)
	}
}

#[derive(Deserialize)]
#[serde(try_from = "Option<u64>")]
pub struct CheckedLimit(pub Option<u64>);

impl TryFrom<Option<u64>> for CheckedLimit {
	type Error = &'static str;

	fn try_from(value: Option<u64>) -> Result<Self, Self::Error> {
		match value {
			Some(0) => Err("zero limit"),
			_ => Ok(Self(value)),
		}
	}
}

#[derive(Deserialize)]
pub struct PlainLimit(pub Option<u64>);

pub mod r#type {
	use serde_with::{base64::Base64, hex::Hex, serde_as};

	#[serde_as]
	#[derive(serde::Serialize, serde::Deserialize)]
	pub struct Encodings {
		#[serde_as(as = "Hex")]
		pub hex: Vec<u8>,
		#[serde_as(as = "Base64")]
		pub base64: Vec<u8>,
	}
}

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub struct TransparentDigest(#[serde(with = "hex")] pub [u8; 16]);

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Webhook {
	Custom(serde_json::Value),
	Extra {
		#[serde(flatten)]
		fields: serde_json::Map<String, serde_json::Value>,
	},
}

#[derive(Serialize, Deserialize)]
pub struct Token {
	pub token: String,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum Login<T> {
	Token(T),
	Password { password: String },
}

#[derive(Serialize, Deserialize)]
pub struct Session<T> {
	pub user: String,
	#[serde(flatten)]
	pub credentials: Option<T>,
}

#[derive(Serialize, Deserialize)]
pub struct LoginRequest(pub Login<Token>);

#[derive(Serialize, Deserialize)]
pub struct SessionRequest(pub Session<Token>);

#[derive(Serialize, Deserialize)]
pub struct Presence {
	#[serde(default, deserialize_with = "some", skip_serializing_if = "Option::is_none")]
	pub value: Option<u8>,
	#[serde(default, skip_serializing)]
	pub metadata: Option<serde::de::IgnoredAny>,
}

fn some<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
	T::deserialize(d).map(Some)
}

pub struct MapReader<T>(pub T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for MapReader<T> {
	fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
		struct Forward<U>(std::marker::PhantomData<U>);

		impl<'de, U: Deserialize<'de>> serde::de::Visitor<'de> for Forward<U> {
			type Value = MapReader<U>;

			fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
				f.write_str("a map")
			}

			fn visit_map<A: serde::de::MapAccess<'de>>(self, m: A) -> Result<Self::Value, A::Error> {
				U::deserialize(serde::de::value::MapAccessDeserializer::new(m)).map(MapReader)
			}
		}
		d.deserialize_map(Forward(std::marker::PhantomData))
	}
}

pub struct Delegated<T> {
	pub payload: T,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Delegated")]
struct Mirror<T> {
	#[serde(rename(serialize = "reply", deserialize = "request"))]
	payload: T,
}

impl<T: Serialize> Serialize for Delegated<T> {
	fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
		Mirror::serialize(self, s)
	}
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Delegated<T> {
	fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
		Mirror::deserialize(d)
	}
}
