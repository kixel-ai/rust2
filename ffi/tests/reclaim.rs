//! A model check of the runtime's borrows C holds, `std/refs.rs`, under loom. A use of
//! a `RefMut` reads its node while its lender moves on, a scan frees it, and a new `RefMut` of
//! another value takes it: the use holds what the node named only while it stood, and never
//! the new one in its place. And a use through a value's `&mut` loan races a direct use of the
//! value, which ends the loan: never both at once. And a thread's borrows that stay on it go
//! back to the pool once it exits, but for a `RefMut`'s that lent one. Each value is a loom
//! cell, which fails the model on any access the check let race.

use loom::cell::UnsafeCell;
use loom::sync::atomic::{self, AtomicBool, AtomicUsize};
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

/// The runtime's refusals, of which these models meet these.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
	Moved,
	Exclusive,
	Borrowed,
	Thread,
	Lent,
	Outlived,
}

/// How many nodes the pools make at once: few, as loom explores each one's atomics.
const NODES: usize = 2;

/// No thread's column of the table yet.
const NO_COLUMN: usize = usize::MAX;

/// Whether the process is exiting, as `std/lib.rs`'s off Windows: no model here exits.
fn exiting() -> bool {
	false
}

/// The runtime's record of a thread, which a value that is not `Send` keeps: none here.
pub struct Thread;

/// A thread's id slot, as the runtime's: its address is the thread's id, even and nonzero.
#[repr(align(2))]
struct IdSlot {
	exited: AtomicBool,
}

impl IdSlot {
	fn exited(&self) -> bool {
		self.exited.load(atomic::Ordering::Acquire)
	}
}

/// This thread's slot, as the runtime's: one per thread, never freed.
fn id_slot() -> &'static IdSlot {
	loom::thread_local!(static ID: &'static IdSlot = Box::leak(Box::new(IdSlot {
		exited: AtomicBool::new(false),
	})));
	ID.with(|id| *id)
}

/// The id of the thread a use runs on: the address of its slot, as the runtime's.
fn thread() -> usize {
	std::ptr::from_ref(id_slot()).addr()
}

/// Mark this thread exited, as the runtime's teardown does once what was queued for it ran.
fn exit() {
	id_slot().exited.store(true, atomic::Ordering::Release);
}

/// The id of the thread itself, which none here acts for another as.
fn os_thread() -> usize {
	thread()
}

/// The runtime's note that no node names a borrow's holder: none here.
fn unnamed(status: Status) -> Status {
	status
}

/// loom's thread locals, which it never drops here, as `lend.rs`'s model says.
macro_rules! thread_local {
	($(#[$attr:meta])* static $name:ident: $t:ty = const { $($init:tt)* }) => {
		loom::thread_local!(static $name: std::mem::ManuallyDrop<$t> = std::mem::ManuallyDrop::new($($init)*));
	};
	($(#[$attr:meta])* static $name:ident: $t:ty = $init:expr) => {
		loom::thread_local!(static $name: std::mem::ManuallyDrop<$t> = std::mem::ManuallyDrop::new($init));
	};
}

/// The runtime's lock in a static, which loom makes anew each run, one for each type of
/// value a static holds: each of the runtime's holds another.
pub struct StaticMutex<T>(std::marker::PhantomData<T>);

impl<T: Default + Send + 'static> StaticMutex<T> {
	pub const fn new(value: T) -> Self {
		// The runtime's statics start empty, as `T::default()` does.
		std::mem::forget(value);
		Self(std::marker::PhantomData)
	}

	pub fn lock(&self) -> std::sync::LockResult<loom::sync::MutexGuard<'static, T>> {
		type Statics = std::collections::HashMap<std::any::TypeId, &'static (dyn std::any::Any + Send + Sync)>;
		loom::lazy_static! {
			static ref STATICS: loom::sync::Mutex<Statics> = loom::sync::Mutex::new(Statics::new());
		}
		let mutex = *STATICS
			.lock()
			.unwrap()
			.entry(std::any::TypeId::of::<T>())
			.or_insert_with(|| Box::leak(Box::new(loom::sync::Mutex::new(T::default()))));
		mutex.downcast_ref::<loom::sync::Mutex<T>>().unwrap().lock()
	}
}

/// The runtime's table of shared borrows, made anew each run.
fn table() -> &'static borrow::Table<'static> {
	loom::lazy_static! {
		static ref TABLE: &'static borrow::Table<'static> = {
			let slots: &'static [AtomicUsize] = Vec::leak((0..2).map(|_| AtomicUsize::new(0)).collect());
			Box::leak(Box::new(borrow::Table::new(slots, 1)))
		};
	}
	*TABLE
}

