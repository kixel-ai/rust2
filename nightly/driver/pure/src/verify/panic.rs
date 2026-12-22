//! Decide which sites report a panic, each at the nearest line the crate owns.
//!
//! A site is an assertion in a body, or a call, drop or callable value that can reach a panic.
//! Each kind of panic travels from where it happens up through its callers until a site stops it:
//! one that accepts the kind, or one that reports it.
use crate::lints::{self, Kind, Kinds, Levels, Report};
use crate::proof;
use crate::roots::Roots;
use rust2_driver::reach::{Graph, Node};
use rustc_attr_ir::InlineAttr;
use rustc_data_structures::fx::{FxHashMap, FxHashSet, FxIndexMap};
use rustc_hir::HirId;
use rustc_lint::Level;
use rustc_middle::mir::SourceScope;
use rustc_middle::ty::{InstanceKind, TyCtxt};
use rustc_span::{Span, def_id::DefId};
use std::collections::VecDeque;

/// Whose levels cover a site.
#[derive(Clone, Copy, Debug)]
pub(super) enum Place {
	/// The crate's own source, at this node.
	Owned(HirId),
	/// A dependency's body, which accepts these kinds in this scope, or a compiler's shim.
	Elsewhere(Kinds, SourceScope),
}

impl Place {
	pub(super) const NONE: Self = Self::Elsewhere(Kinds::NONE, rustc_middle::mir::OUTERMOST_SOURCE_SCOPE);
}

/// A panic a body may start itself.
pub(super) struct Event {
	pub span: Span,
	pub place: Place,
	pub kind: Kind,
	/// The operation the driver cannot follow.
	pub what: Option<String>,
}

/// A function a body calls, drops or holds.
pub(super) struct Use<'tcx> {
	pub span: Span,
	pub place: Place,
	pub target: Node<'tcx>,
	/// Held rather than called here, so LLVM may not see what later calls it.
	pub value: bool,
}

#[derive(Default)]
pub(super) struct Body<'tcx> {
	pub events: Vec<Event>,
	pub uses: Vec<Use<'tcx>>,
	/// What only panic handling can run.
	pub unused: FxHashSet<Node<'tcx>>,
}

impl Body<'_> {
	/// The body of something that is not followed.
	pub(super) fn leaf(span: Span, kind: Kind, what: Option<String>) -> Self {
		let place = Place::NONE;
		Self {
			events: vec![Event {
				span,
				place,
				kind,
				what,
			}],
			..Self::default()
		}
	}
}

/// What each node does that can panic.
#[derive(Default)]
pub(super) struct Bodies<'tcx> {
	pub nodes: FxHashMap<usize, Body<'tcx>>,
	/// The nodes that are themselves how std panics.
	pub entries: FxHashMap<usize, Kind>,
}

struct Edge {
	to: usize,
	span: Span,
	place: Place,
	value: bool,
}

/// The next step of the shortest path to a panic, and the steps left.
#[derive(Clone, Copy)]
enum Step {
	Event(usize),
	Edge(usize, u32),
}

impl Step {
	fn left(self) -> u32 {
		match self {
			Self::Event(_) => 0,
			Self::Edge(_, left) => left,
		}
	}
}

type Steps = [Option<Step>; Kind::ALL.len()];

struct Analysis<'a, 'tcx> {
	tcx: TyCtxt<'tcx>,
	graph: &'a Graph<'tcx>,
	bodies: &'a Bodies<'tcx>,
	roots: &'a Roots<'tcx>,
	edges: Vec<Vec<Edge>>,
	/// Each node's callers, by edge.
	parents: Vec<Vec<(usize, usize)>>,
	levels: FxHashMap<HirId, Levels>,
	/// The kinds an unmarked body must report itself, since the public API reaches it.
	covered: Vec<Kinds>,
	/// The kinds LLVM removed from each node.
	cleared: Vec<Kinds>,
	/// The kinds a node reaches through a callable value it holds, which LLVM cannot clear.
	deferred: Vec<Kinds>,
	/// How each node reaches each kind that no site on the way stops.
	steps: Vec<Steps>,
}

