//! What a debugger reads of a spliced executable: the lines of the patch's code.
//!
//! Grow each DWARF section by its patch contribution. Reuse the old sections' file space
//! while reading from the immutable original. The section headers and any sections that
//! don't fit follow the new program headers. Section-relative references stay valid.
//!
//! What the executable says of the functions the patch replaces stays: it is true of their
//! old code, which is still there behind the jump.
//!
//! Lifted from rustd's `crates/rustd/src/splice/debug.rs` at the same commit and under the same
//! license as [`super`], changed for `object` 0.41 and to resolve thread-local offsets.

use anyhow::{Context, bail, ensure};
use object::{
	Endianness, Object, ObjectSection, ObjectSymbol, RelocationFlags, RelocationTarget, SectionIndex, SymbolKind, elf,
	read::elf::{ElfFile64, FileHeader, SectionHeader},
};
use rustc_hash::FxHashMap;

use super::{Machine, Patch, Target};

/// The section headers of an executable, and the sections among them a debugger reads.
pub(super) struct Described {
	headers: Vec<elf::SectionHeader64<Endianness>>,
	sections: FxHashMap<Box<[u8]>, usize>,
	/// Which of the headers is of the section their names are in.
	names: usize,
}

/// A run copied between the original and staged files, reversed on undo.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Moved {
	pub(super) from: u64,
	pub(super) len: u64,
	pub(super) to: u64,
}

/// What a splice writes behind everything else for a debugger.
#[derive(Default)]
pub(super) struct Tail {
	pub(super) moved: Vec<Moved>,
	pub(super) written: Vec<(u64, Vec<u8>)>,
	/// Where the section headers are and how many, when they are among what is written.
	pub(super) headers: Option<(u64, u16)>,
}

impl Described {
	pub(super) fn read(file: &ElfFile64<'_, Endianness>) -> anyhow::Result<Described> {
		let endian = file.endian();
		let headers = file.elf_header().section_headers(endian, file.data())?.to_vec();
		let mut sections = FxHashMap::default();
		for section in file.sections() {
			let name = section.name_bytes()?;
			if is_debug(name) {
				sections.insert(name.into(), section.index().0);
			}
		}
		let names = file.elf_header().shstrndx(endian, file.data())? as usize;
		ensure!(names < headers.len(), "the names of the sections are in none of them");
		Ok(Described {
			headers,
			sections,
			names,
		})
	}

	fn says_lines(&self) -> bool {
		self.sections.contains_key(&b".debug_info"[..])
	}
}

fn is_debug(name: &[u8]) -> bool {
	name.starts_with(b".debug_")
}

impl Machine {
	/// How many bytes the place in a section a debugger reads takes, which a relocation of
	/// the type fills in.
	fn described(self, r_type: elf::RelocationType) -> anyhow::Result<usize> {
		Ok(match (self, r_type) {
			(Machine::X86_64, elf::R_X86_64_64) | (Machine::Aarch64, elf::R_AARCH64_ABS64) => 8,
			(Machine::X86_64, elf::R_X86_64_32) | (Machine::Aarch64, elf::R_AARCH64_ABS32) => 4,
			// Where a thread-local is in the module's block, which the splice keeps as it is.
			(Machine::X86_64, elf::R_X86_64_DTPOFF32) => 4,
			(Machine::X86_64, elf::R_X86_64_DTPOFF64) => 8,
			(_, other) => bail!("a relocation of type {other} in what a debugger reads"),
		})
	}
}

