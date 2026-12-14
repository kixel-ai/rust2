#[test]
fn a_panics() {
	panic!()
}
#[test]
#[should_panic(expected = "absent")]
fn b_expected() {
	panic!("wrong message")
}
