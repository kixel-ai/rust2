#![forbid(unsafe_code)]

pub struct Permit<'a>(pub &'a mut bool);

impl Future for Permit<'_> {
	type Output = ();

	fn poll(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<()> {
		if *self.0 {
			*self.get_mut().0 = false;
			std::task::Poll::Ready(())
		} else {
			*self.get_mut().0 = true;
			cx.waker().wake_by_ref();
			std::task::Poll::Pending
		}
	}
}

#[cfg(test)]
mod tests {
	#[tokio::test]
	async fn two_sites() {
		let mut state = 0;
		std::future::poll_fn(|cx| {
			cx.waker().wake_by_ref();
			state += 1;
			if state == 1 {
				return std::task::Poll::Pending;
			}
			if state == 2 {
				return std::task::Poll::Pending;
			}
			std::task::Poll::Ready(())
		}).await;
	}
}
