//! `Ref` and `RefMut` as the runtime, `std/refs.rs`, checks them: each test runs a
//! binding's sequence of calls through the glue's steps and checks the runtime accepts what
//! Rust's borrow checker accepts and fails, with `Outlived` or a lock's status, where it
//! refuses. The Rust program each mirrors is in its comment.

#[path = "../std/lib.rs"]
#[allow(
	clippy::all,
	unexpected_cfgs,
	reason = "the runtime is linted, and its features declared, as the glue's crate"
)]
pub mod rt;

mod oracle;

use rt::{Object, Ref, Status, Use};
use std::cell::Cell;
use std::ffi::c_void;

const WHAT: &str = "refs";

#[derive(Clone, Debug, PartialEq)]
struct Entry {
	name: String,
	id: u32,
}

/// `!Clone`, so only a lend or a move can hand it out.
#[derive(Debug, PartialEq)]
struct NonClone(u32);

struct Source {
	entries: Vec<Entry>,
	other: Entry,
	keys: Vec<NonClone>,
}

type Src = Object<Source>;

/// An owned handle, as a binding holds one.
#[derive(Clone, Copy)]
struct Handle(*const c_void);

// SAFETY: a `Source` is `Send` and `Sync`, and each use checks the handle.
unsafe impl Send for Handle {}

fn source() -> Handle {
	let entries = (0..4)
		.map(|id| Entry {
			name: format!("e{id}"),
			id,
		})
		.collect();
	Handle(Src::new(Source {
		entries,
		other: Entry {
			name: "other".into(),
			id: 99,
		},
		keys: vec![NonClone(1), NonClone(2)],
	}))
}

impl Handle {
	/// A `&self` call.
	fn with<R>(self, f: impl FnOnce(&Source) -> R) -> Result<R, Status> {
		// SAFETY: each handle stays live for the test.
		let source = unsafe { Src::borrow(self.0, WHAT) }?;
		Ok(f(&source))
	}

	/// A `&mut self` call.
	fn with_mut<R>(self, f: impl FnOnce(&mut Source) -> R) -> Result<R, Status> {
		// SAFETY: as above.
		let mut source = unsafe { Src::borrow_mut(self.0, WHAT) }?;
		Ok(f(&mut source))
	}

	/// A close, which drops the value.
	fn close(self) -> Result<(), Status> {
		// SAFETY: as above.
		unsafe { Src::close(self.0, WHAT, None::<fn()>) }
	}

	/// The glue of `fn f<'a>(&'a self) -> &'a C`.
	fn lend<C>(self, f: impl FnOnce(&Source) -> &C) -> Result<Ref, Status> {
		// SAFETY: as above.
		let source = unsafe { Src::borrow(self.0, WHAT) }?;
		let ptr: *const C = f(&source);
		Ok(Ref::new(ptr.cast(), 0, &[source.lends()]))
	}

	/// The glue of `fn f<'a>(&'a self) -> &'a str`.
	fn lend_str(self, f: impl FnOnce(&Source) -> &str) -> Result<Ref, Status> {
		// SAFETY: as above.
		let source = unsafe { Src::borrow(self.0, WHAT) }?;
		let text = f(&source);
		Ok(Ref::new(text.as_ptr().cast(), text.len(), &[source.lends()]))
	}

	/// The glue of `fn f<'a>(&'a mut self) -> &'a mut C`.
	fn lend_mut<C>(self, f: impl FnOnce(&mut Source) -> &mut C) -> Result<Ref, Status> {
		// SAFETY: as above.
		let mut source = unsafe { Src::borrow_mut(self.0, WHAT) }?;
		let ptr: *mut C = f(&mut source);
		Ok(Ref::new_mut(
			ptr.cast_const().cast(),
			0,
			&[source.lends_mut(false)],
			true,
		))
	}

	/// The glue of `fn f<'a>(&'a mut self) -> (&'a mut C, &'a mut C)`, as `split_at_mut`.
	fn split<C>(self, f: impl FnOnce(&mut Source) -> (&mut C, &mut C)) -> Result<(Ref, Ref), Status> {
		// SAFETY: as above.
		let mut source = unsafe { Src::borrow_mut(self.0, WHAT) }?;
		let (a, b): (*mut C, *mut C) = {
			let (a, b) = f(&mut source);
			(a, b)
		};
		let (la, lb) = (source.lends_mut(false), source.lends_mut(false));
		assert_eq!(la, lb, "one call lends both from one loan");
		Ok((
			Ref::new_mut(a.cast_const().cast(), 0, &[la], true),
			Ref::new_mut(b.cast_const().cast(), 0, &[lb], true),
		))
	}

	/// The glue of `fn f<'a>(&'a mut self) -> &'a C`: the `&mut` loan lasts as long as the
	/// shared result.
	fn lend_mut_shared<C>(self, f: impl FnOnce(&mut Source) -> &C) -> Result<Ref, Status> {
		// SAFETY: as above.
		let mut source = unsafe { Src::borrow_mut(self.0, WHAT) }?;
		let ptr: *const C = f(&mut source);
		Ok(Ref::new(ptr.cast(), 0, &[source.lends_mut(false)]))
	}
}

/// A `&self` call on a `Ref`'s or a `RefMut`'s referent, a `T`, which is `Sync` if `sync`.
fn with<T, R>(r: Ref, sync: bool, f: impl FnOnce(&T) -> R) -> Result<R, Status> {
	// SAFETY: no handle a test lends from is freed, and the borrow's referent is a `T`.
	let _held = unsafe { r.hold(Use::Shared { sync }) }?;
	Ok(f(unsafe { &*r.ptr.cast::<T>() }))
}

/// A `&mut self` call through a `RefMut`.
fn with_mut<T, R>(r: Ref, f: impl FnOnce(&mut T) -> R) -> Result<R, Status> {
	// SAFETY: as in `with`; an exclusive use holds the `RefMut`'s node alone.
	let _held = unsafe { r.hold(Use::Exclusive) }?;
	Ok(f(unsafe { &mut *r.ptr.cast::<T>().cast_mut() }))
}

/// The glue of `fn f<'a>(&'a T) -> &'a C` on a `Ref` or a `RefMut`.
fn lend<T, C>(r: Ref, f: impl FnOnce(&T) -> &C) -> Result<Ref, Status> {
	// SAFETY: as in `with`.
	let held = unsafe { r.hold(Use::Shared { sync: true }) }?;
	let ptr: *const C = f(unsafe { &*r.ptr.cast::<T>() });
	Ok(Ref::new(ptr.cast(), 0, &[held.lends()]))
}

/// The glue of `fn f<'a>(&'a mut T) -> &'a mut C` on a `RefMut`: a reborrow.
fn lend_mut<T, C>(r: Ref, f: impl FnOnce(&mut T) -> &mut C) -> Result<Ref, Status> {
	// SAFETY: as in `with_mut`.
	let mut held = unsafe { r.hold(Use::Exclusive) }?;
	let ptr: *mut C = f(unsafe { &mut *r.ptr.cast::<T>().cast_mut() });
	Ok(Ref::new_mut(ptr.cast_const().cast(), 0, &[held.lends_mut()], true))
}

fn id(r: Ref) -> Result<u32, Status> {
	with(r, true, |e: &Entry| e.id)
}

/// `let r = &src.entries[0]; src.len(); r.id; src.push(..); r.id // refused`
#[test]
fn shared_use_keeps_ref_mut_use_ends_it() {
	let src = source();
	let r = src.lend(|s| &s.entries[0]).unwrap();
	src.with(|s| s.entries.len()).unwrap();
	assert_eq!(id(r), Ok(0));
	src.with_mut(|s| s.entries.push(s.other.clone())).unwrap();
	assert_eq!(id(r), Err(Status::Outlived));
}

/// `let r = &src.entries[0]; drop(src); r.id // refused`
#[test]
fn close_ends_ref() {
	let src = source();
	let r = src.lend(|s| &s.entries[0]).unwrap();
	src.close().unwrap();
	assert_eq!(id(r), Err(Status::Outlived));
}

