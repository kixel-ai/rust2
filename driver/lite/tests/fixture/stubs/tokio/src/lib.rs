//! tokio's spawn signatures, which rust2-lite recognizes by crate and name.

use std::future::Future;

pub fn spawn<F: Future + Send + 'static>(_: F) {}

#[derive(Default)]
pub struct JoinSet;

impl JoinSet {
	pub fn spawn<F: Future + Send + 'static>(&mut self, _: F) {}
}

/// A macro of another crate that spawns, whose spawn's span is in this crate's source.
#[macro_export]
macro_rules! spawn_ready {
	() => {
		$crate::spawn(::std::future::ready(()))
	};
}
