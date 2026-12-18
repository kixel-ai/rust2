#![forbid(unsafe_code)]

use external::Permit;

struct Bomb(bool);
impl Drop for Bomb {
	fn drop(&mut self) {
		assert!(!std::thread::panicking());
		assert!(!self.0, "destructor tripped");
	}
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn teardown() {
	let mut bomb = Bomb(true);
	tokio::task::yield_now().await;
	bomb.0 = false;
}

#[tokio::test]
async fn manual() {
	rust2_cancel::check(|| false, async |taken| Permit(taken).await,
		async |taken| assert!(!*taken, "permit lost")).await;
}

#[tokio::test]
async fn silent() {
	rust2_cancel::check(|| vec![1,2], async |buf| {
		buf.pop();
		tokio::task::yield_now().await;
		buf.pop();
	}, async |buf| assert_eq!(buf.len(), 2, "partial drain")).await;
}

#[tokio::test]
async fn safe() -> Result<(), ()> {
	for _ in 0..65 {
		Permit(&mut false).await;
	}
	Ok(())
}

#[tokio::test]
async fn shorter() {
	if std::env::var_os("RUST2_CANCEL_TARGET").is_none() {
		tokio::task::yield_now().await;
	}
}

#[tokio::test]
async fn aborts() {
	struct Abort(bool);
	impl Drop for Abort {
		fn drop(&mut self) {
			if self.0 {
				std::process::abort();
			}
		}
	}
	let mut bomb = Abort(true);
	tokio::task::yield_now().await;
	bomb.0 = false;
}

#[tokio::test]
async fn safe_check() {
	rust2_cancel::check(Vec::<u8>::new, async |buf| {
		tokio::task::yield_now().await;
		buf.push(1);
	}, async |buf| {
		assert!(buf.is_empty());
		buf.push(2);
		assert_eq!(buf.pop(), Some(2));
	}).await;
}

#[test]
fn local_set() {
	let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
	tokio::task::LocalSet::new().block_on(&rt, async {
		let mut task = tokio::task::spawn_local(async { Permit(&mut false).await });
		tokio::task::yield_now().await;
		(&mut task).await.unwrap();
	});
}

#[tokio::test]
#[ignore]
async fn ignored() {
	panic!("ignored");
}

#[tokio::test]
async fn runtime_drop() {
	struct NeedsRuntime;
	impl Drop for NeedsRuntime {
		fn drop(&mut self) {
			assert!(tokio::runtime::Handle::try_current().is_ok(), "drop outside Tokio");
		}
	}
	let _guard = NeedsRuntime;
	assert_eq!(std::env::var("CARGO_MANIFEST_DIR").unwrap(), env!("CARGO_MANIFEST_DIR"));
	assert_eq!(std::env::var("CARGO_PKG_NAME").unwrap(), env!("CARGO_PKG_NAME"));
	assert!(std::path::Path::new(&std::env::var_os("CARGO_BIN_EXE_cancel-fixture").unwrap()).is_file());
	tokio::task::yield_now().await;
}

#[test]
fn nested() {
	std::thread::spawn(|| {
		let mut completed = false;
		let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
		rt.block_on(async {
			tokio::task::yield_now().await;
			completed = true;
		});
		assert!(completed);
	}).join().unwrap();
	// The shape of a Tokio test with setup injected before the pinned body.
	let body = async { tokio::task::yield_now().await };
	tokio::pin!(body);
	let body: std::pin::Pin<&mut dyn Future<Output = ()>> = body;
	tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(body)
}

#[tokio::test]
#[should_panic]
async fn expected_panic() {
	tokio::task::yield_now().await;
	panic!("expected");
}

#[test]
fn setup_then_final() {
	let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
	let mut ready = false;
	rt.block_on(async {
		tokio::task::yield_now().await;
		ready = true;
	});
	assert!(ready);
	rt.block_on(async { tokio::task::yield_now().await })
}

#[test]
fn boxed_root() {
	let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
	rt.block_on(Box::pin(async { tokio::task::yield_now().await }))
}

#[test]
fn calls_test() {
	boxed_root();
	let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
	rt.block_on(async { tokio::task::yield_now().await })
}

#[tokio::test]
async fn build_env() {
	assert_eq!(std::env::var("CANCEL_FIXTURE_VALUE").unwrap(), env!("CANCEL_FIXTURE_VALUE"));
	assert!(std::env::var_os("CANCEL_DEP_ONLY").is_none());
	tokio::task::yield_now().await;
}

#[tokio::test]
async fn inherited_output() {
	if std::env::var_os("CANCEL_FIXTURE_LISTENER").is_some() {
		let mut worker = std::process::Command::new(env!("CARGO_BIN_EXE_cancel-fixture"))
			.spawn().unwrap();
		tokio::task::yield_now().await;
		assert!(worker.wait().unwrap().success());
	}
}

#[tokio::test]
async fn second_poll() {
	for i in 0..2 {
		let mut bomb = Bomb(i == 1);
		Permit(&mut false).await;
		bomb.0 = false;
	}
}