impl Patch<'_> {
	/// The sections of the patch a debugger reads.
	pub(super) fn described(&self) -> impl Iterator<Item = object::read::elf::ElfSection64<'_, '_, Endianness>> {
		self.file
			.sections()
			.filter(|it| it.size() != 0 && it.name_bytes().is_ok_and(is_debug))
	}

	/// What goes from `offset` of the file on so that a debugger finds the lines of the
	/// patch's code, whose addresses `address` gives. Nothing, for an executable that
	/// tells a debugger nothing.
	pub(super) fn describe(
		&self,
		described: &Described,
		machine: Machine,
		offset: u64,
		address: impl Fn(Target, i64) -> anyhow::Result<u64>,
	) -> anyhow::Result<Tail> {
		let e = Endianness::Little;
		let mut tail = Tail::default();
		if !described.says_lines() || self.described().next().is_none() {
			return Ok(tail);
		}
		let mut headers = described.headers.clone();
		let mut sections = described.sections.clone();
		let mut names = Vec::new();
		let named = headers[described.names].sh_size(e);
		// A debug section may be allocated (.debug_gdb_scripts), in which case its
		// original bytes must stay put. Combine adjacent non-loaded sections so a
		// large section can grow into its neighbour. Pack largest first to spill the
		// smallest sections and leave the largest in place when possible.
		let mut parts = Vec::new();
		let mut free = Vec::<std::ops::Range<u64>>::new();
		let mut theirs = FxHashMap::<SectionIndex, u64>::default();
		for section in self.described() {
			let name = section.name_bytes()?;
			let shown = String::from_utf8_lossy(name);
			let index = *sections.entry(name.into()).or_insert_with(|| {
				let at = named + names.len() as u64;
				names.extend_from_slice(name);
				names.push(0);
				headers.push(empty(section.elf_section_header(), at as u32));
				headers.len() - 1
			});
			let header = &headers[index];
			ensure!(
				!header.sh_flags(e).contains(elf::SHF_COMPRESSED),
				"the executable's {shown} is compressed"
			);
			ensure!(
				!parts.iter().any(|(i, _, _)| *i == index),
				"duplicate patch section {shown}"
			);
			theirs.insert(section.index(), header.sh_size(e));
			let start = header.sh_offset(e);
			let len = header.sh_size(e);
			if len != 0 && !header.sh_flags(e).contains(elf::SHF_ALLOC) && header.sh_type(e) != elf::SHT_NOBITS {
				free.push(start..start + len);
			}
			parts.push((index, section, len));
		}
		free.sort_by_key(|r| r.start);
		ensure!(
			free.windows(2).all(|w| w[0].end <= w[1].start),
			"overlapping debug sections"
		);
		free.dedup_by(|next, prev| {
			if prev.end != next.start {
				return false;
			}
			prev.end = next.end;
			true
		});
		parts.sort_by_key(|(_, section, len)| std::cmp::Reverse(len + section.size()));
		let mut end = offset;
		for (index, section, len) in parts {
			let mut data = section.data()?.to_vec();
			for (at, relocation) in section.relocations() {
				let RelocationFlags::Elf { r_type } = relocation.flags() else {
					bail!("a relocation that is not ELF's")
				};
				let RelocationTarget::Symbol(index) = relocation.target() else {
					bail!("a relocation against no symbol")
				};
				let symbol = self.file.symbol_by_index(index)?;
				let within = symbol.section_index().and_then(|it| theirs.get(&it));
				let value = match within {
					Some(len) if symbol.kind() == SymbolKind::Section => len.wrapping_add_signed(relocation.addend()),
					Some(_) => bail!("a symbol in what a debugger reads"),
					None => match self.targets.get(&index) {
						Some(target) => address(*target, relocation.addend())?,
						// Code the splice leaves out is where lld puts what it leaves out: at 0, or
						// at 1 where 0 would end a list of ranges.
						None if matches!(section.name_bytes()?, b".debug_ranges" | b".debug_loc") => 1,
						None => 0,
					},
				};
				let len = machine.described(r_type)?;
				let field = data.get_mut(at as usize..at as usize + len);
				let field = field.context("a relocation past its section")?;
				if len == 4 {
					let value = u32::try_from(value).context("more than a debugger is told of")?;
					field.copy_from_slice(&value.to_le_bytes());
				} else {
					field.copy_from_slice(&value.to_le_bytes());
				}
			}
			let header = &mut headers[index];
			let from = header.sh_offset(e);
			let size = len + data.len() as u64;
			let align = header.sh_addralign(e).max(1);
			let to = if let Some(range) = free.iter_mut().find(|r| r.start <= from && from + size <= r.end) {
				let before = range.start..from;
				range.start = from + size;
				free.push(before);
				from
			} else if let Some(range) = free
				.iter_mut()
				.find(|r| r.start.next_multiple_of(align) + size <= r.end)
			{
				let to = range.start.next_multiple_of(align);
				range.start = to + size;
				to
			} else {
				let to = end.next_multiple_of(align);
				end = to + size;
				to
			};
			if len != 0 && from != to {
				tail.moved.push(Moved { from, len, to });
			}
			header.sh_offset.set(e, to);
			header.sh_size.set(e, size);
			tail.written.push((to + len, data));
		}
		if !names.is_empty() {
			let header = &mut headers[described.names];
			tail.moved.push(Moved {
				from: header.sh_offset(e),
				len: named,
				to: end,
			});
			header.sh_offset.set(e, end);
			header.sh_size.set(e, named + names.len() as u64);
			tail.written.push((end + named, names));
			end += header.sh_size(e);
		}
		let end = end.next_multiple_of(8);
		let count = u16::try_from(headers.len()).ok().filter(|&it| it < elf::SHN_LORESERVE);
		let count = count.context("more sections than the file's header counts")?;
		tail.written.push((end, object::bytes_of_slice(&headers).to_vec()));
		tail.headers = Some((end, count));
		Ok(tail)
	}
}

/// The header of a section the executable has none of yet, like the patch's and with nothing
/// in it, named by what is `name` into the names of the sections.
fn empty(like: &elf::SectionHeader64<Endianness>, name: u32) -> elf::SectionHeader64<Endianness> {
	let e = Endianness::Little;
	elf::SectionHeader64 {
		sh_name: object::U32::new(e, name),
		sh_type: like.sh_type,
		sh_flags: like.sh_flags,
		sh_addr: object::U64::new(e, 0),
		sh_offset: object::U64::new(e, 0),
		sh_size: object::U64::new(e, 0),
		sh_link: object::U32::new(e, 0),
		sh_info: object::U32::new(e, 0),
		sh_addralign: object::U64::new(e, 1),
		sh_entsize: like.sh_entsize,
	}
}
