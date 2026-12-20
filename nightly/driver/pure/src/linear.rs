//! Check borrow-checked MIR while moves of zero-drop tokens are still observable.
mod types;
mod variants;

use crate::audit::{self, Effect};
use rustc_abi::{FieldIdx, VariantIdx};
use rustc_attr_ir::LangItem;
use rustc_data_structures::{
	fx::{FxHashMap, FxHashSet},
	steal::Steal,
};
use rustc_hir::def::DefKind;
use rustc_index::IndexVec;
use rustc_middle::{
	mir::*,
	ty::{self, Ty, TyCtxt},
};
use rustc_mir_dataflow::{
	Analysis,
	impls::MaybeInitializedPlaces,
	move_paths::{LookupResult, MoveData},
};
use rustc_span::{
	Span, Symbol,
	def_id::{DefId, LocalDefId},
	sym,
};
use std::{
	collections::BTreeSet,
	sync::{Mutex, OnceLock},
};
use types::{Class, Types};
use variants::{Initialization, VariantState};

type Provider = for<'tcx> fn(TyCtxt<'tcx>, LocalDefId) -> &'tcx Steal<Body<'tcx>>;
type Promotions = for<'tcx> fn(TyCtxt<'tcx>, LocalDefId) -> &'tcx IndexVec<Promoted, Body<'tcx>>;
static ORIGINAL: OnceLock<Provider> = OnceLock::new();
static PROMOTIONS: OnceLock<Promotions> = OnceLock::new();
static BODIES: Mutex<Vec<(DefId, Summary)>> = Mutex::new(Vec::new());

pub(super) fn install(providers: &mut rustc_middle::util::Providers) {
	// The two halves of mir_promoted are stolen independently, in either order.
	let q = &mut providers.queries;
	ORIGINAL
		.set(q.mir_drops_elaborated_and_const_checked)
		.expect("one compiler per crate");
	q.mir_drops_elaborated_and_const_checked = |tcx, id| {
		if checked(tcx, id) {
			collect(tcx, id, &tcx.mir_promoted(id).0.borrow());
		}
		ORIGINAL.get().unwrap()(tcx, id)
	};
	PROMOTIONS.set(q.promoted_mir).expect("one compiler per crate");
	q.promoted_mir = |tcx, id| {
		if checked(tcx, id) {
			for body in tcx.mir_promoted(id).1.borrow().iter() {
				collect(tcx, id, body);
			}
		}
		PROMOTIONS.get().unwrap()(tcx, id)
	};
}

fn checked(tcx: TyCtxt<'_>, id: LocalDefId) -> bool {
	let root = tcx.typeck_root_def_id_local(id);
	!tcx.is_constructor(id.to_def_id())
		&& !tcx.is_synthetic_mir(id)
		&& audit::reason(tcx, root.to_def_id(), Effect::Linear).is_none()
		&& tcx.mir_borrowck(root).is_ok()
}

fn collect<'tcx>(tcx: TyCtxt<'tcx>, id: LocalDefId, body: &Body<'tcx>) {
	let summary = analyze(tcx, id.to_def_id(), body);
	BODIES.lock().unwrap().push((id.to_def_id(), summary));
}

#[derive(Default)]
struct Summary {
	found: bool,
	errors: FxHashSet<(Span, String)>,
	calls: FxHashSet<(DefId, Span)>,
}

fn marker(tcx: TyCtxt<'_>, id: DefId) -> Option<Span> {
	tcx.tool_attrs(id, &[Symbol::intern("rust_pure"), Symbol::intern("linear")])
		.next()
		.map(|a| a.span)
}

