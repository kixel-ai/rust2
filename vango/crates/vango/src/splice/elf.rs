//! Answering an edit without linking again: the executable as the linker wrote it stays as it
//! is, and the functions that changed are added to its end.
//!
//! Lifted from [rustd](https://github.com/DioxusLabs/rustd)'s `crates/rustd/src/splice.rs` at
//! [`ebcd234`](https://github.com/DioxusLabs/rustd/commit/ebcd234a02f769e380875b8b80e18164bba1b353)
//! (MIT OR Apache-2.0, by the rustd authors; changed here), keeping its ELF splice and dropping its Mach-O, PE,
//! and wasm ones and its first-patch assumption, which belongs to rustd's link. Each splice
//! starts from the executable as the linker wrote it: the caller undoes the last with the
//! [`Undo`] this returns before the next.
//!
//! The splice lays the patch object out behind everything the linker loaded, resolves what it
//! refers to against the executable's symbols, and writes a jump to the new code over the entry
//! of each function the patch replaces. Whatever referred to the old function, a call, a vtable
//! or a function pointer, still arrives there and goes on to the new one. A function whose code
//! is the executable's own stays as it is, and only what the replaced functions and statics
//! reach is loaded: the rest of a patch object runs nowhere in this executable, and may use what
//! the linker left out of it. Data has no entry to jump from, so a static with another value is
//! written where the old one is, when it is no larger, and thread-local data is the executable's
//! own: the patch's accesses are rewritten to reach it (see [`tls`]), and a patch that changes
//! its size or initial value is refused.
//!
//! What is appended, in four segments of its own:
//!
//! 1. Read-only: the search table of the unwinder with the patch's frames added, the
//!    patch's constants and unwind tables, and the load-time relocations with the patch's
//!    added.
//! 2. Code: the patch's functions, and a stub for each import they call directly.
//! 3. Data: the patch's writable sections, an address slot for each symbol the code
//!    reaches through one, and one for the loader to fix up in place of each address a
//!    static no longer stores.
//! 4. The program headers with the new segments among them. A kernel before Linux 5.18, and
//!    qemu's user mode, tell the loader they are as far into memory as into the file
//!    whatever the headers say, so they are loaded exactly there: behind everything else,
//!    where nothing has to reach them.
//!
//! The non-loaded debug sections grow into one another or follow the new headers: see [`debug`].
//!
//! Anything the splice has no answer for is an error, and the caller links in full.

use std::{
	fs::{self, File},
	mem::offset_of,
	path::Path,
};

use anyhow::{Context, bail, ensure};
use object::{
	Endianness, Object, ObjectSection, ObjectSymbol, ObjectSymbolTable, RelocationFlags, RelocationTarget,
	SectionIndex, SymbolIndex, SymbolKind, elf,
	read::elf::{ElfFile64, FileHeader, ProgramHeader},
};
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};

mod debug;
mod tls;

/// What a splice wrote over, to put back before the next, and how long the file was.
#[derive(Debug, Deserialize, Serialize)]
pub struct Undo {
	pub len: u64,
	pub overwritten: Vec<(u64, Vec<u8>)>,
	#[serde(default)]
	moved: Vec<debug::Moved>,
}

impl Undo {
	/// Bring the file back to what the linker wrote.
	pub fn apply(&self, source: &File, file: &File) -> std::io::Result<()> {
		for run in &self.moved {
			copy_range(source, file, run.to, run.from, run.len)?;
		}
		for (offset, bytes) in self.overwritten.iter().rev() {
			write_all_at(file, bytes, *offset)?;
		}
		file.set_len(self.len)
	}
}

/// What a splice did.
#[derive(Debug)]
pub struct Spliced {
	pub redirected: usize,
	pub appended: usize,
	pub undo: Undo,
}

/// Bring the executable at `path`, as the linker wrote it, to one with `patch` in place of the
/// functions it defines. Patch a private copy so running hard links and failed writes leave the
/// original untouched. The same-filesystem copy can share blocks on reflink filesystems.
pub fn splice(path: &Path, patch: &[u8]) -> anyhow::Result<Spliced> {
	let staged = tempfile::NamedTempFile::new_in(path.parent().context("missing executable directory")?)?;
	fs::copy(path, staged.path())?;
	let file = staged.as_file();
	let (image, addition) = {
		// SAFETY: vango holds the output directory's lock, so no other vango process writes the
		// executable while it is mapped, and the map is dropped before this writes it. A process
		// outside vango writing it is a race any build tool has with its outputs.
		let bytes = unsafe { memmap2::Mmap::map(file)? };
		let image = Image::read(&bytes)?;
		let patch = Patch::read(patch, &image, &bytes)?;
		let addition = patch.place(&image)?;
		(image, addition)
	};
	let len = image.len;
	let mut undo = Undo {
		len,
		overwritten: Vec::new(),
		moved: addition.described.moved,
	};
	write_all_at(file, &addition.appended, addition.offset)?;
	write_all_at(file, &addition.headers, addition.headers_offset)?;
	let mut end =
		(addition.offset + addition.appended.len() as u64).max(addition.headers_offset + addition.headers.len() as u64);
	let source = File::open(path)?;
	for run in &undo.moved {
		copy_range(&source, file, run.from, run.to, run.len)?;
		end = end.max(run.to + run.len);
	}
	for (offset, bytes) in &addition.described.written {
		write_all_at(file, bytes, *offset)?;
		end = end.max(*offset + bytes.len() as u64);
	}
	file.set_len(end.max(len))?;
	for (offset, bytes) in addition.overwritten {
		let mut old = vec![0; bytes.len()];
		read_exact_at(file, &mut old, offset)?;
		undo.overwritten.push((offset, old));
		write_all_at(file, &bytes, offset)?;
	}
	staged.persist(path)?;
	Ok(Spliced {
		redirected: addition.redirected,
		appended: addition.appended.len(),
		undo,
	})
}

#[cfg(unix)]
fn write_all_at(file: &File, bytes: &[u8], offset: u64) -> std::io::Result<()> {
	std::os::unix::fs::FileExt::write_all_at(file, bytes, offset)
}

#[cfg(unix)]
fn read_exact_at(file: &File, bytes: &mut [u8], offset: u64) -> std::io::Result<()> {
	std::os::unix::fs::FileExt::read_exact_at(file, bytes, offset)
}

// Splice and undo each own their file and never share its cursor with another operation.
#[cfg(windows)]
fn write_all_at(mut file: &File, bytes: &[u8], offset: u64) -> std::io::Result<()> {
	use std::io::{Seek, SeekFrom, Write};
	file.seek(SeekFrom::Start(offset))?;
	file.write_all(bytes)
}

#[cfg(windows)]
fn read_exact_at(mut file: &File, bytes: &mut [u8], offset: u64) -> std::io::Result<()> {
	use std::io::{Read, Seek, SeekFrom};
	file.seek(SeekFrom::Start(offset))?;
	file.read_exact(bytes)
}

/// Source and destination are different files even when the ranges overlap.
/// Let std use copy_file_range where the filesystem supports it.
fn copy_range(mut source: &File, mut dest: &File, from: u64, to: u64, len: u64) -> std::io::Result<()> {
	use std::io::{self, Read, Seek, SeekFrom};
	source.seek(SeekFrom::Start(from))?;
	dest.seek(SeekFrom::Start(to))?;
	if io::copy(&mut source.take(len), &mut dest)? != len {
		return Err(io::ErrorKind::UnexpectedEof.into());
	}
	Ok(())
}

/// The architecture an executable is of: what its instructions can reach and how the
/// relocations of its objects are numbered.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Machine {
	X86_64,
	Aarch64,
}

/// The field a relocation fills in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
	/// An address, in 8 bytes.
	Address,
	/// A distance, in 4 bytes.
	Distance,
	/// A distance, in 8 bytes.
	FarDistance,
	/// The distance of a `b` or `bl` in instructions, in 26 bits: 128 MB either way.
	Branch,
	/// The distance of an `adrp` in pages of 4 KB, in 21 bits: 4 GB either way.
	Page,
	/// What of an address `adrp` leaves out, in units of this many bits' worth of bytes:
	/// 0 for an `add`, the size of what is loaded or stored for the others.
	InPage(u8),
	/// A signed value, in 4 bytes.
	Value32,
	/// A value, in 8 bytes.
	Value64,
	/// An AArch64 instruction of a thread-local access, rewritten as the linker relaxes it.
	ThreadLocal(tls::Rewrite),
}

impl Machine {
	const X16: u32 = 16;

	fn of(e_machine: elf::Machine) -> Option<Machine> {
		match e_machine {
			elf::EM_X86_64 => Some(Machine::X86_64),
			elf::EM_AARCH64 => Some(Machine::Aarch64),
			_ => None,
		}
	}

	/// The relocation by which the loader adds where the program is to an address.
	fn relative(self) -> elf::RelocationType {
		match self {
			Machine::X86_64 => elf::R_X86_64_RELATIVE,
			Machine::Aarch64 => elf::R_AARCH64_RELATIVE,
		}
	}