/// A `&NonClone` crosses as a `Ref`: no clone, no refusal; `&str` as a pointer and length.
#[test]
fn non_clone_lends() {
	let src = source();
	let k = src.lend(|s| &s.keys[1]).unwrap();
	assert_eq!(with(k, true, |k: &NonClone| k.0), Ok(2));
	let name = src.lend_str(|s| s.other.name.as_str()).unwrap();
	assert_eq!(name.len, 5);
	// SAFETY: the `Ref` is a `str`'s, `len` long, read through its pointer, whose provenance
	// spans the whole `str`, as a `&u8` of its first byte's does not.
	let text = with(name, true, |_: &u8| {
		unsafe { std::str::from_utf8(std::slice::from_raw_parts(name.ptr.cast::<u8>(), name.len)) }
			.unwrap()
			.to_string()
	});
	assert_eq!(text.as_deref(), Ok("other"));
}

/// A borrow is direct where its use checks one value's lock alone, which a binding may keep
/// its own lock across: not where it walks lenders, or its lender stays on one thread.
#[test]
fn direct_borrows_check_one_lock() {
	static ENTRY: u32 = 0;
	let (a, b) = (source(), source());
	let one = a.lend(|s| &s.entries[0]).unwrap();
	let owned = Ref {
		ptr: a.0,
		len: 0,
		node: std::ptr::null(),
		epoch_and_kind: 0,
	};
	let forever = Ref::new(std::ptr::from_ref(&ENTRY).cast(), 0, &[]);
	for direct in [owned, one, lend(one, |e: &Entry| &e.id).unwrap(), forever] {
		assert!(direct.is_direct(), "{direct:?}");
	}
	// SAFETY: each handle stays live for the test.
	let (left, right) = unsafe { (Src::borrow(a.0, WHAT).unwrap(), Src::borrow(b.0, WHAT).unwrap()) };
	let both = Ref::new(one.ptr, 0, &[left.lends(), right.lends()]);
	let here = Ref::new_local(one.ptr, 0, &[left.lends()], true);
	drop((left, right));
	// Tagged as the node of a value that is not `Sync`.
	let local = Ref {
		node: one.node.map_addr(|at| at | 2),
		..one
	};
	let exclusive = a.lend_mut(|s| &mut s.entries[0]).unwrap();
	let within = lend(exclusive, |e: &Entry| &e.id).unwrap();
	for walked in [both, here, local, exclusive, within] {
		assert!(!walked.is_direct(), "{walked:?}");
	}
}

/// `fn pick<'a>(a: &'a Source, b: &'a Source) -> &'a Entry`: the result names both.
#[test]
fn two_lenders() {
	let (a, b) = (source(), source());
	let pick = |a: Handle, b: Handle| {
		// SAFETY: as in `Handle::with`.
		let (sa, sb) = unsafe { (Src::borrow(a.0, WHAT).unwrap(), Src::borrow(b.0, WHAT).unwrap()) };
		let ptr: *const Entry = &sb.other;
		Ref::new(ptr.cast(), 0, &[sa.lends(), sb.lends()])
	};
	let r = pick(a, b);
	assert_eq!(id(r), Ok(99));
	// Mutating the one it did not point into ends it too, as Rust's signature says.
	a.with_mut(|_| ()).unwrap();
	assert_eq!(id(r), Err(Status::Outlived));

	let r = pick(a, b);
	b.close().unwrap();
	assert_eq!(id(r), Err(Status::Outlived));
}

/// Past two lenders, joins stand for them all, and a lender's change anywhere ends it.
#[test]
fn three_lenders_join() {
	let (a, b, c) = (source(), source(), source());
	let lends = [a, b, c].map(|h| {
		// SAFETY: as in `Handle::with`.
		let s = unsafe { Src::borrow(h.0, WHAT) }.unwrap();
		s.lends()
	});
	let ptr = a.with(|s| std::ptr::from_ref(&s.other)).unwrap();
	let abc = Ref::new(ptr.cast(), 0, &lends);
	let ab = Ref::new(ptr.cast(), 0, &lends[..2]);
	assert_eq!(id(abc), Ok(99));
	c.with_mut(|_| ()).unwrap();
	assert_eq!(id(abc), Err(Status::Outlived));
	assert_eq!(id(ab), Ok(99));
}

/// `let all = &src.entries; let first = &all[0]; let _ = all; first.id`: a `Ref` lent
/// from a `Ref` names its lender, so it outlives the one it came from.
#[test]
fn ref_from_ref_flattens() {
	let src = source();
	let all = src.lend(|s| &s.entries).unwrap();
	let first = lend(all, |all: &Vec<Entry>| &all[0]).unwrap();
	assert_eq!(first.node, all.node);
	assert_eq!(id(first), Ok(0));
	src.with_mut(|_| ()).unwrap();
	assert_eq!(id(first), Err(Status::Outlived));
}

/// ```ignore
/// let m = &mut src.entries[0]; m.id = 7; m.id = 8;
/// src.len();      // ends m under NLL
/// m.id = 9;       // refused
/// ```
#[test]
fn ref_mut_ends_at_direct_use() {
	let src = source();
	let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	with_mut(m, |e: &mut Entry| e.id = 7).unwrap();
	with_mut(m, |e: &mut Entry| e.id = 8).unwrap();
	assert_eq!(id(m), Ok(8));
	assert_eq!(src.with(|s| s.entries[0].id), Ok(8));
	assert_eq!(with_mut(m, |e: &mut Entry| e.id = 9), Err(Status::Outlived));

	// And at a direct `&mut self` use, and at another `&mut` loan.
	let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	src.with_mut(|_| ()).unwrap();
	assert_eq!(id(m), Err(Status::Outlived));
	let m1 = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	let m2 = src.lend_mut(|s| &mut s.entries[1]).unwrap();
	assert_eq!(id(m1), Err(Status::Outlived));
	assert_eq!(id(m2), Ok(1));
}

/// An owned handle's `&T`, as `<T>_as_ref` makes, is no `&mut T`, which only `<T>_as_mut`
/// makes: `let r = &src; r.push(..) // refused`. Its reborrow is its `&T`.
#[test]
fn owned_shared_is_not_mut() {
	let src = source();
	let shared = Ref {
		ptr: src.0,
		len: 0,
		node: std::ptr::null(),
		epoch_and_kind: 0,
	};
	let exclusive = Ref {
		epoch_and_kind: rt::OWNED_MUT,
		..shared
	};
	// SAFETY: each is an owned handle's borrow, which stays live for the test.
	let used_mut = |r: Ref| unsafe { Src::used_mut(r, WHAT) }.map(|_| ());
	// SAFETY: as above.
	let used = |r: Ref| unsafe { Src::used(r, WHAT) }.map(|_| ());
	assert_eq!(used_mut(shared), Err(Status::Lent));
	assert_eq!(used_mut(exclusive), Ok(()));
	assert_eq!(used(shared), Ok(()));
	assert_eq!(used(exclusive), Ok(()));
	// SAFETY: as above.
	assert_eq!(unsafe { exclusive.reborrow() }, Ok(shared));
}

/// A future's `&self` use of a value that is not `Sync`, which holds it exclusively as it
/// may be polled on any thread, is a direct use, so it ends a `&mut` loan as a shared call
/// does: `let m = &mut src.entries[0]; src.len().await; m.id // refused`.
#[test]
fn future_shared_use_ends_ref_mut() {
	let src = source();
	let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	// SAFETY: as above.
	let held = unsafe { Src::borrow_mut_arc(src.0, WHAT) }.unwrap();
	assert_eq!(held.entries.len(), 4);
	drop(held);
	assert_eq!(id(m), Err(Status::Outlived));
}

/// A call through a `RefMut` holds it for the call alone: a direct use of its lender during
/// it fails without ending the `RefMut`, and none is held between calls.
#[test]
fn ref_mut_locks_per_call() {
	let src = source();
	let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	let during = with_mut(m, |_: &mut Entry| src.with(|s| s.entries.len())).unwrap();
	assert_eq!(during, Err(Status::Exclusive));
	assert_eq!(id(m), Ok(0));
	// A binding that drops the value, or whose collector never finalizes it, leaks no lock.
	let _forgotten = src.lend_mut(|s| &mut s.entries[1]).unwrap();
	assert_eq!(src.with_mut(|s| s.entries.len()), Ok(4));
}

