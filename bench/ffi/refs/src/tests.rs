//! Each test runs a binding's sequence of calls and checks the model accepts what Rust's
//! borrow checker accepts and fails, with `Outlived` or a lock's status, where it refuses:
//! the Rust program each mirrors is in its comment.

use super::*;
use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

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

fn source() -> Obj<Source> {
	let entries = (0..4)
		.map(|id| Entry {
			name: format!("e{id}"),
			id,
		})
		.collect();
	Obj::new(
		Source {
			entries,
			other: Entry {
				name: "other".into(),
				id: 99,
			},
			keys: vec![NonClone(1), NonClone(2)],
		},
		true,
	)
}

fn id(r: &Ref<Entry>) -> Result<u32, Status> {
	r.with(|e| e.id)
}

/// `let r = &src.entries[0]; src.len(); r.id; src.push(..); r.id // refused`
#[test]
fn shared_use_keeps_ref_mut_use_ends_it() {
	let src = source();
	let r = lend(&src, |s| &s.entries[0]).unwrap();
	src.with(|s| s.entries.len()).unwrap();
	assert_eq!(id(&r), Ok(0));
	src.with_mut(|s| s.entries.push(s.other.clone())).unwrap();
	assert_eq!(id(&r), Err(Status::Outlived));
}

/// `let r = &src.entries[0]; drop(src); r.id // refused`
#[test]
fn close_ends_ref() {
	let src = source();
	let r = lend(&src, |s| &s.entries[0]).unwrap();
	src.close().unwrap();
	assert_eq!(id(&r), Err(Status::Outlived));
}

/// A `&NonClone` crosses as `Ref<NonClone>`: no clone, no refusal.
#[test]
fn non_clone_lends() {
	let src = source();
	let k = lend(&src, |s| &s.keys[1]).unwrap();
	assert_eq!(k.with(|k| k.0), Ok(2));
	// `&str` and `&[T]` lend as fat pointers.
	let name = lend(&src, |s| s.other.name.as_str()).unwrap();
	assert_eq!(name.with(str::len), Ok(5));
}

/// `fn pick<'a>(a: &'a Source, b: &'a Source) -> &'a Entry`: the result holds both.
#[test]
fn two_lenders() {
	let a = source();
	let b = source();
	let r = lend2(&a, &b, |a, b| if a.entries.len() > 9 { &a.other } else { &b.other }).unwrap();
	assert_eq!(r.lenders(), 2);
	assert_eq!(id(&r), Ok(99));
	// Mutating the one it did not point into ends it too, as Rust's signature says.
	a.with_mut(|_| ()).unwrap();
	assert_eq!(id(&r), Err(Status::Outlived));

	let r = lend2(&a, &b, |_, b| &b.other).unwrap();
	b.close().unwrap();
	assert_eq!(id(&r), Err(Status::Outlived));
}

/// Past the inline lenders, a join node stands for all of them.
#[test]
fn three_lenders_join() {
	let (a, b, c) = (source(), source(), source());
	let ab = lend2(&a, &b, |a, _| &a.other).unwrap();
	let abc = lend2(&ab, &c, |ab, _| ab).unwrap();
	assert_eq!(abc.lenders(), 1);
	assert_eq!(id(&abc), Ok(99));
	c.with_mut(|_| ()).unwrap();
	assert_eq!(id(&abc), Err(Status::Outlived));
	assert_eq!(id(&ab), Ok(99));
}

/// `let all = &src.entries; let first = &all[0]; let _ = all; first.id`: a `Ref` lent
/// from a `Ref` names the root, so it outlives the one it came from.
#[test]
fn ref_from_ref_flattens() {
	let src = source();
	let all = lend(&src, |s| &s.entries).unwrap();
	let first = lend(&all, |all| &all[0]).unwrap();
	let _ = all;
	assert_eq!(id(&first), Ok(0));
	src.with_mut(|_| ()).unwrap();
	assert_eq!(id(&first), Err(Status::Outlived));
}

