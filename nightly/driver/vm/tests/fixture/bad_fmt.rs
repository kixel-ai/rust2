unsafe extern "C" {
	fn foreign();
}

struct Hidden;

impl std::fmt::Display for Hidden {
	fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		unsafe { foreign() };
		Ok(())
	}
}

#[test]
fn hidden() {
	let n = 0;
	if n != 0 {
		let _ = format!("{}", Hidden);
	}
}