/// Report every panic site the levels cover, and each `expect` that covers none.
pub(super) fn report<'tcx>(
	tcx: TyCtxt<'tcx>,
	graph: &Graph<'tcx>,
	bodies: &Bodies<'tcx>,
	roots: &Roots<'tcx>,
	check: &crate::Check,
) {
	let mut analysis = Analysis::new(tcx, graph, bodies, roots);
	analysis.cover();
	analysis.escape();
	let (findings, fulfilled) = analysis.findings(false);
	if !check.key.contains("--no-llvm-proof") && !(findings.is_empty() && fulfilled.is_empty()) {
		analysis.prove(&check.args);
		analysis.escape();
	}
	let verbose = check.key.contains("--verbose");
	let (mut findings, fulfilled) = analysis.findings(verbose);
	if verbose {
		analysis.proofs(&findings);
	}
	findings.sort_by_key(|(site, _)| (site.span.lo(), site.span.hi(), site.kind));
	for (site, finding) in findings {
		let (lint, problem) = (site.kind.lint().name_lower(), site.kind.problem());
		let text = format!("{lint}: `{}` may panic: {problem}", finding.name);
		let spec = analysis.levels[&site.node].get(site.kind);
		let notes = finding.chain.into_iter().collect();
		let help = site.kind.fix();
		lints::emit(tcx, site.kind, spec, site.span, Report { text, notes, help });
	}
	lints::unfulfilled(tcx, fulfilled);
}

/// One report: a kind of panic at a line the crate owns.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct Site {
	kind: Kind,
	node: HirId,
	span: Span,
}

struct Finding {
	name: String,
	chain: Option<String>,
	left: u32,
	at: Option<usize>,
}

type Fulfilled = FxHashSet<rustc_lint_defs::StableLintExpectationId>;

impl<'a, 'tcx> Analysis<'a, 'tcx> {
	fn new(tcx: TyCtxt<'tcx>, graph: &'a Graph<'tcx>, bodies: &'a Bodies<'tcx>, roots: &'a Roots<'tcx>) -> Self {
		let count = graph.nodes.len();
		let mut edges = Vec::with_capacity(count);
		let mut parents = vec![Vec::new(); count];
		let mut levels = FxHashMap::default();
		for path in roots.values().flatten() {
			let node = tcx.local_def_id_to_hir_id(path.owner);
			levels.entry(node).or_insert_with(|| Levels::at(tcx, node));
		}
		let none = Body::default();
		for at in 0..count {
			let body = bodies.nodes.get(&at).unwrap_or(&none);
			for place in (body.events.iter().map(|event| event.place)).chain(body.uses.iter().map(|used| used.place)) {
				if let Place::Owned(node) = place {
					levels.entry(node).or_insert_with(|| Levels::at(tcx, node));
				}
			}
			let mut out: Vec<Edge> = (body.uses.iter())
				.filter_map(|used| {
					Some(Edge {
						to: graph.nodes.get_index_of(&used.target)?,
						span: used.span,
						place: used.place,
						value: used.value,
					})
				})
				.collect();
			let seen: FxHashSet<usize> = out.iter().map(|edge| edge.to).collect();
			let own = Self::item(graph.nodes[at]).map(|id| tcx.local_def_id_to_hir_id(id));
			for &(to, span) in &graph.edges[at] {
				let node = graph.nodes[to];
				// The scan judged each intrinsic, and saw every call to an entry point. The collector
				// adds those that an assertion calls, or that an unsafe caller promised not to need.
				let judged = bodies.nodes.contains_key(&at)
					&& (bodies.entries.contains_key(&to) || tcx.intrinsic(node.def_id()).is_some());
				if judged || seen.contains(&to) || body.unused.contains(&node) {
					continue;
				}
				// What is left is held, such as a vtable's shims or a static's pointers.
				let place = (body.uses.iter().find(|used| used.span == span))
					.map_or(own.map_or(Place::NONE, Place::Owned), |used| used.place);
				if let Place::Owned(node) = place {
					levels.entry(node).or_insert_with(|| Levels::at(tcx, node));
				}
				out.push(Edge {
					to,
					span,
					place,
					value: true,
				});
			}
			for (index, edge) in out.iter().enumerate() {
				parents[edge.to].push((at, index));
			}
			edges.push(out);
		}
		Self {
			tcx,
			graph,
			bodies,
			roots,
			edges,
			parents,
			levels,
			covered: vec![Kinds::default(); count],
			cleared: vec![Kinds::default(); count],
			deferred: vec![Kinds::default(); count],
			steps: vec![Default::default(); count],
		}
	}