#[path = "../std/borrow.rs"]
#[allow(dead_code, reason = "the model drives part of what the runtime uses")]
mod borrow;
#[path = "../std/lend.rs"]
#[allow(dead_code, reason = "the model drives part of what the runtime uses")]
mod lend;
#[path = "../std/refs.rs"]
#[allow(dead_code, reason = "the model drives part of what the runtime uses")]
mod refs;
#[path = "loom/verdict.rs"]
mod verdict;

use borrow::EXCLUSIVE;
use lend::{Lend, Live, Node};
use refs::{Ref, Use};

/// The borrows of a value's own node a use of a borrow lent from it takes, as the runtime's
/// `lib.rs` has them: shared through the count alone, here, which such a use never lists.
impl Node {
	fn acquire(&self, _: &mut usize, _: u32) -> Result<u64, Status> {
		self.borrow.share(None, || 0).map(|_| 0)
	}

	fn release(&self, _: usize, _: u32, _: u64) {
		self.borrow.unshare(table(), 0, false);
	}

	/// Held on one thread, here once at a time, so with no count of how deep.
	fn acquire_local(&self, _: &mut usize, _: u32) -> Result<u64, Status> {
		match self.borrow.local(thread())? {
			true => Ok(0),
			false => unreachable!("no use of these models nests on one thread"),
		}
	}

	fn release_local(&self, _: usize, _: u32, _: u64) {
		self.borrow.set(0);
	}

	fn acquire_pin(&self, _: &mut usize, _: u32) -> Result<u64, Status> {
		self.borrow.pin().map(|()| 0)
	}

	fn release_pin(&self, _: usize, _: u32, _: u64) {
		self.borrow.unpin();
	}
}

/// A value and its own node.
struct Value {
	node: &'static Node,
	value: UnsafeCell<u64>,
}

impl Value {
	fn new(value: u64) -> Arc<Self> {
		Arc::new(Self {
			node: Node::make(0, 0, Live::default()),
			value: UnsafeCell::new(value),
		})
	}

	/// The glue of a `&mut self` call returning a `&mut` of the value, a `RefMut`, which
	/// names a node of its own lent from this one.
	fn lend_mut(&self) -> Ref {
		self.node.borrow.take(table(), EXCLUSIVE).unwrap();
		let lend = Lend {
			state: self.node.lend_mut(),
			..Lend::owned(self.node, false)
		};
		self.node.borrow.set(0);
		Ref::new_mut(self.value.with(|value| value.cast()), 0, &[lend], true)
	}

	/// A direct `&self` call writing through interior mutability, as through a `Mutex` whose
	/// `get_mut` lent a `RefMut`: it ends the value's `&mut` loan first, so false if a use
	/// through that was in progress.
	fn set(&self, value: u64) -> bool {
		if self.node.borrow.share(None, || 0).is_err() {
			return false;
		}
		let ended = self.node.touch().is_ok();
		if ended {
			self.value.with_mut(|cell| unsafe { *cell = value });
		}
		self.node.borrow.unshare(table(), 0, false);
		ended
	}

	/// A `&mut self` call adding one, which ends every borrow lent from the value: false if
	/// a use held it.
	fn add(&self) -> bool {
		if self.node.borrow.take(table(), EXCLUSIVE).is_err() {
			return false;
		}
		self.node.bump();
		self.value.with_mut(|value| unsafe { *value += 1 });
		self.node.borrow.set(0);
		true
	}
}

/// A value that is `Send` but not `Sync`, as `[Cell<u64>; 2]` is, and its own node.
struct Pair {
	node: &'static Node,
	cells: [UnsafeCell<u64>; 2],
}

// SAFETY: the model's uses reach the cells only as the runtime's checks let them, and loom
// fails it on any access they let race.
unsafe impl Sync for Pair {}

impl Pair {
	fn new() -> Arc<Self> {
		Arc::new(Self {
			node: Node::make(0, 0, Live::default()),
			cells: [UnsafeCell::new(1), UnsafeCell::new(2)],
		})
	}

	/// The glue of `fn halves(&mut self) -> (&mut Cell<u64>, &mut Cell<u64>)`: two `Send`
	/// `RefMut`s of one loan.
	fn halves(&self) -> [Ref; 2] {
		self.node.borrow.take(table(), EXCLUSIVE).unwrap();
		let lend = Lend {
			state: self.node.lend_mut(),
			..Lend::owned(self.node, true)
		};
		self.node.borrow.set(0);
		(self.cells.each_ref()).map(|cell| Ref::new_mut(cell.with(|cell| cell.cast()), 0, &[lend], true))
	}

