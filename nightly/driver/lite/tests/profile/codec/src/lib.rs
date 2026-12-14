//! Generic and async code that each type another crate uses compiles again.

use std::fmt::Debug;

/// Each type compiles it again.
pub fn encode<T: Debug>(value: T) -> String {
	render(value)
}

/// Private, so no lint reaches it, though each type compiles it again too.
fn render<T: Debug>(value: T) -> String {
	format!("{value:?}")
}

/// Not generic: the library compiles it, and the `encode` instance it calls, once.
pub fn hello() -> String {
	encode(1u8)
}

/// Each type compiles its state machine again, which holds the value across its await.
pub async fn fetch<T: Default>() -> T {
	let value = T::default();
	std::future::ready(()).await;
	value
}
