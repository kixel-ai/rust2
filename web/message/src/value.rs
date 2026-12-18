//! A message as the plain JavaScript value it posts as, and the bytes it crosses the host as.

use std::fmt;
use std::num::NonZeroU32;

use rust2_web_host::{AudioData, Class, Js, JsHandle, JsRef, VideoFrame};

use crate::{DEPTH, Transferable, Unreadable};

/// A structured-cloneable JavaScript value: primitives, `Uint8Array`s, arrays, and plain
/// objects by value, and any other object by handle, which posting transfers or clones.
#[derive(Debug)]
pub enum Value {
	/// `undefined`, as a missing field or an array's hole reads.
	Undefined,
	/// `null`
	Null,
	/// A boolean.
	Bool(bool),
	/// A number.
	Number(f64),
	/// A `bigint`.
	BigInt(BigInt),
	/// A string, which crosses only as well-formed UTF-16.
	String(String),
	/// A `Uint8Array`'s bytes, which posting copies into a new one, transferring its buffer.
	Bytes(Vec<u8>),
	/// An array.
	Array(Vec<Value>),
	/// A plain object's own enumerable string keys and values, in order.
	Object(Vec<(String, Value)>),
	/// Any other object, such as an `ArrayBuffer` or a `MessagePort`.
	Handle(Handle),
}

/// A `bigint` within what `u128` and `i128` hold: magnitude below 2^128, either sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BigInt {
	negative: bool,
	magnitude: u128,
}

impl BigInt {
	/// The `bigint` of `magnitude`, negated if `negative`.
	pub fn new(negative: bool, magnitude: u128) -> Self {
		// `-0n` is `0n`, so zero has one form.
		Self {
			negative: negative && magnitude != 0,
			magnitude,
		}
	}

	/// Whether it is below zero.
	pub fn is_negative(self) -> bool {
		self.negative
	}

	/// Its absolute value.
	pub fn magnitude(self) -> u128 {
		self.magnitude
	}

	/// It as a `u128`, if it is one.
	pub fn to_u128(self) -> Option<u128> {
		(!self.negative).then_some(self.magnitude)
	}

	/// It as an `i128`, if it is one.
	pub fn to_i128(self) -> Option<i128> {
		match self.negative {
			false => i128::try_from(self.magnitude).ok(),
			true => 0i128.checked_sub_unsigned(self.magnitude),
		}
	}
}

impl From<u128> for BigInt {
	fn from(value: u128) -> Self {
		Self::new(false, value)
	}
}

impl From<i128> for BigInt {
	fn from(value: i128) -> Self {
		Self::new(value < 0, value.unsigned_abs())
	}
}

/// A JavaScript object a [`Value`] holds by handle, which posting transfers, after which it
/// is the receiver's, or clones. Dropping it unposted, or after a post cloned it, closes an
/// object whose class closes: the [`Js`] it was made of, or a `VideoFrame` or `AudioData`
/// that arrived.
pub struct Handle {
	held: Box<dyn Held>,
	transfer: bool,
}

/// What a [`Handle`] holds: a [`Js`] of some class, or an object that arrived.
trait Held: Send + Sync {
	/// The object, while this lives.
	fn js(&self) -> JsRef<'_>;
	/// The object, never closed: posting it handed it to its receiver.
	fn release(self: Box<Self>) -> JsHandle;
}

impl<C: Class> Held for Js<C> {
	fn js(&self) -> JsRef<'_> {
		self.as_ref()
	}

	fn release(self: Box<Self>) -> JsHandle {
		(*self).into_handle()
	}
}

/// An object that arrived, which dropping closes if it is a `VideoFrame` or `AudioData`, as
/// dropping the [`Js`] it would unpack as does.
struct Arrived(Option<JsHandle>);

impl Held for Arrived {
	fn js(&self) -> JsRef<'_> {
		self.0
			.as_ref()
			.expect("an arrived object is held until released")
			.as_ref()
	}

	fn release(mut self: Box<Self>) -> JsHandle {
		self.0.take().expect("an arrived object is released once")
	}
}

impl Drop for Arrived {
	fn drop(&mut self) {
		if let Some(handle) = self.0.take() {
			match handle.cast::<VideoFrame>() {
				Ok(frame) => drop(frame),
				Err(handle) => drop(handle.cast::<AudioData>()),
			}
		}
	}
}

