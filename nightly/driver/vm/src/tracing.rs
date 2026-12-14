//! With no subscriber, a tracing event is unit and its fields are lazy. Intercept the
//! entire macro expansion before following callsites into the global dispatcher.

use rustc_middle::mir::{Body, StatementKind, TerminatorKind};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use std::collections::{HashMap, HashSet};

fn event(tcx: TyCtxt<'_>, mut span: Span) -> Option<Span> {
	let mut result = None;
	while span.from_expansion() {
		let expansion = span.ctxt().outer_expn_data();
		if let Some(id) = expansion.macro_def_id
			&& !id.is_local()
			&& tcx.crate_name(id.krate).as_str() == "tracing"
			&& matches!(
				tcx.item_name(id).as_str(),
				"event" | "trace" | "debug" | "info" | "warn" | "error"
			) {
			result = Some(expansion.call_site);
		}
		span = expansion.call_site;
	}
	result
}

pub fn intercept(tcx: TyCtxt<'_>, body: &mut Body<'_>) -> Result<(), Span> {
	let mut sites = HashSet::new();
	for data in body.basic_blocks.iter() {
		for span in data
			.statements
			.iter()
			.map(|s| s.source_info.span)
			.chain([data.terminator().source_info.span])
		{
			if let Some(site) = event(tcx, span) {
				sites.insert(site);
			}
		}
	}
	if sites.is_empty() {
		return Ok(());
	}
	let inside = |span: Span| sites.iter().any(|site| site.contains(span.source_callsite()));
	let blocks = &body.basic_blocks;
	let mut redirects = HashMap::new();
	for (start, data) in blocks.iter_enumerated() {
		let span = data.terminator().source_info.span;
		if data.is_cleanup || !inside(span) {
			continue;
		}
		let mut seen = HashSet::new();
		let mut exits = HashSet::new();
		let mut stack = vec![start];
		while let Some(block) = stack.pop() {
			if !seen.insert(block) {
				continue;
			}
			for next in blocks[block].terminator().successors() {
				if blocks[next].is_cleanup {
					continue;
				}
				// The enabled and disabled arms may end in separate storage-only
				// blocks before rejoining the statement after the event.
				let mut next = next;
				for _ in 0..blocks.len() {
					let data = &blocks[next];
					let TerminatorKind::Goto { target, .. } = data.terminator().kind else {
						break;
					};
					if !data.statements.iter().all(|s| {
						inside(s.source_info.span)
							|| matches!(s.kind, StatementKind::Nop | StatementKind::StorageDead(_))
					}) {
						break;
					}
					next = target;
				}
				if inside(blocks[next].terminator().source_info.span) {
					stack.push(next);
				} else {
					exits.insert(next);
				}
			}
		}
		if exits.len() != 1 {
			return Err(span);
		}
		redirects.insert(start, exits.into_iter().next().ok_or(span)?);
	}
	for (block, data) in body.basic_blocks.as_mut().iter_enumerated_mut() {
		data.statements.retain(|s| !inside(s.source_info.span));
		if let Some(&target) = redirects.get(&block) {
			data.terminator_mut().kind = TerminatorKind::Goto {
				target,
				loop_hint_attrs: Default::default(),
			};
		}
	}
	Ok(())
}
