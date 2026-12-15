#[test]
fn a_panics() {
	panic!()
}
#[test]
#[should_panic(expected = "absent")]
fn b_expected() {
	panic!("wrong message")
}

#[test]
#[should_panic(expected = "needle")]
fn matches_literal() {
	panic!("a needle here")
}

#[test]
#[should_panic(expected = "value 42")]
fn matches_formatted() {
	let n = 42;
	panic!("a value {n}!");
}

#[test]
#[should_panic(expected = "deadline")]
fn matches_expect() {
	None::<u32>.expect("deadline");
}
#[test]
#[should_panic(expected = "Option::unwrap")]
fn matches_unwrap() {
	None::<u32>.unwrap();
}

#[test]
#[should_panic(expected = "deadline: 42")]
fn matches_result() {
	Err::<(), _>(42).expect("deadline");
}

#[test]
#[should_panic(expected = "attempt to divide by zero")]
fn matches_arithmetic() {
	fn divide(n: u32) -> u32 {
		1 / n
	}
	divide(0);
}

#[test]
#[should_panic(expected = "index out of bounds: the len is 2 but the index is 3")]
fn matches_bounds() {
	fn read(i: usize) -> u32 {
		[1, 2][i]
	}
	read(3);
}

#[test]
#[should_panic(expected = "failed: mismatch 42\n  left: 7\n right: 8")]
fn matches_assert_eq() {
	let n = 42;
	assert_eq!(7, 8, "mismatch {n}");
}

#[test]
#[should_panic(expected = "left: [1]")]
fn matches_slice() {
	let a = [1u8];
	let b = [2u8];
	assert_eq!(a[..], b[..]);
}

#[test]
#[should_panic(expected = "explicit panic")]
fn matches_default() {
	panic!()
}

#[test]
#[should_panic(expected = "42")]
fn matches_display() {
	panic!("{}", 42)
}

#[test]
#[should_panic(expected = "no entry found for key")]
fn matches_map() {
	let m = std::collections::BTreeMap::<u32, u32>::new();
	let _ = m[&1];
}

#[test]
#[should_panic(expected = "index out of bounds: the len is 1 but the index is 2")]
fn matches_vec() {
	let v = vec![0];
	let _ = v[2];
}

use std::sync::atomic::{AtomicU8, Ordering::*, compiler_fence, fence};

macro_rules! panics {
	($name:ident, $message:literal, $body:expr) => {
		#[test]
		#[should_panic(expected = $message)]
		fn $name() {
			let _ = $body;
		}
	};
}

panics!(
	matches_range,
	"range end index 5 out of range for slice of length 2",
	&vec![1, 2][1..5]
);
panics!(
	matches_start,
	"range start index 3 out of range for slice of length 2",
	&vec![1, 2][3..5]
);
panics!(
	matches_reverse,
	"slice index starts at 2 but ends at 1",
	&vec![1, 2][2..1]
);
panics!(
	matches_inclusive,
	"range end index 2 out of range for slice of length 2",
	&vec![1, 2][..=2]
);
panics!(matches_split, "mid > len", [1, 2].split_at(3));
panics!(
	matches_str_start,
	"start byte index 4 is out of bounds for string of length 3",
	&"abc"[4..]
);
panics!(
	matches_str_end,
	"end byte index 3 is out of bounds for string of length 3",
	&"abc"[..=3]
);
panics!(
	matches_str_reverse,
	"byte range starts at 2 but ends at 1",
	&"abc"[2..1]
);
panics!(
	matches_str_char,
	"start byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)",
	&"aé"[2..]
);
panics!(
	matches_str_char_end,
	"end byte index 1 is not a char boundary; it is inside 'é' (bytes 0..2 of string)",
	&"é"[..1]
);
panics!(
	matches_copy,
	"copy_from_slice: source slice length (1) does not match destination slice length (2)",
	[1, 2].copy_from_slice(&[3])
);
panics!(matches_within, "dest is out of bounds", [1, 2].copy_within(0..2, 1));
panics!(
	matches_within_range,
	"range end index 5 out of range for slice of length 2",
	[1, 2].copy_within(3..5, 0)
);
panics!(
	matches_remove,
	"removal index (is 3) should be < len (is 2)",
	vec![1, 2].remove(3)
);
panics!(
	matches_swap,
	"swap_remove index (is 2) should be < len (is 2)",
	vec![1, 2].swap_remove(2)
);
panics!(
	matches_split_off,
	"`at` split index (is 3) should be <= len (is 2)",
	vec![1, 2].split_off(3)
);
panics!(
	matches_drain,
	"range start index 3 out of range for slice of length 2",
	vec![1, 2].drain(3..)
);

fn ordering(order: std::sync::atomic::Ordering) -> std::sync::atomic::Ordering {
	order
}

panics!(
	matches_load,
	"there is no such thing as a release load",
	AtomicU8::new(0).load(ordering(Release))
);
panics!(
	matches_load_both,
	"there is no such thing as an acquire-release load",
	AtomicU8::new(0).load(ordering(AcqRel))
);
panics!(
	matches_store,
	"there is no such thing as an acquire store",
	AtomicU8::new(0).store(1, ordering(Acquire))
);
panics!(
	matches_store_both,
	"there is no such thing as an acquire-release store",
	AtomicU8::new(0).store(1, ordering(AcqRel))
);
panics!(
	matches_compare,
	"there is no such thing as a release failure ordering",
	AtomicU8::new(0).compare_exchange(0, 1, SeqCst, ordering(Release))
);
panics!(
	matches_weak,
	"there is no such thing as an acquire-release failure ordering",
	AtomicU8::new(0).compare_exchange_weak(0, 1, SeqCst, ordering(AcqRel))
);
panics!(
	matches_fence,
	"there is no such thing as a relaxed fence",
	fence(ordering(Relaxed))
);
panics!(
	matches_compiler_fence,
	"there is no such thing as a relaxed fence",
	compiler_fence(ordering(Relaxed))
);
