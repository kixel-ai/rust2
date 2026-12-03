//! What `tests/api.cpp`'s `payloads` case prints, natively: `within` over futures of
//! several outputs, each awaited to its end, with the drop of each input in its place.

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

use api::{Error, awaited, awaited_send, both, within};

/// A future ready with `output` on its `ready`th poll, which says when it drops.
struct Countdown<T> {
	name: &'static str,
	ready: u32,
	polls: u32,
	output: Option<T>,
}

impl<T> Countdown<T> {
	fn new(name: &'static str, ready: u32, output: T) -> Self {
		Self {
			name,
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

impl<T> Drop for Countdown<T> {
	fn drop(&mut self) {
		println!("drop {}", self.name);
	}
}

/// `future`'s output, polled until ready, which returns once `future` is dropped.
fn run<F: Future>(future: F) -> F::Output {
	let mut future = pin!(future);
	let mut cx = Context::from_waker(Waker::noop());
	loop {
		if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
			return output;
		}
	}
}

fn timeout(error: Error) -> &'static str {
	match error {
		Error::Overflow => "timeout",
		_ => unreachable!("within fails only by its deadline"),
	}
}

fn main() {
	match run(within(3, Countdown::new("value", 2, 7u32))) {
		Ok(value) => println!("value ok {value}"),
		Err(error) => println!("value {}", timeout(error)),
	}
	match run(within(2, Countdown::new("late", 1000, 1u32))) {
		Ok(value) => println!("late ok {value}"),
		Err(error) => println!("late {}", timeout(error)),
	}
	match run(within(1, Countdown::new("text", 2, String::from("moved")))) {
		Ok(text) => println!("text ok {text}"),
		Err(error) => println!("text {}", timeout(error)),
	}
	match run(within(0, Countdown::new("unit", 1, ()))) {
		Ok(()) => println!("unit ok"),
		Err(error) => println!("unit {}", timeout(error)),
	}
	println!("awaited ok {}", run(awaited(Countdown::new("awaited", 2, 9u32))));
	run(awaited(Countdown::new("awaited unit", 2, ())));
	println!("awaited unit ok");
	println!("nested ok {}", run(awaited(awaited(Countdown::new("nested", 2, 4u32)))));
	println!("sent ok {}", run(awaited_send(Countdown::new("sent", 2, 6u32))));
	println!(
		"both ok {}",
		run(both(
			Countdown::new("first", 2, String::from("dropped")),
			Countdown::new("second", 1, 5u32)
		))
	);
	// An input that fails: its error is the input's own, apart from the deadline's, as a
	// C++ input's exception reaches `then`'s error callback.
	match run(within(3, Countdown::new("failed", 2, Err::<u32, &str>("boom")))) {
		Ok(Ok(value)) => println!("failed ok {value}"),
		Ok(Err(error)) => println!("failed error {error}"),
		Err(error) => println!("failed {}", timeout(error)),
	}
	match run(within(3, Countdown::new("got", 1, Err::<u32, &str>("boom")))) {
		Ok(Ok(value)) => println!("got ok {value}"),
		Ok(Err(error)) => println!("got error {error}"),
		Err(error) => println!("got {}", timeout(error)),
	}
}
