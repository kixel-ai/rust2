//! Byte buffers use the same checked slice views as Vec<u8>.
use super::*;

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
	Some(match tcx.item_name(id).as_str() {
		"new" | "default" | "with_capacity" => Call::VecNew,
		"freeze" => Call::Identity,
		"clone" | "from_static" | "copy_from_slice" => Call::ToVec(None, None),
		"from" if args.type_at(1).is_ref() => Call::ToVec(None, None),
		"from"
			if matches!(args.type_at(1).kind(),ty::Adt(a,_) if tcx.is_diagnostic_item(sym::Vec,a.did()))
				|| is_string(tcx, args.type_at(1))
				|| is_buffer(tcx, args.type_at(1)) =>
		{
			Call::Identity
		}
		"len" | "remaining" => Call::Len,
		"is_empty" => Call::SliceOp(Operation::Empty),
		"deref" | "deref_mut" | "chunk" | "as_ref" | "as_mut" => Call::Slice,
		"index" | "index_mut" => Call::SliceOp(Operation::Index(slice::Bounds::new(tcx, args.type_at(1))?)),
		"extend_from_slice" | "put_slice" => Call::Extend(None),
		"put_u8" => Call::Push,
		"truncate" => Call::Truncate(None),
		"advance" => Call::SplitBytes(true),
		"split_to" | "copy_to_bytes" => Call::SplitBytes(false),
		_ => return None,
	})
}

impl Program {
	pub(super) fn split_bytes(&mut self, advance: bool, args: Vec<Value>) -> Result<Value> {
		let [Value::Ref(owner), Value::Bits(n)] = args.as_slice() else {
			return Err(Failure::InvalidMir);
		};
		let Value::Vector(mut data) = self.arena.take(*owner)? else {
			return Err(Failure::InvalidMir);
		};
		if *n as usize > data.len() {
			let len = data.len();
			self.arena.store(*owner, Value::Vector(data))?;
			let reason = if advance {
				"cannot advance past `remaining`"
			} else {
				"split_to out of bounds"
			};
			return self.panic(format!("{reason}: {n} <= {len}"));
		}
		let tail = data.split_off(*n as usize);
		self.arena.store(*owner, Value::Vector(tail))?;
		if advance {
			self.arena.discard(Value::Vector(data))?;
			Ok(Value::Fields(vec![]))
		} else {
			Ok(Value::Vector(data))
		}
	}
}
