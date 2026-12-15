use crate::Error;
use kio::{Queue, Waiter};
use std::task::Poll;
/// A codec's single output reader.
pub struct Output<T>(pub(crate) Queue<Result<T, Error>>);
impl<T> Output<T> {
	/// Drain published results before returning EOF.
	pub fn poll_next(&mut self, waiter: &Waiter) -> Poll<Result<Option<T>, Error>> {
		self.0.poll_pop(waiter).map(|item| item.ok().transpose())
	}
	/// Wait for one output, terminal failure or EOF.
	pub async fn next(&mut self) -> Result<Option<T>, Error> {
		kio::wait(|waiter| self.poll_next(waiter)).await
	}
}
impl<T> Drop for Output<T> {
	fn drop(&mut self) {
		self.0.close();
	}
}

pub(crate) type Sink<T> = Queue<Result<T, Error>>;

pub(crate) fn fail<T>(queue: &Sink<T>, error: Error) -> Error {
	let _ = queue.try_push(Err(error));
	queue.close();
	error
}