impl Handle {
	/// Hold `js`, which posting transfers.
	pub fn transfer<C: Transferable>(js: Js<C>) -> Self {
		Self {
			held: Box::new(js),
			transfer: true,
		}
	}

	/// Hold `js`, which posting clones, as for a `Blob` or a `Uint8Array`, leaving Rust none.
	pub fn clone_of<C: Class>(js: Js<C>) -> Self {
		Self {
			held: Box::new(js),
			transfer: false,
		}
	}

	/// An object that arrived, which posting again transfers if `transfer`, as `host.ts`
	/// says of an instance of a [`Transferable`] class, or else clones.
	pub(crate) fn arrived(handle: JsHandle, transfer: bool) -> Self {
		Self {
			held: Box::new(Arrived(Some(handle))),
			transfer,
		}
	}

	/// Whether posting transfers it rather than cloning it.
	pub fn transfers(&self) -> bool {
		self.transfer
	}

	/// The object, as a handle of any type, which never closes it.
	pub fn into_handle(self) -> JsHandle {
		self.held.release()
	}

	/// The object as one of `C`, or itself if it is no instance of it.
	pub fn cast<C: Class>(self) -> Result<Js<C>, Self> {
		if !self.held.js().is::<C>() {
			return Err(self);
		}
		// SAFETY: the released token is this one's own, of an instance of `C`.
		Ok(unsafe { Js::from_raw(self.into_handle().into_raw()) })
	}

	/// The token, valid while this lives.
	pub(crate) fn token(&self) -> NonZeroU32 {
		self.held.js().as_raw()
	}
}

impl fmt::Debug for Handle {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("Handle")
			.field("token", &self.token())
			.field("transfer", &self.transfer)
			.finish()
	}
}

/// What a byte of the encoding says the value is. `host.ts` writes and reads the same
/// bytes: each value is its tag, then a number's f64, a `bigint`'s sign byte and u128
/// magnitude, a string's u32 length and UTF-8, a `Uint8Array`'s u32 length and bytes, an
/// array's u32 count and items, or an
/// object's u32 count and each key, as a string's, then its value, all little-endian. A
/// handle is the next of the message's handles, in the order the encoding reaches them,
/// which posting transfers, or as `Clone`, clones: an arriving object is a `Handle` if its
/// class is [`Transferable`], and a `Clone` otherwise.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tag {
	Undefined = 0,
	Null = 1,
	False = 2,
	True = 3,
	Number = 4,
	BigInt = 5,
	String = 6,
	Array = 7,
	Object = 8,
	Handle = 9,
	Clone = 10,
	Bytes = 11,
}

impl Tag {
	const ALL: [Self; 12] = [
		Self::Undefined,
		Self::Null,
		Self::False,
		Self::True,
		Self::Number,
		Self::BigInt,
		Self::String,
		Self::Array,
		Self::Object,
		Self::Handle,
		Self::Clone,
		Self::Bytes,
	];
}

/// `value`'s bytes, after `bytes`, and its handles' tokens, after `tokens`, in order, or
/// [`Unreadable::Depth`] if it nests deeper than any receiver reads, `level` arrays and
/// objects inside a message.
pub(crate) fn encode(value: &Value, level: u32, bytes: &mut Vec<u8>, tokens: &mut Vec<u32>) -> Result<(), Unreadable> {
	if matches!(value, Value::Array(_) | Value::Object(_)) && level == DEPTH {
		return Err(Unreadable::Depth);
	}
	match value {
		Value::Undefined => bytes.push(Tag::Undefined as u8),
		Value::Null => bytes.push(Tag::Null as u8),
		Value::Bool(false) => bytes.push(Tag::False as u8),
		Value::Bool(true) => bytes.push(Tag::True as u8),
		Value::Number(n) => {
			bytes.push(Tag::Number as u8);
			bytes.extend_from_slice(&n.to_le_bytes());
		}
		Value::BigInt(n) => {
			bytes.push(Tag::BigInt as u8);
			bytes.push(n.negative as u8);
			bytes.extend_from_slice(&n.magnitude.to_le_bytes());
		}
		Value::String(s) => {
			bytes.push(Tag::String as u8);
			text(s, bytes);
		}
		Value::Bytes(b) => {
			bytes.push(Tag::Bytes as u8);
			bytes.extend_from_slice(&count(b.len()).to_le_bytes());
			bytes.extend_from_slice(b);
		}
		Value::Array(items) => {
			bytes.push(Tag::Array as u8);
			bytes.extend_from_slice(&count(items.len()).to_le_bytes());
			for item in items {
				encode(item, level + 1, bytes, tokens)?;
			}
		}
		Value::Object(fields) => {
			bytes.push(Tag::Object as u8);
			bytes.extend_from_slice(&count(fields.len()).to_le_bytes());
			for (key, value) in fields {
				text(key, bytes);
				encode(value, level + 1, bytes, tokens)?;
			}
		}
		Value::Handle(handle) => {
			bytes.push(if handle.transfers() { Tag::Handle } else { Tag::Clone } as u8);
			tokens.push(handle.token().get());
		}
	}
	Ok(())
}

