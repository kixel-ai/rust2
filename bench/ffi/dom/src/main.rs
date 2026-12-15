//! Check the browser trace against native Rust before timing either translation.

use std::future::Future;
use std::io::{Read, stdin};
use std::task::{Context, Poll, Waker};

fn main() {
	let mut packet = Vec::new();
	stdin().read_to_end(&mut packet).unwrap();
	let mut group = boundary::Group::begin();
	let mut context = Context::from_waker(Waker::noop());
	for parts in [
		vec![&packet[..]],
		vec![&packet[..1], &packet[1..1200], &packet[1200..]],
		packet.chunks(1024).collect(),
	] {
		for (index, part) in parts.iter().enumerate() {
			let mut fragment = Some(part.to_vec());
			let mut pending = true;
			let input = std::future::poll_fn(move |cx| {
				if std::mem::take(&mut pending) {
					cx.waker().wake_by_ref();
					return Poll::Pending;
				}
				Poll::Ready(fragment.take().unwrap())
			});
			let mut call = std::pin::pin!(group.push(Box::pin(input)));
			assert!(call.as_mut().poll(&mut context).is_pending());
			let Poll::Ready(frame) = call.poll(&mut context) else {
				panic!("framing waited for external input");
			};
			if index + 1 == parts.len() {
				assert_eq!(frame, packet[2..]);
			} else {
				assert!(frame.is_empty());
			}
		}
	}
}
