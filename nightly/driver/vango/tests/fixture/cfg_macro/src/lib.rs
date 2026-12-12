//! Library code that behaves differently under test.

pub fn mode() -> &'static str {
	if cfg!(test) { "test" } else { "library" }
}

#[test]
fn reports_test() {
	assert_eq!(mode(), "test");
}
