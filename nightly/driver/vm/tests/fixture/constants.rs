fn inc(x: u16) -> u16 {
	x + 1
}
const TABLE: [fn(u16) -> u16; 1] = [inc];
const WORDS: &[u16] = &[257, 1025, 0xabcd, 42];
const NAMES: [&str; 2] = ["short", "λ"];
#[test]
fn promoted() {
	assert!(TABLE[0](41) == 42);
	assert!(NAMES[1] == "λ");
	assert!(WORDS[2] == 0xabcd);
	let names = &NAMES;
	assert!(names[0].as_bytes() == b"short");
	assert!(format!("{}:{}", names[1], 3).as_bytes() == "λ:3".as_bytes());
}

#[test]
fn chunks() {
	let bytes = [99u8, 1, 2, 3, 4, 5, 6, 7, 8, 9];
	let (chunk, tail) = bytes[1..].split_first_chunk::<8>().unwrap();
	let copy = *chunk;
	assert!(copy == [1, 2, 3, 4, 5, 6, 7, 8]);
	let [_, mid @ .., _] = chunk;
	let narrow: &[u8] = mid;
	assert!(narrow == [2, 3, 4, 5, 6, 7]);
	assert!(tail == [9]);
	let wide = &bytes[2..9];
	if let [3, sub @ .., 8] = &wide[1..] {
		assert!(sub == [4, 5, 6, 7]);
	} else {
		panic!()
	}
}

struct NonCopy(u32);
impl Clone for NonCopy {
	fn clone(&self) -> Self {
		Self(self.0 + 1)
	}
}

#[test]
fn cloned() {
	let src = [NonCopy(41)];
	let mut dst = Vec::new();
	dst.extend_from_slice(&src);
	assert!(dst[0].0 == 42 && src[0].0 == 41);
}

#[derive(Copy)]
struct Custom(u8);
impl Clone for Custom {
	fn clone(&self) -> Self {
		Custom(self.0 + 1)
	}
}
#[test]
fn custom_copy_clone() {
	let src = [Custom(3)];
	let mut dst = src.to_vec();
	dst.extend_from_slice(&src);
	assert!(dst[0].0 == 4 && dst[1].0 == 4);
}

#[test]
fn shared_static() {
	use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

	static COUNTERS: [AtomicU8; 2] = [AtomicU8::new(0), AtomicU8::new(7)];
	static VIEWS: (&[AtomicU8], &[AtomicU8]) = (&COUNTERS, &COUNTERS);
	VIEWS.0[0].store(42, Relaxed);
	assert!(VIEWS.1[0].load(Relaxed) == 42);
	assert!(VIEWS.1[1].load(Relaxed) == 7);
	assert!(COUNTERS[0].load(Relaxed) == 42);
}
