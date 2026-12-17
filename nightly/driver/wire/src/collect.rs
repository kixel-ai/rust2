use super::*;
use rustc_ast::{self as ast, ItemKind, ModKind};
use rustc_ast_pretty::pprust;
use rustc_driver::{Callbacks, Compilation};
use rustc_interface::interface::Compiler;
use rustc_middle::ty::TyCtxt;
use rustc_span::{
	Symbol,
	def_id::{DefId, LOCAL_CRATE},
	hygiene::{ExpnKind, MacroKind},
};

#[derive(Default)]
pub struct Collector {
	items: BTreeMap<String, String>,
}

fn module(items: &[Box<ast::Item>], path: &str, out: &mut BTreeMap<String, String>) {
	for item in items {
		let Some(id) = item.kind.ident() else { continue };
		let name = format!("{path}::{}", id.name);
		match &item.kind {
			ItemKind::Mod(_, _, ModKind::Loaded(children, ..)) => module(children, &name, out),
			ItemKind::MacroDef(..) | ItemKind::Trait(..)
				if matches!(
					name.as_str(),
					"hang::catalog::reference::reference" | "hang::catalog::Entry" | "model::names::names"
				) =>
			{
				out.insert(name, pprust::item_to_string(item));
			}
			ItemKind::Struct(..) | ItemKind::Enum(..) => {
				out.insert(name, pprust::item_to_string(item));
			}
			_ => {}
		}
	}
}

pub fn path(tcx: TyCtxt<'_>, id: DefId) -> String {
	let mut parts = vec![];
	let mut next = id;
	while let Some(parent) = tcx.opt_parent(next) {
		if let Some(name) = tcx.opt_item_name(next) {
			parts.push(name.to_string());
		}
		next = parent;
	}
	parts.push(tcx.crate_name(id.krate).to_string());
	parts.reverse();
	parts.join("::")
}

pub fn site(tcx: TyCtxt<'_>, id: DefId) -> String {
	let loc = tcx
		.sess
		.source_map()
		.lookup_char_pos(tcx.def_span(id).source_callsite().lo());
	format!(
		"{}:{}:{}",
		loc.file.name.prefer_local_unconditionally(),
		loc.line,
		loc.col_display + 1
	)
}

