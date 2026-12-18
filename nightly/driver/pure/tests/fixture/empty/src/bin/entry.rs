#[cfg_attr(rust_pure, rust_pure::pure)]
fn call(f: fn()) {
	f()
}
fn main() {
	call(|| {
		let _ = std::time::Instant::now();
	});
}
