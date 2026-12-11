//! A second small API, which the tests export beside the api fixture's to check that two
//! exports in one program share rust2-std's types.

/// `bytes`, reversed.
pub fn reversed(mut bytes: Vec<u8>) -> Vec<u8> {
	bytes.reverse();
	bytes
}

/// `duration` doubled.
pub fn doubled(duration: std::time::Duration) -> std::time::Duration {
	duration * 2
}
