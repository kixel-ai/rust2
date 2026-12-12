//! The tests a test crate's harness lists, read from the expanded crate.

use std::collections::BTreeSet;

use rustc_ast::visit::{self, Visitor};
use rustc_ast::{self as ast};
use rustc_driver::Compilation;
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::TyCtxt;
use rustc_span::sym;

use crate::expansion;

/// Every test's path, from the `#[rustc_test_marker]` the harness puts on each.
pub fn collect(tcx: TyCtxt<'_>) -> BTreeSet<String> {
	let krate = tcx.resolver_for_lowering().1.borrow();
	let mut markers = Markers::default();
	visit::walk_crate(&mut markers, &krate);
	markers.0
}

#[derive(Default)]
struct Markers(BTreeSet<String>);

impl<'ast> Visitor<'ast> for Markers {
	fn visit_item(&mut self, item: &'ast ast::Item) {
		for attr in &item.attrs {
			if attr.has_name(sym::rustc_test_marker)
				&& let Some(name) = attr.value_str()
			{
				self.0.insert(name.to_string());
			}
		}
		visit::walk_item(self, item);
	}
}

/// Expand the original crate, silently, list its tests, and, given the `lib` compile's
/// expansion, find the first library item that expands differently here.
#[derive(Default)]
pub struct Original {
	/// The `lib` compile's library items, and the source of each test item the overlay kept.
	pub expected: Option<(Vec<expansion::Item>, Vec<expansion::Range>)>,
	pub tests: Option<BTreeSet<String>>,
	/// The first library item whose expansion differs, or `None` when they all match.
	pub differs: Option<String>,
}

impl rustc_driver::Callbacks for Original {
	fn config(&mut self, config: &mut Config) {
		config.psess_created = Some(Box::new(|psess| psess.dcx().make_silent()));
		// No incremental state: this compile stops after expansion.
		config.opts.incremental = None;
	}

	fn after_expansion<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		self.tests = Some(collect(tcx));
		if let Some((lib, ranges)) = &self.expected {
			let krate = tcx.resolver_for_lowering().1.borrow();
			let test = expansion::items(&krate, |item| expansion::is_test(tcx.sess, ranges, item));
			self.differs = first_difference(lib, &test);
		}
		Compilation::Stop
	}
}

/// The first item of `lib` that `test` lacks or holds a different expansion of, or the first
/// item only `test` holds.
fn first_difference(lib: &[expansion::Item], test: &[expansion::Item]) -> Option<String> {
	let (mut lib, mut test) = (lib.iter(), test.iter());
	loop {
		match (lib.next(), test.next()) {
			(None, None) => return None,
			(Some(lib), Some(test)) if lib == test => {}
			(Some(item), _) | (None, Some(item)) => return Some(item.name.clone()),
		}
	}
}
