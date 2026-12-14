#![cfg(feature = "unguarded")]

#[test]
fn unguarded_value() {
	let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
	let n = rt.block_on(async {
		tokio::task::yield_now().await;
		3
	});
	assert_eq!(n, 3);
}

#[test]
fn unguarded_borrow() {
	let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
	let body = std::pin::pin!(async { tokio::task::yield_now().await });
	rt.block_on(body)
}

#[test]
fn unguarded_branch() {
	let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
	if std::hint::black_box(false) {
		rt.block_on(async {})
	} else {
		rt.block_on(async { tokio::task::yield_now().await })
	}
}

#[test]
fn unguarded_boxed_borrow() {
	let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
	let mut body = std::future::ready(());
	rt.block_on(Box::pin(&mut body))
}
