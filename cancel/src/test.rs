use super::*;
use std::task::Waker;

#[test]
fn drops_before_check_and_starts_fresh() {
	struct Restore<'a>(&'a mut usize);
	impl Drop for Restore<'_> {
		fn drop(&mut self) {
			assert!(!std::thread::panicking());
			*self.0 += 10;
		}
	}
	let mut observed = vec![];
	{
		let mut sweep = pin!(check(
			|| 0,
			async |state| {
				assert_eq!(*state, 0);
				let guard = Restore(state);
				poll_fn(|cx| {
					*guard.0 += 1;
					if *guard.0 == 3 {
						Poll::Ready(())
					} else {
						cx.waker().wake_by_ref();
						Poll::Pending
					}
				})
				.await;
			},
			async |state| observed.push(*state)
		));
		let mut cx = Context::from_waker(Waker::noop());
		while sweep.as_mut().poll(&mut cx).is_pending() {
			assert!(ACTIVE.take().is_none());
		}
	}
	assert_eq!(observed, [11, 12]);
}

#[test]
fn poll_scope_survives_migration_and_unwind() {
	let mut future = Box::pin(poll_fn(|_| {
		__rust2_cancel_probe("leaf");
		Poll::<()>::Pending
	}));
	let mut cx = Context::from_waker(Waker::noop());
	assert_eq!(poll(future.as_mut(), &mut cx), Poll::Ready(Err(vec!["leaf"])));
	__rust2_cancel_probe("background");
	std::thread::spawn(move || {
		let mut cx = Context::from_waker(Waker::noop());
		assert_eq!(poll(future.as_mut(), &mut cx), Poll::Ready(Err(vec!["leaf"])));
	})
	.join()
	.unwrap();
	assert!(
		std::panic::catch_unwind(|| {
			let future = pin!(poll_fn(|_| -> Poll<()> { panic!("inside poll") }));
			let _ = poll(future, &mut Context::from_waker(Waker::noop()));
		})
		.is_err()
	);
	assert!(ACTIVE.take().is_none());
}