/// ```ignore
/// let m: &mut Entry = &mut src.entries[0];
/// let name: &mut String = &mut m.name;   // reborrow
/// name.push('!');
/// m.id = 1;                               // ends name
/// name.push('?');                         // refused
/// ```
#[test]
fn reborrow_ends_at_parent_use() {
	let src = source();
	let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	let name = lend_mut(m, |e: &mut Entry| &mut e.name).unwrap();
	with_mut(name, |n: &mut String| n.push('!')).unwrap();
	with_mut(m, |e: &mut Entry| e.id = 1).unwrap();
	assert_eq!(with_mut(name, |n: &mut String| n.push('?')), Err(Status::Outlived));
	assert_eq!(with(m, true, |e: &Entry| e.name.clone()), Ok("e0!".into()));

	// A reborrow lives on once its parent goes unused, as moving `m` into it would.
	let name = lend_mut(m, |e: &mut Entry| &mut e.name).unwrap();
	assert_eq!(with(name, true, String::len), Ok(3));
	// And ends with the root's next use.
	src.with(|_| ()).unwrap();
	assert_eq!(with(name, true, String::len), Err(Status::Outlived));
}

/// `let m = &mut src.entries[0]; let r: &String = &m.name; m.len(); r.len(); m.id = 1;
/// r.len() // refused`
#[test]
fn shared_reborrow_of_ref_mut() {
	let src = source();
	let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	let r = lend(m, |e: &Entry| &e.name).unwrap();
	with(m, true, |e: &Entry| e.id).unwrap();
	assert_eq!(with(r, true, String::len), Ok(2));
	with_mut(m, |e: &mut Entry| e.id = 1).unwrap();
	assert_eq!(with(r, true, String::len), Err(Status::Outlived));
}

/// ```ignore
/// let m = &mut src.entries[0];
/// let name = &mut m.name;          // a `&mut` lent from m
/// let r: &Entry = &*m;             // ends name
/// name.push('!');                  // refused
/// r.id; m.id;                      // both stand
/// m.id = 1;                        // ends r
/// r.id                             // refused
/// ```
#[test]
fn reborrow_of_ref_mut() {
	let src = source();
	let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	let name = lend_mut(m, |e: &mut Entry| &mut e.name).unwrap();
	// SAFETY: no handle a test lends from is freed.
	let r = unsafe { m.reborrow() }.unwrap();
	assert_ne!(r, m, "a reborrow is a `Ref`, not the `RefMut`");
	assert_eq!(with_mut(name, |n: &mut String| n.push('!')), Err(Status::Outlived));
	assert_eq!(with_mut(r, |_: &mut Entry| ()), Err(Status::Lent));
	assert_eq!(id(r), Ok(0));
	assert_eq!(id(m), Ok(0));
	assert_eq!(id(r), Ok(0));
	with_mut(m, |e: &mut Entry| e.id = 1).unwrap();
	assert_eq!(id(r), Err(Status::Outlived));
	assert_eq!(id(m), Ok(1));

	// A `Ref`'s reborrow is itself, as `&T` is `Copy`, and so is an owned handle's.
	let shared = src.lend(|s| &s.entries[1]).unwrap();
	// SAFETY: as above.
	assert_eq!(unsafe { shared.reborrow() }, Ok(shared));
	let owned = Ref {
		ptr: src.0,
		len: 0,
		node: std::ptr::null(),
		epoch_and_kind: 0,
	};
	// SAFETY: an owned handle's borrow is checked as the handle, never held here.
	assert_eq!(unsafe { owned.reborrow() }, Ok(owned));

	// Once its lender moved on, it fails as any use of the `RefMut` does.
	src.with(|_| ()).unwrap();
	// SAFETY: as above.
	assert_eq!(unsafe { m.reborrow() }, Err(Status::Outlived));
}

/// `fn first<'a>(s: &'a mut Source) -> &'a Entry`: the `&mut` loan lasts as long as the
/// shared result, so a direct `&self` use of the source ends it.
#[test]
fn mut_param_shared_result() {
	let src = source();
	let r = src.lend_mut_shared(|s| &s.entries[0]).unwrap();
	assert_eq!(id(r), Ok(0));
	assert_eq!(id(r), Ok(0));
	src.with(|_| ()).unwrap();
	assert_eq!(id(r), Err(Status::Outlived));
}

/// A `'static` borrow names no lender, so nothing ends it.
#[test]
fn static_lends_forever() {
	static ENTRY: Entry = Entry {
		name: String::new(),
		id: 5,
	};
	let r = Ref::new(std::ptr::from_ref(&ENTRY).cast(), 0, &[]);
	assert_eq!(id(r), Ok(5));
	assert_eq!(std::thread::spawn(move || id(r)).join().unwrap(), Ok(5));
}

/// `fn cell(&self) -> &Cell<u32>` of a `Sync` lender's leaked cell: a `&Cell` is not `Send`,
/// so its `Ref` stays on the thread that made it, as its own node says; one with no lender
/// names the thread's home node, which its thread's exit ends.
#[test]
fn not_sync_referent_stays_on_its_thread() {
	let cell: *const c_void = std::ptr::from_ref(Box::leak(Box::new(Cell::new(3u32)))).cast();
	let src = source();
	let lent = {
		// SAFETY: as in `Handle::with`.
		let s = unsafe { Src::borrow(src.0, WHAT) }.unwrap();
		Ref::new_local(cell, 0, &[s.lends()], true)
	};
	let get = |r: Ref| with(r, false, |c: &Cell<u32>| c.get());
	assert_eq!(get(lent), Ok(3));
	assert_eq!(
		std::thread::spawn(move || get(lent)).join().unwrap(),
		Err(Status::Thread)
	);
	src.with_mut(|_| ()).unwrap();
	assert_eq!(get(lent), Err(Status::Outlived));

	let lent = Ref::new_local(cell, 0, &[], true);
	let (home, here) = std::thread::spawn(move || {
		let lent = lent;
		let home = Ref::new_local(lent.ptr, 0, &[], true);
		(home, get(home))
	})
	.join()
	.unwrap();
	assert_eq!(here, Ok(3));
	assert_eq!(get(home), Err(Status::Outlived));
}

/// A `Ref` of a `Sync` referent lent from a value that is not `Sync` pins that value, from
/// any thread, while a direct `&mut` use of it is refused meanwhile; one of a referent that is
/// not `Sync` holds it on one thread, beside the pins: `let c = &w.0; let n = &w.1;
/// spawn(|| *n); c.get()`.
#[test]
fn not_sync_root_pins_or_holds() {
	type Cells = Object<(Cell<u32>, u32)>;
	let root = Cells::new((Cell::new(1), 7));
	let lent = |local: bool| {
		// SAFETY: as in `Handle::with`.
		let value = unsafe { Cells::borrow_local(root, WHAT) }.unwrap();
		match local {
			true => Ref::new_local(std::ptr::from_ref(&value.0).cast(), 0, &[value.lends()], true),
			false => Ref::new(std::ptr::from_ref(&value.1).cast(), 0, &[value.lends()]),
		}
	};
	let field = lent(false);
	let read = move || with(field, true, |n: &u32| *n);
	assert_eq!(std::thread::spawn(read).join().unwrap(), Ok(7));
	// SAFETY: as above.
	let pinned = unsafe { field.hold(Use::Shared { sync: true }) }.unwrap();
	assert_eq!(std::thread::spawn(read).join().unwrap(), Ok(7));
	// SAFETY: as above.
	assert!(unsafe { Cells::borrow_mut(root, WHAT) }.is_err());
	drop(pinned);
	let cell = lent(true);
	// SAFETY: as above.
	let held = unsafe { cell.hold(Use::Shared { sync: false }) }.unwrap();
	assert_eq!(std::thread::spawn(read).join().unwrap(), Ok(7));
	drop(held);
	assert_eq!(with(cell, false, |c: &Cell<u32>| c.get()), Ok(1));
}

/// `RefMut`s whose lender moves on go back to the pool, so making one per call, each ending
/// the last, never grows it past what lives at once.
#[test]
fn dead_nodes_are_reused() {
	let src = source();
	for n in 0..10_000 {
		let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
		with_mut(m, |e: &mut Entry| e.id = n).unwrap();
	}
	assert_eq!(src.with(|s| s.entries[0].id), Ok(9_999));
	assert!(rt::derived() <= 256, "{} derived nodes", rt::derived());
}

