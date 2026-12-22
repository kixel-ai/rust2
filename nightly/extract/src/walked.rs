//! The std source the proofs rest on, for the test that compares it with stable's
//! (`ffi/tests/fixtures/drift.rs`): a library builds with its crate's own toolchain, whose
//! std the proofs never saw.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rust2_driver::trust;
use rustc_data_structures::fx::FxHashSet;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, Instance, InstanceKind, ShimKind, TyCtxt};
use rustc_span::{ExpnData, FileName, RemapPathScopeComponents, Span};

/// A stretch of a file: its path in `rust-src`'s `library`, and the line and column, from 1 and 0, it starts and ends at.
type Stretch = (String, [usize; 2], [usize; 2]);

/// Write, into `dir`, the stretches of source each std item in a `proven` body comes from,
/// by the item's path.
pub(crate) fn write<'tcx>(tcx: TyCtxt<'tcx>, proven: &[Instance<'tcx>], dir: &Path) {
	let mut walked = Walked {
		tcx,
		items: Default::default(),
	};
	for &instance in proven {
		walked.instance(instance);
		let def = instance.def;
		let has_mir = match def {
			InstanceKind::Item(def_id) => tcx.is_mir_available(def_id) && !tcx.is_foreign_item(def_id),
			// The walk trusts these without their MIR, or follows it to other instances.
			_ => false,
		};
		if !has_mir {
			continue;
		}
		let body = tcx.instance_mir(def);
		// A macro that writes a whole function holds its text, which `item` lists alone.
		let mut own: FxHashSet<Span> = body.span.macro_backtrace().map(|expn| expn.def_site).collect();
		// std's MIR comes optimized, so a function inlined there is no instance of its own.
		for (inlined, _) in body.source_scopes.iter().filter_map(|scope| scope.inlined) {
			walked.instance(inlined);
			own.extend(
				tcx.def_span(inlined.def_id())
					.macro_backtrace()
					.map(|expn| expn.def_site),
			);
		}
		// A macro of std writes part of a body, wherever the body is.
		for block in body.basic_blocks.iter() {
			let spans = block.statements.iter().map(|statement| statement.source_info.span);
			for span in spans.chain([block.terminator().source_info.span]) {
				for expn in span.macro_backtrace().filter(|expn| !own.contains(&expn.def_site)) {
					walked.expansion(&expn);
				}
			}
		}
	}
	let path = dir.join(format!("{}.json", tcx.sess.opts.target_triple.tuple()));
	let text = serde_json::to_string_pretty(&walked.items).expect("strings and numbers serialize");
	if let Err(err) = rust2_ir::write(&path, &text) {
		tcx.dcx().err(format!("rust2-ffi: {err}"));
	}
}

struct Walked<'tcx> {
	tcx: TyCtxt<'tcx>,
	items: BTreeMap<String, BTreeSet<Stretch>>,
}

impl<'tcx> Walked<'tcx> {
	fn instance(&mut self, instance: Instance<'tcx>) {
		let tcx = self.tcx;
		let def_id = instance.def_id();
		match instance.def {
			// The glue drops the type's fields, as its definition has them.
			InstanceKind::Shim(ShimKind::DropGlue(_, ty)) => {
				if let Some(ty::Adt(adt, _)) = ty.map(|ty| ty.kind()) {
					self.item(adt.did());
				}
				return;
			}
			InstanceKind::Item(def_id) if matches!(tcx.def_kind(def_id), DefKind::Ctor(..)) => return,
			_ => {}
		}
		// A closure is in its function's source.
		let def_id = tcx.typeck_root_def_id(def_id);
		self.item(def_id);
		let Some(parent) = tcx.opt_associated_item(def_id).map(|_| tcx.parent(def_id)) else {
			return;
		};
		self.item(parent);
		// The compiler writes a derived method from the type's definition.
		if tcx.def_kind(parent) == (DefKind::Impl { of_trait: true })
			&& tcx.is_automatically_derived(parent)
			&& let ty::Adt(adt, _) = tcx.type_of(parent).instantiate_identity().skip_norm_wip().kind()
		{
			self.item(adt.did());
		}
	}

