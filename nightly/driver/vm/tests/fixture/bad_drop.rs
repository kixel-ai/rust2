unsafe extern "C" {
	fn foreign();
}

struct Guard;
impl Drop for Guard {
	fn drop(&mut self) {
		unsafe { foreign() };
	}
}

#[test]
fn nested() {
	let _ = vec![Some(Guard)];
}