impl Callbacks for Collector {
	fn after_crate_root_parsing(&mut self, c: &Compiler, _: &mut ast::Crate) -> Compilation {
		if let Ok(key) = env::var(KEY) {
			c.sess
				.env_depinfo
				.lock()
				.insert((Symbol::intern(KEY), Some(Symbol::intern(&key))));
		}
		Compilation::Continue
	}
	fn after_expansion<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		let krate = tcx.resolver_for_lowering().1.borrow();
		module(&krate.items, tcx.crate_name(LOCAL_CRATE).as_str(), &mut self.items);
		Compilation::Continue
	}
	fn after_analysis<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		let Some(run) = env::var_os(KEY) else {
			return Compilation::Continue;
		};
		let mut side = Sidecar {
			boundaries: BTreeMap::new(),
			krate: tcx.stable_crate_id(LOCAL_CRATE).as_u64(),
			primary: env::var_os("CARGO_PRIMARY_PACKAGE").is_some(),
			types: BTreeMap::new(),
			contracts: BTreeSet::new(),
		};
		let krate = tcx.crate_name(LOCAL_CRATE);
		let names = (krate.as_str() == "model" && env::var_os(ROUTER).is_some())
			.then(|| verify::Verified::resolve(tcx, &self.items, names::group, names::expected))
			.flatten();
		let auth = (krate.as_str() == "moq_auth")
			.then(|| verify::Verified::resolve(tcx, &self.items, auth::group, auth::expected))
			.flatten();
		let hang = match krate.as_str() {
			"hang" => verify::Verified::resolve(tcx, &self.items, hang::group, hang::expected),
			"moq_msf" => verify::Verified::resolve(
				tcx,
				&self.items,
				|n| (n == "reserved_root").then_some("msf"),
				hang::expected,
			),
			"kixel_net" => verify::Verified::resolve(tcx, &self.items, hang::net_group, hang::expected),
			_ => None,
		};
		if let Some(verified) = &hang {
			side.contracts.extend(verified.0.iter().map(|k| k.to_string()));
		}
		let mut adapters = adapters::Adapters::collect(tcx, auth.as_ref(), hang.as_ref());
		if env::var_os(ROUTER).is_some() {
			adapters.http = http::verified::contracts(tcx);
		}
		if side.primary {
			side.boundaries = http::collect(tcx, &adapters);
		}
		for (trait_id, impls) in tcx.all_local_trait_impls(()) {
			let direction = match path(tcx, *trait_id).as_str() {
				"serde_core::ser::Serialize" | "serde::ser::Serialize" => Direction::Output,
				"serde_core::de::Deserialize" | "serde::de::Deserialize" => Direction::Input,
				_ => continue,
			};
			for local in impls {
				let imp = local.to_def_id();
				let ty = tcx.type_of(imp).instantiate_identity().skip_norm_wip();
				let Some(adt) = ty.ty_adt_def() else { continue };
				let id = adt.did();
				if !id.is_local() || !matches!(tcx.def_kind(tcx.parent(id)), rustc_hir::def::DefKind::Mod) {
					continue;
				}
				let name = path(tcx, id);
				let source = self.items.get(&name);

				let mut deps = BTreeMap::new();
				let schema = if let Some(source) = source
					&& tcx.is_automatically_derived(imp)
					&& serde_derive(tcx, imp)
				{
					lower::definition(tcx, adt, imp, direction, source, &mut deps, &adapters)
				} else if let Some((wire, implementation)) = remote(tcx, imp, direction, &name, hang.as_ref())
					&& let Some(source) = self.items.get(&path(tcx, wire.did()))
				{
					lower::definition(tcx, adt, implementation, direction, source, &mut deps, &adapters).and_then(
						|mut def| {
							if name == "hang::catalog::root::Catalog" {
								def.shape = hang::catalog(def.shape, direction)
									.ok_or_else(|| format!("{}: unsupported catalog layout", site(tcx, id)))?;
							}
							Ok(def)
						},
					)
				} else if let Some(verified) = &hang
					&& let Some(def) = hang::manual(tcx, verified, &name, direction, &mut deps, site(tcx, imp))
				{
					Ok(def)
				} else if direction == Direction::Input
					&& let Some(def) = object::reader(tcx, imp)
				{
					Ok(def)
				} else if let Some(auth) = &auth
					&& let Some(def) = auth.manual(&name, direction, &mut deps, site(tcx, imp))
				{
					Ok(def)
				} else if let Some(verified) = &names
					&& let Some(def) = names::definition(tcx, verified, adt, imp, direction)
				{
					Ok(def)
				} else if direction == Direction::Input && name == "api::v1::Patch" && adapters.http.0.contains("patch")
				{
					// Keep the argument in the lock. The accepted keys and null semantics
					// come from applying the patch to the concrete target.
					Ok(Definition {
						parameters: vec!["T".into()],
						docs: BTreeMap::new(),
						shape: verify::checked("rfc7386-declared-fields", rust2_wire::Shape::Parameter("T".into())),
					})
				} else if source.is_none() {
					Err(format!(
						"{}: cannot locate module-level serde source for {name}",
						site(tcx, id)
					))
				} else {
					Err(format!(
						"{}: opaque manual {direction:?} codec for {name}",
						site(tcx, imp)
					))
				};
				side.types.entry(direction).or_default().insert(
					name,
					Entry {
						site: site(tcx, id),
						dependencies: deps.into_iter().collect(),
						schema,
					},
				);
			}
		}
		let file = PathBuf::from(run).join(format!("{:?}.json", tcx.stable_crate_id(LOCAL_CRATE)));
		if let Err(e) = fs::write(file, serde_json::to_vec(&side).expect("serializable sidecar")) {
			tcx.dcx().fatal(e.to_string());
		}
		Compilation::Continue
	}
}

fn serde_derive(tcx: TyCtxt<'_>, imp: DefId) -> bool {
	let expn = tcx.def_span(imp).ctxt().outer_expn_data();
	matches!(expn.kind, ExpnKind::Macro(MacroKind::Derive, _))
		&& expn
			.macro_def_id
			.is_some_and(|m| tcx.crate_name(m.krate).as_str() == "serde_derive")
}

