//! A model check of the runtime's borrow state, `std/borrow.rs`, under loom: every
//! interleaving of shared borrows, through the table or the count, against an exclusive
//! borrow, a move, or a drop, and pins and local borrows of a value that is not `Sync`
//! beside each other and against those, within a preemption bound. Each borrow reads or writes a loom
//! cell, which fails the model on any access the borrow check let race, and each outcome
//! is checked against what a serial order would allow.

use loom::cell::UnsafeCell;
use loom::sync::Arc;
use loom::sync::atomic::{self, AtomicUsize};
use loom::thread::{self, yield_now};

/// Wait out another thread's step, which loom must schedule. Past the first wait, loom
/// explores no other order of the threads, which would only repeat the wait: its search
/// would otherwise follow two waiting threads handing the processor back and forth.
fn relax(spins: &mut u32) {
	*spins += 1;
	if *spins > 1 {
		loom::skip_branch();
	}
	yield_now();
}

/// The runtime's refusals, of which the borrow state returns these.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Status {
	Moved,
	Exclusive,
	Borrowed,
	Thread,
}

#[path = "../std/borrow.rs"]
#[allow(dead_code, reason = "the model drives part of what the runtime uses")]
mod borrow;
#[path = "loom/verdict.rs"]
mod verdict;

use borrow::{Borrow, EXCLUSIVE, TAKEN, Table};

/// A handle's borrow state and its value, beside a table of `columns` columns of `rows`.
struct Handle {
	borrow: Borrow,
	value: UnsafeCell<u64>,
	slots: Vec<AtomicUsize>,
	rows: usize,
}

impl Handle {
	fn new(columns: usize, rows: usize, biased: bool) -> Arc<Self> {
		let borrow = Borrow::new(0);
		borrow.bias.store(biased, atomic::Ordering::Relaxed);
		Arc::new(Self {
			borrow,
			value: UnsafeCell::new(0),
			slots: (0..columns * rows).map(|_| AtomicUsize::new(0)).collect(),
			rows,
		})
	}

	/// A local lender after it has published a loan.
	fn lender() -> Arc<Self> {
		let handle = Self::new(1, 1, false);
		handle.borrow.pinnable.store(true, atomic::Ordering::Relaxed);
		handle
	}

	fn table(&self) -> Table<'_> {
		Table::new(&self.slots, self.rows)
	}

	/// Read the value under a shared borrow from `column`, if granted.
	fn read(&self, column: usize) -> Result<u64, Status> {
		let table = self.table();
		let listed = self.borrow.share(Some(&table), || column)?;
		let value = self.value.with(|value| unsafe { *value });
		self.borrow.unshare(&table, column, listed);
		Ok(value)
	}

	/// Add one to the value under an exclusive borrow, if granted.
	fn write(&self) -> Result<(), Status> {
		self.borrow.take(&self.table(), EXCLUSIVE)?;
		self.value.with_mut(|value| unsafe { *value += 1 });
		self.borrow.set(0);
		Ok(())
	}

	/// Read a value that is not `Sync` under a pin, if granted.
	fn pinned(&self) -> Result<u64, Status> {
		self.borrow.pin()?;
		let value = self.value.with(|value| unsafe { *value });
		self.borrow.unpin();
		Ok(value)
	}

	/// Read a value that is not `Sync` under a local borrow on the thread whose id is `me`,
	/// if granted.
	fn local(&self, me: usize) -> Result<u64, Status> {
		assert!(self.borrow.local(me)?, "a thread's only borrow");
		let value = self.value.with(|value| unsafe { *value });
		self.borrow.set(0);
		Ok(value)
	}

	/// Drop the value, as a binding's close does: false once already dropped.
	fn close(&self) -> Result<bool, Status> {
		match self.borrow.take(&self.table(), TAKEN) {
			Ok(()) => {
				self.value.with_mut(|value| unsafe { *value = u64::MAX });
				Ok(true)
			}
			Err(Status::Moved) => Ok(false),
			Err(status) => Err(status),
		}
	}

	/// No slot names the handle, nor does the count or a pin, once every borrow ended.
	fn settled(&self) {
		assert!(self.slots.iter().all(|slot| slot.load(atomic::Ordering::Relaxed) == 0));
		let state = self.borrow.state.load(atomic::Ordering::Relaxed);
		assert!(matches!(state, 0 | TAKEN), "state {state:#x}");
		assert!(!self.borrow.borrowed(&self.table()));
	}
}

