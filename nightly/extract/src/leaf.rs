//! Conservative effects shared by every binding, computed once per monomorphization.

use std::cell::RefCell;

use rust2_driver::trust::{self, Steps};
use rustc_attr_ir::LangItem;
use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::mir::visit::Visitor;
use rustc_middle::mir::{self, BasicBlock, Location, NonDivergingIntrinsic, Rvalue, StatementKind, TerminatorKind};
use rustc_middle::ty::{self, Instance, InstanceKind, ShimKind, Ty, TyCtxt, TypeVisitableExt, TypingEnv};
use rustc_span::DUMMY_SP;

/// Unknown callees prove nothing. A loop can still prove callback freedom, and
/// deallocation is allowed only for destruction under the default allocator.
#[derive(Clone, Copy, Default)]
pub(crate) struct Effects {
	pub(crate) no_foreign_callback: bool,
	pub(crate) no_block: bool,
	pub(crate) leaf: bool,
	drop_safe: bool,
}

impl Effects {
	const PURE: Self = Self {
		no_foreign_callback: true,
		no_block: true,
		leaf: true,
		drop_safe: true,
	};

	const DEALLOC: Self = Self {
		no_foreign_callback: true,
		no_block: false,
		leaf: false,
		drop_safe: true,
	};

	fn include(&mut self, other: Self) {
		self.no_foreign_callback &= other.no_foreign_callback;
		self.no_block &= other.no_block;
		self.leaf &= other.leaf;
		self.drop_safe &= other.drop_safe;
	}

	fn unbounded(&mut self) {
		self.no_block = false;
		self.leaf = false;
		self.drop_safe = false;
	}
}

/// The proofs of a crate's leaves.
pub(crate) struct Leaves<'tcx> {
	tcx: TyCtxt<'tcx>,
	system: bool,
	/// Whether each instance met is a leaf: `None` while its walk is open.
	seen: RefCell<FxHashMap<Instance<'tcx>, Option<Effects>>>,
	/// How many walks are open, which the crate's recursion limit bounds.
	depth: std::cell::Cell<usize>,
}

impl<'tcx> Leaves<'tcx> {
	pub(crate) fn new(tcx: TyCtxt<'tcx>) -> Self {
		Self {
			tcx,
			system: trust::global_allocator(tcx).is_none(),
			seen: Default::default(),
			depth: Default::default(),
		}
	}

	/// Whether a call of `def_id` at `args`, which name no parameter, is a leaf.
	pub(crate) fn call(&self, def_id: DefId, args: ty::GenericArgs<'tcx>) -> Effects {
		let tcx = self.tcx;
		// `-Zself-profile`'s label for the proofs' share of the facade's check.
		let _timer = tcx.sess.prof.generic_activity("rust2_ffi_leaves");
		if args.has_param() {
			return Effects::default();
		}
		let args = tcx.erase_and_anonymize_regions(args);
		match Instance::try_resolve(tcx, TypingEnv::fully_monomorphized(), def_id, args) {
			Ok(Some(instance)) => self.instance(instance),
			_ => Effects::default(),
		}
	}

	/// Whether `<ty as Deref>::deref`, or with `mutable` `<ty as DerefMut>::deref_mut`, is a
	/// leaf, as the glue calls it to reach a member of the type `ty` derefs to.
	pub(crate) fn deref(&self, ty: Ty<'tcx>, mutable: bool) -> Effects {
		let tcx = self.tcx;
		let lang = tcx.lang_items();
		let tr = match mutable {
			true => lang.deref_mut_trait(),
			false => lang.deref_trait(),
		};
		// Each trait's one method.
		let method = tr.and_then(|tr| tcx.associated_items(tr).in_definition_order().find(|i| i.is_fn()));
		method
			.map(|m| self.call(m.def_id, tcx.mk_args(&[ty.into()])))
			.unwrap_or_default()
	}

