//! rustc strips lint levels from rmeta. Preserve only audited function boundaries
//! as tool attributes so a caller sees the same boundary as the defining crate.
use rustc_attr_ir::{AttrArgs, AttrItem, AttrPath, Attribute, find_attr, lint::LintCheckKind};
use rustc_hir::{AttributeMap, ItemLocalId, OwnerId};
use rustc_middle::ty::TyCtxt;
use rustc_span::{Span, Symbol, def_id::DefId};

// A single path segment containing punctuation cannot be written as a Rust attribute.
const MARKER: &str = "rust_pure::impure";

pub(super) struct Encode;
impl rustc_driver::Callbacks for Encode {
	fn config(&mut self, config: &mut rustc_interface::interface::Config) {
		config.override_queries = Some(|_, providers| providers.queries.hir_attr_map = attributes);
	}
}

pub(crate) fn attributes<'tcx>(tcx: TyCtxt<'tcx>, owner: OwnerId) -> &'tcx AttributeMap<'tcx> {
	let Some(info) = tcx.lower_to_hir(owner).as_owner() else {
		return AttributeMap::EMPTY;
	};
	let original = &info.attrs;
	let attrs = original.get(ItemLocalId::ZERO);
	let Some(checks) = find_attr!(attrs, LintCheck(checks) => checks) else {
		return original;
	};
	let Some(lint) = checks.iter().find(|lint| {
		lint.lint_name.tool.is_some_and(|tool| tool.as_str() == "rust_pure")
			&& lint.lint_name.name.as_str() == "impure"
			&& matches!(lint.kind, LintCheckKind::Allow)
	}) else {
		return original;
	};
	let Some(reason) = lint.reason.filter(|s| !s.as_str().trim().is_empty()) else {
		tcx.dcx()
			.span_err(lint.attr_span, "allow(rust_pure::impure) requires a nonempty reason");
		return original;
	};
	let span = lint.attr_span;
	let marker = Attribute::Tool(Box::new(AttrItem {
		path: AttrPath {
			segments: Box::new([Symbol::intern(MARKER), reason]),
			span,
		},
		args: AttrArgs::Empty,
		style: rustc_ast::AttrStyle::Outer,
		span,
	}));
	let mut map = original.map.clone();
	map.insert(
		ItemLocalId::ZERO,
		tcx.arena.alloc_from_iter(attrs.iter().cloned().chain([marker])),
	);
	// One compiler process per crate. AttributeMap itself isn't arena-allocatable.
	Box::leak(Box::new(AttributeMap {
		map,
		define_opaque: original.define_opaque,
		opt_hash: original.opt_hash,
	}))
}

pub(crate) fn reason(tcx: TyCtxt<'_>, id: DefId) -> Option<(Span, Symbol)> {
	#[expect(deprecated, reason = "the marker carries the reason in its second path segment")]
	tcx.get_all_attrs(id).iter().find_map(|attr| {
		if let Attribute::Tool(tool) = attr
			&& let [key, reason] = *tool.path.segments
			&& key.as_str() == MARKER
		{
			Some((tool.span, reason))
		} else {
			None
		}
	})
}