	/// Whether the loader writes the address of what another library defines for it.
	fn imports(self, r_type: elf::RelocationType) -> bool {
		match self {
			Machine::X86_64 => matches!(r_type, elf::R_X86_64_GLOB_DAT | elf::R_X86_64_JUMP_SLOT),
			Machine::Aarch64 => {
				matches!(r_type, elf::R_AARCH64_GLOB_DAT | elf::R_AARCH64_JUMP_SLOT)
			}
		}
	}

	fn fixup(self, r_type: elf::RelocationType) -> anyhow::Result<(Fixup, Field)> {
		Ok(match self {
			Machine::X86_64 => match r_type {
				elf::R_X86_64_64 => (Fixup::Absolute, Field::Address),
				elf::R_X86_64_PC32 | elf::R_X86_64_PLT32 => (Fixup::Relative, Field::Distance),
				elf::R_X86_64_GOTPCREL | elf::R_X86_64_GOTPCRELX | elf::R_X86_64_REX_GOTPCRELX => {
					(Fixup::ThroughSlot, Field::Distance)
				}
				elf::R_X86_64_TLSGD => (Fixup::TlsGeneral, Field::Value32),
				elf::R_X86_64_TLSLD => (Fixup::TlsLocal, Field::Value32),
				// After the local-dynamic call becomes a read of the thread pointer, an offset into
				// the module's block is one from the thread pointer.
				elf::R_X86_64_DTPOFF32 | elf::R_X86_64_TPOFF32 => (Fixup::FromThreadPointer, Field::Value32),
				elf::R_X86_64_DTPOFF64 | elf::R_X86_64_TPOFF64 => (Fixup::FromThreadPointer, Field::Value64),
				elf::R_X86_64_GOTTPOFF => (Fixup::ThroughThreadPointerSlot, Field::Distance),
				other => bail!("a relocation of type {other}, which only the linker handles"),
			},
			Machine::Aarch64 => match r_type {
				elf::R_AARCH64_ABS64 => (Fixup::Absolute, Field::Address),
				elf::R_AARCH64_PREL32 => (Fixup::Relative, Field::Distance),
				elf::R_AARCH64_PREL64 => (Fixup::Relative, Field::FarDistance),
				elf::R_AARCH64_CALL26 | elf::R_AARCH64_JUMP26 => (Fixup::Relative, Field::Branch),
				elf::R_AARCH64_ADR_PREL_PG_HI21 => (Fixup::Relative, Field::Page),
				elf::R_AARCH64_ADD_ABS_LO12_NC | elf::R_AARCH64_LDST8_ABS_LO12_NC => {
					(Fixup::Relative, Field::InPage(0))
				}
				elf::R_AARCH64_LDST16_ABS_LO12_NC => (Fixup::Relative, Field::InPage(1)),
				elf::R_AARCH64_LDST32_ABS_LO12_NC => (Fixup::Relative, Field::InPage(2)),
				elf::R_AARCH64_LDST64_ABS_LO12_NC => (Fixup::Relative, Field::InPage(3)),
				elf::R_AARCH64_LDST128_ABS_LO12_NC => (Fixup::Relative, Field::InPage(4)),
				elf::R_AARCH64_ADR_GOT_PAGE => (Fixup::ThroughSlot, Field::Page),
				elf::R_AARCH64_LD64_GOT_LO12_NC => (Fixup::ThroughSlot, Field::InPage(3)),
				elf::R_AARCH64_TLSDESC_ADR_PAGE21 | elf::R_AARCH64_TLSIE_ADR_GOTTPREL_PAGE21 => {
					(Fixup::FromThreadPointer, Field::ThreadLocal(tls::Rewrite::High))
				}
				elf::R_AARCH64_TLSDESC_LD64_LO12 => (
					Fixup::FromThreadPointer,
					Field::ThreadLocal(tls::Rewrite::DescriptorLow),
				),
				elf::R_AARCH64_TLSIE_LD64_GOTTPREL_LO12_NC => {
					(Fixup::FromThreadPointer, Field::ThreadLocal(tls::Rewrite::SlotLow))
				}
				elf::R_AARCH64_TLSDESC_ADD_LO12 | elf::R_AARCH64_TLSDESC_CALL => {
					(Fixup::FromThreadPointer, Field::ThreadLocal(tls::Rewrite::Nop))
				}
				other => bail!("a relocation of type {other}, which only the linker handles"),
			},
		})
	}

	/// How long the shortest jump from the entry of a function to its replacement is.
	fn jump(self) -> usize {
		match self {
			// `jmp new`.
			Machine::X86_64 => 5,
			// `b new`.
			Machine::Aarch64 => 4,
		}
	}

	/// The code of a stub, and what it is aligned to. An x86-64 one is `jmp *slot(%rip)`;
	/// an AArch64 one makes an address in `x16` and branches to it.
	fn stub(self) -> (usize, u64) {
		match self {
			Machine::X86_64 => (6, 1),
			Machine::Aarch64 => (12, 4),
		}
	}

	/// Whether a call from `place` reaches `to` without a stub in between.
	fn reaches(self, to: u64, place: u64) -> bool {
		match self {
			Machine::X86_64 => true,
			Machine::Aarch64 => Field::Branch.fill(&mut [0; 4], to, place).is_ok(),
		}
	}

	/// A stub at `stub` that jumps to the address the slot at `slot` holds.
	fn stub_through(self, slot: u64, stub: u64) -> anyhow::Result<Vec<u8>> {
		Ok(match self {
			Machine::X86_64 => {
				let mut code = vec![0xff, 0x25];
				code.extend_from_slice(&relative(slot, stub + 6)?.to_le_bytes());
				code
			}
			// `adrp x16, slot`, `ldr x16, [x16, slot's low bits]`, `br x16`.
			Machine::Aarch64 => {
				let mut code = [0x9000_0000 | Self::X16, 0xf940_0210, 0xd61f_0200]
					.map(u32::to_le_bytes)
					.concat();
				Field::Page.fill(&mut code[..4], slot, stub)?;
				Field::InPage(3).fill(&mut code[4..8], slot, stub + 4)?;
				code
			}
		})
	}

	/// Code at `from` that goes on at `to`, where a `b` does not reach: `adrp x16, to`,
	/// `add x16, x16, to's low bits`, `br x16`. A call may change `x16` as it likes.
	fn far_jump(self, to: u64, from: u64) -> anyhow::Result<Vec<u8>> {
		ensure!(self == Machine::Aarch64, "the program is too large");
		let mut code = [0x9000_0000 | Self::X16, 0x9100_0210, 0xd61f_0200]
			.map(u32::to_le_bytes)
			.concat();
		Field::Page.fill(&mut code[..4], to, from)?;
		Field::InPage(0).fill(&mut code[4..8], to, from + 4)?;
		Ok(code)
	}

	/// What is written over the entry of a function of `size` bytes at `old` to have it go
	/// on at `new`.
	fn redirect(self, new: u64, old: u64, size: u64) -> anyhow::Result<Vec<u8>> {
		match self {
			Machine::X86_64 => {
				let mut jump = vec![0xe9];
				jump.extend_from_slice(&relative(new, old + 5)?.to_le_bytes());
				Ok(jump)
			}
			Machine::Aarch64 => {
				let mut jump = 0x1400_0000u32.to_le_bytes().to_vec();
				if Field::Branch.fill(&mut jump, new, old).is_ok() {
					return Ok(jump);
				}
				let jump = self.far_jump(new, old)?;
				ensure!(
					size >= jump.len() as u64,
					"a function of {size} bytes, too short to jump {} MB from",
					new.abs_diff(old) >> 20
				);
				Ok(jump)
			}
		}
	}
}

impl Field {
	/// Writes what the field at `place` has for `to` into its bytes.
	fn fill(self, bytes: &mut [u8], to: u64, place: u64) -> anyhow::Result<()> {
		let instruction = |bytes: &mut [u8], mask: u32, bits: u32| {
			let old = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
			bytes[..4].copy_from_slice(&(old & !mask | bits & mask).to_le_bytes());
		};
		let within = |distance: i64, bits: u32| {
			ensure!(
				distance >= -(1 << (bits - 1)) && distance < 1 << (bits - 1),
				"the program is too large"
			);
			Ok(())
		};
		match self {
			Field::Address => bytes[..8].copy_from_slice(&to.to_le_bytes()),
			Field::Distance => bytes[..4].copy_from_slice(&relative(to, place)?.to_le_bytes()),
			Field::FarDistance => bytes[..8].copy_from_slice(&to.wrapping_sub(place).to_le_bytes()),
			Field::Branch => {
				let distance = to.wrapping_sub(place) as i64;
				ensure!(distance % 4 == 0, "a branch to between two instructions");
				within(distance >> 2, 26)?;
				instruction(bytes, 0x03ff_ffff, (distance >> 2) as u32);
			}
			Field::Page => {
				let pages = ((to >> 12) as i64).wrapping_sub((place >> 12) as i64);
				within(pages, 21)?;
				let pages = pages as u32;
				instruction(bytes, 0x60ff_ffe0, (pages & 3) << 29 | (pages >> 2 & 0x7ffff) << 5);
			}
			Field::Value32 => bytes[..4].copy_from_slice(&tls::value32(to)?),
			Field::Value64 => bytes[..8].copy_from_slice(&to.to_le_bytes()),
			Field::ThreadLocal(rewrite) => rewrite.apply(bytes, to)?,
			Field::InPage(scale) => {
				let low = (to & 0xfff) as u32;
				ensure!(
					low.is_multiple_of(1 << scale),
					"a load of {} bytes from an address that is not a multiple of that",
					1 << scale
				);
				instruction(bytes, 0xfff << 10, (low >> scale) << 10);
			}
		}
		Ok(())
	}