/// `let m = &mut src.entries[0];` and, while a call through `m` runs, a direct `&self` use of
/// `src` on another thread, as through a `Mutex` whose `get_mut` lent `m`: Rust never runs
/// both, so the direct use fails without ending `m`, and ends it once no call through it runs.
#[test]
fn direct_use_waits_out_a_loan_in_use() {
	let src = source();
	let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	// SAFETY: as in `with`.
	let held = unsafe { m.hold(Use::Shared { sync: true }) }.unwrap();
	let direct = move || src.with(|_| ());
	assert_eq!(std::thread::spawn(direct).join().unwrap(), Err(Status::Exclusive));
	drop(held);
	assert_eq!(id(m), Ok(0));
	direct().unwrap();
	assert_eq!(id(m), Err(Status::Outlived));

	// A shared result through a `&mut` parameter keeps such a loan too.
	let r = src.lend_mut_shared(|s| &s.entries[1]).unwrap();
	// SAFETY: as above.
	let held = unsafe { r.hold(Use::Shared { sync: true }) }.unwrap();
	assert_eq!(std::thread::spawn(direct).join().unwrap(), Err(Status::Exclusive));
	drop(held);
	direct().unwrap();
	assert_eq!(id(r), Err(Status::Outlived));
}

/// `let m: &'static mut Entry = Box::leak(..); swap(m, m)` is refused, as is any use of `m`
/// during its `&mut` use, though no value lent it; a `&T` lent from it lives until its next
/// `&mut` use, which waits for none in progress.
#[test]
fn ref_mut_is_held_alone() {
	let leaked: &'static mut Entry = Box::leak(Box::new(Entry {
		name: "leaked".into(),
		id: 3,
	}));
	let m = Ref::new_mut(std::ptr::from_mut(leaked).cast_const().cast(), 0, &[], true);
	// SAFETY: as in `with`.
	let held = unsafe { m.hold(Use::Exclusive) }.unwrap();
	// SAFETY: as above.
	assert_eq!(unsafe { m.hold(Use::Exclusive) }.err(), Some(Status::Exclusive));
	assert_eq!(
		std::thread::spawn(move || id(m)).join().unwrap(),
		Err(Status::Exclusive)
	);
	drop(held);
	assert_eq!(
		with_mut(m, |e: &mut Entry| {
			e.id += 1;
			e.id
		}),
		Ok(4)
	);
	let name = lend(m, |e: &Entry| &e.name).unwrap();
	// SAFETY: as above.
	let held = unsafe { name.hold(Use::Shared { sync: true }) }.unwrap();
	// SAFETY: as above.
	assert_eq!(unsafe { m.hold(Use::Exclusive) }.err(), Some(Status::Borrowed));
	drop(held);
	assert_eq!(with(name, true, String::len), Ok(6));
	with_mut(m, |_: &mut Entry| ()).unwrap();
	assert_eq!(with(name, true, String::len), Err(Status::Outlived));
}

/// A `&T` passed where a `&mut T` goes is refused, though both cross as one C type.
#[test]
fn ref_is_not_mut() {
	let src = source();
	let r = src.lend(|s| &s.entries[0]).unwrap();
	assert_eq!(with_mut(r, |e: &mut Entry| e.id = 1), Err(Status::Lent));
	assert_eq!(id(r), Ok(0));
}

/// `let (a, b) = src.entries.split_at_mut(1); swap(&mut a[0], &mut b[0])`: two `RefMut`s of one
/// loan are used at once, by one call or from two threads, and one passed twice is refused.
#[test]
fn split_ref_muts_coexist() {
	let src = source();
	let (a, b) = src
		.split(|s| {
			let (a, b) = s.entries.split_at_mut(1);
			(&mut a[0], &mut b[0])
		})
		.unwrap();
	// SAFETY: as in `with`.
	let (ha, hb) = unsafe { (a.hold(Use::Exclusive).unwrap(), b.hold(Use::Exclusive).unwrap()) };
	// SAFETY: each is held alone, and they point at two entries.
	unsafe { std::ptr::swap(a.ptr.cast::<Entry>().cast_mut(), b.ptr.cast::<Entry>().cast_mut()) };
	drop((ha, hb));
	assert_eq!((id(a), id(b)), (Ok(1), Ok(0)));
	// SAFETY: as above.
	let ha = unsafe { a.hold(Use::Exclusive) }.unwrap();
	// SAFETY: as above.
	assert_eq!(unsafe { a.hold(Use::Exclusive) }.err(), Some(Status::Exclusive));
	let other = move || with_mut(b, |e: &mut Entry| e.id);
	assert_eq!(std::thread::spawn(other).join().unwrap(), Ok(0));
	drop(ha);
	src.with(|s| s.entries.len()).unwrap();
	assert_eq!(id(a), Err(Status::Outlived));
}

/// `let [a, b] = mutex.get_mut().unwrap(); a.set(1); b.get()`: halves of one `RefMut` of a
/// referent that is not `Sync` are used at once, one `&mut` and one shared, on one thread or
/// two, as their common node holds a `Sync` use beside one on a thread.
#[test]
fn not_sync_halves_hold_beside_each_other() {
	type Locked = Object<std::sync::Mutex<[Cell<u32>; 2]>>;
	let root = Locked::new(std::sync::Mutex::new([Cell::new(1), Cell::new(2)]));
	let m = {
		// SAFETY: as in `Handle::with`.
		let mut value = unsafe { Locked::borrow_mut(root, WHAT) }.unwrap();
		let ptr: *mut [Cell<u32>; 2] = value.get_mut().unwrap();
		Ref::new_mut(ptr.cast_const().cast(), 0, &[value.lends_mut(false)], true)
	};
	let (a, b) = {
		// SAFETY: as in `with_mut`.
		let mut held = unsafe { m.hold(Use::Exclusive) }.unwrap();
		let [a, b] = unsafe { &mut *m.ptr.cast::<[Cell<u32>; 2]>().cast_mut() };
		let lend = held.lends_mut();
		(
			Ref::new_mut(std::ptr::from_mut(a).cast_const().cast(), 0, &[lend], true),
			Ref::new_mut(std::ptr::from_mut(b).cast_const().cast(), 0, &[lend], true),
		)
	};
	let get = move || with(b, false, |c: &Cell<u32>| c.get());
	// SAFETY: as in `with`.
	let ha = unsafe { a.hold(Use::Exclusive) }.unwrap();
	assert_eq!(get(), Ok(2));
	drop(ha);
	// SAFETY: as in `with`.
	let hb = unsafe { b.hold(Use::Shared { sync: false }) }.unwrap();
	let set = move || with_mut(a, |c: &mut Cell<u32>| c.replace(3));
	assert_eq!(std::thread::spawn(set).join().unwrap(), Ok(1));
	assert_eq!(std::thread::spawn(get).join().unwrap(), Err(Status::Thread));
	// The `Sync` use alone keeps no thread: once the shared one leaves, another thread's
	// shared use holds.
	// SAFETY: as in `with`.
	let ha = unsafe { a.hold(Use::Exclusive) }.unwrap();
	drop(hb);
	assert_eq!(std::thread::spawn(get).join().unwrap(), Ok(2));
	drop(ha);
	assert_eq!(with(a, false, |c: &Cell<u32>| c.get()), Ok(3));
}

type Cells2 = Object<[Cell<u32>; 2]>;

/// The glue of `fn halves(&mut self) -> (&mut Cell<u32>, &mut Cell<u32>)` on `root`, a value
/// that is not `Sync`, as `split_at_mut`: `RefMut`s of one loan, which stay on this thread
/// unless `send`.
fn halves(root: *const c_void, send: bool) -> (Ref, Ref) {
	// SAFETY: as in `Handle::with`.
	let mut value = unsafe { Cells2::borrow_mut(root, WHAT) }.unwrap();
	let [a, b] = &mut *value;
	let (a, b) = (std::ptr::from_mut(a), std::ptr::from_mut(b));
	let lend = value.lends_mut(true);
	(
		Ref::new_mut(a.cast_const().cast(), 0, &[lend], send),
		Ref::new_mut(b.cast_const().cast(), 0, &[lend], send),
	)
}

