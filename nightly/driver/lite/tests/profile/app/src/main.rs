//! Instantiates codec's generic and async code: `encode` at four places, once each, the
//! first of which the library already compiles for `hello`, and `fetch` twice through
//! `block_on`, whose own instances the binary compiles too.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn main() {
	let _ = codec::encode(1u8);
	let _ = codec::encode(2u16);
	let _ = codec::encode("three");
	let _ = codec::encode([4u32]);
	let _: u8 = block_on(codec::fetch());
	let _: String = block_on(codec::fetch());
	let _ = codec::hello();
}

fn block_on<F: Future>(future: F) -> F::Output {
	let mut future = pin!(future);
	let mut cx = Context::from_waker(Waker::noop());
	loop {
		if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
			return output;
		}
	}
}
