//! Walk concrete and polymorphic bodies together. A conditional edge is never a leaf
//! in a concrete caller's graph, which has its own instance of the generic function.
use crate::roots::Roots;
use rust2_driver::reach::{Expansion, Graph, Node};
use rustc_attr_ir::LangItem;
use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def::DefKind;
use rustc_middle::mir::visit::Visitor;
use rustc_middle::mir::{self, Operand, Rvalue, StatementKind, TerminatorKind};
use rustc_middle::ty::{self, Instance, InstanceKind, ShimKind, Ty, TyCtxt, TypeVisitableExt, TypingEnv};
use rustc_span::{Span, def_id::DefId};

pub(crate) fn check<'tcx>(tcx: TyCtxt<'tcx>, roots: Roots<'tcx>, verbose: bool) {
	let mut failures = FxHashMap::default();
	let mut indirect = vec![];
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
			let Node::Fn(instance) = node else {
				return Expansion::Mir;
			};
			if matches!(instance.def, InstanceKind::Item(_)) {
				// A formatting argument packages a formatter for later. Constructing
				// it does not call that function. Actual formatting reaches the
				// indirect call in fmt::write, unless we stop at the panic runtime.
				if tcx.inherent_impl_of_assoc(id).is_some_and(|imp| {
					tcx.type_of(imp)
						.instantiate_identity()
						.skip_norm_wip()
						.ty_adt_def()
						.is_some_and(|adt| tcx.is_lang_item(adt.did(), LangItem::FormatArgument))
				}) && tcx.item_name(id).as_str().starts_with("new_")
				{
					return leaf;
				}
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
			// The panic helpers build Debug vtables for the panic formatter.
			// Walk their actual calls and drops, omitting those unused targets.
			// In particular, Result::unwrap_failed owns and drops the error.
			let manual = instance.args.has_param()
				|| (id.krate == tcx.require_lang_item(LangItem::PanicFmt, tcx.def_span(id)).krate
					&& tcx.opt_item_name(id).is_some_and(|name| {
						matches!(
							name.as_str(),
							"assert_failed" | "assert_matches_failed" | "unwrap_failed"
						)
					}));
			let mut scan = Scan {
				manual,
				tcx,
				instance,
				calls: vec![],
				failure: None,
				at,
				root_count: roots.len(),
				indirect: &mut indirect,
				obligations: &mut obligations,
			};
			scan.body();
			if let Some(failure) = scan.failure {
				failures.insert(at, failure);
			}
			if manual {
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
	let proof = crate::callback::Proof {
		tcx,
		graph: &graph,
		parents: &parents,
		roots: roots.len(),
	};
	for (at, operand, span, reason) in indirect {
		if !proof.known(at, &operand) {
			failures.entry(at).or_insert((span, reason));
		}
	}

	// Propagate witnesses back to every exposing root once, in breadth-first
	// order. Prefer a concrete host operation over error reporting on its
	// failure path, and either over an unresolved call.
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
	for (root, (name, span)) in roots.values().enumerate() {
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
		let mut err = tcx
			.dcx()
			.struct_span_err(*span, format!("rust2-pure: `{name}` reaches {reason}"));
		for step in path {
			err.note(step);
		}
		err.span_note(*site, reason.clone());
		err.emit();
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
	at: usize,
	root_count: usize,
	manual: bool,
	indirect: &'a mut Vec<(usize, Operand<'tcx>, Span, String)>,
	obligations: &'a mut FxHashSet<(Span, String)>,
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
				self.failure = Some((tcx.def_span(instance.def_id()), format!("unresolved drop of {ty}")));
				return;
			}
			InstanceKind::Shim(ShimKind::DropGlue(id, Some(ty))) if generic && !ty.is_coroutine() => {
				glue = rustc_mir_transform::build_drop_shim(tcx, id, Some(ty), TypingEnv::fully_monomorphized());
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
				TerminatorKind::Call { func, args: params, .. }
				| TerminatorKind::TailCall { func, args: params, .. } => {
					let ty = self.subst(func.ty(body, tcx));
					match *ty.kind() {
						ty::FnDef(id, args) => self.call(id, args.skip_binder(), span, params.first().map(|a| &a.node)),
						ty::FnPtr(..) => self.indirect.push((
							self.at,
							func.clone(),
							span,
							format!("unresolved function pointer {ty}"),
						)),
						_ => self.failure = Some((span, format!("unresolved function pointer {ty}"))),
					}
				}
				TerminatorKind::Drop { place, .. } if self.manual => {
					let ty = self.subst(place.ty(body, tcx).ty);
					let drop = tcx.require_lang_item(LangItem::DropGlue, span);
					self.call(drop, tcx.mk_args(&[ty.into()]), span, None);
				}
				_ => {}
			}
			if self.manual {
				self.visit_basic_block_data(block, data);
			}
			// The entry point of an async fn only constructs its future.
			// Its public contract includes the code executed on poll.
			if self.manual
				|| (self.at < self.root_count
					&& matches!(tcx.def_kind(instance.def_id()), DefKind::Fn | DefKind::AssocFn)
					&& tcx.asyncness(instance.def_id()).is_async())
			{
				for stmt in &data.statements {
					let StatementKind::Assign(assign) = &stmt.kind else {
						continue;
					};
					let span = stmt.source_info.span;
					match &assign.1 {
						Rvalue::Aggregate(kind, _) if matches!(**kind, mir::AggregateKind::Coroutine(..)) => {
							if let ty::Coroutine(id, args) = *self.subst(assign.0.ty(body, tcx).ty).kind() {
								self.calls.push((Node::Fn(Instance::new_raw(id, args)), span));
							}
						}
						Rvalue::Cast(_, op, _) if generic => match *self.subst(op.ty(body, tcx)).kind() {
							ty::FnDef(id, args) => self.call(id, args.skip_binder(), span, None),
							ty::Closure(id, args) => self.calls.push((Node::Fn(Instance::new_raw(id, args)), span)),
							_ => {}
						},
						Rvalue::ThreadLocalRef(id) if self.manual => self.calls.push((Node::Static(*id), span)),
						_ => {}
					}
				}
			}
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

	fn call(&mut self, id: DefId, args: ty::GenericArgs<'tcx>, span: Span, receiver: Option<&Operand<'tcx>>) {
		let tcx = self.tcx;
		// The mono collector follows ordinary calls but deliberately omits
		// virtual calls and LLVM intrinsics, which may read clocks or hardware RNG.
		// Codegen assumes projections normalize, but e.g. T::IntoIter on
		// a public root cannot normalize until T is supplied.
		let env = if args.has_param() {
			ty::TypingEnv::new(ty::ParamEnv::empty(), ty::TypingMode::PostAnalysis)
		} else {
			TypingEnv::fully_monomorphized()
		};
		let target = if args.has_param()
			&& (tcx.trait_of_assoc(id).is_some() || tcx.is_lang_item(id, LangItem::DropGlue))
			&& tcx
				.try_normalize_erasing_regions(env, ty::Unnormalized::new_wip(args))
				.is_err()
		{
			Ok(None)
		} else {
			Instance::try_resolve(tcx, env, id, args)
		};
		match target {
			Ok(Some(target)) => match target.def {
				InstanceKind::Virtual(..) => {
					let msg = format!("unresolved dynamic call {target}");
					if let Some(receiver) = receiver {
						self.indirect.push((self.at, receiver.clone(), span, msg));
					} else {
						self.failure = Some((span, msg));
					}
				}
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
				_ if self.manual => self.calls.push((Node::Fn(target), span)),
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
				let message = format!(
					"conditional: pure if `{ty}: {tr}` is pure ({}::{})",
					ty,
					tcx.item_name(id)
				);
				if self.obligations.insert((span, message.clone())) {
					tcx.dcx().span_note(span, message);
				}
			}
			_ => self.failure = Some((span, format!("unresolved call to {}", tcx.def_path_str(id)))),
		}
	}
}

impl<'tcx> Visitor<'tcx> for Scan<'_, 'tcx> {
	fn visit_const_operand(&mut self, constant: &mir::ConstOperand<'tcx>, _: mir::Location) {
		if let Some(id) = constant.check_static_ptr(self.tcx) {
			self.calls.push((Node::Static(id), constant.span));
		}
	}
}

fn simd(name: &str) -> bool {
	[
		"llvm.aarch64.neon.",
		"llvm.aarch64.crypto.",
		"llvm.arm.neon.",
		"llvm.x86.sse",
		"llvm.x86.avx",
		"llvm.x86.aesni.",
		"llvm.x86.sha",
		"llvm.x86.pclmulqdq",
	]
	.iter()
	.any(|prefix| name.starts_with(prefix))
}
