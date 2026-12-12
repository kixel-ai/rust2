//! A `Sync` view lent through `!Sync` lenders, as the runtime, `std/lib.rs`, checks
//! it: each use of the view pins the lenders, from any thread and for as long as a future
//! runs, beside a thread's local borrows of them, and each refusal names what it met.

#[path = "../std/lib.rs"]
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

			// Calls on the views go on, on any thread, while the lenders stay pinned, and so
			// do shared ones on the lenders, as `&root` beside a `&u32` sent away does.
			assert_eq!(*View::borrow(first, WHAT).unwrap(), 7);
			let first_id = first as usize;
			assert_eq!(elsewhere(|| *View::borrow(first_id as *const _, WHAT).unwrap()), 7);
			assert_eq!(Root::borrow_local(chain.root, WHAT).unwrap().1.1, 7);
			assert_eq!(Middle::borrow_local(chain.middle, WHAT).unwrap().1, 7);
			assert!(matches!(Root::borrow_mut(chain.root, WHAT), Err(Status::Borrowed)));
			assert!(matches!(
				Root::close(chain.root, WHAT, None::<fn()>),
				Err(Status::Borrowed)
			));

			elsewhere(move || {
				assert_eq!(poll(one.as_mut()), Poll::Ready(7));
				drop(one);
			});
			assert!(matches!(Root::borrow_mut(chain.root, WHAT), Err(Status::Borrowed)));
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
		// A local borrow on this thread, of the root or the middle, holds beside the view's
		// pins: `let r = &root; let v = &r.1.1; (r.0.get(), *v)`.
		let busy = Root::borrow_local(chain.root, WHAT).unwrap();
		assert_eq!(*View::borrow_arc(view, WHAT).unwrap(), 7);
		assert_eq!(*View::borrow(view, WHAT).unwrap(), 7);
		drop(busy);
		let busy = Middle::borrow_local(chain.middle, WHAT).unwrap();
		assert_eq!(*View::borrow_arc(view, WHAT).unwrap(), 7);
		drop(busy);
		assert!(chain.settled());

		// And on another thread, as `v` sent there does.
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
				assert_eq!(*View::borrow_arc(view, WHAT).unwrap(), 7);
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

mod home {
	//! A call lent to a home acts as its caller for the handles it borrows, as the runtime,
	//! `std/lib.rs`, checks them: the caller's own borrow of a value that is not `Sync`
	//! admits the call's, and a home waiting on a call it made, which acts as the home, runs
	//! another thread's call as that thread, which the borrow the waited-on call holds refuses.
	//! A value that is not `Send` is used on its home alone, so its borrows there share one id.

	use super::rt::{Object, Raised, Status, Thread, Unsent};
	use std::cell::Cell;
	use std::ffi::c_void;
	use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
	use std::sync::mpsc;

	/// A value that is `Send` but not `Sync`, borrowed on one thread at a time.
	type Counter = Object<Cell<u32>>;
	const WHAT: &str = "counter";

	/// Borrow the counter and add one, or say what refused it.
	///
	/// # Safety
	/// `counter` is a live handle.
	unsafe fn bump(counter: *const c_void) -> Result<u32, Status> {
		// SAFETY: the caller's contract.
		let value = unsafe { Counter::borrow_local(counter, WHAT) }?;
		value.set(value.get() + 1);
		Ok(value.get())
	}

	/// A thread holding a borrow of a value calls a home that borrows it too: the call acts as
	/// the thread, so Rust's reborrow on one thread passes.
	#[test]
	fn a_call_on_a_home_shares_its_callers_borrow() {
		let counter = Counter::new(Cell::new(0));
		let home = Thread::home();
		// SAFETY: the handle is live until freed below.
		let held = unsafe { Counter::borrow_local(counter, WHAT) }.unwrap();
		// SAFETY: a home; this waits for the call, which uses the live handle.
		let bumped = unsafe { home.run(|| bump(counter)) };
		assert!(
			matches!(bumped, Ok(1)),
			"the caller's own borrow refused its call on a home"
		);
		drop(held);
		Thread::release(home);
		// SAFETY: freed once, with no borrow left.
		unsafe { Counter::free(counter) };
	}