fn model(f: impl Fn() + Sync + Send + 'static) {
	let mut builder = loom::model::Builder::new();
	builder.preemption_bound = Some(3);
	builder.check(f);
}

/// Two biased readers in their own columns and a writer: the writer's update races no read,
/// and a writer refused saw a reader in the table, so some read happened.
#[test]
fn biased_readers_and_writer() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let handle = Handle::new(2, 1, true);
		let readers: Vec<_> = (0..2)
			.map(|column| {
				let handle = handle.clone();
				thread::spawn(move || handle.read(column))
			})
			.collect();
		let wrote = handle.write();
		let reads: Vec<_> = readers.into_iter().map(|reader| reader.join().unwrap()).collect();
		match wrote {
			Ok(()) => assert!(
				reads
					.iter()
					.all(|read| matches!(read, Ok(0 | 1) | Err(Status::Exclusive)))
			),
			Err(status) => {
				// A refused writer changed nothing, so every read ran.
				assert_eq!(status, Status::Borrowed);
				assert!(reads.iter().all(|read| *read == Ok(0)));
			}
		}
		handle.settled();
	});
}

/// Readers that start on the count bias the handle once they meet, and a writer meanwhile
/// races no read, whichever path each read took.
#[test]
fn bias_taken_mid_run() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let handle = Handle::new(2, 1, false);
		let other = handle.clone();
		let reader = thread::spawn(move || {
			let a = other.read(1);
			let b = other.read(1);
			(a, b)
		});
		let first = handle.read(0);
		let wrote = handle.write();
		let (a, b) = reader.join().unwrap();
		assert_eq!(first, Ok(0));
		if wrote.is_err() {
			assert!(a.is_ok() || b.is_ok());
		}
		handle.settled();
	});
}

/// A refused writer leaves the bias set, so a second writer still finds the reader it
/// refused: two writes in turn against one long read.
#[test]
fn refused_writer_keeps_bias() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let handle = Handle::new(2, 1, true);
		let other = handle.clone();
		let reader = thread::spawn(move || {
			let table = other.table();
			let listed = other.borrow.share(Some(&table), || 1)?;
			let first = other.value.with(|value| unsafe { *value });
			yield_now();
			let second = other.value.with(|value| unsafe { *value });
			other.borrow.unshare(&table, 1, listed);
			assert_eq!(first, second, "a write ran inside a shared borrow");
			Ok::<_, Status>(())
		});
		let _ = handle.write();
		let _ = handle.write();
		assert!(matches!(reader.join().unwrap(), Ok(()) | Err(Status::Exclusive)));
		handle.settled();
	});
}

/// Two readers in one column, which share a slot, against a close: the second falls back
/// to the count, and a close refused found one of them.
#[test]
fn shared_column_and_close() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let handle = Handle::new(1, 1, true);
		let other = handle.clone();
		let reader = thread::spawn(move || other.read(0));
		let read = handle.read(0);
		let closed = handle.close();
		let other = reader.join().unwrap();
		assert!(matches!(read, Ok(0)));
		match closed {
			Ok(true) => assert!(matches!(other, Ok(0) | Err(Status::Moved))),
			Ok(false) => unreachable!("closed twice"),
			Err(status) => {
				assert_eq!(status, Status::Borrowed);
				assert_eq!(other, Ok(0));
			}
		}
		assert_eq!(handle.close(), Ok(closed.is_err()));
		handle.settled();
	});
}

/// The ids of three threads, as the runtime's `thread` gives them: even.
const IDS: [usize; 3] = [2, 4, 6];

