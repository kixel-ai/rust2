//! Whole-program reachability through rustc's monomorphization collector.
//!
//! Set [`configure`] in the driver's callbacks and check all crates with MIR, including
//! [`crate::launch::sysroot`]'s std. Supply monomorphic roots and resolve foreign edges
//! in [`Graph::walk`]. The collector follows concrete calls, closures, drop glue, function
//! pointers and vtables. It does not infer possible callees of arbitrary indirect calls.

use rustc_attr_ir::LangItem;
use rustc_data_structures::fx::{FxHashMap, FxHashSet, FxIndexSet};
use rustc_hir::def::DefKind;
use rustc_interface::interface::Config;
use rustc_middle::mir::ConstValue;
use rustc_middle::mir::interpret::{AllocId, GlobalAlloc, Scalar};
use rustc_middle::mono::{CollectionMode, MonoItem};
use rustc_middle::ty::{Instance, InstanceKind, TyCtxt, TypingEnv};
use rustc_span::def_id::DefId;
use rustc_span::{DUMMY_SP, Span};

/// Follow calls across crate boundaries, including foreign declarations.
pub fn configure(config: &mut Config) {
	config.override_queries = Some(|_, providers| configure_queries(providers));
}

/// As [`configure`] for drivers that install additional query providers.
pub fn configure_queries(providers: &mut rustc_middle::util::Providers) {
	providers.hooks.should_codegen_locally = |_, _| true;
}

/// A function or static the module holds.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Node<'tcx> {
	Fn(Instance<'tcx>),
	/// A polymorphic body resolved under the bounds of a particular root.
	Generic(Instance<'tcx>, TypingEnv<'tcx>),
	Static(DefId),
}

impl<'tcx> Node<'tcx> {
	/// The definition behind this instance or static.
	pub fn def_id(self) -> DefId {
		match self {
			Node::Fn(instance) | Node::Generic(instance, _) => instance.def_id(),
			Node::Static(def_id) => def_id,
		}
	}

	/// The Rust function or static `def_id` defines under a symbol of its own.
	pub fn defined(tcx: TyCtxt<'tcx>, def_id: DefId) -> Self {
		match tcx.def_kind(def_id) {
			DefKind::Static { .. } => Node::Static(def_id),
			_ => Node::Fn(Instance::mono(tcx, def_id)),
		}
	}
}

