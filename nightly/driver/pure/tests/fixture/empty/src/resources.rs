use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg_attr(rust_pure, rust_pure::no_alloc, rust_pure::no_lock)]
pub fn tick(samples: &mut [u8], index: &AtomicUsize) {
	if let Some(slot) = samples.get_mut(index.fetch_add(1, Ordering::Relaxed)) {
		*slot = 1;
	}
}

#[cfg(target_os = "linux")]
#[cfg_attr(
	rust_pure,
	allow(rust_pure::alloc, reason = "libc declares the C library's"),
	allow(rust_pure::lock, reason = "libc declares the C library's")
)]
pub fn pid() -> libc::c_long {
	// SAFETY: getpid takes no additional arguments.
	unsafe { libc::syscall(libc::SYS_getpid) }
}

#[cfg_attr(rust_pure, allow(rust_pure::alloc, reason = "startup storage"))]
pub fn storage() -> Box<u8> {
	Box::new(1)
}

#[cfg_attr(rust_pure, allow(rust_pure::lock, reason = "setup synchronization"))]
pub fn setup() {
	std::thread::yield_now();
}

#[cfg_attr(rust_pure, rust_pure::no_alloc, rust_pure::no_lock)]
pub fn indexed(samples: &mut [u8], index: usize, value: Result<u8, u32>) {
	samples[index] = value.unwrap();
	assert_eq!(samples[index], 1);
}
