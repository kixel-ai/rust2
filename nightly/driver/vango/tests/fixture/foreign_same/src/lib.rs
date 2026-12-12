//! A derive from another crate that expands the same in both builds, beside test items in
//! library modules, keeps the overlay.

#[derive(double_macro::Answer)]
pub struct Unit;

pub fn answer() -> u32 {
	Unit::answer()
}

#[test]
fn beside_library_code() {
	assert_eq!(answer(), 42);
}

#[cfg(test)]
mod tests {
	#[test]
	fn in_a_test_module() {
		assert_eq!(super::Unit::answer(), 42);
	}
}