	/// The function of this crate whose source `node` runs.
	fn item(node: Node<'_>) -> Option<rustc_span::def_id::LocalDefId> {
		let (Node::Fn(instance) | Node::Generic(instance, _)) = node else {
			return None;
		};
		matches!(instance.def, InstanceKind::Item(_)).then(|| instance.def_id().as_local())?
	}

	fn accepted(&self, place: Place) -> Kinds {
		match place {
			Place::Owned(node) => self.levels[&node].accepted(),
			Place::Elsewhere(accepted, _) => accepted,
		}
	}

	/// The kinds that `node`'s site at `place` keeps from its callers.
	fn stopped(&self, at: usize, place: Place) -> Kinds {
		match place {
			Place::Owned(node) => {
				let levels = &self.levels[&node];
				let unmarked = self.covered[at].without(levels.set());
				levels.accepted().union(levels.promised()).union(unmarked)
			}
			Place::Elsewhere(accepted, _) => accepted,
		}
	}

	fn reaches(&self, at: usize) -> Kinds {
		(Kind::ALL.into_iter())
			.filter(|&kind| self.steps[at][kind as usize].is_some())
			.collect()
	}

	/// The kinds a use reaches: what its target does, short of what LLVM removed.
	fn through(&self, at: usize, edge: &Edge) -> Kinds {
		let reached = self.reaches(edge.to);
		let hidden = if edge.value { reached } else { self.deferred[edge.to] };
		reached.without(self.cleared[at].without(hidden))
	}

	/// Cover each kind that a public root reaches through no site that accepts it.
	fn cover(&mut self) {
		let mut queue = VecDeque::new();
		for (at, paths) in self.roots.values().enumerate() {
			if paths.iter().any(|path| path.public) {
				self.covered[at] = Kinds::ALL;
				queue.push_back(at);
			}
		}
		while let Some(at) = queue.pop_front() {
			for edge in &self.edges[at] {
				let kinds = self.covered[at].without(self.accepted(edge.place));
				let all = self.covered[edge.to].union(kinds);
				if all != self.covered[edge.to] {
					self.covered[edge.to] = all;
					queue.push_back(edge.to);
				}
			}
		}
	}

	/// Find how each node reaches each kind, breadth first from where the panics are.
	fn escape(&mut self) {
		let hidden = std::mem::take(&mut self.deferred);
		let mut steps = vec![Steps::default(); self.steps.len()];
		for kind in Kind::ALL {
			let mut queue = VecDeque::new();
			for (&at, body) in &self.bodies.nodes {
				let open = |event: &Event| {
					event.kind == kind
						&& !self.cleared[at].contains(kind)
						&& !self.stopped(at, event.place).contains(kind)
				};
				if let Some(event) = body.events.iter().position(open) {
					steps[at][kind as usize] = Some(Step::Event(event));
					queue.push_back(at);
				}
			}
			while let Some(to) = queue.pop_front() {
				let left = steps[to][kind as usize].expect("queued with a step").left() + 1;
				for &(at, index) in &self.parents[to] {
					let edge = &self.edges[at][index];
					let cleared = self.cleared[at].contains(kind) && !edge.value && !hidden[to].contains(kind);
					if steps[at][kind as usize].is_none() && !cleared && !self.stopped(at, edge.place).contains(kind) {
						steps[at][kind as usize] = Some(Step::Edge(index, left));
						queue.push_back(at);
					}
				}
			}
		}
		self.steps = steps;
		self.deferred = self.defer();
	}

	/// The kinds each node reaches through a callable value.
	fn defer(&self) -> Vec<Kinds> {
		let mut deferred = vec![Kinds::default(); self.edges.len()];
		let mut queue = VecDeque::new();
		for (at, edges) in self.edges.iter().enumerate() {
			for edge in edges.iter().filter(|edge| edge.value) {
				let kinds = self.reaches(edge.to).without(self.stopped(at, edge.place));
				deferred[at] = deferred[at].union(kinds);
			}
			if !deferred[at].is_empty() {
				queue.push_back(at);
			}
		}
		while let Some(to) = queue.pop_front() {
			for &(at, index) in &self.parents[to] {
				let kinds = deferred[to].without(self.stopped(at, self.edges[at][index].place));
				let all = deferred[at].union(kinds);
				if all != deferred[at] {
					deferred[at] = all;
					queue.push_back(at);
				}
			}
		}
		deferred
	}

