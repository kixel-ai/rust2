//! Library code as expansion left it, one hash per item, so the test build's original crate can
//! prove its library code expands as the `lib` compile's did.
//!
//! A macro another crate defines, or a file `include!` reads, can expand differently under
//! `cfg(test)` where no scan of the unexpanded source sees it, such as `mockall_double`'s
//! `#[double]`, which imports a mock in place of the real type.

use std::hash::{DefaultHasher, Hash, Hasher};

use rustc_ast::{self as ast, ItemKind, ModKind};
use rustc_ast_pretty::pprust;
use rustc_middle::ty::TyCtxt;
use rustc_span::hygiene::{AstPass, ExpnKind, HygieneRemapper, LocalExpnId, LocalExpnIdRemapper, MacroKind};
use rustc_span::{FileName, Span, sym};
use serde::{Deserialize, Serialize};

/// One library item: what a refusal names it, and its expanded form's hash.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
	pub name: String,
	pub hash: u64,
}

/// Whether expansion ran `include!` or a macro some crate besides `std`, `core`, and `alloc`
/// defines, whose output could depend on `cfg(test)` where the overlay's scan cannot see it.
pub fn foreign(tcx: TyCtxt<'_>) -> bool {
	let count = LocalExpnIdRemapper::with(|remapper| remapper.len());
	// Index 0 is the root, which no macro made.
	(1..count).any(|index| {
		let data = LocalExpnId::from_usize(index).expn_data();
		let ExpnKind::Macro(kind, name) = data.kind else {
			return false;
		};
		let Some(def) = data.macro_def_id else {
			return false;
		};
		if kind == MacroKind::Bang && name == sym::include {
			return true;
		}
		!def.is_local() && ![sym::std, sym::core, sym::alloc].contains(&tcx.crate_name(def.krate))
	})
}

/// Each library item of the expanded crate, in order, leaving out those `test` says are test
/// items. A module counts by its own attributes and name, and its items follow it.
pub fn items(krate: &ast::Crate, test: impl Fn(&ast::Item) -> bool) -> Vec<Item> {
	let mut out = Vec::new();
	module(&krate.items, "crate", &test, &mut out);
	out
}

fn module(items: &[Box<ast::Item>], path: &str, test: &impl Fn(&ast::Item) -> bool, out: &mut Vec<Item>) {
	for item in items {
		if test(item) {
			continue;
		}
		let mut hasher = DefaultHasher::new();
		if let ItemKind::Mod(_, ident, ModKind::Loaded(children, ..)) = &item.kind {
			for attr in &item.attrs {
				pprust::attribute_to_string(attr).hash(&mut hasher);
			}
			pprust::vis_to_string(&item.vis).hash(&mut hasher);
			ident.as_str().hash(&mut hasher);
			let child = format!("{path}::{ident}");
			out.push(Item {
				name: format!("`{child}`"),
				hash: hasher.finish(),
			});
			module(children, &child, test, out);
			continue;
		}
		let text = pprust::item_to_string(item);
		text.hash(&mut hasher);
		let name = match item.kind.ident() {
			Some(ident) => format!("`{path}::{ident}`"),
			// An impl or import by its first line, past its attributes.
			None => {
				let line = (text.lines().map(str::trim))
					.find(|line| !line.starts_with("#["))
					.unwrap_or_default();
				format!("`{}` in `{path}`", line.trim_end_matches(" {"))
			}
		};
		out.push(Item {
			name,
			hash: hasher.finish(),
		});
	}
}

/// The source of a test item the overlay kept, as a file and the byte range within it, so the
/// original crate's expansion can tell test items, and what they expanded to, from library code.
#[derive(Clone)]
pub struct Range {
	file: FileName,
	start: u32,
	end: u32,
}

impl Range {
	/// The range of `item`, with its attributes.
	pub fn of(sess: &rustc_session::Session, item: &ast::Item) -> Self {
		let span = (item.attrs.iter()).fold(item.span, |span, attr| span.to(attr.span));
		let (file, start, end) = locate(sess, span);
		Self { file, start, end }
	}
}

fn locate(sess: &rustc_session::Session, span: Span) -> (FileName, u32, u32) {
	let source_map = sess.source_map();
	let lo = source_map.lookup_byte_offset(span.lo());
	let hi = source_map.lookup_byte_offset(span.hi());
	(lo.sf.name.clone(), lo.pos.0, hi.pos.0)
}

/// Whether an item of the original crate's test build is a test item: one the overlay kept as
/// a test item or one such an item expanded to, or the test harness's own.
pub fn is_test(sess: &rustc_session::Session, ranges: &[Range], item: &ast::Item) -> bool {
	if item.attrs.iter().any(|attr| attr.has_name(sym::rustc_test_marker)) {
		return true;
	}
	let mut ctxt = item.span.ctxt();
	while !ctxt.is_root() {
		let data = ctxt.outer_expn_data();
		if matches!(data.kind, ExpnKind::AstPass(AstPass::TestHarness)) {
			return true;
		}
		ctxt = data.call_site.ctxt();
	}
	let (file, start, end) = locate(sess, item.span.source_callsite());
	ranges
		.iter()
		.any(|range| range.file == file && range.start <= start && end <= range.end)
}