/// ```ignore
/// let m = &mut src.entries[0]; m.id = 7; m.id = 8;
/// src.len();      // ends m under NLL
/// m.id = 9;       // refused
/// ```
#[test]
fn ref_mut_ends_at_direct_use() {
	let src = source();
	let m = lend_mut(&src, |s| &mut s.entries[0]).unwrap();
	m.with_mut(|e| e.id = 7).unwrap();
	m.with_mut(|e| e.id = 8).unwrap();
	assert_eq!(m.with(|e| e.id), Ok(8));
	assert_eq!(src.with(|s| s.entries[0].id), Ok(8));
	assert_eq!(m.with_mut(|e| e.id = 9), Err(Status::Outlived));

	// And at a direct `&mut self` use, and at another `&mut` loan.
	let m = lend_mut(&src, |s| &mut s.entries[0]).unwrap();
	src.with_mut(|_| ()).unwrap();
	assert_eq!(m.with(|e| e.id), Err(Status::Outlived));
	let m1 = lend_mut(&src, |s| &mut s.entries[0]).unwrap();
	let m2 = lend_mut(&src, |s| &mut s.entries[1]).unwrap();
	assert_eq!(m1.with(|e| e.id), Err(Status::Outlived));
	assert_eq!(m2.with(|e| e.id), Ok(1));
}

/// A call through a `RefMut` holds its lender exclusively for the call alone: a direct
/// use during it fails without ending the `RefMut`, and none is held between calls.
#[test]
fn ref_mut_locks_per_call() {
	let src = source();
	let m = lend_mut(&src, |s| &mut s.entries[0]).unwrap();
	let during = m.with_mut(|_| src.with(|s| s.entries.len())).unwrap();
	assert_eq!(during, Err(Status::Exclusive));
	assert_eq!(m.with(|e| e.id), Ok(0));
	// A binding that drops the value, or whose collector never finalizes it, leaks no lock.
	let _forgotten = lend_mut(&src, |s| &mut s.entries[1]).unwrap();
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
	let m = lend_mut(&src, |s| &mut s.entries[0]).unwrap();
	let name = lend_mut(&m, |e| &mut e.name).unwrap();
	name.with_mut(|n| n.push('!')).unwrap();
	m.with_mut(|e| e.id = 1).unwrap();
	assert_eq!(name.with_mut(|n| n.push('?')), Err(Status::Outlived));
	assert_eq!(m.with(|e| e.name.clone()), Ok("e0!".into()));

	// A reborrow lives on once its parent is dropped unused, as moving `m` into it would.
	let name = lend_mut(&m, |e| &mut e.name).unwrap();
	let _ = m;
	assert_eq!(name.with(String::len), Ok(3));
	// And ends with the root.
	src.with(|_| ()).unwrap();
	assert_eq!(name.with(String::len), Err(Status::Outlived));
}

/// `let m = &mut src.entries[0]; let r: &String = &m.name; m.len(); r.len(); m.id = 1;
/// r.len() // refused`
#[test]
fn shared_reborrow_of_ref_mut() {
	let src = source();
	let m = lend_mut(&src, |s| &mut s.entries[0]).unwrap();
	let r = lend(&m, |e| &e.name).unwrap();
	m.with(|e| e.id).unwrap();
	assert_eq!(r.with(String::len), Ok(2));
	m.with_mut(|e| e.id = 1).unwrap();
	assert_eq!(r.with(String::len), Err(Status::Outlived));
}

/// `fn first<'a>(s: &'a mut Source) -> &'a Entry`: the `&mut` loan lasts as long as the
/// shared result, so a direct `&self` use of the source ends it.
#[test]
fn mut_param_shared_result() {
	let src = source();
	let r = lend_mut_shared(&src, |s| &s.entries[0]).unwrap();
	assert_eq!(id(&r), Ok(0));
	src.with(|_| ()).unwrap();
	assert_eq!(id(&r), Err(Status::Outlived));
}

