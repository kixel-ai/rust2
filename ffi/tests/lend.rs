//! A model check of the runtime's lender nodes, `std/lend.rs`, under loom: a borrow
//! naming a node checks it while its lender closes, its node is freed, and a new value takes
//! the node, in one mode of lock, a `Sync` value's count. A use reads the lender's value only
//! while it stands, so it never races the value's drop, and never mistakes the new value's
//! node for its lender, whose epoch moved on. Each value is a loom cell, which fails the
//! model on any access the check let race.

use loom::cell::UnsafeCell;
use loom::sync::atomic::{self, AtomicUsize};
use loom::thread::{self, yield_now};

pub use loom::sync::Arc;

/// Wait out another thread's step, which loom must schedule, as `borrow.rs`'s model does.
fn relax(spins: &mut u32) {
	*spins += 1;
	if *spins > 1 {
		loom::skip_branch();
	}
	yield_now();
}

/// The runtime's refusals, of which the borrow state returns these.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
	Moved,
	Exclusive,
	Borrowed,
	Thread,
	Outlived,
}

/// How many nodes a thread takes from the pool at once: few, as loom explores each one's
/// atomics.
const NODES: usize = 2;

/// Whether the process is exiting, as `std/lib.rs`'s off Windows: no model here exits.
fn exiting() -> bool {
	false
}

/// The runtime's record of a thread, which a node of a value that is not `Send` keeps: none
/// here.
pub struct Thread;

/// loom's thread locals, which it never drops here: the main thread's would drop as loom
/// shuts the run down, after its statics, so a thread's kept nodes go unused past its end.
/// loom's macro takes no `const` initializer, which is only std's hint.
macro_rules! thread_local {
	($(#[$attr:meta])* static $name:ident: $t:ty = const { $($init:tt)* }) => {
		loom::thread_local!(static $name: std::mem::ManuallyDrop<$t> = std::mem::ManuallyDrop::new($($init)*));
	};
}

loom::lazy_static! {
	/// The free nodes, made anew each run as loom's statics are.
	static ref FREE: loom::sync::Mutex<Vec<&'static lend::Node>> = loom::sync::Mutex::new(Vec::new());
}

/// The runtime's lock in a static, which loom makes anew each run in [`FREE`].
pub struct StaticMutex<T>(std::marker::PhantomData<T>);

impl<T> StaticMutex<T> {
	pub const fn new(value: T) -> Self {
		// The runtime's static starts empty, as loom's does.
		std::mem::forget(value);
		Self(std::marker::PhantomData)
	}

	pub fn lock(&self) -> std::sync::LockResult<loom::sync::MutexGuard<'static, Vec<&'static lend::Node>>> {
		FREE.lock()
	}
}

#[path = "../std/borrow.rs"]
#[allow(dead_code, reason = "the model drives part of what the runtime uses")]
mod borrow;
#[path = "../std/lend.rs"]
#[allow(dead_code, reason = "the model drives part of what the runtime uses")]
mod lend;
#[path = "loom/verdict.rs"]
mod verdict;

use borrow::{EXCLUSIVE, TAKEN, Table};
use lend::{Lend, Live, Node};

/// A value and its node, and the table its shared borrows may go to.
struct Value {
	node: &'static Node,
	/// What the value holds: `u64::MAX` once dropped.
	value: UnsafeCell<u64>,
	table: &'static Table<'static>,
}

impl Value {
	fn new(value: u64, table: &'static Table<'static>) -> Arc<Self> {
		Arc::new(Self {
			node: Node::make(0, 0, Live::default()),
			value: UnsafeCell::new(value),
			table,
		})
	}

	/// A borrow lent from the value now.
	fn lend(&self) -> Lend {
		Lend::owned(self.node, false)
	}

	/// Drop the value, as a binding's close does, then give its node back: false if a use
	/// held it.
	fn close(&self) -> bool {
		match self.node.borrow.take(self.table, TAKEN) {
			Ok(()) => {}
			Err(Status::Borrowed) => return false,
			Err(status) => panic!("a close met {status:?}"),
		}
		self.node.bump();
		self.value.with_mut(|value| unsafe { *value = u64::MAX });
		// SAFETY: the close took the lock, and the value is gone.
		unsafe { self.node.free() };
		true
	}

	/// Add one to the value under an exclusive borrow, if granted.
	fn write(&self) -> Result<(), Status> {
		self.node.borrow.take(self.table, EXCLUSIVE)?;
		self.node.bump();
		self.value.with_mut(|value| unsafe { *value += 1 });
		self.node.borrow.set(0);
		Ok(())
	}
}

/// Read what `lend` names in `value`, as a use of a borrow lent from it does: check the
/// node stands, hold it shared, and check again before reading.
fn read(lend: Lend, value: &Value, column: usize) -> Option<u64> {
	if !lend.stands() {
		return None;
	}
	let listed = lend.node().unwrap().0.borrow.share(Some(value.table), || column).ok()?;
	let read = lend.stands().then(|| value.value.with(|value| unsafe { *value }));
	lend.node().unwrap().0.borrow.unshare(value.table, column, listed);
	read
}

/// A table of `columns` columns of one row each, leaked as its nodes are.
fn table(columns: usize) -> &'static Table<'static> {
	let slots: &'static [AtomicUsize] = Vec::leak((0..columns).map(|_| AtomicUsize::new(0)).collect());
	Box::leak(Box::new(Table::new(slots, 1)))
}

fn model(f: impl Fn() + Sync + Send + 'static) {
	let mut builder = loom::model::Builder::new();
	builder.preemption_bound = Some(3);
	builder.check(f);
}

/// A use of a borrow races its lender's close and the next value taking its node: it reads
/// the lender's value whole or not at all, and the next value's write races nothing, though
/// it may be refused while the stale use holds the node.
#[test]
fn stale_use_against_reuse() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let table = table(2);
		let lender = Value::new(7, table);
		let lend = lender.lend();
		let reader = {
			let lender = lender.clone();
			thread::spawn(move || read(lend, &lender, 1))
		};
		let next = match lender.close() {
			true => {
				let next = Value::new(0, table);
				// The node goes back to this thread, which takes it again.
				assert!(std::ptr::eq(next.node, lend.node().unwrap().0));
				Some(next.write().map(|()| next))
			}
			false => None,
		};
		let read = reader.join().unwrap();
		assert!(matches!(read, None | Some(7)), "read {read:?}");
		match next {
			// The lender was held, so the use read it.
			None => assert_eq!(read, Some(7)),
			Some(Ok(next)) => next.value.with(|value| assert_eq!(unsafe { *value }, 1)),
			// Only a stale use holding the reused node refuses its new value.
			Some(Err(status)) => assert_eq!(status, Status::Borrowed),
		}
	});
}

