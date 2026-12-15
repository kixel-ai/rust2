unsafe extern "C" {
	fn foreign();
}

fn bad() {
	unsafe { foreign() };
}

fn good() {}

#[test]
fn table() {
	let cases: [fn(); 2] = [good, bad];
	cases[0]();
}
