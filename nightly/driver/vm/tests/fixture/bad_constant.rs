unsafe extern "C" {
	fn foreign();
}
fn bad() {
	unsafe { foreign() }
}
const TABLE: [fn(); 1] = [bad];
fn branch(taken: bool) {
	if taken {
		TABLE[0]();
	}
}
#[test]
fn a_panics() {
	panic!()
}
#[test]
fn b_table() {
	branch(false);
}
