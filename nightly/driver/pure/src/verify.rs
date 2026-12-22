//! Walk concrete and polymorphic bodies together. A conditional edge is never a leaf
//! in a concrete caller's graph, which has its own instance of the generic function.
mod resource;
mod traps;
use crate::proof::Trap;
use crate::{audit::Effect, roots::Roots};
use rust2_driver::reach::{self, Expansion, Graph, Node};
use rust2_driver::trust;
use rustc_attr_ir::LangItem;
use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def::DefKind;
use rustc_middle::mir::visit::Visitor;
use rustc_middle::mir::{self, AggregateKind, CastKind, Rvalue, StatementKind, TerminatorKind};
use rustc_middle::ty::adjustment::PointerCoercion;
use rustc_middle::ty::{self, Instance, InstanceKind, ShimKind, Ty, TyCtxt, TypeVisitableExt, TypingEnv};
use rustc_span::{Span, def_id::DefId};

pub(crate) fn check<'tcx>(tcx: TyCtxt<'tcx>, roots: Roots<'tcx>, effect: Effect, check: &crate::Check) {
	let panic = effect == Effect::Panic;
	let verbose = check.key.contains("--verbose");
	let closed =
		!check.key.contains("--allow-impure") && !check.key.contains("--annotated-only") && tcx.entry_fn(()).is_some();
	let mut sites = traps::Sites::default();
	let mut values = FxHashSet::default();
	let mut violations = FxHashMap::default();
	let mut failures = FxHashMap::default();
	let mut syscalls = FxHashSet::default();
	let mut obligations = FxHashSet::default();
	let custom = trust::global_allocator(tcx);
	let audited = |id| {
		let audit = crate::audit::reason(tcx, id, effect);
		if verbose && let Some((span, reason)) = audit {
			let path = tcx.def_path_str(id);
			tcx.dcx()
				.span_note(span, format!("rust2-pure: trusting {path}: {reason}"));
		}
		audit.is_some()
	};
	let graph = Graph::walk(
		tcx,
		roots.keys().copied().collect(),
		"rust2-pure",
		|s| s,
		|at, node| {
			let id = node.def_id();
			let leaf = Expansion::Resolved(Vec::new());
			let kind = tcx.def_kind(id);
			let function = matches!(kind, DefKind::Fn | DefKind::AssocFn);
			// Core emits these helpers behind ub_checks(), which is false
			// for this compilation but only folded during codegen.
			if effect != Effect::Impure
				&& function
				&& id.krate == tcx.require_lang_item(LangItem::Sized, tcx.def_span(id)).krate
			{
				let path = tcx.def_path_str(id);
				if path.ends_with("::precondition_check") {
					return leaf;
				}
				if path.starts_with("core::panicking::")
					|| path == "core::str::slice_error_fail"
					|| path.starts_with("core::num::imp::overflow_panic::")
					|| path.starts_with("core::slice::index::slice_") && path.ends_with("_fail")
					|| path.ends_with("::unwrap_failed")
					|| path.ends_with("::expect_failed")
				{
					if panic {
						sites.helpers.insert(at, Trap::classify(&path).unwrap_or(Trap::Other));
					}
					return leaf;
				}
			}
			if function
				&& rustc_attr_ir::find_attr!(
					tcx,
					id,
					Lang(
						LangItem::BeginPanic
							| LangItem::PanicBoundsCheck
							| LangItem::PanicImpl
							| LangItem::PanicFmt
							| LangItem::PanicDisplay
							| LangItem::PanicNounwind
					)
				) {
				if panic {
					sites
						.helpers
						.insert(at, Trap::classify(&tcx.def_path_str(id)).unwrap_or(Trap::Explicit));
				}
				return leaf;
			}
			if panic
				&& function
				&& tcx.crate_name(id.krate).as_str() == "alloc"
				&& tcx.def_path_str(id).ends_with("::capacity_overflow")
			{
				sites.helpers.insert(at, Trap::Capacity);
				return leaf;
			}
			if tcx.is_foreign_item(id) {
				if function && audited(id) {
					return leaf;
				}
				let name = symbol_name(tcx, id);
				let symbol = name.as_str();
				let import = format!("foreign import `{name}`");
				if resource::import(symbol) == Some(effect) {
					violations.insert(at, (tcx.def_span(id), import));
					return leaf;
				}
				if trust::sysroot(tcx, id.krate) {
					if matches!(effect, Effect::Impure | Effect::Panic)
						&& trust::allocator_shim(symbol)
						&& let Some(krate) = custom
					{
						if let Some(method) = trust::allocator_method(tcx, krate, symbol) {
							return Expansion::Resolved(vec![Node::defined(tcx, method)]);
						}
					} else if allowed(symbol, effect) {
						return leaf;
					}
				}
				failures.insert(at, vec![(tcx.def_span(id), import)]);
				return leaf;
			}
			let (instance, env) = match node {
				Node::Fn(instance) => (instance, TypingEnv::fully_monomorphized()),
				Node::Generic(instance, env) => (instance, env),
				Node::Static(_) => return Expansion::Mir,
			};
			if matches!(instance.def, InstanceKind::Item(_)) {
				if matches!(kind, DefKind::Ctor(..)) {
					return leaf;
				}
				if function && audited(id) {
					return leaf;
				}
				// Constants have CTFE bodies even when no runtime MIR is encoded.
				if !matches!(kind, DefKind::AssocConst | DefKind::Const | DefKind::AnonConst)
					&& !tcx.is_mir_available(id)
				{
					failures.insert(at, vec![(tcx.def_span(id), format!("missing MIR for {instance}"))]);
					return leaf;
				}
			}
			let mut scan = Scan {
				tcx,
				instance,
				env,
				calls: vec![],
				direct: vec![],
				failures: vec![],
				assertions: vec![],
				effect,
				violation: None,
				promoted: FxHashSet::default(),
				syscalls: vec![],
				obligations: (!closed).then_some(&mut obligations),
			};
			scan.body();
			syscalls.extend(scan.syscalls.into_iter().map(|(id, span)| (at, id, span)));
			if let Some(site) = scan.violation {
				violations.insert(at, site);
			}
			if !scan.assertions.is_empty() {
				sites.assertions.insert(at, scan.assertions);
			}
			if !scan.failures.is_empty() {
				failures.insert(at, scan.failures);
			}
			if instance.args.has_param() {
				Expansion::Calls(scan.calls)
			} else if !scan.calls.is_empty() || !scan.direct.is_empty() {
				// rustc collects direct calls in concrete bodies. The extra
				// edges here are values, even if the same target is also called.
				if panic {
					values.extend(scan.calls.iter().map(|&(target, _)| (at, target)));
					scan.calls.extend(scan.direct);
				}
				Expansion::MirAnd(scan.calls)
			} else {
				Expansion::Mir
			}
		},
	);
	let ir = std::cell::OnceCell::new();
	let proven = std::cell::OnceCell::new();
	let mut parents = vec![vec![]; graph.nodes.len()];
	for (caller, edges) in graph.edges.iter().enumerate() {
		for &(callee, span) in edges {
			// A direct syscall has a caller-local verdict. Keep the shared
			// foreign node opaque for re-exports and address-taken uses.
			if !syscalls.contains(&(caller, graph.nodes[callee].def_id(), span)) {
				parents[callee].push((caller, span));
			}
		}
	}
	// Propagate witnesses back to every exposing root once, in breadth-first
	// order. Prefer a concrete host operation over error reporting on its
	// failure path, and either over other refusals.
	let witnesses = |sites: &dyn Fn(usize) -> bool| {
		let mut next = FxHashMap::default();
		let mut reached = FxHashSet::default();
		for priority in 0..3 {
			let mut queue = std::collections::VecDeque::new();
			for (at, node) in graph.nodes.iter().enumerate() {
				if !sites(at) {
					continue;
				}
				let id = node.def_id();
				let rank = if panic || !tcx.is_foreign_item(id) {
					2
				} else if matches!(
					tcx.item_name(id).as_str(),
					"abort" | "write" | "__error" | "__errno_location" | "__rust_alloc_error_handler"
				) {
					1
				} else {
					0
				};
				if rank == priority && reached.insert(at) {
					queue.push_back(at);
				}
			}
			while let Some(child) = queue.pop_front() {
				for &(parent, call) in &parents[child] {
					if reached.insert(parent) {
						next.insert(parent, (child, call));
						queue.push_back(parent);
					}
				}
			}
		}
		(reached, next)
	};
	let (opaque, other_steps) = witnesses(&|at| failures.contains_key(&at));
	let (violated, violation_steps) = witnesses(&|at| {
		violations.contains_key(&at) || sites.assertions.contains_key(&at) || sites.helpers.contains_key(&at)
	});
	// A constructor can erase a zero-sized callable or copy a whole
	// callback table without executing its contents. Only MIR sees these
	// edges. Keep them local to the caller that exposed the value.
	let (deferred, _) = witnesses(&|at| {
		violated.contains(&at)
			&& (matches!(graph.nodes[at], Node::Static(_))
				|| graph.edges[at]
					.iter()
					.any(|&(target, _)| violated.contains(&target) && values.contains(&(at, graph.nodes[target]))))
	});
	for (root, paths) in roots.values().enumerate() {
		if !violated.contains(&root) && !opaque.contains(&root) {
			continue;
		}
		if panic {
			let mut report = None;
			if !check.key.contains("--no-llvm-proof")
				&& !deferred.contains(&root)
				&& !opaque.contains(&root)
				&& let Node::Fn(instance) = graph.nodes[root]
				&& instance.def_id().is_local()
			{
				let module = ir.get_or_init(|| {
					crate::proof::compile(tcx, &check.args).map_err(|error| tcx.dcx().span_err(paths[0].1, error))
				});
				if let Ok(module) = module {
					// LLVM only declares what another crate or the allocator shim defines.
					let proven = proven.get_or_init(|| {
						let safe = graph.nodes.iter().enumerate();
						safe.filter(|(at, _)| !violated.contains(at) && !opaque.contains(at))
							.filter_map(|(_, node)| match node {
								Node::Fn(instance) => Some(tcx.symbol_name(*instance).name),
								_ => None,
							})
							.collect()
					});
					report = Some(module.inspect(tcx.symbol_name(instance).name, proven));
				}
			}
			traps::Diagnostics {
				graph: &graph,
				sites: &sites,
				failures: &failures,
				opaque: &opaque,
				violated: &violated,
			}
			.emit(tcx, root, paths, report, deferred.contains(&root));
			continue;
		}
		let next = if violated.contains(&root) {
			&violation_steps
		} else {
			&other_steps
		};
		let mut at = root;
		let mut path = vec![];
		while let Some(&(child, call)) = next.get(&at) {
			let id = graph.nodes[child].def_id();
			let call = if call.is_dummy() { tcx.def_span(id) } else { call };
			path.push(format!(
				"{} -> {}",
				tcx.sess.source_map().span_to_diagnostic_string(call),
				tcx.def_path_str(id)
			));
			at = child;
		}
		let (site, reason) = if violated.contains(&root) {
			&violations[&at]
		} else {
			failures[&at].last().expect("failure witness")
		};
		for (name, span) in paths {
			let mut err = tcx
				.dcx()
				.struct_span_err(*span, format!("rust2-pure: `{name}` reaches {reason}"));
			if matches!(effect, Effect::Alloc | Effect::Lock) {
				err.note(format!("checking {}", effect.marker()));
			}
			for step in &path {
				err.note(step.clone());
			}
			err.span_note(*site, reason.clone());
			err.emit();
		}
	}
}