/// How to expand a node on its first visit.
pub enum Expansion<'tcx> {
	/// Use the compiler's MIR collector or a static's initializer.
	Mir,
	/// Follow these externally resolved definitions instead. Empty for a leaf.
	Resolved(Vec<Node<'tcx>>),
	/// Supplement the compiler's collection with additional edges, e.g. async bodies.
	MirAnd(Vec<(Node<'tcx>, Span)>),
	/// Calls resolved in a generic body, where the mono collector cannot run.
	Calls(Vec<(Node<'tcx>, Span)>),
}

/// The reachable graph in discovery order. Roots retain their input indices.
pub struct Graph<'tcx> {
	/// Each distinct instance or static.
	pub nodes: FxIndexSet<Node<'tcx>>,
	/// Outgoing edges by node index, with the use span when one exists.
	pub edges: Vec<Vec<(usize, Span)>>,
	/// The first root to discover each node.
	pub origin: Vec<usize>,
}

impl<'tcx> Graph<'tcx> {
	/// Walk from `roots`, asking `expand` once per node, including roots. Map diagnostics
	/// through `diagnostic` for drivers whose inputs include generated code.
	pub fn walk(
		tcx: TyCtxt<'tcx>,
		roots: FxIndexSet<Node<'tcx>>,
		tool: &str,
		diagnostic: impl Fn(Span) -> Span,
		mut expand: impl FnMut(usize, Node<'tcx>) -> Expansion<'tcx>,
	) -> Self {
		let mut graph = Self {
			edges: vec![Vec::new(); roots.len()],
			origin: (0..roots.len()).collect(),
			nodes: roots,
		};
		let limit = tcx.recursion_limit();
		// Depth first, as rustc's collector walks, counting the instances of each function on
		// the way down: one within instances of itself past the limit, as of a function
		// calling itself with an ever larger type, is refused as the collector refuses it,
		// rather than walked without end.
		enum Step {
			Enter(usize, Span),
			Exit(DefId),
		}
		let mut stack: Vec<Step> = (0..graph.nodes.len())
			.rev()
			.map(|at| Step::Enter(at, DUMMY_SP))
			.collect();
		let mut entered = FxHashSet::default();
		let mut depths: FxHashMap<DefId, usize> = FxHashMap::default();
		while let Some(step) = stack.pop() {
			let (at, span) = match step {
				Step::Enter(at, span) => (at, span),
				Step::Exit(def_id) => {
					*depths.get_mut(&def_id).expect("entered") -= 1;
					continue;
				}
			};
			if !entered.insert(at) {
				continue;
			}
			let node = graph.nodes[at];
			let def_id = node.def_id();
			let depth = depths.entry(def_id).or_default();
			// Drop glue nests tightly, and rustc gives it more room.
			let deep = match node {
				Node::Fn(instance) | Node::Generic(instance, _)
					if tcx.is_lang_item(instance.def_id(), LangItem::DropGlue) =>
				{
					*depth / 4
				}
				_ => *depth,
			};
			if !limit.value_within_limit(deep) {
				let span = if span.is_dummy() { tcx.def_span(def_id) } else { span };
				tcx.dcx().span_fatal(
					diagnostic(span),
					format!(
						"{tool}: reached the recursion limit while instantiating `{}`",
						tcx.def_path_str(def_id)
					),
				);
			}
			*depth += 1;
			stack.push(Step::Exit(def_id));
			match expand(at, node) {
				Expansion::Resolved(targets) => {
					for target in targets {
						graph.add(target, (at, DUMMY_SP));
					}
				}
				Expansion::MirAnd(calls) => {
					graph.collect(tcx, at, tool, &diagnostic);
					for (target, span) in calls {
						graph.add(target, (at, span));
					}
				}
				Expansion::Calls(calls) => {
					for (target, span) in calls {
						graph.add(target, (at, span));
					}
				}
				Expansion::Mir => graph.collect(tcx, at, tool, &diagnostic),
			}
			for &(to, span) in graph.edges[at].iter().rev() {
				if !entered.contains(&to) {
					stack.push(Step::Enter(to, span));
				}
			}
		}
		graph
	}

	fn collect(&mut self, tcx: TyCtxt<'tcx>, at: usize, tool: &str, diagnostic: &impl Fn(Span) -> Span) {
		let node = self.nodes[at];
		let def_id = node.def_id();
		if tcx.is_foreign_item(def_id) {
			tcx.dcx().span_err(
				diagnostic(tcx.def_span(def_id)),
				format!(
					"{tool}: cannot collect MIR for foreign item `{}`",
					tcx.def_path_str(def_id)
				),
			);
			return;
		}
		match node {
			Node::Generic(..) => tcx.dcx().span_fatal(
				diagnostic(tcx.def_span(def_id)),
				format!("{tool}: generic bodies require explicit expansion"),
			),
			Node::Fn(instance) => {
				if let InstanceKind::Item(def_id) = instance.def {
					// A constructor's body only builds its value.
					if matches!(tcx.def_kind(def_id), DefKind::Ctor(..)) {
						return;
					}
					if !tcx.is_mir_available(def_id) {
						tcx.dcx().span_err(
							diagnostic(tcx.def_span(def_id)),
							format!(
								"{tool}: `{}` of crate `{}` has no MIR to follow, compile all crates and the sysroot with MIR",
								tcx.def_path_str(def_id),
								tcx.crate_name(def_id.krate)
							),
						);
						return;
					}
				}
				let Ok((used, _)) = tcx.items_of_instance((instance, CollectionMode::UsedItems)) else {
					tcx.dcx().span_err(
						diagnostic(tcx.def_span(def_id)),
						format!("{tool}: `{instance}` does not normalize"),
					);
					return;
				};
				for item in used {
					let to = match item.node {
						MonoItem::Fn(instance) => Node::Fn(instance),
						MonoItem::Static(def_id) => Node::Static(def_id),
						MonoItem::GlobalAsm(_) => continue,
					};
					self.add(to, (at, item.span));
				}
			}
			Node::Static(def_id) => {
				// What its value points to: functions, vtables' methods, and other statics.
				if let Ok(alloc) = tcx.eval_static_initializer(def_id) {
					let mut seen = FxHashSet::default();
					for &prov in alloc.inner().provenance().ptrs().values() {
						allocation(tcx, prov.alloc_id(), &mut seen, &mut |node| {
							self.add(node, (at, DUMMY_SP))
						});
					}
				}
			}
		}
	}

	/// Record a use, inheriting the source node's root on first discovery.
	fn add(&mut self, node: Node<'tcx>, (from, span): (usize, Span)) {
		let (at, new) = self.nodes.insert_full(node);
		if new {
			self.edges.push(Vec::new());
			self.origin.push(self.origin[from]);
		}
		self.edges[from].push((at, span));
	}
}

/// Visit functions, vtables and statics referenced by an evaluated constant.
pub fn constant<'tcx>(tcx: TyCtxt<'tcx>, value: ConstValue, mut visit: impl FnMut(Node<'tcx>)) {
	let id = match value {
		ConstValue::Scalar(Scalar::Ptr(ptr, _)) => ptr.provenance.alloc_id(),
		ConstValue::Indirect { alloc_id, .. } | ConstValue::Slice { alloc_id, .. } => alloc_id,
		_ => return,
	};
	allocation(tcx, id, &mut FxHashSet::default(), &mut visit);
}

fn allocation<'tcx>(tcx: TyCtxt<'tcx>, id: AllocId, seen: &mut FxHashSet<AllocId>, visit: &mut impl FnMut(Node<'tcx>)) {
	if !seen.insert(id) {
		return;
	}
	match tcx.global_alloc(id) {
		GlobalAlloc::Static(def_id) => visit(Node::Static(def_id)),
		GlobalAlloc::Memory(alloc) => {
			for &prov in alloc.inner().provenance().ptrs().values() {
				allocation(tcx, prov.alloc_id(), seen, visit);
			}
		}
		GlobalAlloc::Function { instance } => visit(Node::Fn(instance)),
		GlobalAlloc::VTable(ty, dyn_ty) => {
			let principal = dyn_ty
				.principal()
				.map(|principal| tcx.instantiate_bound_regions_with_erased(principal));
			allocation(tcx, tcx.vtable_allocation((ty, principal)), seen, visit);
		}
		GlobalAlloc::TypeId { .. } => {}
	}
}