	/// A direct `&self` call summing both cells on this thread, which ends the loan first:
	/// none if a use of a half held the value.
	fn sum(&self) -> Option<u64> {
		self.node.borrow.local(thread()).ok()?;
		let ended = self.node.touch().is_ok();
		let sum = ended.then(|| (self.cells.iter()).map(|cell| cell.with(|cell| unsafe { *cell })).sum());
		self.node.borrow.set(0);
		sum
	}
}

fn model(f: impl Fn() + Sync + Send + 'static) {
	let mut builder = loom::model::Builder::new();
	builder.preemption_bound = Some(2);
	builder.check(f);
}

/// A shared use through a `RefMut` races its lender's `&mut` use, a scan freeing its dead
/// node, and that node's reuse by a `RefMut` of another value: it reads its own lender's
/// value as it was, or fails, and never holds the other value for it.
#[test]
fn stale_use_against_reclaim() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let lender = Value::new(7);
		let (keep, other) = (Value::new(0), Value::new(0));
		let m = lender.lend_mut();
		let reader = {
			let lender = lender.clone();
			thread::spawn(move || {
				// SAFETY: no value here is freed, and the referent is the lender's `u64`.
				let held = unsafe { m.hold(Use::Shared { sync: true }) };
				held.map(|_held| lender.value.with(|value| unsafe { *value }))
			})
		};
		let added = lender.add();
		// The pool made two nodes, one `m`'s: `keep` takes the other, then a scan frees `m`'s
		// if dead for `other`, which reuses it, else makes two more.
		let _kept = keep.lend_mut();
		let reused = other.lend_mut();
		// A use of `m` never holds `other`, whose `RefMut` took `m`'s node: it reads a node's
		// parents only as of the state it names.
		// SAFETY: as above.
		assert!(unsafe { reused.hold(Use::Exclusive) }.is_ok());
		let read = reader.join().unwrap();
		// It read before the add, or met the add's lock, or found its lender moved on.
		match read {
			Ok(value) => assert_eq!(value, 7),
			Err(status) => assert!(matches!(status, Status::Exclusive | Status::Outlived), "{status:?}"),
		}
		match added {
			true => assert_eq!(reused.node, m.node),
			// The use held its root between its checks, so it read.
			false => assert_eq!(read, Ok(7)),
		}
		// SAFETY: as above.
		assert_eq!(
			unsafe { m.hold(Use::Shared { sync: true }) }.err(),
			added.then_some(Status::Outlived)
		);
	});
}

/// A shared use through a `RefMut` races a direct `&self` use of its lender that writes through
/// interior mutability: the direct use fails while the use through the loan runs, else ends the
/// loan, which the use then finds gone, so they never run at once.
#[test]
fn loan_use_against_direct_use() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let lender = Value::new(7);
		let m = lender.lend_mut();
		let reader = {
			let lender = lender.clone();
			thread::spawn(move || {
				// SAFETY: no value here is freed, and the referent is the lender's `u64`.
				let held = unsafe { m.hold(Use::Shared { sync: true }) };
				held.map(|_held| lender.value.with(|value| unsafe { *value }))
			})
		};
		let set = lender.set(8);
		let read = reader.join().unwrap();
		match (set, read) {
			// The read came first, or the direct use ended the loan before it.
			(true, read) => assert!(matches!(read, Ok(7) | Err(Status::Outlived)), "{read:?}"),
			// The direct use met the read in progress.
			(false, read) => assert_eq!(read, Ok(7)),
		}
	});
}

/// A use of a `&T` lent from a `RefMut` enters the `RefMut`'s node while the node's lender
/// moves on and a scan frees dead nodes: the scan leaves a node a use is in, so the use never
/// lets go of a node another `RefMut` took meanwhile.
#[test]
fn lent_use_against_reclaim() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let lender = Value::new(7);
		let (keep, other) = (Value::new(0), Value::new(0));
		let m = lender.lend_mut();
		let r = {
			// SAFETY: as in `stale_use_against_reclaim`.
			let held = unsafe { m.hold(Use::Shared { sync: true }) }.unwrap();
			Ref::new(m.ptr, 0, &[held.lends()])
		};
		let reader = {
			let lender = lender.clone();
			thread::spawn(move || {
				// SAFETY: as above.
				let held = unsafe { r.hold(Use::Shared { sync: true }) };
				held.map(|_held| lender.value.with(|value| unsafe { *value }))
			})
		};
		let added = lender.add();
		let _kept = keep.lend_mut();
		let reused = other.lend_mut();
		let read = reader.join().unwrap();
		match read {
			Ok(value) => assert_eq!(value, 7),
			Err(status) => assert!(matches!(status, Status::Exclusive | Status::Outlived), "{status:?}"),
		}
		if !added {
			assert_eq!(read, Ok(7));
		}
		// Whichever node it took, no use is left in it.
		// SAFETY: as above.
		assert!(unsafe { reused.hold(Use::Exclusive) }.is_ok());
	});
}