/// The glue of `fn f(&mut self) -> (&mut Cell<u32>, &mut Cell<u32>)` on a `RefMut` of the
/// pair.
fn halves_of(m: Ref) -> (Ref, Ref) {
	// SAFETY: as in `with_mut`.
	let mut held = unsafe { m.hold(Use::Exclusive) }.unwrap();
	let [a, b] = unsafe { &mut *m.ptr.cast::<[Cell<u32>; 2]>().cast_mut() };
	let lend = held.lends_mut();
	(
		Ref::new_mut(std::ptr::from_mut(a).cast_const().cast(), 0, &[lend], true),
		Ref::new_mut(std::ptr::from_mut(b).cast_const().cast(), 0, &[lend], true),
	)
}

fn get(r: Ref) -> Result<u32, Status> {
	with(r, false, |c: &Cell<u32>| c.get())
}

fn set(r: Ref, n: u32) -> Result<u32, Status> {
	with_mut(r, |c: &mut Cell<u32>| c.replace(n))
}

/// While `held` holds one half on this thread, `other` runs on another, both at once.
fn beside<R: Send>(held: Ref, how: Use, other: impl FnOnce() -> R + Send) -> R {
	// SAFETY: as in `with`.
	let held = unsafe { held.hold(how) }.unwrap();
	let got = std::thread::scope(|scope| scope.spawn(other).join().unwrap());
	drop(held);
	got
}

/// `let [a, b] = &mut cells; thread::scope(|s| { s.spawn(|| a.get()); b.set(3) })` of
/// `cells: [Cell<u32>; 2]`, which is `Send` but not `Sync`: each `&mut Cell` is `Send`, so the
/// halves of one loan are used at once on two threads, shared beside exclusive or shared,
/// directly from the value or through a `RefMut` of it.
#[test]
fn not_sync_root_halves_cross_threads() {
	let root = Cells2::new([Cell::new(1), Cell::new(2)]);
	let (a, b) = halves(root, true);
	let shared = Use::Shared { sync: false };
	assert_eq!(beside(a, shared, || set(b, 3)), Ok(2));
	assert_eq!(beside(a, shared, || get(b)), Ok(3));
	assert_eq!(beside(b, Use::Exclusive, || get(a)), Ok(1));
	assert_eq!(beside(b, shared, || set(a, 4)), Ok(1));

	let m = {
		// SAFETY: as in `Handle::with`.
		let mut value = unsafe { Cells2::borrow_mut(root, WHAT) }.unwrap();
		let ptr: *mut [Cell<u32>; 2] = &mut *value;
		Ref::new_mut(ptr.cast_const().cast(), 0, &[value.lends_mut(true)], true)
	};
	let (a, b) = halves_of(m);
	assert_eq!(beside(a, shared, || set(b, 5)), Ok(3));
	assert_eq!(beside(a, shared, || get(b)), Ok(5));
	// Using `m` again ends its loan, and so both halves.
	assert_eq!(with(m, false, |pair: &[Cell<u32>; 2]| pair[0].get()), Ok(4));
	assert_eq!((get(a), get(b)), (Err(Status::Outlived), Err(Status::Outlived)));
}

/// `let (c, m, p) = cells.parts();` of `cells: [Cell<u32>; 3]`: a `&Cell`, a `&mut Cell`, and
/// a `&mut` of the third cell that is not `Send`, all from one loan. Each is used beside the
/// others on one thread, `m` on another too, and `c` and `p` on theirs alone.
#[test]
fn not_sync_root_mixed_loan_borrows() {
	type Cells3 = Object<[Cell<u32>; 3]>;
	let root = Cells3::new([Cell::new(1), Cell::new(2), Cell::new(3)]);
	let (c, m, p) = {
		// SAFETY: as in `Handle::with`.
		let mut value = unsafe { Cells3::borrow_mut(root, WHAT) }.unwrap();
		let [x, y, z] = value
			.each_mut()
			.map(|cell| std::ptr::from_mut(cell).cast_const().cast());
		let lend = value.lends_mut(true);
		(
			Ref::new_local(x, 0, &[lend], true),
			Ref::new_mut(y, 0, &[lend], true),
			Ref::new_mut(z, 0, &[lend], false),
		)
	};
	let shared = Use::Shared { sync: false };
	// SAFETY: as in `with`.
	let held = unsafe { c.hold(shared) }.unwrap();
	assert_eq!((get(m), get(p)), (Ok(2), Ok(3)));
	assert_eq!(std::thread::scope(|s| s.spawn(|| set(m, 4)).join().unwrap()), Ok(2));
	assert_eq!(
		std::thread::scope(|s| s.spawn(|| get(c)).join().unwrap()),
		Err(Status::Thread)
	);
	drop(held);
	assert_eq!(beside(m, shared, || get(p)), Err(Status::Thread));
	assert_eq!(beside(p, shared, || get(m)), Ok(4));
	assert_eq!(
		beside(p, Use::Exclusive, || with(c, false, |c: &Cell<u32>| c.get())),
		Err(Status::Thread)
	);
}

/// `let c: &Cell<u32> = cells.first(); thread::spawn(|| c.get())` of `cells: [Cell<u32>; 2]`
/// through a `&mut` loan, directly, through a `RefMut` of the pair, or joined with a `&` of
/// another such value: a `&Cell` stays on its thread, as each use holds the value, or the
/// `RefMut`, on one thread under the id it acts as: while a home running a call for the
/// thread, acting as it, uses it, the thread itself, under a stand-in id while it waits on that
/// call, is refused.
#[test]
fn not_sync_loan_ref_stays_on_one_thread() {
	let root = Cells2::new([Cell::new(1), Cell::new(2)]);
	let me = rt::thread();
	// While a home acting as this thread holds `held`, this one uses `used` under a stand-in id.
	let both = |held: Ref, used: Ref| {
		let (holding, done) = (std::sync::Barrier::new(2), std::sync::Barrier::new(2));
		std::thread::scope(|s| {
			s.spawn(|| {
				let was = rt::act(me);
				// SAFETY: as in `with`.
				let hold = unsafe { held.hold(Use::Shared { sync: false }) }.unwrap();
				holding.wait();
				done.wait();
				drop(hold);
				rt::act(was);
			});
			holding.wait();
			let was = rt::act(2 << 20);
			let got = get(used);
			rt::act(was);
			done.wait();
			got
		})
	};

	let direct = {
		// SAFETY: as in `Handle::with`.
		let mut value = unsafe { Cells2::borrow_mut(root, WHAT) }.unwrap();
		let first = std::ptr::from_ref(&value[0]).cast();
		Ref::new_local(first, 0, &[value.lends_mut(true)], true)
	};
	assert_eq!(both(direct, direct), Err(Status::Thread));
	assert_eq!(get(direct), Ok(1));

	let m = {
		// SAFETY: as in `Handle::with`.
		let mut value = unsafe { Cells2::borrow_mut(root, WHAT) }.unwrap();
		let ptr: *mut [Cell<u32>; 2] = &mut *value;
		Ref::new_mut(ptr.cast_const().cast(), 0, &[value.lends_mut(true)], true)
	};
	let through = {
		// SAFETY: as in `with_mut`.
		let mut held = unsafe { m.hold(Use::Exclusive) }.unwrap();
		// SAFETY: `m`'s referent, which `held` holds.
		let pair = unsafe { &*m.ptr.cast::<[Cell<u32>; 2]>() };
		Ref::new_local(std::ptr::from_ref(&pair[1]).cast(), 0, &[held.lends_mut()], true)
	};
	assert_eq!(both(through, through), Err(Status::Thread));
	assert_eq!(get(through), Ok(2));

	// `pick(c, &other)`, `fn pick<'a>(a: &'a Cell<u32>, b: &'a Cell<u32>) -> &'a Cell<u32>`,
	// returning `c`: it names the pair's loan, as `c` flattens to it, and `other`, which a use
	// holds on one thread.
	let other = Cells2::new([Cell::new(3), Cell::new(4)]);
	let c = {
		// SAFETY: as in `Handle::with`.
		let mut value = unsafe { Cells2::borrow_mut(root, WHAT) }.unwrap();
		let first = std::ptr::from_ref(&value[0]).cast();
		Ref::new_local(first, 0, &[value.lends_mut(true)], true)
	};
	let picked = {
		// SAFETY: as in `with`.
		let held = unsafe { c.hold(Use::Shared { sync: false }) }.unwrap();
		// SAFETY: as in `Handle::with`.
		let value = unsafe { Cells2::borrow_local(other, WHAT) }.unwrap();
		Ref::new_local(c.ptr, 0, &[held.lends(), value.lends()], true)
	};
	assert_eq!(both(c, picked), Err(Status::Thread));
	assert_eq!(get(picked), Ok(1));
}