/// A length as the encoding's u32: every length a wasm32 module holds is one.
fn count(len: usize) -> u32 {
	u32::try_from(len).expect("a wasm32 length fits a u32")
}

/// Write a string's length and UTF-8.
fn text(s: &str, bytes: &mut Vec<u8>) {
	bytes.extend_from_slice(&count(s.len()).to_le_bytes());
	bytes.extend_from_slice(s.as_bytes());
}

/// The value `host.ts` encoded in `bytes`, its handles taken from `handles` in order.
///
/// # Panics
/// `bytes` is no whole encoding of one value, or its handles are not `handles`: a bug in
/// `host.ts`, which encodes them.
pub(crate) fn decode(bytes: &[u8], handles: Vec<JsHandle>) -> Value {
	let mut reader = Reader {
		bytes,
		handles: handles.into_iter(),
	};
	let value = reader.value();
	assert!(
		reader.bytes.is_empty() && reader.handles.len() == 0,
		"host.ts encoded more than one value"
	);
	value
}

/// Where [`decode`] has read to.
struct Reader<'a> {
	bytes: &'a [u8],
	handles: std::vec::IntoIter<JsHandle>,
}

impl Reader<'_> {
	fn take<const N: usize>(&mut self) -> [u8; N] {
		let (head, rest) = self.bytes.split_first_chunk().expect("host.ts encoded a whole value");
		self.bytes = rest;
		*head
	}

	fn len(&mut self) -> usize {
		u32::from_le_bytes(self.take()) as usize
	}

	fn run(&mut self) -> Vec<u8> {
		let len = self.len();
		assert!(len <= self.bytes.len(), "host.ts encoded a whole run of bytes");
		let (head, rest) = self.bytes.split_at(len);
		self.bytes = rest;
		head.to_vec()
	}

	fn text(&mut self) -> String {
		String::from_utf8(self.run()).expect("host.ts encodes strings as UTF-8")
	}

	fn handle(&mut self) -> JsHandle {
		self.handles.next().expect("host.ts sent each handle")
	}

	fn value(&mut self) -> Value {
		let [tag] = self.take();
		let tag = *Tag::ALL.get(tag as usize).expect("host.ts encodes a known tag");
		match tag {
			Tag::Undefined => Value::Undefined,
			Tag::Null => Value::Null,
			Tag::False => Value::Bool(false),
			Tag::True => Value::Bool(true),
			Tag::Number => Value::Number(f64::from_le_bytes(self.take())),
			Tag::BigInt => {
				let [negative] = self.take();
				Value::BigInt(BigInt::new(negative != 0, u128::from_le_bytes(self.take())))
			}
			Tag::String => Value::String(self.text()),
			Tag::Bytes => Value::Bytes(self.run()),
			Tag::Array => {
				let len = self.len();
				// Each item takes a byte at least, which bounds what a count may reserve.
				let mut items = Vec::with_capacity(len.min(self.bytes.len()));
				for _ in 0..len {
					items.push(self.value());
				}
				Value::Array(items)
			}
			Tag::Object => {
				let len = self.len();
				let mut fields = Vec::with_capacity(len.min(self.bytes.len()));
				for _ in 0..len {
					let key = self.text();
					fields.push((key, self.value()));
				}
				Value::Object(fields)
			}
			Tag::Handle => Value::Handle(Handle::arrived(self.handle(), true)),
			Tag::Clone => Value::Handle(Handle::arrived(self.handle(), false)),
		}
	}
}
