//! Select callable API paths, keeping the local span that exposes a foreign definition.
use rust2_driver::reach::Node;
use rustc_attr_ir::AttrArgs;
use rustc_data_structures::fx::{FxHashSet, FxIndexMap};
use rustc_hir::def::{DefKind, Res};
use rustc_middle::ty::{GenericArgs, Instance, TyCtxt};
use rustc_span::{
	Span, Symbol,
	def_id::{DefId, LOCAL_CRATE},
	kw,
};
use std::collections::VecDeque;

pub(crate) type Roots<'tcx> = FxIndexMap<Node<'tcx>, (String, Span)>;

pub(crate) fn collect(tcx: TyCtxt<'_>, annotated: bool) -> Roots<'_> {
	let mut roots = Roots::default();
	let mut add = |id: DefId, name: String, span: Span| {
		let node = match tcx.def_kind(id) {
			DefKind::Static { .. } => Node::Static(id),
			_ => Node::Fn(Instance::new_raw(
				id,
				tcx.erase_and_anonymize_regions(GenericArgs::identity_for_item(tcx, id)),
			)),
		};
		roots.entry(node).or_insert((name, span));
	};
	let entry = tcx.entry_fn(());
	if !annotated {
		if let Some((id, _)) = entry {
			add(id, tcx.def_path_str(id), tcx.def_span(id));
		} else {
			exports(tcx, &mut add);
		}
	}
	// Attributes can select private functions, including all methods in an impl.
	// Effective visibility additionally finds trait implementations with no named path.
	let path = [Symbol::intern("rust_pure"), Symbol::intern("pure")];
	for local in tcx.hir_crate_items(()).definitions() {
		let id = local.to_def_id();
		if !matches!(tcx.def_kind(id), DefKind::Fn | DefKind::AssocFn) || !tcx.is_mir_available(id) {
			continue;
		}
		let mut selected = false;
		let mut owner = Some(id);
		while let Some(item) = owner {
			for attr in tcx.tool_attrs(item, &path) {
				if !matches!(attr.args, AttrArgs::Empty) {
					tcx.dcx().span_err(attr.span, "rust_pure::pure takes no arguments");
				}
				selected = true;
			}
			owner = tcx.opt_parent(item);
		}
		if selected || (!annotated && entry.is_none() && tcx.effective_visibilities(()).is_exported(local)) {
			add(id, tcx.def_path_str(id), tcx.def_span(id));
		}
	}
	roots
}

fn exports(tcx: TyCtxt<'_>, add: &mut impl FnMut(DefId, String, Span)) {
	let root = LOCAL_CRATE.as_def_id();
	let mut queue = VecDeque::from([(root, tcx.crate_name(LOCAL_CRATE).to_string(), None)]);
	let mut seen = FxHashSet::default();
	seen.insert(root);
	while let Some((module, prefix, via)) = queue.pop_front() {
		let children = match module.as_local() {
			Some(local) => tcx.module_children_local(local),
			None => tcx.module_children(module),
		};
		for child in children {
			let Res::Def(kind, id) = child.res else { continue };
			if !child.vis.is_public() || child.ident.name == kw::Underscore || !seen.insert(id) {
				continue;
			}
			let name = format!("{prefix}::{}", child.ident);
			let via = via.or_else(|| child.reexport_chain.first()?.id().map(|id| tcx.def_span(id)));
			let span = via.unwrap_or(child.ident.span);
			match kind {
				DefKind::Mod => queue.push_back((id, name, via)),
				DefKind::Fn | DefKind::Static { .. } => add(id, name, span),
				DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::Trait | DefKind::TyAlias => {
					let id = if kind == DefKind::TyAlias {
						let Some(adt) = tcx.type_of(id).instantiate_identity().skip_norm_wip().ty_adt_def() else {
							continue;
						};
						adt.did()
					} else {
						id
					};
					let via = via.or((kind == DefKind::TyAlias).then_some(span));
					let impls = if kind == DefKind::Trait {
						std::slice::from_ref(&id)
					} else {
						tcx.inherent_impls(id)
					};
					for &imp in impls {
						for method in tcx.associated_items(imp).in_definition_order() {
							if method.is_fn()
								&& method.visibility(tcx).is_public()
								&& (kind != DefKind::Trait || method.defaultness(tcx).has_value())
							{
								add(
									method.def_id,
									format!("{name}::{}", method.name()),
									via.unwrap_or_else(|| tcx.def_span(method.def_id)),
								);
							}
						}
					}
				}
				_ => {}
			}
		}
	}
}
