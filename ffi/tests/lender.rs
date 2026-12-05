//! A `Sync` view lent through `!Sync` lenders, as the runtime, `runtime/std/lib.rs`, checks
//! it: each use of the view pins the lenders, from any thread and for as long as a future
//! runs, and each refusal names what it met.

#[path = "../runtime/std/lib.rs"]
#[allow(dead_code, unused_imports, reason = "the test drives the borrows alone")]
#[allow(
	clippy::all,
	unexpected_cfgs,
	reason = "the runtime is linted, and its features declared, as the glue's crate"
)]
mod rt;

use rt::{Object, SharedArc, Status};
use std::cell::Cell;
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::sync::mpsc;
use std::task::{Context, Poll, Waker};

type Root = Object<(Cell<u32>, (Cell<u32>, u32))>;
type Middle = Object<(Cell<u32>, u32)>;
type View = Object<u32>;
const WHAT: &str = "lent future";

/// A `!Sync` root lending a `!Sync` middle, which lends two `Sync` views of one field.
struct Chain {
	root: *const std::ffi::c_void,
	middle: *const std::ffi::c_void,
	views: [*const std::ffi::c_void; 2],
}

impl Chain {
	fn new() -> Self {
		let root = Root::new((Cell::new(0), (Cell::new(0), 7)));
		// SAFETY: each handle stays live until `free`, and each view points into its lender.
		unsafe {
			let value = Root::borrow_local(root, WHAT).unwrap();
			let middle = Middle::lent(&value.1, Root::lender_local(root, WHAT));
			drop(value);
			let value = Middle::borrow_local(middle, WHAT).unwrap();
			let views = [(); 2].map(|()| View::lent(&value.1, Middle::lender_local(middle, WHAT)));
			drop(value);
			Self { root, middle, views }
		}
	}

	/// Whether no borrow holds any handle.
	fn settled(&self) -> bool {
		// SAFETY: the handles are live.
		unsafe {
			!Root::borrowed(self.root, WHAT)
				&& !Middle::borrowed(self.middle, WHAT)
				&& self.views.iter().all(|&view| !View::borrowed(view, WHAT))
		}
	}

	fn free(self) {
		// SAFETY: freed once, views before their lenders.
		unsafe {
			for view in self.views {
				View::free(view);
			}
			Middle::free(self.middle);
			Root::free(self.root);
		}
	}
}

/// A future reading the views it borrowed once polled twice.
fn read(views: Vec<SharedArc<u32>>) -> Pin<Box<dyn Future<Output = u32> + Send>> {
	Box::pin(async move {
		let mut polled = false;
		poll_fn(|_| match std::mem::replace(&mut polled, true) {
			true => Poll::Ready(()),
			false => Poll::Pending,
		})
		.await;
		views.iter().map(|view| **view).sum()
	})
}

fn poll<F: Future + ?Sized>(future: Pin<&mut F>) -> Poll<F::Output> {
	future.poll(&mut Context::from_waker(Waker::noop()))
}

/// Run `f` on another thread, returning what it does.
fn elsewhere<T: Send>(f: impl FnOnce() -> T + Send) -> T {
	std::thread::scope(|scope| scope.spawn(f).join().unwrap())
}

#[test]
fn views_pin_lenders_across_threads() {
	let chain = Chain::new();
	let [first, second] = chain.views;
	// SAFETY: the handles are live until `free`.
	unsafe {
		for cancel in [false, true] {
			// Two views of one lender in one future, and a second future on one of them.
			let mut both = read(vec![
				View::borrow_arc(first, WHAT).unwrap(),
				View::borrow_arc(second, WHAT).unwrap(),
			]);
			let mut one = read(vec![View::borrow_arc(second, WHAT).unwrap()]);
			assert_eq!(elsewhere(|| poll(both.as_mut())), Poll::Pending);
			assert_eq!(poll(one.as_mut()), Poll::Pending);

			// Calls on the views go on, on any thread, while the lenders stay pinned.
			assert_eq!(*View::borrow(first, WHAT).unwrap(), 7);
			let first_id = first as usize;
			assert_eq!(elsewhere(|| *View::borrow(first_id as *const _, WHAT).unwrap()), 7);
			assert!(matches!(Root::borrow_local(chain.root, WHAT), Err(Status::Exclusive)));
			assert!(matches!(
				Middle::borrow_local(chain.middle, WHAT),
				Err(Status::Exclusive)
			));
			assert!(matches!(Root::borrow_mut(chain.root, WHAT), Err(Status::Borrowed)));
			assert!(matches!(
				Root::close(chain.root, WHAT, None::<fn()>),
				Err(Status::Borrowed)
			));

			elsewhere(move || {
				assert_eq!(poll(one.as_mut()), Poll::Ready(7));
				drop(one);
			});
			assert!(matches!(Root::borrow_local(chain.root, WHAT), Err(Status::Exclusive)));
			elsewhere(move || {
				if !cancel {
					assert_eq!(poll(both.as_mut()), Poll::Ready(14));
				}
				drop(both);
			});
			assert!(chain.settled());
			assert!(Root::borrow_local(chain.root, WHAT).is_ok());
			assert!(Middle::borrow_local(chain.middle, WHAT).is_ok());
		}
	}
	chain.free();
}

#[test]
fn pin_refusals_name_the_conflict() {
	let chain = Chain::new();
	let [view, _] = chain.views;
	// SAFETY: the handles are live until `free`.
	unsafe {
		// A local borrow on this thread, of the root or the middle.
		let busy = Root::borrow_local(chain.root, WHAT).unwrap();
		assert!(matches!(View::borrow_arc(view, WHAT), Err(Status::Borrowed)));
		assert!(matches!(View::borrow(view, WHAT), Err(Status::Borrowed)));
		drop(busy);
		let busy = Middle::borrow_local(chain.middle, WHAT).unwrap();
		assert!(matches!(View::borrow_arc(view, WHAT), Err(Status::Borrowed)));
		drop(busy);
		assert!(chain.settled());

		// A local borrow on another thread.
		let (root, middle) = (chain.root as usize, chain.middle as usize);
		for lender in [root, middle] {
			let (held, release) = (mpsc::channel(), mpsc::channel::<()>());
			std::thread::scope(|scope| {
				scope.spawn(move || {
					let root_busy = (lender == root).then(|| Root::borrow_local(root as *const _, WHAT).unwrap());
					let middle_busy =
						(lender == middle).then(|| Middle::borrow_local(middle as *const _, WHAT).unwrap());
					held.0.send(()).unwrap();
					release.1.recv().unwrap();
					drop((root_busy, middle_busy));
				});
				held.1.recv().unwrap();
				assert!(matches!(View::borrow_arc(view, WHAT), Err(Status::Thread)));
				release.0.send(()).unwrap();
			});
		}
		assert!(chain.settled());

		// An exclusive borrow of the root, which changes nothing, so the views stay valid.
		let busy = Root::borrow_mut(chain.root, WHAT).unwrap();
		assert!(matches!(View::borrow_arc(view, WHAT), Err(Status::Exclusive)));
		drop(busy);
		assert_eq!(*View::borrow_arc(view, WHAT).unwrap(), 7);

		// A change through the root outlives the views.
		*Root::borrow_mut(chain.root, WHAT).unwrap().0.get_mut() = 1;
		assert!(matches!(View::borrow_arc(view, WHAT), Err(Status::Outlived)));
		assert!(matches!(View::borrow(view, WHAT), Err(Status::Outlived)));
		assert!(chain.settled());
	}
	chain.free();
}
