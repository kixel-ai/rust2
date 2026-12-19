//! Slice operations borrow an arena allocation and retain its mutation version.

use super::*;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) enum Operation {
	Reverse,
	Sort(usize),
	HasBool,
	Get,
	StrIndex(Bounds),
	Utf8,
	Compare,
	Starts,
	Ends,
	Contains,
	SplitOnce,

	Len,
	Empty,
	First,
	Chunk(usize),
	SplitAt(bool),
	Index(Bounds),
	Within(Bounds),
	Copy,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) enum Bounds {
	Element,
	Full,
	Range,
	From,
	To,
	Inclusive,
	ToInclusive,
}

impl Bounds {
	pub(super) fn new<'tcx>(tcx: TyCtxt<'tcx>, ty: ty::Ty<'tcx>) -> Option<Self> {
		if ty == tcx.types.usize {
			return Some(Self::Element);
		}
		let ty::Adt(adt, _) = *ty.kind() else { return None };
		if tcx.crate_name(adt.did().krate).as_str() != "core" {
			return None;
		}
		Some(match tcx.item_name(adt.did()).as_str() {
			"RangeFull" => Self::Full,
			"Range" => Self::Range,
			"RangeFrom" => Self::From,
			"RangeTo" => Self::To,
			"RangeInclusive" => Self::Inclusive,
			"RangeToInclusive" => Self::ToInclusive,
			_ => return None,
		})
	}
}

impl Program {
	fn bounds(&mut self, op: Operation, args: &[Value], len: usize) -> Result<std::ops::Range<usize>> {
		let (Operation::Index(kind) | Operation::StrIndex(kind) | Operation::Within(kind)) = op else {
			return Err(Failure::InvalidMir);
		};
		let Value::Fields(fields) = &args[1] else {
			return Err(Failure::InvalidMir);
		};
		let field = |i: usize| -> Result<usize> {
			Ok(self
				.arena
				.read(*fields.get(i).ok_or(Failure::InvalidMir)?)?
				.clone()
				.bits()? as usize)
		};
		let (mut start, mut end) = match kind {
			Bounds::Full => (0, len),
			Bounds::Range | Bounds::Inclusive => (field(0)?, field(1)?),
			Bounds::From => (field(0)?, len),
			Bounds::To | Bounds::ToInclusive => (0, field(0)?),
			Bounds::Element => return Err(Failure::InvalidMir),
		};
		// Core reports the original inclusive end on failure, even at usize::MAX.
		let inclusive = matches!(kind, Bounds::Inclusive | Bounds::ToInclusive);
		let past_end = end > len || (inclusive && end == len);
		if inclusive && !past_end {
			end += 1;
			if matches!(kind, Bounds::Inclusive) && field(2)? != 0 {
				start = end;
			}
		}
		if matches!(op, Operation::StrIndex(_)) {
			let text = String::from_utf8(self.bytes(&args[0])?).map_err(|_| Failure::InvalidMir)?;
			for (side, i) in [("start", start), ("end", end)] {
				if i > len {
					return self.panic(format!(
						"{side} byte index {i} is out of bounds for string of length {len}"
					));
				}
			}
			if start > end {
				return self.panic(format!("byte range starts at {start} but ends at {end}"));
			}
			for (side, i) in [("start", start), ("end", end)] {
				if !text.is_char_boundary(i) {
					let range = text.floor_char_boundary(i)..text.ceil_char_boundary(i);
					let ch = text[range.clone()].chars().next().ok_or(Failure::InvalidMir)?;
					return self.panic(format!(
						"{side} byte index {i} is not a char boundary; it is inside {ch:?} (bytes {range:?} of string)"
					));
				}
			}
			if past_end {
				return self.panic(format!(
					"end byte index {end} is out of bounds for string of length {len}"
				));
			}
		} else {
			// copy_within uses slice::range, which checks the end before the start.
			if start > len && !(matches!(op, Operation::Within(_)) && past_end) {
				return self.panic(format!(
					"range start index {start} out of range for slice of length {len}"
				));
			}
			if past_end {
				return self.panic(format!("range end index {end} out of range for slice of length {len}"));
			}
			if start > end {
				return self.panic(format!("slice index starts at {start} but ends at {end}"));
			}
		}
		Ok(start..end)
	}

