//! Library code `include!` reads from a file, whose `cfg!(test)` no scan of the crate sees.

include!("answer.rs");

#[cfg(test)]
mod tests {
	#[test]
	fn sees_the_test_answer() {
		assert_eq!(super::answer(), 1);
	}
}
