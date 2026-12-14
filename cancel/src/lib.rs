//! Cancel a freshly constructed operation at each pending poll and check its state.
//! With the nightly driver, diagnostics also name the suspended source locations.

use std::cell::RefCell;
use std::collections::HashSet;
use std::fs::File;
use std::future::{Future, IntoFuture, poll_fn};
use std::io::Write;
use std::pin::{Pin, pin};
use std::task::{Context, Poll};

#[cfg(test)]
mod test;

type Chain = Vec<&'static str>;

thread_local! {
	static ACTIVE: RefCell<Option<Chain>> = const { RefCell::new(None) };
}

/// Typed probe ABI used by the driver's synthesized calls.
#[inline(never)]
pub fn __rust2_cancel_probe(site: &'static str) {
	ACTIVE.with_borrow_mut(|active| {
		if let Some(chain) = active {
			chain.push(site);
		}
	});
}

// A poll can move to a different thread on the next wake, or nest a semantic
// check. Never expose a trace to the executor between polls, even after panic.
struct Scope(Option<Chain>);

impl Drop for Scope {
	fn drop(&mut self) {
		ACTIVE.set(self.0.take());
	}
}

fn poll<F: Future>(future: Pin<&mut F>, cx: &mut Context<'_>) -> Poll<Result<F::Output, Chain>> {
	let _scope = Scope(ACTIVE.replace(Some(Vec::new())));
	match future.poll(cx) {
		Poll::Ready(value) => Poll::Ready(Ok(value)),
		Poll::Pending => {
			let Some(mut chain) = ACTIVE.take() else {
				// A nested check owns this suspension and will replay it itself.
				return Poll::Pending;
			};
			// Unbiased select! can visit siblings in either order. Keep the
			// root last and compare a canonical multiset of its inner sites.
			if let Some((_, inner)) = chain.split_last_mut() {
				inner.sort_unstable();
			}
			Poll::Ready(Err(chain))
		}
	}
}

fn describe(chain: &[&str]) -> String {
	if chain.is_empty() {
		"outer Poll::Pending".to_owned()
	} else {
		chain.join(" -> ")
	}
}

/// Run once to completion, then drop a fresh target after each pending poll
/// and await the invariant on the same state. Use async closures to borrow it.
/// The target must complete in discovery. A shorter replay fails the check.
pub async fn check<S, T>(
	mut setup: impl FnMut() -> S,
	mut target: impl AsyncFnMut(&mut S) -> T,
	mut post_cancel: impl AsyncFnMut(&mut S),
) {
	let mut sweep = pin!(async {
		let mut boundaries = Vec::new();
		{
			let mut state = setup();
			let mut future = pin!(target(&mut state));
			let mut discovery = Discovery::new();
			let mut index = 0;
			poll_fn(|cx| match std::task::ready!(poll(future.as_mut(), cx)) {
				Ok(_) => Poll::Ready(()),
				Err(chain) => {
					if discovery.select(index, &chain) {
						boundaries.push((index, chain));
					}
					index += 1;
					Poll::Pending
				}
			})
			.await;
		}
		for (index, expected) in boundaries {
			let mut state = setup();
			{
				let mut future = pin!(target(&mut state));
				let mut remaining = index;
				poll_fn(|cx| match std::task::ready!(poll(future.as_mut(), cx)) {
					Ok(_) => panic!("cancel boundary {index} not reached: {}", describe(&expected)),
					Err(chain) if remaining == 0 => {
						assert_eq!(chain, expected, "cancel boundary {index} changed");
						eprintln!("cancel boundary {index}: {}", describe(&chain));
						Poll::Ready(())
					}
					Err(_) => {
						remaining -= 1;
						Poll::Pending
					}
				})
				.await;
			}
			post_cancel(&mut state).await;
		}
	});
	poll_fn(|cx| {
		let result = sweep.as_mut().poll(cx);
		if result.is_pending() {
			ACTIVE.take();
		}
		result
	})
	.await;
}