	fn instance(&self, instance: Instance<'tcx>) -> Effects {
		if let Some(&found) = self.seen.borrow().get(&instance) {
			// An open walk met again is recursion, which no bound on its steps holds.
			return found.unwrap_or_default();
		}
		let depth = self.depth.get();
		if !self.tcx.recursion_limit().value_within_limit(depth) {
			return Effects::default();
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
		match instance.def {
			InstanceKind::Intrinsic(def_id) => {
				return match trust::computes(tcx, def_id) {
					Some(_) => Effects::PURE,
					None => Effects::default(),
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
					if self.system
						&& tcx.item_name(def_id).as_str() == "__rust_dealloc"
						&& tcx.symbol_name(instance).name
							== rustc_symbol_mangling::mangle_internal_symbol(tcx, "__rust_dealloc")
					{
						return Effects::DEALLOC;
					}
					return Effects::default();
				}
				if !tcx.is_mir_available(def_id) {
					return Effects::default();
				}
			}
			// A valid Box satisfies the layout preconditions checked by alloc's
			// debug MIR. Only its pointee can run additional drop code.
			InstanceKind::Shim(ShimKind::DropGlue(_, Some(ty))) if self.system && ty.is_box_global(tcx) => {
				let mut effects = self.drop(ty.boxed_ty().expect("a Box"));
				effects.include(Effects::DEALLOC);
				return effects;
			}
			// Drop glue of a type with nothing to drop.
			InstanceKind::Shim(ShimKind::DropGlue(_, None)) => return Effects::PURE,
			// A trait object's method, an LLVM intrinsic, and a thread local's initializer:
			// what each runs is unknown, or may be anything.
			InstanceKind::Virtual(..)
			| InstanceKind::LlvmIntrinsic(_)
			| InstanceKind::Shim(ShimKind::ThreadLocal(_)) => return Effects::default(),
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
			let forward = terminator
				.successors()
				.all(|to| blocks[to].is_cleanup || order[to.index()] > order[block.index()]);
			if !forward {
				effects.unbounded();
			}
			let callee = match &terminator.kind {
				TerminatorKind::Goto { .. }
				| TerminatorKind::SwitchInt { .. }
				| TerminatorKind::Return
				| TerminatorKind::Unreachable
				| TerminatorKind::FalseEdge { .. }
				| TerminatorKind::FalseUnwind { .. } => Effects::PURE,
				TerminatorKind::Call { func, args, .. } | TerminatorKind::TailCall { func, args, .. } => {
					match mono(func.ty(body, tcx)).map(|ty| *ty.kind()) {
						Ok(ty::FnDef(def_id, generics)) => {
							// A copy or fill of as many values as the caller picks is a loop of
							// its own.
							let sized = trust::computes(tcx, def_id) == Some(Steps::Counted);
							let counted = !sized || args.get(2).is_some_and(|count| count.node.constant().is_some());
							if !counted {
								effects.unbounded();
							}
							generics
								.no_bound_vars()
								.map(|args| self.call(def_id, args))
								.unwrap_or_default()
						}
						// A function pointer's callee is unknown.
						_ => Effects::default(),
					}
				}
				TerminatorKind::Drop { place, .. } => match mono(place.ty(body, tcx).ty) {
					Ok(ty) => self.drop(ty),
					Err(_) => Effects::default(),
				},
				// An assertion that fails panics, which runs the panic hook.
				TerminatorKind::Assert { .. }
				| TerminatorKind::InlineAsm { .. }
				| TerminatorKind::Yield { .. }
				| TerminatorKind::CoroutineDrop
				| TerminatorKind::UnwindResume
				| TerminatorKind::UnwindTerminate(_) => Effects::default(),
			};
			// The same copy, lowered to a statement.
			let copies = data.statements.iter().any(|statement| {
				matches!(
					&statement.kind,
					StatementKind::Intrinsic(intrinsic)
						if matches!(&**intrinsic, NonDivergingIntrinsic::CopyNonOverlapping(copy) if copy.count.constant().is_none())
				)
			});
			effects.include(callee);
			if !effects.no_foreign_callback {
				return Effects::default();
			}
			if copies {
				effects.unbounded();
			}
		}
		// A static is shared state beyond the handle's borrow, which is a leaf's only one.
		let mut statics = Statics {
			tcx,
			found: false,
			thread_local: false,
		};
		for (block, data) in blocks.iter_enumerated() {
			if !data.is_cleanup && reached(block) {
				statics.visit_basic_block_data(block, data);
			}
		}
		if statics.thread_local {
			return Effects::default();
		}
		effects.leaf &= !statics.found;
		effects
	}

	/// Even a handle for a value without drop glue frees its own allocation.
	pub(crate) fn trivial_drop(&self, ty: Ty<'tcx>) -> bool {
		self.system && !ty.has_param() && self.drop(self.tcx.erase_and_anonymize_regions(ty)).drop_safe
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
			.filter(|(_, effects)| effects.is_some_and(|effects| effects.no_foreign_callback))
			.map(|(&instance, _)| instance)
			.collect()
	}
}

/// Finds a use of a static, or of a thread local.
struct Statics<'tcx> {
	tcx: TyCtxt<'tcx>,
	found: bool,
	thread_local: bool,
}

impl<'tcx> Visitor<'tcx> for Statics<'tcx> {
	fn visit_const_operand(&mut self, constant: &mir::ConstOperand<'tcx>, _: Location) {
		self.found |= constant.check_static_ptr(self.tcx).is_some();
	}

	fn visit_rvalue(&mut self, rvalue: &Rvalue<'tcx>, location: Location) {
		self.thread_local |= matches!(rvalue, Rvalue::ThreadLocalRef(_));
		self.super_rvalue(rvalue, location);
	}
}
