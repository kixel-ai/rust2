//! `lib` mode: compile a library with every local item reachable, and write its ADT file.

use std::sync::OnceLock;

use rustc_driver::Compilation;
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::LocalDefIdSet;

type Reachable = for<'tcx> fn(TyCtxt<'tcx>, ()) -> LocalDefIdSet;

static DEFAULT_REACHABLE: OnceLock<Reachable> = OnceLock::new();

pub struct Callbacks;

impl rustc_driver::Callbacks for Callbacks {
	fn config(&mut self, config: &mut Config) {
		separate_incremental(config, "lib");
		config.override_queries = Some(|_, providers| {
			let _ = DEFAULT_REACHABLE.set(providers.queries.reachable_set);
			providers.queries.reachable_set = reachable_set;
		});
	}

	fn after_analysis<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		let path = crate::adt::path(tcx);
		if let Err(error) = std::fs::write(&path, crate::adt::dump(tcx)) {
			tcx.dcx().fatal(format!("writing {}: {error}", path.display()));
		}
		Compilation::Continue
	}
}

/// rustc's reachable set plus every local definition, closures and constants' bodies included. A
/// private function then has an exported symbol, and a private generic or inline function or
/// closure has encoded MIR, so an overlay crate can call any of them. Code that inlined a
/// private function still keeps it as a symbol.
fn reachable_set(tcx: TyCtxt<'_>, (): ()) -> LocalDefIdSet {
	let default = DEFAULT_REACHABLE.get().expect("set with the override");
	let mut set = default(tcx, ());
	set.extend(tcx.iter_local_def_id());
	set
}

/// Keep a driver's incremental state apart from stock rustc's, whose cached query results
/// (such as the reachable set) the driver's overrides would otherwise reuse, and back.
pub fn separate_incremental(config: &mut Config, mode: &str) {
	if let Some(dir) = &mut config.opts.incremental {
		dir.push(format!("vango-{mode}"));
	}
}
