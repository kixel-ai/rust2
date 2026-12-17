//! Interpret the returned builder graph after macro expansion and name resolution.
use super::*;
use collect::{path, site};
use heck::ToLowerCamelCase;
use rust2_wire::{
	Shape,
	http::{Body, Operation},
};
use rustc_hir::{
	self as hir, Expr, ExprKind as E,
	def::{DefKind, Res},
	intravisit::{self, Visitor},
};
use rustc_middle::ty::{self, Ty, TyCtxt, TypeckResults};
use rustc_span::{
	Span, Symbol,
	def_id::{DefId, LocalDefId},
};

mod parameters;
pub(super) use parameters::{Extractors, resolve};
mod response;
pub(super) mod verified;
mod wrapper;

pub fn collect(tcx: TyCtxt<'_>, adapters: &adapters::Adapters) -> BTreeMap<String, Result<Boundary, String>> {
	let mut out = BTreeMap::new();
	for key in [ROUTER, WEBHOOKS] {
		let Ok(name) = env::var(key) else { continue };
		for id in tcx.hir_body_owners() {
			if tcx.def_kind(id) == DefKind::Fn && path(tcx, id.to_def_id()) == name {
				let result = extract(tcx, id, key == WEBHOOKS, adapters);
				out.insert(key.to_string(), result);
			}
		}
	}
	out
}

fn location(tcx: TyCtxt<'_>, span: Span) -> String {
	let map = tcx.sess.source_map();
	let pos = map.lookup_char_pos(span.lo());
	format!(
		"{}:{}:{}",
		pos.file.name.prefer_local_unconditionally(),
		pos.line,
		pos.col_display + 1
	)
}

fn name(tcx: TyCtxt<'_>, ty: Ty<'_>) -> String {
	ty.ty_adt_def().map_or_else(|| ty.to_string(), |a| path(tcx, a.did()))
}

struct Route {
	path: String,
	method: String,
	handler: LocalDefId,
	tag: Option<String>,
}

type Place = (hir::HirId, Option<Symbol>);

fn place(expr: &Expr<'_>) -> Option<Place> {
	match expr.kind {
		E::Path(hir::QPath::Resolved(_, p)) if let Res::Local(id) = p.res => Some((id, None)),
		E::Field(base, field) if let Some((local, None)) = place(base) => Some((local, Some(field.name))),
		_ => None,
	}
}

struct Builder<'tcx> {
	tcx: TyCtxt<'tcx>,
	types: &'tcx TypeckResults<'tcx>,
	values: std::collections::HashMap<Place, Vec<Route>>,
	stack: Vec<LocalDefId>,
}

fn literal(tcx: TyCtxt<'_>, expr: &Expr<'_>) -> Result<String, String> {
	if let E::Lit(lit) = expr.kind
		&& let rustc_ast::LitKind::Str(s, _) = lit.node
	{
		return Ok(s.to_string());
	}
	Err(format!("{}: expected a literal route string", location(tcx, expr.span)))
}

fn function(types: &TypeckResults<'_>, expr: &Expr<'_>) -> Option<DefId> {
	if let ty::FnDef(id, _) = types.expr_ty(expr).kind() {
		Some(*id)
	} else {
		None
	}
}