	/// A call on home `a` holds a borrow and waits on home `b`, which acts as the caller and
	/// borrows it again, while another thread's call reaches `a`: `a` runs it meanwhile, as
	/// that thread, so it meets the borrow and is refused rather than racing `b`'s.
	#[test]
	fn a_waiting_home_runs_another_callers_call_as_that_caller() {
		let counter = Counter::new(Cell::new(0));
		let (a, b) = (Thread::home(), Thread::home());
		let (ready, on_ready) = mpsc::channel();
		let (tried, on_tried) = mpsc::channel();
		std::thread::scope(|scope| {
			let other = {
				let a = a.clone();
				let counter = counter as usize;
				scope.spawn(move || {
					on_ready.recv().unwrap();
					// SAFETY: a home; this waits for the call, which uses the live handle.
					let bumped = unsafe { a.run(|| bump(counter as *const c_void)) };
					tried.send(bumped).unwrap();
					Thread::release(a);
				})
			};
			// SAFETY: homes; each call waits on the one it lends, and uses the live handle.
			let (outer, inner, refused) = unsafe {
				a.run(|| {
					let held = Counter::borrow_local(counter, WHAT).unwrap();
					let (inner, refused) = b.run(|| {
						let inner = bump(counter);
						ready.send(()).unwrap();
						(inner, on_tried.recv().unwrap())
					});
					drop(held);
					(bump(counter), inner, refused)
				})
			};
			other.join().unwrap();
			assert!(
				matches!(inner, Ok(1)),
				"a call acting as its caller refused the caller's borrow"
			);
			assert!(
				matches!(refused, Err(Status::Thread)),
				"a waiting home ran another thread's call as itself: {refused:?}"
			);
			assert!(matches!(outer, Ok(2)));
		});
		Thread::release(a);
		Thread::release(b);
		// SAFETY: freed once, with no borrow left.
		unsafe { Counter::free(counter) };
	}

	/// A value that is neither `Send` nor `Sync`, used on its home alone.
	type Pinned = Object<Unsent<Cell<u32>>>;

	/// A call on home `a` holds a borrow of a value `a` owns and waits on home `b`, while
	/// another thread's call reaches `a` and borrows it too: both run on `a`, which Rust allows,
	/// so the second passes, whichever thread each acts as.
	#[test]
	fn a_waiting_home_shares_its_own_values_borrow() {
		let (a, b) = (Thread::home(), Thread::home());
		// SAFETY: a home; this waits for the call.
		let pinned = unsafe { a.run(|| Pinned::unsent(Cell::new(0)) as usize) } as *const c_void;
		let (ready, on_ready) = mpsc::channel();
		let (tried, on_tried) = mpsc::channel();
		std::thread::scope(|scope| {
			let other = {
				let a = a.clone();
				let pinned = pinned as usize;
				scope.spawn(move || {
					on_ready.recv().unwrap();
					// SAFETY: a home, which owns the live handle; this waits for the call.
					let bumped = unsafe {
						a.run(|| {
							let value = Pinned::borrow_local(pinned as *const c_void, WHAT)?;
							value.set(value.get() + 1);
							Ok::<_, Status>(value.get())
						})
					};
					tried.send(bumped).unwrap();
					Thread::release(a);
				})
			};
			// SAFETY: homes; each call waits on the one it lends, and `a` owns the live handle.
			let bumped = unsafe {
				a.run(|| {
					let held = Pinned::borrow_local(pinned, WHAT).unwrap();
					let bumped = b.run(|| {
						ready.send(()).unwrap();
						on_tried.recv().unwrap()
					});
					drop(held);
					bumped
				})
			};
			other.join().unwrap();
			assert!(
				matches!(bumped, Ok(1)),
				"a home refused its own value's shared borrow: {bumped:?}"
			);
		});
		// SAFETY: freed once, on its home, with no borrow left.
		unsafe { a.run(|| Pinned::free(pinned)) };
		Thread::release(a);
		Thread::release(b);
	}

	/// A failed check unwinding out of a call on a home, as a Kotlin closure's, unwinds on in
	/// the thread waiting on it, through a home waiting in turn, which then serves the next.
	#[test]
	fn a_raised_check_unwinds_to_the_waiter() {
		fn raise() -> u32 {
			assert!(Thread::carries(), "a home's call carries what it raises");
			resume_unwind(Box::new(Raised(Box::new(7u32))))
		}
		let (a, b) = (Thread::home(), Thread::home());
		// SAFETY: homes, and the calls capture only the homes, which are `Sync`.
		let caught = catch_unwind(AssertUnwindSafe(|| unsafe { a.run(|| b.run(raise)) }));
		let raised = caught
			.expect_err("the check unwinds to the caller")
			.downcast::<Raised>();
		assert_eq!(raised.expect("as raised").0.downcast_ref::<u32>(), Some(&7));
		assert!(!Thread::carries(), "the caller is no home");
		// SAFETY: as above.
		assert_eq!(unsafe { a.run(|| b.run(|| 1)) }, 1, "the homes serve the next call");
		Thread::release(a);
		Thread::release(b);
	}

	/// A home a call took is given back however the call ends, so the next call takes it again.
	#[test]
	fn a_home_is_given_back_after_a_raised_check() {
		// SAFETY: the calls capture nothing.
		let first = unsafe { Thread::on_home(|| std::thread::current().id()) };
		let caught = catch_unwind(|| unsafe { Thread::on_home(|| resume_unwind(Box::new(Raised(Box::new(()))))) });
		assert!(caught.is_err_and(|raised| raised.is::<Raised>()));
		// SAFETY: as above.
		let again = unsafe { Thread::on_home(|| std::thread::current().id()) };
		assert_eq!(first, again, "the home went idle once the call unwound");
	}
}
