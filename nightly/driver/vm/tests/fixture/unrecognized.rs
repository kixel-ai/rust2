#![feature(liballoc_internals)]

extern crate alloc;

#[test]
fn unrecognized() {
	let initialized = Box::new(std::mem::MaybeUninit::new([1, 2]));
	let _ = alloc::boxed::box_assume_init_into_vec_unsafe(initialized);
}