impl<'tcx> Builder<'tcx> {
	fn root(tcx: TyCtxt<'tcx>, id: LocalDefId, mut stack: Vec<LocalDefId>) -> Result<Vec<Route>, String> {
		if stack.contains(&id) {
			return Err(format!("{}: recursive router", site(tcx, id.to_def_id())));
		}
		stack.push(id);
		let mut this = Self {
			tcx,
			types: tcx.typeck(id),
			values: Default::default(),
			stack,
		};
		let body = tcx.hir_body_owned_by(id);
		let E::Block(block, _) = body.value.kind else {
			return Err(format!("{}: opaque constructor", site(tcx, id.to_def_id())));
		};
		for stmt in block.stmts {
			match stmt.kind {
				hir::StmtKind::Let(local)
					if let Some(init) = local.init
						&& let hir::PatKind::Binding(_, key, _, None) = local.pat.kind =>
				{
					let ty = this.types.expr_ty(init);
					if name(tcx, ty) == "axum::routing::Router" {
						let routes = this.eval(init)?;
						this.values.insert((key, None), routes);
					} else {
						this.independent(init)?;
						let ty::Adt(adt, args) = ty.kind() else { continue };
						if !adt.is_struct() {
							continue;
						}
						for f in &adt.non_enum_variant().fields {
							if name(tcx, f.ty(tcx, *args).skip_norm_wip()) != "axum::routing::Router" {
								continue;
							}
							let derived = tcx.all_local_trait_impls(()).iter().any(|(tr, impls)| {
								path(tcx, *tr) == "core::default::Default"
									&& impls.iter().any(|imp| {
										tcx.is_automatically_derived(imp.to_def_id())
											&& tcx.type_of(*imp).instantiate_identity().skip_norm_wip() == ty
									})
							});
							if !derived
								|| !matches!(init.kind,E::Call(f,[]) if function(this.types,f).is_some_and(|id|path(tcx,id)=="core::default::Default::default"))
							{
								return Err(format!("{}: opaque router table initializer", location(tcx, init.span)));
							}
							this.values.insert((key, Some(f.name)), vec![]);
						}
					}
				}
				hir::StmtKind::Semi(expr)
					if let E::Assign(lhs, rhs, _) = expr.kind
						&& let Some(key) = place(lhs)
						&& this.values.contains_key(&key) =>
				{
					let routes = this.eval(rhs)?;
					this.values.insert(key, routes);
				}
				hir::StmtKind::Item(_) => {}
				hir::StmtKind::Semi(expr) if matches!(expr.kind, E::MethodCall(..)) => {
					// Side effects on the other fields (registry, audit) are independent.
					this.independent(expr)?;
				}
				_ => return Err(format!("{}: unsupported router statement", location(tcx, stmt.span))),
			}
		}
		let tail = block
			.expr
			.ok_or_else(|| format!("{}: missing router result", location(tcx, block.span)))?;
		if let Some((key, None)) = place(tail)
			&& this.values.keys().any(|(id, f)| *id == key && f.is_some())
		{
			return Ok(this
				.values
				.into_iter()
				.filter(|((id, _), _)| *id == key)
				.flat_map(|(_, routes)| routes)
				.collect());
		}
		this.eval(tail)
	}

	fn independent(&self, expr: &'tcx Expr<'tcx>) -> Result<(), String> {
		let mut uses = RouterUse {
			builder: self,
			found: false,
		};
		uses.visit_expr(expr);
		if uses.found {
			return Err(format!(
				"{}: unresolved router mutation or early return",
				location(self.tcx, expr.span)
			));
		}
		Ok(())
	}

	fn eval(&mut self, expr: &'tcx Expr<'tcx>) -> Result<Vec<Route>, String> {
		let tcx = self.tcx;
		let error = || format!("{}: unresolved axum router expression", location(tcx, expr.span));
		if let Some(key) = place(expr) {
			return self.values.remove(&key).ok_or_else(error);
		}
		match expr.kind {
			E::Call(f, []) if let Some(id) = function(self.types, f) => {
				if !id.is_local()
					&& path(tcx, id) == "axum::routing::new"
					&& name(tcx, self.types.expr_ty(expr)) == "axum::routing::Router"
				{
					return Ok(vec![]);
				}
				if let Some(local) = id.as_local()
					&& tcx.def_kind(id) == DefKind::Fn
				{
					return Self::root(tcx, local, self.stack.clone());
				}
				Err(format!("{}: {}", error(), path(tcx, id)))
			}
			E::Tup(items) => {
				let mut routes = vec![];
				for item in items {
					routes.extend(self.eval(item)?);
				}
				Ok(routes)
			}
			E::MethodCall(method, base, args, _)
				if self
					.types
					.type_dependent_def_id(expr.hir_id)
					.is_some_and(|id| !id.is_local() && tcx.crate_name(id.krate).as_str() == "axum") =>
			{
				let mut routes = self.eval(base)?;
				match (method.ident.name.as_str(), args) {
					("route", [url, methods]) => {
						let path = literal(tcx, url)?;
						if !path.starts_with('/') {
							return Err(format!("{}: invalid route {path}", location(tcx, url.span)));
						}
						self.methods(methods, &path, &mut routes)?;
					}
					("merge", [child]) => routes.extend(self.eval(child)?),
					("nest", [prefix, child]) => {
						let prefix = literal(tcx, prefix)?;
						if !prefix.starts_with('/') || prefix == "/" {
							return Err(error());
						}
						for mut r in self.eval(child)? {
							r.path = if prefix.ends_with('/') {
								format!("{prefix}{}", r.path.trim_start_matches('/'))
							} else if r.path == "/" {
								prefix.clone()
							} else {
								format!("{prefix}{}", r.path)
							};
							r.tag.get_or_insert_with(|| prefix.trim_matches('/').to_owned());
							routes.push(r);
						}
					}
					("with_state", [state]) => self.independent(state)?,
					_ => return Err(error()),
				}
				Ok(routes)
			}
			_ => Err(error()),
		}
	}

