//! Typed `postMessage` with transferable JavaScript objects for crates a rust2-wasm web
//! module runs, over [`rust2_web_host`] with no wasm-bindgen.
//!
//! A [`Message`] packs into a [`Value`], the plain JavaScript value it posts as, and unpacks
//! from one that arrives, failing on a value of another shape rather than guessing.
//! `#[derive(Message)]` packs a struct or enum as TypeScript would name it. An owned [`Js`] of
//! a [`Transferable`] class, such as an [`ArrayBuffer`], a `MessagePort`, or a `VideoFrame`,
//! is transferred, not copied: [`post`] consumes the message, so Rust holds no handle to
//! what the post detached, and a failed post drops it, closing an object whose class closes.
//! An object that arrived is transferred again too if its class is [`Transferable`], so a
//! [`Value`] forwards a `MessagePort` or moves an `ArrayBuffer`. Any other object a [`Value`]
//! holds, as a [`Handle::clone_of`] one or another that arrived, posts as a structured clone.
//!
//! [`post`] sends to a [`Target`]: a `MessagePort`, a `Worker`, or, inside a dedicated
//! worker, its own [`scope`]. A [`Receiver`] is a cancel-safe queue of what one receives,
//! woken on a microtask, never inside a call into the module; dropping it, or unloading the
//! module, stops listening.

// The derive names this crate by its path, as a crate depending on it does.
extern crate self as rust2_web_message;

use std::cell::Cell;
use std::ffi::c_void;
use std::marker::PhantomData;
use std::num::NonZeroU32;
use std::task::{Context, Poll, Waker};

pub use rust2_web_host::{AudioData, MessagePort, OffscreenCanvas, ReadableStream, VideoFrame, WritableStream};
use rust2_web_host::{Class, Js, JsHandle, class};
/// Implement [`Message`] for a struct or enum each of whose fields is one.
pub use rust2_web_message_derive::Message;

mod error;
mod value;

#[cfg(test)]
mod test;

pub use error::{At, Error, Unreadable};
pub use value::{BigInt, Handle, Value};

/// How deep a message may nest arrays and objects: one deeper fails to post, and one that
/// arrives deeper is [`Unreadable::Depth`], before unpacking it recurses that far.
pub const DEPTH: u32 = 256;

/// What the binding's runtime implements as `rust2-web/message@1`.
#[cfg(target_family = "wasm")]
mod host {
	use std::ffi::c_void;

	#[link(wasm_import_module = "rust2-web/message@1")]
	unsafe extern "C" {
		/// Post the value encoded in the `len` bytes at `bytes` to `target`, transferring
		/// each of the `count` handles' values at `tokens`, which stay Rust's tokens: 0, or 1
		/// with the thrown value's new token written at `error`.
		pub(crate) fn message_post(
			target: u32,
			bytes: *const u8,
			len: usize,
			tokens: *const u32,
			count: usize,
			error: *mut u32,
		) -> u32;
		/// Listen to `target`'s messages, each read as nesting `depth` deep at most: the new
		/// token of the listener, which calls `wake(data)` on a microtask once one arrives
		/// after a pending poll, until the token drops, which stops it.
		pub(crate) fn message_listen(
			target: u32,
			depth: u32,
			wake: unsafe extern "C" fn(*mut c_void),
			data: *mut c_void,
		) -> u32;
		/// 0 while none arrived; 1 with the next one's byte length and handle count written
		/// at `out`, which [`message_read`] reads next; or 2 with why it is unreadable.
		pub(crate) fn message_poll(listener: u32, out: *mut u32) -> u32;
		/// Copy the message the last poll found: its bytes to `bytes` and its handles' new
		/// tokens to `tokens`.
		pub(crate) fn message_read(listener: u32, bytes: *mut u8, tokens: *mut u32);
		/// A new token of the global scope if it is a `DedicatedWorkerGlobalScope`, else 0.
		pub(crate) fn message_scope() -> u32;
		/// A new `ArrayBuffer` of a copy of the `len` bytes at `bytes`.
		pub(crate) fn buffer_new(bytes: *const u8, len: usize) -> u32;
		/// An `ArrayBuffer`'s length, 0 once detached.
		pub(crate) fn buffer_len(buffer: u32) -> usize;
		/// Copy an `ArrayBuffer`'s bytes to `bytes`.
		pub(crate) fn buffer_read(buffer: u32, bytes: *mut u8);
	}
}

