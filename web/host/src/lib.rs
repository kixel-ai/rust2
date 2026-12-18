//! Typed JavaScript objects and promises for crates a rust2-wasm web module runs.
//!
//! A web module is a `wasm32-wasip1` build of a crate rust2-ffi exported, which its
//! generated binding loads with no wasm-bindgen: what Rust holds of JavaScript is a token of
//! the binding's runtime, which keeps the value until Rust drops its handle. A crate
//! reaching a browser API declares it as a typed import of a host module, such as
//! `#[link(wasm_import_module = "rust2-web/handle@1")]`, taking and returning [`JsRef`] and
//! [`JsHandle`] by token, which the runtime implements with the Web API. The export refuses
//! an import no host module implements at the call reaching it, and its binding carries
//! only the host modules the module reaches.
//!
//! [`Js`] is an object of one [`Class`], which a `pub` function takes or returns as that
//! class in TypeScript, checked by `instanceof` as it crosses in. [`JsPromise`] awaits a
//! promise as a cancel-safe future: its wakes come on a microtask, never inside a call, and
//! dropping it before it settles unsubscribes, cancelling a `std.Call` once its last watch drops.

use std::cell::Cell;
use std::ffi::c_void;
use std::fmt;
use std::future::Future;
use std::marker::PhantomData;
use std::num::NonZeroU32;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

#[cfg(test)]
mod test;

/// What the binding's runtime implements, by host module, each versioned apart so a crate
/// built against another version's ABI is refused at export rather than misread.
#[cfg(target_family = "wasm")]
mod host {
	use std::ffi::c_void;

	#[link(wasm_import_module = "rust2-web/handle@1")]
	unsafe extern "C" {
		/// A new token of the value `token` holds.
		pub(crate) fn handle_clone(token: u32) -> u32;
		/// A new token of a clone the value's own `clone()` makes, for a [`super::Class`]
		/// that closes.
		pub(crate) fn handle_clone_object(token: u32) -> u32;
		/// Release `token`.
		pub(crate) fn handle_drop(token: u32);
		/// Call the value's `close()`, then release `token`.
		pub(crate) fn handle_close(token: u32);
		/// Call the value's `close()` if the module unloads while Rust still holds `token`,
		/// as dropping a [`super::Js`] of a [`super::Class`] that closes would have.
		pub(crate) fn handle_close_on_unload(token: u32);
		/// Whether the value is an instance of the global constructor named by the UTF-8 at
		/// `name`, 1 or 0.
		pub(crate) fn handle_is(token: u32, name: *const u8, len: usize) -> u32;
	}

	#[link(wasm_import_module = "rust2-web/promise@1")]
	unsafe extern "C" {
		/// Subscribe to the promise `token` holds, releasing it: the new token of its watch,
		/// which calls `wake(data)` on a microtask once it settles.
		pub(crate) fn promise_watch(token: u32, wake: unsafe extern "C" fn(*mut c_void), data: *mut c_void) -> u32;
		/// 0 while pending; else 1 fulfilled or 2 rejected, with the value's or reason's new
		/// token written at `out` and the watch released.
		pub(crate) fn promise_poll(token: u32, out: *mut u32) -> u32;
		/// Release a pending watch, which never wakes after, cancelling a `std.Call` it was
		/// the module's last watch of.
		pub(crate) fn promise_cancel(token: u32);
	}
}

/// Off the web no runtime hands out a token, so no handle exists to call these with: they
/// only let a crate holding handles build and link for every target, its web module aside.
#[cfg(not(target_family = "wasm"))]
mod host {
	use std::ffi::c_void;

	fn none() -> ! {
		unreachable!("a JavaScript value exists only in a web module")
	}

	pub(crate) unsafe fn handle_clone(_: u32) -> u32 {
		none()
	}
	pub(crate) unsafe fn handle_clone_object(_: u32) -> u32 {
		none()
	}
	pub(crate) unsafe fn handle_drop(_: u32) {
		none()
	}
	pub(crate) unsafe fn handle_close(_: u32) {
		none()
	}
	pub(crate) unsafe fn handle_close_on_unload(_: u32) {
		none()
	}
	pub(crate) unsafe fn handle_is(_: u32, _: *const u8, _: usize) -> u32 {
		none()
	}
	pub(crate) unsafe fn promise_watch(_: u32, _: unsafe extern "C" fn(*mut c_void), _: *mut c_void) -> u32 {
		none()
	}
	pub(crate) unsafe fn promise_poll(_: u32, _: *mut u32) -> u32 {
		none()
	}
	pub(crate) unsafe fn promise_cancel(_: u32) {
		none()
	}
}

