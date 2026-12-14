//! Walk concrete and polymorphic bodies together. A conditional edge is never a leaf
//! in a concrete caller's graph, which has its own instance of the generic function.
use crate::roots::Roots;
use rust2_driver::reach::{Expansion, Graph, Node};
use rustc_attr_ir::LangItem;
use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def::DefKind;
use rustc_middle::mir::visit::Visitor;
use rustc_middle::mir::{self, AggregateKind, CastKind, Rvalue, StatementKind, TerminatorKind};
use rustc_middle::ty::adjustment::PointerCoercion;
use rustc_middle::ty::{self, Instance, InstanceKind, ShimKind, Ty, TyCtxt, TypeVisitableExt, TypingEnv};
use rustc_span::{Span, def_id::DefId};

pub(crate) fn check<'tcx>(tcx: TyCtxt<'tcx>, roots: Roots<'tcx>, verbose: bool) {
	let mut failures = FxHashMap::default();
	let library = tcx.entry_fn(()).is_none();
	let mut obligations = FxHashSet::default();
	let graph = Graph::walk(
		tcx,
		roots.keys().copied().collect(),
		"rust2-pure",
		|s| s,
		|at, node| {
			let id = node.def_id();
			let leaf = Expansion::Resolved(Vec::new());
			if rustc_attr_ir::find_attr!(
				tcx,
				id,
				Lang(
					LangItem::BeginPanic
						| LangItem::PanicImpl
						| LangItem::PanicFmt
						| LangItem::PanicDisplay
						| LangItem::PanicNounwind
				)
			) {
				return leaf;
			}
			if tcx.is_foreign_item(id) {
				let name = tcx
					.codegen_fn_attrs(id)
					.symbol_name
					.unwrap_or_else(|| tcx.item_name(id));
				if !allowed(name.as_str()) {
					failures.insert(at, (tcx.def_span(id), format!("foreign import `{name}`")));
				}
				return leaf;
			}
			let (instance, env) = match node {
				Node::Fn(instance) => (instance, TypingEnv::fully_monomorphized()),
				Node::Generic(instance, env) => (instance, env),
				Node::Static(_) => return Expansion::Mir,
			};
			if matches!(instance.def, InstanceKind::Item(_)) {
				if matches!(tcx.def_kind(id), DefKind::Ctor(..)) {
					return leaf;
				}
				if let Some((span, reason)) = crate::audit::reason(tcx, id) {
					if verbose {
						tcx.dcx()
							.span_note(span, format!("rust2-pure: trusting {instance}: {reason}"));
					}
					return leaf;
				}
				if !tcx.is_mir_available(id) {
					failures.insert(at, (tcx.def_span(id), format!("missing MIR for {instance}")));
					return leaf;
				}
			}
			let mut scan = Scan {
				tcx,
				instance,
				env,
				calls: vec![],
				failure: None,
				obligations: library.then_some(&mut obligations),
			};
			scan.body();
			if let Some(failure) = scan.failure {
				failures.insert(at, failure);
			}
			if instance.args.has_param() {
				Expansion::Calls(scan.calls)
			} else if !scan.calls.is_empty() {
				Expansion::MirAnd(scan.calls)
			} else {
				Expansion::Mir
			}
		},
	);
	let mut parents = vec![vec![]; graph.nodes.len()];
	for (caller, edges) in graph.edges.iter().enumerate() {
		for &(callee, span) in edges {
			parents[callee].push((caller, span));
		}
	}
	// Propagate witnesses back to every exposing root once, in breadth-first
	// order. Prefer a concrete host operation over error reporting on its
	// failure path, and either over other refusals.
	let mut next = FxHashMap::default();
	let mut reached = FxHashSet::default();
	for priority in 0..3 {
		let mut queue = std::collections::VecDeque::new();
		for (at, node) in graph.nodes.iter().enumerate() {
			if !failures.contains_key(&at) {
				continue;
			}
			let id = node.def_id();
			let rank = if !tcx.is_foreign_item(id) {
				2
			} else if matches!(
				tcx.item_name(id).as_str(),
				"abort" | "write" | "__error" | "__errno_location"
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
	for (root, paths) in roots.values().enumerate() {
		if !reached.contains(&root) {
			continue;
		}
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
		let (site, reason) = &failures[&at];
		for (name, span) in paths {
			let mut err = tcx
				.dcx()
				.struct_span_err(*span, format!("rust2-pure: `{name}` reaches {reason}"));
			for step in &path {
				err.note(step.clone());
			}
			err.span_note(*site, reason.clone());
			err.emit();
		}
	}
}

fn allowed(name: &str) -> bool {
	matches!(
		name,
		"__rust_alloc"
			| "__rust_alloc_zeroed"
			| "__rust_dealloc"
			| "__rust_realloc"
			| "__rust_alloc_error_handler"
			| rustc_ast::expand::allocator::NO_ALLOC_SHIM_IS_UNSTABLE
	) || matches!(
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
	)
}

struct Scan<'a, 'tcx> {
	tcx: TyCtxt<'tcx>,
	instance: Instance<'tcx>,
	calls: Vec<(Node<'tcx>, Span)>,
	failure: Option<(Span, String)>,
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
				self.obligation(tcx.def_span(instance.def_id()), format!("dynamic drop of {ty} is pure"));
				return;
			}
			InstanceKind::Shim(ShimKind::DropGlue(id, Some(ty))) if generic && !ty.is_coroutine() => {
				glue = rustc_mir_transform::build_drop_shim(tcx, id, Some(ty), self.env);
				&glue
			}
			_ => tcx.instance_mir(instance.def),
		};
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
				TerminatorKind::InlineAsm { .. } => self.failure = Some((span, "unaudited asm!".into())),
				TerminatorKind::Call { func, .. } | TerminatorKind::TailCall { func, .. } => {
					let ty = self.subst(func.ty(body, tcx));
					match *ty.kind() {
						ty::FnDef(id, args) => self.call(id, args.skip_binder(), span),
						ty::FnPtr(..) => self.obligation(span, format!("function pointer `{ty}` is pure")),
						_ => self.failure = Some((span, format!("unresolved call to {ty}"))),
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
							_ => self.failure = Some((span, "unresolved callable aggregate".into())),
						}
					}
					// rustc collects these casts itself for monomorphic instances.
					Rvalue::Cast(CastKind::PointerCoercion(coercion, _), op, to) if generic => {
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
						self.failure = Some((span, format!("unresolved unsizing of {source} to {target}")));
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
		if let Some(seen) = &mut self.obligations
			&& self.instance.def_id().is_local()
			&& seen.insert((span, what.clone()))
		{
			self.tcx.dcx().span_note(span, format!("conditional: pure if {what}"));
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
				InstanceKind::Virtual(..) => self.obligation(span, format!("dynamic call `{target}` is pure")),
				InstanceKind::LlvmIntrinsic(_) => {
					let name = tcx
						.codegen_fn_attrs(id)
						.symbol_name
						.unwrap_or_else(|| tcx.item_name(id));
					if !simd(name.as_str()) {
						self.failure = Some((span, format!("LLVM import {name}")));
					}
				}
				InstanceKind::Intrinsic(_) => {}
				_ if self.instance.args.has_param() => self.edge(target, span),
				_ => {}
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
					self.obligation(span, format!("dynamic call `{ty}::{}` is pure", tcx.item_name(id)));
				} else {
					self.obligation(span, format!("`{ty}: {tr}` is pure ({ty}::{})", tcx.item_name(id)));
				}
			}
			_ => self.failure = Some((span, format!("unresolved call to {}", tcx.def_path_str(id)))),
		}
	}
}