	fn len(self) -> usize {
		match self {
			Field::Address | Field::FarDistance | Field::Value64 => 8,
			_ => 4,
		}
	}
}

/// What a splice has to know of the executable. Nothing of the file is read again.
struct Image {
	len: u64,
	machine: Machine,
	header: elf::FileHeader64<Endianness>,
	segments: Vec<elf::ProgramHeader64<Endianness>>,
	/// Addresses are relative to where the program is loaded, and the loader adds that to
	/// every address stored in data.
	pie: bool,
	symbols: FxHashMap<Box<[u8]>, Named>,
	/// The address slots the loader fills with what other libraries define.
	imports: FxHashMap<Box<[u8]>, u64>,
	unwind: UnwindTable,
	/// `None` when the loader has no addresses to fix up.
	relocations: Option<LoadRelocations>,
	described: debug::Described,
	/// `None` when the program has no thread-local data.
	tls: Option<tls::Segment>,
}

/// What a name stands for in the executable.
enum Named {
	One(Defined),
	/// Symbols private to their objects that share the name: which one is meant is lost.
	Many,
}

#[derive(Clone, Copy)]
struct Defined {
	address: u64,
	size: u64,
	kind: SymbolKind,
	/// Where the file has its entry of the symbol table.
	entry: u64,
}

impl Defined {
	fn is(&self, other: &Defined) -> bool {
		(self.address, self.size, self.kind) == (other.address, other.size, other.kind)
	}
}

/// `.eh_frame_hdr`: the frames of the program sorted by the code they describe, which the
/// unwinder finds through a program header.
struct UnwindTable {
	segment: usize,
	address: u64,
	/// Where `.eh_frame` starts.
	frames: u64,
	/// Pairs of the start of a function and its frame, both relative to `address`.
	entries: Vec<u8>,
}

/// `.rela.dyn`, and where `.dynamic` says where it is and how long.
struct LoadRelocations {
	table: Vec<u8>,
	address_at: u64,
	size_at: u64,
	/// Whether `DT_RELR` has more of them, in a form that is not added to here.
	packed: bool,
}

impl Image {
	fn read(bytes: &[u8]) -> anyhow::Result<Image> {
		let file = ElfFile64::<Endianness>::parse(bytes)?;
		let endian = file.endian();
		let header = *file.elf_header();
		let machine = Machine::of(header.e_machine(endian)).filter(|_| endian == Endianness::Little);
		let machine = machine.context("an executable of an architecture nothing is added to")?;
		let pie = match header.e_type(endian) {
			elf::ET_DYN => true,
			elf::ET_EXEC => false,
			other => bail!("not an executable (type {other})"),
		};
		let segments = file.elf_program_headers().to_vec();

		let mut symbols = FxHashMap::<Box<[u8]>, Named>::default();
		let (table, _) = (file.section_by_name(".symtab").and_then(|it| it.file_range()))
			.context("the executable has no symbol table")?;
		for symbol in file.symbols() {
			// object counts no thread-local as a definition, though the patch's are found here.
			let defined = symbol.is_definition() || symbol.kind() == SymbolKind::Tls;
			if !defined || symbol.section_index().is_none() {
				continue;
			}
			let name = symbol.name_bytes()?;
			let defined = Defined {
				address: symbol.address(),
				size: symbol.size(),
				kind: symbol.kind(),
				entry: table + (symbol.index().0 * size_of::<elf::Sym64<Endianness>>()) as u64,
			};
			match symbols.get_mut(name) {
				None => _ = symbols.insert(name.into(), Named::One(defined)),
				Some(Named::One(known)) if known.is(&defined) => {}
				Some(known) => *known = Named::Many,
			}
		}

		let mut imports = FxHashMap::default();
		if let (Some(relocations), Some(dynamic)) = (file.dynamic_relocations(), file.dynamic_symbol_table()) {
			for (slot, relocation) in relocations {
				let RelocationFlags::Elf { r_type } = relocation.flags() else {
					continue;
				};
				let RelocationTarget::Symbol(symbol) = relocation.target() else {
					continue;
				};
				if machine.imports(r_type) {
					let name = dynamic.symbol_by_index(symbol)?.name_bytes()?;
					imports.entry(name.into()).or_insert(slot);
				}
			}
		}

		let mut image = Image {
			len: bytes.len() as u64,
			machine,
			header,
			segments,
			pie,
			symbols,
			imports,
			unwind: UnwindTable {
				segment: 0,
				address: 0,
				frames: 0,
				entries: Vec::new(),
			},
			relocations: None,
			described: debug::Described::read(&file)?,
			tls: None,
		};
		let tls = image
			.segments_of(elf::PT_TLS)
			.next()
			.map(|it| tls::Segment::read(it, machine))
			.transpose()?;
		image.tls = tls;
		image.unwind = UnwindTable::read(&image, bytes)?;
		image.relocations = LoadRelocations::read(&image, bytes)?;
		ensure!(
			!image.lands_on_pads(&file)?,
			"an executable whose indirect branches have to land on `bti`"
		);
		Ok(image)
	}

	/// Whether the loader is told to fault an indirect branch that lands on anything but a
	/// `bti`: the jump written over the entry of a function is none.
	fn lands_on_pads(&self, file: &ElfFile64<'_, Endianness>) -> anyhow::Result<bool> {
		let e = Endianness::Little;
		if self.machine != Machine::Aarch64 {
			return Ok(false);
		}
		for segment in file.elf_program_headers() {
			let Some(mut notes) = segment.notes(e, file.data())? else {
				continue;
			};
			while let Some(note) = notes.next()? {
				let Some(mut properties) = note.gnu_properties(e) else {
					continue;
				};
				while let Some(property) = properties.next()? {
					if property.pr_type() == elf::GNU_PROPERTY_AARCH64_FEATURE_1_AND
						&& property.data_u32(e)? & elf::GNU_PROPERTY_AARCH64_FEATURE_1_BTI != 0
					{
						return Ok(true);
					}
				}
			}
		}
		Ok(false)
	}

	fn segments_of(&self, kind: elf::ProgramType) -> impl Iterator<Item = &elf::ProgramHeader64<Endianness>> {
		self.segments
			.iter()
			.filter(move |it| it.p_type(Endianness::Little) == kind)
	}

	/// Where in the file the linker put what is loaded at `address`.
	fn offset_of(&self, address: u64) -> anyhow::Result<u64> {
		let e = Endianness::Little;
		self.segments_of(elf::PT_LOAD)
			.find(|it| (it.p_vaddr(e)..it.p_vaddr(e) + it.p_filesz(e)).contains(&address))
			.map(|it| it.p_offset(e) + (address - it.p_vaddr(e)))
			.with_context(|| format!("nothing of the file is loaded at {address:#x}"))
	}

	fn bytes_at<'a>(&self, bytes: &'a [u8], address: u64, len: u64) -> anyhow::Result<&'a [u8]> {
		let start = self.offset_of(address)? as usize;
		bytes.get(start..start + len as usize).context("the file ends early")
	}

	/// The first address past everything the program loads.
	fn end(&self) -> u64 {
		let e = Endianness::Little;
		self.segments_of(elf::PT_LOAD)
			.map(|it| it.p_vaddr(e) + it.p_memsz(e))
			.max()
			.unwrap_or(0)
	}

	/// Where a splice adds to the file and to memory, at `offset` and `address` or past
	/// them: as far from each other as the linker's frames are in the two. A profiler that
	/// unwinds by the file finds the frames from the unwind table by how far they are from
	/// it in memory, so the table a splice writes has to be that far from them in the file.
	fn behind(&self, offset: u64, address: u64) -> (u64, u64) {
		let e = Endianness::Little;
		let frames = self.unwind.frames;
		let holds =
			|it: &&elf::ProgramHeader64<Endianness>| (it.p_vaddr(e)..it.p_vaddr(e) + it.p_filesz(e)).contains(&frames);
		let ahead =
			(self.segments_of(elf::PT_LOAD).find(holds)).and_then(|it| it.p_vaddr(e).checked_sub(it.p_offset(e)));
		match ahead {
			Some(ahead) => {
				let address = address.max(offset + ahead);
				(address - ahead, address)
			}
			None => (offset, address),
		}
	}

	fn page(&self) -> u64 {
		let e = Endianness::Little;
		self.segments_of(elf::PT_LOAD)
			.map(|it| it.p_align(e))
			.max()
			.unwrap_or(1)
			.max(1)
	}
}

impl UnwindTable {
	/// The encodings every linker writes the table in: a 4-byte count, and pairs of 4-byte
	/// offsets from the table's start.
	const ENCODINGS: [u8; 4] = [
		1,
		eh::RELATIVE | eh::SIGNED_4,
		eh::UNSIGNED_4,
		eh::TABLE_RELATIVE | eh::SIGNED_4,
	];
	const HEADER: usize = 12;
	const ENTRY: usize = 8;

