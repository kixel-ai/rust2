use std::fmt;

use rust2_web_host::JsHandle;
use rust2_web_streams::Reason;

/// Why a session or stream refused a call or ended.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Error {
	/// The browser lacks what the call needs: `WebTransport` itself, as WebKit does, or a
	/// feature of it, such as `getStats` or `sendOrder`, named here.
	Unsupported(&'static str),
	/// `new WebTransport()` refused the URL or options, as with a `SyntaxError` for a URL
	/// that is no `https:` one or a `NotSupportedError` for options the browser cannot honor.
	Refused(Reason),
	/// The session closed, by `close` on either side: the code and reason it closed with.
	Closed {
		/// The application's close code.
		code: u32,
		/// The application's close reason.
		reason: String,
	},
	/// The session failed without closing, as a `WebTransportError` of the session says: its
	/// handshake failed, as for a certificate the browser refused, or its connection was
	/// lost or broke.
	Session(Reason),
	/// The peer reset the stream this side reads, or stopped the one it writes.
	Stream {
		/// The code it gave, as the browser reports it: a byte in the browsers that carry one,
		/// or none where the browser lost it, as Chromium does for a stop or reset reaching a
		/// stream mid-write.
		code: Option<u32>,
		/// The `WebTransportError`, or Chromium's `NetworkError`.
		reason: Reason,
	},
	/// This side already finished, reset, or stopped the stream.
	Done,
	/// Anything else a stream failed with, as it classifies it.
	Other(rust2_web_streams::Error),
}

impl Error {
	/// Classify what JavaScript rejected or threw with.
	pub(crate) fn from_reason(value: JsHandle) -> Self {
		rust2_web_streams::Error::from_reason(value).into()
	}

	/// Whether the session ended, so the session's own close says why.
	pub(crate) fn is_session(&self) -> bool {
		matches!(self, Self::Session(_))
	}
}

impl From<rust2_web_streams::Error> for Error {
	fn from(error: rust2_web_streams::Error) -> Self {
		use rust2_web_streams::Error as Streams;
		match error {
			Streams::Stream { code, reason } => Self::Stream { code, reason },
			Streams::Session(reason) => Self::Session(reason),
			Streams::Closed => Self::Done,
			other => Self::Other(other),
		}
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Unsupported(what) => write!(f, "the browser has no {what}"),
			Self::Refused(reason) => write!(f, "WebTransport refused: {}", reason.message()),
			Self::Closed { code, reason } => write!(f, "the session closed with {code}: {reason}"),
			Self::Session(reason) => write!(f, "the session failed: {}", reason.message()),
			Self::Stream {
				code: Some(code),
				reason,
			} => {
				write!(f, "the peer ended the stream with {code}: {}", reason.message())
			}
			Self::Stream { code: None, reason } => write!(f, "the peer ended the stream: {}", reason.message()),
			Self::Done => f.write_str("the stream is finished, reset, or stopped"),
			Self::Other(error) => error.fmt(f),
		}
	}
}

impl std::error::Error for Error {
	fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
		match self {
			Self::Other(error) => Some(error),
			_ => None,
		}
	}
}
