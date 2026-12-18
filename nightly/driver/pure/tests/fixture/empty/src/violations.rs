use std::sync::{Mutex, RwLock};

#[cfg_attr(rust_pure, rust_pure::no_alloc)]
pub fn tick(samples: &mut Vec<u8>) {
	append(samples);
}

fn append(samples: &mut Vec<u8>) {
	samples.push(1);
}

pub fn render(n: u32) -> String {
	format!("{n}")
}

pub fn release(samples: Vec<u8>) {
	drop(samples);
}

#[cfg_attr(rust_pure, rust_pure::no_lock)]
pub fn mutex(m: &Mutex<u8>) {
	drop(m.lock());
}

pub fn read(m: &RwLock<u8>) {
	drop(m.read());
}

pub fn callback(f: fn()) {
	f();
}

pub fn opaque<T>(t: T) {
	drop(t);
}

pub fn dynamic(f: &dyn Fn()) {
	f();
}

#[cfg_attr(rust_pure, allow(rust_pure::lock, reason = "only lock audited"))]
pub fn audited_lock(b: Box<u8>) {
	drop(b);
}

#[cfg_attr(rust_pure, allow(rust_pure::alloc, reason = "only allocation audited"))]
pub fn audited_alloc(m: &Mutex<u8>) {
	mutex(m);
}

#[cfg(target_os = "linux")]
/// # Safety
/// Supply a zero-argument system call.
pub unsafe fn unknown(number: libc::c_long) {
	// SAFETY: the caller supplies a zero-argument syscall.
	unsafe {
		libc::syscall(number);
	}
}

#[cfg(target_os = "linux")]
pub fn pid() -> libc::c_long {
	// SAFETY: getpid takes no additional arguments.
	unsafe { libc::syscall(libc::SYS_getpid) }
}

#[cfg(target_os = "linux")]
pub fn invalid_number() {
	// SAFETY: -1 is not a Linux syscall and takes no arguments.
	unsafe {
		libc::syscall(-1);
	}
}

pub fn park() {
	std::thread::park();
}

pub fn system() -> *mut u8 {
	use std::alloc::{GlobalAlloc, Layout, System};
	// SAFETY: the allocation has nonzero size.
	unsafe { System.alloc(Layout::new::<u8>()) }
}

#[cfg(target_os = "linux")]
pub fn give_way() {
	// SAFETY: sched_yield takes no additional arguments.
	unsafe {
		libc::syscall(libc::SYS_sched_yield);
	}
}

pub fn argument() {
	panic!("{}", Box::new(42));
}