/// Two borrows of one lender, its `&mut self` use bumping its epoch meanwhile: each reads the
/// value it lent at, or nothing once it moved on.
#[test]
fn bumped_lender() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let table = table(2);
		let lender = Value::new(7, table);
		let lend = lender.lend();
		let readers: Vec<_> = (0..2)
			.map(|column| {
				let lender = lender.clone();
				thread::spawn(move || read(lend, &lender, column))
			})
			.collect();
		let wrote = lender.write();
		let reads: Vec<_> = readers.into_iter().map(|reader| reader.join().unwrap()).collect();
		for read in &reads {
			assert!(matches!(read, None | Some(7)), "read {read:?}");
		}
		if let Err(status) = wrote {
			// Refused while a use held the value, which that use then read.
			assert_eq!(status, Status::Borrowed);
			assert!(reads.contains(&Some(7)), "reads {reads:?}");
		}
		// A borrow lent before the write is gone once it passed.
		if wrote.is_ok() {
			assert_eq!(read(lend, &lender, 0), None);
		}
		let state = lender.node.borrow.state.load(atomic::Ordering::Relaxed);
		assert_eq!(state, 0);
	});
}

/// A handle release while another count keeps the object alive ends its loans.
/// Only a new publication makes the final release advance the epoch again.
#[test]
fn one_invalidation_per_published_epoch() {
	model(|| {
		let table = table(1);
		let value = Value::new(7, table);
		let initial = value.node.state();
		value.write().unwrap();
		assert_eq!(value.node.state(), initial);
		let first = value.lend();
		value.node.bump();
		assert!(!first.stands());
		let next = value.node.state();
		value.write().unwrap();
		assert_eq!(value.node.state(), next);
		let second = value.lend();
		assert!(value.close());
		let fresh = Value::new(0, table);
		assert!(std::ptr::eq(fresh.node, value.node));
		assert!(!second.stands());
		assert_eq!(fresh.node.state(), next + lend::EPOCH);
	});
}

/// A future finishing its exclusive use may race the caller releasing the
/// handle. Both end the same publication, while the future keeps the node live.
#[test]
fn release_races_the_end_of_a_future() {
	model(|| {
		let value = Value::new(7, table(1));
		let loan = value.lend();
		let future = value.clone();
		let done = thread::spawn(move || future.write());
		value.node.bump();
		done.join().unwrap().unwrap();
		assert!(!loan.stands());
		assert_eq!(value.node.state(), loan.state + lend::EPOCH);
	});
}

/// A writer starting before the first local loan must see its pin eligibility
/// through the lock, even though the loan is handed only to the pinner.
#[test]
fn first_local_loan_against_writer() {
	model(|| {
		let value = Value::new(7, table(1));
		let writer = value.clone();
		let write = thread::spawn(move || writer.write());
		if value.node.borrow.local(2).is_ok() {
			let loan = Lend::owned(value.node, true);
			value.node.borrow.set(0);
			let reader = value.clone();
			thread::spawn(move || {
				if reader.node.borrow.pin().is_ok() {
					if loan.stands() {
						// SAFETY: a pin on this epoch excludes mutation.
						reader.value.with(|ptr| unsafe { assert!(matches!(*ptr, 7 | 8)) });
					}
					reader.node.borrow.unpin();
				}
			})
			.join()
			.unwrap();
		}
		assert!(matches!(write.join().unwrap(), Ok(()) | Err(Status::Borrowed)));
	});
}