	fn read(image: &Image, bytes: &[u8]) -> anyhow::Result<UnwindTable> {
		let e = Endianness::Little;
		let (segment, header) = image
			.segments
			.iter()
			.enumerate()
			.find(|it| it.1.p_type(e) == elf::PT_GNU_EH_FRAME)
			.context("the executable has no unwind table")?;
		let address = header.p_vaddr(e);
		let table = image.bytes_at(bytes, address, header.p_filesz(e))?;
		ensure!(
			table.len() >= Self::HEADER && table[..4] == Self::ENCODINGS,
			"an unwind table in encodings we don't write"
		);
		let frames = (address + 4).wrapping_add_signed(i64::from(read_i32(&table[4..])));
		let count = u32::from_le_bytes(table[8..12].try_into()?) as usize;
		let entries = table
			.get(Self::HEADER..Self::HEADER + count * Self::ENTRY)
			.context("the unwind table ends early")?
			.to_vec();
		Ok(UnwindTable {
			segment,
			address,
			frames,
			entries,
		})
	}

	fn len_with(&self, added: usize) -> usize {
		Self::HEADER + self.entries.len() + added * Self::ENTRY
	}

	/// The table as it is at `address`, with `added` frames given by the address of their
	/// code and their own. All of them are of code behind the program's.
	fn moved(&self, address: u64, mut added: Vec<(u64, u64)>) -> anyhow::Result<Vec<u8>> {
		added.sort_unstable();
		let mut table = Vec::with_capacity(self.len_with(added.len()));
		table.extend_from_slice(&Self::ENCODINGS);
		table.extend_from_slice(&relative(self.frames, address + 4)?.to_le_bytes());
		let count = self.entries.len() / Self::ENTRY + added.len();
		table.extend_from_slice(&u32::try_from(count)?.to_le_bytes());
		let shift = relative(self.address, address)?;
		for &field in self.entries.as_chunks().0 {
			let field = i32::from_le_bytes(field)
				.checked_add(shift)
				.context("the program is too large")?;
			table.extend_from_slice(&field.to_le_bytes());
		}
		for (code, frame) in added {
			table.extend_from_slice(&relative(code, address)?.to_le_bytes());
			table.extend_from_slice(&relative(frame, address)?.to_le_bytes());
		}
		Ok(table)
	}
}

impl LoadRelocations {
	const ENTRY: usize = size_of::<elf::Rela64<Endianness>>();

	fn read(image: &Image, bytes: &[u8]) -> anyhow::Result<Option<LoadRelocations>> {
		let e = Endianness::Little;
		let Some(dynamic) = image.segments_of(elf::PT_DYNAMIC).next() else {
			return Ok(None);
		};
		let start = dynamic.p_offset(e);
		let entries = bytes
			.get(start as usize..(start + dynamic.p_filesz(e)) as usize)
			.context("the file ends early")?;
		let (entries, _) = object::slice_from_bytes::<elf::Dyn64<Endianness>>(
			entries,
			entries.len() / size_of::<elf::Dyn64<Endianness>>(),
		)
		.map_err(|()| anyhow::anyhow!("a misaligned dynamic section"))?;
		let entry = |tag: elf::DynamicTag| {
			let at = entries.iter().position(|it| it.d_tag.get(e) == tag)?;
			let value_at = start + (at * size_of::<elf::Dyn64<Endianness>>()) as u64 + 8;
			Some((entries[at].d_val.get(e), value_at))
		};
		let (Some((address, address_at)), Some((size, size_at))) = (entry(elf::DT_RELA), entry(elf::DT_RELASZ)) else {
			return Ok(None);
		};
		let table = image.bytes_at(bytes, address, size)?.to_vec();
		let packed = entry(elf::DT_RELR).is_some();
		Ok(Some(LoadRelocations {
			table,
			address_at,
			size_at,
			packed,
		}))
	}

	fn len_with(&self, added: usize) -> usize {
		self.table.len() + added * Self::ENTRY
	}

	/// Makes the entries of `table` for the addresses that `statics` stored those for what
	/// they store now, which `restored` has by where. An address no longer stored has its
	/// entry fix up `spare` instead; the entries a new one needs are handed back.
	fn restore(
		table: &mut [u8],
		mut statics: Vec<Defined>,
		mut restored: FxHashMap<u64, u64>,
		spare: u64,
		relative: elf::RelocationType,
	) -> anyhow::Result<Vec<elf::Rela64<Endianness>>> {
		let e = Endianness::Little;
		if !statics.is_empty() {
			statics.sort_unstable_by_key(|it| it.address);
			let entries = object::slice_from_all_bytes_mut::<elf::Rela64<Endianness>>(table)
				.map_err(|()| anyhow::anyhow!("misaligned load-time relocations"))?;
			for entry in entries {
				let at = entry.r_offset.get(e);
				let before = statics.partition_point(|it| it.address <= at);
				let Some(old) = before.checked_sub(1).map(|it| statics[it]) else {
					continue;
				};
				if at >= old.address + old.size {
					continue;
				}
				ensure!(
					entry.r_info.get(e) == u64::from(relative.0),
					"a static that stored the address of an import"
				);
				match restored.remove(&at) {
					Some(value) => entry.r_addend.set(e, value as i64),
					None => {
						entry.r_offset.set(e, spare);
						entry.r_addend.set(e, 0);
					}
				}
			}
		}
		Ok(restored
			.into_iter()
			.map(|(at, value)| elf::Rela64 {
				r_offset: object::U64::new(e, at),
				r_info: object::U64::new(e, u64::from(relative.0)),
				r_addend: object::I64::new(e, value as i64),
			})
			.collect())
	}
}

/// How `.eh_frame` and `.eh_frame_hdr` say an address is written (`DW_EH_PE_*`).
mod eh {
	pub(super) const ABSOLUTE: u8 = 0x00;
	pub(super) const UNSIGNED_4: u8 = 0x03;
	pub(super) const SIGNED_4: u8 = 0x0b;
	/// From where the address is written.
	pub(super) const RELATIVE: u8 = 0x10;
	/// From the start of the search table.
	pub(super) const TABLE_RELATIVE: u8 = 0x30;
}

/// What the frames of `.eh_frame` have in common, which each refers to.
struct CommonEntry;

impl CommonEntry {
	/// How the frames of the entry at `at` write where their code starts.
	fn pointer_encoding(section: &[u8], at: usize) -> anyhow::Result<u8> {
		let mut rest = section.get(at + 8..).context("a frame of no common entry")?;
		let mut byte = || -> anyhow::Result<u8> {
			let (&first, others) = rest.split_first().context("a common entry that ends early")?;
			rest = others;
			Ok(first)
		};
		let version = byte()?;
		ensure!(version == 1 || version == 3, "a common entry of version {version}");
		let mut augmentation = Vec::new();
		loop {
			match byte()? {
				0 => break,
				letter => augmentation.push(letter),
			}
		}
		let mut leb = || -> anyhow::Result<()> {
			while byte()? & 0x80 != 0 {}
			Ok(())
		};
		// The alignment of code and of data, the register of the return address, and the
		// length of what the augmentation adds.
		for _ in 0..4 {
			leb()?;
		}
		ensure!(
			augmentation.first() == Some(&b'z'),
			"a common entry without augmentation"
		);
		for letter in &augmentation[1..] {
			match letter {
				b'R' => return byte(),
				b'L' => _ = byte()?,
				b'S' | b'B' => {}
				// The personality routine: an encoding and then an address written in it.
				b'P' => {
					let len = match byte()? & 0x0f {
						0x00 | 0x04 | 0x0c => 8,
						0x03 | 0x0b => 4,
						0x02 | 0x0a => 2,
						other => bail!("a personality routine encoded as {other:#x}"),
					};
					for _ in 0..len {
						byte()?;
					}
				}
				other => bail!("a common entry augmented with {:?}", *other as char),
			}
		}
		Ok(eh::ABSOLUTE)
	}
}

/// A patch object, and what of the executable it needs.
struct Patch<'a> {
	file: ElfFile64<'a, Endianness>,
	/// The sections that are loaded, by the segment they go to.
	sections: [Vec<SectionIndex>; 3],
	/// What each symbol a relocation refers to stands for.
	targets: FxHashMap<SymbolIndex, Target>,
	/// The symbols the code reaches through an address slot of ours, in the order of the
	/// slots.
	slots: Vec<SymbolIndex>,
	/// What the code calls directly and may not reach, in the order of their stubs: the
	/// imports, and where a call reaches only so far, what the executable defines.
	stubs: Vec<SymbolIndex>,
	/// How many addresses the data stores, each of which the loader has to fix up.
	stored: usize,
	frames: usize,
	/// The functions and statics it defines, with what the executable has under the name.
	replaced: Vec<Replaced<'a>>,
	/// The statics among them that go where the executable has them, by where the patch does.
	in_place: FxHashMap<SectionIndex, Vec<InPlace>>,
	/// The sections of thread-local data, which the executable's own stand in for.
	tls: FxHashSet<SectionIndex>,
	/// The relocations left as they are: those a rewrite of a thread-local access leaves nothing
	/// to fill in, and those of frames of code that is not loaded.
	consumed: FxHashSet<(SectionIndex, u64)>,
	/// Where the frames of code that is not loaded are, in their `.eh_frame` sections.
	unloaded_frames: FxHashSet<(SectionIndex, u64)>,
	/// The thread-locals the code reaches the offset of through a slot of ours, in the order of
	/// the slots.
	offset_slots: Vec<SymbolIndex>,
}