/// A token the runtime handed Rust, which owns it.
fn owned(token: u32) -> NonZeroU32 {
	NonZeroU32::new(token).expect("the web runtime hands out no zero token")
}

/// A JavaScript class, by its global constructor: what [`Js`] holds an instance of.
pub trait Class: 'static {
	/// The constructor's name on `globalThis`, which `instanceof` checks a value against and
	/// TypeScript names the type by.
	const NAME: &'static str;
	/// Whether an object holds what the garbage collector frees late, such as a
	/// `VideoFrame`'s media memory: dropping a [`Js`] of it calls its `close()`, as the
	/// module unloading while Rust holds one does, and cloning one calls its `clone()`, so
	/// each handle owns an object of its own.
	const CLOSE: bool = false;
}

/// Declare marker types of JavaScript classes, each named as its global constructor.
///
/// ```
/// rust2_web_host::class! {
///     /// `ReadableStreamDefaultReader`
///     pub ReadableStreamDefaultReader,
/// }
/// ```
#[macro_export]
macro_rules! class {
	($($(#[$attr:meta])* $vis:vis $name:ident),+ $(,)?) => {$(
		$(#[$attr])*
		$vis enum $name {}

		impl $crate::Class for $name {
			const NAME: &'static str = ::core::stringify!($name);
		}
	)+};
}

class! {
	/// `Promise`, which [`JsPromise`] awaits.
	pub Promise,
	/// `ReadableStream`
	pub ReadableStream,
	/// `WritableStream`
	pub WritableStream,
	/// `OffscreenCanvas`
	pub OffscreenCanvas,
	/// `MessagePort`
	pub MessagePort,
	/// `WebTransport`
	pub WebTransport,
}

/// `VideoFrame`, closed as its handle drops.
pub enum VideoFrame {}

impl Class for VideoFrame {
	const NAME: &'static str = "VideoFrame";
	const CLOSE: bool = true;
}

/// `AudioData`, closed as its handle drops.
pub enum AudioData {}

impl Class for AudioData {
	const NAME: &'static str = "AudioData";
	const CLOSE: bool = true;
}

/// An owned JavaScript value of any type, which the runtime holds for Rust until this drops.
///
/// It is `Send` and `Sync`, as the web module runs Rust on JavaScript's one thread, and as
/// an `extern "C"` import's parameter or return it is the token, `Option<JsHandle>`'s `0`
/// being `None`.
#[repr(transparent)]
pub struct JsHandle {
	token: NonZeroU32,
}

impl JsHandle {
	/// Take ownership of a token a host import handed Rust.
	///
	/// # Safety
	/// `token` is a live token of the loaded module's runtime, which nothing else owns.
	pub unsafe fn from_raw(token: NonZeroU32) -> Self {
		Self { token }
	}

	/// The token, which the caller now owns.
	pub fn into_raw(self) -> NonZeroU32 {
		let token = self.token;
		std::mem::forget(self);
		token
	}

	/// Borrow the value for a call.
	pub fn as_ref(&self) -> JsRef<'_> {
		JsRef {
			token: self.token,
			borrow: PhantomData,
		}
	}

	/// Whether the value is an instance of `C`.
	pub fn is<C: Class>(&self) -> bool {
		self.as_ref().is::<C>()
	}

	/// The value as an object of `C`, or itself if it is no instance of it: one of a class
	/// that closes closes as the module unloads while Rust still holds it, as its drop does.
	pub fn cast<C: Class>(self) -> Result<Js<C>, Self> {
		match self.is::<C>() {
			true => {
				if C::CLOSE {
					// SAFETY: the handle keeps its token live across the call, of an instance
					// of `C`, which has `close()`.
					unsafe { host::handle_close_on_unload(self.token.get()) }
				}
				// SAFETY: the handle owns its token, of an instance of `C`.
				Ok(unsafe { Js::from_raw(self.into_raw()) })
			}
			false => Err(self),
		}
	}
}

impl Clone for JsHandle {
	fn clone(&self) -> Self {
		self.as_ref().to_owned()
	}
}

impl Drop for JsHandle {
	fn drop(&mut self) {
		// SAFETY: the handle owns its token, released once here.
		unsafe { host::handle_drop(self.token.get()) }
	}
}

impl fmt::Debug for JsHandle {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_tuple("JsHandle").field(&self.token).finish()
	}
}

