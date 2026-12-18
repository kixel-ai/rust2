//! What every kind of codec shares: its input, which configures it and feeds it, and its
//! output, which takes what it made in order.

use std::future::Future;
use std::task::{Context, Poll, ready};

use rust2_web_host::{JsHandle, JsPromise, JsRef};
use serde::{Deserialize, Serialize};

use crate::host::{self, Kind};
use crate::{CodecState, Error};

/// What `isConfigSupported` says of a config: whether the browser runs it.
#[derive(Deserialize)]
struct Support {
	supported: bool,
}

/// Whether the browser runs a codec of `kind` with `config`, or an error if it refuses the
/// config as malformed: the config is read as this is called.
pub(crate) fn supported(kind: Kind, config: &impl Serialize) -> impl Future<Output = Result<bool, Error>> + 'static {
	let promise = host::on_web().map(|()| {
		let json = host::json(config);
		// SAFETY: the JSON outlives the call.
		JsPromise::new(host::promise(unsafe {
			host::codec_supported(kind as u32, json.as_ptr(), json.len())
		}))
	});
	async move {
		let support = promise?.await.map_err(|e| Error::thrown(&e))?;
		Ok(host::parse::<Support>(&support)?.supported)
	}
}

/// What feeds a codec, which closes it as it drops: what it already output stays the
/// [`Output`]'s to take.
#[derive(Debug)]
pub(crate) struct Input {
	codec: JsHandle,
}

impl Input {
	/// A new unconfigured codec of `kind`, and what takes its output.
	pub(crate) fn new(kind: Kind) -> Result<(Self, Output), Error> {
		host::on_web()?;
		let (mut input, mut output) = (None, None);
		// SAFETY: both outs outlive the call.
		host::check(unsafe { host::codec_new(kind as u32, &mut input, &mut output) })?;
		let input = Self {
			codec: host::given(input),
		};
		let output = Output {
			codec: host::given(output),
			ready: None,
		};
		Ok((input, output))
	}

	fn codec(&self) -> JsRef<'_> {
		self.codec.as_ref()
	}

	pub(crate) fn configure(&self, config: &impl Serialize) -> Result<(), Error> {
		let json = host::json(config);
		// SAFETY: the handle and the JSON outlive the call.
		host::check(unsafe { host::codec_configure(self.codec(), json.as_ptr(), json.len()) })
	}

	pub(crate) fn decode(&self, chunk: JsRef<'_>) -> Result<(), Error> {
		// SAFETY: the handles outlive the call.
		host::check(unsafe { host::codec_decode(self.codec(), chunk) })
	}

	pub(crate) fn encode(&self, media: JsRef<'_>, options: Option<&impl Serialize>) -> Result<(), Error> {
		let json = options.map(host::json).unwrap_or_default();
		// SAFETY: the handles and the JSON outlive the call.
		host::check(unsafe { host::codec_encode(self.codec(), media, json.as_ptr(), json.len()) })
	}

	/// The codec's `flush`, as this is called: done once each output before it was output.
	pub(crate) fn flush(&self) -> impl Future<Output = Result<(), Error>> + 'static {
		// SAFETY: the handle outlives the call.
		let promise = JsPromise::new(host::promise(unsafe { host::codec_flush(self.codec()) }));
		async move { promise.await.map(drop).map_err(|e| Error::thrown(&e)) }
	}

	pub(crate) fn reset(&self) -> Result<(), Error> {
		// SAFETY: the handle outlives the call.
		host::check(unsafe { host::codec_reset(self.codec()) })
	}

	pub(crate) fn state(&self) -> CodecState {
		// SAFETY: the handle outlives the call.
		match unsafe { host::codec_state(self.codec()) } {
			0 => CodecState::Unconfigured,
			1 => CodecState::Configured,
			2 => CodecState::Closed,
			other => unreachable!("host.ts orders the three codec states, not {other}"),
		}
	}

	pub(crate) fn queue_size(&self) -> u32 {
		// SAFETY: the handle outlives the call.
		unsafe { host::codec_queue_size(self.codec()) }
	}

	/// Done at the codec's next `dequeue`, as its queue shrinks, or once it closes.
	pub(crate) fn dequeue(&self) -> impl Future<Output = ()> + 'static {
		// SAFETY: the handle outlives the call.
		let promise = JsPromise::new(host::promise(unsafe { host::codec_dequeue(self.codec()) }));
		async move {
			// It only resolves.
			let _ = promise.await;
		}
	}
}

impl Drop for Input {
	fn drop(&mut self) {
		// SAFETY: the handle outlives the call.
		unsafe { host::codec_close(self.codec()) }
	}
}

/// An output a codec made, with an encoder's metadata's JSON.
pub(crate) struct Taken {
	pub(crate) output: JsHandle,
	pub(crate) metadata: Option<JsHandle>,
}

/// What takes a codec's output in order, which closes the codec, and each output it did not
/// take, as it drops.
#[derive(Debug)]
pub(crate) struct Output {
	codec: JsHandle,
	/// The wait for an output, kept across polls so none is missed.
	ready: Option<JsPromise>,
}

impl Output {
	/// The next output; `None` once the codec closed and all it output was taken; or what it
	/// failed with, once all it output before was taken.
	pub(crate) fn poll_take(&mut self, cx: &mut Context<'_>) -> Poll<Result<Option<Taken>, Error>> {
		loop {
			let mut out = None;
			let mut metadata = None;
			// SAFETY: the handle and both outs outlive the call.
			match unsafe { host::codec_take(self.codec.as_ref(), &mut out, &mut metadata) } {
				host::OUTPUT => {
					let output = host::given(out);
					return Poll::Ready(Ok(Some(Taken { output, metadata })));
				}
				host::FAILED => return Poll::Ready(Err(Error::thrown(&host::given(out)))),
				host::CLOSED => return Poll::Ready(Ok(None)),
				host::EMPTY => {}
				other => unreachable!("host.ts takes no output of state {other}"),
			}
			let codec = self.codec.as_ref();
			let ready = self.ready.get_or_insert_with(|| {
				// SAFETY: the handle outlives the call.
				JsPromise::new(host::promise(unsafe { host::codec_ready(codec) }))
			});
			// It only resolves, once there is something to take.
			let _ = ready!(ready.poll_settled(cx));
			self.ready = None;
		}
	}
}

impl Drop for Output {
	fn drop(&mut self) {
		// The wait drops after, unwatched once the codec closed.
		// SAFETY: the handle outlives the call.
		unsafe { host::codec_detach(self.codec.as_ref()) }
	}
}
