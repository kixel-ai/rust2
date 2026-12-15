//! Decode constants, including nested pointers, while their call sites still have spans.
use super::*;
use mir::ConstValue;
use rustc_abi::Size;
use rustc_middle::mir::interpret::AllocId;

fn memory(tcx: TyCtxt<'_>, alloc_id: AllocId) -> Option<rustc_middle::mir::interpret::ConstAllocation<'_>> {
	match tcx.global_alloc(alloc_id) {
		GlobalAlloc::Memory(mem) => Some(mem),
		GlobalAlloc::Static(id) if !tcx.is_foreign_item(id) => tcx.eval_static_initializer(id).ok(),
		_ => None,
	}
}

impl<'tcx> Lower<'tcx> {
	pub(super) fn constant(&mut self, val: ConstValue, ty: ty::Ty<'tcx>) -> Option<Value> {
		let tcx = self.tcx;
		let env = TypingEnv::fully_monomorphized();
		if ty.is_unit() || matches!(ty.kind(), ty::FnDef(..)) {
			return Some(Value::Fields(Vec::new()));
		}
		if matches!(ty.kind(),ty::Adt(adt,_) if adt.is_union()) || ty.is_raw_ptr() {
			return None;
		}
		if matches!(ty.kind(), ty::Array(..) | ty::Adt(..) | ty::Tuple(_))
			&& atomic::integer(tcx, ty).is_none()
			&& !nonzero(tcx, ty)
		{
			if lower::opaque(tcx, ty) {
				return None;
			}
			let data = tcx.try_destructure_mir_constant_for_user_output(val, ty)?;
			let mut fields = Vec::with_capacity(data.fields.len());
			for &(value, field_ty) in data.fields {
				let field = self.constant(value, field_ty)?;
				fields.push(self.arena.alloc(Some(field)));
			}
			return Some(match (ty.kind(), data.variant) {
				(ty::Adt(adt, _), Some(variant)) if adt.is_enum() => Value::Enum(variant.into(), fields),
				_ => Value::Fields(fields),
			});
		}
		if let ty::Ref(_, inner, _) = *ty.kind()
			&& (inner.is_str() || inner.is_slice())
		{
			let element = match *inner.kind() {
				ty::Slice(element) => element,
				_ => tcx.types.u8,
			};
			let (alloc_id, start, len) = match val {
				ConstValue::Slice { alloc_id, meta } => (alloc_id, Size::ZERO, meta),
				ConstValue::Indirect { alloc_id, offset } => {
					let memory = memory(tcx, alloc_id)?;
					let size = tcx.data_layout.pointer_size();
					let len = memory
						.inner()
						.read_scalar(&tcx, alloc_range(offset + size, size), false)
						.ok()?
						.to_target_usize(&tcx)
						.discard_err()?;
					if len == 0 {
						(alloc_id, Size::ZERO, 0)
					} else {
						let Scalar::Ptr(ptr, _) =
							memory.inner().read_scalar(&tcx, alloc_range(offset, size), true).ok()?
						else {
							return None;
						};
						let (prov, start) = ptr.prov_and_relative_offset();
						(prov.alloc_id(), start, len)
					}
				}
				_ => return None,
			};
			let stride = tcx.layout_of(env.as_query_input(element)).ok()?.size;
			let mut fields = Vec::new();
			for i in 0..len {
				fields.push(self.reference(alloc_id, start + stride * i, element)?);
			}
			let owner = self.arena.alloc(Some(Value::Fields(fields)));
			return Some(Value::Slice(self.arena.slice(owner, 0, len as usize).ok()?));
		}
		let layout = tcx.layout_of(env.as_query_input(ty)).ok()?;
		if layout.is_zst() {
			return Some(Value::Fields(Vec::new()));
		}
		let scalar = match val {
			ConstValue::Scalar(scalar) => scalar,
			ConstValue::Indirect { alloc_id, offset } if layout.size.bytes() <= 16 => {
				let memory = memory(tcx, alloc_id)?;
				memory
					.inner()
					.read_scalar(&tcx, alloc_range(offset, layout.size), ty.is_ref() || ty.is_fn_ptr())
					.ok()?
			}
			_ => return None,
		};
		match (scalar, *ty.kind()) {
			(Scalar::Ptr(ptr, _), ty::FnPtr(..)) => {
				let (prov, offset) = ptr.prov_and_relative_offset();
				let GlobalAlloc::Function { instance } = tcx.global_alloc(prov.alloc_id()) else {
					return None;
				};
				if offset != Size::ZERO {
					return None;
				}
				// A noncapturing closure is stored as its FnOnce adapter.
				// invoke supplies the environment and takes untupled arguments.
				let source = match instance.def {
					ty::InstanceKind::Shim(ty::ShimKind::ClosureOnce { .. }) => instance.args.type_at(0),
					ty::InstanceKind::Item(_) | ty::InstanceKind::Shim(ty::ShimKind::Reify(..)) => {
						instance.ty(tcx, env)
					}
					_ => return None,
				};
				Some(Value::FnPtr(self.pointer(source).ok()?))
			}
			(Scalar::Ptr(ptr, _), ty::Ref(_, inner, _)) => {
				let (prov, offset) = ptr.prov_and_relative_offset();
				Some(Value::Ref(self.reference(prov.alloc_id(), offset, inner)?))
			}
			(Scalar::Int(bits), _)
				if scalar::Number::new(tcx, ty).is_some() || atomic::integer(tcx, ty).is_some() || nonzero(tcx, ty) =>
			{
				Some(Value::Bits(bits.to_bits(layout.size)))
			}
			_ => None,
		}
	}

	fn reference(&mut self, alloc_id: AllocId, offset: Size, ty: ty::Ty<'tcx>) -> Option<Address> {
		// Reserve first so repeated references share a single static, even in cycles.
		let key = (alloc_id, offset, ty);
		if let Some(at) = self.references.get(&key) {
			return Some(*at);
		}
		let at = self.arena.alloc(None);
		self.references.insert(key, at);
		// A static may contain fat pointers into another static. Preserve the
		// original allocation and field offsets rather than copying its contents.
		let tcx = self.tcx;
		let env = TypingEnv::fully_monomorphized();
		let value = if matches!(ty.kind(), ty::Array(..) | ty::Tuple(_))
			|| matches!(ty.kind(), ty::Adt(adt, _) if adt.is_struct() && atomic::integer(tcx, ty).is_none() && !nonzero(tcx,ty))
		{
			if lower::opaque(tcx, ty) {
				return None;
			}
			let layout = tcx.layout_of(env.as_query_input(ty)).ok()?;
			let cx = ty::layout::LayoutCx::new(tcx, env);
			let mut fields = Vec::with_capacity(layout.fields.count());
			for i in 0..layout.fields.count() {
				let field = layout.field(&cx, i).ty;
				fields.push(self.reference(alloc_id, offset + layout.fields.offset(i), field)?);
			}
			Value::Fields(fields)
		} else {
			self.constant(ConstValue::Indirect { alloc_id, offset }, ty)?
		};
		self.arena.replace(at, Some(value)).ok()?;
		Some(at)
	}
}
