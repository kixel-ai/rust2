//! Linked only into the paired Linux indexing build. One process owns one case.
#![no_std]

use core::{
	ffi::{c_char, c_void},
	sync::atomic::{AtomicU32, Ordering},
};

unsafe extern "C" {
	static __start___sancov_guards: AtomicU32;
	static __stop___sancov_guards: AtomicU32;
	static __start___sancov_pcs: usize;
	static __stop___sancov_pcs: usize;
	static __ehdr_start: u8;
	fn getenv(key: *const c_char) -> *const c_char;
	fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
	fn fwrite(data: *const c_void, size: usize, count: usize, stream: *mut c_void) -> usize;
	fn fclose(stream: *mut c_void) -> i32;
}

#[unsafe(no_mangle)]
extern "C" fn __sanitizer_cov_trace_pc_guard_init(_: *mut u32, _: *mut u32) {}
#[unsafe(no_mangle)]
extern "C" fn __sanitizer_cov_pcs_init(_: *const usize, _: *const usize) {}

#[unsafe(no_mangle)]
extern "C" fn __sanitizer_cov_trace_pc_guard(guard: *mut u32) {
	// LLVM emits one unconditional callback per entry. Use the guard array itself
	// as storage for a packed bitset, including calls before the constructors.
	let first = &raw const __start___sancov_guards;
	let index = (guard.addr() - first.addr()) / 4;
	// SAFETY: the linker collects one aligned, writable u32 per guard. Every
	// callback addresses this executable's array and all accesses are atomic.
	unsafe {
		(*first.wrapping_add(index / 32)).fetch_or(1 << (index % 32), Ordering::Relaxed);
	}
}

// ELF finalizers run in reverse priority order, after ordinary user teardown.
#[used]
#[unsafe(link_section = ".fini_array.00000")]
static FINISH: extern "C" fn() = dump;

extern "C" fn dump() {
	let guards = &raw const __start___sancov_guards;
	let pcs = &raw const __start___sancov_pcs;
	let count = ((&raw const __stop___sancov_guards).addr() - guards.addr()) / 4;
	if ((&raw const __stop___sancov_pcs).addr() - pcs.addr()) != count * 16 {
		return;
	}
	// SAFETY: libc provides the environment and owns this stream. The two
	// linker ranges above contain count guards and count (PC, flags) pairs.
	unsafe {
		let path = getenv(c"VANGO_COVERAGE".as_ptr());
		if path.is_null() {
			return;
		}
		let file = fopen(path, c"wbx".as_ptr());
		if file.is_null() {
			return;
		}
		let base = (&raw const __ehdr_start).addr();
		fwrite((&raw const base).cast(), 8, 1, file);
		fwrite(pcs.cast(), 16, count, file);
		for i in 0..count.div_ceil(32) {
			let bits = (*guards.wrapping_add(i)).load(Ordering::Relaxed);
			fwrite((&raw const bits).cast(), 4, 1, file);
		}
		fclose(file);
	}
}
