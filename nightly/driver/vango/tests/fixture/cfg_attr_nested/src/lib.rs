//! A `cfg_attr` whose predicate holds in both builds, applying a `cfg` that drops the impl from test builds.

pub struct Conn;

#[cfg_attr(all(), cfg(not(test)))]
impl Drop for Conn {
	fn drop(&mut self) {}
}

#[test]
fn drops() {
	assert!(!std::mem::needs_drop::<Conn>());
}