	fn item(&mut self, def_id: DefId) {
		let tcx = self.tcx;
		if !trust::sysroot(tcx, def_id.krate) {
			return;
		}
		// Another crate's items keep the span of their heads, a function's body its whole.
		let mut span = tcx.def_span(def_id);
		match tcx.def_kind(def_id) {
			DefKind::Fn | DefKind::AssocFn if tcx.is_mir_available(def_id) && !tcx.is_foreign_item(def_id) => {
				span = tcx.optimized_mir(def_id).span;
			}
			DefKind::Struct | DefKind::Enum | DefKind::Union => {
				span = self.whole(span);
			}
			_ => {}
		}
		let name = tcx.def_path_str(def_id);
		self.stretch(&name, span);
		for expn in span.macro_backtrace() {
			self.stretch(&name, expn.call_site);
			// Where the definition holds the item's text, that is what it writes of it.
			if !expn.def_site.contains(span.with_ctxt(expn.def_site.ctxt())) {
				self.expansion(&expn);
			}
		}
	}

	/// The definition of the type whose head is `head`, through the brace or semicolon that ends
	/// it, which no span another crate keeps reaches.
	fn whole(&self, head: Span) -> Span {
		let file = self.tcx.sess.source_map().lookup_source_file(head.lo());
		// The compiler's own: a check may take its std from a sysroot with no source.
		let sysroot = &self.tcx.sess.opts.sysroot.default;
		let path = sysroot.join("lib/rustlib/src/rust/library").join(source(&file.name));
		let text = std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("reading {}: {err}", path.display()));
		let start = file.relative_position(head.lo()).0;
		let (mut depth, mut end) = (0, start);
		for token in rustc_lexer::tokenize(&text[start as usize..], rustc_lexer::FrontmatterAllowed::No) {
			use rustc_lexer::TokenKind::{
				CloseBrace, CloseBracket, CloseParen, OpenBrace, OpenBracket, OpenParen, Semi,
			};
			end += token.len;
			match token.kind {
				OpenBrace | OpenBracket | OpenParen => depth += 1,
				CloseBrace | CloseBracket | CloseParen => depth -= 1,
				_ => {}
			}
			if depth == 0 && matches!(token.kind, CloseBrace | Semi) {
				return head.with_hi(file.absolute_position(rustc_span::RelativeBytePos(end)));
			}
		}
		panic!("the type at {head:?} never ends");
	}

	fn expansion(&mut self, expn: &ExpnData) {
		if let Some(def_id) = expn.macro_def_id
			&& trust::sysroot(self.tcx, def_id.krate)
		{
			let name = format!("{}!", self.tcx.def_path_str(def_id));
			self.stretch(&name, expn.def_site);
		}
	}

	fn stretch(&mut self, name: &str, span: Span) {
		let map = self.tcx.sess.source_map();
		let (start, end) = (map.lookup_char_pos(span.lo()), map.lookup_char_pos(span.hi()));
		self.items.entry(name.to_string()).or_default().insert((
			source(&start.file.name),
			[start.line, start.col.0],
			[end.line, end.col.0],
		));
	}
}

/// A std file's path under `library`: rustc names std's own there, and a crate it depends on in
/// the registry of the machine that built std, which `rust-src` vendors.
fn source(name: &FileName) -> String {
	let FileName::Real(file) = name else {
		panic!("{name:?} is no file of std");
	};
	let file = file
		.path(RemapPathScopeComponents::DIAGNOSTICS)
		.to_string_lossy()
		.replace('\\', "/");
	if let Some((_, path)) = file.split_once("/registry/")
		&& let Some((_, path)) = path.split_once('/')
	{
		return format!("vendor/{path}");
	}
	match file.rsplit_once("/library/") {
		Some((_, path)) => path.to_string(),
		None => panic!("{file} is in no rust-src"),
	}
}
