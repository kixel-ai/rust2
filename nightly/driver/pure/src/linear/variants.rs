//! Combine rustc's may-initialized move paths with enum facts for the same real edges.
use super::*;
use rustc_mir_dataflow::{
	GenKill, JoinSemiLattice, SwitchTargetIndex, fmt::DebugWithContext, move_paths::MovePathIndex, on_all_children_bits,
};

type Init<'tcx> = <MaybeInitializedPlaces<'tcx, 'tcx> as Analysis<'tcx>>::Domain;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct VariantState<'tcx> {
	pub(super) init: Init<'tcx>,
	// Top has no exclusions. A tag names a place only while all incoming
	// paths agree and neither its source nor its destination has changed.
	excluded: FxHashSet<(Place<'tcx>, MovePathIndex, VariantIdx)>,
	tags: FxHashMap<Local, Place<'tcx>>,
}

impl<C> DebugWithContext<C> for VariantState<'_> {}

impl JoinSemiLattice for VariantState<'_> {
	fn join(&mut self, other: &Self) -> bool {
		if !other.init.is_reachable() {
			return false;
		}
		if !self.init.is_reachable() {
			self.clone_from(other);
			return true;
		}
		let count = self.excluded.len() + self.tags.len();
		self.excluded
			.retain(|fact| other.excluded.contains(fact) || !other.init.contains(fact.1));
		self.tags.retain(|l, p| other.tags.get(l) == Some(p));
		let mut changed = count != self.excluded.len() + self.tags.len();
		for fact in &other.excluded {
			if !self.init.contains(fact.1) && other.init.contains(fact.1) {
				changed |= self.excluded.insert(*fact);
			}
		}
		self.init.join(&other.init) || changed
	}
}

impl<'tcx> VariantState<'tcx> {
	pub(super) fn possible(&self, tcx: TyCtxt<'tcx>, body: &Body<'tcx>, p: Place<'tcx>, v: VariantIdx) -> bool {
		let p = canonical(tcx, body, p);
		!self.excluded.iter().any(|(q, _, variant)| *variant == v && *q == p)
	}

	fn invalidate(&mut self, tcx: TyCtxt<'tcx>, body: &Body<'tcx>, p: Place<'tcx>, borrow: bool) {
		let p = canonical(tcx, body, p);
		self.excluded.retain(|(q, _, _)| {
			!p.as_ref().is_prefix_of(q.as_ref()) && !(borrow && q.as_ref().is_prefix_of(p.as_ref()))
		});
		self.tags.retain(|&l, q| {
			l != p.local && !p.as_ref().is_prefix_of(q.as_ref()) && !q.as_ref().is_prefix_of(p.as_ref())
		});
	}
}

fn canonical<'tcx>(tcx: TyCtxt<'tcx>, body: &Body<'tcx>, p: Place<'tcx>) -> Place<'tcx> {
	// Move paths ignore downcast names, so facts must use the same projection identity.
	let env = ty::TypingEnv::post_analysis(tcx, body.source.def_id());
	let mut result: Place<'tcx> = p.local.into();
	for elem in p.projection.iter() {
		let elem = match elem {
			ProjectionElem::Downcast(_, variant) => ProjectionElem::Downcast(None, variant),
			ProjectionElem::Field(field, ty) => ProjectionElem::Field(
				field,
				tcx.try_normalize_erasing_regions(env, ty::set_aliases_to_non_rigid(tcx, ty))
					.unwrap_or_else(|_| tcx.erase_and_anonymize_regions(ty)),
			),
			_ => elem,
		};
		result = result.project_deeper(&[elem], tcx);
	}
	result
}

pub(super) struct Initialization<'a, 'tcx> {
	pub(super) tcx: TyCtxt<'tcx>,
	pub(super) body: &'a Body<'tcx>,
	pub(super) reservations: FxHashMap<Local, Place<'tcx>>,
	pub(super) moves: &'a MoveData<'tcx>,
	pub(super) init: MaybeInitializedPlaces<'a, 'tcx>,
}

