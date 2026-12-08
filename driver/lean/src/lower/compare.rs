//! A type's `PartialEq`, `Ord`, and `Borrow` written by hand, such as moq-net's `Path`, whose
//! impls compare and lend the string its representation holds.
//!
//! Each translates from its MIR, and the type gets the Lean `BEq` and `Ord` instances that call
//! it, so `==`, an order, a map keyed by it, and the instances a type holding it derives all
//! compare as Rust's impls do. Lean's instances are pure, so a translation that may panic is
//! read by `Rust.compared`, which stands in a default for the panic: see the README.

use super::*;

impl<'tcx> Cx<'tcx> {
	/// The impl of trait `tr` for the translated, non-generic type `adt` itself, written by
	/// hand, whose trait arguments after `Self` are `rest`.
	fn own_impl(&self, adt: DefId, tr: Option<DefId>, rest: &[Ty<'tcx>]) -> Option<DefId> {
		let tcx = self.tcx;
		let tr = tr?;
		if !self.translated(adt) || tcx.generics_of(adt).count() != 0 {
			return None;
		}
		tcx.all_impls(tr).find(|&imp| {
			let tref = tcx.impl_trait_ref(imp).instantiate_identity().skip_norm_wip();
			matches!(tref.self_ty().kind(), ty::Adt(d, _) if d.did() == adt)
				&& tref.args.types().skip(1).eq(rest.iter().copied())
				&& !builtin_derived(tcx, imp)
		})
	}

	/// The methods impl `imp` writes.
	fn written(&self, imp: DefId) -> Vec<rustc_span::Symbol> {
		self.tcx
			.associated_items(imp)
			.in_definition_order()
			.map(|i| i.name())
			.collect()
	}

	/// The method `name` impl `imp` writes.
	fn method_of(&self, imp: DefId, name: &str) -> Option<DefId> {
		self.tcx
			.associated_items(imp)
			.filter_by_name_unhygienic(rustc_span::Symbol::intern(name))
			.next()
			.map(|i| i.def_id)
	}

	/// The `eq` of `adt`'s hand-written `PartialEq<Self>`, which writes no `ne` of its own,
	/// since `!=` is `!(a == b)` in Lean.
	pub(super) fn custom_eq(&self, adt: DefId) -> Option<DefId> {
		let tcx = self.tcx;
		let ty = tcx.type_of(adt).instantiate_identity().skip_norm_wip();
		let imp = self.own_impl(adt, tcx.lang_items().eq_trait(), &[ty])?;
		if self.written(imp).iter().any(|n| n.as_str() != "eq") {
			return None;
		}
		self.method_of(imp, "eq")
	}

	/// The `cmp` of `adt`'s hand-written `Ord`, when its hand-written `PartialOrd` writes only
	/// `partial_cmp`, as `Some(self.cmp(other))`, so the one Lean order is both.
	pub(super) fn custom_cmp(&self, adt: DefId) -> Option<DefId> {
		let tcx = self.tcx;
		let ty = tcx.type_of(adt).instantiate_identity().skip_norm_wip();
		let ord = self.own_impl(adt, tcx.get_diagnostic_item(rustc_span::sym::Ord), &[])?;
		let partial = self.own_impl(adt, tcx.lang_items().partial_ord_trait(), &[ty])?;
		if self.written(ord).iter().any(|n| n.as_str() != "cmp")
			|| self.written(partial).iter().any(|n| n.as_str() != "partial_cmp")
		{
			return None;
		}
		let cmp = self.method_of(ord, "cmp")?;
		let partial_cmp = self.method_of(partial, "partial_cmp")?;
		self.canonical_partial_cmp(partial_cmp, cmp).then_some(cmp)
	}

	/// Whether `partial_cmp`'s body is `Some(self.cmp(other))`, calling `cmp`: one call, of
	/// its two arguments, whose result the return place wraps in `Some`.
	fn canonical_partial_cmp(&self, partial_cmp: DefId, cmp: DefId) -> bool {
		let tcx = self.tcx;
		if !tcx.is_mir_available(partial_cmp) {
			return false;
		}
		let body = tcx.optimized_mir(partial_cmp);
		let env = TypingEnv::post_analysis(tcx, partial_cmp);
		// What a local copies or reborrows, back to an argument.
		let origin = |mut local: Local| {
			for _ in 0..body.local_decls.len() {
				let assigned: Vec<_> = body
					.basic_blocks
					.iter()
					.flat_map(|bb| &bb.statements)
					.filter_map(|s| match &s.kind {
						StatementKind::Assign(a) if a.0.local == local && a.0.projection.is_empty() => Some(&a.1),
						_ => None,
					})
					.collect();
				match assigned.as_slice() {
					[Rvalue::Use(Operand::Copy(p) | Operand::Move(p), _)] if p.projection.is_empty() => local = p.local,
					[Rvalue::Ref(_, _, p)] if matches!(p.projection.as_slice(), [ProjectionElem::Deref]) => {
						local = p.local
					}
					_ => break,
				}
			}
			local
		};
		let calls: Vec<_> = body
			.basic_blocks
			.iter()
			.filter_map(|bb| match &bb.terminator().kind {
				TerminatorKind::Call {
					func,
					args,
					destination,
					..
				} => Some((func, args, destination)),
				_ => None,
			})
			.collect();
		let [(func, args, dest)] = calls.as_slice() else {
			return false;
		};
		let ty::FnDef(callee, gargs) = *func.ty(body, tcx).kind() else {
			return false;
		};
		let resolved = ty::Instance::try_resolve(tcx, env, callee, gargs.skip_binder())
			.ok()
			.flatten()
			.map(|i| i.def_id());
		let operands: Vec<Option<Local>> = args
			.iter()
			.map(|a| match &a.node {
				Operand::Copy(p) | Operand::Move(p) if p.projection.is_empty() => Some(origin(p.local)),
				_ => None,
			})
			.collect();
		let some = tcx.lang_items().option_some_variant();
		resolved == Some(cmp)
			&& operands == [Some(Local::from_usize(1)), Some(Local::from_usize(2))]
			&& dest.projection.is_empty()
			&& body.basic_blocks.iter().flat_map(|bb| &bb.statements).any(|s| {
				matches!(&s.kind, StatementKind::Assign(a) if a.0 == mir::RETURN_PLACE.into()
					&& matches!(&a.1, Rvalue::Aggregate(kind, ops)
						if matches!(**kind, AggregateKind::Adt(d, v, ..) if some.is_some_and(|s| tcx.parent(s) == d && tcx.adt_def(d).variant(v).def_id == s))
							&& matches!(ops.iter().next(), Some(Operand::Copy(p) | Operand::Move(p)) if p.local == dest.local && p.projection.is_empty())))
			})
	}

	/// The `borrow` of `adt`'s hand-written `Borrow<q>`.
	pub(super) fn custom_borrow(&self, adt: DefId, q: Ty<'tcx>) -> Option<DefId> {
		let tcx = self.tcx;
		let imp = self.own_impl(adt, tcx.get_diagnostic_item(rustc_span::sym::Borrow), &[q])?;
		self.method_of(imp, "borrow")
	}

	/// Whether `did` has a hand-written `PartialEq` or `Ord`, whose Lean instances call it.
	fn custom(&self, did: DefId) -> bool {
		self.custom_eq(did).is_some() || self.custom_cmp(did).is_some()
	}

	/// The hand-written comparisons of the types `ty` holds, itself included, which a
	/// comparison of `ty` calls through Lean's instances.
	pub(super) fn comparisons(&self, ty: Ty<'tcx>) -> Vec<DefId> {
		let mut out = Vec::new();
		self.comparisons_in(ty, &mut HashSet::new(), &mut out);
		out
	}

	fn comparisons_in(&self, ty: Ty<'tcx>, seen: &mut HashSet<DefId>, out: &mut Vec<DefId>) {
		for t in ty.walk().filter_map(|a| a.as_type()) {
			let ty::Adt(def, _) = t.kind() else { continue };
			if !self.translated(def.did()) || !seen.insert(def.did()) {
				continue;
			}
			out.extend(self.custom_eq(def.did()));
			out.extend(self.custom_cmp(def.did()));
			let tcx = self.tcx;
			let args = ty::GenericArgs::identity_for_item(tcx, def.did());
			for f in def.all_fields() {
				self.comparisons_in(f.ty(tcx, args).skip_norm_wip(), seen, out);
			}
		}
	}

	/// Whether `ty` holds a type with a hand-written comparison, which has no `DecidableEq`, so
	/// its `==` is `a == b` and its Lean instances wait for those comparisons' definitions.
	pub(super) fn holds_custom(&self, ty: Ty<'tcx>) -> bool {
		!self.comparisons(ty).is_empty()
	}

	/// The hand-written comparisons `did`'s body makes through Lean's instances: those of the
	/// types a call is instantiated with where the callee is bound by an equality or an order,
	/// such as `==` on, or a map keyed by, a type holding one, or a generic function bounded by
	/// `Ord`, or a sorted collection's key, and the impl `==`, an order, `min`, or `max` on the
	/// type itself calls directly.
	/// Each is lowered before the body, so its instance comes first.
	pub(super) fn comparison_callees(&self, body: &Body<'tcx>) -> Vec<DefId> {
		let tcx = self.tcx;
		let (eq, ord) = (
			tcx.lang_items().eq_trait(),
			tcx.get_diagnostic_item(rustc_span::sym::Ord),
		);
		let partial_ord = tcx.lang_items().partial_ord_trait();
		let comparing = [eq, ord, partial_ord, tcx.get_diagnostic_item(rustc_span::sym::Eq)];
		let mut out = Vec::new();
		for bb in body.basic_blocks.iter() {
			let TerminatorKind::Call { func, .. } = &bb.terminator().kind else {
				continue;
			};
			let ty::FnDef(callee, args) = *func.ty(body, tcx).kind() else {
				continue;
			};
			let args = args.skip_binder();
			let tr = tcx.trait_of_assoc(callee);
			let on = args.types().next();
			let direct = match on {
				Some(t) if tr.is_some() && tr == eq => self.hand_eq(t),
				Some(t) if tr.is_some() && (tr == ord || tr == partial_ord) => self.hand_cmp(t),
				_ => None,
			};
			// The impl a direct comparison calls, but nothing it compares through instances.
			if let Some(f) = direct {
				out.push(f);
				continue;
			}
			let bound = tcx.param_env(callee).caller_bounds().all_clauses(tcx).iter().any(|p| {
				p.as_trait_clause()
					.is_some_and(|t| comparing.contains(&Some(t.def_id())))
			});
			if bound {
				for t in args.types() {
					out.extend(self.comparisons(t));
				}
				continue;
			}
			// A sorted collection's key, which a call bound only on its impl, such as `collect`,
			// `extend`, or `From` into a `BTreeSet`, orders.
			for t in args.types().flat_map(|t| t.walk()).filter_map(|a| a.as_type()) {
				if let ty::Adt(def, targs) = t.kind()
					&& matches!(self.std_name(def.did()).as_str(), "BTreeMap" | "BTreeSet")
				{
					out.extend(self.comparisons(targs.type_at(0)));
				}
			}
		}
		out
	}

	/// After `did`'s fields are queued: if it holds a type whose comparison is written by hand,
	/// its derived instances wait for that type's.
	pub(super) fn queue_comparisons(&mut self, did: DefId) {
		let ty = self.tcx.type_of(did).instantiate_identity().skip_norm_wip();
		if self.holds_custom(ty) && !self.custom(did) {
			self.waiting.push(did);
			self.flush_derivings();
		}
	}

	/// After function `did` is written: if it is the last of its type's hand-written
	/// comparisons, write the instances calling them, then the derived instances that waited.
	pub(super) fn instances_after(&mut self, did: DefId) {
		let tcx = self.tcx;
		let Some(imp) = tcx.impl_of_assoc(did) else { return };
		let ty::Adt(def, _) = *tcx.type_of(imp).instantiate_identity().skip_norm_wip().kind() else {
			return;
		};
		let adt = def.did();
		let methods = [(self.custom_eq(adt), "BEq"), (self.custom_cmp(adt), "Ord")];
		if !methods.iter().any(|(m, _)| *m == Some(did))
			|| self.instanced.contains(&adt)
			|| methods.iter().any(|(m, _)| {
				m.is_some_and(|m| {
					self.shapes.get(&m).is_none_or(|s| s.failed) || (m != did && self.lowering.contains(&m))
				})
			}) {
			return;
		}
		let outer = self.krate;
		self.krate = adt.krate;
		let mut text = format!(
			"/-- `{}`'s hand-written comparisons, which Lean's instances call -/\n",
			self.rust_path(adt)
		);
		for (m, class) in methods {
			let Some(m) = m else { continue };
			let name = self.fn_name(m);
			let call = match self.shapes[&m].monadic {
				true => format!("fun a b => Rust.compared ({name} a b)"),
				false => name,
			};
			text += &format!("instance : {class} {} := ⟨{call}⟩\n", self.adt_name(adt));
		}
		self.krate = outer;
		self.module(adt.krate).fns.push(text);
		self.instanced.insert(adt);
		// The half it derives, if any, after the half it writes.
		self.waiting.push(adt);
		self.flush_derivings();
	}

	/// Write the derived instances of each waiting type whose held comparisons have theirs, and
	/// whose held types that wait, such as one deriving `PartialEq` beside a hand-written `Ord`,
	/// have theirs.
	fn flush_derivings(&mut self) {
		let tcx = self.tcx;
		let mut i = 0;
		while i < self.waiting.len() {
			let did = self.waiting[i];
			let ty = tcx.type_of(did).instantiate_identity().skip_norm_wip();
			let (mut held, mut comparisons) = (HashSet::new(), Vec::new());
			self.comparisons_in(ty, &mut held, &mut comparisons);
			let ready = comparisons
				.into_iter()
				.all(|m| tcx.impl_of_assoc(m).is_some_and(|imp| self.impl_ready(imp)))
				&& !self.waiting.iter().any(|w| *w != did && held.contains(w));
			if !ready {
				i += 1;
				continue;
			}
			self.waiting.remove(i);
			// One skipped before may have waited on this one.
			i = 0;
			let outer = self.krate;
			self.krate = did.krate;
			let name = self.adt_name(did);
			self.krate = outer;
			// A class the type derives, and does not write by hand.
			let mut classes = Vec::new();
			if self.custom_eq(did).is_none() && self.structural_eq(ty) {
				classes.push("BEq");
			}
			if self.custom_cmp(did).is_none() && self.structural_ord(ty) {
				classes.push("Ord");
			}
			if !classes.is_empty() {
				let text = format!("deriving instance {} for {name}\n", classes.join(", "));
				self.module(did.krate).fns.push(text);
			}
		}
	}

	/// Whether the type impl `imp` is for has its instances written.
	fn impl_ready(&self, imp: DefId) -> bool {
		let tcx = self.tcx;
		matches!(tcx.type_of(imp).instantiate_identity().skip_norm_wip().kind(), ty::Adt(d, _) if self.instanced.contains(&d.did()))
	}

	/// The hand-written `eq` of the type `ty` refers to, if it has one.
	pub(super) fn hand_eq(&self, ty: Ty<'tcx>) -> Option<DefId> {
		match ty.peel_refs().kind() {
			ty::Adt(d, _) => self.custom_eq(d.did()),
			_ => None,
		}
	}

	/// The hand-written `cmp` of the type `ty` refers to, if it has one.
	pub(super) fn hand_cmp(&self, ty: Ty<'tcx>) -> Option<DefId> {
		match ty.peel_refs().kind() {
			ty::Adt(d, _) => self.custom_cmp(d.did()),
			_ => None,
		}
	}
}

impl<'tcx> Fx<'_, 'tcx> {
	/// `f a b` for a hand-written comparison `f`, called itself rather than through Lean's
	/// instance, so a panic in it is Rust's.
	pub(super) fn hand_compare(&mut self, f: DefId, a: &Ex, b: &Ex, span: Span) -> R<Ex> {
		let name = self.callee_text(f, self.cx.tcx.mk_args(&[]), span)?;
		let call = compound(format!("{name} {} {}", a.paren(), b.paren()), &[a, b]);
		Ok(match self.cx.shapes.get(&f).is_none_or(|s| s.monadic || s.failed) {
			true => bound(Ex { monadic: true, ..call }),
			false => call,
		})
	}
}