// Resolve the inherent definitions on the diagnostic ADTs. The generic
// arguments of Option<T>::take start with T, not Option<T>.
fn forwarding(tcx: TyCtxt<'_>, id: DefId, params: ty::GenericArgs<'_>) -> bool {
	if tcx.is_diagnostic_item(sym::mem_swap, id) || tcx.is_diagnostic_item(Symbol::intern("mem_replace"), id) {
		return true;
	}
	if tcx.is_lang_item(id, LangItem::TryTraitBranch) || tcx.is_lang_item(id, LangItem::TryTraitFromResidual) {
		let Some(ty::Adt(a, args)) = params.types().next().map(|t| t.kind()) else {
			return false;
		};
		if tcx.is_diagnostic_item(sym::Option, a.did()) {
			return true;
		}
		// A user From<E> conversion could discard the error.
		return tcx.is_diagnostic_item(sym::Result, a.did())
			&& (tcx.is_lang_item(id, LangItem::TryTraitBranch)
				|| matches!(*params.type_at(1).kind(), ty::Adt(b, e) if *a == b && args.type_at(1) == e.type_at(1)));
	}
	[sym::Option, sym::Result].into_iter().any(|name| {
		let Some(adt) = tcx.get_diagnostic_item(name) else {
			return false;
		};
		id.krate == adt.krate
			&& tcx.inherent_impls(adt).iter().any(|&imp| {
				[sym::unwrap, sym::expect, Symbol::intern("take")]
					.into_iter()
					.any(|method| {
						(name == sym::Option || method != Symbol::intern("take"))
							&& tcx
								.associated_items(imp)
								.filter_by_name_unhygienic(method)
								.any(|item| item.def_id == id)
					})
			})
	})
}

struct Checker<'a, 'tcx> {
	body: &'a Body<'tcx>,
	types: Types<'tcx>,
	moves: &'a MoveData<'tcx>,
	summary: Summary,
}

