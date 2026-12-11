//! tokio's spawn signatures, which rust2-lite recognizes by crate and name.

use std::future::Future;

pub fn spawn<F: Future + Send + 'static>(_: F) {}

#[derive(Default)]
pub struct JoinSet;

impl JoinSet {
	pub fn spawn<F: Future + Send + 'static>(&mut self, _: F) {}
}
