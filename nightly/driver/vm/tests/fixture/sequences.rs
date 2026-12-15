struct Digit(u16);

impl PartialEq<u8> for Digit {
	fn eq(&self, other: &u8) -> bool {
		self.0 == u16::from(*other)
	}

	fn ne(&self, other: &u8) -> bool {
		assert!(self.0 < 10);
		!self.eq(other)
	}
}

#[test]
fn equality() {
	let mut digits = Vec::new();
	digits.push(Digit(1));
	digits.push(Digit(2));
	assert!(digits == [1u8, 2]);
	assert!(digits != [1u8]);
	assert!(digits.as_slice() != &[2u8, 1]);
	assert!([Digit(0), Digit(10)] != [1u8, 2]);
}

#[test]
fn ranges() {
	let mut data = [0u8, 1, 2, 3, 4];
	data.copy_within(..3, 1);
	assert_eq!(&data[..], &[0, 0, 1, 2, 4]);
	data.copy_within(2..=3, 0);
	assert_eq!(&data[..=1], &[1, 2]);
	assert_eq!(&data[2..], &[1, 2, 4]);
	data[1..3].copy_from_slice(&[5, 6]);
	assert_eq!(data, [1, 5, 6, 2, 4]);
}

#[test]
#[should_panic]
fn overflow() {
	let data = [1u8];
	let _ = &data[..=usize::MAX];
}

#[test]
fn borrowed() {
	let mut data = [1u8, 2];
	for n in &mut data {
		*n += 1;
	}
	let mut values = Vec::new();
	for n in &data {
		values.push(*n);
	}
	for n in &mut values {
		*n += 1;
	}
	let slice = &mut values[..];
	for n in slice.iter_mut() {
		*n += 1;
	}
	let mut sum = 0;
	for n in slice.iter() {
		sum += *n;
	}
	assert_eq!(sum, 9);
}