impl<'tcx> Initialization<'_, 'tcx> {
	fn widen(&self, s: &mut VariantState<'tcx>, p: Place<'tcx>) {
		s.invalidate(self.tcx, self.body, p, true);
		if let LookupResult::Exact(path) = self.moves.rev_lookup.find(p.as_ref()) {
			on_all_children_bits(self.moves, path, |child| s.init.gen_(child));
		}
	}

	fn exclude(&self, s: &mut VariantState<'tcx>, p: Place<'tcx>, v: VariantIdx) {
		let p = canonical(self.tcx, self.body, p);
		let path = match self.moves.rev_lookup.find(p.as_ref()) {
			LookupResult::Exact(path) | LookupResult::Parent(Some(path)) => path,
			LookupResult::Parent(None) => return,
		};
		s.excluded.insert((p, path, v));
		// Do this before joining. Otherwise None's initialized parent can
		// resurrect a payload moved on the Some edge.
		let down = p.project_deeper(&[ProjectionElem::Downcast(None, v)], self.tcx);
		if let LookupResult::Exact(path) = self.moves.rev_lookup.find(down.as_ref()) {
			on_all_children_bits(self.moves, path, |child| s.init.kill(child));
		}
	}

	fn assign(&self, s: &mut VariantState<'tcx>, p: Place<'tcx>, r: &Rvalue<'tcx>) {
		let tcx = self.tcx;
		let mut facts = vec![];
		let mut transfer = |op: &Operand<'tcx>, dest: Place<'tcx>| {
			if let Some(src) = op.place()
				&& !src.is_indirect()
				&& !dest.is_indirect()
			{
				let src = canonical(tcx, self.body, src);
				for &(q, _, v) in &s.excluded {
					if src.as_ref().is_prefix_of(q.as_ref()) {
						facts.push((dest.project_deeper(&q.projection[src.projection.len()..], tcx), v));
					}
				}
			}
		};
		let mut tag = None;
		match r {
			Rvalue::Use(op, _) => {
				transfer(op, p);
				tag = op
					.place()
					.and_then(|q| q.as_local())
					.and_then(|l| s.tags.get(&l).copied());
			}
			Rvalue::Aggregate(kind, fields) => {
				let mut base = p;
				if let AggregateKind::Adt(id, variant, ..) = **kind
					&& tcx.adt_def(id).is_enum()
				{
					base = p.project_deeper(&[ProjectionElem::Downcast(None, variant)], tcx);
				}
				if matches!(
					**kind,
					AggregateKind::Adt(..) | AggregateKind::Tuple | AggregateKind::Closure(..)
				) {
					for (i, op) in fields.iter_enumerated() {
						transfer(
							op,
							base.project_deeper(&[ProjectionElem::Field(i, op.ty(self.body, tcx))], tcx),
						);
					}
				}
				if let AggregateKind::Adt(id, variant, ..) = **kind
					&& tcx.adt_def(id).is_enum()
				{
					for v in tcx.adt_def(id).variants().indices().filter(|&v| v != variant) {
						facts.push((p, v));
					}
				}
			}
			Rvalue::Discriminant(src) if !src.is_indirect() => tag = Some(canonical(tcx, self.body, *src)),
			Rvalue::Ref(_, _, src) | Rvalue::RawPtr(_, src) | Rvalue::Reborrow(_, _, src) => {
				let env = ty::TypingEnv::post_analysis(tcx, self.body.source.def_id());
				if !matches!(r, Rvalue::Ref(_, BorrowKind::Shared | BorrowKind::Fake(_), _))
					|| !src.ty(self.body, tcx).ty.is_freeze(tcx, env)
				{
					self.widen(s, *src);
				}
			}
			Rvalue::Discriminant(_)
			| Rvalue::CopyForDeref(_)
			| Rvalue::Cast(..)
			| Rvalue::Repeat(..)
			| Rvalue::WrapUnsafeBinder(..)
			| Rvalue::ThreadLocalRef(_)
			| Rvalue::UnaryOp(..)
			| Rvalue::BinaryOp(..) => {}
		}
		s.invalidate(tcx, self.body, p, false);
		if let (Some(l), Some(q)) = (p.as_local(), tag) {
			s.tags.insert(l, q);
		}
		for (q, v) in facts {
			self.exclude(s, q, v);
		}
	}
}

