//! Vango inserts this library into a native Linux
//! test, so it repeats: randomness comes from a fixed-seed stream, and time from a clock that
//! starts at the same instant in every process and advances only as the process reads it, 1 µs a
//! read; a sleep, or a timed wait that expires, aborts the process, naming the call, since its
//! outcome would follow the host's clock.
//!
//! A real wait still takes real time: a deadline the process computed on this clock is moved
//! onto the host's before the kernel sees it, so a timed wait blocks as long as it asked to.
//! It interposes glibc's entry points, so a process that reaches the kernel another way, such as
//! Go's runtime or a raw `syscall` instruction, bypasses it; a static executable never loads it.
//!
//! Built by build.rs as a `no_std` cdylib for GNU Linux on x86_64 and aarch64, whose calling
//! conventions pass `syscall`'s variadic arguments as they pass six fixed ones.
//! The macOS interposer shares the same clock and random stream.

#![no_std]
use core::ffi::{c_char, c_int, c_long, c_uint, c_void};
use core::sync::atomic::{AtomicPtr, Ordering::Relaxed};

mod pinned;

use pinned::{MONOTONIC, NS, REALTIME, Timespec, ahead};
use pinned::{fill, read};

/// TAI ran 37 seconds ahead of UTC on 2026-01-01, where the wall clock starts.
const TAI: u64 = REALTIME + 37 * NS;

const CLOCK_REALTIME: c_int = 0;
const CLOCK_MONOTONIC: c_int = 1;
const CLOCK_PROCESS_CPUTIME_ID: c_int = 2;
const CLOCK_THREAD_CPUTIME_ID: c_int = 3;
const CLOCK_MONOTONIC_RAW: c_int = 4;
const CLOCK_REALTIME_COARSE: c_int = 5;
const CLOCK_MONOTONIC_COARSE: c_int = 6;
const CLOCK_BOOTTIME: c_int = 7;
const CLOCK_REALTIME_ALARM: c_int = 8;
const CLOCK_BOOTTIME_ALARM: c_int = 9;
const CLOCK_TAI: c_int = 11;
const TIMER_ABSTIME: c_int = 1;

#[cfg(target_arch = "aarch64")]
const SYS_CLOCK_GETTIME: c_long = 113;
#[cfg(target_arch = "x86_64")]
const SYS_CLOCK_GETTIME: c_long = 228;
#[cfg(target_arch = "aarch64")]
const SYS_FUTEX: c_long = 98;
#[cfg(target_arch = "x86_64")]
const SYS_FUTEX: c_long = 202;
#[cfg(target_arch = "aarch64")]
const SYS_GETRANDOM: c_long = 278;
#[cfg(target_arch = "x86_64")]
const SYS_GETRANDOM: c_long = 318;
const FUTEX_WAIT: c_long = 0;
const FUTEX_WAIT_BITSET: c_long = 9;
const FUTEX_WAIT_REQUEUE_PI: c_long = 11;
const FUTEX_PRIVATE_FLAG: c_long = 128;
const FUTEX_CLOCK_REALTIME: c_long = 256;

const GRND_NONBLOCK: c_uint = 1;
const GRND_RANDOM: c_uint = 2;
const GRND_INSECURE: c_uint = 4;

const EINVAL: c_int = 22;
const EFAULT: c_int = 14;
const EIO: c_int = 5;
const ETIMEDOUT: c_int = 110;

/// `dlsym`'s handle for the next definition of a symbol after this library's.
const RTLD_NEXT: *mut c_void = -1isize as *mut c_void;

/// A timer's setting, as `timerfd_settime` and `timer_settime` take it.
#[repr(C)]
pub struct Itimerspec {
	interval: Timespec,
	value: Timespec,
}

#[repr(C)]
pub struct Timeval {
	sec: i64,
	usec: i64,
}

// glibc's, which the process has loaded before this library's symbols bind: the library links
// nothing, so it carries no path of the host that built it.
unsafe extern "C" {
	fn abort() -> !;
	fn write(fd: c_int, buf: *const c_void, len: usize) -> isize;
	fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
	fn dlvsym(handle: *mut c_void, symbol: *const c_char, version: *const c_char) -> *mut c_void;
	fn __errno_location() -> *mut c_int;
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
	// SAFETY: abort takes nothing and never returns.
	unsafe { abort() }
}

