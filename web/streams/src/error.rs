use std::fmt;

use rust2_web_host::JsHandle;

use crate::{host, uint8};

/// Why a stream refused a call or failed: the JavaScript reason, by its class.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Error {
	/// A `TypeError`, as a stream throws where it is locked or closed.
	Type(Reason),
	/// A `DOMException` named `AbortError`, as `abort()` with no reason errors a stream.
	Abort(Reason),
	/// A `WebTransportError` of a stream, with its `streamErrorCode` where it has one.
	Stream {
		/// The code the peer reset or stopped the stream with.
		code: Option<u32>,
		/// The error.
		reason: Reason,
	},
	/// A `WebTransportError` of the session the stream belongs to.
	Session(Reason),
	/// Any other reason, such as the value a `cancel(reason)` or `controller.error(reason)`
	/// took.
	Other(Reason),
	/// A chunk of another type than the reader takes, such as a byte reader's chunk that is
	/// no `Uint8Array`.
	Chunk {
		/// The JavaScript type the reader takes.
		expected: &'static str,
		/// The chunk.
		chunk: JsHandle,
	},
	/// A write to a writer already closed.
	Closed,
}

impl Error {
	/// Classify the reason a stream failed with.
	pub fn from_reason(value: JsHandle) -> Self {
		let mut info = host::Info {
			message: None,
			has_code: 0,
			code: 0,
		};
		// SAFETY: the handle keeps the token live across the call, and `info` outlives it.
		let kind = unsafe { host::error_info(value.as_ref(), &mut info) };
		let message = (info.message)
			.and_then(uint8::to_vec)
			.map(|utf8| String::from_utf8_lossy(&utf8).into_owned())
			.unwrap_or_default();
		let reason = Reason { message, value };
		match kind {
			1 => Self::Type(reason),
			2 => Self::Abort(reason),
			3 => Self::Stream {
				code: (info.has_code != 0).then_some(info.code),
				reason,
			},
			4 => Self::Session(reason),
			_ => Self::Other(reason),
		}
	}

	/// The JavaScript reason, where the stream failed with one.
	pub fn reason(&self) -> Option<&Reason> {
		match self {
			Self::Type(reason)
			| Self::Abort(reason)
			| Self::Stream { reason, .. }
			| Self::Session(reason)
			| Self::Other(reason) => Some(reason),
			Self::Chunk { .. } | Self::Closed => None,
		}
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Type(reason) => write!(f, "TypeError: {}", reason.message),
			Self::Abort(reason) => write!(f, "AbortError: {}", reason.message),
			Self::Stream {
				code: Some(code),
				reason,
			} => {
				write!(f, "WebTransportError (stream, code {code}): {}", reason.message)
			}
			Self::Stream { code: None, reason } => write!(f, "WebTransportError (stream): {}", reason.message),
			Self::Session(reason) => write!(f, "WebTransportError (session): {}", reason.message),
			Self::Other(reason) => f.write_str(&reason.message),
			Self::Chunk { expected, .. } => write!(f, "a chunk that is no {expected}"),
			Self::Closed => f.write_str("the writer is closed"),
		}
	}
}

impl std::error::Error for Error {}

/// A JavaScript value a stream failed with, and what it says.
#[derive(Clone, Debug)]
pub struct Reason {
	message: String,
	value: JsHandle,
}

impl Reason {
	/// What it says: an error's `message`, or any other value as a string.
	pub fn message(&self) -> &str {
		&self.message
	}

	/// The value itself.
	pub fn value(&self) -> &JsHandle {
		&self.value
	}

	/// The value itself, which the caller now owns.
	pub fn into_value(self) -> JsHandle {
		self.value
	}
}
