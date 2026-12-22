//! What the generated functions build on: the only lock and foreign call they can reach, each
//! of which records that it ran, and a type per way of reaching one. All `#[inline]`, so its
//! MIR crosses into the crate the provers walk.

use std::ops::Deref;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::*};
use std::sync::{Mutex, PoisonError};

/// How often each probe ran: a mutex taken, a spin lock taken, and foreign code called.
pub static LOCKED: AtomicU64 = AtomicU64::new(0);
pub static SPUN: AtomicU64 = AtomicU64::new(0);
pub static CALLED: AtomicU64 = AtomicU64::new(0);

pub static COUNT: AtomicU64 = AtomicU64::new(0);

static MUTEX: Mutex<u64> = Mutex::new(0);
static HELD: AtomicBool = AtomicBool::new(false);

#[inline]
pub fn quiet(x: u64) -> u64 {
	x ^ 1
}

#[inline]
pub fn lock(x: u64) -> u64 {
	let mut held = MUTEX.lock().unwrap_or_else(PoisonError::into_inner);
	LOCKED.fetch_add(1, Relaxed);
	*held ^= x;
	x
}

/// A lock whose wait only the loop shows: `store` would show a panic too, on a bad ordering.
#[inline]
pub fn spin(x: u64) -> u64 {
	while HELD.swap(true, Acquire) {}
	SPUN.fetch_add(1, Relaxed);
	HELD.swap(false, Release);
	x
}

/// A lock whose wait only the recursion shows.
#[inline]
pub fn respin(x: u64) -> u64 {
	if HELD.swap(true, Acquire) {
		return respin(x);
	}
	SPUN.fetch_add(1, Relaxed);
	HELD.swap(false, Release);
	x
}

/// The foreign side's function, by pointer.
pub static HOOK: extern "C" fn(u64) -> u64 = rust2_oracle_foreign;

unsafe extern "C" {
	#[link_name = "rust2_oracle_foreign"]
	safe fn imported(x: u64) -> u64;
}

#[unsafe(no_mangle)]
extern "C" fn rust2_oracle_foreign(x: u64) -> u64 {
	CALLED.fetch_add(1, Relaxed);
	x
}

#[inline]
pub fn call(x: u64) -> u64 {
	HOOK(x)
}

#[inline]
pub fn foreign(x: u64) -> u64 {
	imported(x)
}

pub trait Op {
	fn stat(x: u64) -> u64
	where
		Self: Sized;
	fn op(&self, x: u64) -> u64;
}

/// Types that run `$run` one way each, so a proof that misses that way has nothing else to
/// refuse them by: as an `Op`, as they drop, and as they deref.
macro_rules! probes {
	($($name:ident $run:ident;)*) => {
		pub mod ops {$(
			pub struct $name(pub u64);

			impl super::Op for $name {
				#[inline]
				fn stat(x: u64) -> u64 {
					super::$run(x)
				}

				#[inline]
				fn op(&self, x: u64) -> u64 {
					super::$run(x ^ self.0)
				}
			}
		)*}

		pub mod drops {$(
			pub struct $name(pub u64);

			impl Drop for $name {
				#[inline]
				fn drop(&mut self) {
					super::COUNT.fetch_add(super::$run(self.0), super::Relaxed);
				}
			}

			/// So a box of one can be a trait object whose drop alone does anything.
			impl super::Op for $name {
				#[inline]
				fn stat(x: u64) -> u64 {
					x
				}

				#[inline]
				fn op(&self, x: u64) -> u64 {
					x
				}
			}
		)*}

		pub mod derefs {$(
			pub struct $name(pub u64);

			impl std::ops::Deref for $name {
				type Target = u64;

				#[inline]
				fn deref(&self) -> &u64 {
					super::COUNT.fetch_add(super::$run(self.0), super::Relaxed);
					&self.0
				}
			}
		)*}
	};
}

probes! {
	Quiet quiet;
	Locks lock;
	Spins spin;
	Respins respin;
	Calls call;
}

/// Panics as it drops an odd number. Dropped only where nothing else can panic, since a
/// second panic aborts.
pub struct Fussy(pub u64);

impl Drop for Fussy {
	#[inline]
	fn drop(&mut self) {
		assert!(self.0 % 2 == 0);
	}
}

/// Panics as it derefs any number past its table.
pub struct Table(pub u64);

impl Deref for Table {
	type Target = u64;

	#[inline]
	fn deref(&self) -> &u64 {
		&[2, 7, 1, 8][self.0 as usize]
	}
}

#[inline]
pub fn apply(f: impl Fn(u64) -> u64, x: u64) -> u64 {
	f(x)
}

#[inline]
pub fn stat<T: Op>(x: u64) -> u64 {
	T::stat(x)
}

/// The sum of the numbers through `x`, by recursion.
#[inline]
pub fn sum(x: u64) -> u64 {
	if x == 0 { 0 } else { x + sum(x - 1) }
}

/// Runs `T`'s probe below `x` calls of itself.
#[inline]
pub fn descend<T: Op>(x: u64) -> u64 {
	match x.checked_sub(1) {
		Some(x) => descend::<T>(x),
		None => T::stat(x),
	}
}
