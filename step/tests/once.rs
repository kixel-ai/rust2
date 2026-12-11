//! [`Tests::once`] as a run of test processes shares it.

use std::sync::OnceLock;

use rust2_step::{Tests, caught};

static TESTS: Tests = rust2_step::tests!("rust2-step");

/// A shared build that panics fails each test that waits on it with its message, without
/// running again: a fresh cell stands in for another test process of the run.
#[test]
fn once_fails_waiters() {
	let name = "once-fails-waiters";
	let first = OnceLock::<u32>::new();
	let failed = caught(|| *TESTS.once(&first, name, || panic!("the build broke")));
	let message = failed.err().and_then(|p| p.downcast::<&str>().ok());
	assert_eq!(message.as_deref(), Some(&"the build broke"));
	for _ in 0..3 {
		let waiter = OnceLock::<u32>::new();
		let failed = caught(|| *TESTS.once(&waiter, name, || panic!("a waiter ran the build again")));
		let message = *failed.unwrap_err().downcast::<String>().unwrap();
		assert_eq!(
			message,
			format!("the shared build `{name}` failed earlier in this run:\nthe build broke")
		);
	}
	// One that succeeds is read back as it was made.
	let name = "once-made";
	assert_eq!(*TESTS.once(&OnceLock::<u32>::new(), name, || 7), 7);
	assert_eq!(*TESTS.once(&OnceLock::<u32>::new(), name, || panic!("ran again")), 7);
}