	/// Compile the crate for LLVM and clear the kinds it leaves out of each function.
	fn prove(&mut self, args: &[String]) {
		let tcx = self.tcx;
		let mut candidates = Vec::new();
		for (&at, body) in &self.bodies.nodes {
			let Node::Fn(instance) = self.graph.nodes[at] else {
				continue;
			};
			let events = body.events.iter().map(|event| event.kind).collect::<Kinds>();
			let used = self.edges[at].iter().map(|edge| self.reaches(edge.to));
			let mut kinds = used.fold(events, Kinds::union);
			kinds = kinds.without([Kind::Unproven].into_iter().collect());
			if Self::item(self.graph.nodes[at]).is_some() && !kinds.is_empty() {
				candidates.push((at, tcx.symbol_name(instance).name));
			}
		}
		if candidates.is_empty() {
			return;
		}
		let mut symbols = proof::Symbols::default();
		for (at, &node) in self.graph.nodes.iter().enumerate() {
			if let Node::Fn(instance) = node {
				let symbol = match self.bodies.entries.get(&at) {
					Some(&kind) => proof::Symbol::Panics(kind),
					None if self.reaches(at).is_empty() => proof::Symbol::Trusted,
					None => proof::Symbol::Followed,
				};
				symbols.insert(tcx.symbol_name(instance).name, symbol);
			}
		}
		// LLVM may inline a helper for one kind, leaving only the `panic_fmt` it calls.
		let inlined: Kinds = (self.bodies.entries.iter())
			.filter(|&(&at, _)| {
				let id = self.graph.nodes[at].def_id();
				let copied = tcx.generics_of(id).requires_monomorphization(tcx) || tcx.cross_crate_inlinable(id);
				copied && tcx.codegen_fn_attrs(id).inline != InlineAttr::Never
			})
			.map(|(_, &kind)| kind)
			.collect();
		match proof::compile(tcx, args) {
			Ok(module) => {
				for (at, symbol) in candidates {
					if let Some(mut left) = module.surviving(symbol, &symbols) {
						if left.contains(Kind::Explicit) {
							left = left.union(inlined);
						}
						self.cleared[at] = Kinds::ALL.without(left).without([Kind::Unproven].into_iter().collect());
					}
				}
			}
			Err(error) => {
				tcx.dcx().err(format!("rust2-pure: {error}"));
			}
		}
	}

	/// Every site to report, and every `expect` one matched.
	fn findings(&self, verbose: bool) -> (Vec<(Site, Finding)>, Fulfilled) {
		let mut findings = FxIndexMap::<Site, Finding>::default();
		let mut fulfilled = Fulfilled::default();
		let mut noted = FxHashSet::default();
		let mut visit = |at: usize,
		                 path: Option<&crate::roots::Path>,
		                 (span, place): (Span, Place),
		                 kind: Kind,
		                 left: u32,
		                 chain: &dyn Fn() -> Option<String>| {
			let id = self.graph.nodes[at].def_id();
			let name = || path.map_or_else(|| self.name(id), |path| path.name.clone());
			let mut trust = |span: Span, reason: &str| {
				if verbose && noted.insert((id, span, kind)) {
					let text = format!("rust2-pure: accepting {} in {}: {reason}", kind.name(), name());
					self.tcx.dcx().span_note(span, text);
				}
			};
			let node = match place {
				Place::Owned(node) => node,
				Place::Elsewhere(accepted, scope) => {
					if verbose && accepted.contains(kind) {
						trust(span, &self.marked(at, scope, kind));
					}
					return;
				}
			};
			let span = self.owned(span);
			let spec = self.levels[&node].get(kind);
			match spec.map(|spec| spec.level()) {
				None if !self.covered[at].contains(kind) => return,
				Some(level @ (Level::Allow | Level::Expect)) => {
					if level == Level::Expect {
						fulfilled.extend(spec.and_then(|spec| spec.lint_id()));
					}
					return trust(span, lints::reason(spec).as_str());
				}
				_ => {}
			}
			let site = Site { kind, node, span };
			if findings.get(&site).is_none_or(|finding| left < finding.left) {
				let at = path.is_none().then_some(at);
				findings.insert(
					site,
					Finding {
						name: name(),
						chain: chain(),
						left,
						at,
					},
				);
			}
		};
		for (&at, body) in &self.bodies.nodes {
			for event in body
				.events
				.iter()
				.filter(|event| !self.cleared[at].contains(event.kind))
			{
				visit(at, None, (event.span, event.place), event.kind, 0, &|| {
					event.what.clone()
				});
			}
		}
		for (at, edges) in self.edges.iter().enumerate() {
			for edge in edges {
				for kind in self.through(at, edge).iter() {
					let left = self.steps[edge.to][kind as usize].map_or(0, Step::left) + 1;
					let chain = || Some(self.chain(edge.to, kind));
					visit(at, None, (edge.span, edge.place), kind, left, &chain);
				}
			}
		}
		// An export of something another crate defines has no body here to report it, and a
		// constant holds functions that may promise nothing.
		for (at, (&node, paths)) in self.roots.iter().enumerate() {
			let item = Self::item(node);
			for path in (paths.iter()).filter(|path| item.is_none_or(|id| !path.public && id != path.owner)) {
				let place = Place::Owned(self.tcx.local_def_id_to_hir_id(path.owner));
				for kind in self.reaches(at).iter() {
					let left = self.steps[at][kind as usize].map_or(0, Step::left);
					let chain = || Some(self.chain(at, kind));
					visit(at, Some(path), (path.span, place), kind, left, &chain);
				}
			}
		}
		(findings.into_iter().collect(), fulfilled)
	}

