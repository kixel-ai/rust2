//! The overlay's view of its library's private items: each restricted to a library module is
//! instead restricted to the overlay's module of the same path, which the overlay keeps.
//!
//! Test code then reaches exactly what it reached inside the library.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, OnceLock};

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

/// The overlay's module of the same path as the library's `module`, once the overlay defines it.
///
/// A path's `DefPathHash` hashes its crate's id into every segment, so the overlay's module is
/// found by walking its definitions from the root, segment by segment. Each segment carries its
/// disambiguator, which a module, unique by name in the type namespace, keeps at 0 in both.
fn mirror(tcx: TyCtxt<'_>, module: DefId) -> Option<DefId> {
	let mut mirrors = MIRRORS.lock().expect("not poisoned");
	if let Some(local) = mirrors.get(&module) {
		return Some(*local);
	}
	let path = tcx.def_path(module).data;
	let defs = tcx.definitions_untracked();
	let mut parent = CRATE_DEF_INDEX;
	'segments: for segment in path {
		for index in 0..defs.num_definitions() {
			let id = LocalDefId {
				local_def_index: DefIndex::from_usize(index),
			};
			let key = defs.def_key(id);
			if key.parent == Some(parent) && key.disambiguated_data == segment {
				parent = id.local_def_index;
				continue 'segments;
			}
		}
		return None;
	}
	let local = LocalDefId {
		local_def_index: parent,
	}
	.to_def_id();
	mirrors.insert(module, local);
	Some(local)
}

/// Each library module's overlay module, found once each exists.
static MIRRORS: LazyLock<Mutex<HashMap<DefId, DefId>>> = LazyLock::new(Mutex::default);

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
