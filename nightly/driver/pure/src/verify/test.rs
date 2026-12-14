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
