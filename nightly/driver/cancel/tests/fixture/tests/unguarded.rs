#![cfg(feature = "unguarded")]

#[test]
fn unguarded() {
	let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
	let n = rt.block_on(async {
		tokio::task::yield_now().await;
		3
	});
	assert_eq!(n, 3);
}
