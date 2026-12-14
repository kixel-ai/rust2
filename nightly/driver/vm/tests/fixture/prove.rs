fn uncalled() {
	let x = String::new();
	drop(x);
	drop(x);
}

#[test]
fn pass() {}

#[test]
fn fail() {
	panic!();
}
