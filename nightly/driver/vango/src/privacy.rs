//! The overlay's view of its library's private items: each restricted to a library module is
//! instead restricted to the overlay's module of the same path, which the overlay keeps.
//!
//! Test code then reaches exactly what it reached inside the library.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use rustc_hir::definitions::DefPathData;
use rustc_middle::middle::resolve::ModChild;
use rustc_middle::ty::{AdtDef, TyCtxt, Visibility};
use rustc_middle::util::Providers;
use rustc_session::Session;
use rustc_span::def_id::{CRATE_DEF_INDEX, CrateNum, DefId, DefIndex, LOCAL_CRATE, LocalDefId, ModId};

use crate::adt::Adts;

struct State {
	rlib: PathBuf,
	krate: OnceLock<CrateNum>,
	adts: Adts,
}

static STATE: OnceLock<State> = OnceLock::new();

#[derive(Clone, Copy)]
struct Defaults {
	visibility: for<'tcx> fn(TyCtxt<'tcx>, DefId) -> Visibility<ModId>,
	module_children: for<'tcx> fn(TyCtxt<'tcx>, DefId) -> &'tcx [ModChild],
	adt_def: for<'tcx> fn(TyCtxt<'tcx>, DefId) -> AdtDef<'tcx>,
}

static DEFAULTS: OnceLock<Defaults> = OnceLock::new();

/// Name the library the overlay compiles over, and its ADTs.
pub fn init(rlib: PathBuf, adts: Adts) {
	let rlib = std::fs::canonicalize(&rlib).unwrap_or(rlib);
	assert!(
		STATE
			.set(State {
				rlib,
				krate: OnceLock::new(),
				adts
			})
			.is_ok(),
		"one overlay per process"
	);
}

pub fn provide(_: &Session, providers: &mut Providers) {
	let extern_queries = &mut providers.extern_queries;
	let _ = DEFAULTS.set(Defaults {
		visibility: extern_queries.visibility,
		module_children: extern_queries.module_children,
		adt_def: extern_queries.adt_def,
	});
	extern_queries.visibility = visibility;
	extern_queries.module_children = module_children;
	extern_queries.adt_def = adt_def;
}

fn defaults() -> Defaults {
	*DEFAULTS.get().expect("set with the overrides")
}

fn state() -> &'static State {
	STATE.get().expect("set before the overlay compiles")
}

/// Whether `krate` is the library the overlay compiles over: the crate of the local crate's
/// name loaded from the rlib vango named.
pub fn is_lib(tcx: TyCtxt<'_>, krate: CrateNum) -> bool {
	// Visibility and ADT queries revisit this crate for every field and import.
	if let Some(lib) = state().krate.get() {
		return krate == *lib;
	}
	if krate == LOCAL_CRATE || tcx.crate_name(krate) != tcx.crate_name(LOCAL_CRATE) {
		return false;
	}
	let source = tcx.used_crate_source(krate);
	if source.paths().any(|path| same(path, &state().rlib)) {
		let _ = state().krate.set(krate);
		true
	} else {
		false
	}
}

fn same(path: &Path, rlib: &Path) -> bool {
	path == rlib || std::fs::canonicalize(path).is_ok_and(|path| path == rlib)
}

/// Resolution can ask before all modules exist. Index each new definition once per
/// worker and retry missing paths as expansion adds definitions.
#[derive(Default)]
struct Modules {
	indexed: usize,
	children: HashMap<(DefIndex, DefPathData, u32), DefIndex>,
}

fn mirror(tcx: TyCtxt<'_>, module: DefId) -> Option<DefId> {
	thread_local! {
		static MODULES: RefCell<Modules> = RefCell::default();
	}
	// DefPathHash includes the crate id. Match the path from the overlay root instead.
	let path = tcx.def_path(module).data;
	let defs = tcx.definitions_untracked();
	MODULES.with_borrow_mut(|modules| {
		for index in modules.indexed..defs.num_definitions() {
			let local_def_index = DefIndex::from_usize(index);
			let key = defs.def_key(LocalDefId { local_def_index });
			let segment = key.disambiguated_data;
			if let Some(parent) = key.parent {
				modules
					.children
					.insert((parent, segment.data, segment.disambiguator), local_def_index);
			}
		}
		modules.indexed = defs.num_definitions();
		let mut parent = CRATE_DEF_INDEX;
		for segment in path {
			parent = *modules.children.get(&(parent, segment.data, segment.disambiguator))?;
		}
		Some(
			LocalDefId {
				local_def_index: parent,
			}
			.to_def_id(),
		)
	})
}

fn map(tcx: TyCtxt<'_>, vis: Visibility<ModId>) -> Visibility<ModId> {
	match vis {
		Visibility::Restricted(module) if is_lib(tcx, module.to_def_id().krate) => {
			match mirror(tcx, module.to_def_id()) {
				Some(local) => Visibility::Restricted(ModId::new_unchecked(local)),
				None => vis,
			}
		}
		_ => vis,
	}
}

fn visibility(tcx: TyCtxt<'_>, def_id: DefId) -> Visibility<ModId> {
	let vis = (defaults().visibility)(tcx, def_id);
	if is_lib(tcx, def_id.krate) { map(tcx, vis) } else { vis }
}

fn module_children(tcx: TyCtxt<'_>, def_id: DefId) -> &[ModChild] {
	let children = (defaults().module_children)(tcx, def_id);
	if !is_lib(tcx, def_id.krate) {
		return children;
	}
	tcx.arena.alloc_from_iter(children.iter().map(|child| ModChild {
		ident: child.ident,
		res: child.res,
		vis: map(tcx, child.vis),
		reexport_chain: child.reexport_chain.clone(),
	}))
}

fn adt_def(tcx: TyCtxt<'_>, def_id: DefId) -> AdtDef<'_> {
	if !is_lib(tcx, def_id.krate) {
		return (defaults().adt_def)(tcx, def_id);
	}
	state().adts.build(tcx, def_id, |field| field_vis(tcx, field))
}

fn field_vis(tcx: TyCtxt<'_>, field: DefId) -> Visibility<ModId> {
	map(tcx, (defaults().visibility)(tcx, field))
}

/// Intern every library ADT through [`adt_def`] before analysis decodes a type naming one.
///
/// The library's metadata encodes each type with its whole ADT definition, and rustc keeps the
/// first definition it interns for a `DefId`, so a type decoded before this would carry the
/// library's own field visibility. That is refused rather than compiled with it.
pub fn intern(tcx: TyCtxt<'_>) -> Result<(), String> {
	for did in state().adts.dids(tcx) {
		let adt = tcx.adt_def(did);
		if adt.all_fields().any(|field| field.vis != field_vis(tcx, field.did)) {
			return Err(format!(
				"`{}` was decoded before the overlay could define it",
				tcx.def_path_str(did)
			));
		}
	}
	Ok(())
}
