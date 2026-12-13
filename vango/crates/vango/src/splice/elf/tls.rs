//! Thread-local data, which stays the executable's own: the patch's code reaches the executable's
//! copy of each thread-local, at the offset from the thread pointer its static TLS block has it,
//! as the linker relaxes the code of an executable to.
//!
//! rustc compiles position-independent code, which finds a thread-local through
//! `__tls_get_addr` on x86-64, the general- and local-dynamic models, and through a descriptor
//! on AArch64. The linker of an executable rewrites those into a read of the thread pointer, the
//! local-exec model, and so does the splice, with the instruction sequences x86-64's psABI gives
//! for the rewrite (Table 11.8 and 11.9) and the ones lld writes for AArch64.

use anyhow::{Context, bail, ensure};
use object::{Endianness, elf, read::elf::ProgramHeader};

use super::Machine;

/// The executable's `PT_TLS` segment: the initial image of each thread's block, and its layout.
pub(super) struct Segment {
	machine: Machine,
	vaddr: u64,
	memsz: u64,
	align: u64,
	/// Where the file has the initialized part, and how long it is; the rest is zeros.
	offset: u64,
	filesz: u64,
}

impl Segment {
	pub(super) fn read(header: &elf::ProgramHeader64<Endianness>, machine: Machine) -> anyhow::Result<Segment> {
		let e = Endianness::Little;
		let segment = Segment {
			machine,
			vaddr: header.p_vaddr(e),
			memsz: header.p_memsz(e),
			align: header.p_align(e).max(1),
			offset: header.p_offset(e),
			filesz: header.p_filesz(e),
		};
		// Where an AArch64 block starts past the thread pointer depends on how its first byte is
		// aligned, which lld always aligns fully.
		ensure!(
			segment.align.is_power_of_two()
				&& (machine == Machine::X86_64 || segment.vaddr.is_multiple_of(segment.align)),
			"a thread-local block aligned in a way the splice does not lay out"
		);
		Ok(segment)
	}

	/// How far from the thread pointer what is `at` into the block is, which an executable's
	/// symbol gives as its value. On x86-64 the block ends at the thread pointer, aligned; on
	/// AArch64 it starts behind the two words there, aligned.
	pub(super) fn thread_pointer_offset(&self, at: u64) -> u64 {
		match self.machine {
			Machine::X86_64 => {
				let padding = 0u64.wrapping_sub(self.vaddr).wrapping_sub(self.memsz) & (self.align - 1);
				at.wrapping_sub(self.memsz).wrapping_sub(padding)
			}
			Machine::Aarch64 => 16u64.next_multiple_of(self.align) + at,
		}
	}

	/// The initial bytes of `len` bytes `at` into the block.
	pub(super) fn initial(&self, file: &[u8], at: u64, len: u64) -> anyhow::Result<Vec<u8>> {
		ensure!(at + len <= self.memsz, "a thread-local past the block");
		let mut bytes = vec![0; len as usize];
		let end = (at + len).min(self.filesz);
		if at < end {
			let from = (self.offset + at) as usize;
			let data = file
				.get(from..from + (end - at) as usize)
				.context("the file ends early")?;
			bytes[..data.len()].copy_from_slice(data);
		}
		Ok(bytes)
	}
}

/// `mov %fs:0,%rax`, then `lea x@tpoff(%rax),%rax` with its offset left zero: what the 16 bytes
/// of a general-dynamic access become.
const GENERAL: [u8; 16] = [
	0x64, 0x48, 0x8b, 0x04, 0x25, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x80, 0x00, 0x00, 0x00, 0x00,
];

/// `mov %fs:0,%rax`, padded with prefixes to the length of the local-dynamic call it replaces.
const LOCAL: [u8; 12] = [0x66, 0x66, 0x66, 0x64, 0x48, 0x8b, 0x04, 0x25, 0x00, 0x00, 0x00, 0x00];