	pub(super) fn view(&self, value: &Value) -> Result<Slice> {
		match value {
			Value::Slice(slice) => {
				self.arena.resolve(*slice)?;
				Ok(*slice)
			}
			Value::Ref(at) => match self.arena.read(*at)? {
				Value::Fields(items) | Value::Vector(items) => Ok(self.arena.slice(*at, 0, items.len())?),
				Value::Buffer(buffer) => Ok(self.arena.slice(*at, buffer.start(), buffer.live().len())?),
				value => self.view(value),
			},
			_ => Err(Failure::InvalidMir),
		}
	}

	pub(super) fn elements(&self, slice: Slice) -> Result<&[Address]> {
		let (items, start) = match self.arena.resolve(slice)? {
			Value::Fields(items) | Value::Vector(items) => (items.as_slice(), slice.start),
			Value::Buffer(buffer) => (
				buffer.live(),
				slice.start.checked_sub(buffer.start()).ok_or(Trap::InvalidAssumption)?,
			),
			_ => return Err(Failure::InvalidMir),
		};
		items
			.get(start..)
			.and_then(|tail| tail.get(..slice.len))
			.ok_or(Trap::InvalidAssumption.into())
	}

	pub(super) fn slice_op(&mut self, op: Operation, args: &[Value]) -> Result<Value> {
		let slice = self.view(args.first().ok_or(Failure::InvalidMir)?)?;
		let sub = |start: usize, end: usize| -> Result<Value> {
			if start > end || end > slice.len {
				return Err(Failure::Panic);
			}
			let mut view = slice;
			view.start += start;
			view.len = end - start;
			Ok(Value::Slice(view))
		};
		match op {
			Operation::Len => Ok(Value::Bits(slice.len as u128)),
			Operation::Empty => Ok(Value::Bits((slice.len == 0).into())),
			Operation::Chunk(_) | Operation::First => {
				let n = if let Operation::Chunk(n) = op { n } else { 1 };
				if slice.len < n {
					return Ok(Value::Enum(VariantIdx::from_usize(0), Vec::new()));
				}
				let head = if matches!(op, Operation::First) {
					Value::Ref(self.elements(slice)?[0])
				} else {
					sub(0, n)?
				};
				let pair = self.fields(vec![head, sub(n, slice.len)?]);
				Ok(Value::Enum(
					VariantIdx::from_usize(1),
					vec![self.arena.alloc(Some(pair))],
				))
			}
			Operation::SplitAt(checked) => {
				let n = args[1].clone().bits()? as usize;
				if n > slice.len {
					if !checked {
						return self.panic("mid > len");
					}
					return Ok(Value::Enum(VariantIdx::from_usize(0), Vec::new()));
				}
				let pair = self.fields(vec![sub(0, n)?, sub(n, slice.len)?]);
				if checked {
					Ok(Value::Enum(
						VariantIdx::from_usize(1),
						vec![self.arena.alloc(Some(pair))],
					))
				} else {
					Ok(pair)
				}
			}
			Operation::Index(Bounds::Element) => {
				let index = args[1].clone().bits()? as usize;
				let Some(&field) = self.elements(slice)?.get(index) else {
					self.panic_message = Some(format!(
						"index out of bounds: the len is {} but the index is {index}",
						slice.len
					));
					return Err(Failure::Panic);
				};
				Ok(Value::Ref(field))
			}
			Operation::HasBool => {
				let Value::Ref(needle) = args[1] else {
					return Err(Failure::InvalidMir);
				};
				let value = self.arena.read(needle)?.clone().bits()?;
				for &at in self.elements(slice)? {
					if self.arena.read(at)?.clone().bits()? == value {
						return Ok(Value::Bits(1));
					}
				}
				Ok(Value::Bits(0))
			}
			Operation::Reverse | Operation::Sort(_) => {
				let mut fields = self.elements(slice)?.to_vec();
				if let Operation::Sort(cmp) = op {
					let mut failure = None;
					fields.sort_unstable_by(|a, b| {
						if failure.is_some() {
							return std::cmp::Ordering::Equal;
						}
						match self.call_target(cmp, vec![Value::Ref(*a), Value::Ref(*b)]) {
							Ok(Value::Enum(i, _)) => i.0.cmp(&1),
							Err(e) => {
								failure = Some(e);
								std::cmp::Ordering::Equal
							}
							_ => {
								failure = Some(Failure::InvalidMir);
								std::cmp::Ordering::Equal
							}
						}
					});
					if let Some(e) = failure {
						return Err(e);
					}
				} else {
					fields.reverse()
				}
				let values = fields
					.into_iter()
					.map(|at| self.arena.take(at))
					.collect::<std::result::Result<Vec<_>, _>>()?;
				for (at, value) in self.elements(slice)?.to_vec().into_iter().zip(values) {
					self.arena.store(at, value)?
				}
				Ok(Value::Fields(vec![]))
			}
			Operation::Get => {
				let i = args[1].clone().bits()? as usize;
				let found = self.elements(slice)?.get(i).copied().map(Value::Ref);
				Ok(self.option(found))
			}
			Operation::Utf8 => {
				std::str::from_utf8(&self.bytes(&args[0])?).map_err(|_| Trap::InvalidAssumption)?;
				Ok(Value::Slice(slice))
			}
			Operation::Compare => {
				let order = self.bytes(&args[0])?.cmp(&self.bytes(&args[1])?);
				Ok(Value::Enum(VariantIdx((order as i8 + 1) as usize), vec![]))
			}
			Operation::Starts | Operation::Ends | Operation::Contains | Operation::SplitOnce => {
				let text = String::from_utf8(self.bytes(&args[0])?).map_err(|_| Failure::InvalidMir)?;
				let pat = if let Value::Bits(bits) = args[1] {
					char::from_u32(bits as u32).ok_or(Failure::InvalidMir)?.to_string()
				} else {
					String::from_utf8(self.bytes(&args[1])?).map_err(|_| Failure::InvalidMir)?
				};
				if matches!(op, Operation::SplitOnce) {
					let pair = if let Some(i) = text.find(&pat) {
						Some(self.fields(vec![sub(0, i)?, sub(i + pat.len(), text.len())?]))
					} else {
						None
					};
					return Ok(self.option(pair));
				}
				Ok(Value::Bits(
					match op {
						Operation::Starts => text.starts_with(&pat),
						Operation::Ends => text.ends_with(&pat),
						_ => text.contains(&pat),
					}
					.into(),
				))
			}
			Operation::StrIndex(_) | Operation::Index(_) => {
				let range = self.bounds(op, args, slice.len)?;
				sub(range.start, range.end)
			}
			Operation::Copy | Operation::Within(_) => {
				let (source, dest) = if let Operation::Within(_) = op {
					let range = self.bounds(op, args, slice.len)?;
					let dest = args[2].clone().bits()? as usize;
					if dest > slice.len - range.len() {
						return self.panic("dest is out of bounds");
					}
					(&self.elements(slice)?[range], dest)
				} else {
					let source = self.view(&args[1])?;
					if source.len != slice.len {
						return self.panic(format!(
							"copy_from_slice: source slice length ({}) does not match destination slice length ({})",
							source.len, slice.len
						));
					}
					(self.elements(source)?, 0)
				};
				let source = source.to_vec();
				let copies = source.into_iter().map(|at| self.copy(at)).collect::<Result<Vec<_>>>()?;
				for (i, value) in copies.into_iter().enumerate() {
					let target = self.elements(slice)?[dest + i];
					self.arena.store(target, value)?;
				}
				Ok(Value::Fields(Vec::new()))
			}
		}
	}
}