/// ```ignore
/// let mut it = src.entries.iter().filter(|e| e.id % 2 == 1);
/// let a = it.next().unwrap(); let b = it.next().unwrap();
/// drop(it); a.id.max(b.id);     // both live past later `next`s and the iterator
/// ```
/// and the predicate runs only on the items `next` reached.
#[test]
fn lazy_iter_items_outlive_next_and_iterator() {
	let src = source();
	let calls = Arc::new(AtomicUsize::new(0));
	let counted = calls.clone();
	let it = borrowing(&src, move |s| {
		s.entries.iter().filter(move |e| {
			counted.fetch_add(1, Ordering::Relaxed);
			e.id % 2 == 1
		})
	})
	.unwrap();
	let a = it.next_ref().unwrap().unwrap();
	assert_eq!(calls.load(Ordering::Relaxed), 2);
	let b = it.next_ref().unwrap().unwrap();
	assert_eq!(calls.load(Ordering::Relaxed), 4);
	it.close().unwrap();
	assert_eq!(id(&a).unwrap().max(id(&b).unwrap()), 3);
	src.with_mut(|_| ()).unwrap();
	assert_eq!(id(&a), Err(Status::Outlived));
}

/// `let it = src.entries.iter(); src.entries.push(..); it.next() // refused`
#[test]
fn iter_outlived_by_source_mut() {
	let src = source();
	let it = borrowing(&src, |s| s.entries.iter()).unwrap();
	src.with_mut(|s| s.entries.clear()).unwrap();
	assert!(matches!(it.next_ref(), Err(Status::Outlived)));
	it.close().unwrap();
}

/// ```ignore
/// let mut it = src.entries.iter_mut();
/// let a = it.next().unwrap(); let b = it.next().unwrap();
/// a.id += b.id; b.id += 1; a.id += 1;   // disjoint, both live
/// src.len(); a.id                        // refused
/// ```
#[test]
fn iter_mut_items_are_disjoint_and_live() {
	let src = source();
	let it = borrowing_mut(&src, |s| s.entries.iter_mut()).unwrap();
	let a = next_mut(&it).unwrap().unwrap();
	let b = next_mut(&it).unwrap().unwrap();
	let bid = b.with(|e| e.id).unwrap();
	a.with_mut(|e| e.id += bid).unwrap();
	b.with_mut(|e| e.id += 1).unwrap();
	a.with_mut(|e| e.id += 1).unwrap();
	assert_eq!(a.with(|e| e.id), Ok(2));
	assert_eq!(b.with(|e| e.id), Ok(2));
	it.close().unwrap();
	assert_eq!(a.with(|e| e.id), Ok(2));
	src.with(|_| ()).unwrap();
	assert_eq!(a.with(|e| e.id), Err(Status::Outlived));
	assert_eq!(b.with(|e| e.id), Err(Status::Outlived));
}

/// ```ignore
/// fn matching<'a, 'b>(f: &'a Filter, entries: &'b Source) -> impl Iterator<Item = &'b Entry> + use<'a, 'b>
/// let e = matching(&f, &src).next().unwrap(); drop(f); e.id    // fine
/// ```
#[test]
fn item_lifetime_names_only_its_lender() {
	struct Filter {
		odd: bool,
	}
	let filter = Obj::new(Filter { odd: true }, true);
	let src = source();
	let it = borrowing2(&filter, &src, |f, s| {
		s.entries.iter().filter(move |e| (e.id % 2 == 1) == f.odd)
	})
	.unwrap();
	let e = it.next_ref().unwrap().unwrap();
	assert_eq!(e.lenders(), 1);
	filter.close().unwrap();
	assert_eq!(id(&e), Ok(1));
	// The iterator itself holds the filter, so its next `next` is refused.
	assert!(matches!(it.next_ref(), Err(Status::Outlived)));
}

/// Owned items move out, `!Clone` ones included, each dropped when the caller drops it.
#[test]
fn owned_items_move_out() {
	let src = source();
	let it = borrowing(&src, |s| s.keys.iter().map(|k| NonClone(k.0 * 10))).unwrap();
	let first = it.next().unwrap().unwrap();
	let second = it.next().unwrap().unwrap();
	assert_eq!(it.next().unwrap(), None);
	let _ = second;
	assert_eq!(first, NonClone(10));
	// `()`, `Option`, and `Result` items are owned values like any other.
	let units = borrowing(&src, |s| s.entries.iter().map(|_| ())).unwrap();
	assert_eq!(units.next(), Ok(Some(())));
	let results = borrowing(&src, |s| {
		s.entries
			.iter()
			.map(|e| if e.id == 1 { Err(e.id) } else { Ok(Some(e.id)) })
	})
	.unwrap();
	assert_eq!(results.next(), Ok(Some(Ok(Some(0)))));
	assert_eq!(results.next(), Ok(Some(Err(1))));
}

