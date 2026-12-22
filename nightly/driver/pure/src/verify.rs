//! Walk concrete and polymorphic bodies together. A conditional edge is never a leaf
//! in a concrete caller's graph, which has its own instance of the generic function.
mod panic;
mod resource;
use crate::lints::{self, Kind, Kinds};
use crate::{audit::Effect, roots::Roots};
use panic::{Bodies, Body, Event, Place, Use};
use rust2_driver::reach::{self, Expansion, Graph, Node};
use rust2_driver::trust;
use rustc_attr_ir::LangItem;
use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def::DefKind;
use rustc_index::IndexVec;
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
	let mut bodies = Bodies::default();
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
			// Core emits this helper behind ub_checks(), which is false
			// for this compilation but only folded during codegen.
			if effect != Effect::Impure && function && core(tcx, id) {
				let path = tcx.def_path_str(id);
				if path.ends_with("::precondition_check") {
					return leaf;
				}
			}
			if let Some(kind) = entry(tcx, id)
				&& (effect != Effect::Impure || starts_panic(tcx, id))
			{
				if panic {
					bodies.entries.insert(at, kind);
					bodies.nodes.insert(at, Body::leaf(tcx.def_span(id), kind, None));
				}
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
				if panic {
					let body = Body::leaf(tcx.def_span(id), Kind::Unproven, Some(import));
					bodies.nodes.insert(at, body);
				} else {
					failures.insert(at, vec![(tcx.def_span(id), import)]);
				}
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
					let reason = format!("missing MIR for {instance}");
					if panic {
						let body = Body::leaf(tcx.def_span(id), Kind::Unproven, Some(reason));
						bodies.nodes.insert(at, body);
					} else {
						failures.insert(at, vec![(tcx.def_span(id), reason)]);
					}
					return leaf;
				}
			}
			let mut scan = Scan {
				tcx,
				instance,
				env,
				found: Body::default(),
				place: Place::NONE,
				doomed: false,
				failures: vec![],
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
			if !scan.failures.is_empty() {
				failures.insert(at, scan.failures);
			}
			let calls: Vec<_> = (scan.found.uses.iter()).map(|used| (used.target, used.span)).collect();
			if panic {
				bodies.nodes.insert(at, scan.found);
			}
			if instance.args.has_param() {
				Expansion::Calls(calls)
			} else if !calls.is_empty() {
				// rustc collects direct calls in concrete bodies. The extra
				// edges here are values, even if the same target is also called.
				Expansion::MirAnd(calls)
			} else {
				Expansion::Mir
			}
		},
	);
	if panic {
		return panic::report(tcx, &graph, &bodies, &roots, check);
	}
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
				let rank = if !tcx.is_foreign_item(id) {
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
	let (violated, violation_steps) = witnesses(&|at| violations.contains_key(&at));
	for (root, paths) in roots.values().enumerate() {
		if !violated.contains(&root) && !opaque.contains(&root) {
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
		for path_to in paths {
			let mut err = tcx
				.dcx()
				.struct_span_err(path_to.span, format!("rust2-pure: `{}` reaches {reason}", path_to.name));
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

fn core(tcx: TyCtxt<'_>, id: DefId) -> bool {
	id.krate == tcx.require_lang_item(LangItem::Sized, tcx.def_span(id)).krate
}

/// Whether the compiler itself calls `id` to panic.
fn starts_panic(tcx: TyCtxt<'_>, id: DefId) -> bool {
	matches!(tcx.def_kind(id), DefKind::Fn | DefKind::AssocFn)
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
		)
}

/// The kind of panic that calling `id` starts, if std panics through it.
fn entry(tcx: TyCtxt<'_>, id: DefId) -> Option<Kind> {
	if !matches!(tcx.def_kind(id), DefKind::Fn | DefKind::AssocFn) {
		return None;
	}
	let alloc = || tcx.crate_name(id.krate).as_str() == "alloc" && trust::sysroot(tcx, id.krate);
	if !starts_panic(tcx, id) && !core(tcx, id) && !alloc() {
		return None;
	}
	let path = tcx.def_path_str(id);
	let starts = starts_panic(tcx, id)
		|| core(tcx, id)
			&& (path.starts_with("core::panicking::")
				|| path == "core::str::slice_error_fail"
				|| path.starts_with("core::num::imp::overflow_panic::")
				|| path.starts_with("core::slice::index::slice_") && path.ends_with("_fail")
				|| path.ends_with("::unwrap_failed")
				|| path.ends_with("::expect_failed"))
		|| alloc() && path.ends_with("::capacity_overflow");
	starts.then(|| Kind::of(&path))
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
	found: Body<'tcx>,
	/// Whose levels cover the code being scanned.
	place: Place,
	/// Every path from the block being scanned panics.
	doomed: bool,
	failures: Vec<(Span, String)>,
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
		self.blocks(body, true);
	}

	/// Whether calling `func` ends the block's path in a panic.
	fn panics(&self, body: &mir::Body<'tcx>, term: &mir::Terminator<'tcx>) -> bool {
		let TerminatorKind::Call { func, target: None, .. } = &term.kind else {
			return false;
		};
		matches!(*func.ty(body, self.tcx).kind(), ty::FnDef(id, _) if entry(self.tcx, id).is_some())
	}

	/// The blocks that every path leads from to a panic. What they hold rather than call, such as
	/// how to format the message, only panic handling can run.
	fn doomed(&self, body: &mir::Body<'tcx>) -> FxHashSet<mir::BasicBlock> {
		let mut doomed = FxHashSet::default();
		let blocks = &body.basic_blocks;
		let mut queue: Vec<_> = blocks
			.indices()
			.filter(|&at| self.panics(body, blocks[at].terminator()))
			.collect();
		while let Some(at) = queue.pop() {
			if doomed.insert(at) {
				for &from in &blocks.predecessors()[at] {
					if blocks[from].terminator().successors().all(|to| doomed.contains(&to)) {
						queue.push(from);
					}
				}
			}
		}
		doomed
	}

	/// The levels that cover each scope of `body`: this crate's own, or those its crate recorded.
	fn places(&self, body: &mir::Body<'tcx>) -> IndexVec<mir::SourceScope, Place> {
		let marks = lints::marks(body);
		let place = |scope: mir::SourceScope| match scope.lint_root(&body.source_scopes) {
			Some(node) => Place::Owned(node),
			None => {
				let accepted = lints::marked(body, &marks, scope).map(|kinds| kinds.keys().copied().collect());
				Place::Elsewhere(accepted.unwrap_or(Kinds::NONE), scope)
			}
		};
		body.source_scopes.indices().map(place).collect()
	}

	/// Scan `body`, placing each site in it, or all where the promoted constant is used.
	fn blocks(&mut self, body: &mir::Body<'tcx>, placed: bool) {
		let tcx = self.tcx;
		let instance = self.instance;
		let generic = instance.args.has_param();
		let blocks = if generic {
			mir::traversal::reachable_as_bitset(body)
		} else {
			mir::traversal::mono_reachable_as_bitset(body, tcx, instance)
		};
		let panic = self.effect == Effect::Panic;
		let (doomed, places) = if panic && placed {
			(self.doomed(body), self.places(body))
		} else {
			Default::default()
		};
		for block in blocks.iter() {
			let data = &body[block];
			let term = data.terminator();
			let span = term.source_info.span;
			self.doomed = doomed.contains(&block);
			self.enter(&places, term.source_info);
			match &term.kind {
				TerminatorKind::Assert { msg, .. } if panic => {
					use mir::AssertKind::*;
					let kind = match **msg {
						BoundsCheck { .. } => Kind::Bounds,
						Overflow(..) | OverflowNeg(..) => Kind::Overflow,
						DivisionByZero(..) | RemainderByZero(..) => Kind::Division,
						_ => Kind::Explicit,
					};
					self.event(span, kind, None);
				}
				TerminatorKind::InlineAsm { .. } => self.fail(span, "unaudited asm!".into()),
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
									Err(reason) => self.fail(span, reason),
									_ if !trust::sysroot(tcx, id.krate) => {
										self.fail(span, "foreign import `syscall`".into())
									}
									_ => {}
								}
							}
							// rustc already follows direct concrete calls. Still classify
							// virtual calls and LLVM intrinsics at their use site.
							if let Some(target) = self.resolve(id, args.skip_binder(), span) {
								// The mono collector keeps only one span per callee, where a panic
								// needs each call's own.
								if generic || panic {
									self.edge(target, span, false);
								}
							}
						}
						ty::FnPtr(..) => self.obligation(span, format!("function pointer `{ty}`")),
						_ => self.fail(span, format!("unresolved call to {ty}")),
					}
				}
				TerminatorKind::Drop { place, .. } if generic || panic => {
					self.drop_target(self.subst(place.ty(body, tcx).ty), span, false)
				}
				_ => {}
			}
			self.visit_terminator(term, body.terminator_loc(block));
			for (statement_index, stmt) in data.statements.iter().enumerate() {
				self.enter(&places, stmt.source_info);
				self.visit_statement(stmt, mir::Location { block, statement_index });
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
								self.edge(Instance::new_raw(id, args), span, true)
							}
							_ => self.fail(span, "unresolved callable aggregate".into()),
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
								self.edge(Instance::new_raw(id, args), span, true)
							}
							_ => {}
						}
					}
					Rvalue::ThreadLocalRef(id) if generic || panic => self.hold(Node::Static(*id), span, true),
					_ => {}
				}
			}
		}
	}

	/// Move to code in `info`'s scope. A promoted constant stays where it is used.
	fn enter(&mut self, places: &IndexVec<mir::SourceScope, Place>, info: mir::SourceInfo) {
		if let Some(&place) = places.get(info.scope) {
			self.place = place;
		}
	}

	fn event(&mut self, span: Span, kind: Kind, what: Option<String>) {
		let place = self.place;
		self.found.events.push(Event {
			span,
			place,
			kind,
			what,
		});
	}

	/// Record an operation whose effect is unknown.
	fn fail(&mut self, span: Span, reason: String) {
		if self.effect == Effect::Panic {
			self.event(span, Kind::Unproven, Some(reason));
		} else {
			self.failures.push((span, reason));
		}
	}

	fn hold(&mut self, target: Node<'tcx>, span: Span, value: bool) {
		if self.doomed && value {
			self.found.unused.insert(target);
			return;
		}
		let place = self.place;
		self.found.uses.push(Use {
			span,
			place,
			target,
			value,
		});
	}

	fn edge(&mut self, target: Instance<'tcx>, span: Span, value: bool) {
		let node = if target.args.has_param() {
			Node::Generic(target, self.env)
		} else {
			Node::Fn(target)
		};
		// Describing a message's argument formats nothing yet.
		let describes = self.doomed
			&& (self.tcx.inherent_impl_of_assoc(target.def_id()))
				.and_then(|imp| self.tcx.type_of(imp).skip_binder().ty_adt_def())
				.is_some_and(|adt| self.tcx.is_lang_item(adt.did(), LangItem::FormatArgument));
		self.hold(node, span, value || describes);
	}

	fn drop_target(&mut self, ty: Ty<'tcx>, span: Span, value: bool) {
		let drop = self.tcx.require_lang_item(LangItem::DropGlue, span);
		if let Some(target) = self.resolve(drop, self.tcx.mk_args(&[ty.into()]), span) {
			self.edge(target, span, value);
		}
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
						self.fail(span, format!("unresolved unsizing of {source} to {target}"));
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
		self.drop_target(source, span, true);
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
			self.fail(span, format!("unverified indirect operation: {what}"));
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

	/// Hold a callable value.
	fn call(&mut self, id: DefId, args: ty::GenericArgs<'tcx>, span: Span) {
		if let Some(target) = self.resolve(id, args, span) {
			self.edge(target, span, true);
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
						self.fail(span, format!("LLVM import {name}"));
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
				InstanceKind::Intrinsic(id) => self.fail(span, format!("unaudited intrinsic `{}`", tcx.item_name(id))),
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
			_ => self.fail(span, format!("unresolved call to {}", tcx.def_path_str(id))),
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
				return self.edge(Instance::new_raw(id, args), span, true);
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
				Ok(value) => reach::constant(tcx, value, |node| self.hold(node, span, true)),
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
				self.blocks(&tcx.promoted_mir(uv.def)[index], false);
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
