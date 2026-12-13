//! Generic and async code that each type another crate uses compiles again.

use std::fmt::Debug;

/// Each type compiles it again.
pub fn encode<T: Debug>(value: T) -> String {
	format!("{value:?}")
}

/// Each type compiles its state machine again.
pub async fn fetch<T: Default>() -> T {
	T::default()
}
