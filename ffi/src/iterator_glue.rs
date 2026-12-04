// Embedded in a generated glue crate.
use std::marker::PhantomData;
use std::ops::Deref;

use super::rt;

pub(super) struct OnHome<B> {
	_home: rt::IteratorHome,
	borrow: B,
}

impl<B: Deref> Deref for OnHome<B> {
	type Target = B::Target;

	fn deref(&self) -> &Self::Target {
		&self.borrow
	}
}

/// Keep the home route until just before its source borrow ends.
pub(super) unsafe fn on_home<T, B: Deref<Target = T>>(
	handle: *const std::ffi::c_void,
	local: bool,
	what: &str,
	borrow: B,
) -> OnHome<B> {
	// SAFETY: the glue just acquired this borrow of the live handle. The fields drop in order.
	let home = unsafe { rt::Object::<T>::iterator_home(handle, local, what) };
	OnHome { _home: home, borrow }
}

/// Drop the iterator before releasing any objects it borrows.
pub(super) struct Holding<I, H>(pub(super) I, pub(super) H);

impl<I: Iterator, H> Iterator for Holding<I, H> {
	type Item = I::Item;

	fn next(&mut self) -> Option<Self::Item> {
		self.0.next()
	}
}

/// A returned iterator's Rust type is hidden behind its binding operations.
pub(super) trait Returned<N, C> {
	fn next(&mut self) -> N;
	fn collect(self: Box<Self>) -> C;
}

pub(super) fn returning<I, N, C>(source: I, next: fn(&mut I) -> N, collect: fn(I) -> C) -> impl Returned<N, C> {
	struct Operations<I, N, C> {
		source: I,
		next: fn(&mut I) -> N,
		collect: fn(I) -> C,
	}
	impl<I, N, C> Returned<N, C> for Operations<I, N, C> {
		fn next(&mut self) -> N {
			(self.next)(&mut self.source)
		}

		fn collect(self: Box<Self>) -> C {
			(self.collect)(self.source)
		}
	}
	Operations { source, next, collect }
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