	/// Say how each checked function with nothing to report was proven.
	fn proofs(&self, findings: &[(Site, Finding)]) {
		let function = |at: usize| Self::item(self.graph.nodes[at]).map(|id| self.function(id.to_def_id()));
		let failed: FxHashSet<DefId> = (findings.iter())
			.filter_map(|(_, finding)| function(finding.at?))
			.collect();
		let mut proven = FxIndexMap::default();
		for at in 0..self.edges.len() {
			let Some(id) = function(at).filter(|id| !failed.contains(id)) else {
				continue;
			};
			if at < self.roots.len() || !self.covered[at].is_empty() {
				*proven.entry(id).or_insert(false) |= !self.cleared[at].is_empty();
			}
		}
		for (id, llvm) in proven {
			let by = if llvm { "LLVM" } else { "MIR" };
			let name = self.name(id);
			let text = format!("rust2-pure: {by} proves that {name} cannot panic, short of what it accepts");
			self.tcx.dcx().span_note(self.tcx.def_span(id), text);
		}
	}

	/// The function that `id`, perhaps a closure, is written in.
	fn function(&self, id: DefId) -> DefId {
		self.tcx.typeck_root_def_id(id)
	}

	fn name(&self, id: DefId) -> String {
		self.tcx.def_path_str(self.function(id))
	}

	/// Why a dependency accepts `kind` in `scope` of its body.
	fn marked(&self, at: usize, scope: SourceScope, kind: Kind) -> String {
		let (Node::Fn(instance) | Node::Generic(instance, _)) = self.graph.nodes[at] else {
			return String::new();
		};
		let body = self.tcx.instance_mir(instance.def);
		let marks = lints::marks(body);
		let reasons = lints::marked(body, &marks, scope);
		reasons.and_then(|kinds| kinds.get(&kind).cloned()).unwrap_or_default()
	}

	/// The innermost line this crate wrote for `span`, which may be in another crate's macro.
	fn owned(&self, mut span: Span) -> Span {
		while self.tcx.sess.source_map().is_imported(span)
			&& let Some(call) = span.parent_callsite()
		{
			span = call;
		}
		span
	}

	/// The shortest path from `at` to a panic of `kind`.
	fn chain(&self, mut at: usize, kind: Kind) -> String {
		let map = self.tcx.sess.source_map();
		let line = |span| {
			let range = map.span_to_diagnostic_string(span);
			range
				.rsplit_once(": ")
				.map_or(range.clone(), |(start, _)| start.to_string())
		};
		let mut chain = format!("through `{}`", self.tcx.def_path_str(self.graph.nodes[at].def_id()));
		while let Some(step) = self.steps[at][kind as usize] {
			match step {
				Step::Edge(index, _) => {
					let edge = &self.edges[at][index];
					let to = self.tcx.def_path_str(self.graph.nodes[edge.to].def_id());
					chain += &format!("\n-> `{to}`");
					if !edge.span.is_dummy() {
						chain += &format!(" at {}", line(edge.span));
					}
					at = edge.to;
				}
				Step::Event(index) => {
					let event = &self.bodies.nodes[&at].events[index];
					if !self.bodies.entries.contains_key(&at) {
						let what = event.what.as_deref().unwrap_or("a failed check");
						chain += &format!("\n-> {what} at {}", line(event.span));
					}
					break;
				}
			}
		}
		chain
	}
}
