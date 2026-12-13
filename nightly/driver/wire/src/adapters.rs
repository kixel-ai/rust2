//! Match the function rustc resolved in the derive expansion. The attribute's text
//! may use a Cargo alias, a local import, or a module shadowing a known adapter.
use crate::collect::path;
use rust2_wire::Shape;
use rustc_attr_ir::Attribute;
use rustc_hir::{
	self as hir,
	intravisit::{self, Visitor},
};
use rustc_middle::ty::{self, TyCtxt};
use rustc_span::{Span, def_id::DefId};

#[derive(Default)]
pub struct Adapters(Vec<(Span, String, String)>);

impl Adapters {
	pub fn collect(tcx: TyCtxt<'_>) -> Self {
		let mut calls = Self::default();
		for id in tcx.hir_body_owners() {
			let expansion = tcx.def_span(id).ctxt().outer_expn_data();
			if expansion
				.macro_def_id
				.is_some_and(|m| tcx.crate_name(m.krate).as_str() == "serde_derive")
			{
				let mut visitor = Calls {
					tcx,
					types: tcx.typeck(id),
					calls: &mut calls,
				};
				visitor.visit_body(tcx.hir_body_owned_by(id));
			}
		}
		calls
	}

	pub fn skips_none(&self, tcx: TyCtxt<'_>, id: DefId) -> bool {
		tcx.hir_attrs(tcx.local_def_id_to_hir_id(id.expect_local()))
			.iter()
			.any(|attr| {
				matches!(attr, Attribute::DeriveHelper(attr) if self.0.iter().any(|(span, _, resolved)| {
					resolved == "core::option::is_none" && attr.span.contains(*span)
				}))
			})
	}

	pub fn resolve(&self, tcx: TyCtxt<'_>, id: DefId, function: &str) -> Option<Shape> {
		let ident = function.rsplit("::").next()?;
		for attr in tcx.hir_attrs(tcx.local_def_id_to_hir_id(id.expect_local())) {
			let Attribute::DeriveHelper(attr) = attr else { continue };
			for (span, called, resolved) in &self.0 {
				if called != ident || !attr.span.contains(*span) {
					continue;
				}
				let shape = match resolved.as_str() {
					"time::serde::rfc3339::serialize" | "time::serde::rfc3339::deserialize" => {
						Shape::Scalar("rfc3339".into())
					}
					"time::serde::rfc3339::option::serialize" | "time::serde::rfc3339::option::deserialize" => {
						Shape::Nullable(Box::new(Shape::Scalar("rfc3339".into())))
					}
					"http_serde::status_code::serialize" | "http_serde::status_code::deserialize" => {
						Shape::Scalar("http-status-u16".into())
					}
					"hex::serde::serialize" | "hex::serde::deserialize" => return encoded(tcx, id, "hex"),
					name if name.starts_with("serde_with::base64::Base64<")
						|| name.starts_with("serde_with::hex::Hex<") =>
					{
						return encoded(tcx, id, name);
					}
					_ => continue,
				};
				return Some(shape);
			}
		}
		None
	}
}

fn encoded(tcx: TyCtxt<'_>, id: DefId, encoding: &str) -> Option<Shape> {
	let ty = tcx.type_of(id).instantiate_identity().skip_norm_wip().peel_refs();
	let byte = Box::new(Shape::Scalar("u8".into()));
	let bytes = match ty.kind() {
		ty::Array(t, n) if *t == tcx.types.u8 => Shape::Array(byte, n.try_to_target_usize(tcx)?),
		ty::Slice(t) if *t == tcx.types.u8 => Shape::Sequence(byte),
		ty::Adt(adt, args) if path(tcx, adt.did()) == "alloc::vec::Vec" && args.type_at(0) == tcx.types.u8 => {
			Shape::Sequence(byte)
		}
		ty::Adt(adt, _)
			if matches!(
				path(tcx, adt.did()).as_str(),
				"bytes::bytes::Bytes" | "bytes::bytes_mut::BytesMut"
			) =>
		{
			Shape::Sequence(byte)
		}
		_ => return None,
	};
	Some(Shape::Encoded {
		encoding: encoding.into(),
		bytes: Box::new(bytes),
	})
}

struct Calls<'a, 'tcx> {
	tcx: TyCtxt<'tcx>,
	types: &'tcx ty::TypeckResults<'tcx>,
	calls: &'a mut Adapters,
}
impl<'tcx> Visitor<'tcx> for Calls<'_, 'tcx> {
	fn visit_expr(&mut self, expr: &'tcx hir::Expr<'tcx>) {
		if let hir::ExprKind::Path(qpath) = &expr.kind
			&& let ty::FnDef(def, args) = self.types.expr_ty(expr).kind()
			&& !def.is_local()
		{
			let seg = match qpath {
				hir::QPath::Resolved(_, p) => p.segments.last(),
				hir::QPath::TypeRelative(_, s) => Some(*s),
			};
			if let Some(seg) = seg {
				let mut resolved = path(self.tcx, *def);
				if self.tcx.crate_name(def.krate).as_str() == "serde_with"
					&& let Some(first) = args.skip_binder().types().next()
					&& let ty::Adt(adt, params) = first.kind()
				{
					let name = path(self.tcx, adt.did());
					let formats = params
						.types()
						.map(|t| t.ty_adt_def().map(|d| path(self.tcx, d.did())))
						.collect::<Option<Vec<_>>>();
					if let Some(formats) = formats {
						resolved = format!("{name}<{}>", formats.join(","));
					}
				}
				self.calls
					.0
					.push((seg.ident.span, seg.ident.name.to_string(), resolved));
			}
		}
		intravisit::walk_expr(self, expr);
	}
}