/// A guard with drop glue holds its lender for its life, so its `Drop` never meets a
/// changed or freed one: `let g = src.guard(); src.len() // refused while g lives`.
struct Guard<'a> {
	count: &'a Cell<u32>,
}

impl Drop for Guard<'_> {
	fn drop(&mut self) {
		self.count.set(self.count.get() + 1);
	}
}

/// A `!Sync` lender's guard: held exclusively for its life, under design (a), so it may
/// move to another thread, be used there, and drop there.
#[test]
fn non_sync_guard_moves_threads() {
	let src = Obj::new(Cell::new(0u32), false);
	let guard = borrowing(&src, |c| Guard { count: c }).unwrap();
	assert_eq!(src.with(Cell::get), Err(Status::Exclusive));
	assert_eq!(src.close(), Err(Status::Borrowed));
	std::thread::spawn(move || {
		guard.with_mut(|g| g.count.set(g.count.get() + 10)).unwrap();
		guard.close().unwrap();
	})
	.join()
	.unwrap();
	assert_eq!(src.with(Cell::get), Ok(11));
}

/// A `Sync` lender's guard holds it shared: `&self` uses go on, `&mut self` ones wait.
#[test]
fn sync_guard_holds_shared() {
	struct Counter(std::sync::atomic::AtomicU32);
	struct Tally<'a>(&'a Counter);
	impl Drop for Tally<'_> {
		fn drop(&mut self) {
			self.0.0.fetch_add(1, Ordering::Relaxed);
		}
	}
	let src = Obj::new(Counter(0.into()), true);
	let tally = borrowing(&src, Tally).unwrap();
	assert_eq!(src.with(|c| c.0.load(Ordering::Relaxed)), Ok(0));
	assert_eq!(src.with_mut(|_| ()), Err(Status::Borrowed));
	tally.close().unwrap();
	assert_eq!(src.with(|c| c.0.load(Ordering::Relaxed)), Ok(1));
}

/// A `!Sync` lender with no drop glue on the way, such as `slice::Iter` over `Cell`s:
/// each call holds it on its own thread alone, so the iterator and its items may move
/// between calls but never run on two threads at once.
#[test]
fn non_sync_iter_holds_per_call() {
	let src = Obj::new(vec![Cell::new(1u32), Cell::new(2)], false);
	let it = Arc::new(borrowing(&src, |v| v.iter()).unwrap());
	let first = it.next_ref().unwrap().unwrap();
	let moved = it.clone();
	let second = std::thread::spawn(move || moved.next_ref().unwrap().unwrap())
		.join()
		.unwrap();
	assert_eq!(second.with(Cell::get), Ok(2));

	// While one thread is inside a call, another's is refused.
	let (inside, wait) = std::sync::mpsc::channel();
	let (release, done) = std::sync::mpsc::channel::<()>();
	let user = std::thread::spawn(move || {
		first.with(|c| {
			inside.send(()).unwrap();
			done.recv().unwrap();
			c.get()
		})
	});
	wait.recv().unwrap();
	assert_eq!(second.with(Cell::get), Err(Status::Thread));
	release.send(()).unwrap();
	assert_eq!(user.join().unwrap(), Ok(1));
}

/// A binding drops a lent value without a call: nothing to free, so the collector's
/// timing can't hold a lock, and only the slab's node outlives it.
#[test]
fn values_need_no_free() {
	let src = source();
	for _ in 0..100 {
		let _ = lend(&src, |s| &s.entries[0]).unwrap();
		let _ = lend_mut(&src, |s| &mut s.entries[0]).unwrap();
	}
	assert_eq!(src.with_mut(|_| ()), Ok(()));
}

#[test]
fn sizes() {
	println!(
		"Node {} Ref<Entry> {} Ref<str> {} RefMut<Entry> {} Lend {}",
		std::mem::size_of::<Node>(),
		std::mem::size_of::<Ref<Entry>>(),
		std::mem::size_of::<Ref<str>>(),
		std::mem::size_of::<RefMut<Entry>>(),
		std::mem::size_of::<Lend>()
	);
}
