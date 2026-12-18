use super::{allowed, simd};

#[test]
fn x86_intrinsics() {
	assert!(simd("llvm.x86.ssse3.pshuf.b.128"));
	assert!(!simd("llvm.x86.sse.ldmxcsr"));
	assert!(!simd("llvm.x86.sse.stmxcsr"));
}

#[test]
fn msvc_math() {
	assert!(allowed("_hypot"));
	assert!(allowed("_hypotf"));
}

#[test]
fn platform_resources() {
	use super::{Effect, resource};
	for name in [
		"HeapAlloc",
		"HeapFree",
		"HeapReAlloc",
		"posix_memalign",
		"aligned_alloc",
	] {
		assert!(resource::import(name) == Some(Effect::Alloc), "{name}");
	}
	for name in [
		"pthread_mutex_lock",
		"pthread_rwlock_rdlock",
		"pthread_cond_wait",
		"os_unfair_lock_lock",
		"__ulock_wait2",
		"__ulock_wake",
		"dispatch_semaphore_wait",
		"AcquireSRWLockExclusive",
		"WaitOnAddress",
	] {
		assert!(resource::import(name) == Some(Effect::Lock), "{name}");
	}
}