/// Off the web no runtime hands out a token, so no handle exists to call these with.
#[cfg(not(target_family = "wasm"))]
mod host {
	use std::ffi::c_void;

	fn none() -> ! {
		unreachable!("a JavaScript value exists only in a web module")
	}

	pub(crate) unsafe fn message_post(_: u32, _: *const u8, _: usize, _: *const u32, _: usize, _: *mut u32) -> u32 {
		none()
	}
	pub(crate) unsafe fn message_listen(_: u32, _: u32, _: unsafe extern "C" fn(*mut c_void), _: *mut c_void) -> u32 {
		none()
	}
	pub(crate) unsafe fn message_poll(_: u32, _: *mut u32) -> u32 {
		none()
	}
	pub(crate) unsafe fn message_read(_: u32, _: *mut u8, _: *mut u32) {
		none()
	}
	pub(crate) unsafe fn message_scope() -> u32 {
		// No web module runs here, so none runs inside a worker.
		0
	}
	pub(crate) unsafe fn buffer_new(_: *const u8, _: usize) -> u32 {
		none()
	}
	pub(crate) unsafe fn buffer_len(_: u32) -> usize {
		none()
	}
	pub(crate) unsafe fn buffer_read(_: u32, _: *mut u8) {
		none()
	}
}

/// A token the runtime handed Rust, which owns it.
fn owned(token: u32) -> NonZeroU32 {
	NonZeroU32::new(token).expect("the web runtime hands out no zero token")
}

class! {
	/// `ArrayBuffer`
	pub ArrayBuffer,
	/// `TransformStream`
	pub TransformStream,
	/// `ImageBitmap`, which the collector frees, as it has no `clone()` for a handle's.
	pub ImageBitmap,
	/// `Worker`, which [`post`] sends to and a [`Receiver`] receives from.
	pub Worker,
	/// `DedicatedWorkerGlobalScope`, the global of the worker a module runs in: see [`scope`].
	pub DedicatedWorkerGlobalScope,
}

/// A class whose objects `postMessage` transfers, as a [`Message`] holding a [`Js`] of it.
pub trait Transferable: Class {}

impl Transferable for ArrayBuffer {}
impl Transferable for MessagePort {}
impl Transferable for ReadableStream {}
impl Transferable for WritableStream {}
impl Transferable for TransformStream {}
impl Transferable for VideoFrame {}
impl Transferable for AudioData {}
impl Transferable for OffscreenCanvas {}
impl Transferable for ImageBitmap {}

/// A class whose objects [`post`] sends to and a [`Receiver`] receives from.
pub trait Target: Class {}

impl Target for MessagePort {}
impl Target for Worker {}
impl Target for DedicatedWorkerGlobalScope {}

/// What posts as a plain JavaScript value and arrives back from one.
///
/// A value of the Rust type crosses and returns exactly: integers to 32 bits and floats as
/// numbers, wider integers as `bigint`s, `None` as `null`, a `Vec` as an array but a
/// `Vec<u8>` as a `Uint8Array`, and a [`Js`] of a [`Transferable`] class as the object,
/// transferred.
pub trait Message: Sized {
	/// Whether a value packs as `null`, as `None` does: an `Option` of one would not return
	/// as it was, so `Option<Option<T>>` is a compile error.
	const NULLABLE: bool = false;

