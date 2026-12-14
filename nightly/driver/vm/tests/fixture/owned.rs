use std::sync::atomic::{AtomicBool, AtomicI16, AtomicU8, Ordering::*};

struct Guard<'a>(&'a mut i32);
impl Drop for Guard<'_> {
	fn drop(&mut self) {
		*self.0 += 1;
	}
}

#[test]
fn boxes() {
	let mut n = 0;
	{
		let b = Box::new(Guard(&mut n));
		*b.0 = 4;
		drop(b);
	}
	assert!(n == 5);
	let mut b = Box::new((1u8, 2u8));
	b.0 += 3;
	assert!(*b == (4, 2));
	let wrapped = Some(b);
	let nested = wrapped.as_ref().unwrap();
	assert!(nested.0 == 4);
}

#[test]
fn atomic() {
	static COUNT: AtomicU8 = AtomicU8::new(3);
	assert!(COUNT.fetch_add(1, Relaxed) == 3);
	assert!(COUNT.load(Relaxed) == 4);
	let flag = AtomicBool::new(true);
	assert!(flag.fetch_nand(true, SeqCst) && !flag.load(Relaxed));
	let signed = AtomicI16::new(-3);
	assert!(signed.fetch_max(7, Relaxed) == -3 && signed.into_inner() == 7);
	let a = AtomicU8::new(255);
	assert!(a.fetch_add(2, Relaxed) == 255);
	assert!(a.load(Acquire) == 1);
	a.store(2, Release);
	assert!(a.compare_exchange(2, 3, AcqRel, Acquire) == Ok(2));
	assert!(a.compare_exchange(2, 7, SeqCst, Relaxed) == Err(3));
	assert!(a.swap(5, SeqCst) == 3 && a.into_inner() == 5);
}

#[test]
fn repeat_one() {
	let mut n = 0;
	{
		let a = [Box::new(Guard(&mut n)); 1];
		*a[0].0 = 41;
	}
	assert!(n == 42);
}

#[test]
fn fences() {
	std::sync::atomic::fence(SeqCst);
	std::sync::atomic::compiler_fence(Acquire);
}
