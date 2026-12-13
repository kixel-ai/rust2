//! Slice operations borrow an arena allocation and retain its mutation version.

use super::*;

#[derive(Clone, Copy)]
pub(super) enum Operation {
	Len,
	Empty,
	First,
	Chunk(usize),
	SplitAt(bool),
	Index,
	Copy,
}

impl Machine<'_> {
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
			Operation::Index => match &args[1] {
				Value::Bits(i) => Ok(Value::Ref(
					*self.elements(slice)?.get(*i as usize).ok_or(Failure::Panic)?,
				)),
				Value::Fields(fields) if fields.len() == 2 => {
					let start = self.arena.read(fields[0])?.clone().bits()? as usize;
					let end = self.arena.read(fields[1])?.clone().bits()? as usize;
					sub(start, end)
				}
				_ => Err(Failure::InvalidMir),
			},
			Operation::Copy => {
				let source = self.view(&args[1])?;
				if source.len != slice.len {
					return Err(Failure::Panic);
				}
				let pairs: Vec<_> = self
					.elements(slice)?
					.iter()
					.copied()
					.zip(self.elements(source)?.iter().copied())
					.collect();
				for (target, from) in pairs {
					let value = self.copy(from)?;
					self.arena.replace(target, Some(value))?;
				}
				Ok(Value::Fields(Vec::new()))
			}
		}
	}
}
