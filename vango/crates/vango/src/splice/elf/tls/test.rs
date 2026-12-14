use super::{Machine, Rewrite, Segment, general, local};

/// The general-dynamic access lld rewrites, with `call __tls_get_addr@plt` (and with the
/// `-fno-plt` form), becomes the local-exec one, as `ld.lld` writes it.
#[test]
fn general_dynamic_becomes_local_exec() {
	for call in [[0x66, 0x66, 0x48, 0xe8], [0x66, 0x48, 0xff, 0x15]] {
		let mut code = vec![0x90, 0x66, 0x48, 0x8d, 0x3d, 0, 0, 0, 0];
		code.extend(call);
		code.extend([0, 0, 0, 0, 0xc3]);
		assert_eq!(general(&mut code, 5, (-0x18i64) as u64).unwrap(), 13);
		assert_eq!(
			code,
			[
				0x90, 0x64, 0x48, 0x8b, 0x04, 0x25, 0, 0, 0, 0, 0x48, 0x8d, 0x80, 0xe8, 0xff, 0xff, 0xff, 0xc3
			]
		);
	}
	let mut other = vec![0x48, 0x8d, 0x3d, 0, 0, 0, 0, 0x66, 0x66, 0x48, 0xe8, 0, 0, 0, 0, 0, 0];
	assert!(general(&mut other, 4, 0).is_err());
}

#[test]
fn local_dynamic_becomes_a_read_of_the_thread_pointer() {
	let mut plt = vec![0x48, 0x8d, 0x3d, 0, 0, 0, 0, 0xe8, 0, 0, 0, 0, 0xc3];
	assert_eq!(local(&mut plt, 3).unwrap(), 8);
	assert_eq!(plt, [0x66, 0x66, 0x66, 0x64, 0x48, 0x8b, 0x04, 0x25, 0, 0, 0, 0, 0xc3]);
	let mut got = vec![0x48, 0x8d, 0x3d, 0, 0, 0, 0, 0xff, 0x15, 0, 0, 0, 0, 0xc3];
	assert_eq!(local(&mut got, 3).unwrap(), 9);
	assert_eq!(
		got,
		[0x66, 0x66, 0x66, 0x66, 0x64, 0x48, 0x8b, 0x04, 0x25, 0, 0, 0, 0, 0xc3]
	);
	let mut other = vec![0x48, 0x8d, 0x05, 0, 0, 0, 0, 0xe8, 0, 0, 0, 0];
	assert!(local(&mut other, 3).is_err());
}

fn segment(machine: Machine, vaddr: u64, memsz: u64, align: u64) -> Segment {
	Segment {
		machine,
		vaddr,
		memsz,
		align,
		offset: 0,
		filesz: 0,
	}
}

/// x86-64's block ends at the thread pointer, aligned as the segment is.
#[test]
fn offsets_count_back_from_the_thread_pointer() {
	let segment = |vaddr, memsz, align| Segment {
		machine: Machine::X86_64,
		vaddr,
		memsz,
		align,
		offset: 0,
		filesz: 0,
	};
	assert_eq!(segment(0x2000, 0x18, 8).thread_pointer_offset(0) as i64, -0x18);
	assert_eq!(segment(0x2000, 0x18, 16).thread_pointer_offset(0) as i64, -0x20);
	assert_eq!(segment(0x2000, 0x18, 16).thread_pointer_offset(0x10) as i64, -0x10);
}

#[test]
fn the_initial_image_is_zero_past_the_file() {
	let segment = Segment {
		machine: Machine::X86_64,
		vaddr: 0,
		memsz: 16,
		align: 8,
		offset: 2,
		filesz: 4,
	};
	let file = [9, 9, 1, 2, 3, 4, 9, 9];
	assert_eq!(segment.initial(&file, 0, 8).unwrap(), [1, 2, 3, 4, 0, 0, 0, 0]);
	assert_eq!(segment.initial(&file, 3, 2).unwrap(), [4, 0]);
	assert!(segment.initial(&file, 12, 8).is_err());
}

/// AArch64's block starts behind the two words at the thread pointer, aligned as the segment is,
/// as `ld.lld` places `b` (0x40 into a block aligned to 64) at 0x80 and `c` (0 into one aligned
/// to 4) at 0x10.
#[test]
fn offsets_count_on_past_the_thread_pointer() {
	assert_eq!(
		segment(Machine::Aarch64, 0x20380, 0xa8, 0x40).thread_pointer_offset(0x40),
		0x80
	);
	assert_eq!(
		segment(Machine::Aarch64, 0x20380, 0xa8, 0x40).thread_pointer_offset(0),
		0x40
	);
	assert_eq!(
		segment(Machine::Aarch64, 0x202fc, 0x4b4, 4).thread_pointer_offset(0),
		0x10
	);
}

fn rewritten(rewrite: Rewrite, instruction: u32, offset: u64) -> u32 {
	let mut bytes = instruction.to_le_bytes();
	rewrite.apply(&mut bytes, offset).unwrap();
	u32::from_le_bytes(bytes)
}

/// A descriptor's `adrp x0; ldr x1, [x0]; add x0, x0; blr x1` becomes `movz x0; movk x0; nop;
/// nop`, and an initial-exec `adrp x8; ldr x8, [x8]` becomes `movz x8; movk x8`, as `ld.lld`
/// writes them for offsets 0x80 and 0x40 and `llvm-mc` encodes them for 0x12345.
#[test]
fn aarch64_accesses_become_local_exec() {
	let descriptor = [0x9000_0000, 0xf940_0001, 0x9100_0000, 0xd63f_0020];
	let order = [Rewrite::High, Rewrite::DescriptorLow, Rewrite::Nop, Rewrite::Nop];
	let access = |offset| {
		order
			.iter()
			.zip(descriptor)
			.map(|(r, i)| rewritten(*r, i, offset))
			.collect::<Vec<_>>()
	};
	assert_eq!(access(0x80), [0xd2a0_0000, 0xf280_1000, 0xd503_201f, 0xd503_201f]);
	assert_eq!(access(0x12345), [0xd2a0_0020, 0xf284_68a0, 0xd503_201f, 0xd503_201f]);
	assert_eq!(rewritten(Rewrite::High, 0x9000_0008, 0x40), 0xd2a0_0008);
	assert_eq!(rewritten(Rewrite::SlotLow, 0xf940_0108, 0x40), 0xf280_0808);
	assert_eq!(rewritten(Rewrite::High, 0x9000_0009, 0x12345), 0xd2a0_0029);
	assert_eq!(rewritten(Rewrite::SlotLow, 0xf940_0129, 0x12345), 0xf284_68a9);
}

#[test]
fn aarch64_accesses_of_another_form_are_refused() {
	// `add x0, x0, #0` where an `adrp` belongs, and a `ldr w1` where a `ldr x1` does.
	assert!(Rewrite::High.apply(&mut 0x9100_0000u32.to_le_bytes(), 0).is_err());
	assert!(
		Rewrite::DescriptorLow
			.apply(&mut 0xb940_0001u32.to_le_bytes(), 0)
			.is_err()
	);
	assert!(Rewrite::Nop.apply(&mut 0xd65f_03c0u32.to_le_bytes(), 0).is_err());
	assert!(Rewrite::High.apply(&mut 0x9000_0000u32.to_le_bytes(), 1 << 32).is_err());
}