/// A pin, a local borrow on another thread, and a writer, of a value that is not `Sync`: the
/// pin and the local borrow hold it together, neither races the writer, and each refusal
/// names what held the value.
#[test]
fn pin_against_local_and_writer() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let handle = Handle::lender();
		let (pinner, local) = (handle.clone(), handle.clone());
		let pinner = thread::spawn(move || pinner.pinned());
		let local = thread::spawn(move || local.local(IDS[1]));
		let wrote = handle.write();
		let (pinned, local) = (pinner.join().unwrap(), local.join().unwrap());
		assert!(matches!(pinned, Ok(0 | 1) | Err(Status::Exclusive)), "{pinned:?}");
		assert!(matches!(local, Ok(0 | 1) | Err(Status::Exclusive)), "{local:?}");
		// Neither borrow refused the other: each refusal met the writer.
		if let Err(status) = wrote {
			assert_eq!(status, Status::Borrowed);
			assert!(pinned.is_ok() || local.is_ok());
		}
		handle.settled();
	});
}

/// Two pins on their own threads, which hold the value together, against a close: a close
/// refused found one of them, and one granted ran after both or refused the rest.
#[test]
fn pins_share_against_close() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let handle = Handle::lender();
		let pinners: Vec<_> = (0..2)
			.map(|_| {
				let handle = handle.clone();
				thread::spawn(move || handle.pinned())
			})
			.collect();
		let closed = handle.close();
		let pins: Vec<_> = pinners.into_iter().map(|pinner| pinner.join().unwrap()).collect();
		assert!(
			pins.iter().all(|pin| matches!(pin, Ok(0) | Err(Status::Moved))),
			"{pins:?}"
		);
		match closed {
			Ok(true) => {}
			Ok(false) => unreachable!("closed twice"),
			Err(status) => {
				assert_eq!(status, Status::Borrowed);
				assert!(pins.iter().any(Result::is_ok));
			}
		}
		assert_eq!(handle.close(), Ok(closed.is_err()));
		handle.settled();
	});
}

/// A pin racing two writes in turn: a pin the first write refused never refuses the second,
/// which only a pin granted may, as a serial order would have it.
#[test]
fn refused_pin_refuses_no_write() {
	let Some(_pass) = verdict::needed() else {
		return;
	};
	model(|| {
		let handle = Handle::lender();
		let pinner = handle.clone();
		let pinner = thread::spawn(move || pinner.pinned());
		let first = handle.write();
		let second = handle.write();
		let pinned = pinner.join().unwrap();
		assert!(matches!(pinned, Ok(0..=2) | Err(Status::Exclusive)), "{pinned:?}");
		for wrote in [first, second] {
			if let Err(status) = wrote {
				assert_eq!(status, Status::Borrowed);
				assert!(pinned.is_ok(), "a refused pin refused a write");
			}
		}
		handle.settled();
	});
}

/// Each refusal between pins, local borrows, and an exclusive borrow, on one thread.
#[test]
fn pin_statuses() {
	model(|| {
		let handle = Handle::lender();
		let table = handle.table();
		let [me, other, _] = IDS;
		let borrow = &handle.borrow;
		// A pin beside a local borrow, on its thread or any other.
		assert_eq!(borrow.local(me), Ok(true));
		for _ in 0..2 {
			assert_eq!(borrow.pin(), Ok(()));
		}
		assert_eq!(borrow.local(me), Ok(false));
		assert_eq!(borrow.local(other), Err(Status::Thread));
		assert_eq!(borrow.take(&table, EXCLUSIVE), Err(Status::Borrowed));
		borrow.set(0);
		// Pins alone keep out an exclusive borrow, but not another thread's local one.
		assert!(borrow.borrowed(&table));
		assert_eq!(borrow.take(&table, EXCLUSIVE), Err(Status::Borrowed));
		assert_eq!(borrow.local(other), Ok(true));
		borrow.set(0);
		borrow.unpin();
		assert_eq!(borrow.take(&table, EXCLUSIVE), Err(Status::Borrowed));
		borrow.unpin();
		handle.settled();
		borrow.take(&table, EXCLUSIVE).unwrap();
		assert_eq!(borrow.pin(), Err(Status::Exclusive));
		borrow.set(TAKEN);
		assert_eq!(borrow.pin(), Err(Status::Moved));
	});
}
