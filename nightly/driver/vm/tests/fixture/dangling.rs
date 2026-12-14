#[test]
fn dangling() {
	let r;
	{
		let x = 7;
		r = &x;
	}
	assert!(*r == 7);
}
