//! Select callable API paths, keeping the local span that exposes a foreign definition.
use rust2_driver::reach::{self, Node};
use rustc_data_structures::fx::{FxHashMap, FxHashSet, FxIndexMap};
use rustc_hir::def::{DefKind, Res};
use rustc_infer::{infer::TyCtxtInferExt, traits::ObligationCause};
use rustc_middle::middle::privacy::Level;
use rustc_middle::ty::{self, CallerBoundsIterator, GenericArgs, Instance, TyCtxt, TypeVisitableExt, TypingEnv};
use rustc_span::{
	Span, Symbol,
	def_id::{DefId, LOCAL_CRATE},
	kw,
};
use rustc_trait_selection::traits::ObligationCtxt;
use std::collections::VecDeque;

pub(crate) type Roots<'tcx> = FxIndexMap<Node<'tcx>, Vec<(String, Span)>>;

fn function<'tcx>(tcx: TyCtxt<'tcx>, id: DefId, parent: GenericArgs<'tcx>) -> Node<'tcx> {
	let identity = GenericArgs::identity_for_item(tcx, id);
	let args = parent.extend_to(tcx, id, |param, _| identity[param.index as usize]);
	let args = tcx.erase_and_anonymize_regions(args);
	let instance = Instance::new_raw(id, args);
	if !args.has_param() {
		return Node::Fn(instance);
	}
	// Keep the root's bounds with each generic instance. The same helper<T>
	// can be reached under different bounds from two independent APIs.
	let env = ty::EarlyBinder::bind(tcx, TypingEnv::post_analysis(tcx, id))
		.instantiate(tcx, args)
		.skip_norm_wip();
	// After specializing a method, e.g. Iterator::map for Incoming, a
	// concrete Self: Iterator assumption hides the actual Item projection.
	let bounds = env.param_env.caller_bounds().all_clauses(tcx);
	let params = ty::ParamEnv::new(tcx, bounds.iter().filter(|clause| clause.has_param()));
	Node::Generic(instance, TypingEnv::new(params, ty::TypingMode::PostAnalysis))
}

pub(crate) fn collect<'tcx>(tcx: TyCtxt<'tcx>, annotated: bool, attribute: &str) -> Roots<'tcx> {
	let mut roots = Roots::default();
	let mut add = |node, name, span| {
		roots.entry(node).or_default().push((name, span));
	};
	let entry = tcx.entry_fn(());
	if !annotated {
		if let Some((id, _)) = entry {
			add(
				function(tcx, id, GenericArgs::empty()),
				tcx.def_path_str(id),
				tcx.def_span(id),
			);
		} else {
			exports(tcx, &mut add);
		}
	}
	// Attributes can select private functions, including all methods in an impl.
	// Effective visibility additionally finds trait implementations with no named path.
	let path = [Symbol::intern("rust_pure"), Symbol::intern(attribute)];
	for local in tcx.hir_crate_items(()).definitions() {
		let id = local.to_def_id();
		if !matches!(tcx.def_kind(id), DefKind::Fn | DefKind::AssocFn) || !tcx.is_mir_available(id) {
			continue;
		}
		let mut selected = false;
		let mut owner = Some(id);
		while let Some(item) = owner {
			if tcx.tool_attrs(item, &path).next().is_some() {
				selected = true;
				break;
			}
			owner = tcx.opt_parent(item);
		}
		if selected
			|| (!annotated
				&& entry.is_none()
				&& tcx
					.effective_visibilities(())
					.is_public_at_level(local, Level::ReachableThroughImplTrait))
		{
			roots
				.entry(function(tcx, id, GenericArgs::empty()))
				.or_insert_with(|| vec![(tcx.def_path_str(id), tcx.def_span(id))]);
		}
	}
	roots
}