	/// The value to post.
	fn into_value(self) -> Value;

	/// The value that arrived as one of this type, or why it is none.
	fn from_value(value: Value) -> Result<Self, Error>;

	/// The value a `Vec` of these posts as: an array, unless the type packs its own, as `u8`
	/// packs a `Uint8Array`.
	#[doc(hidden)]
	fn vec_into_value(vec: Vec<Self>) -> Value {
		Value::Array(vec.into_iter().map(Message::into_value).collect())
	}

	/// The value that arrived as a `Vec` of these, as [`Self::vec_into_value`] packs it.
	#[doc(hidden)]
	fn vec_from_value(value: Value) -> Result<Vec<Self>, Error> {
		match value {
			Value::Array(items) => (items.into_iter().enumerate())
				.map(|(i, item)| Self::from_value(item).map_err(|e| Error::at(At::Index(i), e)))
				.collect(),
			_ => Err(Error::Expected("an array")),
		}
	}
}

impl Message for Value {
	const NULLABLE: bool = true;

	fn into_value(self) -> Value {
		self
	}

	fn from_value(value: Value) -> Result<Self, Error> {
		Ok(value)
	}
}

impl Message for bool {
	fn into_value(self) -> Value {
		Value::Bool(self)
	}

	fn from_value(value: Value) -> Result<Self, Error> {
		match value {
			Value::Bool(b) => Ok(b),
			_ => Err(Error::Expected("a boolean")),
		}
	}
}

impl Message for f64 {
	fn into_value(self) -> Value {
		Value::Number(self)
	}

	fn from_value(value: Value) -> Result<Self, Error> {
		match value {
			Value::Number(n) => Ok(n),
			_ => Err(Error::Expected("a number")),
		}
	}
}

impl Message for f32 {
	fn into_value(self) -> Value {
		Value::Number(self.into())
	}

	fn from_value(value: Value) -> Result<Self, Error> {
		let n = f64::from_value(value)?;
		// Every f32 is an f64, and returns as itself; NaN's payload aside, no other number does.
		match n as f32 {
			f if f64::from(f) == n || n.is_nan() => Ok(f),
			_ => Err(Error::Expected("a number an f32 holds")),
		}
	}
}

/// Integers a number holds exactly, each with any items its impl adds.
macro_rules! number {
	($($t:ty $({ $($extra:tt)* })?),*) => {$(
		impl Message for $t {
			fn into_value(self) -> Value {
				Value::Number(self.into())
			}

			fn from_value(value: Value) -> Result<Self, Error> {
				let n = f64::from_value(value)?;
				match n as $t {
					i if f64::from(i) == n => Ok(i),
					_ => Err(Error::Expected(concat!("an integer a ", stringify!($t), " holds"))),
				}
			}

			$($($extra)*)?
		}
	)*};
}

number!(
	u8 {
		fn vec_into_value(vec: Vec<Self>) -> Value {
			Value::Bytes(vec)
		}

		fn vec_from_value(value: Value) -> Result<Vec<Self>, Error> {
			match value {
				Value::Bytes(bytes) => Ok(bytes),
				_ => Err(Error::Expected("a Uint8Array")),
			}
		}
	},
	u16,
	u32,
	i8,
	i16,
	i32
);

/// Integers wider than a number holds exactly, as `bigint`s.
macro_rules! bigint {
	($($t:ty => $wide:ty, $to:ident),*) => {$(
		impl Message for $t {
			fn into_value(self) -> Value {
				Value::BigInt(BigInt::from(<$wide>::from(self)))
			}

			fn from_value(value: Value) -> Result<Self, Error> {
				match value {
					Value::BigInt(n) => n.$to().and_then(|n| <$t>::try_from(n).ok()).ok_or(Error::Expected(
						concat!("a bigint a ", stringify!($t), " holds"),
					)),
					_ => Err(Error::Expected("a bigint")),
				}
			}
		}
	)*};
}