fn symbol_name(tcx: TyCtxt<'_>, id: DefId) -> rustc_span::Symbol {
	tcx.codegen_fn_attrs(id)
		.symbol_name
		.unwrap_or_else(|| tcx.item_name(id))
}

/// Whether `effect` cannot come from the sysroot's import `name`. Running out of memory is
/// outside every guarantee, whatever handles it.
fn allowed(name: &str, effect: Effect) -> bool {
	let resource = matches!(effect, Effect::Alloc | Effect::Lock);
	if let Some(kind) = resource::import(name) {
		return kind == Effect::Alloc || resource;
	}
	match name {
		rustc_ast::expand::allocator::NO_ALLOC_SHIM_IS_UNSTABLE => true,
		"__errno_location" | "__error" => resource,
		"__rust_panic_cleanup" | "__rust_start_panic" => effect != Effect::Panic,
		_ => matches!(
			name.strip_suffix('f').unwrap_or(name),
			"sin"
				| "cos"
				| "tan"
				| "asin"
				| "acos"
				| "atan"
				| "atan2"
				| "sinh"
				| "cosh"
				| "tanh"
				| "asinh"
				| "acosh"
				| "atanh"
				| "sqrt"
				| "cbrt"
				| "exp"
				| "exp2"
				| "expm1"
				| "log"
				| "log10"
				| "log2"
				| "log1p"
				| "pow"
				| "hypot"
				| "_hypot"
				| "fmod"
				| "floor"
				| "ceil"
				| "round"
				| "trunc"
				| "fabs"
				| "copysign"
				| "fma"
				| "fmin"
				| "fmax"
		),
	}
}

