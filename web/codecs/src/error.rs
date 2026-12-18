use std::fmt;

use rust2_web_host::JsHandle;
use serde::Deserialize;

use crate::host;

/// What WebCodecs threw or failed with: its `DOMException`'s or `Error`'s name and message.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Error {
	name: String,
	message: String,
}

/// What kind of failure an [`Error`] is, by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
	/// `TypeError`: a config, init, or option the API refuses, such as an empty codec string,
	/// or a closed `VideoFrame`.
	Type,
	/// `RangeError`: a destination too small, or a value out of range.
	Range,
	/// `InvalidStateError`: the codec is unconfigured or closed.
	InvalidState,
	/// `NotSupportedError`: the browser cannot run this config.
	NotSupported,
	/// `EncodingError`: the codec failed to decode or encode.
	Encoding,
	/// `DataError`: a chunk the codec cannot take now, such as a delta before a key.
	Data,
	/// `AbortError`: `reset` or a close abandoned the work, such as a pending `flush`.
	Abort,
	/// `QuotaExceededError`: the browser reclaimed the codec, or has too many.
	QuotaExceeded,
	/// `OperationError`
	Operation,
	/// Any other name, such as `UnknownError`.
	Other,
}

impl Error {
	/// What JavaScript threw, as `host.ts` describes it.
	pub(crate) fn thrown(error: &JsHandle) -> Self {
		// SAFETY: the handle keeps the error live across the call.
		let json = host::given(unsafe { host::error_info(error.as_ref()) });
		host::parse(&json).unwrap_or_else(|e: Self| e)
	}

	/// An error the browser never threw: what it reported, which this crate could not read.
	pub(crate) fn unknown(message: String) -> Self {
		Self {
			name: "UnknownError".to_string(),
			message,
		}
	}

	/// What a call making a codec, a frame, audio, or a chunk fails with off the web.
	pub(crate) fn off_web() -> Self {
		Self {
			name: "NotSupportedError".to_string(),
			message: "WebCodecs exists only in a web module".to_string(),
		}
	}

	/// An error of `name` saying `message`, for a test.
	#[cfg(test)]
	pub(crate) fn from_parts(name: &str, message: &str) -> Self {
		Self {
			name: name.to_string(),
			message: message.to_string(),
		}
	}

	/// What kind of failure it is.
	pub fn kind(&self) -> ErrorKind {
		match self.name.as_str() {
			"TypeError" => ErrorKind::Type,
			"RangeError" => ErrorKind::Range,
			"InvalidStateError" => ErrorKind::InvalidState,
			"NotSupportedError" => ErrorKind::NotSupported,
			"EncodingError" => ErrorKind::Encoding,
			"DataError" => ErrorKind::Data,
			"AbortError" => ErrorKind::Abort,
			"QuotaExceededError" => ErrorKind::QuotaExceeded,
			"OperationError" => ErrorKind::Operation,
			_ => ErrorKind::Other,
		}
	}

	/// Its name, as JavaScript gave it, such as `NotSupportedError`.
	pub fn name(&self) -> &str {
		&self.name
	}

	/// The browser's message.
	pub fn message(&self) -> &str {
		&self.message
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}: {}", self.name, self.message)
	}
}

impl std::error::Error for Error {}
