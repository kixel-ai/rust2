//! A source can be callback-scoped even when its handle came from a separate export.

use rust2_std::{Object, Status};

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