bigint!(u64 => u128, to_u128, u128 => u128, to_u128, i64 => i128, to_i128, i128 => i128, to_i128);

impl Message for String {
	fn into_value(self) -> Value {
		Value::String(self)
	}

	fn from_value(value: Value) -> Result<Self, Error> {
		match value {
			Value::String(s) => Ok(s),
			_ => Err(Error::Expected("a string")),
		}
	}
}

impl Message for char {
	fn into_value(self) -> Value {
		Value::String(self.into())
	}

	fn from_value(value: Value) -> Result<Self, Error> {
		let s = String::from_value(value)?;
		let mut chars = s.chars();
		match (chars.next(), chars.next()) {
			(Some(c), None) => Ok(c),
			_ => Err(Error::Expected("a string of one character")),
		}
	}
}

impl<T: Message> Message for Option<T> {
	const NULLABLE: bool = true;

	fn into_value(self) -> Value {
		const { assert!(!T::NULLABLE, "an Option of a value that packs as null returns as None") };
		match self {
			Some(value) => value.into_value(),
			None => Value::Null,
		}
	}

	fn from_value(value: Value) -> Result<Self, Error> {
		const { assert!(!T::NULLABLE, "an Option of a value that packs as null returns as None") };
		match value {
			Value::Null => Ok(None),
			value => T::from_value(value).map(Some),
		}
	}
}

impl<T: Message> Message for Box<T> {
	const NULLABLE: bool = T::NULLABLE;

	fn into_value(self) -> Value {
		(*self).into_value()
	}

	fn from_value(value: Value) -> Result<Self, Error> {
		T::from_value(value).map(Box::new)
	}
}

impl<T: Message> Message for Vec<T> {
	fn into_value(self) -> Value {
		T::vec_into_value(self)
	}

	fn from_value(value: Value) -> Result<Self, Error> {
		T::vec_from_value(value)
	}
}

impl<C: Transferable> Message for Js<C> {
	fn into_value(self) -> Value {
		Value::Handle(Handle::transfer(self))
	}

	fn from_value(value: Value) -> Result<Self, Error> {
		match value {
			Value::Handle(handle) => handle.cast().map_err(|_| Error::Expected(C::NAME)),
			_ => Err(Error::Expected(C::NAME)),
		}
	}
}

/// What `#[derive(Message)]` expands to.
#[doc(hidden)]
pub mod __derive {
	use super::*;

	/// An enum's variant, tagged `name`, with its fields' value.
	pub fn tagged(name: &str, value: Value) -> Value {
		Value::Object(vec![(name.into(), value)])
	}

	/// The variant's name, and its fields' value unless it is a unit variant's bare name.
	pub fn variant(value: Value) -> Result<(String, Option<Value>), Error> {
		match value {
			Value::String(name) => Ok((name, None)),
			Value::Object(fields) if fields.len() == 1 => {
				let (name, value) = fields.into_iter().next().expect("one field");
				Ok((name, Some(value)))
			}
			_ => Err(Error::Expected("a variant's name or an object of one key")),
		}
	}

	/// A plain object's fields.
	pub fn object(value: Value) -> Result<Vec<(String, Value)>, Error> {
		match value {
			Value::Object(fields) => Ok(fields),
			_ => Err(Error::Expected("an object")),
		}
	}

	/// The field `name` of `fields`, which it takes.
	pub fn field<T: Message>(fields: &mut Vec<(String, Value)>, name: &'static str) -> Result<T, Error> {
		let at = fields
			.iter()
			.position(|(key, _)| key == name)
			.ok_or(Error::Missing(name))?;
		T::from_value(fields.swap_remove(at).1).map_err(|e| Error::at(At::Field(name), e))
	}

