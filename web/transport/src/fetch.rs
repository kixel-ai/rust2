//! Browser `fetch`: an HTTP request, and its whole response, aborted once its future drops.
//!
//! [`fetch`] sends an [`http::Request`] as `fetch()` does, with the browser's own CORS,
//! cookies, and caching, and reads its status, headers, and body whole into an
//! [`http::Response`]. Its future is cancel-safe: dropping it before the response is read
//! aborts the request through its `AbortController`, as does unloading the module.

mod host;
#[cfg(test)]
mod test;

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, ready};

use bytes::Bytes;
use http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use rust2_web_host::{Js, JsHandle, JsPromise, Promise};
use rust2_web_streams::Reason;

use crate::js::{self, Slice};

/// Why a request failed.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Error {
	/// The runtime has no `fetch`.
	Unsupported,
	/// The browser refused the request, as `new Request()` does with a `TypeError`: its URL,
	/// method, or a header, or a body for a `GET` or `HEAD`.
	Refused(Reason),
	/// The browser would leave out this header, a forbidden request header such as `Host` or
	/// `Cookie`, which it sets itself.
	Forbidden(HeaderName),
	/// The request failed, as `fetch()` rejects with a `TypeError`: the network failed, or
	/// the server's CORS headers refused the page the response.
	Failed(Reason),
	/// The browser's response holds what [`http::Response`] cannot, as it says.
	Response(&'static str),
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Unsupported => f.write_str("the runtime has no fetch"),
			Self::Refused(reason) => write!(f, "fetch refused the request: {}", reason.message()),
			Self::Forbidden(name) => write!(f, "fetch forbids the request header {name}"),
			Self::Failed(reason) => write!(f, "the request failed: {}", reason.message()),
			Self::Response(what) => write!(f, "the response holds {what}"),
		}
	}
}

impl std::error::Error for Error {}

/// Send `request`, as `fetch()` does: a future of its whole response.
///
/// An empty body sends none. The browser follows redirects, and a response from another
/// origin shows only the headers its CORS headers expose.
pub fn fetch<B: AsRef<[u8]>>(request: &http::Request<B>) -> Fetch {
	let url = request.uri().to_string();
	let headers: Vec<host::Header<'_>> = (request.headers().iter())
		.map(|(name, value)| host::Header {
			name: name.as_str().into(),
			value: Slice::new(value.as_bytes()),
		})
		.collect();
	let body = request.body().as_ref();
	let sent = host::Request {
		method: request.method().as_str().into(),
		url: url.as_str().into(),
		headers: headers.as_ptr(),
		header_count: headers.len(),
		body: Slice::new(body),
	};
	let mut out = host::Started {
		value: None,
		abort: None,
		header: 0,
	};
	// SAFETY: `sent`, what it points to, and `out` outlive the call.
	let status = unsafe { host::fetch_start(&sent, &mut out) };
	let state = match (status, out.value, out.abort) {
		(0, Some(response), Some(abort)) => {
			// SAFETY: status 0 hands over a new token of a promise.
			let response: Js<Promise> = unsafe { Js::from_raw(response.into_raw()) };
			Send::Sending {
				response: JsPromise::new(response),
				_abort: abort,
			}
		}
		(1, Some(thrown), None) => Send::Failed(Error::Refused(js::reason(thrown))),
		(2, None, None) => Send::Failed(Error::Unsupported),
		(3, None, None) => {
			// The index counts the headers as sent, one per value.
			let name = (request.headers().iter().nth(out.header as usize)).map(|(name, _)| name.clone());
			Send::Failed(match name {
				Some(name) => Error::Forbidden(name),
				None => unreachable!("the browser leaves out a header the request has"),
			})
		}
		_ => unreachable!("fetch() hands Rust what it started or threw"),
	};
	Fetch { state }
}

