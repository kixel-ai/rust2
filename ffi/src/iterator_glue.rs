// Embedded in a generated glue crate.
use std::marker::PhantomData;
use std::ops::Deref;

use super::rt;

/// Drop the iterator before releasing any objects it borrows.
pub(super) struct Holding<I, H>(pub(super) I, pub(super) H);

impl<I: Iterator, H> Iterator for Holding<I, H> {
	type Item = I::Item;

	fn next(&mut self) -> Option<Self::Item> {
		self.0.next()
	}
}

/// A shared borrow of a thread-local value, with an owning reference to its handle.
pub(super) struct Local<T: 'static> {
	borrow: rt::Local<'static, T>,
	_lender: rt::Lender,
	_thread: PhantomData<*mut ()>,
}

impl<T> Deref for Local<T> {
	type Target = T;

	fn deref(&self) -> &T {
		&self.borrow
	}
}

/// Borrow a live handle for as long as its iterator keeps it.
pub(super) unsafe fn local<T: Send + 'static>(
	handle: *const std::ffi::c_void,
	what: &str,
) -> Result<Local<T>, rt::Status> {
	// SAFETY: the caller holds a live handle, and the lender keeps it alive until the
	// borrow drops. Local can only be used and dropped on the borrowing thread.
	unsafe {
		let lender = rt::Object::<T>::lender_local(handle, what);
		let borrow = rt::Object::<T>::borrow_local(handle, what)?;
		Ok(Local {
			borrow,
			_lender: lender,
			_thread: PhantomData,
		})
	}
}