	/// An array's `len` items.
	pub fn array(value: Value, len: usize) -> Result<std::vec::IntoIter<Value>, Error> {
		match value {
			Value::Array(items) if items.len() == len => Ok(items.into_iter()),
			Value::Array(items) => Err(Error::Length {
				expected: len,
				found: items.len(),
			}),
			_ => Err(Error::Expected("an array")),
		}
	}

	/// The next of `items`, the `index`th.
	pub fn element<T: Message>(items: &mut std::vec::IntoIter<Value>, index: usize) -> Result<T, Error> {
		let item = items.next().expect("array checked the length");
		T::from_value(item).map_err(|e| Error::at(At::Index(index), e))
	}

	/// `null`, as a unit struct packs.
	pub fn null(value: Value) -> Result<(), Error> {
		match value {
			Value::Null => Ok(()),
			_ => Err(Error::Expected("null")),
		}
	}
}

/// Post `message` to `target`, transferring each object it holds.
///
/// It fails if the message nests deeper than [`DEPTH`], which no [`Receiver`] reads, or if
/// `postMessage` throws, as for an object it cannot transfer, such as a closed `VideoFrame`,
/// a locked stream, or an `ArrayBuffer` already detached; the message is dropped then,
/// closing each object it held whose class closes.
pub fn post<C: Target>(target: &Js<C>, message: impl Message) -> Result<(), Error> {
	let value = message.into_value();
	let mut bytes = Vec::new();
	let mut tokens = Vec::new();
	value::encode(&value, 0, &mut bytes, &mut tokens).map_err(Error::Unreadable)?;
	let mut error = 0;
	// SAFETY: the target's and each handle's token stay live across the call, which only
	// reads the bytes and tokens, and `error` outlives it.
	let threw = unsafe {
		host::message_post(
			target.as_ref().as_raw().get(),
			bytes.as_ptr(),
			bytes.len(),
			tokens.as_ptr(),
			tokens.len(),
			&mut error,
		)
	};
	if threw != 0 {
		// SAFETY: a throw hands over a new token of what was thrown.
		return Err(Error::Post(unsafe { JsHandle::from_raw(owned(error)) }));
	}
	// Each transferred object is its receiver's now, and each cloned one the sender's still.
	release(value);
	Ok(())
}

/// Drop each handle `value` holds: one posting transferred without closing its object, and
/// one it cloned as dropping it unposted does, closing a `VideoFrame` or `AudioData` whose
/// clone the receiver holds.
fn release(value: Value) {
	match value {
		Value::Handle(handle) if handle.transfers() => drop(handle.into_handle()),
		Value::Array(items) => items.into_iter().for_each(release),
		Value::Object(fields) => fields.into_iter().for_each(|(_, value)| release(value)),
		_ => {}
	}
}

/// The global scope of the dedicated worker this module runs in, or `None` outside one.
pub fn scope() -> Option<Js<DedicatedWorkerGlobalScope>> {
	// SAFETY: the import takes nothing and hands over a new token of the scope, or 0.
	let token = NonZeroU32::new(unsafe { host::message_scope() })?;
	// SAFETY: a token of the scope, an instance of `DedicatedWorkerGlobalScope`.
	Some(unsafe { Js::from_raw(token) })
}

/// The messages a [`Target`] receives, each unpacked as `M`.
///
/// It listens as it is made, so it misses none sent after, and is woken on a microtask once
/// one arrives, never inside a call into the module. A `MessagePort` starts as it listens.
/// Dropping it stops listening, dropping what arrived unread and closing each `VideoFrame`
/// and `AudioData` among it. Each receiver of one target receives every message, each
/// owning its objects, so give a target one.
pub struct Receiver<M> {
	// Dropped first, which stops the listener before its waker's box frees.
	listener: JsHandle,
	waker: Box<Cell<Option<Waker>>>,
	message: PhantomData<fn() -> M>,
}

