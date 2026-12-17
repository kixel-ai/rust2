//! A verified closed-name macro uses the same literal for the serializer,
//! FromStr, and Deserialize. Read those literals from its expanded match.
use super::*;
use collect::path;
use rust2_wire::{Shape, Tag, Tagged};
use rustc_hir::ExprKind;
use rustc_middle::ty::{AdtDef, TyCtxt};
use rustc_span::def_id::DefId;

pub fn group(name: &str) -> Option<&'static str> {
	match name {
		"names::names" => Some("names"),
		"auth::PathPattern::serialize" | "auth::PathPattern::deserialize" => Some("pattern"),
		_ => None,
	}
}

pub fn expected(key: &str) -> &'static str {
	match key {
		"names" => "sha256=bee86c4b6456b15bb53d83dccd033add8d5d747ce0f949abb4a7752c76d18565",
		"pattern" => "sha256=8c0a5e363a480dd7382fd9f6feda187936e112ec264e9b880d2f1d4d169fa647",
		_ => unreachable!(),
	}
}

pub fn definition(
	tcx: TyCtxt<'_>,
	verified: &verify::Verified,
	adt: AdtDef<'_>,
	imp: DefId,
	dir: Direction,
) -> Option<Definition> {
	let name = path(tcx, adt.did());
	let shape = if name == "model::auth::PathPattern" && verified.0.contains("pattern") {
		// The same structural guarantee as serde(try_from = "String").
		let text = verify::scalar("string");
		if dir == Direction::Input {
			Shape::TryFrom(Box::new(text))
		} else {
			text
		}
	} else {
		let expansion = tcx.def_span(imp).ctxt().outer_expn_data();
		let mac = expansion.macro_def_id?;
		if !mac.is_local() || path(tcx, mac) != "model::names::names" || !verified.0.contains("names") || !adt.is_enum()
		{
			return None;
		}
		let method = tcx
			.inherent_impls(adt.did())
			.iter()
			.flat_map(|imp| tcx.associated_items(*imp).in_definition_order())
			.find(|m| m.is_fn() && tcx.item_name(m.def_id).as_str() == "as_str")?
			.def_id;
		if tcx.def_span(method).ctxt().outer_expn_data().macro_def_id != Some(mac) {
			return None;
		}
		let ExprKind::Block(block, _) = tcx.hir_body_owned_by(method.as_local()?).value.kind else {
			return None;
		};
		let ExprKind::Match(_, arms, _) = block.expr?.kind else {
			return None;
		};
		let mut variants = BTreeMap::new();
		for arm in arms {
			let ExprKind::Lit(literal) = arm.body.kind else {
				return None;
			};
			let rustc_ast::LitKind::Str(text, _) = literal.node else {
				return None;
			};
			variants.insert(text.to_string(), Shape::Unit);
		}
		if variants.len() != adt.variants().len() {
			return None;
		}
		Shape::Enum(Tag::External, Tagged { variants, other: None })
	};
	Some(Definition {
		shape,
		parameters: vec![],
		docs: BTreeMap::new(),
	})
}
