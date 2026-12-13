//! What each binding's `outputs` case prints, natively: each function taking a future of a
//! concrete output Rust reads, over futures of that output, each awaited to its end.

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use api::{
	Counter, Error, Label, Needle, Point, adopted, chunked, framed, gauged, located, placed, quoted, spanned, verified,
	widened,
};

/// A future ready with `output` on its `ready`th poll.
struct Countdown<T> {
	ready: u32,
	polls: u32,
	output: Option<T>,
}

impl<T> Countdown<T> {
	fn new(ready: u32, output: T) -> Self {
		Self {
			ready,
			polls: 0,
			output: Some(output),
		}
	}
}

impl<T: Unpin> Future for Countdown<T> {
	type Output = T;

	fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
		self.polls += 1;
		if self.polls < self.ready {
			cx.waker().wake_by_ref();
			return Poll::Pending;
		}
		Poll::Ready(self.output.take().expect("a countdown is polled once ready"))
	}
}

/// `future`'s output, polled until ready.
fn run<F: Future>(future: F) -> F::Output {
	let mut future = pin!(future);
	let mut cx = Context::from_waker(Waker::noop());
	loop {
		if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
			return output;
		}
	}
}

fn main() {
	println!("widened {}", run(widened(Countdown::new(2, 21u32))));
	println!("quoted {}", run(quoted(Countdown::new(1, String::from("moved")))));
	let label = Label {
		name: String::from("home"),
		at: Some(Point { x: 1, y: -2 }),
		ttl: Some(Duration::from_millis(1500)),
	};
	println!("located {}", run(located(Countdown::new(2, label))));
	let label = Label {
		name: String::new(),
		at: None,
		ttl: None,
	};
	println!("located {}", run(located(Countdown::new(1, label))));
	println!("adopted {}", run(adopted(Countdown::new(2, Counter::new("kept", 41)))));
	println!(
		"placed {}",
		run(placed(Countdown::new(2, Ok::<_, Error>(Point { x: 3, y: 4 }))))
	);
	println!(
		"placed {}",
		run(placed(Countdown::new(1, Err::<Point, _>(Error::Underflow { by: 5 }))))
	);
	for (ready, outcome) in [(2, Ok(())), (1, Err(Error::Overflow))] {
		match run(verified(Countdown::new(ready, outcome))) {
			Ok(n) => println!("verified ok {n}"),
			Err(error) => println!("verified error {error}"),
		}
	}
	println!("framed {}", run(framed(Countdown::new(2, vec![1u8, 2, 3]))));
	println!(
		"chunked {}",
		run(chunked(Countdown::new(1, bytes::Bytes::from_static(&[255, 0]))))
	);
	println!("spanned {}", run(spanned(Countdown::new(2, Box::new(3u32..7)))));
	println!("gauged {}", run(gauged(Countdown::new(2, Needle { level: 3.25f32 }))));
	let packet = |seq| api::Packet {
		seq,
		payload: bytes::Bytes::from_static(b"ab"),
	};
	println!("packet {}", api::call_packet(|| packet(1)));
	let some = api::call_batch(move |seq| {
		Ok(Some(api::PacketBatch {
			packet: packet(seq),
			parts: vec!["a".into(), "bc".into()],
			tail: [1, 2, 3],
		}))
	});
	let none = api::call_batch(|_| Ok(None));
	let failed = api::call_batch(|_| Err("oops".into()));
	println!("batch {some} {none} {failed}");
}
