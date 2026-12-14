//! A single existing definition, kept at its source span and compiled against its own library.
//! The library supplies both the path to cut and the exact instance to replace.

use std::{path::PathBuf, process::ExitCode, sync::OnceLock};

use rustc_ast::{self as ast, AssocItemKind, ItemKind};
use rustc_driver::Compilation;
use rustc_hir::def::DefKind;
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::{self, Instance, TyCtxt};
use rustc_session::Session;
use rustc_span::{
	Span,
	def_id::{DefId, LocalDefId},
};
use serde::{Deserialize, Serialize};

use crate::{adt, overlay, privacy};

#[derive(Serialize, Deserialize, PartialEq)]
struct Position {
	file: PathBuf,
	line: usize,
	column: usize,
}

fn position(sess: &Session, span: Span) -> Option<Position> {
	let loc = sess.source_map().lookup_char_pos(span.lo());
	let file = loc.file.name.clone().into_local_path()?;
	Some(Position {
		file,
		line: loc.line,
		column: loc.col.0,
	})
}

/// The identity of an unexpanded function in the baseline, before any edit.
#[derive(Serialize, Deserialize)]
pub struct Function {
	at: Position,
	pub module: Vec<String>,
	def: adt::Hash,
}

pub fn collect(tcx: TyCtxt<'_>) -> Vec<Function> {
	tcx.hir_crate_items(())
		.definitions()
		.filter_map(|id| {
			let mut parent = tcx.opt_parent(id.to_def_id())?;
			match tcx.def_kind(id) {
				DefKind::Fn => {}
				DefKind::AssocFn if tcx.def_kind(parent) == (DefKind::Impl { of_trait: false }) => {
					parent = tcx.parent(parent)
				}
				_ => return None,
			}
			let span = tcx.def_ident_span(id)?;
			if span.from_expansion() || tcx.generics_of(id).requires_monomorphization(tcx) {
				return None;
			}
			let mut module = Vec::new();
			while !parent.is_crate_root() {
				if tcx.def_kind(parent) != DefKind::Mod {
					return None;
				}
				module.push(tcx.item_name(parent).to_string());
				parent = tcx.parent(parent);
			}
			module.reverse();
			Some(Function {
				at: position(tcx.sess, span)?,
				module,
				def: adt::hash(tcx, id.to_def_id()),
			})
		})
		.collect()
}

impl Function {
	pub fn keep(&self, sess: &Session, item: &mut ast::Item, depth: usize) -> bool {
		if depth != self.module.len() {
			return false;
		}
		let matches = |f: &ast::Fn| position(sess, f.ident.span).as_ref() == Some(&self.at);
		match &mut item.kind {
			ItemKind::Fn(f) => matches(f),
			ItemKind::Impl(i) if i.of_trait.is_none() => {
				i.items
					.retain(|member| matches!(&member.kind, AssocItemKind::Fn(f) if matches(f)));
				!i.items.is_empty()
			}
			_ => false,
		}
	}
}

pub fn run(args: &[String]) -> ExitCode {
	let [exe, _, file, line, column, rest @ ..] = args else {
		return overlay::refuse("missing splice position");
	};
	let (Ok(line), Ok(column)) = (line.parse(), column.parse()) else {
		return overlay::refuse("invalid splice position");
	};
	let at = Position {
		file: file.into(),
		line,
		column,
	};
	// Only the unit-test overlay compares every expanded item.
	let baseline = match overlay::baseline::<serde::de::IgnoredAny>(rest) {
		Ok(baseline) => baseline,
		Err(reason) => return overlay::refuse(&reason),
	};
	let mut matches = baseline.functions.into_iter().filter(|f| f.at == at);
	let (Some(target), None) = (matches.next(), matches.next()) else {
		return overlay::refuse("no unique baseline definition at that position");
	};
	let mut rustc = vec![exe.clone()];
	rustc.extend_from_slice(rest);
	let mut callbacks = Callbacks { target, refusal: None };
	let status = rust2_driver::rustc::session(&rustc, &mut callbacks);
	match callbacks.refusal {
		Some(reason) => overlay::refuse(&reason),
		None => status,
	}
}

struct Callbacks {
	target: Function,
	refusal: Option<String>,
}

struct Replacement {
	local: LocalDefId,
	original: DefId,
}