/// Two threads use disjoint halves of one loan of a value that is not `Sync`, one shared and
/// one exclusive, while a direct use of the value ends the loan: the halves never refuse each
/// other, and the direct use never runs beside either.
#[test]
fn disjoint_halves_against_direct_use() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let pair = Pair::new();
		let [a, b] = pair.halves();
		let reader = {
			let pair = pair.clone();
			thread::spawn(move || {
				// SAFETY: no value here is freed, and the referent is the pair's first cell.
				let held = unsafe { a.hold(Use::Shared { sync: false }) };
				held.map(|_held| pair.cells[0].with(|cell| unsafe { *cell }))
			})
		};
		let writer = {
			let pair = pair.clone();
			thread::spawn(move || {
				// SAFETY: as above, for the second cell.
				let held = unsafe { b.hold(Use::Exclusive) };
				held.map(|_held| pair.cells[1].with_mut(|cell| unsafe { *cell = 3 }))
			})
		};
		let sum = pair.sum();
		let (read, wrote) = (reader.join().unwrap(), writer.join().unwrap());
		match sum {
			// It met a half in use, which runs beside the other.
			None => assert_eq!((read, wrote), (Ok(1), Ok(()))),
			// A half ran before it, met its hold on this thread, or found the loan it ended.
			Some(sum) => {
				assert!(
					matches!(read, Ok(1) | Err(Status::Thread | Status::Outlived)),
					"{read:?}"
				);
				assert!(
					matches!(wrote, Ok(()) | Err(Status::Thread | Status::Outlived)),
					"{wrote:?}"
				);
				assert_eq!(sum, if wrote.is_ok() { 4 } else { 3 });
			}
		}
		// SAFETY: as above.
		assert_eq!(
			unsafe { a.hold(Use::Shared { sync: false }) }.err(),
			sum.map(|_| Status::Outlived)
		);
	});
}

/// A thread borrows a `&T` of a value that is not `Sync` and a `RefMut` of one that is not
/// `Send` from an unchanged lender, lends a `&u32` from the `RefMut`, uses the `&T` in its
/// teardown, then exits, while scans run: the teardown use reads, as the exit is marked after
/// it; once exited, a scan frees the `&T`'s node, which another value's `RefMut` takes, and
/// keeps the `RefMut`'s, whose `&u32` stays usable anywhere.
#[test]
fn exited_thread_against_reclaim() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let lender = Value::new(7);
		let (keep, other) = (Value::new(0), Value::new(0));
		let worker = {
			let lender = lender.clone();
			thread::spawn(move || {
				let lend = Lend::owned(lender.node, false);
				let ptr = lender.value.with(|value| value.cast());
				let local = Ref::new_local(ptr, 0, &[lend], false);
				let m = Ref::new_mut(ptr, 0, &[lend], false);
				let n = {
					// SAFETY: no value here is freed, and the referent is the lender's `u64`.
					let held = unsafe { m.hold(Use::Shared { sync: true }) }.unwrap();
					Ref::new(ptr, 0, &[held.lends()])
				};
				// The thread's teardown, which may use what stays on it, then its exit.
				// SAFETY: as above.
				let torn = unsafe { local.hold(Use::Shared { sync: false }) }
					.map(|_held| lender.value.with(|value| unsafe { *value }));
				exit();
				(local, m, n, torn)
			})
		};
		// Scans, as the pool runs out, racing the worker's uses and exit.
		let node = |r: Ref| r.node.addr() & !lend::TAGS;
		let mut took = vec![node(keep.lend_mut()), node(other.lend_mut())];
		let (local, m, n, torn) = worker.join().unwrap();
		assert_eq!(torn, Ok(7));
		// Take every node a scan after the exit frees: once more nodes than the pool holds.
		let spare = Value::new(0);
		let mut taken = 0;
		while taken <= refs::made() {
			took.push(node(spare.lend_mut()));
			taken += 1;
		}
		assert!(took.contains(&node(local)), "the exited thread's `&T` node was reused");
		assert!(!took.contains(&node(m)), "the `RefMut` that lent was kept");
		// SAFETY: as above.
		let used = |r: Ref, sync| unsafe { r.hold(Use::Shared { sync }) }.map(|_held| ());
		assert_eq!(used(local, false), Err(Status::Outlived));
		assert_eq!(used(m, true), Err(Status::Outlived));
		assert_eq!(used(n, true), Ok(()));
	});
}
