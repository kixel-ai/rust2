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
			krate: tcx.stable_crate_id(LOCAL_CRATE).as_u64(),
			primary: env::var_os("CARGO_PRIMARY_PACKAGE").is_some(),
			types: BTreeMap::new(),
		};
		let auth = auth::Verified::resolve(tcx, &self.items);
		let adapters = adapters::Adapters::collect(tcx, auth.as_ref());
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
				let expn = tcx.def_span(imp).ctxt().outer_expn_data();
				let mut deps = BTreeMap::new();
				let schema = if let Some(source) = source
					&& tcx.is_automatically_derived(imp)
					&& matches!(expn.kind, ExpnKind::Macro(MacroKind::Derive, _))
					&& expn
						.macro_def_id
						.is_some_and(|m| tcx.crate_name(m.krate).as_str() == "serde_derive")
				{
					lower::definition(tcx, adt, imp, direction, source, &mut deps, &adapters)
				} else if direction == Direction::Input
					&& let Some(def) = object::reader(tcx, imp)
				{
					Ok(def)
				} else if let Some(auth) = &auth
					&& let Some(def) = auth.manual(&name, direction, &mut deps, site(tcx, imp))
				{
					Ok(def)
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
