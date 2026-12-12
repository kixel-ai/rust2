//! An item only the library has, which a test build would leave out.

#[cfg(not(test))]
pub fn only_in_the_library() {}

#[test]
fn runs() {}