#[derive(Clone, Copy)]
enum Segment {
	Read = 0,
	Code = 1,
	Data = 2,
}

impl Segment {
	const ALL: [Segment; 3] = [Segment::Read, Segment::Code, Segment::Data];

	fn flags(self) -> elf::ProgramFlags {
		match self {
			Segment::Read => elf::PF_R,
			Segment::Code => elf::PF_R | elf::PF_X,
			Segment::Data => elf::PF_R | elf::PF_W,
		}
	}
}

#[derive(Clone, Copy)]
enum Target {
	/// At an offset in a section of the patch.
	Ours(SectionIndex, u64),
	/// A section of the patch, where what is meant is as far in as the relocation adds.
	Section(SectionIndex),
	/// At an address of the executable.
	Theirs(u64),
	/// In another library: the loader writes its address to the slot.
	Import(u64),
	/// This far into the executable's thread-local block.
	Tls(u64),
}

struct Replaced<'a> {
	name: &'a [u8],
	section: SectionIndex,
	offset: u64,
	size: u64,
	/// `None` for what the executable does not have.
	old: Option<Defined>,
}

/// A static of the patch that is written over the executable's.
#[derive(Clone, Copy)]
struct InPlace {
	/// Where its section has it.
	offset: u64,
	size: u64,
	old: Defined,
}

impl InPlace {
	fn holds(&self, offset: u64) -> bool {
		(self.offset..self.offset + self.size).contains(&offset)
	}
}

/// How a relocation of the patch gets its value.
enum Fixup {
	/// The address itself.
	Absolute,
	/// Where it is from the code: a distance, or the parts of one.
	Relative,
	/// Where a slot that holds the address is from the code.
	ThroughSlot,
	/// A general-dynamic access to a thread-local, rewritten to a local-exec one.
	TlsGeneral,
	/// A local-dynamic call for the module's block, rewritten to a read of the thread pointer.
	TlsLocal,
	/// How far a thread-local is from the thread pointer.
	FromThreadPointer,
	/// Where a slot that holds how far a thread-local is from the thread pointer is from the code.
	ThroughThreadPointerSlot,
}

impl Fixup {
	fn of(relocation: &object::Relocation, machine: Machine) -> anyhow::Result<(Fixup, Field)> {
		let RelocationFlags::Elf { r_type } = relocation.flags() else {
			bail!("a relocation that is not ELF's")
		};
		machine.fixup(r_type)
	}
}

impl<'a> Patch<'a> {
	const SLOT: usize = 8;
	/// What a table of the executable is given to grow into before what follows it moves.
	const ROOM: u64 = 1 << 20;