// A remote derive creates inherent functions, never a trait impl. Start at
// the actual trait method so an unused or shadowed mirror cannot claim a root.
fn remote<'tcx>(
	tcx: TyCtxt<'tcx>,
	imp: DefId,
	dir: Direction,
	name: &str,
	verified: Option<&verify::Verified>,
) -> Option<(rustc_middle::ty::AdtDef<'tcx>, DefId)> {
	use rustc_hir::{self as hir, ExprKind};
	use rustc_middle::ty;
	let input = dir == Direction::Input;
	let method = if input { "deserialize" } else { "serialize" };
	let local = tcx
		.associated_items(imp)
		.in_definition_order()
		.find(|m| m.is_fn() && tcx.item_name(m.def_id).as_str() == method)?
		.def_id
		.expect_local();
	let types = tcx.typeck(local);
	let body = tcx.hir_body_owned_by(local);
	let ty::Adt(target, target_args) = tcx.type_of(imp).instantiate_identity().skip_norm_wip().kind() else {
		return None;
	};
	let catalog = name == "hang::catalog::root::Catalog";
	if catalog && !verified?.0.contains("catalog") {
		return None;
	}
	let function =
		if catalog && input {
			// The verified reader runs the strict visitor, then delegates from from_value.
			let from = local_function(tcx, local, "from_value")?;
			if tcx
				.type_of(tcx.inherent_impl_of_assoc(from)?)
				.instantiate_identity()
				.skip_norm_wip()
				.ty_adt_def()
				!= Some(*target)
			{
				return None;
			}
			local_function(tcx, from.expect_local(), method)?
		} else {
			let ExprKind::Block(
				hir::Block {
					stmts: [],
					expr: Some(tail),
					..
				},
				_,
			) = body.value.kind
			else {
				return None;
			};
			let ExprKind::Call(callee, args) = tail.kind else {
				return None;
			};
			if !matches!(callee.kind, ExprKind::Path(_))
				|| args.len() != body.params.len()
				|| !args.iter().zip(body.params).all(|(arg, param)| {
					object::forwarded(arg, param) && types.expr_ty_adjusted(arg) == types.expr_ty(arg)
				}) {
				return None;
			}
			let ty::FnDef(id, _) = types.expr_ty(callee).kind() else {
				return None;
			};
			*id
		};
	let implementation = tcx.inherent_impl_of_assoc(function)?;
	if !implementation.is_local() || tcx.item_name(function).as_str() != method || !serde_derive(tcx, implementation) {
		return None;
	}
	// A specialized or reordered instantiation cannot stand in for the
	// definition's type parameters. Compare the resolved remote signature.
	let ty::Adt(wire, wire_args) = tcx
		.type_of(implementation)
		.instantiate_identity()
		.skip_norm_wip()
		.kind()
	else {
		return None;
	};

	let sig = tcx
		.fn_sig(function)
		.instantiate_identity()
		.skip_norm_wip()
		.skip_binder();
	let remote = if input {
		let ty::Adt(_, args) = sig.output().kind() else {
			return None;
		};
		args.types().next()?
	} else {
		sig.inputs().first()?.peel_refs()
	};
	let ty::Adt(actual, args) = remote.kind() else {
		return None;
	};
	if wire.is_enum() != target.is_enum()
		|| target != actual
		|| args != wire_args
		|| !target_args.types().all(|t| matches!(t.kind(), ty::Param(_)))
	{
		return None;
	}
	// Serde matches on the target enum. It can serialize the bound field
	// even when the mirror declares a different type for that variant.
	if !input && wire.is_enum() {
		for variant in wire.variants() {
			let actual = target.variants().iter().find(|v| v.name == variant.name)?;
			for field in &variant.fields {
				let bound = actual.fields.iter().find(|f| f.name == field.name)?;
				if field.ty(tcx, *wire_args).skip_norm_wip() != bound.ty(tcx, *args).skip_norm_wip() {
					return None;
				}
			}
		}
	}
	if catalog && path(tcx, wire.did()) != "hang::catalog::root::Wire" {
		return None;
	}
	Some((*wire, implementation))
}

// The body fingerprint establishes the control flow. Resolve the callee
// separately so changing an import cannot silently redirect delegation.
fn local_function(tcx: TyCtxt<'_>, owner: rustc_span::def_id::LocalDefId, name: &str) -> Option<DefId> {
	let mut functions = tcx
		.typeck(owner)
		.node_types()
		.items_in_stable_order()
		.into_iter()
		.filter_map(|(_, t)| match t.kind() {
			rustc_middle::ty::FnDef(id, _)
				if id.is_local() && tcx.opt_item_name(*id).is_some_and(|n| n.as_str() == name) =>
			{
				Some(*id)
			}
			_ => None,
		});
	let first = functions.next()?;
	functions.all(|id| id == first).then_some(first)
}
