use std::task::{Context, Poll, Waker};

#[test]
fn native() {
	// Native copies complete inline.
	let mut report = std::pin::pin!(rust2_web_harness::report());
	let Poll::Ready((text, _)) = report.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
		panic!("native copy unexpectedly suspended");
	};
	assert_eq!(text, include_str!("../expected/report.txt"));
}
