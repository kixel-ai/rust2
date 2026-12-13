struct Pair(i32, i32);

fn consume(_: Pair) {}

#[test]
fn moved() {
	let p = Pair(1, 2);
	consume(p);
	assert!(p.0 + p.1 == 3);
}
