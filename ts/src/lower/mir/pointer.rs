//! The MIR window in which a raw-pointer comparison can preserve Rust identity.

use rustc_middle::mir::interpret::Scalar;
use rustc_middle::mir::{
	self, AssertKind, BinOp, BorrowKind, CastKind, Local, Operand, Place, ProjectionElem, Rvalue, StatementKind,
	TerminatorKind, UnOp, VarDebugInfoContents,
};
use rustc_middle::ty::{self, Instance};
use rustc_span::Span;

use super::Fx;
use crate::lower::library::{self, Std};
use crate::lower::pointer::FRESH_COMPARISON;
use crate::ts::Expr;

impl<'tcx> Fx<'_, '_, '_, 'tcx> {
	/// Refuse an address comparison unless both pointers were made in its inert MIR window.
	pub(super) fn check_pointer_comparison(&mut self, inputs: [&Operand<'tcx>; 2], span: Span) -> Result<(), Expr> {
		self.fresh_pointers(inputs)
			.ok_or_else(|| self.err(span, FRESH_COMPARISON))
	}

	fn fresh_pointers(&self, [left, right]: [&Operand<'tcx>; 2]) -> Option<()> {
		let blocks = &self.mir.basic_blocks;
		let mut needed = [self.pointer_input(left)?, self.pointer_input(right)?];
		let mut at = self.at;
		for _ in 0..blocks.len() {
			for statement in blocks[at.block].statements[..at.statement_index].iter().rev() {
				if needed == [None, None] {
					return Some(());
				}
				match &statement.kind {
					StatementKind::StorageLive(_) | StatementKind::StorageDead(_) | StatementKind::Nop => {}
					StatementKind::Assign(assign) => {
						let (place, value) = &**assign;
						let dest = self.comparison_temp(*place)?;
						if needed.contains(&Some(dest)) {
							let source = self.pointer_source(value)?;
							for local in needed.iter_mut().filter(|l| **l == Some(dest)) {
								*local = source;
							}
						} else if !self.inert_for_comparison(value) {
							return None;
						}
					}
					_ => return None,
				}
			}
			if needed == [None, None] {
				return Some(());
			}
			// Walk only the successful edge of an accessor or bounds check, with no join.
			let &[pred] = blocks.predecessors()[at.block].as_slice() else {
				return None;
			};
			let data = &blocks[pred];
			match &data.terminator().kind {
				TerminatorKind::Goto { target, .. } if *target == at.block => {}
				TerminatorKind::Assert { target, msg, .. }
					if *target == at.block && matches!(**msg, AssertKind::BoundsCheck { .. }) => {}
				TerminatorKind::Call {
					func,
					args,
					destination,
					target: Some(target),
					..
				} if *target == at.block => {
					let dest = self.comparison_temp(*destination)?;
					let (def_id, generics) = func.const_fn_def()?;
					if !library::is_std(self.tcx, def_id) {
						return None;
					}
					let (owner, name) = library::key(self.tcx, def_id)?;
					match (owner.as_str(), name.as_str()) {
						("ptr", "from_ref" | "from_mut" | "null" | "null_mut") | ("Arc" | "Rc" | "Weak", "as_ptr") => {
							for local in needed.iter_mut().filter(|l| **l == Some(dest)) {
								*local = None;
							}
						}
						("ptr", "cast" | "cast_const" | "cast_mut") => {
							if needed.contains(&Some(dest)) {
								let operand = &args.first()?.node;
								let from = operand.ty(&self.mir.local_decls, self.tcx);
								let to = self.mir.local_decls[dest].ty;
								if self.erases_comparison_pointee(from, to) {
									return None;
								}
								let source = self.pointer_input(operand)?;
								for local in needed.iter_mut().filter(|l| **l == Some(dest)) {
									*local = source;
								}
							}
						}
						("Deref", "deref")
							if Instance::try_resolve(self.tcx, self.b.t.typing_env_pub(), def_id, generics)
								.ok()
								.flatten()
								.is_some_and(|instance| library::is_std(self.tcx, instance.def_id()))
								&& (generics.type_at(0).is_box()
									|| self.b.t.std_of(generics.type_at(0)) == Some(Std::Arc))
								&& !needed.contains(&Some(dest)) => {}
						_ => return None,
					}
				}
				_ => return None,
			}
			at = mir::Location {
				block: pred,
				statement_index: data.statements.len(),
			};
			if needed == [None, None] {
				return Some(());
			}
		}
		None
	}

	/// Erasure can hide an incomparable place or equate an object and a field at its start.
	fn erases_comparison_pointee(&self, from: ty::Ty<'tcx>, to: ty::Ty<'tcx>) -> bool {
		matches!((from.kind(), to.kind()), (ty::RawPtr(from, _), ty::RawPtr(to, _))
			if self.b.t.identity_pointee(*to) && !self.b.t.identity_pointee(*from))
	}

	/// A compiler temporary with a single definition. A source binding stores its pointer.
	fn comparison_temp(&self, place: Place<'tcx>) -> Option<Local> {
		let local = place.as_local()?;
		(!self.is_arg(local)
			&& self.defs[local] == 1
			&& !self
				.mir
				.var_debug_info
				.iter()
				.any(|info| matches!(info.value, VarDebugInfoContents::Place(p) if p.local == local)))
		.then_some(local)
	}

	/// The temporary still to trace. A null constant has no definition to find.
	fn pointer_input(&self, value: &Operand<'tcx>) -> Option<Option<Local>> {
		if let Operand::Constant(c) = value
			&& c.ty().is_raw_ptr()
			&& let Some(Scalar::Int(bits)) = c.const_.try_eval_scalar(self.tcx, self.b.t.typing_env_pub())
			&& bits.to_bits(bits.size()) == 0
		{
			return Some(None);
		}
		Some(Some(self.comparison_temp(value.place()?)?))
	}

	/// A fresh definition, or the earlier temporary a borrow, copy, or cast forwards.
	fn pointer_source(&self, value: &Rvalue<'tcx>) -> Option<Option<Local>> {
		match value {
			Rvalue::Use(op, _) => self.pointer_input(op),
			Rvalue::Ref(_, BorrowKind::Shared, place) => Some(Some(self.comparison_temp(*place)?)),
			Rvalue::RawPtr(kind, place) if *kind != mir::RawPtrKind::FakeForPtrMetadata => {
				let (&ProjectionElem::Deref, base) = place.projection.as_slice().split_last()? else {
					return None;
				};
				Place::ty_from(place.local, base, &self.mir.local_decls, self.tcx)
					.ty
					.is_ref()
					.then_some(None)
			}
			Rvalue::Cast(
				CastKind::PtrToPtr
				| CastKind::PointerCoercion(
					ty::adjustment::PointerCoercion::MutToConstPointer | ty::adjustment::PointerCoercion::Unsize,
					_,
				),
				op,
				to,
			) if op.ty(&self.mir.local_decls, self.tcx).is_raw_ptr()
				&& !self.erases_comparison_pointee(op.ty(&self.mir.local_decls, self.tcx), *to) =>
			{
				self.pointer_input(op)
			}
			_ => None,
		}
	}

	/// Reads that can prepare the next operand without changing any live place.
	fn inert_for_comparison(&self, value: &Rvalue<'tcx>) -> bool {
		match value {
			Rvalue::Use(op, _) => self.b.t.is_copy(op.ty(&self.mir.local_decls, self.tcx)),
			Rvalue::RawPtr(mir::RawPtrKind::FakeForPtrMetadata, _)
			| Rvalue::Ref(_, BorrowKind::Shared, _)
			| Rvalue::UnaryOp(UnOp::PtrMetadata, _)
			| Rvalue::BinaryOp(BinOp::Lt, _) => true,
			_ => false,
		}
	}
}
