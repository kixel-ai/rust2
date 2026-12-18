//! Splice file operations and instruction encodings.

use super::{Field, Machine};

#[test]
fn copy_at_offsets() {
	let file = tempfile::tempfile().unwrap();
	super::write_all_at(&file, b"abcde", 0).unwrap();
	let source = tempfile::tempfile().unwrap();
	super::write_all_at(&source, b"xyz", 0).unwrap();
	super::copy_range(&source, &file, 1, 5, 2).unwrap();
	let mut bytes = [0; 7];
	super::read_exact_at(&file, &mut bytes, 0).unwrap();
	assert_eq!(&bytes, b"abcdeyz");
	let error = super::read_exact_at(&file, &mut bytes, 1).unwrap_err();
	assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
}

fn words(code: &[u8]) -> Vec<u32> {
	code.chunks(4)
		.map(|it| u32::from_le_bytes(it.try_into().unwrap()))
		.collect()
}

/// What `as` and `ld` write for the same instructions at the same addresses.
#[test]
fn aarch64_instructions() {
	let machine = Machine::Aarch64;
	let far = machine.far_jump(0x1235_5678, 0x10000).unwrap();
	assert_eq!(words(&far), [0xb009_1a30, 0x9119_e210, 0xd61f_0200]);
	let stub = machine.stub_through(0x7ff8, 0x1000c).unwrap();
	assert_eq!(words(&stub), [0xf0ff_ffb0, 0xf947_fe10, 0xd61f_0200]);
	assert_eq!(words(&machine.redirect(0x7ff_ff00, 0x10018, 4).unwrap()), [0x15ff_bfba]);
	let mut call = 0x9400_0000u32.to_le_bytes();
	Field::Branch.fill(&mut call, 0x400, 0x1001c).unwrap();
	assert_eq!(words(&call), [0x97ff_c0f9]);
	let mut load = 0x7940_0001u32.to_le_bytes();
	Field::InPage(1).fill(&mut load, 0x7ff8, 0x10024).unwrap();
	assert_eq!(words(&load), [0x795f_f001]);
}

/// A `b` reaches 128 MB: past that the jump is the long one, where it fits.
#[test]
fn aarch64_reach() {
	let machine = Machine::Aarch64;
	let (old, last) = (0x10000u64, 0x10000 + (128 << 20) - 4);
	assert!(machine.reaches(last, old) && !machine.reaches(last + 4, old));
	assert!(machine.reaches(0, 128 << 20) && !machine.reaches(0, (128 << 20) + 4));
	assert_eq!(machine.redirect(last, old, 4).unwrap().len(), 4);
	assert_eq!(machine.redirect(last + 4, old, 12).unwrap().len(), 12);
	assert!(machine.redirect(last + 4, old, 8).is_err());
	assert!(machine.redirect(old + (5 << 30), old, 64).is_err());
	assert!(Field::InPage(3).fill(&mut [0; 4], 0x7ffc, 0).is_err());
	// A distance of 8 bytes has room for what one of 4 turns down.
	let (to, place, mut distance) = (0x10000u64, 0x10000 + (5 << 30), [0; 8]);
	assert!(Field::Distance.fill(&mut distance, to, place).is_err());
	Field::FarDistance.fill(&mut distance, to, place).unwrap();
	assert_eq!(i64::from_le_bytes(distance), -(5 << 30));
	assert_eq!(Field::FarDistance.len(), 8);
}
