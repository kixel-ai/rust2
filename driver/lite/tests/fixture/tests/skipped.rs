//! A test target, which rust2-lite never lints.

#[test]
fn spawns() {
	tokio::spawn(async {});
	let _ = fixture::later();
}
