//! Enumerate sites on failing paths, retaining one shortest chain to each body.
use crate::proof::{Report, Trap};
use rust2_driver::reach::Graph;
use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use std::collections::{BTreeMap, VecDeque};

#[derive(Default)]
pub(super) struct Sites {
	pub assertions: FxHashMap<usize, Vec<(Span, Trap)>>,
	pub helpers: FxHashMap<usize, Trap>,
}

fn summary(label: &str, kinds: impl Iterator<Item = Trap>) -> String {
	let mut counts = BTreeMap::new();
	let mut total = 0;
	for kind in kinds {
		*counts.entry(kind).or_insert(0) += 1;
		total += 1;
	}
	let counts = counts
		.into_iter()
		.map(|(kind, n)| format!("{n} {}", kind.label()))
		.collect::<Vec<_>>();
	let plural = if total == 1 { "" } else { "s" };
	format!("{total} {label} trap{plural}: {}", counts.join(", "))
}

pub(super) struct Diagnostics<'a, 'tcx> {
	pub graph: &'a Graph<'tcx>,
	pub sites: &'a Sites,
	pub failures: &'a FxHashMap<usize, Vec<(Span, String)>>,
	pub opaque: &'a FxHashSet<usize>,
	pub violated: &'a FxHashSet<usize>,
}

impl<'tcx> Diagnostics<'_, 'tcx> {
	pub fn emit(
		&self,
		tcx: TyCtxt<'tcx>,
		root: usize,
		paths: &[(String, Span)],
		report: Option<Report>,
		deferred: bool,
	) {
		let mut notes = Vec::new();
		let mut summaries = Vec::new();
		if let Some(report) = &report {
			if !report.incomplete && report.traps.is_empty() {
				return;
			}
			if !report.traps.is_empty() {
				summaries.push(summary("surviving", report.traps.iter().map(|&(kind, _)| kind)));
				for (kind, chain) in &report.traps {
					notes.push((None, format!("LLVM {}: {chain}", kind.label())));
				}
			}
			if report.incomplete {
				notes.push((None, "incomplete LLVM call graph".into()));
			}
		}
		if report.is_none_or(|r| r.incomplete) {
			let mut queue = VecDeque::from([(root, None, String::new())]);
			let mut seen = FxHashSet::default();
			let mut traps = rustc_data_structures::fx::FxIndexMap::default();
			if let Some(&kind) = self.sites.helpers.get(&root) {
				traps.insert(
					(None, tcx.def_span(self.graph.nodes[root].def_id()), kind),
					String::new(),
				);
			}
			while let Some((at, caller, chain)) = queue.pop_front() {
				if !seen.insert((at, caller)) {
					continue;
				}
				let assertions = self.sites.assertions.get(&at).map(Vec::as_slice).unwrap_or_default();
				for &(span, kind) in assertions {
					traps.entry((caller, span, kind)).or_insert_with(|| {
						if caller.is_some() {
							let loc = tcx.sess.source_map().span_to_diagnostic_string(span);
							format!("{chain}{loc} -> ")
						} else {
							chain.clone()
						}
					});
				}
				for (span, reason) in self.failures.get(&at).into_iter().flatten() {
					notes.push((Some(*span), format!("opaque: {chain}{reason}")));
				}
				for &(child, call) in &self.graph.edges[at] {
					if !self.violated.contains(&child) && !self.opaque.contains(&child) {
						continue;
					}
					let id = self.graph.nodes[child].def_id();
					let span = if call.is_dummy() { tcx.def_span(id) } else { call };
					let span = span.source_callsite();
					let loc = tcx.sess.source_map().span_to_diagnostic_string(span);
					let next = format!("{chain}{loc} -> {} -> ", tcx.def_path_str(id));
					if let Some(&kind) = self.sites.helpers.get(&child) {
						// The mono collector also adds the panic lang item for
						// Assert terminators. Their typed MIR record owns the site.
						if !assertions.iter().any(|&(site, _)| site == call) {
							traps.entry((caller, call, kind)).or_insert(next);
						}
					} else {
						// Separate uses of a shared library body (e.g. two
						// unwraps) while bounding traversal through recursion.
						let origin = if id.is_local() { None } else { caller.or(Some(call)) };
						queue.push_back((child, origin, next));
					}
				}
			}
			if !traps.is_empty() {
				summaries.push(summary("MIR", traps.keys().map(|&(_, _, kind)| kind)));
				for ((caller, span, kind), chain) in traps {
					let span = caller.unwrap_or(span).source_callsite();
					notes.push((Some(span), format!("{chain}MIR {}", kind.label())));
				}
			}
			if deferred {
				notes.push((None, "deferred callable requires a MIR proof".into()));
			}
		}
		if summaries.is_empty() {
			summaries.push("an unverified operation".into());
		}
		for (name, span) in paths {
			let mut err = tcx
				.dcx()
				.struct_span_err(*span, format!("rust2-pure: `{name}` reaches {}", summaries.join(", ")));
			for (site, text) in &notes {
				if let Some(site) = site {
					err.span_note(*site, text.clone());
				} else {
					err.note(text.clone());
				}
			}
			err.emit();
		}
	}
}