	fn methods(&self, expr: &'tcx Expr<'tcx>, url: &str, routes: &mut Vec<Route>) -> Result<(), String> {
		let tcx = self.tcx;
		let error = || format!("{}: unresolved axum method router", location(tcx, expr.span));
		let (id, args) = match expr.kind {
			E::Call(f, args) => (function(self.types, f), args),
			E::MethodCall(_, recv, args, _) => {
				self.methods(recv, url, routes)?;
				(self.types.type_dependent_def_id(expr.hir_id), args)
			}
			_ => return Err(error()),
		};
		let id = id.ok_or_else(error)?;
		if id.is_local() || !path(tcx, id).starts_with("axum::routing::method_routing::") {
			return Err(error());
		}
		let (method, handler) = match (tcx.item_name(id).as_str(), args) {
			("on", [filter, h])
				if let E::Path(q) = filter.kind
					&& let Some(def) = self.types.qpath_res(&q, filter.hir_id).opt_def_id()
					&& path(tcx, def).starts_with("axum::routing::method_filter::") =>
			{
				(tcx.item_name(def).as_str().to_ascii_lowercase(), h)
			}
			(method, [h]) => (method.to_owned(), h),
			_ => return Err(error()),
		};
		if !matches!(
			method.as_str(),
			"get" | "post" | "put" | "delete" | "patch" | "head" | "options" | "trace"
		) {
			return Err(error());
		}
		let handler = function(self.types, handler)
			.and_then(DefId::as_local)
			.filter(|id| tcx.def_kind(*id) == DefKind::Fn && tcx.generics_of(*id).count() == 0)
			.ok_or_else(|| format!("{}: expected a local handler function", location(tcx, handler.span)))?;
		routes.push(Route {
			path: url.into(),
			method,
			handler,
			tag: None,
		});
		Ok(())
	}
}

struct RouterUse<'a, 'tcx> {
	builder: &'a Builder<'tcx>,
	found: bool,
}
impl<'tcx> Visitor<'tcx> for RouterUse<'_, 'tcx> {
	fn visit_expr(&mut self, e: &'tcx Expr<'tcx>) {
		if let E::Field(..) = e.kind
			&& let Some(key) = place(e)
		{
			self.found |= self.builder.values.contains_key(&key);
			return;
		}
		self.found |= place(e).is_some_and(|(local, _)| self.builder.values.keys().any(|(k, _)| *k == local))
			|| matches!(e.kind, E::Ret(..));
		if let E::Closure(c) = e.kind {
			self.visit_expr(self.builder.tcx.hir_body(c.body).value);
			return;
		}
		intravisit::walk_expr(self, e);
	}
}

struct Lower<'a, 'tcx> {
	helpers: std::collections::HashSet<LocalDefId>,
	tcx: TyCtxt<'tcx>,
	adapters: &'a adapters::Adapters<'a>,
	deps: &'a mut BTreeMap<Direction, BTreeMap<String, Dependency>>,
	url_deps: &'a mut BTreeMap<String, Dependency>,
	request: Direction,
	response: Option<Direction>,
}

