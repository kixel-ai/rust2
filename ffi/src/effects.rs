//! A proof for predicates that may run early when the exporter collects an iterator.

use rustc_middle::mir::visit::{PlaceContext, Visitor};
use rustc_middle::mir::{self, BinOp, Location, Rvalue, StatementKind, TerminatorKind};
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt, TypingEnv};

/// Whether a predicate terminates, cannot panic, and observes only immutable data.
pub(crate) fn predicate<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> bool {
	let did = match *ty.kind() {
		ty::Closure(did, _) | ty::FnDef(did, _) => did,
		_ => return false,
	};
	if !tcx.is_mir_available(did) {
		return false;
	}
	let body = tcx.optimized_mir(did);
	let blocks = &body.basic_blocks;
	let mut order = vec![usize::MAX; blocks.len()];
	let mut reads = Reads { tcx, body, pure: true };
	for (i, &block) in blocks.reverse_postorder().iter().enumerate() {
		order[block.index()] = i;
	}
	for (block, data) in blocks.iter_enumerated() {
		let at = order[block.index()];
		if data.is_cleanup || at == usize::MAX {
			continue;
		}
		let term = data.terminator();
		if !matches!(
			term.kind,
			TerminatorKind::Goto { .. } | TerminatorKind::SwitchInt { .. } | TerminatorKind::Return
		) || term.successors().any(|to| order[to.index()] <= at)
		{
			return false;
		}
		for stmt in &data.statements {
			match &stmt.kind {
				StatementKind::Assign(assign) => {
					let (to, value) = &**assign;
					if to.is_indirect() || !pure_value(value) {
						return false;
					}
				}
				StatementKind::StorageLive(_) | StatementKind::StorageDead(_) | StatementKind::Nop => {}
				_ => return false,
			}
		}
		reads.visit_basic_block_data(block, data);
		if !reads.pure {
			return false;
		}
	}
	true
}

fn pure_value(value: &Rvalue<'_>) -> bool {
	match value {
		Rvalue::Use(..) | Rvalue::CopyForDeref(_) | Rvalue::Discriminant(_) | Rvalue::UnaryOp(mir::UnOp::Not, _) => {
			true
		}
		Rvalue::Ref(_, mir::BorrowKind::Shared, _) => true,
		Rvalue::BinaryOp(op, _) => matches!(
			op,
			BinOp::Eq
				| BinOp::Ne
				| BinOp::Lt
				| BinOp::Le
				| BinOp::Gt
				| BinOp::Ge
				| BinOp::BitAnd
				| BinOp::BitOr
				| BinOp::BitXor
		),
		_ => false,
	}
}

struct Reads<'a, 'tcx> {
	tcx: TyCtxt<'tcx>,
	body: &'a mir::Body<'tcx>,
	pure: bool,
}

impl<'tcx> Visitor<'tcx> for Reads<'_, 'tcx> {
	fn visit_const_operand(&mut self, constant: &mir::ConstOperand<'tcx>, _: Location) {
		self.pure &= constant.check_static_ptr(self.tcx).is_none();
	}

	fn visit_place(&mut self, place: &mir::Place<'tcx>, context: PlaceContext, location: Location) {
		let env = TypingEnv::fully_monomorphized();
		let immutable = |ty: Ty<'tcx>| !ty.has_escaping_bound_vars() && ty.is_freeze(self.tcx, env);
		// Even a read through a raw pointer can observe foreign state. A read through a
		// reference must stay outside UnsafeCell, including each intermediate dereference.
		for (base, projection) in place.iter_projections() {
			match projection {
				mir::ProjectionElem::Deref => {
					self.pure &= matches!(
						base.ty(self.body, self.tcx).ty.kind(),
						ty::Ref(_, referent, _) if immutable(*referent)
					);
				}
				mir::ProjectionElem::Field(..) | mir::ProjectionElem::Downcast(..) => {}
				_ => self.pure = false,
			}
		}
		self.super_place(place, context, location);
	}
}
