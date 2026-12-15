unsafe extern "C" {
	fn foreign();
}
struct Item;
impl Clone for Item {
	fn clone(&self) -> Self {
		unsafe { foreign() }
		Self
	}
}
#[test]
fn a_panics() {
	panic!()
}
#[test]
fn b_clone() {
	Vec::new().extend_from_slice(&[Item]);
}
