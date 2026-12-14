#[test]
fn drops() {
	let mut value = 0;
	{
		let _nested = Some(dep::Entry(&mut value));
	}
	assert!(value == 1);
}

#[cfg(refusal)]
#[test]
fn hidden() {
	let _ = Some(dep::Bad);
}
