//! A derive only test builds add, which the library's type lacks.

#[cfg_attr(test, derive(Debug))]
pub struct Point(pub u32);

#[test]
fn debugs() {
	assert_eq!(format!("{:?}", Point(1)), "Point(1)");
}