/// The precompiled core can refer to this symbol even with panic=abort.
#[unsafe(no_mangle)]
extern "C" fn rust_eh_personality() -> ! {
	// SAFETY: unwinding across these interposers is unsupported.
	unsafe { abort() }
}

/// The next definition of a function after this library's, found once.
macro_rules! real {
	($name:literal $(@ $version:literal)?: $ty:ty) => {
		real!(@load concat!($name, "\0"), [$($version)?], $ty)
	};
	// For a macro that holds the function's name as an identifier.
	(fn $name:ident: $ty:ty) => {
		real!(@load concat!(stringify!($name), "\0"), [], $ty)
	};
	(@load $name:expr, [$($version:literal)?], $ty:ty) => {{
		static FOUND: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
		let mut found = FOUND.load(Relaxed);
		if found.is_null() {
			let name = $name.as_ptr().cast();
			// SAFETY: the name is NUL-terminated, and RTLD_NEXT is a handle dlsym takes.
			found = unsafe { real!(@find name $(, $version)?) };
			if found.is_null() {
				// SAFETY: abort takes nothing and never returns.
				unsafe { abort() }
			}
			FOUND.store(found, Relaxed);
		}
		// SAFETY: glibc's function of this name has this type.
		unsafe { core::mem::transmute::<*mut c_void, $ty>(found) }
	}};
	(@find $name:ident) => { dlsym(RTLD_NEXT, $name) };
	// dlsym alone finds a symbol's oldest version, which for pthread_cond_* is the pre-NPTL one and
	// for timer_settime takes the old ABI's timer index.
	(@find $name:ident, $version:literal) => {
		{
			#[cfg(target_arch = "x86_64")]
			let version = concat!($version, "\0").as_ptr().cast();
			#[cfg(target_arch = "aarch64")]
			let version = c"GLIBC_2.17".as_ptr();
			dlvsym(RTLD_NEXT, $name, version)
		}
	};
}

fn set_errno(err: c_int) {
	// SAFETY: glibc's errno location is this thread's, always valid.
	unsafe { *__errno_location() = err }
}

fn errno() -> c_int {
	// SAFETY: as in set_errno.
	unsafe { *__errno_location() }
}

/// Writes why the process cannot go on under this library to its standard error, then aborts it,
/// so the job fails rather than measure what would not repeat.
fn refuse(line: &[u8]) -> ! {
	let text = line.strip_suffix(b"\0").unwrap_or(line);
	// SAFETY: the bytes are as long as they say.
	unsafe { write(2, text.as_ptr().cast(), text.len()) };
	// SAFETY: abort takes nothing and never returns.
	unsafe { abort() }
}

mod test_shim;

/// glibc's `getrandom`, which std's `HashMap` seeds and the `getrandom` crate read.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getrandom(buf: *mut c_void, len: usize, flags: c_uint) -> isize {
	if flags & !(GRND_NONBLOCK | GRND_RANDOM | GRND_INSECURE) != 0
		|| flags & (GRND_RANDOM | GRND_INSECURE) == GRND_RANDOM | GRND_INSECURE
	{
		set_errno(EINVAL);
		return -1;
	}
	if buf.is_null() && len > 0 {
		set_errno(EFAULT);
		return -1;
	}
	// SAFETY: the caller hands `len` writable bytes.
	unsafe { fill(buf.cast(), len) };
	len as isize
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn getentropy(buf: *mut c_void, len: usize) -> c_int {
	if len > 256 {
		set_errno(EIO);
		return -1;
	}
	// SAFETY: the caller hands `len` writable bytes.
	unsafe { fill(buf.cast(), len) };
	0
}

/// Where `clock` starts, or `None` for one this library leaves the host's, such as another
/// process's CPU clock.
fn base(clock: c_int) -> Option<u64> {
	match clock {
		CLOCK_REALTIME | CLOCK_REALTIME_COARSE | CLOCK_REALTIME_ALARM => Some(REALTIME),
		CLOCK_TAI => Some(TAI),
		CLOCK_MONOTONIC | CLOCK_MONOTONIC_RAW | CLOCK_MONOTONIC_COARSE | CLOCK_BOOTTIME | CLOCK_BOOTTIME_ALARM => {
			Some(MONOTONIC)
		}
		CLOCK_PROCESS_CPUTIME_ID | CLOCK_THREAD_CPUTIME_ID => Some(0),
		_ => None,
	}
}