fn exports<'tcx>(tcx: TyCtxt<'tcx>, add: &mut impl FnMut(Node<'tcx>, String, Span)) {
	let traits = std::cell::OnceCell::new();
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
				DefKind::Fn => add(function(tcx, id, GenericArgs::empty()), name, span),
				DefKind::Static { .. } => add(Node::Static(id), name, span),
				DefKind::Const => match tcx.const_eval_poly(id) {
					Ok(value) => reach::constant(tcx, value, |node| add(node, name.clone(), span)),
					Err(err) => err.emit_note(tcx),
				},
				DefKind::Trait => {
					for method in tcx.provided_trait_methods(id) {
						add(
							function(tcx, method.def_id, GenericArgs::empty()),
							format!("{name}::{}", method.name()),
							via.unwrap_or_else(|| tcx.def_span(method.def_id)),
						);
					}
				}
				DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::TyAlias => {
					if id.is_local() && kind != DefKind::TyAlias {
						// Effective visibility covers local types, including unnamed paths.
						continue;
					}
					let ty = tcx.type_of(id).instantiate_identity();
					let Ok(ty) = tcx.try_normalize_erasing_regions(TypingEnv::post_analysis(tcx, id), ty) else {
						continue;
					};
					let Some(adt) = ty.ty_adt_def() else { continue };
					let impls = traits.get_or_init(|| trait_impls(tcx));
					for &imp in tcx
						.inherent_impls(adt.did())
						.iter()
						.chain(impls.get(&adt.did()).into_iter().flatten())
					{
						let parent = if kind == DefKind::TyAlias {
							let Some(args) = alias_args(tcx, id, ty, imp) else {
								continue;
							};
							args
						} else {
							GenericArgs::identity_for_item(tcx, imp)
						};
						let mut expose = |method: &ty::AssocItem, args| {
							let node = function(tcx, method.def_id, args);
							if let Node::Fn(instance) | Node::Generic(instance, _) = node
								&& !tcx.instantiate_and_check_impossible_clauses((method.def_id, instance.args))
							{
								add(node, format!("{name}::{}", method.name()), span);
							}
						};
						for method in tcx.associated_items(imp).in_definition_order() {
							if method.is_fn() && method.visibility(tcx).is_public() {
								expose(method, parent);
							}
						}
						if let Some(tr) = tcx.impl_opt_trait_ref(imp) {
							let tr = tr.instantiate(tcx, parent).skip_norm_wip();
							for method in tcx.provided_trait_methods(tr.def_id) {
								if !tcx.impl_item_implementor_ids(imp).contains_key(&method.def_id)
									&& !tcx.is_impossible_associated_item((imp, method.def_id))
								{
									expose(method, tr.args);
								}
							}
						}
					}
				}
				_ => {}
			}
		}
	}
}

// A dependency can implement its own trait on a type from another crate.
// Index these impls once across the dependency graph, including facade crates.
fn trait_impls(tcx: TyCtxt<'_>) -> FxHashMap<DefId, Vec<DefId>> {
	let mut index = FxHashMap::default();
	for &krate in tcx.crates(()) {
		for &imp in tcx.trait_impls_in_crate(krate) {
			let tr = tcx.impl_trait_ref(imp).instantiate_identity().skip_norm_wip();
			if let Some(adt) = tr.self_ty().ty_adt_def()
				&& tcx.visibility(tr.def_id).is_public()
			{
				index.entry(adt.did()).or_insert_with(Vec::new).push(imp);
			}
		}
	}
	index
}

// Unify both sides so a partially generic alias also exposes specialized impls.
// Bind the remaining variables to identity parameters before leaving inference.
fn alias_args<'tcx>(tcx: TyCtxt<'tcx>, alias: DefId, ty: ty::Ty<'tcx>, imp: DefId) -> Option<GenericArgs<'tcx>> {
	let (infcx, env) = tcx
		.infer_ctxt()
		.build_with_typing_env(TypingEnv::post_analysis(tcx, alias));
	let ocx = ObligationCtxt::new(&infcx);
	let cause = ObligationCause::dummy();
	let fresh = |id| infcx.fresh_args_for_item(tcx.def_span(alias), id);
	let args = fresh(imp);
	let params = fresh(alias);
	let target = ty::EarlyBinder::bind(tcx, ty).instantiate(tcx, params).skip_norm_wip();
	let source = tcx.type_of(imp).instantiate(tcx, args).skip_norm_wip();
	ocx.eq(&cause, env, source, target).ok()?;
	for (id, vars) in [(imp, args), (alias, params)] {
		for (var, param) in vars.iter().zip(GenericArgs::identity_for_item(tcx, id).iter()) {
			let arg = infcx.deeply_resolve_ignoring_regions(var);
			if arg.as_type().is_some_and(|t| t.is_ty_var()) || arg.as_const().is_some_and(|c| c.is_ct_infer()) {
				ocx.eq(&cause, env, arg, param).ok()?;
			}
		}
	}
	let args = tcx.erase_and_anonymize_regions(infcx.deeply_resolve_ignoring_regions(args));
	(!tcx.instantiate_and_check_impossible_clauses((imp, args))).then_some(args)
}

pub(crate) fn llvm(tcx: TyCtxt<'_>, mut id: DefId) -> bool {
	let path = [Symbol::intern("rust_pure"), Symbol::intern("no_panic")];
	loop {
		if tcx.tool_attrs(id, &path).any(crate::audit::llvm) {
			return true;
		}
		let Some(parent) = tcx.opt_parent(id) else { return false };
		id = parent;
	}
}
