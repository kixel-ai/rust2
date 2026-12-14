//! `lib` mode: compile a library with every local item reachable, and write its library file.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use rustc_driver::Compilation;
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::LocalDefIdSet;
use serde::{Deserialize, Serialize};

use crate::{adt, expansion};

/// What a `lib` compile writes beside its rlib for the overlay.
#[derive(Serialize, Deserialize)]
pub struct File<E = Vec<expansion::Item>> {
	pub adts: Vec<adt::Adt>,
	pub functions: Vec<crate::splice::Function>,
	/// Library code's expanded items, when expansion ran a macro whose output could depend on
	/// `cfg(test)` where the overlay's scan cannot see it.
	pub expansion: Option<E>,
}

impl File {
	/// The file beside a library's rlib `lib<crate><extra-filename>.rlib`, as
	/// `<crate><extra-filename>.vango`.
	pub fn beside(rlib: &Path) -> Option<PathBuf> {
		let stem = rlib.file_stem()?.to_str()?.strip_prefix("lib")?;
		Some(rlib.with_file_name(format!("{stem}.vango")))
	}
}

type Reachable = for<'tcx> fn(TyCtxt<'tcx>, ()) -> LocalDefIdSet;

static DEFAULT_REACHABLE: OnceLock<Reachable> = OnceLock::new();

#[derive(Default)]
pub struct Callbacks {
	expansion: Option<Vec<expansion::Item>>,
}

impl rustc_driver::Callbacks for Callbacks {
	fn config(&mut self, config: &mut Config) {
		separate_incremental(config, "lib");
		config.override_queries = Some(|_, providers| {
			let _ = DEFAULT_REACHABLE.set(providers.queries.reachable_set);
			providers.queries.reachable_set = reachable_set;
		});
	}

	fn after_expansion<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		if expansion::foreign(tcx) {
			let krate = tcx.resolver_for_lowering().1.borrow();
			self.expansion = Some(expansion::items(&krate, |_| false));
		}
		Compilation::Continue
	}

	fn after_analysis<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		let path = tcx.output_filenames(()).with_extension("vango");
		let file = File {
			adts: adt::collect(tcx),
			functions: crate::splice::collect(tcx),
			expansion: self.expansion.take(),
		};
		let json = serde_json::to_string(&file).expect("serializable");
		if let Err(error) = std::fs::write(&path, json) {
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
