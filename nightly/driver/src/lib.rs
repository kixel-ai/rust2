//! The front end rust2's rustc drivers share.
//!
//! A Cargo driver binary is two programs. Run directly, it is a CLI that runs cargo on a
//! package with itself, or the [`launch`]er that started it, as rustc's wrapper ([`cargo`]).
//! Run by cargo as that wrapper, it is rustc ([`rustc`]), which compiles every crate as rustc
//! would and hands the configured library to the driver's callbacks. A translator structures
//! each function's control flow into its own statements with [`cfg`]. Whole-program analyses
//! follow monomorphized MIR with [`reach`], and take on trust only what [`trust`] allows. A
//! driver invoked directly as a compiler uses [`rustc::init`] and [`rustc::session`] without
//! the Cargo wrapper.

#![feature(rustc_private)]

extern crate rustc_ast;
extern crate rustc_attr_ir;
extern crate rustc_data_structures;
extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_metadata;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;

pub use rust2_driver_launch::cargo;
pub mod cfg;
mod metadata;
pub mod reach;
pub mod rustc;
pub mod trust;
mod vec;

pub use vec::normalize_vec_literals;

pub use rust2_driver_launch as launch;

use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::DefId;
use rustc_span::hygiene::{ExpnKind, MacroKind};

/// Whether impl `imp` is one of core's built-in derives, whose body a translator may assume.
/// `#[automatically_derived]` alone proves nothing: a procedural macro, or a hand-written
/// impl, can carry it over its own logic. The derive must come from the `core` this compiles
/// against, found by its `Clone` lang item, since a crate's name can be another's under a
/// Cargo alias.
pub fn builtin_derived(tcx: TyCtxt<'_>, imp: DefId) -> bool {
	let expn = tcx.def_span(imp).ctxt().outer_expn_data();
	let core = tcx.lang_items().clone_trait().map(|c| c.krate);
	tcx.is_automatically_derived(imp)
		&& matches!(expn.kind, ExpnKind::Macro(MacroKind::Derive, _))
		&& expn.macro_def_id.is_some_and(|m| Some(m.krate) == core)
}
