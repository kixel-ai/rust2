//! rust2-extract: the part of rust2-ffi that links rustc's internals. Run as cargo's rustc,
//! it collects the facade's `pub` API once rustc has checked it, merges and checks it
//! against the other targets' and the baseline's, and hands it to a [`Backend`], which
//! generates the export on stable code; and it walks a wasm32 glue crate for what its host
//! lacks.

#![feature(rustc_private)]

extern crate rustc_abi;
extern crate rustc_ast;
extern crate rustc_attr_ir;
extern crate rustc_attr_parsing;
extern crate rustc_crate_store;
extern crate rustc_data_structures;
extern crate rustc_driver;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_infer;
extern crate rustc_interface;
extern crate rustc_lexer;
extern crate rustc_metadata;
extern crate rustc_middle;
extern crate rustc_parse;
extern crate rustc_resolve;
extern crate rustc_session;
extern crate rustc_span;
extern crate rustc_structures;
extern crate rustc_symbol_mangling;
extern crate rustc_trait_selection;

mod collect;
pub mod config;
mod doc;
mod driver;
pub mod leaf;
mod span;
pub mod wasm;

use std::path::Path;

use rust2_ir::ir::{self, Api};
use rust2_ir::report::Report;
use rust2_ir::{Cargo, Diagnostic, SourceSpan, Target};

pub use driver::{Recorded, run};

/// What an export does with the API once the extractor has collected and merged it: all
/// that follows, which needs no compiler.
pub trait Backend: Sync {
	/// The host of `target`, if its binding implements its module's imports, so the export
	/// refuses what the host lacks.
	fn host(&self, target: &str) -> Option<&'static wasm::Host>;

	/// Why the facade's library, named `lib`, cannot export, if it cannot.
	fn refuses(&self, lib: &str) -> Option<String>;

	/// The census of `api`, the library `lib`'s, as Markdown, with what the generators
	/// refuse added to `report`'s refusals; `at` locates a span.
	fn census(&self, api: &Api, report: &mut Report, lib: &str, at: &dyn Fn(SourceSpan) -> String) -> String;

	/// Write the export of `job` into its directory, reporting each error into
	/// `diagnostics`, or fail.
	fn export(&self, job: Job<'_>, diagnostics: &mut Diagnostics) -> Result<(), String>;
}

/// An export the extractor hands its [`Backend`].
pub struct Job<'a> {
	/// The API of every target, merged.
	pub target: Target,
	/// The directory it is written into.
	pub out: &'a Path,
	pub cargo: &'a Cargo,
	/// Where the export records what it wrote, for the next one to reuse.
	pub reuse: Option<&'a Path>,
	/// The API an earlier export wrote, which this one's must not break, as read from its
	/// path, with each span loaded where its file is on this host as it was.
	pub baseline: Option<(&'a Path, Result<Target, String>)>,
}

/// The errors an export reports, after any the extractor reported first.
pub struct Diagnostics {
	earlier: bool,
	list: Vec<Diagnostic>,
}

impl Diagnostics {
	/// Report `diagnostic`.
	pub fn push(&mut self, diagnostic: Diagnostic) {
		self.list.push(diagnostic);
	}

	/// Whether any error has been reported, here or before the export.
	pub fn failed(&self) -> bool {
		self.earlier || !self.list.is_empty()
	}
}

/// The target this rustc compiles for when given none.
pub fn host_tuple() -> &'static str {
	rustc_session::config::host_tuple()
}
