//! The imports of `rust2-web/codecs@1`, which `ffi/wasm/runtime/host.ts` implements with
//! WebCodecs, and the reads every type of this crate shares.

use rust2_web_host::{Js, JsHandle, JsRef, Promise};
use serde::de::DeserializeOwned;

use crate::Error;

/// Declare each import of the host module, and off the web a stand-in no handle ever reaches,
/// since none exists there, so the crate builds for every target.
macro_rules! imports {
	($($(#[$attr:meta])* fn $name:ident($($arg:ident: $ty:ty),* $(,)?) $(-> $ret:ty)?;)*) => {
		#[cfg(target_family = "wasm")]
		#[link(wasm_import_module = "rust2-web/codecs@1")]
		unsafe extern "C" {
			$($(#[$attr])* pub(crate) fn $name($($arg: $ty),*) $(-> $ret)?;)*
		}

		$(
			#[cfg(not(target_family = "wasm"))]
			$(#[$attr])*
			pub(crate) unsafe fn $name($($arg: $ty),*) $(-> $ret)? {
				let _ = ($($arg,)*);
				unreachable!("a JavaScript value exists only in a web module")
			}
		)*
	};
}

// What a call that may throw returns is the token of what it threw, or none, and the token of
// what it made it writes at `out`. What JavaScript reads of memory Rust lends it for the call.
imports! {
	/// A codec of `kind`, a [`Kind`]'s index: a token of it for its input at `input`, and
	/// one for its output at `output`, each of which detaches it if the module unloads while
	/// Rust still holds it.
	fn codec_new(kind: u32, input: &mut Option<JsHandle>, output: &mut Option<JsHandle>) -> Option<JsHandle>;
	/// `isConfigSupported` of `kind`'s class, for the config whose JSON is at `p`: a promise
	/// of the JSON of its support.
	fn codec_supported(kind: u32, p: *const u8, len: usize) -> Option<Js<Promise>>;
	/// `configure`, with the config whose JSON is at `p`.
	fn codec_configure(codec: JsRef<'_>, p: *const u8, len: usize) -> Option<JsHandle>;
	/// A decoder's `decode` of `chunk`.
	fn codec_decode(codec: JsRef<'_>, chunk: JsRef<'_>) -> Option<JsHandle>;
	/// An encoder's `encode` of `media`, with the options whose JSON is at `p`, if `len` is
	/// not 0.
	fn codec_encode(codec: JsRef<'_>, media: JsRef<'_>, p: *const u8, len: usize) -> Option<JsHandle>;
	/// A promise of `flush`.
	fn codec_flush(codec: JsRef<'_>) -> Option<Js<Promise>>;
	/// `reset`.
	fn codec_reset(codec: JsRef<'_>) -> Option<JsHandle>;
	/// Its `state`, as [`CodecState`] orders them.
	fn codec_state(codec: JsRef<'_>) -> u32;
	/// Its `decodeQueueSize` or `encodeQueueSize`.
	fn codec_queue_size(codec: JsRef<'_>) -> u32;
	/// A promise settled at its next `dequeue`, or once it is closed.
	fn codec_dequeue(codec: JsRef<'_>) -> Option<Js<Promise>>;
	/// A promise settled once [`codec_take`] would take what is not [`EMPTY`].
	fn codec_ready(codec: JsRef<'_>) -> Option<Js<Promise>>;
	/// Take its next output: [`EMPTY`], [`OUTPUT`] with its token at `out` and an encoder's
	/// metadata's JSON at `metadata`, [`FAILED`] with the error at `out`, or [`CLOSED`].
	fn codec_take(codec: JsRef<'_>, out: &mut Option<JsHandle>, metadata: &mut Option<JsHandle>) -> u32;
	/// Close it, leaving what it output to be taken.
	fn codec_close(codec: JsRef<'_>);
	/// Close it and what it output, which nothing takes since, each as it arrives.
	fn codec_detach(codec: JsRef<'_>);
	/// An `EncodedVideoChunk`, or with `audio` 1 an `EncodedAudioChunk`, of the init whose
	/// JSON is at `p` and of the bytes at `data`.
	fn chunk_new(audio: u32, p: *const u8, len: usize, data: *const u8, size: usize, out: &mut Option<JsHandle>) -> Option<JsHandle>;
	/// The JSON of a chunk's attributes.
	fn chunk_info(chunk: JsRef<'_>, out: &mut Option<JsHandle>) -> Option<JsHandle>;
	/// A chunk's `copyTo` the `len` bytes at `p`.
	fn chunk_copy(chunk: JsRef<'_>, p: *mut u8, len: usize) -> Option<JsHandle>;
	/// A `VideoFrame` of the init whose JSON is at `p` and of the bytes at `data`.
	fn frame_new(p: *const u8, len: usize, data: *const u8, size: usize, out: &mut Option<JsHandle>) -> Option<JsHandle>;
	/// The JSON of a `VideoFrame`'s attributes.
	fn frame_info(frame: JsRef<'_>, out: &mut Option<JsHandle>) -> Option<JsHandle>;
	/// A `VideoFrame`'s `allocationSize`, with the options whose JSON is at `p`, at `out`.
	fn frame_allocation(frame: JsRef<'_>, p: *const u8, len: usize, out: &mut u32) -> Option<JsHandle>;
	/// A promise of a `VideoFrame`'s copy, with the options whose JSON is at `p`, which
	/// [`copied`] reads.
	fn frame_copy(frame: JsRef<'_>, p: *const u8, len: usize) -> Option<Js<Promise>>;
	/// A copy's bytes, and its layout's JSON.
	fn copied(copy: JsRef<'_>, data: &mut Option<JsHandle>, layout: &mut Option<JsHandle>);
	/// An `AudioData` of the init whose JSON is at `p` and of the bytes at `data`.
	fn data_new(p: *const u8, len: usize, data: *const u8, size: usize, out: &mut Option<JsHandle>) -> Option<JsHandle>;
	/// The JSON of an `AudioData`'s attributes.
	fn data_info(data: JsRef<'_>, out: &mut Option<JsHandle>) -> Option<JsHandle>;
	/// An `AudioData`'s `allocationSize`, with the options whose JSON is at `p`, at `out`.
	fn data_allocation(data: JsRef<'_>, p: *const u8, len: usize, out: &mut u32) -> Option<JsHandle>;
	/// An `AudioData`'s `copyTo` the `size` bytes at `dst`, with the options whose JSON is at `p`.
	fn data_copy(data: JsRef<'_>, p: *const u8, len: usize, dst: *mut u8, size: usize) -> Option<JsHandle>;
	/// The JSON of what JavaScript threw: its `name` and `message`.
	fn error_info(error: JsRef<'_>) -> Option<JsHandle>;
	/// How many bytes a `Uint8Array` holds.
	fn bytes_length(bytes: JsRef<'_>) -> u32;
	/// Copy a `Uint8Array`'s first `len` bytes to `p`.
	fn bytes_copy(bytes: JsRef<'_>, p: *mut u8, len: usize);
}

/// [`codec_take`] found nothing yet.
pub(crate) const EMPTY: u32 = 0;
/// [`codec_take`] took an output.
pub(crate) const OUTPUT: u32 = 1;
/// [`codec_take`] found the codec failed.
pub(crate) const FAILED: u32 = 2;
/// [`codec_take`] found the codec closed, with nothing left to take.
pub(crate) const CLOSED: u32 = 3;

/// The kind of a codec, as `host.ts` indexes its classes.
#[derive(Clone, Copy)]
pub(crate) enum Kind {
	VideoDecoder = 0,
	VideoEncoder = 1,
	AudioDecoder = 2,
	AudioEncoder = 3,
}

/// What an import hands out: the runtime's `give` hands out no zero token.
#[expect(
	clippy::expect_used,
	reason = "the runtime gives every value a token, never 0, as rust2-web-host's own imports rely on"
)]
pub(crate) fn given<T>(token: Option<T>) -> T {
	token.expect("the web runtime hands out no zero token")
}

/// Nothing in a web module, and off the web the error of each call making a value, which no
/// runtime there can: the calls taking one never run, since no handle exists.
pub(crate) fn on_web() -> Result<(), Error> {
	match cfg!(target_family = "wasm") {
		true => Ok(()),
		false => Err(Error::off_web()),
	}
}

/// What a call that may throw made, or the error it threw.
pub(crate) fn attempt(call: impl FnOnce(&mut Option<JsHandle>) -> Option<JsHandle>) -> Result<JsHandle, Error> {
	on_web()?;
	let mut out = None;
	match call(&mut out) {
		Some(thrown) => Err(Error::thrown(&thrown)),
		None => Ok(given(out)),
	}
}

/// Nothing, or the error a call threw.
pub(crate) fn check(thrown: Option<JsHandle>) -> Result<(), Error> {
	match thrown {
		Some(thrown) => Err(Error::thrown(&thrown)),
		None => Ok(()),
	}
}

/// The bytes of a `Uint8Array`.
pub(crate) fn bytes(array: &JsHandle) -> Vec<u8> {
	// SAFETY: the handle keeps the array live across both calls, and the copy writes no more
	// than the vector holds.
	unsafe {
		let len = bytes_length(array.as_ref()) as usize;
		let mut bytes = vec![0; len];
		bytes_copy(array.as_ref(), bytes.as_mut_ptr(), len);
		bytes
	}
}

/// The value of the JSON a `Uint8Array` holds, which `host.ts` wrote.
pub(crate) fn parse<T: DeserializeOwned>(json: &JsHandle) -> Result<T, Error> {
	let bytes = bytes(json);
	serde_json::from_slice(&bytes).map_err(|e| {
		Error::unknown(format!(
			"rust2-web-codecs cannot read what the browser reported, {}: {e}",
			String::from_utf8_lossy(&bytes)
		))
	})
}

/// `value`'s JSON, as `host.ts` parses it.
pub(crate) fn json(value: &impl serde::Serialize) -> Vec<u8> {
	// The dictionaries hold only strings, numbers, booleans, and their sequences, and maps
	// with string keys.
	#[expect(
		clippy::expect_used,
		reason = "serde_json fails only on a map with keys that are not strings, which no dictionary has"
	)]
	serde_json::to_vec(value).expect("a WebCodecs dictionary has a JSON form")
}

/// Take ownership of the token of an object of `C`.
pub(crate) fn object<C: rust2_web_host::Class>(handle: JsHandle) -> Js<C> {
	// SAFETY: the token was handed to Rust, which owns it, and `host.ts` hands out an
	// instance of `C` wherever this crate takes one.
	unsafe { Js::from_raw(handle.into_raw()) }
}

/// Take the token of a promise an import made.
pub(crate) fn promise(token: Option<Js<Promise>>) -> Js<Promise> {
	given(token)
}
