//! Match the function rustc resolved in the derive expansion. The attribute's text
//! may use a Cargo alias, a local import, or a module shadowing a known adapter.
use crate::collect::path;
use rust2_wire::{Direction, Shape};
use rustc_attr_ir::Attribute;
use rustc_hir::{
	self as hir,
	intravisit::{self, Visitor},
};
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::{Span, def_id::DefId};

#[derive(Default)]
pub struct Adapters(Vec<Call>);

struct Call {
	span: Span,
	owner: Option<Owner>,
	called: String,
	resolved: String,
}

// serde_as can give every generated attribute the same span. Serde's per-field
// helper retains the original type tokens even when the attribute is synthetic.
#[derive(Clone, Copy)]
enum Owner {
	Helper(Span, Direction),
	Direct(DefId, Direction),
}

fn owner(tcx: TyCtxt<'_>, id: DefId) -> Option<Owner> {
	let imp = tcx.impl_of_assoc(id)?;
	let ty = tcx.type_of(imp).instantiate_identity().skip_norm_wip();
	let adt = ty.ty_adt_def()?;
	if !adt.is_struct() {
		return None;
	}
	// Transparent derives call the adapter in the outer trait method.
	if matches!(tcx.def_kind(tcx.parent(adt.did())), hir::def::DefKind::Mod) {
		let direction = match tcx.opt_item_name(id)?.as_str() {
			"serialize" => Direction::Output,
			"deserialize" => Direction::Input,
			_ => return None,
		};
		return Some(Owner::Direct(adt.did(), direction));
	}
	let field = adt.non_enum_variant().fields.iter().next()?;
	let hir::Node::Field(field) = tcx.hir_node(tcx.local_def_id_to_hir_id(field.did.as_local()?)) else {
		return None;
	};
	match (field.ident.name.as_str(), field.ty.kind) {
		("values", hir::TyKind::Tup([ty])) => match ty.kind {
			hir::TyKind::Ref(_, inner, _) => Some(Owner::Helper(inner.span, Direction::Output)),
			_ => None,
		},
		("value", _) => Some(Owner::Helper(field.ty.span, Direction::Input)),
		_ => None,
	}
}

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
					owner: owner(tcx, id.to_def_id()),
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
				matches!(attr, Attribute::DeriveHelper(attr) if self.0.iter().any(|call| {
					call.resolved == "core::option::is_none" && attr.span.contains(call.span)
				}))
			})
	}

	pub fn resolve(&self, tcx: TyCtxt<'_>, id: DefId, function: &str, input: bool) -> Option<Shape> {
		let direction = if input { Direction::Input } else { Direction::Output };
		let ident = function.rsplit("::").next()?;
		let attrs = tcx.hir_attrs(tcx.local_def_id_to_hir_id(id.expect_local()));
		let mut matches = self.0.iter().filter(|call| {
			call.called == ident
				&& match call.owner {
					Some(Owner::Direct(adt, dir)) => dir == direction && adt == tcx.parent(id),
					Some(Owner::Helper(span, dir)) => dir == direction && tcx.def_span(id).contains(span),
					None => false,
				}
				&& attrs
					.iter()
					.any(|attr| matches!(attr, Attribute::DeriveHelper(attr) if attr.span.contains(call.span)))
		});
		let resolved = &matches.next()?.resolved;
		if matches.any(|call| call.resolved != *resolved) {
			return None;
		}
		if resolved.starts_with("serde_with::base64::Base64<") || resolved.starts_with("serde_with::hex::Hex<") {
			return encoded(tcx, id, resolved);
		}
		let module = resolved.strip_suffix(if input { "::deserialize" } else { "::serialize" })?;
		match module {
			"http_serde::status_code" => Some(Shape::Scalar("http-status-u16".into())),
			"hex::serde" => encoded(tcx, id, "hex"),
			"serde_bytes" => byte_adapter(tcx, tcx.type_of(id).instantiate_identity().skip_norm_wip(), input),
			module if let Some(path) = module.strip_prefix("uuid::external::serde_support::") => {
				let format = path.strip_suffix("::option").unwrap_or(path);
				let shape = match format {
					"compact" => bytes(false, Some(16)),
					"bytes" => bytes(input, Some(16)),
					"simple" | "braced" | "urn" | "hyphenated" => uuid(format, input),
					_ => return None,
				};
				Some(if path == format {
					shape
				} else {
					Shape::Nullable(Box::new(shape))
				})
			}
			_ => temporal(module),
		}
	}
}