	fn read(bytes: &'a [u8], image: &Image, exe: &[u8]) -> anyhow::Result<Patch<'a>> {
		let file = ElfFile64::<Endianness>::parse(bytes)?;
		let mut patch = Patch {
			file,
			sections: Default::default(),
			targets: FxHashMap::default(),
			slots: Vec::new(),
			stubs: Vec::new(),
			stored: 0,
			frames: 0,
			replaced: Vec::new(),
			in_place: FxHashMap::default(),
			tls: FxHashSet::default(),
			consumed: FxHashSet::default(),
			unloaded_frames: FxHashSet::default(),
			offset_slots: Vec::new(),
		};
		for section in patch.file.sections() {
			let object::SectionFlags::Elf { sh_flags, .. } = section.flags() else {
				continue;
			};
			if !sh_flags.contains(elf::SHF_ALLOC) {
				continue;
			}
			if sh_flags.contains(elf::SHF_TLS) {
				ensure!(
					section.relocations().next().is_none(),
					"a thread-local whose initial value stores an address"
				);
				patch.tls.insert(section.index());
				continue;
			}
			let segment = if sh_flags.contains(elf::SHF_EXECINSTR) {
				Segment::Code
			} else if sh_flags.contains(elf::SHF_WRITE) {
				Segment::Data
			} else {
				Segment::Read
			};
			patch.sections[segment as usize].push(section.index());
			if section.name_bytes()? == b".eh_frame" {
				patch.frames += Self::frames_in(section.data()?, 0)?.len();
			}
		}
		let code: FxHashSet<SectionIndex> = patch.sections[Segment::Code as usize].iter().copied().collect();

		for symbol in patch.file.symbols() {
			if !symbol.is_definition() || symbol.is_local() {
				continue;
			}
			let name = symbol.name_bytes()?;
			let section = symbol.section_index().context("a symbol in no section")?;
			if patch.tls.contains(&section) {
				patch.thread_local(&symbol, image, exe)?;
				continue;
			}
			let old = match image.symbols.get(name) {
				None => None,
				Some(Named::One(old)) if old.kind == SymbolKind::Text && code.contains(&section) => {
					// A function whose code is the same, as most a patch of whole objects defines
					// are, stays where it is; only one that changed needs room for the jump.
					if patch.unchanged(&symbol, old, image, exe)? {
						continue;
					}
					ensure!(
						old.size >= image.machine.jump() as u64,
						"{} is too short to jump from",
						String::from_utf8_lossy(name)
					);
					Some(*old)
				}
				Some(Named::One(old)) if old.kind == SymbolKind::Data && !code.contains(&section) => {
					let new = InPlace {
						offset: symbol.address(),
						size: symbol.size(),
						old: *old,
					};
					patch
						.fits(&new, section, image)
						.with_context(|| format!("the static {} has another value", String::from_utf8_lossy(name)))?;
					patch.in_place.entry(section).or_default().push(new);
					Some(*old)
				}
				Some(_) => bail!(
					"the patch replaces {}, which is not one function or static",
					String::from_utf8_lossy(name)
				),
			};
			patch.replaced.push(Replaced {
				name,
				section,
				offset: symbol.address(),
				size: symbol.size(),
				old,
			});
		}
		let loaded = patch.load()?;
		for sections in &mut patch.sections {
			sections.retain(|it| loaded.contains(it));
		}
		// A rewritten thread-local access calls `__tls_get_addr` no more.
		for section in patch.file.sections().filter(|it| loaded.contains(&it.index())) {
			for (at, relocation) in section.relocations() {
				let call = match Fixup::of(&relocation, image.machine)?.0 {
					Fixup::TlsGeneral => at + 8,
					Fixup::TlsLocal => match section.data()?.get(at as usize + 4) {
						Some(0xe8) => at + 5,
						_ => at + 6,
					},
					_ => continue,
				};
				patch.consumed.insert((section.index(), call));
			}
		}
		let (mut slots, mut stubs, mut offsets) = (FxHashSet::default(), FxHashSet::default(), FxHashSet::default());
		for section in patch.file.sections().filter(|it| loaded.contains(&it.index())) {
			let code = code.contains(&section.index());
			for (at, relocation) in section.relocations() {
				if patch.consumed.contains(&(section.index(), at)) {
					continue;
				}
				let RelocationTarget::Symbol(index) = relocation.target() else {
					bail!("a relocation against no symbol")
				};
				let target = match patch.targets.get(&index) {
					Some(target) => *target,
					None => {
						let target = patch.target(index, image, &loaded, exe)?;
						patch.targets.insert(index, target);
						target
					}
				};
				let (fixup, field) = Fixup::of(&relocation, image.machine)?;
				let shown = || {
					let name = patch.file.symbol_by_index(index).and_then(|s| s.name_bytes());
					String::from_utf8_lossy(name.unwrap_or_default()).into_owned()
				};
				match (&fixup, target) {
					(Fixup::TlsGeneral | Fixup::TlsLocal | Fixup::FromThreadPointer, Target::Tls(_)) => {
						ensure!(code, "data that stores where a thread-local is");
						continue;
					}
					(Fixup::ThroughThreadPointerSlot, Target::Tls(_)) => {
						if offsets.insert(index) {
							patch.offset_slots.push(index);
						}
						continue;
					}
					(
						Fixup::TlsGeneral
						| Fixup::TlsLocal
						| Fixup::FromThreadPointer
						| Fixup::ThroughThreadPointerSlot,
						_,
					) => {
						bail!("a thread-local access to {}, which is not thread-local", shown())
					}
					(_, Target::Tls(_)) => bail!("{} is thread-local, and reached as if it were not", shown()),
					_ => {}
				}
				match ((fixup, field), target) {
					((Fixup::Absolute, _), Target::Import(_)) => {
						bail!("data that stores the address of an import")
					}
					((Fixup::Absolute, _), _) => patch.stored += 1,
					((Fixup::Relative, _), Target::Import(_))
					| ((Fixup::Relative, Field::Branch), Target::Theirs(_)) => {
						if stubs.insert(index) {
							patch.stubs.push(index);
						}
					}
					((Fixup::ThroughSlot, _), Target::Import(_)) => {}
					((Fixup::ThroughSlot, _), _) => {
						if slots.insert(index) {
							patch.slots.push(index);
						}
					}
					((Fixup::Relative, _), _) => {}
					_ => unreachable!("thread-local fixups are matched above"),
				}
			}
		}
		// What a debugger reads names the loaded code, which nothing else may. A thread-local is
		// only what the code reaches: one nothing loaded uses may be one the executable lacks.
		let named: Vec<SymbolIndex> = (patch.described())
			.flat_map(|section| section.relocations())
			.filter_map(|(_, relocation)| match relocation.target() {
				RelocationTarget::Symbol(index) => Some(index),
				_ => None,
			})
			.collect();
		for index in named {
			let section = patch.file.symbol_by_index(index)?.section_index();
			if section.is_some_and(|it| loaded.contains(&it)) && !patch.targets.contains_key(&index) {
				let target = patch.target(index, image, &loaded, exe)?;
				patch.targets.insert(index, target);
			}
		}

		Ok(patch)
	}

	/// Which sections the splice loads: those of what it redirects or overwrites, what they
	/// reach, and the unwind tables. The rest of the patch is code that nothing in this
	/// executable runs, which may use what the linker left out of it. The relocations of the
	/// frames of code that is not loaded are left as they are.
	fn load(&mut self) -> anyhow::Result<FxHashSet<SectionIndex>> {
		let candidates: FxHashSet<SectionIndex> = self.sections.iter().flatten().copied().collect();
		let mut loaded = FxHashSet::default();
		let mut work: Vec<SectionIndex> = (self.replaced.iter())
			.filter(|it| it.old.is_some())
			.map(|it| it.section)
			.collect();
		let reached = |section: &object::read::elf::ElfSection64<'_, '_, Endianness>, range: std::ops::Range<u64>| {
			let mut found = Vec::new();
			for (at, relocation) in section.relocations() {
				if !range.contains(&at) {
					continue;
				}
				if let RelocationTarget::Symbol(index) = relocation.target() {
					found.extend(self.file.symbol_by_index(index)?.section_index());
				}
			}
			anyhow::Ok(found)
		};
		// Each frame: its section, where it is, and the section of the code it describes. The
		// common entries name what every frame needs, so they are always loaded.
		let mut frames = Vec::new();
		for section in self.file.sections() {
			if !candidates.contains(&section.index()) || section.name_bytes()? != b".eh_frame" {
				continue;
			}
			loaded.insert(section.index());
			for (start, end, frame) in Self::records_in(section.data()?)? {
				if !frame {
					work.extend(reached(&section, start..end)?);
					continue;
				}
				// A frame says where its code begins right behind how far back its common entry is.
				let begins = reached(&section, start + 8..start + 9)?;
				let &[describes] = &begins[..] else {
					bail!("a frame that describes no code of the patch")
				};
				frames.push((section.index(), start..end, describes));
			}
		}
		let mut described = vec![false; frames.len()];
		loop {
			while let Some(index) = work.pop() {
				if candidates.contains(&index) && loaded.insert(index) {
					work.extend(reached(&self.file.section_by_index(index)?, 0..u64::MAX)?);
				}
			}
			for (at, (section, range, describes)) in frames.iter().enumerate() {
				if !described[at] && loaded.contains(describes) {
					described[at] = true;
					work.extend(reached(&self.file.section_by_index(*section)?, range.clone())?);
				}
			}
			if work.is_empty() {
				break;
			}
		}
		for ((section, range, _), described) in frames.into_iter().zip(described) {
			if described {
				continue;
			}
			self.unloaded_frames.insert((section, range.start));
			for (at, _) in self.file.section_by_index(section)?.relocations() {
				if range.contains(&at) {
					self.consumed.insert((section, at));
				}
			}
		}
		Ok(loaded)
	}

	/// Whether a function of the patch is byte for byte the executable's, with nothing in it for
	/// the splice to fill in.
	fn unchanged(
		&self,
		symbol: &object::read::elf::ElfSymbol64<'a, '_, Endianness>,
		old: &Defined,
		image: &Image,
		exe: &[u8],
	) -> anyhow::Result<bool> {
		let (start, size) = (symbol.address(), symbol.size());
		if size != old.size {
			return Ok(false);
		}
		let section = self
			.file
			.section_by_index(symbol.section_index().context("in no section")?)?;
		if section.relocations().any(|(at, _)| (start..start + size).contains(&at)) {
			return Ok(false);
		}
		let new = section
			.data()?
			.get(start as usize..(start + size) as usize)
			.context("a function past its section")?;
		Ok(image.bytes_at(exe, old.address, size)? == new)
	}

	/// Check that a thread-local the patch defines is one the executable has, with the same size
	/// and initial value, and say where the executable's block has it.
	fn thread_local(
		&self,
		symbol: &object::read::elf::ElfSymbol64<'a, '_, Endianness>,
		image: &Image,
		exe: &[u8],
	) -> anyhow::Result<u64> {
		let name = symbol.name_bytes()?;
		let shown = || String::from_utf8_lossy(name);
		ensure!(
			symbol.kind() != SymbolKind::Section,
			"a thread-local reached through its section"
		);
		let segment = image
			.tls
			.as_ref()
			.context("thread-local data, where the executable has none")?;
		let old = match image.symbols.get(name) {
			Some(Named::One(old)) if old.kind == SymbolKind::Tls => *old,
			Some(Named::Many) => bail!("{} names several thread-locals in the executable", shown()),
			_ => bail!("the thread-local {} is not in the executable", shown()),
		};
		ensure!(old.size == symbol.size(), "the thread-local {} changed size", shown());
		let section = self
			.file
			.section_by_index(symbol.section_index().context("in no section")?)?;
		let new = match section.data()? {
			// `.tbss` has no bytes in the file: it starts as zeros.
			[] => vec![0; symbol.size() as usize],
			data => data
				.get(symbol.address() as usize..(symbol.address() + symbol.size()) as usize)
				.context("a thread-local past its section")?
				.to_vec(),
		};
		ensure!(
			segment.initial(exe, old.address, old.size)? == new,
			"the thread-local {} starts with another value",
			shown()
		);
		Ok(old.address)
	}

	/// Whether a static can go where the executable has the one it replaces: what refers to
	/// it there is not looked for.
	fn fits(&self, new: &InPlace, section: SectionIndex, image: &Image) -> anyhow::Result<()> {
		let e = Endianness::Little;
		let old = &new.old;
		ensure!(
			new.size <= old.size,
			"that is larger: {} bytes after {}",
			new.size,
			old.size
		);
		let section = self.file.section_by_index(section)?;
		// What a type is aligned to divides its size, and where its section has it.
		let align = (new.offset | new.size | section.align().max(1)).isolate_lowest_one();
		ensure!(old.address.is_multiple_of(align), "that may be aligned to {align}");
		let segment = image
			.segments_of(elf::PT_LOAD)
			.find(|it| {
				let start = it.p_vaddr(e);
				start <= old.address && old.address + new.size <= start + it.p_filesz(e)
			})
			.context("that the file has no bytes for")?;
		let object::SectionFlags::Elf { sh_flags, .. } = section.flags() else {
			bail!("no flags")
		};
		ensure!(
			!sh_flags.contains(elf::SHF_WRITE) || segment.p_flags(e).contains(elf::PF_W),
			"that is written to, where the old one is not"
		);
		Ok(())
	}

	fn target(
		&self,
		index: SymbolIndex,
		image: &Image,
		loaded: &FxHashSet<SectionIndex>,
		exe: &[u8],
	) -> anyhow::Result<Target> {
		let symbol = self.file.symbol_by_index(index)?;
		if symbol.section_index().is_some_and(|it| self.tls.contains(&it)) {
			return Ok(Target::Tls(self.thread_local(&symbol, image, exe)?));
		}
		if let Some(section) = symbol.section_index() {
			ensure!(loaded.contains(&section), "a reference to a section that is not loaded");
			return Ok(match symbol.kind() {
				SymbolKind::Section => Target::Section(section),
				_ => Target::Ours(section, symbol.address()),
			});
		}
		let name = symbol.name_bytes()?;
		let shown = || String::from_utf8_lossy(name);
		ensure!(symbol.is_undefined(), "{} is neither defined nor undefined", shown());
		match image.symbols.get(name) {
			Some(Named::One(Defined {
				kind: SymbolKind::Tls,
				address,
				..
			})) => Ok(Target::Tls(*address)),
			Some(Named::One(defined)) => Ok(Target::Theirs(defined.address)),
			Some(Named::Many) => bail!("{} names several things in the executable", shown()),
			None => match image.imports.get(name) {
				Some(slot) => Ok(Target::Import(*slot)),
				None => bail!("{} is not in the executable", shown()),
			},
		}
	}

	/// The frames in an `.eh_frame` section loaded at `address`: where the code of each
	/// starts, and where the frame is.
	fn frames_in(section: &[u8], address: u64) -> anyhow::Result<Vec<(u64, u64)>> {
		let early = "an unwind table that ends early";
		let mut found = Vec::new();
		for (at, _, frame) in Self::records_in(section)? {
			if !frame {
				continue;
			}
			let at = at as usize;
			let back = u32::from_le_bytes(section[at + 4..at + 8].try_into()?) as usize;
			let common = (at + 4).checked_sub(back).context("a frame of no common entry")?;
			let start = at + 8;
			let field = section.get(start..start + 8).context(early)?;
			let begins = match CommonEntry::pointer_encoding(section, common)? {
				eh::ABSOLUTE => u64::from_le_bytes(field.try_into()?),
				encoding if encoding == eh::RELATIVE | eh::SIGNED_4 => {
					let distance = i32::from_le_bytes(field[..4].try_into()?);
					(address + start as u64).wrapping_add_signed(i64::from(distance))
				}
				other => bail!("frames whose addresses are encoded as {other:#x}"),
			};
			found.push((begins, address + at as u64));
		}
		Ok(found)
	}

	/// The records of an `.eh_frame` section: where each starts and ends, and whether it is a
	/// frame rather than the common entry frames refer to.
	fn records_in(section: &[u8]) -> anyhow::Result<Vec<(u64, u64, bool)>> {
		let early = "an unwind table that ends early";
		let u32_at = |at: usize| -> anyhow::Result<u32> {
			let bytes = section.get(at..at + 4).context(early)?;
			Ok(u32::from_le_bytes(bytes.try_into()?))
		};
		let mut found = Vec::new();
		let mut at = 0;
		while at < section.len() {
			let len = u32_at(at)? as usize;
			if len == 0 {
				break;
			}
			ensure!(len != u32::MAX as usize, "an unwind table in the 64-bit format");
			// A frame says how far back its common entry is; a common entry says zero.
			let frame = u32_at(at + 4)? != 0;
			found.push((at as u64, (at + 4 + len) as u64, frame));
			at += 4 + len;
		}
		Ok(found)
	}

	/// Lays the patch out behind the executable and gives everything in it its address.
	fn place(&self, image: &Image) -> anyhow::Result<Addition> {
		let e = Endianness::Little;
		let page = image.page();
		let machine = image.machine;
		let (stub_len, stub_align) = machine.stub();
		let (offset, base) = image.behind(image.len.next_multiple_of(page), image.end().next_multiple_of(page));
		let relocations = image.relocations.as_ref().filter(|_| image.pie);
		ensure!(
			!image.pie || relocations.is_some(),
			"an executable the loader fixes nothing in"
		);
		let fixed_up = if image.pie { self.stored + self.slots.len() } else { 0 };

		// Where everything goes, as offsets from `base`.
		let mut end = 0u64;
		let mut reserve = |len: usize, align: u64| {
			let start = end.next_multiple_of(align);
			end = start + len as u64;
			start
		};
		let mut placed = FxHashMap::default();
		let mut extents = [(0, 0); 3];
		let headers_len =
			(image.segments.len() + Segment::ALL.len() + 1) * size_of::<elf::ProgramHeader64<Endianness>>();
		let (mut unwind_at, mut relocations_at) = (0, 0);
		let (mut stubs_at, mut slots_at, mut spare_at, mut offsets_at) = (0, 0, 0, 0);
		for segment in Segment::ALL {
			let start = reserve(0, page);
			// The two tables of the executable first, each with room behind it, so that
			// they are where the last splice has them whatever the patch is.
			if let Segment::Read = segment {
				unwind_at = reserve(image.unwind.len_with(self.frames), 4);
				relocations_at = reserve(relocations.map_or(0, |it| it.len_with(fixed_up)), Self::ROOM);
				reserve(0, Self::ROOM);
			}
			for &index in &self.sections[segment as usize] {
				let section = self.file.section_by_index(index)?;
				placed.insert(index, reserve(section.size() as usize, section.align().max(1)));
			}
			match segment {
				Segment::Read => {}
				Segment::Code => stubs_at = reserve(self.stubs.len() * stub_len, stub_align),
				Segment::Data => {
					slots_at = reserve(self.slots.len() * Self::SLOT, 8);
					spare_at = reserve(if self.in_place.is_empty() { 0 } else { Self::SLOT }, 8);
					offsets_at = reserve(self.offset_slots.len() * Self::SLOT, 8);
				}
			}
			extents[segment as usize] = (start, reserve(0, 1));
		}
		// The headers go where their place in memory is their place in the file, further
		// by what the first segment is: past the other three in both.
		let first = image.segments_of(elf::PT_LOAD).next().context("nothing is loaded")?;
		let ahead = first.p_vaddr(e).checked_sub(first.p_offset(e));
		let ahead = ahead
			.filter(|it| it.is_multiple_of(page))
			.context("a first segment loaded before where the file has it")?;
		let headers_at = (offset + end)
			.max((base + end).saturating_sub(ahead))
			.next_multiple_of(page)
			- offset;
		let headers_address = offset + headers_at + ahead;
		let mut appended = vec![0u8; end as usize];

		// A static written in place is where the executable has it: its section is added
		// as a whole, with a copy of it that nothing may use. Code says how far its field is
		// from what it means in what it adds, so a section alone does not tell which static.
		let address = |target: Target, added: i64, exact: bool| -> anyhow::Result<u64> {
			let (section, at) = match target {
				Target::Ours(section, at) => (section, at),
				Target::Section(section) => (section, 0),
				Target::Theirs(address) => return Ok(address.wrapping_add_signed(added)),
				Target::Import(slot) => return Ok(slot.wrapping_add_signed(added)),
				// What a debugger reads of a thread-local is how far into the module's block it is.
				Target::Tls(at) => return Ok(at.wrapping_add_signed(added)),
			};
			let in_place = self.in_place.get(&section).map_or(&[][..], |it| it);
			let found = match target {
				Target::Section(_) if exact => in_place
					.iter()
					.find(|it| it.holds(added as u64))
					.map(|it| (it, added as u64)),
				Target::Section(_) => {
					let near = |it: &InPlace| (it.offset as i64 - 8..(it.offset + it.size) as i64).contains(&added);
					ensure!(
						!in_place.iter().any(near),
						"code that refers to a static through its section"
					);
					None
				}
				_ => in_place.iter().find(|it| it.holds(at)).map(|it| (it, at)),
			};
			Ok(match (found, target) {
				(Some((it, at)), Target::Section(_)) => it.old.address + (at - it.offset),
				(Some((it, at)), _) => (it.old.address + (at - it.offset)).wrapping_add_signed(added),
				(None, _) => (base + placed[&section] + at).wrapping_add_signed(added),
			})
		};
		let slot_of: FxHashMap<SymbolIndex, u64> = (self.slots.iter().copied())
			.zip((0..).map(|at| base + slots_at + at * Self::SLOT as u64))
			.collect();
		let stub_of: FxHashMap<SymbolIndex, u64> = (self.stubs.iter().copied())
			.zip((0..).map(|at| base + stubs_at + at * stub_len as u64))
			.collect();
		let offset_slot_of: FxHashMap<SymbolIndex, u64> = (self.offset_slots.iter().copied())
			.zip((0..).map(|at| base + offsets_at + at * Self::SLOT as u64))
			.collect();
		let offset_of_tls = |at: u64| -> anyhow::Result<u64> {
			let segment = image
				.tls
				.as_ref()
				.context("a thread-local, where the executable has none")?;
			Ok(segment.thread_pointer_offset(at))
		};

		// The addresses stored in data, which the loader moves with the program.
		let mut fixed = Vec::with_capacity(fixed_up);
		let mut store = |appended: &mut [u8], at: u64, value: u64| {
			appended[(at - base) as usize..][..8].copy_from_slice(&value.to_le_bytes());
			if image.pie {
				fixed.push(elf::Rela64 {
					r_offset: object::U64::new(e, at),
					r_info: object::U64::new(e, u64::from(machine.relative().0)),
					r_addend: object::I64::new(e, value as i64),
				});
			}
		};

		let mut overwritten = Vec::new();
		// The addresses the statics written in place store, by where.
		let mut restored = FxHashMap::default();
		let mut frames = Vec::with_capacity(self.frames);
		for section in self.file.sections() {
			let Some(&start) = placed.get(&section.index()) else {
				continue;
			};
			let data = section.data()?;
			appended[start as usize..][..data.len()].copy_from_slice(data);
			let in_place = self.in_place.get(&section.index()).map_or(&[][..], |it| it);
			let code = self.sections[Segment::Code as usize].contains(&section.index());
			let mut values: Vec<Vec<u8>> = in_place
				.iter()
				.map(
					|it| match data.get(it.offset as usize..(it.offset + it.size) as usize) {
						Some(value) => value.to_vec(),
						None => vec![0; it.size as usize],
					},
				)
				.collect();
			for (at, relocation) in section.relocations() {
				if self.consumed.contains(&(section.index(), at)) {
					continue;
				}
				let RelocationTarget::Symbol(index) = relocation.target() else {
					continue;
				};
				let target = self.targets[&index];
				if let Some(which) = in_place.iter().position(|it| it.holds(at)) {
					let within = (at - in_place[which].offset) as usize;
					let (Fixup::Absolute, _) = Fixup::of(&relocation, machine)? else {
						bail!("a static that stores a distance")
					};
					let value = address(target, relocation.addend(), true)?;
					let field = values[which].get_mut(within..within + 8);
					field
						.context("an address past its static")?
						.copy_from_slice(&value.to_le_bytes());
					restored.insert(in_place[which].old.address + within as u64, value);
					continue;
				}
				let place = base + start + at;
				let (fixup, field) = Fixup::of(&relocation, machine)?;
				let code_of = |appended: &mut [u8]| {
					let start = start as usize;
					appended[start..start + data.len()].to_vec()
				};
				let to = match (fixup, target) {
					(Fixup::TlsGeneral, Target::Tls(at_tls)) => {
						// The relocation counts from the field's end; the rewrite's offset does not.
						let offset = offset_of_tls(at_tls)?.wrapping_add_signed(relocation.addend() + 4);
						let mut bytes = code_of(&mut appended);
						tls::general(&mut bytes, at as usize, offset)?;
						appended[start as usize..][..data.len()].copy_from_slice(&bytes);
						continue;
					}
					(Fixup::TlsLocal, Target::Tls(_)) => {
						let mut bytes = code_of(&mut appended);
						tls::local(&mut bytes, at as usize)?;
						appended[start as usize..][..data.len()].copy_from_slice(&bytes);
						continue;
					}
					(Fixup::FromThreadPointer, Target::Tls(at_tls)) => {
						offset_of_tls(at_tls)?.wrapping_add_signed(relocation.addend())
					}
					(Fixup::ThroughThreadPointerSlot, Target::Tls(_)) => {
						offset_slot_of[&index].wrapping_add_signed(relocation.addend())
					}
					(
						Fixup::TlsGeneral
						| Fixup::TlsLocal
						| Fixup::FromThreadPointer
						| Fixup::ThroughThreadPointerSlot,
						_,
					)
					| (_, Target::Tls(_)) => bail!("a thread-local reached as if it were not"),
					(Fixup::Absolute, _) => {
						let value = address(target, relocation.addend(), true)?;
						store(&mut appended, place, value);
						continue;
					}
					(Fixup::Relative, Target::Import(_)) => stub_of[&index].wrapping_add_signed(relocation.addend()),
					(Fixup::Relative, _) | (Fixup::ThroughSlot, Target::Import(_)) => {
						let to = address(target, relocation.addend(), !code)?;
						match stub_of.get(&index) {
							Some(&stub) if field == Field::Branch && !machine.reaches(to, place) => {
								ensure!(relocation.addend() == 0, "a far branch into a function");
								stub
							}
							_ => to,
						}
					}
					(Fixup::ThroughSlot, _) => slot_of[&index].wrapping_add_signed(relocation.addend()),
				};
				let bytes = appended[(place - base) as usize..].get_mut(..field.len());
				field.fill(bytes.context("a relocation past its section")?, to, place)?;
			}
			if section.name_bytes()? == b".eh_frame" {
				let relocated = &appended[start as usize..][..data.len()];
				let unloaded = |at: u64| self.unloaded_frames.contains(&(section.index(), at - base - start));
				frames.extend(
					Self::frames_in(relocated, base + start)?
						.into_iter()
						.filter(|(_, at)| !unloaded(*at)),
				);
			}
			for (new, value) in in_place.iter().zip(values) {
				overwritten.push((image.offset_of(new.old.address)?, value));
			}
		}
		for (&index, &slot) in &slot_of {
			store(&mut appended, slot, address(self.targets[&index], 0, true)?);
		}
		// How far a thread-local is from the thread pointer is the same wherever the program is.
		for (&index, &slot) in &offset_slot_of {
			let Target::Tls(at) = self.targets[&index] else {
				unreachable!("only thread-locals have offset slots")
			};
			appended[(slot - base) as usize..][..8].copy_from_slice(&offset_of_tls(at)?.to_le_bytes());
		}
		for (&index, &stub) in &stub_of {
			let code = match self.targets[&index] {
				Target::Import(slot) => machine.stub_through(slot, stub)?,
				Target::Theirs(address) => machine.far_jump(address, stub)?,
				Target::Ours(..) | Target::Section(_) | Target::Tls(_) => continue,
			};
			appended[(stub - base) as usize..][..stub_len].copy_from_slice(&code);
		}

		let mut redirected = 0;
		for replaced in &self.replaced {
			let Some(old) = replaced.old.filter(|it| it.kind == SymbolKind::Text) else {
				continue;
			};
			let new = base + placed[&replaced.section] + replaced.offset;
			let jump = machine
				.redirect(new, old.address, old.size)
				.with_context(|| format!("{} cannot be jumped from", String::from_utf8_lossy(replaced.name)))?;
			overwritten.push((image.offset_of(old.address)?, jump));
			// Its symbol names the new code, for whoever reads a backtrace.
			let named = [new.to_le_bytes(), replaced.size.to_le_bytes()].concat();
			overwritten.push((old.entry + offset_of!(elf::Sym64<Endianness>, st_value) as u64, named));
			redirected += 1;
		}

		let unwind = image.unwind.moved(base + unwind_at, frames)?;
		appended[unwind_at as usize..][..unwind.len()].copy_from_slice(&unwind);
		if let Some(relocations) = relocations {
			let table = &mut appended[relocations_at as usize..];
			let old = relocations.table.len();
			table[..old].copy_from_slice(&relocations.table);
			ensure!(
				self.in_place.is_empty() || !relocations.packed,
				"a static with another value, where addresses are fixed up from a packed table"
			);
			let statics = self.in_place.values().flatten().map(|it| it.old).collect();
			let spare = base + spare_at;
			let relative = image.machine.relative();
			fixed.extend(LoadRelocations::restore(
				&mut table[..old],
				statics,
				restored,
				spare,
				relative,
			)?);
			let added = object::bytes_of_slice(&fixed);
			table[old..][..added.len()].copy_from_slice(added);
			let len = (old + added.len()) as u64;
			overwritten.push((relocations.address_at, (base + relocations_at).to_le_bytes().to_vec()));
			overwritten.push((relocations.size_at, len.to_le_bytes().to_vec()));
		}

		// The program headers, with the ones that moved pointing here and the new segments.
		let mut segments = image.segments.clone();
		let point_to = |header: &mut elf::ProgramHeader64<Endianness>, at: u64, address: u64, len: u64| {
			header.p_offset.set(e, offset + at);
			header.p_vaddr.set(e, address);
			header.p_paddr.set(e, address);
			header.p_filesz.set(e, len);
			header.p_memsz.set(e, len);
		};
		let point =
			|header: &mut elf::ProgramHeader64<Endianness>, at: u64, len: u64| point_to(header, at, base + at, len);
		point(&mut segments[image.unwind.segment], unwind_at, unwind.len() as u64);
		if let Some(header) = segments.iter_mut().find(|it| it.p_type(e) == elf::PT_PHDR) {
			point_to(header, headers_at, headers_address, headers_len as u64);
		}
		let loaded = |flags: elf::ProgramFlags| elf::ProgramHeader64::<Endianness> {
			p_type: object::U32::new(e, elf::PT_LOAD),
			p_flags: object::U32::new(e, flags),
			p_offset: object::U64::new(e, 0),
			p_vaddr: object::U64::new(e, 0),
			p_paddr: object::U64::new(e, 0),
			p_filesz: object::U64::new(e, 0),
			p_memsz: object::U64::new(e, 0),
			p_align: object::U64::new(e, page),
		};
		for segment in Segment::ALL {
			let (start, end) = extents[segment as usize];
			let mut header = loaded(segment.flags());
			point(&mut header, start, end - start);
			segments.push(header);
		}
		let mut header = loaded(elf::PF_R);
		point_to(&mut header, headers_at, headers_address, headers_len as u64);
		segments.push(header);
		let headers = object::bytes_of_slice(&segments).to_vec();
		let headers_offset = offset + headers_at;
		let described = self.describe(
			&image.described,
			machine,
			headers_offset + headers.len() as u64,
			|target, added| address(target, added, false),
		)?;
		let mut header = image.header;
		if let Some((at, count)) = described.headers {
			header.e_shoff.set(e, at);
			header.e_shnum.set(e, count);
		}
		header.e_phoff.set(e, offset + headers_at);
		header.e_phnum.set(e, u16::try_from(segments.len())?);
		overwritten.push((0, object::bytes_of(&header).to_vec()));

		Ok(Addition {
			offset,
			appended,
			headers_offset,
			headers,
			overwritten,
			redirected,
			described,
		})
	}
}

/// What a splice writes.
struct Addition {
	/// Where in the file `appended` goes: behind what the linker wrote.
	offset: u64,
	appended: Vec<u8>,
	/// The program headers, which may be far behind the rest: nothing is written between.
	headers_offset: u64,
	headers: Vec<u8>,
	/// What changes of the file the linker wrote, by where it is.
	overwritten: Vec<(u64, Vec<u8>)>,
	redirected: usize,
	/// What a debugger reads of it, behind the headers.
	described: debug::Tail,
}

fn read_i32(bytes: &[u8]) -> i32 {
	i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

/// The distance from `from` to `to`, where the code has four bytes for it.
fn relative(to: u64, from: u64) -> anyhow::Result<i32> {
	i32::try_from(to.wrapping_sub(from) as i64).context("the program is too large")
}

#[cfg(test)]
mod test;