impl<'tcx> Checker<'_, 'tcx> {
	fn error(&mut self, span: Span, msg: impl std::fmt::Display) {
		let name = self.types.tcx.def_path_str(self.body.source.def_id());
		self.summary.errors.insert((span, format!("{msg} in {name}")));
	}

	fn live(&mut self, state: &VariantState<'tcx>, p: Place<'tcx>) -> bool {
		let tcx = self.types.tcx;
		let t = self.types.normalize(p.ty(self.body, tcx).ty);
		let class = self.types.class(t);
		if !class.owns() {
			return false;
		}
		// Paths are sparse: an untouched sibling has its nearest parent's
		// initialization. A reinitialized child can be live under a dead parent.
		let path = self.moves.rev_lookup.find(p.as_ref());
		let initialized = match path {
			LookupResult::Exact(i) | LookupResult::Parent(Some(i)) => state.init.contains(i),
			LookupResult::Parent(None) => true,
		};
		if class != Class::Fields {
			return initialized;
		}
		let fields = match *t.kind() {
			ty::Adt(a, args) => {
				return a.variants().iter_enumerated().any(|(v, variant)| {
					let base = if a.is_enum() {
						if !state.possible(tcx, self.body, p, v) {
							return false;
						}
						p.project_deeper(&[ProjectionElem::Downcast(None, v)], tcx)
					} else {
						p
					};
					variant.fields.iter_enumerated().any(|(i, f)| {
						let ty = self.types.normalize(f.ty(tcx, args).skip_norm_wip());
						self.live(state, base.project_deeper(&[ProjectionElem::Field(i, ty)], tcx))
					})
				});
			}
			ty::Array(_, len) => {
				// rustc gives each moved index a distinct immediate child, splitting
				// subslices into indices. Untouched elements inherit the parent bit.
				let mut tracked = 0;
				if let LookupResult::Exact(path) = path {
					let paths = &self.moves.move_paths;
					for (_, child) in paths[path].children(paths) {
						if self.live(state, child.place) {
							return true;
						}
						tracked += 1;
					}
				}
				return initialized && len.try_to_target_usize(tcx) != Some(tracked);
			}
			ty::Tuple(fields) => fields,
			ty::Closure(_, args) => args.as_closure().upvar_tys(),
			_ => return initialized,
		};
		fields.iter().enumerate().any(|(i, ty)| {
			self.live(
				state,
				p.project_deeper(&[ProjectionElem::Field(FieldIdx::from_usize(i), ty)], tcx),
			)
		})
	}

	fn loss(&mut self, state: &VariantState<'tcx>, p: Place<'tcx>, span: Span, msg: &str) {
		if !self.live(state, p) {
			return;
		}
		let name = self
			.body
			.var_debug_info
			.iter()
			.find(|d| matches!(d.value,VarDebugInfoContents::Place(q) if q.local == p.local))
			.map_or_else(
				|| p.ty(self.body, self.types.tcx).ty.to_string(),
				|d| d.name.to_string(),
			);
		self.error(span, format_args!("{msg} `{name}`"));
	}

	fn write(&mut self, state: &VariantState<'tcx>, p: Place<'tcx>, span: Span) {
		if !self.types.class(p.ty(self.body, self.types.tcx).ty).owns() {
			return;
		}
		if p.is_indirect() || !p.is_stable_offset() {
			self.error(span, "unverified linear write through pointer or index");
		} else {
			self.loss(state, p, span, "overwriting linear value");
		}
	}

	fn operand(&mut self, op: &Operand<'tcx>, span: Span) -> Class {
		let tcx = self.types.tcx;
		let class = self.types.class(op.ty(self.body, tcx));
		match *op {
			Operand::Move(p) => {
				for (base, elem) in p.iter_projections() {
					let owner = self.types.class(base.ty(self.body, tcx).ty);
					if matches!(elem, ProjectionElem::Field(..)) && matches!(owner, Class::Root | Class::Opaque) {
						self.error(span, "moving a field out of an indivisible linear value");
					}
				}
				if class.owns() && (p.is_indirect() || !p.is_stable_offset()) {
					self.error(span, "unverified linear move through pointer or index");
				}
			}
			Operand::Copy(_) if class.owns() => self.error(span, "copying linear ownership"),
			Operand::Copy(_) | Operand::Constant(_) | Operand::RuntimeChecks(_) => {}
		}
		class
	}

	fn assign(&mut self, p: Place<'tcx>, r: &Rvalue<'tcx>, span: Span) {
		let tcx = self.types.tcx;
		let dest = self.types.class(p.ty(self.body, tcx).ty);
		match r {
			Rvalue::Use(op, _) => {
				let src = self.operand(op, span);
				if (src.owns() && !dest.owns()) || (src == Class::Access && dest == Class::Plain) {
					self.error(span, "erasing linear ownership");
				}
			}
			Rvalue::Aggregate(kind, ops) => {
				for op in ops {
					let src = self.operand(op, span);
					if src.owns() && !dest.owns() {
						self.error(span, "erasing linear ownership");
					}
				}
				if dest == Class::Plain {
					return;
				}
				match **kind {
					AggregateKind::Adt(a, ..) => {
						if tcx.adt_def(a).is_union() || tcx.adt_def(a).is_manually_drop() {
							self.error(span, "linear union or ManuallyDrop requires an audit");
						}
					}
					AggregateKind::Coroutine(..) | AggregateKind::CoroutineClosure(..) => {
						self.error(span, "linear coroutine requires an audit")
					}
					AggregateKind::RawPtr(..) => self.error(span, "linear raw pointer requires an audit"),
					AggregateKind::Closure(..) | AggregateKind::Tuple | AggregateKind::Array(_) => {}
				}
			}
			Rvalue::Cast(_, op, _) | Rvalue::WrapUnsafeBinder(op, _) => {
				if self.operand(op, span) != Class::Plain || dest != Class::Plain {
					self.error(span, "erasing linear ownership with a cast");
				}
			}
			Rvalue::Repeat(op, n) => {
				if self.operand(op, span).owns() && n.try_to_target_usize(tcx) != Some(1) {
					self.error(span, "unsupported linear repeat");
				}
			}
			Rvalue::BinaryOp(_, ops) => {
				if self.operand(&ops.0, span) != Class::Plain || self.operand(&ops.1, span) != Class::Plain {
					self.error(span, "unsupported linear binary operation");
				}
			}
			Rvalue::UnaryOp(_, op) => {
				if self.operand(op, span) != Class::Plain {
					self.error(span, "unsupported linear unary operation");
				}
			}
			Rvalue::RawPtr(_, src) => {
				if self.types.class(src.ty(self.body, tcx).ty) != Class::Plain {
					self.error(span, "linear raw pointer requires an audit");
				}
			}
			Rvalue::Ref(..)
			| Rvalue::Reborrow(..)
			| Rvalue::Discriminant(_)
			| Rvalue::CopyForDeref(_)
			| Rvalue::ThreadLocalRef(_) => {}
		}
	}

	fn call(&mut self, func: &Operand<'tcx>, args: &[rustc_span::Spanned<Operand<'tcx>>], span: Span) {
		let tcx = self.types.tcx;
		let sensitive: Vec<_> = args
			.iter()
			.enumerate()
			.filter_map(|(i, arg)| (self.operand(&arg.node, span) != Class::Plain).then_some(i))
			.collect();
		if sensitive.is_empty() {
			return;
		}
		let ty::FnDef(id, params) = *func.ty(self.body, tcx).kind() else {
			return self.error(span, "unverified indirect linear call");
		};
		let params = params.skip_binder();
		// A default method's audit cannot vouch for an overriding implementation.
		if tcx.trait_of_assoc(id).is_none() && audit::reason(tcx, id, Effect::Linear).is_some() {
			self.summary.calls.insert((id, span));
			return;
		}
		if forwarding(tcx, id, params) {
			return;
		}
		if let Some(tr) = tcx.trait_of_assoc(id)
			&& [LangItem::Fn, LangItem::FnMut, LangItem::FnOnce]
				.iter()
				.any(|&item| tcx.is_lang_item(tr, item))
			&& let ty::Closure(closure, captures) = *self.types.normalize(params.type_at(0)).kind()
			&& !captures
				.as_closure()
				.parent_args()
				.iter()
				.filter_map(|a| a.as_type())
				.any(|t| self.types.class(t) != Class::Plain)
		{
			self.summary.calls.insert((closure, span));
			return;
		}
		let sig = tcx.instantiate_bound_regions_with_erased(tcx.fn_sig(id).instantiate_identity().skip_norm_wip());
		let mut callee = Types::new(tcx, id);
		if tcx.trait_of_assoc(id).is_some()
			|| params.types().any(|t| self.types.class(t) != Class::Plain)
			|| sensitive
				.iter()
				.any(|&i| !sig.inputs().get(i).is_some_and(|&p| callee.class(p) != Class::Plain))
		{
			self.error(span, format_args!("unverified linear call to {}", tcx.def_path_str(id)));
		} else {
			self.summary.calls.insert((id, span));
		}
	}
}

