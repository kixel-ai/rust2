#[test]
fn returns_err() -> Result<(), &'static str> {
	Err("failed")
}

#[test]
fn returns_ok() -> Result<(), &'static str> {
	Ok(())
}

#[test]
fn deliberate_failure() {
	panic!("no")
}

#[test]
#[should_panic]
fn missing_panic() {}

#[test]
#[should_panic]
fn expected_panic() {
	panic!()
}

fn arithmetic(x: f32, y: f64) {
	assert!(x + 1.5 == 0.0);
	assert!(x < -1.0 && -x == 1.5);
	assert!(y * -2.0 == -5.0 && y / 2.0 == 1.25 && y % 2.0 == 0.5);
	assert!(x as i8 == -1 && y as u64 == 2);
	assert!(x as f64 == -1.5 && (y as f32 - x) == 4.0);
	assert!(0.0 == -0.0 && 1.0 / -0.0 == f64::NEG_INFINITY);
	let nan = y / 0.0 - f64::INFINITY;
	assert!(f32::from_bits(0x80000000).to_bits() == (-0.0f32).to_bits());
	assert!(nan as u8 == 0 && f64::INFINITY as i8 == 127 && f64::NEG_INFINITY as i8 == -128);
	assert!(nan != nan && !(nan <= y) && !(nan > y));
}

#[test]
fn floats() {
	arithmetic(-1.5, 2.5);
}

#[test]
fn fails_float() {
	let x = -0.0f32;
	assert!(x != 0.0);
}
