//! rustc strips lint levels from rmeta. Preserve only audited function boundaries
//! as tool attributes so a caller sees the same boundary as the defining crate.
use crate::lints::{self, Kind};
use rustc_attr_ir::{AttrArgs, AttrItem, AttrPath, Attribute, find_attr, lint::LintCheckKind};
use rustc_hir::def::DefKind;
use rustc_hir::{AttributeMap, ItemLocalId, OwnerId};
use rustc_middle::ty::TyCtxt;
use rustc_span::{Span, Symbol, def_id::DefId};

// A single path segment containing punctuation cannot be written as a Rust attribute.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Effect {
	Impure,
	Panic,
	Alloc,
	Lock,
	Linear,
}

impl Effect {
	pub(crate) fn marker(self) -> &'static str {
		match self {
			Self::Impure => "rust_pure::impure",
			Self::Panic => "rust_pure::panic",
			Self::Alloc => "rust_pure::alloc",
			Self::Lock => "rust_pure::lock",
			Self::Linear => "rust_pure::linear",
		}
	}
}

pub(super) struct Encode;
impl rustc_driver::Callbacks for Encode {
	fn config(&mut self, config: &mut rustc_interface::interface::Config) {
		config.register_lints = Some(Box::new(|_, store| lints::register(store)));
		config.override_queries = Some(|_, providers| {
			providers.queries.hir_attr_map = attributes;
			lints::install(providers);
		});
	}
}

pub(crate) fn attributes<'tcx>(tcx: TyCtxt<'tcx>, owner: OwnerId) -> &'tcx AttributeMap<'tcx> {
	let Some(info) = tcx.lower_to_hir(owner).as_owner() else {
		return AttributeMap::EMPTY;
	};
	let original = &info.attrs;
	// Validate at the owner, even for attributes on items that contribute no roots.
	let mut audits = Vec::new();
	for &(local, attrs) in original.map.iter() {
		if let Some(checks) = find_attr!(attrs, LintCheck(checks) => checks) {
			for lint in checks {
				if !lint.lint_name.tool.is_some_and(|tool| tool.as_str() == "rust_pure") {
					continue;
				}
				let span = lint.attr_span;
				let name = lint.lint_name.name.as_str();
				let reason = lint.reason.filter(|s| !s.as_str().trim().is_empty());
				let kind = Kind::named(name);
				if kind.is_some() || name == "panic" {
					// Lint levels reach any code, but only the function an import declares
					// crosses crates here. See `lints::install` for the rest.
					if matches!(lint.kind, LintCheckKind::Allow | LintCheckKind::Expect) {
						match reason {
							Some(reason) if matches!(kind, None | Some(Kind::Unproven)) => {
								if tcx.is_foreign_item(owner.def_id) {
									audits.push((Effect::Panic, span, reason));
								}
							}
							Some(_) => {}
							None => {
								let text = format!("accepting rust_pure::{name} requires a nonempty reason");
								tcx.dcx().span_err(span, text);
							}
						}
					}
					continue;
				}
				let effect = match name {
					"impure" => Effect::Impure,
					"alloc" => Effect::Alloc,
					"lock" => Effect::Lock,
					"linear" => Effect::Linear,
					_ => {
						tcx.dcx().span_err(span, "unknown rust_pure lint");
						continue;
					}
				};
				let name = effect.marker();
				if !matches!(lint.kind, LintCheckKind::Allow) {
					tcx.dcx().span_err(span, format!("{name} requires allow"));
				} else if local != ItemLocalId::ZERO
					|| !matches!(tcx.def_kind(owner.def_id), DefKind::Fn | DefKind::AssocFn)
					|| (effect == Effect::Linear && info.nodes.node().body_id().is_none())
				{
					tcx.dcx()
						.span_err(span, format!("allow({name}) requires a function body"));
				} else if let Some(reason) = reason {
					audits.push((effect, span, reason));
				} else {
					tcx.dcx()
						.span_err(span, format!("allow({name}) requires a nonempty reason"));
				}
			}
		}
		for attr in attrs {
			let Attribute::Tool(tool) = attr else { continue };
			let [prefix, rest @ ..] = &*tool.path.segments else {
				continue;
			};
			if prefix.as_str() != "rust_pure" {
				continue;
			}
			if !matches!(rest, [name] if matches!(name.as_str(), "pure" | "no_alloc" | "no_lock" | "linear")) {
				tcx.dcx().span_err(tool.span, "unknown rust_pure attribute");
			} else if rest[0].as_str() == "linear" {
				if local != ItemLocalId::ZERO
					&& matches!(tcx.def_kind(owner.def_id), DefKind::Struct)
					&& original
						.get(ItemLocalId::ZERO)
						.iter()
						.any(|a| matches!(a,Attribute::Tool(t) if t.span==tool.span))
				{
					continue;
				}
				if local != ItemLocalId::ZERO || !matches!(tcx.def_kind(owner.def_id), DefKind::Struct | DefKind::Enum)
				{
					tcx.dcx()
						.span_err(tool.span, "rust_pure::linear requires a struct or enum");
				} else if !matches!(tool.args, AttrArgs::Empty) {
					tcx.dcx().span_err(tool.span, "rust_pure::linear takes no arguments");
				}
			} else if local != ItemLocalId::ZERO
				|| !matches!(
					tcx.def_kind(owner.def_id),
					DefKind::Fn | DefKind::AssocFn | DefKind::Mod | DefKind::Impl { .. } | DefKind::Trait
				) {
				tcx.dcx().span_err(
					tool.span,
					format!("rust_pure::{} requires a function, module, impl or trait", rest[0]),
				);
			} else if !matches!(tool.args, AttrArgs::Empty) {
				tcx.dcx()
					.span_err(tool.span, format!("rust_pure::{} takes no arguments", rest[0]));
			}
		}
	}
	let attrs = original.get(ItemLocalId::ZERO);
	if audits.is_empty() {
		return original;
	};
	let markers = audits.into_iter().map(|(effect, span, reason)| {
		Attribute::Tool(Box::new(AttrItem {
			path: AttrPath {
				segments: Box::new([Symbol::intern(effect.marker()), reason]),
				span,
			},
			args: AttrArgs::Empty,
			style: rustc_ast::AttrStyle::Outer,
			span,
		}))
	});
	let mut map = original.map.clone();
	map.insert(
		ItemLocalId::ZERO,
		tcx.arena.alloc_from_iter(attrs.iter().cloned().chain(markers)),
	);
	// One compiler process per crate. AttributeMap itself isn't arena-allocatable.
	Box::leak(Box::new(AttributeMap {
		map,
		define_opaque: original.define_opaque,
		opt_hash: original.opt_hash,
	}))
}

pub(crate) fn reason(tcx: TyCtxt<'_>, id: DefId, effect: Effect) -> Option<(Span, Symbol)> {
	#[expect(deprecated, reason = "the marker carries the reason in its second path segment")]
	tcx.get_all_attrs(id).iter().find_map(|attr| {
		if let Attribute::Tool(tool) = attr
			&& let [key, reason] = *tool.path.segments
			&& key.as_str() == effect.marker()
		{
			Some((tool.span, reason))
		} else {
			None
		}
	})
}
