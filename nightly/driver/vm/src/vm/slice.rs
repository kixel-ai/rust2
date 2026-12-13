//! Slice operations borrow an arena allocation and retain its mutation version.

use super::*;

#[derive(Clone, Copy)]
pub(super) enum Operation {
	Len,
	Empty,
	First,
	Chunk(usize),
	SplitAt(bool),
	Index(Bounds),
	Within(Bounds),
	Copy,
}

#[derive(Clone, Copy)]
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

impl Machine<'_> {
	fn bounds(&self, kind: Bounds, value: &Value, len: usize) -> Result<std::ops::Range<usize>> {
		let Value::Fields(fields) = value else {
			return Err(Failure::InvalidMir);
		};
		let field = |i: usize| -> Result<usize> {
			Ok(self
				.arena
				.read(*fields.get(i).ok_or(Failure::InvalidMir)?)?
				.clone()
				.bits()? as usize)
		};
		let after = |i| field(i)?.checked_add(1).ok_or(Failure::Panic);
		let range = match kind {
			Bounds::Full => 0..len,
			Bounds::Range => field(0)?..field(1)?,
			Bounds::From => field(0)?..len,
			Bounds::To => 0..field(0)?,
			Bounds::Inclusive => {
				let end = after(1)?;
				if field(2)? != 0 { end..end } else { field(0)?..end }
			}
			Bounds::ToInclusive => 0..after(0)?,
			Bounds::Element => return Err(Failure::InvalidMir),
		};
		if range.start > range.end || range.end > len {
			return Err(Failure::Panic);
		}
		Ok(range)
	}

	pub(super) fn view(&self, value: &Value) -> Result<Slice> {
		match value {
			Value::Slice(slice) => {
				self.arena.resolve(*slice)?;
				Ok(*slice)
			}
			Value::Ref(at) => match self.arena.read(*at)? {
				Value::Fields(items) | Value::Vector(items) => Ok(self.arena.slice(*at, 0, items.len())?),
				value => self.view(value),
			},
			_ => Err(Failure::InvalidMir),
		}
	}

	pub(super) fn elements(&self, slice: Slice) -> Result<&[Address]> {
		let (Value::Fields(items) | Value::Vector(items)) = self.arena.resolve(slice)? else {
			return Err(Failure::InvalidMir);
		};
		items.get(slice.start..slice.start + slice.len).ok_or(Failure::Panic)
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
				if checked && n > slice.len {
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
			Operation::Index(Bounds::Element) => Ok(Value::Ref(
				*self
					.elements(slice)?
					.get(args[1].clone().bits()? as usize)
					.ok_or(Failure::Panic)?,
			)),
			Operation::Index(kind) => {
				let range = self.bounds(kind, &args[1], slice.len)?;
				sub(range.start, range.end)
			}
			Operation::Copy | Operation::Within(_) => {
				let (source, dest) = if let Operation::Within(kind) = op {
					let range = self.bounds(kind, &args[1], slice.len)?;
					let dest = args[2].clone().bits()? as usize;
					if dest > slice.len - range.len() {
						return Err(Failure::Panic);
					}
					(&self.elements(slice)?[range], dest)
				} else {
					let source = self.view(&args[1])?;
					if source.len != slice.len {
						return Err(Failure::Panic);
					}
					(self.elements(source)?, 0)
				};
				let source = source.to_vec();
				let copies = source.into_iter().map(|at| self.copy(at)).collect::<Result<Vec<_>>>()?;
				for (i, value) in copies.into_iter().enumerate() {
					let target = self.elements(slice)?[dest + i];
					self.arena.replace(target, Some(value))?;
				}
				Ok(Value::Fields(Vec::new()))
			}
		}
	}
}
