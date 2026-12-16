use std::task::{Context, Poll, Waker};

#[test]
fn native() {
	// Native copies complete inline.
	let mut report = std::pin::pin!(rust2_web_harness::report());
	let Poll::Ready((text, _, video)) = report.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
		panic!("native copy unexpectedly suspended");
	};
	for run in video {
		let codec = run.config.codec.to_string();
		let mut replay = std::pin::pin!(rust2_web_harness::video::reference(
			&codec,
			run.config.description.unwrap().to_vec(),
			run.packets.into_iter().map(|c| c.data.to_vec()).collect(),
		));
		assert!(replay.as_mut().poll(&mut Context::from_waker(Waker::noop())).is_ready());
	}
	assert_eq!(text, include_str!("../expected/report.txt"));
}