impl<M: Message> Receiver<M> {
	/// Listen to `target`.
	pub fn new<C: Target>(target: &Js<C>) -> Self {
		let waker: Box<Cell<Option<Waker>>> = Box::default();
		let data: *const Cell<Option<Waker>> = &*waker;
		// SAFETY: the target's token stays live across the call, and `data` lives in the box
		// until the listener's token drops, after which it never wakes.
		let token =
			owned(unsafe { host::message_listen(target.as_ref().as_raw().get(), DEPTH, wake, data.cast_mut().cast()) });
		Self {
			// SAFETY: a new token of the listener, which Rust now owns.
			listener: unsafe { JsHandle::from_raw(token) },
			waker,
			message: PhantomData,
		}
	}

	/// The next message, or why it is no `M`, once one arrives.
	pub async fn recv(&mut self) -> Result<M, Error> {
		std::future::poll_fn(|cx| self.poll_recv(cx)).await
	}

	/// Poll for the next message, as [`Self::recv`] awaits.
	pub fn poll_recv(&mut self, cx: &mut Context<'_>) -> Poll<Result<M, Error>> {
		let mut out = [0u32; 2];
		// SAFETY: the listener owns its token, and `out` outlives the call.
		let state = unsafe { host::message_poll(self.listener.as_ref().as_raw().get(), out.as_mut_ptr()) };
		match state {
			0 => {
				// A message wakes only on a microtask, after this poll returns.
				let last = self.waker.take();
				self.waker.set(Some(match last {
					Some(last) if last.will_wake(cx.waker()) => last,
					_ => cx.waker().clone(),
				}));
				Poll::Pending
			}
			1 => {
				let [len, count] = out;
				let mut bytes = vec![0u8; len as usize];
				let mut tokens = vec![0u32; count as usize];
				// SAFETY: the poll said how many bytes and tokens the read writes.
				unsafe {
					host::message_read(
						self.listener.as_ref().as_raw().get(),
						bytes.as_mut_ptr(),
						tokens.as_mut_ptr(),
					)
				};
				let handles = (tokens.into_iter())
					// SAFETY: each is a new token of the message's handle, which Rust now owns.
					.map(|t| unsafe { JsHandle::from_raw(owned(t)) })
					.collect();
				Poll::Ready(M::from_value(value::decode(&bytes, handles)))
			}
			_ => Poll::Ready(Err(Error::Unreadable(Unreadable::from_code(out[0])))),
		}
	}
}

impl<M> std::fmt::Debug for Receiver<M> {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.debug_struct("Receiver").field("listener", &self.listener).finish()
	}
}

/// Wake the waker a listener's last pending poll left in `data`.
///
/// # Safety
/// `data` is the cell of a listener the runtime has not released.
unsafe extern "C" fn wake(data: *mut c_void) {
	// SAFETY: the caller's contract keeps the box alive.
	let waker = unsafe { &*data.cast::<Cell<Option<Waker>>>() };
	if let Some(waker) = waker.take() {
		waker.wake();
	}
}

/// A new `ArrayBuffer` of a copy of `bytes`.
pub fn buffer(bytes: &[u8]) -> Js<ArrayBuffer> {
	// SAFETY: the bytes stay live across the call, which copies them.
	let token = owned(unsafe { host::buffer_new(bytes.as_ptr(), bytes.len()) });
	// SAFETY: a new token of an `ArrayBuffer`.
	unsafe { Js::from_raw(token) }
}

/// A copy of `buffer`'s bytes, none once a post detached it.
pub fn bytes(buffer: &Js<ArrayBuffer>) -> Vec<u8> {
	let token = buffer.as_ref().as_raw().get();
	// SAFETY: the handle keeps the token live across both calls, and nothing runs between
	// them that could resize the buffer.
	unsafe {
		let mut bytes = vec![0u8; host::buffer_len(token)];
		// A detached buffer has no bytes to view.
		if !bytes.is_empty() {
			host::buffer_read(token, bytes.as_mut_ptr());
		}
		bytes
	}
}