fn analyze<'tcx>(tcx: TyCtxt<'tcx>, id: DefId, body: &Body<'tcx>) -> Summary {
	use visit::Visitor;
	// A constant can go straight to a call or cast without any local of its type.
	struct Constants<'a, 'tcx> {
		types: &'a mut Types<'tcx>,
		found: bool,
	}
	impl<'tcx> Visitor<'tcx> for Constants<'_, 'tcx> {
		fn visit_const_operand(&mut self, operand: &ConstOperand<'tcx>, _: Location) {
			self.found = self.found || self.types.class(operand.const_.ty()) != Class::Plain;
		}
	}
	let mut types = Types::new(tcx, id);
	let found = body.local_decls.iter().any(|d| types.class(d.ty) != Class::Plain) || {
		let mut constants = Constants {
			types: &mut types,
			found: false,
		};
		constants.visit_body(body);
		constants.found
	};
	let mut summary = Summary {
		found,
		..Default::default()
	};
	if !found {
		return summary;
	}
	let mut reservations = FxHashMap::default();
	for stmt in body.basic_blocks.iter().flat_map(|bb| &bb.statements) {
		// rustc's MoveData builder forbids SetDiscriminant in borrowck MIR.
		if matches!(stmt.kind, StatementKind::SetDiscriminant { .. }) {
			summary
				.errors
				.insert((stmt.source_info.span, "unexpected pre-drop discriminant write".into()));
			return summary;
		}
		// As in borrowck's GatherBorrows, each two-phase borrow has a unique
		// temporary. Its single use activates it after argument evaluation.
		if let StatementKind::Assign(pair) = &stmt.kind
			&& let Rvalue::Ref(_, kind, place) = pair.1
			&& kind.is_two_phase_borrow()
		{
			reservations.insert(pair.0.local, place);
		}
	}
	let moves = MoveData::gather_moves(body, tcx, |_| true);
	let mut cursor = Initialization {
		tcx,
		body,
		reservations,
		moves: &moves,
		init: MaybeInitializedPlaces::new(tcx, body, &moves),
	}
	.iterate_to_fixpoint(tcx, body, None)
	.into_results_cursor(body);
	let mut c = Checker {
		body,
		types,
		moves: &moves,
		summary,
	};
	for (bb, data) in traversal::preorder(body) {
		if data.is_cleanup {
			continue;
		}
		cursor.seek_to_block_start(bb);
		if !cursor.get().init.is_reachable() {
			continue;
		}
		for (statement_index, stmt) in data.statements.iter().enumerate() {
			let loc = Location {
				block: bb,
				statement_index,
			};
			cursor.seek_before_primary_effect(loc);
			let state = cursor.get();
			let span = stmt.source_info.span;
			match &stmt.kind {
				StatementKind::Assign(pair) => {
					c.write(state, pair.0, span);
					c.assign(pair.0, &pair.1, span);
				}
				StatementKind::StorageDead(l) | StatementKind::StorageLive(l) => {
					c.loss(state, (*l).into(), span, "linear value is still live")
				}
				StatementKind::SetDiscriminant { .. } => unreachable!("rejected before gathering moves"),
				StatementKind::Intrinsic(_) => c.error(span, "unsupported linear intrinsic"),
				StatementKind::FakeRead(_)
				| StatementKind::PlaceMention(_)
				| StatementKind::AscribeUserType(..)
				| StatementKind::Coverage(_)
				| StatementKind::ConstEvalCounter
				| StatementKind::Nop
				| StatementKind::BackwardIncompatibleDropHint { .. } => {}
			}
		}
		let term = data.terminator();
		let span = term.source_info.span;
		let loc = body.terminator_loc(bb);
		cursor.seek_before_primary_effect(loc);
		match &term.kind {
			TerminatorKind::Call {
				func,
				args,
				destination,
				target,
				..
			} => {
				c.call(func, args, span);
				if target.is_some() {
					cursor.seek_after_primary_effect(loc);
					c.write(cursor.get(), *destination, span);
				}
			}
			TerminatorKind::TailCall { func, args, .. } => {
				c.call(func, args, span);
				cursor.seek_after_primary_effect(loc);
			}
			TerminatorKind::Drop { place, .. } => c.loss(cursor.get(), *place, span, "dropping linear value"),
			TerminatorKind::Yield { .. } | TerminatorKind::CoroutineDrop => {
				c.error(span, "linear coroutine requires an audit")
			}
			TerminatorKind::InlineAsm { .. } => c.error(span, "linear inline assembly requires an audit"),
			TerminatorKind::Goto { .. }
			| TerminatorKind::Return
			| TerminatorKind::SwitchInt { .. }
			| TerminatorKind::FalseEdge { .. }
			| TerminatorKind::FalseUnwind { .. }
			| TerminatorKind::UnwindResume
			| TerminatorKind::UnwindTerminate(_)
			| TerminatorKind::Unreachable
			| TerminatorKind::Assert { .. } => {}
		}
		if matches!(term.kind, TerminatorKind::Return | TerminatorKind::TailCall { .. }) {
			for l in body.local_decls.indices().filter(|&l| l != RETURN_PLACE) {
				c.loss(cursor.get(), l.into(), span, "linear value is still live");
			}
		}
	}
	c.summary
}

