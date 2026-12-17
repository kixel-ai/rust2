//! These extractor contracts depend on the complete resolved implementations.
//! Pin the named helpers too, so changes to a constant or arm fail closed.
use super::*;

pub(crate) fn contracts(tcx: TyCtxt<'_>) -> verify::Verified {
	if tcx.crate_name(rustc_span::def_id::LOCAL_CRATE).as_str() == "api"
		&& let Some(verified) = verify::Verified::resolve(tcx, &BTreeMap::new(), group, expected)
	{
		return verified;
	}
	verify::Verified(BTreeSet::new())
}

fn group(name: &str) -> Option<&'static str> {
	Some(match name {
		"v1::Json::from_request" => "object",
		"v1::notices::date_string" => "date",
		"v1::Patch::deserialize" | "v1::Patch::apply" | "v1::serde_fields" => "patch",
		"v1::access::check" | "v1::access::TOKEN_HEADER" => "media",
		"v1::tokens::sign_out" => "signout",
		"auth::routes::with_cookies" => "cookies",
		"v1::change::write" | "v1::change::transaction" => "write",
		"v1::receipt::IdempotencyKey::from_request_parts" | "v1::receipt::HEADER" | "v1::receipt::MAX_KEY" => "header",
		"v1::error::Error::into_response" | "v1::error::Error::status" => "error",
		_ => return None,
	})
}

fn expected(key: &str) -> &'static str {
	match key {
		"error" => "sha256=7566ddaecd866259de4d958259224292822bf7ac87af9d14f96a23ed9ed6bd67",
		"header" => "sha256=719715898b1bd892b47a45b9c23f4a70c4b97d9dcd3647240d1e0802b671668f",
		"object" => "sha256=dcff4692c15063d5b0ccb3be09228eda497e31eec8b83eeb0739e69e9283215f",
		"date" => "sha256=ec108d59f922cf1e69b7955fca4d8abaff295ad0b3319403b52ce607db10bb5c",
		"patch" => "sha256=debad7ec77518295f5e9442dd8612bd7fa95d456c6bf3514580f2b0b84ca58b3",
		"media" => "sha256=0bc3b3fff5e1fa8188c00b8e41a2ee67614c7eb4de94ae52bcd1029232e2c2ee",
		"signout" => "sha256=ecbc1a9c749eeddb0d9c0f5620baf2ddb3ff0e0a9e3bba19fb12779c5b37fc01",
		"cookies" => "sha256=96f435fe8288b9cc27fc4ddc136b3d1db2878c304a34a1301dcd8ab7502fee05",
		"write" => "sha256=c6d170e01da3c6178cba54278b3ea7530a862638cc068c343b633ae875bff2b2",
		_ => unreachable!(),
	}
}

impl Lower<'_, '_> {
	pub(super) fn verified_error(&mut self, method: LocalDefId, op: &mut Operation) -> Result<(), String> {
		let tcx = self.tcx;
		let body = tcx.hir_body_owned_by(method);
		// This implementation changes only headers after building the response.
		// Resolve both the JSON payload and the status match through rustc.
		let unsupported = || format!("{}: unverified error status or body", site(tcx, method.to_def_id()));
		let E::Block(block, _) = body.value.kind else {
			return Err(unsupported());
		};
		let Some(hir::Stmt {
			kind: hir::StmtKind::Let(local),
			..
		}) = block.stmts.get(2)
		else {
			return Err(unsupported());
		};
		let E::MethodCall(_, tuple, [], _) = local.init.ok_or_else(unsupported)?.kind else {
			return Err(unsupported());
		};
		let E::Tup([call, payload]) = tuple.kind else {
			return Err(unsupported());
		};
		let types = tcx.typeck(method);
		let status = types
			.type_dependent_def_id(call.hir_id)
			.and_then(DefId::as_local)
			.ok_or_else(unsupported)?;
		let E::Block(hir::Block { expr: Some(tail), .. }, _) = tcx.hir_body_owned_by(status).value.kind else {
			return Err(unsupported());
		};
		let E::Match(_, arms, hir::MatchSource::Normal) = tail.kind else {
			return Err(unsupported());
		};
		for arm in arms {
			self.add(
				method,
				op,
				response::status_code(tcx, tcx.typeck(status), arm.body)?,
				types.expr_ty(payload),
				payload.span,
			)?;
		}

		Ok(())
	}
}
