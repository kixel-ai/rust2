struct Element(u8);

fn make(i: u8) -> Element {
	println!("make {i}");
	assert!(i != 3);
	Element(i)
}

impl Drop for Element {
	fn drop(&mut self) {
		println!("drop {}", self.0);
	}
}

#[test]
fn complete() {
	let mut v = vec![make(1), make(2), make(4)];
	v.truncate(2);
	drop(v);
}

#[test]
#[should_panic]
fn partial() {
	let _ = vec![make(1), make(2), make(3), make(4)];
}