fn extract(
	tcx: TyCtxt<'_>,
	root: LocalDefId,
	webhook: bool,
	adapters: &adapters::Adapters,
) -> Result<Boundary, String> {
	// A sender's payload need only implement Serialize. A tuple of named
	// POST functions declares the same boundary without Axum's Handler
	// bound, which would additionally require a request reader.
	let routes = if webhook
		&& let E::Block(
			hir::Block {
				stmts: [],
				expr: Some(tail),
				..
			},
			_,
		) = tcx.hir_body_owned_by(root).value.kind
		&& let E::Tup(items) = tail.kind
		&& matches!(items.first().map(|item| item.kind), Some(E::Tup(_)))
	{
		let types = tcx.typeck(root);
		let mut routes = vec![];
		for item in items {
			let invalid = || format!("{}: expected (event name, webhook function)", location(tcx, item.span));
			let E::Tup([key, handler]) = item.kind else {
				return Err(invalid());
			};
			if !matches!(handler.kind, E::Path(_)) {
				return Err(invalid());
			}
			let handler = function(types, handler)
				.and_then(DefId::as_local)
				.filter(|id| tcx.def_kind(*id) == DefKind::Fn && tcx.generics_of(*id).count() == 0)
				.ok_or_else(invalid)?;
			routes.push(Route {
				path: format!("/{}", literal(tcx, key)?),
				method: "post".into(),
				handler,
				tag: None,
			});
		}
		routes
	} else {
		Builder::root(tcx, root, vec![])?
	};
	if routes.is_empty() {
		return Err(format!("{}: empty router", site(tcx, root.to_def_id())));
	}
	let (request, response) = if webhook {
		(Direction::Output, Direction::Input)
	} else {
		(Direction::Input, Direction::Output)
	};
	let mut deps = BTreeMap::new();
	let mut url_deps = BTreeMap::new();
	let mut names = BTreeMap::new();
	for r in &routes {
		*names.entry(tcx.item_name(r.handler.to_def_id())).or_insert(0) += 1;
	}
	let mut out = Routes::new();
	let mut extractors = BTreeMap::new();
	let mut errors = BTreeSet::new();
	for r in &routes {
		let mut lower = Lower {
			tcx,
			adapters,
			helpers: Default::default(),
			deps: &mut deps,
			url_deps: &mut url_deps,
			request,
			// Axum strips both success and error bodies on HEAD.
			response: (r.method != "head").then_some(response),
		};
		let handler = r.handler.to_def_id();
		let name = tcx.item_name(handler);
		let module = path(tcx, tcx.parent(handler));
		let id = if names[&name] > 1 {
			format!("{}_{}", module.replace("::", "_"), name)
		} else {
			name.to_string()
		}
		.to_lower_camel_case();
		if webhook && r.path == "/" {
			return Err(format!("{}: missing webhook name", site(tcx, handler)));
		}
		let key = if webhook {
			r.path[1..].to_owned()
		} else {
			r.path.clone()
		};
		let tag = r
			.tag
			.clone()
			.unwrap_or_else(|| module.rsplit("::").next().unwrap_or(&module).into());
		let docs = tcx
			.hir_attrs(tcx.local_def_id_to_hir_id(r.handler))
			.iter()
			.filter_map(|a| {
				rustc_ast::attr::AttributeExt::doc_str_and_fragment_kind(a).map(|(s, ..)| s.as_str().trim().to_owned())
			})
			.collect::<Vec<_>>()
			.join("\n");
		let mut op = Operation {
			id: id.clone(),
			docs,
			tag,
			path: Default::default(),
			query: Default::default(),
			headers: Default::default(),
			body: None,
			responses: BTreeMap::new(),
		};
		let mut url = Extractors {
			site: site(tcx, handler),
			path: None,
			query: None,
		};
		let sig = tcx.fn_sig(handler).instantiate_identity().skip_norm_wip().skip_binder();
		let body = tcx.hir_body_owned_by(r.handler);
		for (ty, param) in sig.inputs().iter().zip(body.params) {
			if let Err(e) = lower.parameter(*ty, handler, param.span, &mut op, &mut url) {
				errors.insert(format!("{}: {} {}: {e}", location(tcx, param.span), r.method, key));
			}
		}
		if webhook && op.body.is_none() {
			errors.insert(format!("{}: missing typed webhook body for {key}", site(tcx, handler)));
		}
		if let Err(e) = lower.responses(r.handler, &mut op) {
			errors.insert(format!("{e} ({} {key})", r.method));
		}
		if extractors.insert(id.clone(), url).is_some()
			|| out
				.entry(key.clone())
				.or_default()
				.insert(r.method.clone(), op)
				.is_some()
		{
			errors.insert(format!(
				"{}: duplicate operation {id} or {} {key}",
				site(tcx, handler),
				r.method
			));
		}
	}
	if !errors.is_empty() {
		errors.insert(format!(
			"{}: {} operations, unresolved contracts",
			site(tcx, root.to_def_id()),
			routes.len()
		));
	}
	Ok(Boundary {
		routes: out,
		deps,
		url_deps,
		extractors,
		errors,
	})
}

