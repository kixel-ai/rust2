//! The driver checks only its host, so libc supplies the target syscall ABI.
use crate::audit::Effect;
use rust2_driver::trust;

/// The platform's allocator, which the sysroot's `System` calls.
pub(super) fn allocator(name: &str) -> bool {
	matches!(
		name,
		"malloc"
			| "calloc"
			| "realloc"
			| "free"
			| "posix_memalign"
			| "aligned_alloc"
			| "GetProcessHeap"
			| "HeapAlloc"
			| "HeapFree"
			| "HeapReAlloc"
	)
}

pub(super) fn import(name: &str) -> Option<Effect> {
	if allocator(name) || trust::allocator_shim(name) || name == "__rust_alloc_error_handler" {
		Some(Effect::Alloc)
	} else if [
		"pthread_mutex_",
		"pthread_rwlock_",
		"pthread_cond_",
		"os_unfair_lock_",
		"__ulock_wait",
		"__ulock_wake",
		"AcquireSRWLock",
		"ReleaseSRWLock",
		"SleepConditionVariable",
		"WakeByAddress",
	]
	.iter()
	.any(|prefix| name.starts_with(prefix))
		|| matches!(
			name,
			"sched_yield"
				| "SwitchToThread"
				| "dispatch_semaphore_wait"
				| "WaitOnAddress"
				| "EnterCriticalSection"
				| "WaitForSingleObject"
				| "WaitForSingleObjectEx"
		) {
		Some(Effect::Lock)
	} else {
		None
	}
}

#[cfg(target_os = "linux")]
pub(super) fn syscall(number: Option<libc::c_long>) -> Result<Option<&'static str>, String> {
	match number {
		Some(libc::SYS_getpid | libc::SYS_gettid | libc::SYS_getuid | libc::SYS_clock_gettime) => Ok(None),
		Some(libc::SYS_futex) => Ok(Some("SYS_futex")),
		#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
		Some(libc::SYS_futex_waitv) => Ok(Some("SYS_futex_waitv")),
		Some(libc::SYS_sched_yield) => Ok(Some("SYS_sched_yield")),
		Some(n) => Err(format!("unknown syscall number {n}")),
		None => Err("unresolved syscall number".into()),
	}
}