struct Scan<'a, 'tcx> {
	tcx: TyCtxt<'tcx>,
	instance: Instance<'tcx>,
	promoted: FxHashSet<mir::UnevaluatedConst<'tcx>>,
	syscalls: Vec<(DefId, Span)>,
	calls: Vec<(Node<'tcx>, Span)>,
	direct: Vec<(Node<'tcx>, Span)>,
	failures: Vec<(Span, String)>,
	assertions: Vec<(Span, Trap)>,
	effect: Effect,
	violation: Option<(Span, String)>,
	env: TypingEnv<'tcx>,
	obligations: Option<&'a mut FxHashSet<(Span, String)>>,
}

impl<'tcx> Scan<'_, 'tcx> {
	fn body(&mut self) {
		let tcx = self.tcx;
		let instance = self.instance;
		let generic = instance.args.has_param();
		let glue;
		let body = match instance.def {
			InstanceKind::Shim(ShimKind::DropGlue(_, None)) => return,
			InstanceKind::Shim(ShimKind::DropGlue(_, Some(ty))) if ty.is_trait() => {
				self.obligation(tcx.def_span(instance.def_id()), format!("dynamic drop of {ty}"));
				return;
			}
			InstanceKind::Shim(ShimKind::DropGlue(id, Some(ty))) if generic && !ty.is_coroutine() => {
				glue = rustc_mir_transform::build_drop_shim(tcx, id, Some(ty), self.env);
				&glue
			}
			_ => tcx.instance_mir(instance.def),
		};
		self.blocks(body);
	}

	fn blocks(&mut self, body: &mir::Body<'tcx>) {
		let tcx = self.tcx;
		let instance = self.instance;
		let generic = instance.args.has_param();
		let blocks = if generic {
			mir::traversal::reachable_as_bitset(body)
		} else {
			mir::traversal::mono_reachable_as_bitset(body, tcx, instance)
		};
		for block in blocks.iter() {
			let data = &body[block];
			let term = data.terminator();
			let span = term.source_info.span;
			match &term.kind {
				TerminatorKind::Assert { msg, .. } if self.effect == Effect::Panic => {
					use mir::AssertKind::*;
					let kind = match **msg {
						BoundsCheck { .. } => Trap::Bounds,
						Overflow(..) | OverflowNeg(..) => Trap::Overflow,
						DivisionByZero(..) | RemainderByZero(..) => Trap::Division,
						_ => Trap::Other,
					};
					self.assertions.push((span, kind));
				}
				TerminatorKind::InlineAsm { .. } => self.failures.push((span, "unaudited asm!".into())),
				TerminatorKind::Call {
					func, args: _operands, ..
				}
				| TerminatorKind::TailCall {
					func, args: _operands, ..
				} => {
					let ty = self.subst(func.ty(body, tcx));
					match *ty.kind() {
						ty::FnDef(id, args) => {
							#[cfg(target_os = "linux")]
							if matches!(self.effect, Effect::Alloc | Effect::Lock)
								&& tcx.is_foreign_item(id)
								&& symbol_name(tcx, id).as_str() == "syscall"
								&& crate::audit::reason(tcx, id, self.effect).is_none()
							{
								self.syscalls.push((id, span));
								let number = _operands.first().and_then(|arg| {
									let mir::Operand::Constant(c) = &arg.node else {
										return None;
									};
									let value = instance.instantiate_mir(tcx, ty::EarlyBinder::bind(tcx, c.const_));
									let scalar = value.try_eval_scalar_int(tcx, self.env)?;
									libc::c_long::try_from(scalar.to_int(scalar.size())).ok()
								});
								match resource::syscall(number) {
									Ok(Some(name)) if self.effect == Effect::Lock => {
										self.violation = Some((span, format!("locking syscall {name}")))
									}
									Err(reason) => self.failures.push((span, reason)),
									_ if !trust::sysroot(tcx, id.krate) => {
										self.failures.push((span, "foreign import `syscall`".into()))
									}
									_ => {}
								}
							}
							// rustc already follows direct concrete calls. Still classify
							// virtual calls and LLVM intrinsics at their use site.
							if let Some(target) = self.resolve(id, args.skip_binder(), span) {
								if generic {
									self.edge(target, span);
								} else if self.effect == Effect::Panic {
									// The mono collector keeps only one span per callee. Preserve
									// repeated panic calls without treating them as deferred values.
									self.direct.push((Node::Fn(target), span));
								}
							}
						}
						ty::FnPtr(..) => self.obligation(span, format!("function pointer `{ty}`")),
						_ => self.failures.push((span, format!("unresolved call to {ty}"))),
					}
				}
				TerminatorKind::Drop { place, .. } if generic => {
					self.drop_target(self.subst(place.ty(body, tcx).ty), span)
				}
				_ => {}
			}
			self.visit_basic_block_data(block, data);
			for stmt in &data.statements {
				let StatementKind::Assign(assign) = &stmt.kind else {
					continue;
				};
				let span = stmt.source_info.span;
				match &assign.1 {
					// The mono collector follows invocation, but an API can return a
					// closure or future without ever running it itself.
					Rvalue::Aggregate(kind, _)
						if matches!(
							**kind,
							AggregateKind::Closure(..)
								| AggregateKind::Coroutine(..)
								| AggregateKind::CoroutineClosure(..)
						) =>
					{
						match *self.subst(assign.0.ty(body, tcx).ty).kind() {
							ty::Closure(id, args) | ty::Coroutine(id, args) | ty::CoroutineClosure(id, args) => {
								self.edge(Instance::new_raw(id, args), span)
							}
							_ => self.failures.push((span, "unresolved callable aggregate".into())),
						}
					}
					// The collector does not distinguish vtable entries from calls.
					Rvalue::Cast(CastKind::PointerCoercion(coercion, _), op, to)
						if generic || self.effect != Effect::Impure =>
					{
						let source = self.subst(op.ty(body, tcx));
						match (coercion, *source.kind()) {
							(PointerCoercion::Unsize, _) => self.unsize(source, self.subst(*to), span),
							(PointerCoercion::ReifyFnPointer(_), ty::FnDef(id, args)) => {
								self.call(id, args.skip_binder(), span)
							}
							(PointerCoercion::ClosureFnPointer(_), ty::Closure(id, args)) => {
								self.edge(Instance::new_raw(id, args), span)
							}
							_ => {}
						}
					}
					Rvalue::ThreadLocalRef(id) if generic => self.calls.push((Node::Static(*id), span)),
					_ => {}
				}
			}
		}
	}

	fn edge(&mut self, target: Instance<'tcx>, span: Span) {
		let node = if target.args.has_param() {
			Node::Generic(target, self.env)
		} else {
			Node::Fn(target)
		};
		self.calls.push((node, span));
	}

	fn drop_target(&mut self, ty: Ty<'tcx>, span: Span) {
		let drop = self.tcx.require_lang_item(LangItem::DropGlue, span);
		self.call(drop, self.tcx.mk_args(&[ty.into()]), span);
	}

	fn unsize(&mut self, mut source: Ty<'tcx>, mut target: Ty<'tcx>, span: Span) {
		let tcx = self.tcx;
		// Follow the changing pointee through references and smart pointers.
		loop {
			match (*source.kind(), *target.kind()) {
				(ty::Ref(_, s, _) | ty::RawPtr(s, _), ty::Ref(_, t, _) | ty::RawPtr(t, _)) => {
					(source, target) = (s, t);
				}
				(ty::Adt(a, x), ty::Adt(b, y)) if a == b => {
					let mut changes = x.types().zip(y.types()).filter(|(s, t)| s != t);
					let Some(pair) = changes.next() else { return };
					if changes.next().is_some() {
						self.failures
							.push((span, format!("unresolved unsizing of {source} to {target}")));
						return;
					}
					(source, target) = pair;
				}
				_ => break,
			}
		}
		let ty::Dynamic(predicates, _) = *target.kind() else {
			return;
		};
		if source.is_trait() {
			return;
		}
		self.drop_target(source, span);
		let Some(principal) = predicates.principal() else {
			return;
		};
		let tr = principal.with_self_ty(tcx, source);
		for sup in ty::elaborate::supertraits(tcx, tr) {
			let sup = tcx.instantiate_bound_regions_with_erased(sup);
			for &method in tcx.own_existential_vtable_entries(sup.def_id) {
				let args = sup.args.extend_to(tcx, method, |_, _| tcx.lifetimes.re_erased.into());
				if !tcx.instantiate_and_check_impossible_clauses((method, args)) {
					self.call(method, args, span);
				}
			}
		}
	}

	fn obligation(&mut self, span: Span, what: String) {
		if self.effect != Effect::Impure {
			self.failures
				.push((span, format!("unverified indirect operation: {what}")));
		} else if let Some(seen) = &mut self.obligations
			&& self.instance.def_id().is_local()
			&& seen.insert((span, what.clone()))
		{
			self.tcx
				.dcx()
				.span_note(span, format!("conditional: pure if {what} is pure"));
		}
	}

	fn subst(&self, ty: Ty<'tcx>) -> Ty<'tcx> {
		let bound = ty::EarlyBinder::bind(self.tcx, ty);
		if self.instance.args.has_param() {
			self.instance.instantiate_mir(self.tcx, bound)
		} else {
			self.instance.instantiate_mir_and_normalize_erasing_regions(
				self.tcx,
				TypingEnv::fully_monomorphized(),
				bound,
			)
		}
	}

	fn call(&mut self, id: DefId, args: ty::GenericArgs<'tcx>, span: Span) {
		if let Some(target) = self.resolve(id, args, span) {
			self.edge(target, span);
		}
	}

	fn resolve(&mut self, id: DefId, args: ty::GenericArgs<'tcx>, span: Span) -> Option<Instance<'tcx>> {
		let tcx = self.tcx;
		let env = if args.has_param() {
			self.env
		} else {
			TypingEnv::fully_monomorphized()
		};
		// A projection such as T::IntoIter can remain abstract at a public root.
		let target = match tcx.try_normalize_erasing_regions(env, ty::set_aliases_to_non_rigid(tcx, args)) {
			Ok(args) => Instance::try_resolve(tcx, env, id, args),
			Err(_) if tcx.trait_of_assoc(id).is_some() || tcx.is_lang_item(id, LangItem::DropGlue) => Ok(None),
			Err(_) => Instance::try_resolve(tcx, env, id, args),
		};
		match target {
			Ok(Some(target)) => match target.def {
				InstanceKind::Virtual(..) => self.obligation(span, format!("dynamic call `{target}`")),
				InstanceKind::LlvmIntrinsic(_) => {
					let name = symbol_name(tcx, id);
					if !simd(name.as_str()) {
						self.failures.push((span, format!("LLVM import {name}")));
					}
				}
				// Std catches a call it already reified, and otherwise ends the process or
				// asserts what the caller of its unsafe function promised.
				InstanceKind::Intrinsic(id)
					if trust::computes(tcx, id).is_some()
						|| trust::sysroot(tcx, self.instance.def_id().krate)
							&& matches!(
								tcx.item_name(id).as_str(),
								"abort_immediate"
									| "assert_inhabited"
									| "assert_mem_uninitialized_valid"
									| "assert_zero_valid"
									| "catch_unwind"
							) => {}
				InstanceKind::Intrinsic(id) => self
					.failures
					.push((span, format!("unaudited intrinsic `{}`", tcx.item_name(id)))),
				_ => return Some(target),
			},
			Ok(None)
				if args.has_param()
					&& (tcx.trait_of_assoc(id).is_some() || tcx.is_lang_item(id, LangItem::DropGlue)) =>
			{
				let ty = args.type_at(0);
				let tr = tcx
					.trait_of_assoc(id)
					.map(|id| tcx.item_name(id).to_string())
					.unwrap_or_else(|| "Drop".into());
				if ty.is_trait() {
					self.obligation(span, format!("dynamic call `{ty}::{}`", tcx.item_name(id)));
				} else {
					self.obligation(span, format!("`{ty}: {tr}` ({ty}::{})", tcx.item_name(id)));
				}
			}
			_ => self
				.failures
				.push((span, format!("unresolved call to {}", tcx.def_path_str(id)))),
		}
		None
	}
}

impl<'tcx> Visitor<'tcx> for Scan<'_, 'tcx> {
	fn visit_terminator(&mut self, term: &mir::Terminator<'tcx>, location: mir::Location) {
		// Direct calls are resolved in blocks. A function item in any other
		// operand (including an argument) supplies a callable of its own.
		if let TerminatorKind::Call { func, args, .. } | TerminatorKind::TailCall { func, args, .. } = &term.kind
			&& let mir::Operand::Constant(c) = func
			&& matches!(c.const_.ty().kind(), ty::FnDef(..))
		{
			for arg in args {
				self.visit_operand(&arg.node, location);
			}
		} else {
			self.super_terminator(term, location);
		}
	}

	fn visit_const_operand(&mut self, constant: &mir::ConstOperand<'tcx>, _: mir::Location) {
		let span = constant.span;
		match *self.subst(constant.const_.ty()).kind() {
			ty::FnDef(id, args) => return self.call(id, args.skip_binder(), span),
			ty::Closure(id, args) | ty::CoroutineClosure(id, args) => {
				return self.edge(Instance::new_raw(id, args), span);
			}
			_ => {}
		}
		if !self.instance.args.has_param() && self.effect == Effect::Impure {
			return;
		}
		let tcx = self.tcx;
		let operand = self
			.instance
			.instantiate_mir(tcx, ty::EarlyBinder::bind(tcx, constant.const_));
		if !operand.has_param() {
			match operand.eval(tcx, self.env, span) {
				Ok(value) => reach::constant(tcx, value, |node| self.calls.push((node, span))),
				Err(err) => err.emit_note(tcx),
			}
			return;
		}
		let mir::Const::Unevaluated(uv, ty) = operand else {
			return;
		};
		// Promoted callback tables such as RawWakerVTable depend on the
		// caller's substitutions and cannot be evaluated until monomorphization.
		if let Some(index) = uv.promoted {
			if self.promoted.insert(uv) {
				let caller = self.instance;
				self.instance = Instance::new_raw(uv.def, uv.args);
				self.blocks(&tcx.promoted_mir(uv.def)[index]);
				self.instance = caller;
			}
		} else if !ty.is_primitive() {
			// A generic associated constant can itself build a table of callbacks.
			self.call(uv.def, uv.args, span);
		}
	}
}

fn simd(name: &str) -> bool {
	if matches!(name, "llvm.x86.sse.ldmxcsr" | "llvm.x86.sse.stmxcsr") {
		return false;
	}
	if name == "llvm.aarch64.isb" || name.starts_with("llvm.aarch64.crc32") {
		return true;
	}
	[
		"llvm.aarch64.neon.",
		"llvm.aarch64.crypto.",
		"llvm.arm.neon.",
		"llvm.x86.sse.",
		"llvm.x86.sse2.",
		"llvm.x86.sse3.",
		"llvm.x86.ssse3.",
		"llvm.x86.sse41.",
		"llvm.x86.sse42.",
		"llvm.x86.avx",
		"llvm.x86.aesni.",
		"llvm.x86.sha",
		"llvm.x86.pclmulqdq",
	]
	.iter()
	.any(|prefix| name.starts_with(prefix))
}

#[cfg(test)]
mod test;
