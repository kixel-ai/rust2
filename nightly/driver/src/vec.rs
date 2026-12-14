//! `vec![a, b]`, which the pinned nightly expands to
//! `box_assume_init_into_vec_unsafe(write_box_via_move(Box::new_uninit(), [a, b]))`: MIR
//! makes an uninitialized box, writes the array through the box's pointer, and turns the
//! box into a `Vec`. Consumers represent the temporary box by its contents.

use rustc_middle::mir::{
	self, BasicBlock, Local, Operand, Place, ProjectionElem, Rvalue, StatementKind, TerminatorKind,
};
use rustc_middle::ty::{self, Ty, TyCtxt};

/// Replace a `vec![a, b]` temporary box with its array in a consumer's private MIR copy.
///
/// The final diagnostic-item call consumes the array directly. An unknown
/// expansion returns the offending call's span. Discard the copy on error.
pub fn normalize_vec_literals<'tcx>(tcx: TyCtxt<'tcx>, body: &mut mir::Body<'tcx>) -> Result<(), rustc_span::Span> {
	let Some(into_vec) = tcx.get_diagnostic_item(rustc_span::Symbol::intern("box_assume_init_into_vec_unsafe")) else {
		return Ok(());
	};
	let mut boxes = Vec::new();
	for data in body.basic_blocks.iter() {
		let term = data.terminator();
		if let TerminatorKind::Call { func, args, .. } = &term.kind
			&& matches!(func.ty(&*body, tcx).kind(), ty::FnDef(id, _) if *id == into_vec)
		{
			let span = term.source_info.span;
			let [arg] = &args[..] else { return Err(span) };
			let Some(macro_id) = span.ctxt().outer_expn_data().macro_def_id else {
				return Err(span);
			};
			if !tcx.is_diagnostic_item(rustc_span::Symbol::intern("vec_macro"), macro_id) {
				return Err(span);
			}
			let local = arg.node.place().and_then(|p| p.as_local()).ok_or(span)?;
			boxes.push((local, span));
		}
	}
	for (boxed, span) in boxes {
		Literal::find(tcx, body, boxed).ok_or(span)?.rewrite(body);
	}
	Ok(())
}

/// Where one `vec![a, b]`'s MIR makes its box, takes its pointer, and writes the array.
struct Literal<'tcx> {
	/// The locals that hold the box: the one made first, then each it moves to.
	boxes: Vec<Local>,
	/// The block whose call makes the box, and where it goes on to.
	made: (BasicBlock, BasicBlock),
	/// The statement that takes the box's pointer.
	pointer: Option<(BasicBlock, usize)>,
	// Compiler-inserted alignment and null assertions on just this temporary.
	checks: Vec<(BasicBlock, usize, BasicBlock)>,
	/// The statement that writes the array through it, and the array's type.
	write: (BasicBlock, usize),
	array: Ty<'tcx>,
}

