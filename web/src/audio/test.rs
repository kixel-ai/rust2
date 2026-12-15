use super::*;
use kio::Waiter;
use std::task::Poll;

#[test]
fn terminal_error_follows_queued_output_once() {
	let queue = Queue::new();
	let mut stream = Output(queue.clone());
	let waiter = Waiter::noop();
	assert!(stream.poll_next(&waiter).is_pending());
	queue.try_push(Ok(7)).unwrap();
	fail(&queue, Error::Data);
	fail(&queue, Error::InvalidState);
	assert_eq!(stream.poll_next(&waiter), Poll::Ready(Ok(Some(7))));
	assert_eq!(stream.poll_next(&waiter), Poll::Ready(Err(Error::Data)));
	assert_eq!(stream.poll_next(&waiter), Poll::Ready(Ok(None)));
}
