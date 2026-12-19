//! Byte buffers use the same checked slice views as Vec<u8>.
use super::*;

// Only slots[start..] are owned. Earlier addresses have been released or
// transferred to another buffer, and may already name expired lifetimes.
#[derive(Clone, Debug, Default)]
pub(super) struct Buffer {
	slots: Vec<Address>,
	start: usize,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) enum Op {
	New,
	FromVector,
	Copy,
	Len,
	Slice,
	Extend,
	Push,
	Truncate,
	Advance,
	Split,
}

pub(super) fn is_buffer(tcx: TyCtxt<'_>, ty: ty::Ty<'_>) -> bool {
	matches!(ty.kind(), ty::Adt(adt,_) if tcx.crate_name(adt.did().krate).as_str()=="bytes"
        && matches!(tcx.item_name(adt.did()).as_str(),"Bytes"|"BytesMut"))
}

pub(super) fn resolve<'tcx>(
	tcx: TyCtxt<'tcx>,
	id: rustc_span::def_id::DefId,
	args: ty::GenericArgs<'tcx>,
) -> Option<Call> {
	let owner = if let Some(imp) = tcx.inherent_impl_of_assoc(id) {
		tcx.type_of(imp).instantiate_identity().skip_norm_wip()
	} else {
		let tr = tcx.trait_of_assoc(id)?;
		if !matches!(tcx.crate_name(tr.krate).as_str(), "core" | "bytes") {
			return None;
		}
		args.types().next()?
	};
	if !is_buffer(tcx, owner) {
		return None;
	}
	Some(Call::Buffer(match tcx.item_name(id).as_str() {
		"new" | "default" | "with_capacity" => Op::New,
		"freeze" => return Some(Call::Identity),
		"clone" | "from_static" | "copy_from_slice" => Op::Copy,
		"from" if args.type_at(1).is_ref() => Op::Copy,
		"from" if is_buffer(tcx, args.type_at(1)) => return Some(Call::Identity),
		"from"
			if matches!(args.type_at(1).kind(),ty::Adt(a,_) if tcx.is_diagnostic_item(sym::Vec,a.did()))
				|| is_string(tcx, args.type_at(1)) =>
		{
			Op::FromVector
		}
		"len" | "remaining" => Op::Len,
		"is_empty" => return Some(Call::SliceOp(Operation::Empty)),
		"deref" | "deref_mut" | "chunk" | "as_ref" | "as_mut" => Op::Slice,
		"index" | "index_mut" => {
			return Some(Call::SliceOp(Operation::Index(slice::Bounds::new(
				tcx,
				args.type_at(1),
			)?)));
		}
		"extend_from_slice" | "put_slice" => Op::Extend,
		"put_u8" => Op::Push,
		"truncate" => Op::Truncate,
		"advance" => Op::Advance,
		"split_to" | "copy_to_bytes" => Op::Split,
		_ => return None,
	}))
}

impl Buffer {
	pub(super) fn live(&self) -> &[Address] {
		&self.slots[self.start..]
	}

	pub(super) fn start(&self) -> usize {
		self.start
	}

	fn compact(&mut self) {
		let live = self.live().len();
		// Each address moved here is paid for by at least one consumed byte.
		if self.start >= live {
			self.slots.drain(..self.start);
			self.start = 0;
		}
		// Keep room for another window of appends. Shrinking to exactly the
		// live length would force immediate growth on the next put.
		if self.slots.capacity() > 4 * live.max(16) {
			self.slots.shrink_to(2 * live);
		}
	}
}

impl Program {
	fn copy_bytes(&mut self, source: &Value) -> Result<impl Iterator<Item = Address>> {
		let bytes = self.bytes(source)?;
		Ok(bytes.into_iter().map(|b| self.arena.alloc(Some(Value::Bits(b.into())))))
	}

	pub(super) fn buffer_op(&mut self, op: Op, args: Vec<Value>) -> Result<Value> {
		match (op, args.as_slice()) {
			// A valid byte capacity need not fit an allocation of host Addresses.
			// Grow only for actual bytes, but preserve Vec<u8>'s overflow panic.
			(Op::New, [Value::Bits(cap)]) if *cap > isize::MAX as u128 => return self.panic("capacity overflow"),
			(Op::New, [] | [Value::Bits(_)]) => return Ok(Value::Buffer(Buffer::default())),
			(Op::FromVector, _) => {
				let Some(Value::Vector(slots)) = args.into_iter().next() else {
					return Err(Failure::InvalidMir);
				};
				return Ok(Value::Buffer(Buffer { slots, start: 0 }));
			}
			(Op::Len, [source]) => return Ok(Value::Bits(self.view(source)?.len as u128)),
			(Op::Slice, [source]) => return Ok(Value::Slice(self.view(source)?)),
			(Op::Copy, [source]) => {
				let slots = self.copy_bytes(source)?.collect();
				return Ok(Value::Buffer(Buffer { slots, start: 0 }));
			}
			_ => (),
		}

		let [Value::Ref(owner), arg] = args.as_slice() else {
			return Err(Failure::InvalidMir);
		};
		// Even a zero-length mutation invalidates views of this owner.
		let Value::Buffer(mut buffer) = self.arena.take(*owner)? else {
			return Err(Failure::InvalidMir);
		};
		let len = buffer.live().len();
		let mut result = Value::Fields(vec![]);
		match (op, arg) {
			(Op::Push, Value::Bits(byte)) => buffer.slots.push(self.arena.alloc(Some(Value::Bits(*byte)))),
			(Op::Extend, source) => buffer.slots.extend(self.copy_bytes(source)?),
			(Op::Truncate, Value::Bits(n)) => {
				for at in buffer.slots.drain(buffer.start + len.min(*n as usize)..) {
					self.arena.release(at)?;
				}
				buffer.compact();
			}
			(Op::Advance | Op::Split, Value::Bits(n)) => {
				if *n > len as u128 {
					self.arena.store(*owner, Value::Buffer(buffer))?;
					let reason = if matches!(op, Op::Advance) {
						"cannot advance past `remaining`"
					} else {
						"split_to out of bounds"
					};
					return self.panic(format!("{reason}: {n} <= {len}"));
				}
				let n = *n as usize;
				if matches!(op, Op::Split) && n == len {
					result = Value::Buffer(std::mem::take(&mut buffer));
				} else {
					let prefix = &buffer.live()[..n];
					if matches!(op, Op::Advance) {
						for &at in prefix {
							self.arena.release(at)?;
						}
					} else {
						result = Value::Buffer(Buffer {
							slots: prefix.to_vec(),
							start: 0,
						});
					}
					buffer.start += n;
					buffer.compact();
				}
			}
			_ => return Err(Failure::InvalidMir),
		}
		self.arena.store(*owner, Value::Buffer(buffer))?;
		Ok(result)
	}
}

#[cfg(test)]
mod test;
