use super::{Effect, allowed, simd};

#[test]
fn x86_intrinsics() {
	assert!(simd("llvm.x86.ssse3.pshuf.b.128"));
	assert!(!simd("llvm.x86.sse.ldmxcsr"));
	assert!(!simd("llvm.x86.sse.stmxcsr"));
}

#[test]
fn msvc_math() {
	assert!(allowed("_hypot", Effect::Impure));
	assert!(allowed("_hypotf", Effect::Panic));
}

#[test]
fn platform_resources() {
	use super::resource;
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

#[test]
fn trusted_imports() {
	// Every effect the allocator and errno cannot have, and rethrowing a panic.
	rustc_span::create_default_session_globals_then(|| {
		for (name, effects) in [
			("malloc", &[Effect::Impure, Effect::Panic, Effect::Lock][..]),
			("GetProcessHeap", &[Effect::Impure, Effect::Panic, Effect::Lock]),
			("pthread_mutex_lock", &[Effect::Alloc]),
			("__errno_location", &[Effect::Alloc, Effect::Lock]),
			("__rust_start_panic", &[Effect::Impure, Effect::Alloc, Effect::Lock]),
			("getrandom", &[]),
		] {
			for effect in [Effect::Impure, Effect::Panic, Effect::Alloc, Effect::Lock] {
				// The walk reports an import's own effect before asking.
				if super::resource::import(name) != Some(effect) {
					assert_eq!(
						allowed(name, effect),
						effects.contains(&effect),
						"{name} {}",
						effect.marker()
					);
				}
			}
		}
	});
}