// On stable we lack probes, so even identical empty chains can be distinct sites.
struct Discovery {
	seen: Option<HashSet<Chain>>,
	limit: Option<usize>,
}

impl Discovery {
	fn new() -> Self {
		Self {
			seen: (std::env::var_os("RUST2_CANCEL_TRACE").is_some()
				&& std::env::var_os("RUST2_CANCEL_EXHAUSTIVE").is_none())
			.then(HashSet::new),
			limit: std::env::var("RUST2_CANCEL_LIMIT")
				.ok()
				.map(|s| s.parse().expect("driver boundary limit")),
		}
	}

	fn select(&mut self, index: usize, chain: &Chain) -> bool {
		if let Some(seen) = &mut self.seen {
			self.limit.is_none_or(|n| seen.len() < n) && seen.insert(chain.clone())
		} else {
			self.limit.is_none_or(|n| index < n)
		}
	}
}

enum Mode {
	Discover(Discovery),
	Replay(String),
}

/// An executor's root future. Only its pending polls are eligible for teardown.
pub struct CancelGuard<F: Future> {
	inner: Option<Pin<Box<F>>>,
	cancel: fn() -> F::Output,
	index: usize,
	trace: Option<File>,
	mode: Mode,
}

fn guard<F: IntoFuture>(future: F, name: &str, cancel: fn() -> F::Output) -> CancelGuard<F::IntoFuture> {
	CancelGuard {
		inner: Some(Box::pin(future.into_future())),
		cancel,
		index: 0,
		// A test can exhaust its file descriptors while the future is pending.
		trace: std::env::var_os("RUST2_CANCEL_TRACE")
			.filter(|_| std::env::var("RUST2_CANCEL_TEST").as_deref() == Ok(name))
			.map(|path| {
				File::options()
					.append(true)
					.open(path)
					.expect("open cancellation trace")
			}),
		mode: match std::env::var("RUST2_CANCEL_TARGET") {
			Ok(key) => Mode::Replay(key),
			Err(_) => Mode::Discover(Discovery::new()),
		},
	}
}

/// Driver entry for unit tests, wrapping Tokio bodies before pinning.
pub fn __rust2_cancel_unit<F: IntoFuture<Output = ()>>(future: F, name: &str) -> CancelGuard<F::IntoFuture> {
	guard(future, name, || ())
}

/// Driver entry for fallible tests, preserving errors on ordinary completion.
pub fn __rust2_cancel_result<F: IntoFuture<Output = Result<(), E>>, E>(
	future: F,
	name: &str,
) -> CancelGuard<F::IntoFuture> {
	guard(future, name, || Ok(()))
}

impl<F: Future> Future for CancelGuard<F> {
	type Output = F::Output;

	fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
		let this = self.get_mut();
		let inner = this.inner.as_mut().expect("polled after cancellation").as_mut();
		// A test called as setup by another test must finish normally.
		let Some(file) = &mut this.trace else {
			return inner.poll(cx);
		};
		let chain = match std::task::ready!(poll(inner, cx)) {
			Ok(value) => return Poll::Ready(value),
			Err(chain) => chain,
		};
		let index = this.index;
		this.index += 1;
		let key = index.to_string();
		match &mut this.mode {
			Mode::Replay(target) if *target != key => return Poll::Pending,
			Mode::Discover(discovery) => {
				if !discovery.select(index, &chain) {
					return Poll::Pending;
				}
			}
			Mode::Replay(_) => {}
		}
		// Persist before returning Ready: the executor's drop may abort.
		file.write_all(format!("{key} {}\n", describe(&chain)).as_bytes())
			.expect("record cancellation boundary");
		if matches!(this.mode, Mode::Replay(_)) {
			drop(this.inner.take());
			Poll::Ready((this.cancel)())
		} else {
			Poll::Pending
		}
	}
}