/// An owned JavaScript object of the class `C`, which a `pub` function takes or returns as
/// that class, checked by `instanceof` as it crosses in.
#[repr(transparent)]
pub struct Js<C: Class> {
	token: NonZeroU32,
	class: PhantomData<fn() -> C>,
}

impl<C: Class> Js<C> {
	/// Take ownership of a token of an instance of `C` a host import handed Rust.
	///
	/// # Safety
	/// `token` is a live token of the loaded module's runtime, which nothing else owns, of
	/// an instance of `C`.
	pub unsafe fn from_raw(token: NonZeroU32) -> Self {
		Self {
			token,
			class: PhantomData,
		}
	}

	/// The token, which the caller now owns: a class that closes closes it no longer.
	pub fn into_raw(self) -> NonZeroU32 {
		let token = self.token;
		std::mem::forget(self);
		token
	}

	/// Borrow the object for a call.
	pub fn as_ref(&self) -> JsRef<'_> {
		JsRef {
			token: self.token,
			borrow: PhantomData,
		}
	}

	/// The object as a value of any type, whose drop never closes it.
	pub fn into_handle(self) -> JsHandle {
		JsHandle { token: self.into_raw() }
	}
}

impl<C: Class> Clone for Js<C> {
	fn clone(&self) -> Self {
		let token = match C::CLOSE {
			// SAFETY: the handle owns its token, which stays live across the call.
			true => owned(unsafe { host::handle_clone_object(self.token.get()) }),
			false => self.as_ref().to_owned().into_raw(),
		};
		Self {
			token,
			class: PhantomData,
		}
	}
}

impl<C: Class> Drop for Js<C> {
	fn drop(&mut self) {
		// SAFETY: the handle owns its token, released once here.
		match C::CLOSE {
			true => unsafe { host::handle_close(self.token.get()) },
			false => unsafe { host::handle_drop(self.token.get()) },
		}
	}
}

impl<C: Class> From<Js<C>> for JsHandle {
	fn from(js: Js<C>) -> Self {
		js.into_handle()
	}
}

impl<C: Class> fmt::Debug for Js<C> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_tuple(C::NAME).field(&self.token).finish()
	}
}

/// An object of the class `C` JavaScript lends Rust, as the web binding lends one a `&Js<C>`
/// parameter takes: it derefs to the [`Js`], and dropping it releases its token without
/// closing the object, which stays the lender's.
pub struct JsLent<C: Class> {
	js: std::mem::ManuallyDrop<Js<C>>,
}

impl<C: Class> JsLent<C> {
	/// Hold a token of an instance of `C` the caller lends Rust.
	///
	/// # Safety
	/// `token` is a live token of the loaded module's runtime, which nothing else owns, of
	/// an instance of `C`.
	pub unsafe fn from_raw(token: NonZeroU32) -> Self {
		Self {
			// SAFETY: the caller's contract is `Js::from_raw`'s.
			js: std::mem::ManuallyDrop::new(unsafe { Js::from_raw(token) }),
		}
	}

	/// The object, which Rust now owns, as a parameter taking `Js<C>` by value does:
	/// dropping it closes a class that closes, as the binding, which gave its token for
	/// Rust to own, does if the module unloads while Rust holds it.
	pub fn into_owned(self) -> Js<C> {
		let token = self.js.token;
		std::mem::forget(self);
		// SAFETY: the lent token is this one's, which `forget` keeps from being released.
		unsafe { Js::from_raw(token) }
	}
}

impl<C: Class> std::ops::Deref for JsLent<C> {
	type Target = Js<C>;

	fn deref(&self) -> &Js<C> {
		&self.js
	}
}

impl<C: Class> Drop for JsLent<C> {
	fn drop(&mut self) {
		// SAFETY: the lent token is this one's, released once here, never closing the object.
		unsafe { host::handle_drop(self.js.token.get()) }
	}
}

impl<C: Class> fmt::Debug for JsLent<C> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		self.js.fmt(f)
	}
}