impl<'tcx> Lower<'_, 'tcx> {
	fn shape(&mut self, ty: Ty<'tcx>, id: DefId, dir: Direction) -> Result<Shape, String> {
		lower::boundary(self.tcx, ty, id, dir, self.deps.entry(dir).or_default(), self.adapters)
	}

	fn parameter(
		&mut self,
		ty: Ty<'tcx>,
		id: DefId,
		span: Span,
		op: &mut Operation,
		url: &mut Extractors,
	) -> Result<(), String> {
		let ty::Adt(adt, args) = ty.kind() else {
			return Err(format!("opaque extractor {ty}"));
		};
		let tcx = self.tcx;
		let extractor = path(tcx, adt.did());
		let target = if adt.did().is_local() {
			wrapper::request(tcx, adt.did())
		} else {
			Some(extractor.clone())
		};
		let object_only = self.adapters.http.0.contains("object") && extractor == "api::v1::Json";
		let receipt = self.adapters.http.0.contains("header") && extractor == "api::v1::receipt::IdempotencyKey";
		let verified = &self.adapters.http.0;
		if extractor == "http::header::map::HeaderMap" {
			match path(tcx, id).as_str() {
				"api::v1::access::check" if verified.contains("media") => {
					op.headers.fields.insert(
						"x-moq-token".into(),
						rust2_wire::Field {
							value: verify::checked("ascii-header-1-16384", verify::scalar("string")),
							required: false,
							aliases: BTreeSet::new(),
						},
					);
					return Ok(());
				}
				// The cookie policy checks authorization and origin. It declares
				// no application header parameter on this operation.
				"api::v1::tokens::sign_out" if verified.contains("signout") => return Ok(()),
				_ => return Err("opaque HeaderMap access".into()),
			}
		}
		if extractor == "core::option::Option"
			&& let Some(inner) = args.type_at(0).ty_adt_def()
			&& matches!(
				wrapper::optional_parts(tcx, inner.did()),
				Some(wrapper::Parts::Extension)
			) {
			return Ok(());
		}
		let inner = || {
			if adt.did().is_local() {
				wrapper::payload(tcx, ty).ok_or_else(|| format!("opaque wrapper {ty}"))
			} else {
				Ok(args.type_at(0))
			}
		};
		match target.as_deref() {
			Some("axum::extract::state::State" | "axum::extension::Extension") => {}
			Some(kind @ ("axum::extract::path::Path" | "axum::extract::query::Query")) => {
				let slot = if kind == "axum::extract::path::Path" {
					&mut url.path
				} else {
					&mut url.query
				};
				if slot.is_some() {
					return Err(format!("repeated extractor {extractor}"));
				}
				*slot = Some(parameters::Extractor {
					site: location(tcx, span),
					shape: lower::boundary(tcx, inner()?, id, self.request, self.url_deps, self.adapters)?,
				});
			}
			_ if object_only && op.body.is_none() => {
				op.body = Some(json(object::only(self.shape(inner()?, id, self.request)?)))
			}
			_ if receipt => {
				op.headers.fields.insert(
					"idempotency-key".into(),
					rust2_wire::Field {
						value: verify::checked("visible-ascii-1-255", Shape::Scalar("string".into())),
						required: false,
						aliases: BTreeSet::new(),
					},
				);
			}
			Some("axum::json::Json") if op.body.is_none() => {
				op.body = Some(json(self.shape(inner()?, id, self.request)?))
			}
			_ if let Some(parts) = wrapper::parts(tcx, adt.did()) => {
				if let wrapper::Parts::Header(key) = parts {
					let header = rust2_wire::Field {
						value: Shape::Scalar("string".into()),
						required: true,
						aliases: BTreeSet::new(),
					};
					if op.headers.fields.insert(key.clone(), header).is_some() {
						return Err(format!("duplicate header {key}"));
					}
				}
			}
			_ => return Err(format!("opaque or repeated extractor {extractor}")),
		}
		Ok(())
	}
}

fn json(value: Shape) -> Body {
	Body {
		media: "application/json".into(),
		value,
	}
}