/// What Rust refuses of a value that is not `Sync` stays refused across threads: one half
/// used on two at once, the value used directly while a half is, two `&` of the value, and a
/// `RefMut` that is not `Send` on any thread but its own.
#[test]
fn not_sync_root_refusals_stay() {
	let root = Cells2::new([Cell::new(1), Cell::new(2)]);
	let shared = Use::Shared { sync: false };
	let (a, b) = halves(root, true);
	assert_eq!(beside(a, shared, || get(a)), Err(Status::Thread));
	assert_eq!(beside(a, shared, || set(a, 9)), Err(Status::Thread));
	assert_eq!(beside(a, Use::Exclusive, || get(a)), Err(Status::Exclusive));
	// A direct use of the value, even on this thread, waits out a use of the loan, then ends it.
	let root = Handle(root);
	let direct = move || {
		let root = root;
		// SAFETY: as in `Handle::with`.
		unsafe { Cells2::borrow_local(root.0, WHAT) }.map(|pair| pair[0].get())
	};
	assert_eq!(beside(b, shared, direct), Err(Status::Exclusive));
	assert_eq!(beside(b, Use::Exclusive, direct), Err(Status::Exclusive));
	assert_eq!(direct(), Ok(1));
	assert_eq!((get(a), get(b)), (Err(Status::Outlived), Err(Status::Outlived)));

	// Two `&[Cell<u32>; 2]` of the value hold it on one thread at a time.
	let whole = || {
		// SAFETY: as in `Handle::with`.
		let value = unsafe { Cells2::borrow_local(root.0, WHAT) }.unwrap();
		Ref::new_local(std::ptr::from_ref(&*value).cast(), 0, &[value.lends()], true)
	};
	let (x, y) = (whole(), whole());
	let read = |r: Ref| with(r, false, |pair: &[Cell<u32>; 2]| pair[1].get());
	assert_eq!(beside(x, shared, || read(y)), Err(Status::Thread));

	// Halves that are not `Send` stay on this thread, even beside nothing.
	let (a, _) = halves(root.0, false);
	assert_eq!(std::thread::spawn(move || get(a)).join().unwrap(), Err(Status::Thread));
	assert_eq!(
		std::thread::spawn(move || set(a, 9)).join().unwrap(),
		Err(Status::Thread)
	);
	assert_eq!(get(a), Ok(1));
}

/// `fn cell(&mut self) -> &mut Cell<u32>` of a `Sync` lender, as `Mutex::get_mut`: a shared use
/// of a referent that is not `Sync` holds the `RefMut` on one thread, nesting there.
#[test]
fn not_sync_ref_mut_holds_one_thread() {
	type Locked = Object<std::sync::Mutex<Cell<u32>>>;
	let root = Locked::new(std::sync::Mutex::new(Cell::new(1)));
	let m = {
		// SAFETY: as in `Handle::with`.
		let mut value = unsafe { Locked::borrow_mut(root, WHAT) }.unwrap();
		let ptr: *mut Cell<u32> = value.get_mut().unwrap();
		Ref::new_mut(ptr.cast_const().cast(), 0, &[value.lends_mut(false)], true)
	};
	let get = move || with(m, false, |c: &Cell<u32>| c.get());
	// SAFETY: as in `with`.
	let held = unsafe { m.hold(Use::Shared { sync: false }) }.unwrap();
	assert_eq!(get(), Ok(1));
	assert_eq!(std::thread::spawn(get).join().unwrap(), Err(Status::Thread));
	drop(held);
	assert_eq!(std::thread::spawn(get).join().unwrap(), Ok(1));
}

/// `let s: &(Cell<u32>, u32) = ..; let n: &u32 = &s.1;`: `n` is `Send`, though `s` is not, so it
/// is used on another thread, and `s` is not.
#[test]
fn sync_part_of_local_ref_moves() {
	type Cells = Object<(Cell<u32>, u32)>;
	let root = Cells::new((Cell::new(1), 7));
	let whole = {
		// SAFETY: as in `Handle::with`.
		let value = unsafe { Cells::borrow_local(root, WHAT) }.unwrap();
		Ref::new_local(std::ptr::from_ref(&*value).cast(), 0, &[value.lends()], true)
	};
	let n = {
		// SAFETY: as in `with`.
		let held = unsafe { whole.hold(Use::Shared { sync: false }) }.unwrap();
		// SAFETY: the referent is the pair, held.
		let ptr: *const u32 = unsafe { &(*whole.ptr.cast::<(Cell<u32>, u32)>()).1 };
		Ref::new(ptr.cast(), 0, &[held.lends()])
	};
	let read = move || with(n, true, |n: &u32| *n);
	assert_eq!(std::thread::spawn(read).join().unwrap(), Ok(7));
	let whole = move || with(whole, false, |pair: &(Cell<u32>, u32)| pair.0.get());
	assert_eq!(std::thread::spawn(whole).join().unwrap(), Err(Status::Thread));
	assert_eq!(whole(), Ok(1));
}

/// A getter polled in a loop, of a referent that is not `Sync` or of two lenders, makes its
/// node once while its lenders stand.
#[test]
fn polled_borrows_reuse_their_node() {
	static N: u32 = 3;
	let cell: *const c_void = std::ptr::from_ref(Box::leak(Box::new(Cell::new(3u32)))).cast();
	let (a, b) = (source(), source());
	// SAFETY: as in `Handle::with`.
	let (la, lb) = unsafe {
		(
			Src::borrow(a.0, WHAT).unwrap().lends(),
			Src::borrow(b.0, WHAT).unwrap().lends(),
		)
	};
	for _ in 0..10_000 {
		let local = Ref::new_local(cell, 0, &[la], true);
		let pair = Ref::new(std::ptr::from_ref(&N).cast(), 0, &[la, lb]);
		assert_eq!(with(local, false, |c: &Cell<u32>| c.get()), Ok(3));
		assert_eq!(with(pair, true, |n: &u32| *n), Ok(3));
	}
	assert!(rt::derived() <= 256, "{} derived nodes", rt::derived());
}

/// Joins sharing their lenders, each level naming the last through two others, check in time
/// linear in their nodes, not their paths, which double at each level.
#[test]
fn shared_joins_walk_once() {
	let (src, x, y) = (source(), source(), source());
	// SAFETY: as in `Handle::with`.
	let (lx, ly) = unsafe {
		(
			Src::borrow(x.0, WHAT).unwrap().lends(),
			Src::borrow(y.0, WHAT).unwrap().lends(),
		)
	};
	let lend_of = |r: Ref| rt::Lend {
		at: r.node.cast(),
		state: r.epoch_and_kind,
	};
	let mut r = src.lend(|s| &s.entries[0]).unwrap();
	for _ in 0..48 {
		let k = Ref::new(r.ptr, 0, &[lend_of(r), lx]);
		let l = Ref::new(r.ptr, 0, &[lend_of(r), ly]);
		r = Ref::new(r.ptr, 0, &[lend_of(k), lend_of(l)]);
	}
	assert_eq!(id(r), Ok(0));
	y.with_mut(|_| ()).unwrap();
	assert_eq!(id(r), Err(Status::Outlived));
}

/// A thread acting for others, as a home serving their calls does, keeps one home node for a
/// `&'static` borrow of a value that is not `Sync`, which a use on it, whoever it acts for, may
/// use.
#[test]
fn home_node_is_its_thread_s() {
	let cell: *const c_void = std::ptr::from_ref(Box::leak(Box::new(Cell::new(3u32)))).cast();
	let get = |r: Ref| with(r, false, |c: &Cell<u32>| c.get());
	// Ids no thread holds, which this one acts as in turn.
	let was = rt::act(2 << 20);
	let first = Ref::new_local(cell, 0, &[], true);
	rt::act(4 << 20);
	let second = Ref::new_local(cell, 0, &[], true);
	assert_eq!(first, second);
	assert_eq!(get(first), Ok(3));
	rt::act(was);
	assert_eq!(get(first), Ok(3));
	assert_eq!(
		std::thread::spawn(move || get(first)).join().unwrap(),
		Err(Status::Thread)
	);
}

