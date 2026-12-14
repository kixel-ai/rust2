//! Prove that an indirect call only uses targets visited by the mono collector.
//! Work backwards from the operand. Follow every definition and every caller,
//! refusing unknown inputs, mutable storage and unmodelled projections.
use rust2_driver::reach::{Graph, Node};
use rustc_attr_ir::LangItem;
use rustc_data_structures::fx::FxHashSet;
use rustc_middle::mir::{
	self, AggregateKind, CastKind, Operand, Place, ProjectionElem as Elem, Rvalue, StatementKind, TerminatorKind,
};
use rustc_middle::ty::{self, TyCtxt, TypeVisitableExt, TypingEnv, adjustment::PointerCoercion};

pub(super) struct Proof<'a, 'tcx> {
	pub tcx: TyCtxt<'tcx>,
	pub graph: &'a Graph<'tcx>,
	pub parents: &'a [Vec<(usize, rustc_span::Span)>],
	pub roots: usize,
}

impl<'tcx> Proof<'_, 'tcx> {
	pub fn known(&self, at: usize, operand: &Operand<'tcx>) -> bool {
		let Some(place) = operand.place() else { return false };
		let mut pending = vec![(at, place)];
		let mut seen = FxHashSet::default();
		while let Some((at, place)) = pending.pop() {
			if !seen.insert((at, place)) || self.sources(at, place, &mut pending).is_none() {
				return false;
			}
		}
		true
	}

	fn sources(&self, at: usize, place: Place<'tcx>, pending: &mut Vec<(usize, Place<'tcx>)>) -> Option<()> {
		let tcx = self.tcx;
		let Node::Fn(instance) = self.graph.nodes[at] else {
			return None;
		};
		if instance.args.has_param() {
			return None;
		}
		let body = tcx.instance_mir(instance.def);
		let local = place.local;
		// A closure's captures are supplied at construction, even when it is
		// invoked by a different instance (e.g. a scope guard's Drop).
		let mut projection = place.projection.as_slice();
		let mut capture = None;
		if local.index() == 1
			&& tcx.is_closure_like(instance.def_id())
			&& let [Elem::Deref, Elem::Field(field, _), rest @ ..] = projection
		{
			capture = Some(*field);
			projection = rest;
		}
		// For an enum projection require every constructed payload to be known.
		if !matches!(projection, [] | [Elem::Downcast(_, _), Elem::Field(_, _)]) {
			return None;
		}
		let mut defined = false;
		for data in body.basic_blocks.iter() {
			if let TerminatorKind::Call { destination, .. } = data.terminator().kind
				&& destination.local == local
			{
				return None;
			}
			for stmt in &data.statements {
				let StatementKind::Assign(assign) = &stmt.kind else {
					continue;
				};
				if let Rvalue::Ref(_, _, src) | Rvalue::RawPtr(_, src) = assign.1
					&& src.local == local
				{
					return None;
				}
				if assign.0.local != local {
					continue;
				}
				assign.0.as_local()?;
				defined = true;
				match &assign.1 {
					Rvalue::Cast(CastKind::PointerCoercion(coercion, _), src, _) => match coercion {
						PointerCoercion::ReifyFnPointer(_) | PointerCoercion::ClosureFnPointer(_) => {}
						PointerCoercion::Unsize => {
							let env = TypingEnv::fully_monomorphized();
							let ty = instance.instantiate_mir_and_normalize_erasing_regions(
								tcx,
								env,
								ty::EarlyBinder::bind(tcx, src.ty(body, tcx)),
							);
							if !ty.builtin_deref(false)?.is_sized(tcx, env) {
								return None;
							}
						}
						_ => return None,
					},
					Rvalue::Use(src, _) => pending.push((at, src.place()?)),
					Rvalue::Aggregate(kind, fields) if matches!(**kind, AggregateKind::Adt(id, ..) if tcx.is_lang_item(id, LangItem::Option)) => {
						for field in fields {
							pending.push((at, field.place()?));
						}
					}
					_ => return None,
				}
			}
		}
		if local.index() > body.arg_count || local == mir::RETURN_PLACE {
			return defined.then_some(());
		}
		if at < self.roots {
			return None;
		}
		if let Some(field) = capture {
			let parent = tcx.parent(instance.def_id());
			let mut found = false;
			for (caller, node) in self.graph.nodes.iter().enumerate() {
				let Node::Fn(owner) = *node else { continue };
				if owner.def_id() != parent {
					continue;
				}
				if owner.args.has_param() {
					return None;
				}
				for data in tcx.instance_mir(owner.def).basic_blocks.iter() {
					for stmt in &data.statements {
						if let StatementKind::Assign(assign) = &stmt.kind
							&& let Rvalue::Aggregate(kind, fields) = &assign.1
							&& matches!(**kind, AggregateKind::Closure(id, _) if id == instance.def_id())
						{
							pending.push((caller, fields[field].place()?));
							found = true;
						}
					}
				}
			}
			return found.then_some(());
		}
		// rustc deduplicates mono items. Check *all* call sites in each
		// predecessor, including when one helper is called more than once.
		for &(caller, span) in &self.parents[at] {
			let Node::Fn(owner) = self.graph.nodes[caller] else {
				return None;
			};
			if owner.args.has_param() {
				return None;
			}
			let body = tcx.instance_mir(owner.def);
			let mut found = false;
			for data in body.basic_blocks.iter() {
				// A second use may reify this same function for an indirect
				// invocation with arbitrary arguments.
				for stmt in &data.statements {
					if let StatementKind::Assign(assign) = &stmt.kind
						&& let Rvalue::Cast(_, src, _) = &assign.1
						&& let ty::FnDef(id, _) = *src.ty(body, tcx).kind()
						&& id == instance.def_id()
					{
						return None;
					}
				}
				let term = data.terminator();
				if let TerminatorKind::Call { func, args, .. } | TerminatorKind::TailCall { func, args, .. } =
					&term.kind
					&& let ty::FnDef(id, _) = *func.ty(body, tcx).kind()
					&& id == instance.def_id()
				{
					pending.push((caller, args.get(local.index() - 1)?.node.place()?));
					found |= term.source_info.span == span;
				}
			}
			if !found {
				return None;
			}
		}
		Some(())
	}
}