/// A request in flight, as [`fetch`] sends it: a future of its whole response. Dropping it
/// before then aborts the request, as does unloading the module.
#[derive(Debug)]
pub struct Fetch {
	state: Send,
}

#[derive(Debug)]
enum Send {
	Failed(Error),
	Sending {
		response: JsPromise,
		/// What aborts the request once it drops, after the watch above.
		_abort: JsHandle,
	},
	Done,
}

impl Fetch {
	/// Poll it, as [`Future::poll`] does without pinning it.
	///
	/// # Panics
	/// Polled again once it finished.
	pub fn poll_response(&mut self, cx: &mut Context<'_>) -> Poll<Result<http::Response<Bytes>, Error>> {
		let settled = match &mut self.state {
			Send::Sending { response, .. } => Some(ready!(response.poll_settled(cx))),
			Send::Failed(_) | Send::Done => None,
		};
		match (std::mem::replace(&mut self.state, Send::Done), settled) {
			(Send::Failed(error), _) => Poll::Ready(Err(error)),
			(Send::Sending { .. }, Some(Ok(fetched))) => Poll::Ready(read(&fetched)),
			(Send::Sending { .. }, Some(Err(reason))) => Poll::Ready(Err(Error::Failed(js::reason(reason)))),
			#[expect(clippy::panic, reason = "a future polled after it finished, which Future allows")]
			_ => panic!("a Fetch is polled after it finished"),
		}
	}
}

impl Future for Fetch {
	type Output = Result<http::Response<Bytes>, Error>;

	fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
		self.get_mut().poll_response(cx)
	}
}

/// The response `fetched` holds: its status, headers, and body.
fn read(fetched: &JsHandle) -> Result<http::Response<Bytes>, Error> {
	let mut out = host::Read {
		headers: None,
		body: None,
	};
	// SAFETY: the handle keeps its token live across the call, and `out` outlives it.
	let status = unsafe { host::fetch_read(fetched.as_ref(), &mut out) };
	let Some(body) = out.body else {
		unreachable!("a fetched response has a body")
	};
	let listed = out
		.headers
		.ok_or(Error::Response("a header value no ByteString holds"))?;
	let mut response = http::Response::new(js::bytes(body));
	*response.status_mut() = (u16::try_from(status).ok())
		.and_then(|status| StatusCode::from_u16(status).ok())
		.ok_or(Error::Response("a status outside 100 to 999"))?;
	*response.headers_mut() = headers(&js::bytes(listed))?;
	Ok(response)
}

/// The headers `fetch_read` wrote: a little-endian u32 count, then each name and value as a
/// little-endian u32 length and its bytes.
pub(crate) fn headers(mut at: &[u8]) -> Result<HeaderMap, Error> {
	let count = take_u32(&mut at)?;
	let mut headers = HeaderMap::new();
	for _ in 0..count {
		let name = take(&mut at)?;
		let value = take(&mut at)?;
		let name = HeaderName::from_bytes(name).map_err(|_| Error::Response("a header name http does not take"))?;
		let value = HeaderValue::from_bytes(value).map_err(|_| Error::Response("a header value http does not take"))?;
		headers.append(name, value);
	}
	match at.is_empty() {
		true => Ok(headers),
		false => Err(Error::Response("bytes past its headers")),
	}
}

/// The little-endian u32 `at` starts with, which it moves past.
fn take_u32(at: &mut &[u8]) -> Result<u32, Error> {
	let (word, rest) = at
		.split_first_chunk::<4>()
		.ok_or(Error::Response("headers cut short"))?;
	*at = rest;
	Ok(u32::from_le_bytes(*word))
}

/// The bytes `at` starts with, after their u32 length, which it moves past.
fn take<'a>(at: &mut &'a [u8]) -> Result<&'a [u8], Error> {
	let len = take_u32(at)? as usize;
	let (bytes, rest) = at.split_at_checked(len).ok_or(Error::Response("headers cut short"))?;
	*at = rest;
	Ok(bytes)
}
