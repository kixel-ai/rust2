/// Drop the iterator before releasing any objects it borrows.
pub(super) struct Holding<I, H>(pub(super) I, pub(super) H);

impl<I: Iterator, H> Iterator for Holding<I, H> {
	type Item = I::Item;

	fn next(&mut self) -> Option<Self::Item> {
		self.0.next()
	}
}

/// A returned iterator's Rust type is hidden behind its binding operations.
pub(super) trait Returned<N, C> {
	fn next(&mut self) -> N;
	fn collect(self: Box<Self>) -> C;
}

pub(super) fn returning<I, N, C>(source: I, next: fn(&mut I) -> N, collect: fn(I) -> C) -> impl Returned<N, C> {
	struct Operations<I, N, C> {
		source: I,
		next: fn(&mut I) -> N,
		collect: fn(I) -> C,
	}
	impl<I, N, C> Returned<N, C> for Operations<I, N, C> {
		fn next(&mut self) -> N {
			(self.next)(&mut self.source)
		}

		fn collect(self: Box<Self>) -> C {
			(self.collect)(self.source)
		}
	}
	Operations { source, next, collect }
}