impl<'tcx> Visitor<'tcx> for Scan<'_, 'tcx> {
	fn visit_const_operand(&mut self, constant: &mir::ConstOperand<'tcx>, _: mir::Location) {
		// A captureless closure passed to e.g. Iterator::map is a ZST
		// constant instead of an aggregate in optimized MIR.
		if let ty::Closure(id, args) | ty::CoroutineClosure(id, args) = *self.subst(constant.const_.ty()).kind() {
			self.edge(Instance::new_raw(id, args), constant.span);
		}
		if !self.instance.args.has_param() {
			return;
		}
		let tcx = self.tcx;
		if let Some(id) = constant.check_static_ptr(tcx) {
			self.calls.push((Node::Static(id), constant.span));
		} else if constant.const_.ty().is_fn_ptr() {
			let operand = self
				.instance
				.instantiate_mir(tcx, ty::EarlyBinder::bind(tcx, constant.const_));
			match operand.eval(tcx, self.env, constant.span) {
				Ok(value) => self
					.calls
					.push((crate::roots::pointer(tcx, value, constant.span), constant.span)),
				Err(mir::interpret::ErrorHandled::TooGeneric(_)) => {
					self.obligation(constant.span, "the supplied constant function pointer is pure".into())
				}
				Err(err) => err.emit_note(tcx),
			}
		}
	}
}

fn simd(name: &str) -> bool {
	if matches!(name, "llvm.x86.sse.ldmxcsr" | "llvm.x86.sse.stmxcsr") {
		return false;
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