fn hash(tcx: TyCtxt<'_>, id: DefId) -> String {
	format!("{:?}", tcx.def_path_hash(id))
}

pub(super) fn finish(tcx: TyCtxt<'_>, check: &crate::Check) -> bool {
	let mut found = false;
	for id in tcx.hir_crate_items(()).definitions() {
		if matches!(tcx.def_kind(id), DefKind::Struct | DefKind::Enum)
			&& let Some(span) = marker(tcx, id.to_def_id())
		{
			found = true;
			if tcx.lang_items().copy_trait().is_some_and(|tr| {
				tcx.all_local_trait_impls(()).get(&tr).is_some_and(|impls| {
					impls.iter().any(|imp| {
						tcx.type_of(*imp)
							.instantiate_identity()
							.skip_norm_wip()
							.ty_adt_def()
							.is_some_and(|a| a.did() == id.to_def_id())
					})
				})
			}) {
				tcx.dcx()
					.span_err(span, "rust2-pure: rust_pure::linear cannot mark a Copy type");
			}
		}
	}
	// Cargo check need not elaborate functions until metadata encoding,
	// which happens after this callback. Force both providers before solving.
	for &id in tcx.mir_keys(()) {
		if !tcx.is_trivial_const(id) && !tcx.is_constructor(id.to_def_id()) && !tcx.is_synthetic_mir(id) {
			tcx.ensure_done().mir_drops_elaborated_and_const_checked(id);
			tcx.ensure_done().promoted_mir(id);
		}
	}
	let mut bodies = FxHashMap::<DefId, Summary>::default();
	for (id, s) in std::mem::take(&mut *BODIES.lock().unwrap()) {
		let entry = bodies.entry(id).or_default();
		entry.found |= s.found;
		entry.errors.extend(s.errors);
		entry.calls.extend(s.calls);
	}
	let mut verified: FxHashSet<_> = bodies
		.iter()
		.filter(|(_, s)| s.errors.is_empty())
		.map(|(id, _)| *id)
		.collect();
	let mut external = FxHashMap::default();
	let mut audits: FxHashSet<_> = tcx
		.hir_crate_items(())
		.definitions()
		.map(|id| id.to_def_id())
		.filter(|&id| {
			matches!(tcx.def_kind(id), DefKind::Fn | DefKind::AssocFn)
				&& audit::reason(tcx, id, Effect::Linear).is_some()
		})
		.collect();
	found |= !audits.is_empty();
	for s in bodies.values() {
		found |= s.found;
		for &(callee, _) in &s.calls {
			if audit::reason(tcx, callee, Effect::Linear).is_some() {
				audits.insert(callee);
			} else if !callee.is_local() {
				let entries = external.entry(callee.krate).or_insert_with(|| {
					let src = tcx.used_crate_source(callee.krate);
					src.rmeta
						.as_ref()
						.or(src.rlib.as_ref())
						.and_then(|path| std::fs::read_to_string(path.with_extension("linear")).ok())
						.unwrap_or_default()
				});
				if entries.lines().any(|line| line == hash(tcx, callee)) {
					verified.insert(callee);
				}
			}
		}
	}
	loop {
		let n = verified.len();
		for (id, s) in &bodies {
			if s.calls
				.iter()
				.any(|(c, _)| !audits.contains(c) && !verified.contains(c))
			{
				verified.remove(id);
			}
		}
		if n == verified.len() {
			break;
		}
	}
	if check.primary {
		if check.key.contains("--verbose") {
			for id in &audits {
				if let Some((span, reason)) = audit::reason(tcx, *id, Effect::Linear) {
					tcx.dcx().span_note(
						span,
						format!("rust2-pure: trusting {}: {reason}", tcx.def_path_str(*id)),
					);
				}
			}
		}
		for (_, s) in bodies {
			for (span, msg) in s.errors {
				tcx.dcx().span_err(span, format!("rust2-pure: {msg}"));
			}
			for (c, span) in s.calls {
				if !verified.contains(&c) && !audits.contains(&c) {
					tcx.dcx().span_err(
						span,
						format!("rust2-pure: unverified linear consumer {}", tcx.def_path_str(c)),
					);
				}
			}
		}
	}
	let path = tcx
		.output_filenames(())
		.path(rustc_session::config::OutputType::Metadata)
		.as_path()
		.with_extension("linear");
	let entries: BTreeSet<_> = verified
		.into_iter()
		.filter(|id| id.is_local())
		.map(|id| hash(tcx, id))
		.collect();
	if let Err(err) = std::fs::write(&path, entries.into_iter().collect::<Vec<_>>().join("\n")) {
		tcx.dcx().fatal(format!("writing {}: {err}", path.display()));
	}
	found
}
