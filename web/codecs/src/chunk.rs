use std::time::Duration;

use rust2_web_host::{Js, JsRef};
use serde::{Deserialize, Serialize};

use crate::value::micros;
use crate::{EncodedChunkType, Error, Timestamp, class, host};

/// What a chunk is made of: `EncodedVideoChunkInit` or `EncodedAudioChunkInit`, whose bytes
/// the chunk copies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EncodedChunkInit<'a> {
	/// Whether it decodes on its own.
	#[serde(rename = "type")]
	pub kind: EncodedChunkType,
	/// When it is presented.
	pub timestamp: Timestamp,
	/// How long it is presented, in whole microseconds.
	#[serde(with = "micros::option", skip_serializing_if = "Option::is_none")]
	pub duration: Option<Duration>,
	/// Its encoded bytes.
	#[serde(skip)]
	pub data: &'a [u8],
}

/// What a chunk says of itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EncodedChunkInfo {
	/// Whether it decodes on its own.
	#[serde(rename = "type")]
	pub kind: EncodedChunkType,
	/// When it is presented.
	pub timestamp: Timestamp,
	/// How long it is presented, if it says.
	#[serde(with = "micros::option", default)]
	pub duration: Option<Duration>,
	/// How many bytes it holds.
	pub byte_length: u32,
}

/// Declare a chunk type of the JavaScript class `$class`, made by `host.ts`'s `chunk_new` with
/// `audio` set to `$audio`.
macro_rules! chunk {
	($(#[$attr:meta])* $name:ident, $class:ident, $audio:literal) => {
		$(#[$attr])*
		#[derive(Clone, Debug)]
		#[repr(transparent)]
		pub struct $name {
			js: Js<class::$class>,
		}

		impl $name {
			/// A chunk of `init`, which copies its bytes.
			pub fn new(init: &EncodedChunkInit<'_>) -> Result<Self, Error> {
				let json = host::json(init);
				// SAFETY: the JSON, the bytes, and `out` outlive the call.
				let js = host::attempt(|out| unsafe {
					host::chunk_new($audio, json.as_ptr(), json.len(), init.data.as_ptr(), init.data.len(), out)
				})?;
				Ok(Self { js: host::object(js) })
			}

			/// What it says of itself.
			pub fn info(&self) -> Result<EncodedChunkInfo, Error> {
				// SAFETY: the handle and `out` outlive the call.
				let json = host::attempt(|out| unsafe { host::chunk_info(self.js.as_ref(), out) })?;
				host::parse(&json)
			}

			/// Copy its bytes into `dst`, which holds at least as many.
			pub fn copy_to(&self, dst: &mut [u8]) -> Result<(), Error> {
				// SAFETY: the handle and `dst` outlive the call, which writes no more than `dst` holds.
				host::check(unsafe { host::chunk_copy(self.js.as_ref(), dst.as_mut_ptr(), dst.len()) })
			}

			/// Its bytes.
			pub fn to_vec(&self) -> Result<Vec<u8>, Error> {
				let mut data = vec![0; self.info()?.byte_length as usize];
				self.copy_to(&mut data)?;
				Ok(data)
			}

			/// The chunk JavaScript lent, as a `&Js<C>` parameter takes it.
			pub fn from_js_ref(js: &Js<class::$class>) -> &Self {
				// SAFETY: `Self` is `repr(transparent)` over the `Js`.
				unsafe { &*std::ptr::from_ref(js).cast::<Self>() }
			}

			/// The JavaScript object, borrowed for a call.
			pub fn as_ref(&self) -> JsRef<'_> {
				self.js.as_ref()
			}
		}

		impl From<Js<class::$class>> for $name {
			fn from(js: Js<class::$class>) -> Self {
				Self { js }
			}
		}

		impl From<$name> for Js<class::$class> {
			fn from(chunk: $name) -> Self {
				chunk.js
			}
		}
	};
}

chunk! {
	/// An `EncodedVideoChunk`: a video decoder's input, or an encoder's output.
	EncodedVideoChunk, EncodedVideoChunk, 0
}

chunk! {
	/// An `EncodedAudioChunk`: an audio decoder's input, or an encoder's output.
	EncodedAudioChunk, EncodedAudioChunk, 1
}