/// A JavaScript value borrowed from a [`JsHandle`] or [`Js`], which an `extern "C"` import
/// takes as its token.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct JsRef<'a> {
	token: NonZeroU32,
	borrow: PhantomData<&'a JsHandle>,
}

impl JsRef<'_> {
	/// The token, valid while the borrow lasts.
	pub fn as_raw(self) -> NonZeroU32 {
		self.token
	}

	/// A handle of its own to the same value.
	pub fn to_owned(self) -> JsHandle {
		// SAFETY: the borrow keeps the token live across the call.
		JsHandle {
			token: owned(unsafe { host::handle_clone(self.token.get()) }),
		}
	}

	/// Whether the value is an instance of `C`.
	pub fn is<C: Class>(self) -> bool {
		// SAFETY: the borrow keeps the token live, and the name is UTF-8 for the call.
		unsafe { host::handle_is(self.token.get(), C::NAME.as_ptr(), C::NAME.len()) != 0 }
	}
}

impl fmt::Debug for JsRef<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_tuple("JsRef").field(&self.token).finish()
	}
}

/// A JavaScript promise as a future of its value, or the reason it rejected.
///
/// It subscribes as it is made, so it misses no settlement, and is woken on a microtask once
/// the promise settles, never inside a call into the module. Dropping it before then
/// unsubscribes, and cancels a `std.Call` it was the module's last watch of, so no wake
/// reaches a dropped future.
pub struct JsPromise {
	watch: Option<Watch>,
}

/// A pending promise: its watch's token, and where its wake finds the waker of the last poll.
struct Watch {
	token: NonZeroU32,
	waker: Box<Cell<Option<Waker>>>,
}

impl JsPromise {
	/// Await `promise`.
	pub fn new(promise: Js<Promise>) -> Self {
		let waker: Box<Cell<Option<Waker>>> = Box::default();
		let data: *const Cell<Option<Waker>> = &*waker;
		// SAFETY: the watch takes the promise's token, and `data` lives in the box until the
		// watch is released, by its ready poll or its cancel, after which it never wakes.
		let token = owned(unsafe { host::promise_watch(promise.into_raw().get(), wake, data.cast_mut().cast()) });
		Self {
			watch: Some(Watch { token, waker }),
		}
	}

	/// Poll it, as [`Future::poll`] does without pinning it.
	///
	/// # Panics
	/// Polled again once ready.
	pub fn poll_settled(&mut self, cx: &mut Context<'_>) -> Poll<Result<JsHandle, JsHandle>> {
		let watch = self.watch.as_ref().expect("a JsPromise is polled after it settled");
		let mut out = 0;
		// SAFETY: the watch owns its token, and `out` outlives the call.
		let state = unsafe { host::promise_poll(watch.token.get(), &mut out) };
		if state == 0 {
			// The promise settles only on a microtask, after this poll returns, which wakes
			// this waker.
			let last = watch.waker.take();
			watch.waker.set(Some(match last {
				Some(last) if last.will_wake(cx.waker()) => last,
				_ => cx.waker().clone(),
			}));
			return Poll::Pending;
		}
		// The runtime released the watch, which no longer wakes.
		self.watch = None;
		// SAFETY: a settled poll hands over a new token of the outcome.
		let outcome = unsafe { JsHandle::from_raw(owned(out)) };
		Poll::Ready(match state {
			1 => Ok(outcome),
			_ => Err(outcome),
		})
	}
}

impl Future for JsPromise {
	type Output = Result<JsHandle, JsHandle>;

	fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
		self.get_mut().poll_settled(cx)
	}
}

impl Drop for JsPromise {
	fn drop(&mut self) {
		if let Some(watch) = &self.watch {
			// SAFETY: the watch owns its token; after this it never calls `wake`, so its
			// waker's box may drop.
			unsafe { host::promise_cancel(watch.token.get()) }
		}
	}
}

impl fmt::Debug for JsPromise {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("JsPromise")
			.field("token", &self.watch.as_ref().map(|w| w.token))
			.finish()
	}
}

/// Wake the waker a pending watch's last poll left in `data`.
///
/// # Safety
/// `data` is the cell of a watch the runtime has not released.
unsafe extern "C" fn wake(data: *mut c_void) {
	// SAFETY: the caller's contract keeps the box alive.
	let waker = unsafe { &*data.cast::<Cell<Option<Waker>>>() };
	if let Some(waker) = waker.take() {
		waker.wake();
	}
}
