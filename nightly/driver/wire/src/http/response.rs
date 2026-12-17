//! Follow every explicit return and the tail of the async body. An erased Response
//! is only transparent at a resolved IntoResponse call on a supported value.
use super::*;

#[derive(Default)]
struct Returns<'tcx>(Vec<&'tcx Expr<'tcx>>);
impl<'tcx> Visitor<'tcx> for Returns<'tcx> {
	fn visit_expr(&mut self, e: &'tcx Expr<'tcx>) {
		if let E::Match(scrutinee, _, hir::MatchSource::TryDesugar(_)) = e.kind {
			self.visit_expr(scrutinee);
			return;
		}
		if let E::Ret(Some(value)) = e.kind {
			self.0.push(value);
		}
		intravisit::walk_expr(self, e);
	}
}

impl<'tcx> Lower<'_, 'tcx> {
	pub(super) fn responses(&mut self, id: LocalDefId, op: &mut Operation) -> Result<(), String> {
		let tcx = self.tcx;
		let mut value = tcx.hir_body_owned_by(id).value;
		if let E::Closure(c) = value.kind {
			value = tcx.hir_body(c.body).value;
		}
		let mut returns = Returns::default();
		returns.visit_expr(value);
		returns.0.push(value);
		let types = tcx.typeck(id);
		let mut errors = std::collections::HashSet::new();
		for expr in returns.0 {
			self.answer(id, types, expr, op, &mut errors)?;
		}
		for error in errors {
			let method = wrapper::implementation(tcx, error, "axum_core::response::into_response::IntoResponse")
				.ok_or_else(|| {
					format!(
						"{}: opaque error response {}",
						site(tcx, id.to_def_id()),
						path(tcx, error)
					)
				})?;
			let mut nested = std::collections::HashSet::new();
			let body = tcx.hir_body_owned_by(method);
			if self.adapters.http.0.contains("error") && path(tcx, error) == "api::v1::error::Error" {
				self.verified_error(method, op)?;
				continue;
			}
			let mut returns = Returns::default();
			returns.visit_expr(body.value);
			returns.0.push(body.value);
			for expr in returns.0 {
				self.answer(method, tcx.typeck(method), expr, op, &mut nested)?;
			}
			if !nested.is_empty() {
				return Err(format!("{}: nested error response", site(tcx, method.to_def_id())));
			}
		}
		if op.responses.is_empty() {
			return Err(format!("{}: unresolved response", site(tcx, id.to_def_id())));
		}
		Ok(())
	}

	fn answer(
		&mut self,
		id: LocalDefId,
		types: &TypeckResults<'tcx>,
		e: &'tcx Expr<'tcx>,
		op: &mut Operation,
		errors: &mut std::collections::HashSet<DefId>,
	) -> Result<(), String> {
		let tcx = self.tcx;
		let recurse = |this: &mut Self, expr, op: &mut Operation, errors: &mut std::collections::HashSet<DefId>| {
			this.answer(id, types, expr, op, errors)
		};
		let ty = types.expr_ty(e);
		let opaque = || format!("{}: opaque response {ty}", location(tcx, e.span));
		match e.kind {
			E::DropTemps(x) => return recurse(self, x, op, errors),
			E::Block(hir::Block { expr: Some(x), .. }, _) => return recurse(self, x, op, errors),
			E::If(_, a, Some(b)) => {
				recurse(self, a, op, errors)?;
				return recurse(self, b, op, errors);
			}
			E::Match(_, arms, hir::MatchSource::Normal) => {
				for arm in arms {
					recurse(self, arm.body, op, errors)?;
				}
				return Ok(());
			}
			E::MethodCall(_, recv, [], _)
				if types.type_dependent_def_id(e.hir_id).is_some_and(|d| {
					path(tcx, d) == "axum_core::response::into_response::IntoResponse::into_response"
				}) =>
			{
				return recurse(self, recv, op, errors);
			}
			E::Call(f, [response, _])
				if function(types, f)
					.is_some_and(|d| d.is_local() && path(tcx, d) == "api::auth::routes::with_cookies")
					&& self.adapters.http.0.contains("cookies") =>
			{
				return recurse(self, response, op, errors);
			}
			_ if ty.is_never() => return Ok(()),
			_ => {}
		}
		if let ty::Adt(adt, args) = ty.kind()
			&& path(tcx, adt.did()) == "core::result::Result"
		{
			errors.insert(args.type_at(1).ty_adt_def().ok_or_else(opaque)?.did());
			if let E::Call(f, [value]) = e.kind
				&& let Some(def) = function(types, f)
				&& matches!(tcx.def_kind(def), DefKind::Ctor(..))
			{
				if tcx.item_name(tcx.parent(def)).as_str() == "Err" {
					return Ok(());
				}
				return recurse(self, value, op, errors);
			}
			let success = args.type_at(0);
			if name(tcx, success) == "http::status::StatusCode" {
				let call = if matches!(e.kind, E::Match(_, _, hir::MatchSource::AwaitDesugar)) {
					wrapper::operand(e).ok_or_else(opaque)?
				} else {
					e
				};
				if let E::Call(f, params) = call.kind
					&& let Some(def) = function(types, f).and_then(DefId::as_local)
				{
					if path(tcx, def.to_def_id()) == "api::v1::change::write"
						&& self.adapters.http.0.contains("write")
						&& let [_, _, closure] = params
						&& let E::Closure(c) = closure.kind
					{
						let mut value = tcx.hir_body(c.body).value;
						if let E::Closure(c) = value.kind {
							value = tcx.hir_body(c.body).value;
						}
						let mut returned = Returns::default();
						returned.visit_expr(value);
						returned.0.push(value);
						for expr in returned.0 {
							recurse(self, expr, op, errors)?;
						}
						return Ok(());
					}
					if tcx.generics_of(def).count() == 0 && self.helpers.insert(def) {
						let result = self.responses(def, op);
						self.helpers.remove(&def);
						return result;
					}
				}
				return Err(format!("{}: opaque status helper", location(tcx, e.span)));
			}
			if name(tcx, success) == "http::response::Response" {
				return Err(format!(
					"{}: opaque response {success}: need a typed status and body for every branch, including stored replays",
					location(tcx, e.span)
				));
			}
			return self.add(id, op, 200, success, e.span);
		}
		match e.kind {
			E::Tup([status, payload]) if name(tcx, types.expr_ty(status)) == "http::status::StatusCode" => self.add(
				id,
				op,
				status_code(tcx, types, status)?,
				types.expr_ty(payload),
				payload.span,
			),
			E::Tup([header, payload])
				if let E::Array([pair]) = header.kind
					&& let E::Tup([key, value]) = pair.kind
					&& let E::Path(q) = key.kind
					&& types
						.qpath_res(&q, key.hir_id)
						.opt_def_id()
						.is_some_and(|d| path(tcx, d) == "http::header::name::CONTENT_TYPE")
					&& name(tcx, types.expr_ty(payload)) == "alloc::string::String" =>
			{
				if self.response.is_none() {
					return insert(tcx, op, 200, None, e.span);
				}
				let media = literal(tcx, value)?;
				match media.to_ascii_lowercase().as_str() {
					"text/plain" | "text/plain; charset=utf-8" | "text/vtt" | "text/vtt; charset=utf-8" => {}
					_ => return Err(format!("{}: opaque response media {media}", location(tcx, value.span))),
				}
				insert(
					tcx,
					op,
					200,
					Some(Body {
						media,
						value: Shape::Scalar("string".into()),
					}),
					e.span,
				)
			}
			_ if name(tcx, ty) == "http::status::StatusCode" => {
				insert(tcx, op, status_code(tcx, types, e)?, None, e.span)
			}
			_ => self.add(id, op, 200, ty, e.span),
		}
	}
	pub(super) fn add(
		&mut self,
		id: LocalDefId,
		op: &mut Operation,
		status: u16,
		ty: Ty<'tcx>,
		span: Span,
	) -> Result<(), String> {
		let payload = match ty.kind() {
			ty::Adt(adt, args) if !adt.did().is_local() && path(self.tcx, adt.did()) == "axum::json::Json" => {
				args.type_at(0)
			}
			ty::Adt(adt, _)
				if let Some(inner) = wrapper::payload(self.tcx, ty)
					&& wrapper::response(self.tcx, adt.did()) =>
			{
				inner
			}
			ty::Tuple(fields) if fields.is_empty() => return insert(self.tcx, op, status, None, span),
			ty::Adt(adt, _) if path(self.tcx, adt.did()) == "api::v1::receipt::Replayed" => {
				return Err(format!(
					"{}: untyped stored replay status and body",
					location(self.tcx, span)
				));
			}
			_ => return Err(format!("{}: opaque response {ty}", location(self.tcx, span))),
		};
		let body = self
			.response
			.map(|dir| self.shape(payload, id.to_def_id(), dir).map(json))
			.transpose()?;
		insert(self.tcx, op, status, body, span)
	}
}

fn insert(tcx: TyCtxt<'_>, op: &mut Operation, status: u16, body: Option<Body>, span: Span) -> Result<(), String> {
	if op.responses.get(&status).is_some_and(|prev| prev != &body) {
		return Err(format!("{}: conflicting responses for {status}", location(tcx, span)));
	}
	op.responses.insert(status, body);
	Ok(())
}

pub(super) fn status_code(tcx: TyCtxt<'_>, types: &TypeckResults<'_>, e: &Expr<'_>) -> Result<u16, String> {
	if let E::Path(q) = e.kind
		&& let Some(id) = types.qpath_res(&q, e.hir_id).opt_def_id()
		&& path(tcx, id).starts_with("http::status::")
		&& let Ok(value) = tcx.const_eval_poly(id)
		&& let Some(value) = value.try_to_scalar_int()
		&& let Ok(status) = u16::try_from(value.to_bits_unchecked())
	{
		return Ok(status);
	}
	Err(format!("{}: expected a constant HTTP status", location(tcx, e.span)))
}