impl<'tcx> Literal<'tcx> {
	/// The literal whose box `last` holds as `box_assume_init_into_vec_unsafe` takes it.
	fn find(tcx: TyCtxt<'tcx>, body: &mir::Body<'tcx>, last: Local) -> Option<Self> {
		let new_uninit = |func: &Operand<'tcx>| {
			func.const_fn_def().is_some_and(|(f, _)| {
				tcx.item_name(f).as_str() == "new_uninit"
					&& tcx
						.inherent_impl_of_assoc(f)
						.is_some_and(|imp| tcx.type_of(imp).instantiate_identity().skip_norm_wip().is_box())
			})
		};
		// Each statement of the body, where it is.
		let statements = || {
			body.basic_blocks.iter_enumerated().flat_map(|(bb, data)| {
				data.statements
					.iter()
					.enumerate()
					.filter_map(move |(i, stmt)| match &stmt.kind {
						StatementKind::Assign(assign) => Some((bb, i, &assign.0, &assign.1)),
						_ => None,
					})
			})
		};
		// Back from `last` through the moves between its locals, to the one made first.
		let mut boxes = vec![last];
		loop {
			let to = *boxes.last()?;
			let mut from = None;
			for (_, _, place, rvalue) in statements() {
				if place.as_local() == Some(to)
					&& let Rvalue::Use(Operand::Move(source), _) = rvalue
				{
					from = only(from, source.as_local()?)?;
				}
			}
			match from {
				Some(from) if !boxes.contains(&from) => boxes.push(from),
				Some(_) => return None,
				None => break,
			}
		}
		boxes.reverse();
		let first = boxes[0];
		let mut made = None;
		for (bb, data) in body.basic_blocks.iter_enumerated() {
			if let TerminatorKind::Call {
				func,
				destination,
				target: Some(target),
				..
			} = &data.terminator().kind
				&& destination.as_local() == Some(first)
				&& new_uninit(func)
			{
				made = only(made, (bb, *target))?;
			}
		}
		let mut pointer = None;
		for (bb, i, place, rvalue) in statements() {
			if let Rvalue::Cast(mir::CastKind::BoxDerefTransmute, Operand::Copy(from) | Operand::Move(from), _) = rvalue
				&& from.local == first
			{
				pointer = only(pointer, (place.as_local()?, bb, i))?;
			}
		}
		// Before box dereferences are elaborated the store addresses the box
		// directly. Afterwards rustc introduces a temporary raw pointer.
		let ptr = pointer.map_or(first, |(ptr, _, _)| ptr);
		let mut write = None;
		for (bb, i, place, _) in statements() {
			if place.local == ptr
				&& let [
					ProjectionElem::Deref,
					ProjectionElem::Field(value, _),
					ProjectionElem::Field(inner, array),
				] = place.projection.as_slice()
				&& value.as_usize() == 1
				&& inner.as_usize() == 0
			{
				write = only(write, (bb, i, *array))?;
			}
		}
		let (write_bb, write_i, array) = write?;
		if !array.is_array() {
			return None;
		}
		let mut checks = Vec::new();
		if let Some((ptr, mut block, index)) = pointer {
			let mut start = index + 1;
			while block != write_bb {
				if checks.len() == 2 {
					return None;
				}
				let data = &body.basic_blocks[block];
				let TerminatorKind::Assert { msg, target, .. } = &data.terminator().kind else {
					return None;
				};
				if !matches!(
					**msg,
					mir::AssertKind::MisalignedPointerDereference { .. } | mir::AssertKind::NullPointerDereference
				) {
					return None;
				}
				let statements = data.statements.get(start..)?;
				let StatementKind::Assign(cast) = &statements.first()?.kind else {
					return None;
				};
				let Rvalue::Cast(mir::CastKind::PtrToPtr, Operand::Copy(from), _) = &cast.1 else {
					return None;
				};
				let generated = statements.iter().all(|s| {
					s.source_info.span == data.terminator().source_info.span
						&& matches!(&s.kind, StatementKind::Assign(pair) if pair.0.as_local().is_some())
				});
				if from.as_local() != Some(ptr) || !generated {
					return None;
				}
				checks.push((block, start, *target));
				block = *target;
				start = 0;
			}
			if start != write_i {
				return None;
			}
		}
		Some(Self {
			boxes,
			checks,
			made: made?,
			pointer: pointer.map(|(_, bb, i)| (bb, i)),
			write: (write_bb, write_i),
			array,
		})
	}

	fn rewrite(self, body: &mut mir::Body<'tcx>) {
		for &local in &self.boxes {
			body.local_decls[local].ty = self.array;
		}
		let blocks = body.basic_blocks.as_mut();
		let (made, target) = self.made;
		blocks[made].terminator_mut().kind = TerminatorKind::goto(target);
		if let Some((bb, i)) = self.pointer {
			blocks[bb].statements[i].make_nop(true);
		}
		for (block, start, target) in self.checks {
			blocks[block].statements.truncate(start);
			blocks[block].terminator_mut().kind = TerminatorKind::goto(target);
		}
		if let StatementKind::Assign(assign) = &mut blocks[self.write.0].statements[self.write.1].kind {
			assign.0 = Place::from(self.boxes[0]);
		}
		// Box<MaybeUninit<_>> only frees storage. Element temporaries still
		// have their own unwind edges until the array assignment commits.
		for data in blocks.iter_mut() {
			let term = data.terminator_mut();
			if let TerminatorKind::Drop { place, target, .. } = &term.kind
				&& place.as_local().is_some_and(|local| self.boxes.contains(&local))
			{
				term.kind = TerminatorKind::goto(*target);
			}
		}
	}
}

/// `found`, unless `seen` already holds one: then the pattern is not `vec!`'s.
fn only<T>(seen: Option<T>, found: T) -> Option<Option<T>> {
	match seen {
		Some(_) => None,
		None => Some(Some(found)),
	}
}