pub fn uuid(format: &str, input: bool) -> Shape {
	let suffix = if input { "parse" } else { "lower" };
	Shape::Scalar(format!("uuid::{format}::{suffix}"))
}

fn temporal(module: &str) -> Option<Shape> {
	let (name, optional) = if let Some(path) = module.strip_prefix("chrono::datetime::serde::ts_") {
		let unit = path.strip_suffix("_option").unwrap_or(path);
		match unit {
			"seconds" | "milliseconds" | "microseconds" | "nanoseconds" => (format!("chrono::ts_{unit}"), unit != path),
			_ => return None,
		}
	} else if let Some(path) = module.strip_prefix("jiff::fmt::serde::timestamp::") {
		let (unit, mode) = path.split_once("::")?;
		match (unit, mode) {
			("second" | "millisecond" | "microsecond" | "nanosecond", "required" | "optional") => {
				(format!("jiff::timestamp::{unit}"), mode == "optional")
			}
			_ => return None,
		}
	} else {
		let path = module.strip_prefix("time::serde::")?;
		let kind = path.strip_suffix("::option").unwrap_or(path);
		let name = match kind {
			"rfc3339" => "rfc3339".into(),
			"timestamp::milliseconds_i64" => "time::timestamp::milliseconds".into(),
			"iso8601"
			| "timestamp"
			| "timestamp::milliseconds"
			| "timestamp::microseconds"
			| "timestamp::nanoseconds" => format!("time::{kind}"),
			_ => return None,
		};
		(name, kind != path)
	};
	let shape = Shape::Scalar(name);
	Some(if optional {
		Shape::Nullable(Box::new(shape))
	} else {
		shape
	})
}

pub fn bytes(input: bool, length: Option<u64>) -> Shape {
	let byte = Box::new(Shape::Scalar("u8".into()));
	let array = match length {
		Some(n) => Shape::Array(byte, n),
		None => Shape::Sequence(byte),
	};
	if !input {
		return array;
	}
	let text = match length {
		Some(_) => Shape::Encoded {
			encoding: "utf8".into(),
			bytes: Box::new(array.clone()),
		},
		None => Shape::Scalar("string".into()),
	};
	Shape::Union([text, array].into())
}

fn byte_adapter<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>, input: bool) -> Option<Shape> {
	let slice = |t: Ty<'tcx>| matches!(t.kind(), ty::Slice(byte) if *byte == tcx.types.u8);
	match ty.kind() {
		// Borrowed data must come directly from the JSON input buffer.
		ty::Ref(_, t, _) if input && slice(*t) => Some(Shape::Scalar("borrowed-bytes".into())),
		ty::Ref(_, t, _) if !input => byte_adapter(tcx, *t, input),
		ty::Slice(t) if *t == tcx.types.u8 => Some(bytes(input, None)),
		ty::Array(t, n) if *t == tcx.types.u8 => Some(bytes(input, Some(n.try_to_target_usize(tcx)?))),
		ty::Adt(adt, args) => match path(tcx, adt.did()).as_str() {
			"core::option::Option" => Some(Shape::Nullable(Box::new(byte_adapter(tcx, args.type_at(0), input)?))),
			"alloc::vec::Vec" if args.type_at(0) == tcx.types.u8 => Some(bytes(input, None)),
			"alloc::boxed::Box" if slice(args.type_at(0)) => Some(bytes(input, None)),
			"alloc::borrow::Cow" if slice(args.type_at(1)) => Some(bytes(input, None)),
			"bytes::bytes::Bytes" | "bytes::bytes_mut::BytesMut" => Some(bytes(input, None)),
			_ => None,
		},
		_ => None,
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
	owner: Option<Owner>,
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
				self.calls.0.push(Call {
					span: seg.ident.span,
					owner: self.owner,
					called: seg.ident.name.to_string(),
					resolved,
				});
			}
		}
		intravisit::walk_expr(self, expr);
	}
}
