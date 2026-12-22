//! Declarations and intrinsics whose names prove nothing.
#![feature(breakpoint)]

mod own {
	// Trusted under these names only where the sysroot declares them.
	unsafe extern "C" {
		pub fn log(x: f64) -> f64;
		pub fn free(p: *mut u8);
		pub fn __errno_location() -> *mut i32;
		pub fn syscall(number: i64) -> i64;
		#[cfg_attr(
			rust_pure,
			allow(rust_pure::impure, reason = "pure C"),
			allow(rust_pure::panic, reason = "C cannot panic"),
			allow(rust_pure::lock, reason = "lock-free C")
		)]
		pub fn round(x: f64) -> f64;
	}
}

pub fn log(x: f64) -> f64 {
	// SAFETY: this fixture is only compiled, never executed.
	unsafe { own::log(x) }
}

pub fn free(p: *mut u8) {
	// SAFETY: as above.
	unsafe { own::free(p) }
}

pub fn errno() -> *mut i32 {
	// SAFETY: as above.
	unsafe { own::__errno_location() }
}

/// getpid's number on aarch64 and getuid's on x86_64, both harmless as the kernel's.
#[cfg(target_os = "linux")]
pub fn syscall() -> i64 {
	const NUMBER: i64 = if cfg!(target_arch = "aarch64") { 172 } else { 102 };
	// SAFETY: as above.
	unsafe { own::syscall(NUMBER) }
}

pub fn breakpoint() {
	std::arch::breakpoint()
}

pub fn audited_round(x: f64) -> f64 {
	// SAFETY: as above.
	unsafe { own::round(x) }
}

/// The sysroot declares its own.
pub fn std_math(x: f64) -> f64 {
	x.cbrt() + x.ln() + x.powi(2)
}
