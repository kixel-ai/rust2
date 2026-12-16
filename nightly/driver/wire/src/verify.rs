//! Verify individual codec groups from the resolved implementation and helper bodies.
use super::*;
use collect::path;
use rust2_wire::Shape;
use rustc_hir::def::DefKind;
use rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};
use rustc_middle::ty::TyCtxt;
use rustc_span::{SourceFileHash, SourceFileHashAlgorithm, def_id::LOCAL_CRATE};

pub struct Verified(pub BTreeSet<&'static str>);

fn tokens(source: &str) -> String {
	let mut result = String::new();
	let mut start = 0;
	for token in tokenize(source, FrontmatterAllowed::No) {
		let end = start + token.len as usize;
		if !matches!(
			token.kind,
			TokenKind::Whitespace | TokenKind::LineComment { .. } | TokenKind::BlockComment { .. }
		) {
			result.push_str(&source[start..end]);
			result.push('\0');
		}
		start = end;
	}
	result
}

impl Verified {
	pub fn resolve(
		tcx: TyCtxt<'_>,
		items: &BTreeMap<String, String>,
		group: fn(&str) -> Option<&'static str>,
		expected: fn(&str) -> &'static str,
	) -> Option<Self> {
		let krate = tcx.crate_name(LOCAL_CRATE);
		let prefix = format!("{krate}::");
		let mut groups: BTreeMap<_, Vec<_>> = BTreeMap::new();
		for (name, item) in items {
			if let Some(name) = name.strip_prefix(&prefix)
				&& let Some(key) = group(name)
			{
				groups.entry(key).or_default().push((name.to_owned(), tokens(item)));
			}
		}
		for local in tcx.hir_body_owners() {
			let id = local.to_def_id();
			if !matches!(
				tcx.def_kind(id),
				DefKind::Fn | DefKind::AssocFn | DefKind::Const | DefKind::AssocConst
			) || tcx.def_span(id).from_expansion()
			{
				continue;
			}
			let name = if let Some(imp) = tcx.impl_of_assoc(id) {
				let ty = tcx.type_of(imp).instantiate_identity().skip_norm_wip();
				let Some(adt) = ty.ty_adt_def() else { continue };
				format!("{}::{}", path(tcx, adt.did()), tcx.item_name(id))
			} else {
				path(tcx, id)
			};
			let Some(name) = name.strip_prefix(&prefix) else {
				continue;
			};
			let Some(key) = group(name) else { continue };
			let span = tcx.hir_span_with_body(tcx.local_def_id_to_hir_id(local));
			let source = tcx.sess.source_map().span_to_snippet(span).ok()?;
			groups.entry(key).or_default().push((name.to_owned(), tokens(&source)));
		}
		let mut verified = BTreeSet::new();
		for (key, mut bodies) in groups {
			bodies.sort();
			let digest =
				SourceFileHash::new_in_memory(SourceFileHashAlgorithm::Sha256, serde_json::to_vec(&bodies).ok()?);
			let expected = expected(key);
			if digest.to_string() == expected {
				verified.insert(key);
			}
		}
		Some(Self(verified))
	}
}
pub fn scalar(name: &str) -> Shape {
	Shape::Scalar(name.into())
}

pub fn checked(predicate: &str, value: Shape) -> Shape {
	Shape::Checked {
		predicate: predicate.into(),
		value: Box::new(value),
	}
}
