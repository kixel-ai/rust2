//! Retained borrows through lent handles.

use rust2_std::{Future, Object, PENDING, Status, Waker};
use std::cell::Cell;
use std::ptr::null_mut;

#[test]
fn derived_sources_keep_callback_scope() {
	let mut value = 0_u32;
	Object::lend_mut(&mut value, "callback", |source| {
		// SAFETY: every handle is used as its own type and only during the callback.
		unsafe {
			let shared = Object::<u32>::borrow(source, "source").unwrap();
			let child = Object::lent(&*shared, Object::<u32>::lender(source, "source"));
			assert!(matches!(
				Object::<u32>::retainable(child, "child"),
				Err(Status::Borrowed)
			));
			Object::<u32>::free(child);
			drop(shared);

			let exclusive = Object::<u32>::borrow_mut_arc(source, "source").unwrap();
			let child = Object::holding((), Some(exclusive.loan()));
			assert!(matches!(
				Object::<()>::retainable(child, "child"),
				Err(Status::Borrowed)
			));
			Object::<()>::free(child);
		}
	});
}

#[test]
fn future_through_a_shared_view_holds_its_local_lender_exclusively() {
	type Source = (Cell<u32>, (u32,));
	let source = Object::new((Cell::new(0), (41_u32,)));
	// SAFETY: these are live handles of their named types. Each lent handle
	// refers to a field of the value held by its lender.
	unsafe {
		let local = Object::<Source>::borrow_local(source, "source").unwrap();
		let view = Object::lent(&local.1, Object::<Source>::lender_local(source, "source"));
		drop(local);
		let shared = Object::<(u32,)>::borrow(view, "view").unwrap();
		let value = Object::lent(&shared.0, Object::<(u32,)>::lender(view, "view"));
		drop(shared);

		let held = Object::<u32>::borrow_arc(value, "value").unwrap();
		let future = Future::new(
			async move {
				assert_eq!(*held, 41);
				std::future::pending::<()>().await;
				drop(held);
			},
			|(), _, _| unreachable!("the future stays pending until cancellation"),
		) as usize;
		let source_status = Object::<Source>::borrow_local(source, "source").err();
		let poll = std::thread::spawn(move || {
			Future::poll(
				future as *mut Future,
				Waker {
					wake: None,
					drop: None,
					data: null_mut(),
				},
				&[],
				null_mut(),
				null_mut(),
				"poll",
			)
		})
		.join()
		.unwrap();
		std::thread::spawn(move || Future::free(future as *mut Future))
			.join()
			.unwrap();

		let local = Object::<Source>::borrow_local(source, "source").unwrap();
		assert_eq!(local.1.0, 41);
		drop(local);
		Object::<u32>::free(value);
		Object::<(u32,)>::free(view);
		Object::<Source>::free(source);
		assert_eq!(poll, PENDING);
		assert_eq!(source_status, Some(Status::Exclusive));
	}
}
