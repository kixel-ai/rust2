//! Conservative effects shared by every binding, computed once per monomorphization.

use std::cell::RefCell;
use std::collections::BTreeMap;

use rust2_driver::trust::{self, Steps};
use rust2_ir::facts::{Causes, Fact, Step};
use rustc_attr_ir::LangItem;
use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CrateNum, DefId};
use rustc_middle::mir::{
	self, AssertKind, BasicBlock, NonDivergingIntrinsic, Rvalue, SourceInfo, StatementKind, TerminatorKind,
};
use rustc_middle::ty::print::with_no_trimmed_paths;
use rustc_middle::ty::{self, Instance, InstanceKind, ShimKind, Ty, TyCtxt, TypeVisitableExt, TypingEnv};
use rustc_span::{DUMMY_SP, Span, Symbol};

use crate::span::Spans;

/// The proof of one fact: `None` while nothing broke it, else what first did.
#[derive(Clone, Copy, Default)]
pub(crate) struct Proof(Option<CauseId>);

impl Proof {
	/// The proof `cause` broke.
	pub(crate) fn lost(cause: CauseId) -> Self {
		Self(Some(cause))
	}

	pub(crate) fn holds(self) -> bool {
		self.0.is_none()
	}

	pub(crate) fn cause(self) -> Option<CauseId> {
		self.0
	}

	/// It, unless `other`'s broke first.
	pub(crate) fn and(self, other: Self) -> Self {
		Self(self.0.or(other.0))
	}

	fn lose(&mut self, cause: CauseId) {
		self.0.get_or_insert(cause);
	}
}

/// Unknown callees prove nothing. A loop can still prove callback freedom, and
/// deallocation is allowed only for destruction under the default allocator.
#[derive(Clone, Copy)]
pub(crate) struct Effects {
	pub(crate) no_foreign_callback: Proof,
	pub(crate) no_block: Proof,
	drop_safe: Proof,
}

impl Effects {
	pub(crate) const PURE: Self = Self {
		no_foreign_callback: Proof(None),
		no_block: Proof(None),
		drop_safe: Proof(None),
	};

	/// Nothing proven, for `cause`.
	pub(crate) fn unknown(cause: CauseId) -> Self {
		let lost = Proof::lost(cause);
		Self {
			no_foreign_callback: lost,
			no_block: lost,
			drop_safe: lost,
		}
	}

	/// What the system allocator's freeing leaves proven, `cause` naming it.
	fn dealloc(cause: CauseId) -> Self {
		let lost = Proof::lost(cause);
		Self {
			no_block: lost,
			..Self::PURE
		}
	}

	/// Lose each fact `other`, a callee's, lost, for the cause `at` makes of the callee's:
	/// the call of it.
	fn include(&mut self, other: Self, at: impl Fn(CauseId) -> CauseId) {
		// Facts mostly break together, whose call is then one cause.
		let mut last: Option<(CauseId, CauseId)> = None;
		for (ours, theirs) in [
			(&mut self.no_foreign_callback, other.no_foreign_callback),
			(&mut self.no_block, other.no_block),
			(&mut self.drop_safe, other.drop_safe),
		] {
			if !ours.holds() {
				continue;
			}
			let Some(callee) = theirs.cause() else { continue };
			let call = match last {
				Some((from, call)) if from == callee => call,
				_ => at(callee),
			};
			last = Some((callee, call));
			ours.lose(call);
		}
	}

	fn unbounded(&mut self, cause: CauseId) {
		self.no_block.lose(cause);
		self.drop_safe.lose(cause);
	}
}

/// A cause among a [`Leaves`]'s.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CauseId(u32);

/// What broke a proof: where, and in a call, what broke the callee's.
#[derive(Clone, Copy)]
struct Cause<'tcx> {
	span: Span,
	why: Why<'tcx>,
	next: Option<CauseId>,
}

