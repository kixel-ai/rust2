unsafe extern "C" {
	fn foreign();
}

fn branch(taken: bool) {
	if taken {
		unsafe { foreign() };
	}
}

#[test]
fn a_panics() {
	panic!();
}

#[test]
fn b_refused() {
	branch(false);
}