impl<'tcx> Analysis<'tcx> for Initialization<'_, 'tcx> {
	type Domain = VariantState<'tcx>;
	type SwitchIntData = (Local, Vec<u128>);
	const NAME: &'static str = "rust2_linear";

	fn bottom_value(&self, body: &Body<'tcx>) -> Self::Domain {
		VariantState {
			init: self.init.bottom_value(body),
			excluded: Default::default(),
			tags: Default::default(),
		}
	}
	fn initialize_start_block(&self, body: &Body<'tcx>, s: &mut Self::Domain) {
		self.init.initialize_start_block(body, &mut s.init)
	}
	fn apply_primary_statement_effect(&self, s: &mut Self::Domain, stmt: &Statement<'tcx>, loc: Location) {
		self.init.apply_primary_statement_effect(&mut s.init, stmt, loc);
		match &stmt.kind {
			StatementKind::Assign(pair) => self.assign(s, pair.0, &pair.1),
			StatementKind::StorageDead(l) | StatementKind::StorageLive(l) => {
				s.invalidate(self.tcx, self.body, (*l).into(), false)
			}
			StatementKind::SetDiscriminant { .. } => unreachable!("rejected before gathering moves"),
			StatementKind::FakeRead(_)
			| StatementKind::PlaceMention(_)
			| StatementKind::AscribeUserType(..)
			| StatementKind::Coverage(_)
			| StatementKind::Intrinsic(_)
			| StatementKind::ConstEvalCounter
			| StatementKind::Nop
			| StatementKind::BackwardIncompatibleDropHint { .. } => {}
		}
	}
	fn get_terminator_edges<'mir>(
		&self,
		_: &Self::Domain,
		term: &'mir Terminator<'tcx>,
		loc: Location,
	) -> TerminatorEdges<'mir, 'tcx> {
		if self.body[loc.block].is_cleanup {
			return TerminatorEdges::None;
		}
		match term.kind {
			TerminatorKind::FalseEdge { real_target, .. } | TerminatorKind::FalseUnwind { real_target, .. } => {
				TerminatorEdges::Single(real_target)
			}
			_ => term.edges(),
		}
	}
	fn apply_primary_terminator_effect(&self, s: &mut Self::Domain, term: &Terminator<'tcx>, loc: Location) {
		self.init.apply_primary_terminator_effect(&mut s.init, term, loc);
		match term.kind {
			TerminatorKind::Drop { place, .. } => s.invalidate(self.tcx, self.body, place, false),
			TerminatorKind::Call { ref args, .. } | TerminatorKind::TailCall { ref args, .. } => {
				// Arguments can inspect a receiver between reservation and activation,
				// excluding variants (and killing their move paths) again.
				for arg in args {
					if let Some(temp) = arg.node.place().and_then(|p| p.as_local())
						&& let Some(&place) = self.reservations.get(&temp)
					{
						self.widen(s, place);
					}
				}
			}
			_ => {}
		}
	}
	fn apply_call_return_effect(&self, s: &mut Self::Domain, bb: BasicBlock, places: CallReturnPlaces<'_, 'tcx>) {
		self.init.apply_call_return_effect(&mut s.init, bb, places);
		places.for_each(|p| s.invalidate(self.tcx, self.body, p, false));
	}
	fn get_switch_int_data(
		&self,
		_: BasicBlock,
		targets: &SwitchTargets,
		discr: &Operand<'tcx>,
	) -> Option<Self::SwitchIntData> {
		Some((
			discr.place()?.as_local()?,
			targets.iter().map(|(value, _)| value).collect(),
		))
	}
	fn apply_switch_int_edge_effect(
		&self,
		s: &mut Self::Domain,
		(l, values): &Self::SwitchIntData,
		index: SwitchTargetIndex,
	) {
		let Some(&p) = s.tags.get(l) else { return };
		let ty::Adt(adt, _) = *p.ty(self.body, self.tcx).ty.kind() else {
			return;
		};
		if !adt.is_enum() {
			return;
		}
		for (v, disc) in adt.discriminants(self.tcx) {
			if match index {
				SwitchTargetIndex::Normal(i) => values[i] != disc.val,
				SwitchTargetIndex::Otherwise => values.contains(&disc.val),
			} {
				self.exclude(s, p, v);
			}
		}
	}
}