/// The host's reading of `clock` `ahead` from now, for a deadline the kernel compares with it.
fn host_deadline(clock: c_int, ahead: u64) -> Timespec {
	let get = real!("clock_gettime": unsafe extern "C" fn(c_int, *mut Timespec) -> c_int);
	let mut now = Timespec { sec: 0, nsec: 0 };
	// SAFETY: `now` is a timespec to write.
	if unsafe { get(clock, &mut now) } != 0 {
		// SAFETY: abort takes nothing and never returns.
		unsafe { abort() }
	}
	Timespec::from_ns(now.ns().unwrap_or(0).saturating_add(ahead))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn clock_gettime(clock: c_int, out: *mut Timespec) -> c_int {
	match base(clock) {
		Some(base) if !out.is_null() => {
			// SAFETY: the caller hands a timespec to write.
			unsafe { *out = Timespec::from_ns(read(base)) };
			0
		}
		Some(_) => {
			set_errno(EFAULT);
			-1
		}
		None => {
			let real = real!("clock_gettime": unsafe extern "C" fn(c_int, *mut Timespec) -> c_int);
			// SAFETY: the caller's arguments, as it passed them.
			unsafe { real(clock, out) }
		}
	}
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gettimeofday(out: *mut Timeval, _zone: *mut c_void) -> c_int {
	if !out.is_null() {
		let ns = read(REALTIME);
		// SAFETY: the caller hands a timeval to write.
		unsafe {
			*out = Timeval {
				sec: (ns / NS) as i64,
				usec: (ns % NS / 1_000) as i64,
			}
		};
	}
	0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn time(out: *mut i64) -> i64 {
	let sec = (read(REALTIME) / NS) as i64;
	if !out.is_null() {
		// SAFETY: the caller hands a time_t to write.
		unsafe { *out = sec };
	}
	sec
}

// Waits: a sleep aborts at once, and a timed wait aborts once it expires, so a wait that a
// ready event or another thread ends in time passes.

#[unsafe(no_mangle)]
pub unsafe extern "C" fn epoll_wait(epfd: c_int, events: *mut c_void, max: c_int, timeout: c_int) -> c_int {
	let real = real!("epoll_wait": unsafe extern "C" fn(c_int, *mut c_void, c_int, c_int) -> c_int);
	pinned::perturb();
	// SAFETY: the caller's arguments, as it passed them.
	let ready = unsafe { real(epfd, events, max, timeout) };
	if timeout > 0 && ready == 0 {
		test_shim::denied(b"epoll_wait");
	}
	ready
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn epoll_pwait(
	epfd: c_int,
	events: *mut c_void,
	max: c_int,
	timeout: c_int,
	mask: *const c_void,
) -> c_int {
	let real = real!("epoll_pwait": unsafe extern "C" fn(c_int, *mut c_void, c_int, c_int, *const c_void) -> c_int);
	pinned::perturb();
	// SAFETY: the caller's arguments, as it passed them.
	let ready = unsafe { real(epfd, events, max, timeout, mask) };
	if timeout > 0 && ready == 0 {
		test_shim::denied(b"epoll_pwait");
	}
	ready
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn poll(fds: *mut c_void, n: u64, timeout: c_int) -> c_int {
	let real = real!("poll": unsafe extern "C" fn(*mut c_void, u64, c_int) -> c_int);
	pinned::perturb();
	// SAFETY: the caller's arguments, as it passed them.
	let ready = unsafe { real(fds, n, timeout) };
	if timeout > 0 && ready == 0 {
		test_shim::denied(b"poll");
	}
	ready
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn nanosleep(span: *const Timespec, rest: *mut Timespec) -> c_int {
	if unsafe { span.as_ref() }.is_some_and(Timespec::positive) {
		test_shim::denied(b"nanosleep");
	}
	let real = real!("nanosleep": unsafe extern "C" fn(*const Timespec, *mut Timespec) -> c_int);
	// SAFETY: the caller's arguments, as it passed them.
	unsafe { real(span, rest) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn clock_nanosleep(
	clock: c_int,
	flags: c_int,
	at: *const Timespec,
	rest: *mut Timespec,
) -> c_int {
	if unsafe { at.as_ref() }.is_some_and(|at| {
		if flags & TIMER_ABSTIME != 0
			&& let Some(base) = base(clock)
		{
			return ahead(base, at).is_some_and(|ns| ns > 0);
		}
		at.positive()
	}) {
		test_shim::denied(b"clock_nanosleep");
	}
	let real = real!("clock_nanosleep": unsafe extern "C" fn(c_int, c_int, *const Timespec, *mut Timespec) -> c_int);
	let Some(base) = base(clock).filter(|_| flags & TIMER_ABSTIME != 0 && !at.is_null()) else {
		// SAFETY: the caller's arguments, as it passed them.
		return unsafe { real(clock, flags, at, rest) };
	};
	// SAFETY: the caller hands a timespec to read.
	let at = unsafe { *at };
	let Some(ahead) = ahead(base, &at) else {
		// SAFETY: the caller's arguments, which the kernel refuses.
		return unsafe { real(clock, flags, &at, rest) };
	};
	// A span to sleep on the host's monotonic clock, which any clock's sleep can stand on.
	let span = Timespec::from_ns(ahead);
	// SAFETY: a timespec to read; an absolute sleep writes no remainder.
	unsafe { real(CLOCK_MONOTONIC, 0, &span, core::ptr::null_mut()) }
}

/// An absolute deadline on `clock` moved onto the host's, or `None` for a clock this library
/// leaves the host's or a malformed deadline, which the real call should take as it is.
fn deadline(clock: c_int, at: *const Timespec) -> Option<Timespec> {
	// SAFETY: when not null, the caller hands a timespec to read.
	let ahead = ahead(base(clock)?, unsafe { at.as_ref() }?)?;
	Some(host_deadline(clock, ahead))
}

/// Perturbs contended and uncontended pthread locks in time-warp runs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pthread_mutex_lock(mutex: *mut c_void) -> c_int {
	pinned::perturb();
	let lock = real!("pthread_mutex_lock": unsafe extern "C" fn(*mut c_void) -> c_int);
	// SAFETY: the caller's mutex goes directly to glibc.
	unsafe { lock(mutex) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pthread_cond_timedwait(cond: *mut c_void, mutex: *mut c_void, at: *const Timespec) -> c_int {
	pinned::perturb();
	let real = real!("pthread_cond_timedwait" @ "GLIBC_2.3.2": unsafe extern "C" fn(*mut c_void, *mut c_void, *const Timespec) -> c_int);
	// A condition variable's clock is its attribute's, which the call does not say: tell them
	// apart by where this library starts each, decades apart.
	// SAFETY: when not null, the caller hands a timespec to read.
	let clock = match unsafe { at.as_ref() }.and_then(Timespec::ns) {
		Some(ns) if ns >= REALTIME / 2 => CLOCK_REALTIME,
		_ => CLOCK_MONOTONIC,
	};
	// SAFETY: the caller's condition and mutex, with the deadline on the same clock.
	until(
		b"pthread_cond_timedwait",
		clock,
		at,
		|at| unsafe { real(cond, mutex, at) },
		returned_timeout,
	)
}

/// Waits as `until!`'s do, but perturbs first, as std's `Condvar` waits are where threads meet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pthread_cond_clockwait(
	cond: *mut c_void,
	mutex: *mut c_void,
	clock: c_int,
	at: *const Timespec,
) -> c_int {
	pinned::perturb();
	let real = real!("pthread_cond_clockwait": unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, *const Timespec) -> c_int);
	// SAFETY: the caller's condition and mutex, with the deadline on the same clock.
	until(
		b"pthread_cond_clockwait",
		clock,
		at,
		|at| unsafe { real(cond, mutex, clock, at) },
		returned_timeout,
	)
}

/// Runs `wait`, the call `name`, with its absolute deadline `at`, on `clock`, moved onto the
/// host's, and refuses the test once `expired` says the wait timed out.
fn until<R>(
	name: &[u8],
	clock: c_int,
	at: *const Timespec,
	wait: impl FnOnce(*const Timespec) -> R,
	expired: fn(&R) -> bool,
) -> R {
	let host = deadline(clock, at);
	let done = wait(host.as_ref().map_or(at, |host| host));
	if expired(&done) {
		test_shim::denied(name);
	}
	done
}

/// Whether a call that returns its error timed out.
fn returned_timeout(done: &c_int) -> bool {
	*done == ETIMEDOUT
}

/// Whether a call that sets `errno` timed out.
fn set_timeout<R: PartialEq + From<i8>>(done: &R) -> bool {
	*done == R::from(-1) && errno() == ETIMEDOUT
}

/// Defines glibc's waits whose deadline is absolute: `$clock` is the deadline's clock, a
/// parameter's or a fixed one's, and `$expired` how the call says it timed out.
macro_rules! until {
	($(fn $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $clock:expr, $expired:expr;)*) => {$(
		#[unsafe(no_mangle)]
		pub unsafe extern "C" fn $name($($arg: $ty,)* at: *const Timespec) -> $ret {
			let real = real!(fn $name: unsafe extern "C" fn($($ty,)* *const Timespec) -> $ret);
			// SAFETY: the caller's arguments, with the deadline on the same clock.
			until(stringify!($name).as_bytes(), $clock, at, |at| unsafe { real($($arg,)* at) }, $expired)
		}
	)*};
}

until! {
	fn sem_timedwait(sem: *mut c_void) -> c_int, CLOCK_REALTIME, set_timeout;
	fn sem_clockwait(sem: *mut c_void, clock: c_int) -> c_int, clock, set_timeout;
	fn pthread_mutex_timedlock(mutex: *mut c_void) -> c_int, CLOCK_REALTIME, returned_timeout;
	fn pthread_mutex_clocklock(mutex: *mut c_void, clock: c_int) -> c_int, clock, returned_timeout;
	fn pthread_rwlock_timedrdlock(lock: *mut c_void) -> c_int, CLOCK_REALTIME, returned_timeout;
	fn pthread_rwlock_timedwrlock(lock: *mut c_void) -> c_int, CLOCK_REALTIME, returned_timeout;
	fn pthread_rwlock_clockrdlock(lock: *mut c_void, clock: c_int) -> c_int, clock, returned_timeout;
	fn pthread_rwlock_clockwrlock(lock: *mut c_void, clock: c_int) -> c_int, clock, returned_timeout;
	fn pthread_timedjoin_np(thread: u64, out: *mut *mut c_void) -> c_int, CLOCK_REALTIME, returned_timeout;
	fn pthread_clockjoin_np(thread: u64, out: *mut *mut c_void, clock: c_int) -> c_int, clock, returned_timeout;
	fn mq_timedsend(queue: c_int, msg: *const c_char, len: usize, priority: c_uint) -> c_int, CLOCK_REALTIME, set_timeout;
	fn mq_timedreceive(queue: c_int, msg: *mut c_char, len: usize, priority: *mut c_uint) -> isize, CLOCK_REALTIME, set_timeout;
}

/// Whether `new` arms a timer at an absolute deadline, which the kernel reads on the host's
/// clock; translating one would mean tracking each timer's clock, and no benchmark has needed it.
/// A malformed setting is not, so the real call refuses it with `EINVAL` as it would without
/// this library.
fn absolute(flags: c_int, new: *const Itimerspec) -> bool {
	// The kernel's own check, field by field: any seconds it takes, however many nanoseconds
	// they would make.
	let valid = |at: &Timespec| at.sec >= 0 && (0..NS as i64).contains(&at.nsec);
	// SAFETY: when not null, the caller hands a setting to read.
	flags & TIMER_ABSTIME != 0
		&& unsafe { new.as_ref() }
			.is_some_and(|new| valid(&new.interval) && valid(&new.value) && (new.value.sec != 0 || new.value.nsec != 0))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn timerfd_settime(
	fd: c_int,
	flags: c_int,
	new: *const Itimerspec,
	old: *mut Itimerspec,
) -> c_int {
	if unsafe { new.as_ref() }.is_some_and(|timer| timer.value.positive()) {
		test_shim::denied(b"timerfd_settime");
	}
	if absolute(flags, new) {
		refuse(
			b"vango preload: timerfd_settime with TFD_TIMER_ABSTIME is unsupported: arm the timer relative to now\n\0",
		);
	}
	let real =
		real!("timerfd_settime": unsafe extern "C" fn(c_int, c_int, *const Itimerspec, *mut Itimerspec) -> c_int);
	// SAFETY: the caller's arguments, as it passed them.
	unsafe { real(fd, flags, new, old) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn timer_settime(
	timer: *mut c_void,
	flags: c_int,
	new: *const Itimerspec,
	old: *mut Itimerspec,
) -> c_int {
	if unsafe { new.as_ref() }.is_some_and(|timer| timer.value.positive()) {
		test_shim::denied(b"timer_settime");
	}
	if absolute(flags, new) {
		refuse(b"vango preload: timer_settime with TIMER_ABSTIME is unsupported: arm the timer relative to now\n\0");
	}
	let real = real!("timer_settime" @ "GLIBC_2.3.3": unsafe extern "C" fn(*mut c_void, c_int, *const Itimerspec, *mut Itimerspec) -> c_int);
	// SAFETY: the caller's arguments, as it passed them.
	unsafe { real(timer, flags, new, old) }
}

type Syscall = unsafe extern "C" fn(c_long, ...) -> c_long;

/// glibc's `syscall`, through which the `getrandom` crate's 0.2 releases read randomness and
/// std waits on a futex. On x86_64 a variadic call passes its first six arguments as a call with
/// six fixed ones does, so this reads them all, as glibc's own does.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn syscall(
	n: c_long,
	a: c_long,
	b: c_long,
	c: c_long,
	d: c_long,
	e: c_long,
	f: c_long,
) -> c_long {
	let real = real!("syscall": Syscall);
	if n == SYS_FUTEX {
		pinned::perturb();
	}
	match n {
		// SAFETY: the original io_uring_enter arguments are forwarded unchanged.
		n if test_shim::intercepts(n) => unsafe { test_shim::enter(real, a, b, c, d, e, f) },
		// SAFETY: the caller's arguments, as getrandom takes them.
		SYS_GETRANDOM => (unsafe { getrandom(a as *mut c_void, b as usize, c as c_uint) }) as c_long,
		// SAFETY: the caller's arguments, as clock_gettime takes them.
		SYS_CLOCK_GETTIME => (unsafe { clock_gettime(a as c_int, b as *mut Timespec) }) as c_long,
		// SAFETY: the caller's arguments, as the futex call takes them.
		SYS_FUTEX if d != 0 => unsafe { futex(real, a, b, c, d as *const Timespec, e, f) },
		// SAFETY: the caller's arguments, as it passed them.
		_ => unsafe { real(n, a, b, c, d, e, f) },
	}
}

/// A futex call with a timeout, which refuses the test once it expires: a wait's absolute
/// deadline moves onto the host's clock.
unsafe fn futex(
	real: Syscall,
	addr: c_long,
	op: c_long,
	val: c_long,
	at: *const Timespec,
	e: c_long,
	f: c_long,
) -> c_long {
	// SAFETY: the caller's arguments, with the deadline on the host's clock once moved.
	let wait = |at: *const Timespec| unsafe { real(SYS_FUTEX, addr, op, val, at as c_long, e, f) };
	match op & !(FUTEX_PRIVATE_FLAG | FUTEX_CLOCK_REALTIME) {
		// A relative timeout, which no clock moves.
		FUTEX_WAIT => {
			let woke = wait(at);
			if set_timeout(&woke) {
				test_shim::denied(b"SYS_FUTEX");
			}
			woke
		}
		// Absolute deadlines, under the original operation.
		FUTEX_WAIT_BITSET | FUTEX_WAIT_REQUEUE_PI => {
			let clock = if op & FUTEX_CLOCK_REALTIME != 0 {
				CLOCK_REALTIME
			} else {
				CLOCK_MONOTONIC
			};
			until(b"SYS_FUTEX", clock, at, wait, set_timeout)
		}
		_ => wait(at),
	}
}