/// Rewrite the general-dynamic access whose `R_X86_64_TLSGD` field is `at` in `code` to the
/// local-exec one reaching `offset` from the thread pointer. Returns where the call's own
/// relocation is, which the rewrite consumes.
///
/// The access is `data16 lea x@tlsgd(%rip),%rdi` then `data16 data16 rex64 call
/// __tls_get_addr@plt`, or `data16 rex64 call *__tls_get_addr@GOTPCREL(%rip)`.
pub(super) fn general(code: &mut [u8], at: usize, offset: u64) -> anyhow::Result<usize> {
	let start = at
		.checked_sub(4)
		.context("a general-dynamic access at the start of its section")?;
	let sequence = code
		.get_mut(start..start + 16)
		.context("a general-dynamic access past its section")?;
	ensure!(
		sequence[..4] == [0x66, 0x48, 0x8d, 0x3d]
			&& (sequence[8..12] == [0x66, 0x66, 0x48, 0xe8] || sequence[8..12] == [0x66, 0x48, 0xff, 0x15]),
		"a general-dynamic access in another form than the psABI's"
	);
	sequence.copy_from_slice(&GENERAL);
	sequence[12..].copy_from_slice(&value32(offset)?);
	Ok(at + 8)
}

/// Rewrite the local-dynamic call whose `R_X86_64_TLSLD` field is `at` in `code` to a read of the
/// thread pointer, after which each `R_X86_64_DTPOFF32` of it is an offset from the thread pointer.
/// Returns where the call's own relocation is, which the rewrite consumes.
///
/// The call is `lea x@tlsld(%rip),%rdi` then `call __tls_get_addr@plt`, or `call
/// *__tls_get_addr@GOTPCREL(%rip)`, one byte longer.
pub(super) fn local(code: &mut [u8], at: usize) -> anyhow::Result<usize> {
	let start = at
		.checked_sub(3)
		.context("a local-dynamic access at the start of its section")?;
	let lea = code.get(start..at).context("a local-dynamic access past its section")?;
	ensure!(
		lea == [0x48, 0x8d, 0x3d],
		"a local-dynamic access in another form than the psABI's"
	);
	match code.get(at + 4..at + 6) {
		Some([0xe8, _]) => {
			code[start..start + 12].copy_from_slice(&LOCAL);
			Ok(at + 5)
		}
		Some([0xff, 0x15]) => {
			code.get_mut(start..start + 13)
				.context("a local-dynamic access past its section")?
				.copy_from_slice(&[[0x66].as_slice(), &LOCAL].concat());
			Ok(at + 6)
		}
		_ => anyhow::bail!("a local-dynamic access in another form than the psABI's"),
	}
}

/// An offset from the thread pointer, in the 4 bytes of a signed field.
pub(super) fn value32(offset: u64) -> anyhow::Result<[u8; 4]> {
	Ok(i32::try_from(offset as i64)
		.context("a thread-local too far from the thread pointer")?
		.to_le_bytes())
}

/// How an AArch64 instruction of a thread-local access becomes one of the local-exec access lld
/// writes, which leaves the offset from the thread pointer in the register the access computes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Rewrite {
	/// `adrp` of a descriptor or of the slot of an offset, into `movz` of the offset's bits 16 to 31.
	High,
	/// `ldr` of a descriptor's function, into `movk x0` of the offset's bits 0 to 15.
	DescriptorLow,
	/// `ldr` of the slot of an offset, into `movk` of the offset's bits 0 to 15.
	SlotLow,
	/// The `add` and `blr` of a descriptor, which nothing replaces.
	Nop,
}

impl Rewrite {
	/// Rewrite the instruction in `bytes` to reach `offset` from the thread pointer.
	pub(super) fn apply(self, bytes: &mut [u8], offset: u64) -> anyhow::Result<()> {
		const NOP: u32 = 0xd503_201f;
		let field: &mut [u8; 4] = bytes
			.get_mut(..4)
			.context("an instruction past its section")?
			.try_into()?;
		let old = u32::from_le_bytes(*field);
		let offset = u32::try_from(offset).context("a thread-local too far from the thread pointer")?;
		let (high, low) = (offset >> 16, offset & 0xffff);
		let new = match self {
			Rewrite::High if old & 0x9f00_0000 == 0x9000_0000 => 0xd2a0_0000 | high << 5 | old & 0x1f,
			Rewrite::DescriptorLow if old & 0xffc0_0000 == 0xf940_0000 => 0xf280_0000 | low << 5,
			Rewrite::SlotLow if old & 0xffc0_0000 == 0xf940_0000 => 0xf280_0000 | low << 5 | old & 0x1f,
			// The descriptor's `add x0, x0, :tlsdesc_lo12:` and `blr`.
			Rewrite::Nop if old & 0xffc0_0000 == 0x9100_0000 || old & 0xffff_fc1f == 0xd63f_0000 => NOP,
			_ => bail!("a thread-local access in another form than the one lld rewrites"),
		};
		*field = new.to_le_bytes();
		Ok(())
	}
}

#[cfg(test)]
mod test;
