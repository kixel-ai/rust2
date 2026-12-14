struct Custom;
impl std::fmt::Display for Custom {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		if f.alternate() {
			f.write_str("alternate")?;
		}
		Ok(())
	}
}

#[test]
fn a_panics() {
	panic!()
}

#[test]
fn b_format() {
	let _ = format!("{}", Custom);
}
