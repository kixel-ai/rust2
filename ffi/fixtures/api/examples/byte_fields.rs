//! The native transcript for the TypeScript bindings' nested byte owners.

use std::task::{Context, Poll, Waker};

use api::{Packet, byte_fields, check_fields, read_field, return_packet};

fn main() {
	for full in [false, true] {
		let fields = byte_fields(full);
		let total = check_fields(
			fields.clone(),
			&fields,
			vec![fields.clone()],
			std::slice::from_ref(&fields),
		);
		let read = read_field(|bytes, nested| bytes.len() + nested.flatten().unwrap().len());
		let make = return_packet(std::future::ready(Packet {
			seq: 1,
			payload: fields.payload.clone(),
		}));
		let Poll::Ready(packet) = std::pin::pin!(make).poll(&mut Context::from_waker(Waker::noop())) else {
			panic!("the packet is ready");
		};
		let called = api::call_packet(|| Packet {
			seq: 1,
			payload: fields.payload.clone(),
		});
		println!("bytes {total} {read} {packet} {called}");
	}
	println!("bytes ok");
}