/// What a body does that breaks a proof, or that something it calls does.
#[derive(Clone, Copy)]
pub(crate) enum Why<'tcx> {
	/// It calls a function whose own cause is next.
	Calls(DefId, ty::GenericArgs<'tcx>),
	/// It drops a value of the type, whose drop's cause is next.
	Drops(Ty<'tcx>),
	/// A member is reached by dereferencing the type, whose `Deref`'s cause is next.
	Derefs(Ty<'tcx>),
	/// A derived impl compares or hashes a field of the type, whose own cause is next.
	Field(Ty<'tcx>),
	/// An accessor copies or drops a field whose type is not `Copy`.
	NotCopy(Ty<'tcx>),
	/// An impl of `PartialEq` or `Hash` that is neither derived nor one of std's known ones.
	Impl(Ty<'tcx>),
	/// It asserts what is named, which panics on failure.
	Assert(&'static str),
	Loop,
	/// It compares, copies or fills as many values as it is given.
	Counted,
	Recursion,
	/// It is past the crate's recursion limit.
	Deep,
	/// A function pointer's callee.
	Indirect,
	/// A trait object's method.
	Dyn,
	Foreign,
	NoMir,
	Intrinsic(Symbol),
	ThreadLocal,
	/// It frees memory, which the system allocator may wait on a lock for.
	Frees,
	/// The crate sets a `#[global_allocator]`.
	Allocator(CrateNum),
	/// Its type names a parameter, or resolves to no one body.
	Generic,
	/// What a synchronous Rust body rarely does, as named.
	Does(&'static str),
}

/// The proofs of a crate's leaves.
pub(crate) struct Leaves<'tcx> {
	tcx: TyCtxt<'tcx>,
	/// Whether the system's allocator is the only one.
	system: Proof,
	/// What each instance met proves: `None` while its walk is open.
	seen: RefCell<FxHashMap<Instance<'tcx>, Option<Effects>>>,
	/// How many walks are open, which the crate's recursion limit bounds.
	depth: std::cell::Cell<usize>,
	/// Each cause after the one it follows from.
	causes: RefCell<Vec<Cause<'tcx>>>,
}

impl<'tcx> Leaves<'tcx> {
	pub(crate) fn new(tcx: TyCtxt<'tcx>) -> Self {
		let mut leaves = Self {
			tcx,
			system: Proof::default(),
			seen: Default::default(),
			depth: Default::default(),
			causes: Default::default(),
		};
		if let Some(krate) = trust::global_allocator(tcx) {
			leaves.system = Proof::lost(leaves.cause(allocator_span(tcx, krate), Why::Allocator(krate), None));
		}
		leaves
	}

	/// Whether the system's allocator is the only one.
	pub(crate) fn system(&self) -> Proof {
		self.system
	}

	/// Add the cause `why` at `span`, following from `next`.
	pub(crate) fn cause(&self, span: Span, why: Why<'tcx>, next: Option<CauseId>) -> CauseId {
		let mut causes = self.causes.borrow_mut();
		let id = CauseId(u32::try_from(causes.len()).expect("fewer than 2^32 causes"));
		causes.push(Cause { span, why, next });
		id
	}

	/// The cause `why` at `info` in `body`, through each call rustc inlined it from.
	fn blame(&self, body: &mir::Body<'tcx>, info: SourceInfo, why: Why<'tcx>, next: Option<CauseId>) -> CauseId {
		let mut cause = self.cause(info.span, why, next);
		let mut scope = Some(info.scope);
		while let Some(at) = scope {
			let data = &body.source_scopes[at];
			if let Some((callee, span)) = data.inlined {
				cause = self.cause(span, Why::Calls(callee.def_id(), callee.args), Some(cause));
			}
			scope = data.inlined_parent_scope;
		}
		cause
	}

	/// The chains of `items`' causes, as the API holds them.
	pub(crate) fn causes(&self, items: BTreeMap<(String, Fact), CauseId>, spans: &Spans<'_>) -> Causes {
		let causes = self.causes.borrow();
		let mut found = Causes::default();
		let mut added: FxHashMap<CauseId, usize> = FxHashMap::default();
		for ((key, fact), first) in items {
			let mut chain = Vec::new();
			let mut at = Some(first);
			while let Some(id) = at.filter(|id| !added.contains_key(id)) {
				chain.push(id);
				at = causes[id.0 as usize].next;
			}
			for id in chain.into_iter().rev() {
				let Cause { span, why, next } = causes[id.0 as usize];
				let step = found.step(Step {
					span: spans.source(span),
					what: self.what(why),
					next: next.map(|next| added[&next]),
				});
				added.insert(id, step);
			}
			found.item(key, fact, added[&first]);
		}
		found
	}

	/// What `why` says of the body it is in.
	fn what(&self, why: Why<'tcx>) -> String {
		let tcx = self.tcx;
		with_no_trimmed_paths!(match why {
			Why::Calls(def_id, args) => format!("calls `{}`", tcx.def_path_str_with_args(def_id, args)),
			Why::Drops(ty) => format!("drops a `{ty}`"),
			Why::Derefs(ty) => format!("is reached through the `Deref` of `{ty}`"),
			Why::Field(ty) => format!("compares or hashes a `{ty}`"),
			Why::NotCopy(ty) => format!("reads or writes a `{ty}`, which is not `Copy`"),
			Why::Impl(ty) => format!("runs an impl for `{ty}` that is not derived"),
			Why::Assert(what) => format!("panics on {what}, which runs the panic hook"),
			Why::Loop => "loops, which bounds no number of steps".into(),
			Why::Counted => "compares, copies or fills as many values as it is given".into(),
			Why::Recursion => "recurses, which bounds no number of steps".into(),
			Why::Deep => "nests calls past the crate's recursion limit".into(),
			Why::Indirect => "calls a function pointer, which may be any function".into(),
			Why::Dyn => "is called through `dyn`, which may run any impl".into(),
			Why::Foreign => "is a foreign function, which may lock, wait, or call back".into(),
			Why::NoMir => "has no MIR to prove, so it may lock, wait, or call back".into(),
			Why::Intrinsic(name) => format!("is the intrinsic `{name}`, which is not known to only compute"),
			Why::ThreadLocal => "uses a thread local, whose first use runs code".into(),
			Why::Frees => "frees memory, which may lock".into(),
			Why::Allocator(krate) => format!(
				"frees memory through the `#[global_allocator]` of the crate `{}`, which may run any code",
				tcx.crate_name(krate)
			),
			Why::Generic => "resolves to no one body".into(),
			Why::Does(what) => what.into(),
		})
	}

	/// What a call of `def_id` at `args` proves.
	pub(crate) fn call(&self, def_id: DefId, args: ty::GenericArgs<'tcx>) -> Effects {
		let tcx = self.tcx;
		// `-Zself-profile`'s label for the proofs' share of the facade's check.
		let _timer = tcx.sess.prof.generic_activity("rust2_ffi_leaves");
		let generic = || Effects::unknown(self.cause(tcx.def_span(def_id), Why::Generic, None));
		if args.has_param() {
			return generic();
		}
		let args = tcx.erase_and_anonymize_regions(args);
		match Instance::try_resolve(tcx, TypingEnv::fully_monomorphized(), def_id, args) {
			Ok(Some(instance)) => self.instance(instance),
			_ => generic(),
		}
	}

	/// What `<ty as Deref>::deref`, or with `mutable` `<ty as DerefMut>::deref_mut`, proves,
	/// as the glue calls it to reach a member of the type `ty` derefs to.
	pub(crate) fn deref(&self, ty: Ty<'tcx>, mutable: bool) -> Effects {
		let tcx = self.tcx;
		let lang = tcx.lang_items();
		let tr = match mutable {
			true => lang.deref_mut_trait(),
			false => lang.deref_trait(),
		};
		// Each trait's one method.
		let method = (tr.and_then(|tr| tcx.associated_items(tr).in_definition_order().find(|i| i.is_fn())))
			.expect("core defines `Deref` and `DerefMut`");
		let span = ty.ty_adt_def().map_or(DUMMY_SP, |adt| tcx.def_span(adt.did()));
		let mut effects = Effects::PURE;
		effects.include(self.call(method.def_id, tcx.mk_args(&[ty.into()])), |callee| {
			self.cause(span, Why::Derefs(ty), Some(callee))
		});
		effects
	}

	fn instance(&self, instance: Instance<'tcx>) -> Effects {
		let unknown = |why| Effects::unknown(self.cause(self.tcx.def_span(instance.def_id()), why, None));
		if let Some(&found) = self.seen.borrow().get(&instance) {
			// An open walk met again is recursion, which no bound on its steps holds.
			return found.unwrap_or_else(|| unknown(Why::Recursion));
		}
		let depth = self.depth.get();
		if !self.tcx.recursion_limit().value_within_limit(depth) {
			return unknown(Why::Deep);
		}
		self.seen.borrow_mut().insert(instance, None);
		self.depth.set(depth + 1);
		let found = self.body(instance);
		self.depth.set(depth);
		self.seen.borrow_mut().insert(instance, Some(found));
		found
	}

	fn body(&self, instance: Instance<'tcx>) -> Effects {
		let tcx = self.tcx;
		let here = |why| self.cause(tcx.def_span(instance.def_id()), why, None);
		let unknown = |why| Effects::unknown(here(why));
		match instance.def {
			InstanceKind::Intrinsic(def_id) => {
				return match trust::computes(tcx, def_id) {
					Some(_) => Effects::PURE,
					None => unknown(Why::Intrinsic(tcx.item_name(def_id))),
				};
			}
			InstanceKind::Item(def_id) => {
				// A constructor only builds its value.
				if matches!(tcx.def_kind(def_id), DefKind::Ctor(..)) {
					return Effects::PURE;
				}
				// A foreign function, or one whose crate kept no MIR, as std's that is
				// neither generic nor inline: what it runs is unknown.
				if tcx.is_foreign_item(def_id) {
					// Match the compiler's allocator shim, never a user function with a similar name.
					if tcx.item_name(def_id).as_str() == "__rust_dealloc"
						&& tcx.symbol_name(instance).name
							== rustc_symbol_mangling::mangle_internal_symbol(tcx, "__rust_dealloc")
					{
						return match self.system.cause() {
							None => Effects::dealloc(here(Why::Frees)),
							Some(custom) => Effects::unknown(custom),
						};
					}
					return unknown(Why::Foreign);
				}
				if !tcx.is_mir_available(def_id) {
					return unknown(Why::NoMir);
				}
			}
			// A valid Box satisfies the layout preconditions checked by alloc's
			// debug MIR. Only its pointee can run additional drop code.
			InstanceKind::Shim(ShimKind::DropGlue(_, Some(ty))) if self.system.holds() && ty.is_box_global(tcx) => {
				let pointee = ty.boxed_ty().expect("a Box");
				let mut effects = Effects::PURE;
				effects.include(self.drop(pointee), |callee| {
					let span = pointee.ty_adt_def().map_or(DUMMY_SP, |adt| tcx.def_span(adt.did()));
					self.cause(span, Why::Drops(pointee), Some(callee))
				});
				effects.include(Effects::dealloc(here(Why::Frees)), |frees| frees);
				return effects;
			}
			// Drop glue of a type with nothing to drop.
			InstanceKind::Shim(ShimKind::DropGlue(_, None)) => return Effects::PURE,
			// A trait object's method, an LLVM intrinsic, and a thread local's initializer:
			// what each runs is unknown, or may be anything.
			InstanceKind::Virtual(..) => return unknown(Why::Dyn),
			InstanceKind::LlvmIntrinsic(_) => return unknown(Why::Foreign),
			InstanceKind::Shim(ShimKind::ThreadLocal(_)) => return unknown(Why::ThreadLocal),
			// Every other shim's MIR rustc builds here, which the walk follows.
			InstanceKind::Shim(_) => {}
		}
		let body = tcx.instance_mir(instance.def);
		let mut effects = Effects::PURE;
		let blocks = &body.basic_blocks;
		// A loop, of a lock's spin or a length the caller picks, bounds no number of steps.
		let mut order = vec![usize::MAX; blocks.len()];
		for (at, &block) in blocks.reverse_postorder().iter().enumerate() {
			order[block.index()] = at;
		}
		let reached = |block: BasicBlock| order[block.index()] != usize::MAX;
		let env = TypingEnv::fully_monomorphized();
		let mono = |ty: Ty<'tcx>| {
			instance.try_instantiate_mir_and_normalize_erasing_regions(tcx, env, ty::EarlyBinder::bind(tcx, ty))
		};
		for (block, data) in blocks.iter_enumerated() {
			// Cleanup runs only as a call or a drop unwinds, which none a leaf makes does.
			if data.is_cleanup || !reached(block) {
				continue;
			}
			let terminator = data.terminator();
			let info = terminator.source_info;
			let forward = terminator
				.successors()
				.all(|to| blocks[to].is_cleanup || order[to.index()] > order[block.index()]);
			if !forward {
				effects.unbounded(self.blame(body, info, Why::Loop, None));
			}
			let unknown = |why| (Effects::unknown(self.blame(body, info, why, None)), None);
			// What the block's end proves, and how it reaches the callee's cause, if it calls.
			let (callee, call) = match &terminator.kind {
				TerminatorKind::Goto { .. }
				| TerminatorKind::SwitchInt { .. }
				| TerminatorKind::Return
				| TerminatorKind::Unreachable
				| TerminatorKind::FalseEdge { .. }
				| TerminatorKind::FalseUnwind { .. } => (Effects::PURE, None),
				TerminatorKind::Call { func, args, .. } | TerminatorKind::TailCall { func, args, .. } => {
					match mono(func.ty(body, tcx)).map(|ty| *ty.kind()) {
						Ok(ty::FnDef(def_id, generics)) => {
							// A compare, copy or fill of as many values as the caller picks is a loop of
							// its own.
							let sized = trust::computes(tcx, def_id) == Some(Steps::Counted);
							let counted = !sized || args.get(2).is_some_and(|count| count.node.constant().is_some());
							if !counted {
								effects.unbounded(self.blame(body, info, Why::Counted, None));
							}
							match generics.no_bound_vars() {
								Some(args) => (self.call(def_id, args), Some(Why::Calls(def_id, args))),
								None => unknown(Why::Generic),
							}
						}
						Ok(_) => unknown(Why::Indirect),
						Err(_) => unknown(Why::Generic),
					}
				}
				TerminatorKind::Drop { place, .. } => match mono(place.ty(body, tcx).ty) {
					Ok(ty) => (self.drop(ty), Some(Why::Drops(ty))),
					Err(_) => unknown(Why::Generic),
				},
				// An assertion that fails panics, which runs the panic hook.
				TerminatorKind::Assert { msg, .. } => unknown(Why::Assert(match **msg {
					AssertKind::BoundsCheck { .. } => "an index out of bounds",
					AssertKind::Overflow(..) | AssertKind::OverflowNeg(_) => "arithmetic overflow",
					AssertKind::DivisionByZero(_) | AssertKind::RemainderByZero(_) => "a zero divisor",
					_ => "a failed check of the compiler's",
				})),
				TerminatorKind::InlineAsm { .. } => unknown(Why::Does("runs inline assembly")),
				TerminatorKind::Yield { .. } | TerminatorKind::CoroutineDrop => {
					unknown(Why::Does("suspends a coroutine"))
				}
				TerminatorKind::UnwindResume | TerminatorKind::UnwindTerminate(_) => unknown(Why::Does("unwinds")),
			};
			effects.include(callee, |cause| match call {
				Some(call) => self.blame(body, info, call, Some(cause)),
				None => cause,
			});
			// Which leaves no fact to lose.
			if !effects.no_foreign_callback.holds() {
				return effects;
			}
			// The same copy, lowered to a statement.
			let copies = data.statements.iter().find(|statement| {
				matches!(
					&statement.kind,
					StatementKind::Intrinsic(intrinsic)
						if matches!(&**intrinsic, NonDivergingIntrinsic::CopyNonOverlapping(copy) if copy.count.constant().is_none())
				)
			});
			if let Some(copy) = copies {
				effects.unbounded(self.blame(body, copy.source_info, Why::Counted, None));
			}
		}
		// A thread local's first use runs its initializer.
		let local = blocks.iter_enumerated().find_map(|(block, data)| {
			let uses = |statement: &&mir::Statement<'tcx>| {
				matches!(&statement.kind, StatementKind::Assign(assign) if matches!(assign.1, Rvalue::ThreadLocalRef(_)))
			};
			(data.statements.iter())
				.find(uses)
				.filter(|_| !data.is_cleanup && reached(block))
		});
		if let Some(statement) = local {
			let cause = self.blame(body, statement.source_info, Why::ThreadLocal, None);
			effects.include(Effects::unknown(cause), |cause| cause);
		}
		effects
	}

	/// Even a handle for a value without drop glue frees its own allocation.
	pub(crate) fn trivial_drop(&self, ty: Ty<'tcx>) -> Proof {
		if !self.system.holds() {
			return self.system;
		}
		if ty.has_param() {
			return Proof::lost(self.cause(DUMMY_SP, Why::Generic, None));
		}
		self.drop(self.tcx.erase_and_anonymize_regions(ty)).drop_safe
	}

	fn drop(&self, ty: Ty<'tcx>) -> Effects {
		let tcx = self.tcx;
		if !ty.needs_drop(tcx, TypingEnv::fully_monomorphized()) {
			return Effects::PURE;
		}
		let glue = tcx.require_lang_item(LangItem::DropGlue, DUMMY_SP);
		self.call(glue, tcx.mk_args(&[ty.into()]))
	}

	/// Every body a proof held on, which one that failed says nothing of.
	pub(crate) fn proven(&self) -> Vec<Instance<'tcx>> {
		let seen = self.seen.borrow();
		(seen.iter())
			.filter(|(_, effects)| effects.is_some_and(|effects| effects.no_foreign_callback.holds()))
			.map(|(&instance, _)| instance)
			.collect()
	}
}

/// Where `krate` sets its `#[global_allocator]`: the attribute, whose expansion defines the
/// allocator's functions.
fn allocator_span(tcx: TyCtxt<'_>, krate: CrateNum) -> Span {
	trust::allocator_method(tcx, krate, "__rust_dealloc").map_or_else(
		|| tcx.def_span(krate.as_def_id()),
		|method| tcx.def_span(method).source_callsite(),
	)
}
