//! Private ABI. The browser backend owns every allocation and stream.
#![no_std]
#![cfg_attr(
	not(test),
	deny(
		clippy::unwrap_used,
		clippy::expect_used,
		clippy::panic,
		clippy::indexing_slicing,
		clippy::arithmetic_side_effects,
		clippy::await_holding_lock
	)
)]

extern crate alloc;
use alloc::{boxed::Box, vec};
use core::{ptr, slice};
#[path = "../../src/native.rs"]
mod native;
use native::{Decoder, Encoder};

#[global_allocator]
static HEAP: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
	core::arch::wasm32::unreachable()
}

const VERSION: &[u8] = b"0.6.9";
#[unsafe(no_mangle)]
extern "C" fn abi_version() -> u32 {
	1
}
#[unsafe(no_mangle)]
extern "C" fn zlib_rs_version_ptr() -> *const u8 {
	VERSION.as_ptr()
}
#[unsafe(no_mangle)]
extern "C" fn zlib_rs_version_len() -> usize {
	VERSION.len()
}

#[unsafe(export_name = "alloc")]
extern "C" fn allocate(len: usize) -> *mut u8 {
	let bytes: Box<[u8]> = vec![0; len].into_boxed_slice();
	Box::into_raw(bytes).cast()
}
#[unsafe(no_mangle)]
unsafe extern "C" fn dealloc(p: *mut u8, len: usize) {
	// SAFETY: the caller returns exactly the allocation and length from allocate, once.
	unsafe { drop(Box::from_raw(ptr::slice_from_raw_parts_mut(p, len))) }
}
#[unsafe(no_mangle)]
extern "C" fn deflate_new(level: i32, bits: i32) -> *mut Encoder {
	Box::into_raw(Box::new(Encoder::new(level, bits)))
}
#[unsafe(no_mangle)]
extern "C" fn inflate_new(bits: i32) -> *mut Decoder {
	Box::into_raw(Box::new(Decoder::new(bits)))
}
#[unsafe(no_mangle)]
extern "C" fn deflate_reset(handle: &mut Encoder) {
	handle.reset()
}
#[unsafe(no_mangle)]
extern "C" fn inflate_reset(handle: &mut Decoder, bits: i32) {
	handle.reset(bits)
}

macro_rules! stream {
	($ty:ty, $step:ident, $free:ident) => {
		#[unsafe(no_mangle)]
		unsafe extern "C" fn $free(handle: *mut $ty) {
			// SAFETY: Drop returns the live Box from the matching constructor exactly once.
			unsafe { drop(Box::from_raw(handle)) }
		}
		#[unsafe(no_mangle)]
		unsafe extern "C" fn $step(
			handle: &mut $ty,
			input: *const u8,
			n: usize,
			output: *mut u8,
			m: usize,
			flush: i32,
			meta: *mut [u32; 3],
		) -> i32 {
			// SAFETY: the caller reserves disjoint initialized regions for input, output and
			// 12 bytes of metadata. Byte allocations have no alignment guarantee.
			unsafe {
				let (code, stats) = handle.step(
					slice::from_raw_parts(input, n),
					slice::from_raw_parts_mut(output, m),
					flush,
				);
				meta.write_unaligned(stats);
				code
			}
		}
	};
}
stream!(Encoder, deflate_step, deflate_free);
stream!(Decoder, inflate_step, inflate_free);
