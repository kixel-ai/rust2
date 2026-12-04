use rust2_std::{Object, Status};
use std::cell::Cell;
use std::future::{Future, poll_fn};
use std::task::{Context, Poll, Waker};

#[test]
fn future_holds_local_lenders_across_threads() {
	type Root = Object<(Cell<u32>, (Cell<u32>, u32))>;
	type Middle = Object<(Cell<u32>, u32)>;
	type View = Object<u32>;
	let what = "lent future";
	let root = Root::new((Cell::new(0), (Cell::new(0), 7)));
	// SAFETY: each handle stays live until the end, and each view points into its lender.
	unsafe {
		let value = Root::borrow_local(root, what).unwrap();
		let middle = Middle::lent(&value.1, Root::lender_local(root, what));
		drop(value);
		let value = Middle::borrow_local(middle, what).unwrap();
		let view = View::lent(&value.1, Middle::lender_local(middle, what));
		drop(value);

		let busy = Root::borrow_local(root, what).unwrap();
		assert!(matches!(View::borrow_arc(view, what), Err(Status::Borrowed)));
		assert!(!Middle::borrowed(middle, what));
		assert!(!View::borrowed(view, what));
		drop(busy);

		for cancel in [false, true] {
			let borrowed = View::borrow_arc(view, what).unwrap();
			assert!(matches!(Root::borrow_local(root, what), Err(Status::Exclusive)));
			assert!(matches!(Middle::borrow_local(middle, what), Err(Status::Exclusive)));
			let future = async move {
				let mut polled = false;
				poll_fn(|_| {
					if std::mem::replace(&mut polled, true) {
						Poll::Ready(())
					} else {
						Poll::Pending
					}
				})
				.await;
				*borrowed
			};
			let mut future = std::thread::spawn(move || {
				let mut future = Box::pin(future);
				assert_eq!(
					future.as_mut().poll(&mut Context::from_waker(Waker::noop())),
					Poll::Pending
				);
				future
			})
			.join()
			.unwrap();
			std::thread::spawn(move || {
				if !cancel {
					assert_eq!(
						future.as_mut().poll(&mut Context::from_waker(Waker::noop())),
						Poll::Ready(7)
					);
				}
				drop(future);
			})
			.join()
			.unwrap();
			assert!(Root::borrow_local(root, what).is_ok());
			assert!(Middle::borrow_local(middle, what).is_ok());
		}

		*Root::borrow_mut(root, what).unwrap().0.get_mut() = 1;
		assert!(matches!(View::borrow_arc(view, what), Err(Status::Outlived)));
		assert!(!Root::borrowed(root, what));
		assert!(!Middle::borrowed(middle, what));
		assert!(!View::borrowed(view, what));

		View::free(view);
		Middle::free(middle);
		Root::free(root);
	}
}