static REPLACEMENT: OnceLock<Replacement> = OnceLock::new();
type SymbolName = for<'tcx> fn(TyCtxt<'tcx>, Instance<'tcx>) -> ty::SymbolName<'tcx>;
static SYMBOL_NAME: OnceLock<SymbolName> = OnceLock::new();

impl rustc_driver::Callbacks for Callbacks {
	fn config(&mut self, config: &mut Config) {
		config.override_queries = Some(|sess, providers| {
			privacy::provide(sess, providers);
			let q = &mut providers.queries;
			let _ = SYMBOL_NAME.set(q.symbol_name);
			q.symbol_name = |tcx, instance| {
				let default = SYMBOL_NAME.get().unwrap();
				if let Some(r) = REPLACEMENT.get()
					&& instance.def == ty::InstanceKind::Item(r.local.to_def_id())
				{
					return default(tcx, Instance::mono(tcx, r.original));
				}
				default(tcx, instance)
			};
			q.reachable_set = |_, ()| [REPLACEMENT.get().unwrap().local].into_iter().collect();
			// The local map is keyed by LocalDefId and cannot hold the external type.
			// Leave only the original visible to lookup, including recursive calls.
			// Its symbol is the definition above, predeclared in this same CGU.
			q.crate_inherent_impls = |tcx, ()| (tcx.arena.alloc(ty::CrateInherentImpls::default()), Ok(()));
		});
	}

	fn after_crate_root_parsing(&mut self, compiler: &Compiler, krate: &mut ast::Crate) -> Compilation {
		// Extra rustflags can override the dev profile and inline the old body.
		if compiler.sess.opts.optimize != rustc_session::config::OptLevel::No {
			self.refusal = Some("optimized callers may contain the original body".into());
			return Compilation::Stop;
		}
		if let Err(reason) = overlay::Cut::new(&compiler.sess).krate(krate, Some(&self.target)) {
			self.refusal = Some(reason);
			return Compilation::Stop;
		}
		Compilation::Continue
	}

	fn after_expansion<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		if let Err(reason) = privacy::intern(tcx) {
			self.refusal = Some(reason);
			return Compilation::Stop;
		}
		let Some(replacement) = verify(tcx, &self.target) else {
			self.refusal = Some("the replacement does not match the baseline definition".into());
			return Compilation::Stop;
		};
		assert!(REPLACEMENT.set(replacement).is_ok());
		Compilation::Continue
	}
}

fn verify(tcx: TyCtxt<'_>, target: &Function) -> Option<Replacement> {
	let original = adt::resolve(tcx, target.def);
	if !privacy::is_lib(tcx, original.krate) {
		return None;
	}
	let mut local = None;
	let mut implementation = None;
	for id in tcx.hir_crate_items(()).definitions() {
		match tcx.def_kind(id) {
			DefKind::Impl { of_trait: false } if implementation.is_none() => implementation = Some(id),
			DefKind::Impl { .. } => return None,
			DefKind::Fn | DefKind::AssocFn if local.is_none() => local = Some(id),
			DefKind::Fn | DefKind::AssocFn => return None,
			_ => {}
		}
	}
	let local = local?;
	let did = local.to_def_id();
	let signature = |id: DefId| tcx.anonymize_bound_vars(tcx.fn_sig(id).instantiate_identity().skip_norm_wip());
	if tcx.def_kind(original) != tcx.def_kind(local)
		|| tcx.item_name(original) != tcx.item_name(did)
		|| tcx.generics_of(local).requires_monomorphization(tcx)
		|| tcx.generics_of(original).requires_monomorphization(tcx)
		|| signature(original) != signature(did)
	{
		return None;
	}
	match (tcx.def_kind(local), implementation) {
		(DefKind::Fn, None) => {}
		(DefKind::AssocFn, Some(id)) if tcx.parent(did) == id.to_def_id() => {
			let old = tcx.parent(original);
			let self_ty = tcx.type_of(id).instantiate_identity().skip_norm_wip();
			let ty::Adt(adt, _) = self_ty.kind() else {
				return None;
			};
			if adt.did().krate != original.krate
				|| tcx.def_kind(old) != (DefKind::Impl { of_trait: false })
				|| tcx.type_of(old).instantiate_identity().skip_norm_wip() != self_ty
				|| tcx.associated_item(original).is_method() != tcx.associated_item(did).is_method()
			{
				return None;
			}
		}
		_ => return None,
	}
	Some(Replacement { local, original })
}