/// A `RefMut` of a referent that is not `Send`, or a `&T` of one that is not `Sync` from a
/// lender that is not `Send`, stays on the thread itself: another acting as it, as a worker a
/// call is lent to does, is refused.
#[test]
fn not_send_stays_on_the_thread_itself() {
	let cell: *const c_void = std::ptr::from_ref(Box::leak(Box::new(Cell::new(3u32)))).cast();
	let me = rt::thread();
	let shared = Ref::new_local(cell, 0, &[], false);
	let m = Ref::new_mut(cell, 0, &[], false);
	assert_eq!(with(shared, false, |c: &Cell<u32>| c.get()), Ok(3));
	let other = std::thread::spawn(move || {
		// This thread acts as the test's, which waits on it.
		let was = rt::act(me);
		let got = (
			with(shared, false, |c: &Cell<u32>| c.get()),
			with_mut(m, |c: &mut Cell<u32>| c.get()),
		);
		rt::act(was);
		got
	});
	assert_eq!(other.join().unwrap(), (Err(Status::Thread), Err(Status::Thread)));
	assert_eq!(with_mut(m, |c: &mut Cell<u32>| c.get()), Ok(3));
}

/// `let r = &src.entries[0]; drop(src); let v = ..; let w = &mut v; r.id`: a use after its
/// lender's free fails before it touches the lock of the value its node went to, even one
/// held another way.
#[test]
fn use_after_free_leaves_the_next_value_s_lock() {
	let src = source();
	let r = src.lend(|s| &s.entries[0]).unwrap();
	src.close().unwrap();
	// SAFETY: as in `Handle::with`, for `src`'s handle, which no other frees.
	unsafe { Src::free(src.0) };
	let next = source();
	let held = next.with_mut(|_| id(r)).unwrap();
	assert_eq!(held, Err(Status::Outlived));
	next.with(|_| ()).unwrap();
}

/// Two threads each reborrowing `&*m` of one `RefMut<Cell<u32>>`: Rust has one thread at a
/// time use the `Cell`, so a use of one reborrow waits for none of the other in progress.
#[test]
fn not_sync_reborrows_hold_one_thread() {
	type Locked = Object<std::sync::Mutex<Cell<u32>>>;
	let root = Locked::new(std::sync::Mutex::new(Cell::new(1)));
	let m = {
		// SAFETY: as in `Handle::with`.
		let mut value = unsafe { Locked::borrow_mut(root, WHAT) }.unwrap();
		let ptr: *mut Cell<u32> = value.get_mut().unwrap();
		Ref::new_mut(ptr.cast_const().cast(), 0, &[value.lends_mut(false)], true)
	};
	let reborrow = move || {
		// SAFETY: as in `with`.
		let held = unsafe { m.hold(Use::Shared { sync: false }) }.unwrap();
		Ref::new_local(m.ptr, 0, &[held.lends()], true)
	};
	let get = |r: Ref| with(r, false, |c: &Cell<u32>| c.get());
	let mine = reborrow();
	let (made, used) = (std::sync::Barrier::new(2), std::sync::Barrier::new(2));
	let theirs = std::thread::scope(|scope| {
		let other = scope.spawn(|| {
			let theirs = reborrow();
			made.wait();
			used.wait();
			get(theirs)
		});
		made.wait();
		// SAFETY: as in `with`.
		let held = unsafe { mine.hold(Use::Shared { sync: false }) }.unwrap();
		used.wait();
		let theirs = other.join().unwrap();
		drop(held);
		theirs
	});
	assert_eq!(theirs, Err(Status::Thread));
	assert_eq!(get(mine), Ok(1));
}

/// A `&Cell` lent from a standing lender on a thread that then exits: a later thread, which
/// may take the exited one's thread-local memory, is refused, as the borrow stays on the
/// exited thread or on the one that acts as it.
#[test]
fn not_sync_referent_outlives_its_thread() {
	let cell = Sent(std::ptr::from_ref(Box::leak(Box::new(Cell::new(3u32)))).cast());
	let src = Sent(source().0);
	for send in [true, false] {
		let lent = std::thread::spawn(move || {
			// SAFETY: as in `Handle::with`.
			let s = unsafe { Src::borrow(src.get(), WHAT) }.unwrap();
			Ref::new_local(cell.get(), 0, &[s.lends()], send)
		})
		.join()
		.unwrap();
		for _ in 0..8 {
			let got = std::thread::spawn(move || with(lent, false, |c: &Cell<u32>| c.get()));
			// A borrow staying on the exited thread itself outlived it.
			let status = if send { Status::Thread } else { Status::Outlived };
			assert_eq!(got.join().unwrap(), Err(status), "send: {send}");
		}
	}
}

/// A pointer another thread uses, which the runtime checks.
#[derive(Clone, Copy)]
struct Sent(*const c_void);
// SAFETY: what it points to outlives every thread, and the runtime checks each use.
unsafe impl Send for Sent {}

impl Sent {
	/// The pointer, through which a closure takes the whole `Sent`.
	fn get(self) -> *const c_void {
		self.0
	}
}

/// A `(Cell<u32>, u32)` of `(3, 7)` that outlives every thread.
fn pair() -> Sent {
	Sent(std::ptr::from_ref(Box::leak(Box::new((Cell::new(3u32), 7u32)))).cast())
}

/// Scans the pool, many times over, by making and ending `RefMut`s of a value of its own.
fn churn() {
	let src = source();
	for _ in 0..10_000 {
		let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
		with_mut(m, |_: &mut Entry| ()).unwrap();
	}
}

/// On each short-lived thread, `let s = &*src; let c: &(Cell<u32>, u32) = ..;` both as a `&T`
/// of a value that is not `Sync` and as a `RefMut` of one that is not `Send`, which lends a
/// `&T` staying on the thread too, from a lender that never moves on: once each thread exits,
/// its nodes go back to the pool, so it never grows past what lives at once, and a borrow of
/// an exited thread's is gone.
#[test]
fn exited_threads_give_back_their_nodes() {
	let (cells, src) = (pair(), Sent(source().0));
	let lent = move || {
		// SAFETY: as in `Handle::with`.
		let s = unsafe { Src::borrow(src.get(), WHAT) }.unwrap();
		let local = Ref::new_local(cells.get(), 0, &[s.lends()], false);
		let m = Ref::new_mut(cells.get(), 0, &[s.lends()], false);
		assert_eq!(with(local, false, |c: &(Cell<u32>, u32)| c.0.get()), Ok(3));
		assert_eq!(with_mut(m, |c: &mut (Cell<u32>, u32)| c.1), Ok(7));
		// `&*m`, a `&T` that stays on this thread too, so `m`'s node need not outlive it.
		let inner = {
			// SAFETY: as in `with`.
			let held = unsafe { m.hold(Use::Shared { sync: false }) }.unwrap();
			Ref::new_local(m.ptr, 0, &[held.lends()], false)
		};
		assert_eq!(with(inner, false, |c: &(Cell<u32>, u32)| c.0.get()), Ok(3));
		// `&local.1`, `Sync`, which another thread may use, so `local`'s node need not outlive
		// this one either.
		let part = {
			// SAFETY: as in `with`.
			let held = unsafe { local.hold(Use::Shared { sync: false }) }.unwrap();
			// SAFETY: the referent is the pair, held.
			let ptr: *const u32 = unsafe { &(*local.ptr.cast::<(Cell<u32>, u32)>()).1 };
			Ref::new(ptr.cast(), 0, &[held.lends()])
		};
		assert_eq!(with(part, true, |n: &u32| *n), Ok(7));
		(local, m)
	};
	let (first, first_mut) = std::thread::spawn(lent).join().unwrap();
	for _ in 0..2_000 {
		std::thread::spawn(lent).join().unwrap();
	}
	assert!(rt::derived() <= 256, "{} derived nodes", rt::derived());
	// Its thread exited, so they outlived it, whatever took their nodes.
	assert_eq!(
		with(first, false, |c: &(Cell<u32>, u32)| c.0.get()),
		Err(Status::Outlived)
	);
	assert_eq!(
		with_mut(first_mut, |c: &mut (Cell<u32>, u32)| c.1),
		Err(Status::Outlived)
	);
}

