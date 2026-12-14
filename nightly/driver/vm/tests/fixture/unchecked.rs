const unsafe fn requires_unsafe() {}

fn uncalled() {
	const { requires_unsafe() }
}

#[test]
fn pass() {}