/// `n = id(n)` over and over from `n: &(Cell<u32>, u32)` on its thread itself, as a `Sync`
/// lender makes it: every step stays on that thread, and the chain takes no node per step.
#[test]
fn thread_bound_chains_stay_flat() {
	let (cells, src) = (pair(), source());
	// SAFETY: as in `Handle::with`.
	let s = unsafe { Src::borrow(src.0, WHAT) }.unwrap();
	let mut n = Ref::new_local(cells.get(), 0, &[s.lends()], false);
	for _ in 0..10_000 {
		// SAFETY: as in `with`.
		let held = unsafe { n.hold(Use::Shared { sync: false }) }.unwrap();
		n = Ref::new_local(n.ptr, 0, &[held.lends()], true);
	}
	assert!(rt::derived() <= 256, "{} derived nodes", rt::derived());
	assert_eq!(with(n, false, |c: &(Cell<u32>, u32)| c.0.get()), Ok(3));
	let other = std::thread::spawn(move || with(n, false, |c: &(Cell<u32>, u32)| c.0.get()));
	assert_eq!(other.join().unwrap(), Err(Status::Thread));
}

/// A live thread's `&T` of a value that is not `Sync` and `RefMut` of one that is not `Send`
/// stay usable there however many scans run meanwhile.
#[test]
fn live_threads_keep_their_nodes() {
	let (cells, src) = (pair(), Sent(source().0));
	let (made, scanned) = (std::sync::Barrier::new(2), std::sync::Barrier::new(2));
	let (made, scanned) = (&made, &scanned);
	std::thread::scope(|scope| {
		let worker = scope.spawn(move || {
			// SAFETY: as in `Handle::with`.
			let s = unsafe { Src::borrow(src.get(), WHAT) }.unwrap();
			let local = Ref::new_local(cells.get(), 0, &[s.lends()], false);
			let m = Ref::new_mut(cells.get(), 0, &[s.lends()], false);
			made.wait();
			scanned.wait();
			(
				with(local, false, |c: &(Cell<u32>, u32)| c.0.get()),
				with_mut(m, |c: &mut (Cell<u32>, u32)| c.1),
			)
		});
		made.wait();
		churn();
		scanned.wait();
		assert_eq!(worker.join().unwrap(), (Ok(3), Ok(7)));
	});
}

/// `let n: &u32 = &c.1;` of `c: &(Cell<u32>, u32)`, of `c: RefMut<(Cell<u32>, u32)>`, and of
/// `c = &mut *m`, a `RefMut` reborrowed from such an `m`, each staying on a thread that then
/// exits: `n` is `Send` and `Sync`, so it outlives that thread while `src` stands, and ends
/// when `src` moves on.
#[test]
fn sync_parts_outlive_their_thread() {
	let (cells, src) = (pair(), source());
	let sent = Sent(src.0);
	let (n, n_mut, n_inner) = std::thread::spawn(move || {
		// SAFETY: as in `Handle::with`.
		let s = unsafe { Src::borrow(sent.get(), WHAT) }.unwrap();
		let local = Ref::new_local(cells.get(), 0, &[s.lends()], false);
		let m = Ref::new_mut(cells.get(), 0, &[s.lends()], false);
		// The glue of `fn f<'a>(c: &'a (Cell<u32>, u32)) -> &'a u32`, whose referent is not
		// `Sync`.
		let part = |r: Ref| {
			// SAFETY: as in `with`.
			let held = unsafe { r.hold(Use::Shared { sync: false }) }.unwrap();
			// SAFETY: the referent is the pair, held.
			let ptr: *const u32 = unsafe { &(*r.ptr.cast::<(Cell<u32>, u32)>()).1 };
			Ref::new(ptr.cast(), 0, &[held.lends()])
		};
		let outer = Ref::new_mut(cells.get(), 0, &[s.lends()], false);
		let inner = {
			// SAFETY: as in `with_mut`.
			let mut held = unsafe { outer.hold(Use::Exclusive) }.unwrap();
			Ref::new_mut(outer.ptr, 0, &[held.lends_mut()], false)
		};
		(part(local), part(m), part(inner))
	})
	.join()
	.unwrap();
	churn();
	let read = |n: Ref| with(n, true, |n: &u32| *n);
	assert_eq!((read(n), read(n_mut), read(n_inner)), (Ok(7), Ok(7), Ok(7)));
	src.with_mut(|_| ()).unwrap();
	let outlived = Err(Status::Outlived);
	assert_eq!((read(n), read(n_mut), read(n_inner)), (outlived, outlived, outlived));
}

/// ```ignore
/// let text = String::from("dune");
/// let r: &str = &text[1..];
/// r.len();                 // stands
/// let copy = text.clone(); // a second owner, whose free ends none of `text`'s borrows
/// drop(copy);
/// r.len();                 // stands
/// drop(text);
/// r.len()                  // refused
/// ```
#[test]
fn buffer_lends_until_freed() {
	let text = rt::Buf::string("dune".to_string());
	// SAFETY: an owned buffer this test made, not yet freed.
	let r = unsafe {
		rt::Buf {
			ptr: text.ptr.wrapping_add(1),
			len: 3,
			..text
		}
		.lend_str(WHAT)
	};
	// SAFETY: a borrow `lend_str` made of the buffer, which stays live until its free below.
	let used = |r: rt::StrRef| unsafe { rt::UsedStr::of(r, WHAT) }.map(|s| s.to_string());
	assert_eq!(used(r), Ok("une".to_string()));
	// SAFETY: as above.
	let copy = unsafe { text.share(WHAT) };
	// SAFETY: the second owner, freed once.
	unsafe { copy.free() };
	assert_eq!(used(r), Ok("une".to_string()));
	// A borrow lent through a use of it names the same owner.
	// SAFETY: as above.
	let lent = {
		let held = unsafe { rt::UsedBytes::of(r.bytes, WHAT) }.unwrap();
		Ref::new(held.as_ptr().cast(), 1, &[held.lends()])
	};
	// SAFETY: the buffer's one owner, freed once.
	unsafe { text.free() };
	assert_eq!(used(r), Err(Status::Outlived));
	// SAFETY: as above.
	assert!(matches!(
		unsafe { rt::UsedBytes::of(rt::BytesRef { raw: lent }, WHAT) },
		Err(Status::Outlived)
	));
	// SAFETY: as above.
	assert_eq!(unsafe { rt::ref_bytes(r.bytes, WHAT) }.err(), Some(Status::Outlived));
}

/// A buffer moved into a call ends its borrows, as moving a `String` does.
#[test]
fn buffer_taken_ends_its_borrows() {
	let text = rt::Buf::string("dune".to_string());
	// SAFETY: an owned buffer this test made, not yet freed.
	let r = unsafe { text.lend(WHAT) };
	// SAFETY: the buffer's one owner, which the call takes.
	let taken = unsafe { text.string_in(WHAT, true) };
	assert_eq!(taken, "dune");
	// SAFETY: a borrow `lend` made, whose node outlives the buffer.
	assert!(matches!(unsafe { rt::UsedBytes::of(r, WHAT) }, Err(Status::Outlived)));
}

/// A copy-only handle returned as an Arc must keep that allocation alive, even
/// though a call only peeks at its value and never takes a checked borrow.
#[test]
fn plain_handle_keeps_the_returned_arc() {
	use std::sync::Arc;
	let value = Arc::new(42_u32);
	let weak = Arc::downgrade(&value);
	let handle = rt::Plain::of_arc(value);
	// SAFETY: the handle holds the returned count until the one free below.
	unsafe {
		let peek = rt::Plain::<u32>::peek(handle, WHAT);
		assert_eq!(*peek, 42);
		assert_eq!(std::ptr::from_ref(&*peek), weak.as_ptr());
		assert!(!rt::Plain::<u32>::borrowed(handle, WHAT));
		rt::Plain::<u32>::free(handle);
	}
	assert!(weak.upgrade().is_none());
}
