//! Resolve the whole selected graph before handing any entry point to the interpreter.
use super::*;
use rustc_middle::mir::interpret::AllocId;
use scalar::{Binary, Int, Number};

type Build<T> = std::result::Result<T, String>;

pub(super) struct Lower<'tcx> {
	pub tcx: TyCtxt<'tcx>,
	pub arena: Arena<Value>,
	pub references: HashMap<(AllocId, rustc_abi::Size, ty::Ty<'tcx>), Address>,
	pub methods: Vec<format::Method<'tcx>>,
	pub targets: Vec<(ty::Ty<'tcx>, Instance<'tcx>)>,
	pub callees: Vec<(Instance<'tcx>, Span)>,
	pub span: Span,
	pub drops: HashMap<ty::Ty<'tcx>, DropPlan<'tcx>>,
	boxes: HashSet<mir::Local>,
}

pub(super) struct DropPlan<'tcx> {
	pub destructor: Option<Instance<'tcx>>,
	pub fields: Vec<Vec<ty::Ty<'tcx>>>,
	pub element: Option<ty::Ty<'tcx>>,
}

impl<'tcx> Lower<'tcx> {
	pub fn new(tcx: TyCtxt<'tcx>) -> Self {
		Self {
			tcx,
			arena: Arena::new(),
			references: HashMap::new(),
			methods: vec![],
			targets: vec![],
			callees: vec![],
			span: rustc_span::DUMMY_SP,
			drops: HashMap::new(),
			boxes: HashSet::new(),
		}
	}

	pub fn pointer(&mut self, source: ty::Ty<'tcx>, target: Instance<'tcx>) -> usize {
		self.callees.push((target, self.span));
		self.targets.push((source, target));
		self.targets.len() - 1
	}

	fn path(&self, body: &Body<'tcx>, place: Place<'tcx>) -> Build<Path> {
		let mut steps = Vec::new();
		for (base, proj) in place.iter_projections() {
			steps.push(match proj {
				ProjectionElem::Deref => {
					let ty = base.ty(&body.local_decls, self.tcx).ty;
					if ty.is_raw_ptr() && !base.as_local().is_some_and(|l| self.boxes.contains(&l)) {
						return Err("raw pointer dereference".into());
					}
					Step::Deref
				}
				ProjectionElem::Field(i, _) => {
					if matches!(base.ty(&body.local_decls,self.tcx).ty.kind(),ty::Adt(adt,_) if adt.is_union()) {
						return Err("union field".into());
					}
					Step::Field(i.as_usize())
				}
				ProjectionElem::Index(local) => Step::Index(local.as_usize()),
				ProjectionElem::ConstantIndex { offset, from_end, .. } => Step::Constant(offset as usize, from_end),
				ProjectionElem::Subslice { from, to, from_end } => Step::Subslice(from as usize, to as usize, from_end),
				ProjectionElem::Downcast(_, variant) => Step::Variant(variant),
				other => return Err(format!("unsupported projection {other:?}")),
			})
		}
		Ok(Path {
			local: place.local.as_usize(),
			steps,
		})
	}

	fn input(&mut self, body: &Body<'tcx>, op: &Operand<'tcx>) -> Build<Input> {
		let value = match op {
			Operand::Copy(p) => return Ok(Input::Copy(self.path(body, *p)?)),
			Operand::Move(p) => return Ok(Input::Move(self.path(body, *p)?)),
			Operand::RuntimeChecks(flag) => Value::Bits(flag.value(self.tcx.sess).into()),
			Operand::Constant(c) => {
				let ty = c.const_.ty();
				let val = c
					.const_
					.eval(self.tcx, TypingEnv::fully_monomorphized(), c.span)
					.map_err(|_| format!("cannot evaluate constant {ty}"))?;
				self.constant(val, ty)
					.ok_or_else(|| format!("unsupported constant {ty}"))?
			}
		};
		Ok(Input::Constant(self.arena.alloc(Some(value))))
	}

	fn expr(&mut self, body: &Body<'tcx>, rv: &Rvalue<'tcx>) -> Build<Expr> {
		use mir::CastKind::*;
		use ty::adjustment::PointerCoercion as Coercion;
		let tcx = self.tcx;
		let number = |ty| Number::new(tcx, ty).ok_or_else(|| format!("unsupported numeric type {ty}"));
		Ok(match rv {
			Rvalue::Use(op, _) => Expr::Read(self.input(body, op)?),
			Rvalue::Ref(_, _, p) | Rvalue::RawPtr(mir::RawPtrKind::FakeForPtrMetadata, p) => {
				Expr::Borrow(self.path(body, *p)?)
			}
			Rvalue::CopyForDeref(p) => Expr::Read(Input::Copy(self.path(body, *p)?)),
			Rvalue::Discriminant(p) => {
				let ty::Adt(adt, _) = *p.ty(body, tcx).ty.kind() else {
					return Err("unsupported discriminant".into());
				};
				if !adt.is_enum() {
					return Err("non-enum discriminant".into());
				}
				Expr::Tag(
					self.path(body, *p)?,
					adt.discriminants(tcx).map(|(_, d)| d.val).collect(),
				)
			}
			Rvalue::Cast(PointerCoercion(Coercion::ReifyFnPointer(_) | Coercion::ClosureFnPointer(_), _), op, _) => {
				let source = op.ty(body, tcx);
				let Some(Some(target)) = callable(tcx, source) else {
					return Err(format!("unsupported pointer target {source}"));
				};
				Expr::Function(self.input(body, op)?, self.pointer(source, target))
			}
			Rvalue::Cast(IntToInt | FloatToInt | IntToFloat | FloatToFloat, op, target) => {
				Expr::Cast(self.input(body, op)?, number(op.ty(body, tcx))?, number(*target)?)
			}
			Rvalue::Cast(PointerCoercion(Coercion::Unsize, _), op, target)
				if matches!(op.ty(body,tcx).kind(),ty::Ref(_,inner,_) if inner.is_array())
					&& matches!(target.kind(),ty::Ref(_,inner,_) if inner.is_slice()) =>
			{
				Expr::Unsize(self.input(body, op)?)
			}
			Rvalue::Cast(BoxDerefTransmute, Operand::Copy(p) | Operand::Move(p), _) => {
				let Some((base, ProjectionElem::Field(field, _))) = p.as_ref().last_projection() else {
					return Err("unknown box pointer representation".into());
				};
				if field.as_usize() != 0 || !base.ty(&body.local_decls, tcx).ty.is_box_global(tcx) {
					return Err("unsupported box pointer".into());
				}
				Expr::BoxAddress(self.path(body, base.to_place(tcx))?)
			}
			Rvalue::Repeat(op, count) => Expr::Repeat(
				self.input(body, op)?,
				count.try_to_target_usize(tcx).ok_or("unknown array length")? as usize,
			),
			Rvalue::Aggregate(kind, ops) => {
				let variant = match **kind {
					mir::AggregateKind::Adt(id, v, .., None) => tcx.adt_def(id).is_enum().then_some(v),
					mir::AggregateKind::Array(_) | mir::AggregateKind::Tuple | mir::AggregateKind::Closure(..) => None,
					_ => return Err(format!("unsupported aggregate {kind:?}")),
				};
				Expr::Aggregate(
					variant,
					ops.iter().map(|op| self.input(body, op)).collect::<Build<_>>()?,
				)
			}
			Rvalue::BinaryOp(op, pair) => {
				let op = Binary::new(number(pair.0.ty(body, tcx))?, *op)
					.ok_or_else(|| format!("unsupported operation {op:?}"))?;
				Expr::Binary(op, self.input(body, &pair.0)?, self.input(body, &pair.1)?)
			}
			Rvalue::UnaryOp(op, arg) => {
				let ty = arg.ty(body, tcx);
				let input = self.input(body, arg)?;
				match op {
					mir::UnOp::Not => Expr::Not(Int::new(tcx, ty).ok_or("unsupported bitwise operation")?, input),
					mir::UnOp::Neg => Expr::Neg(number(ty)?, input),
					mir::UnOp::PtrMetadata if ty.builtin_deref(true).is_some_and(|t| t.is_slice() || t.is_str()) => {
						Expr::Length(input)
					}
					_ => return Err(format!("unsupported unary operation {op:?} on {ty}")),
				}
			}
			other => return Err(format!("unsupported rvalue {other:?}")),
		})
	}

	fn call(
		&mut self,
		body: &Body<'tcx>,
		func: &Operand<'tcx>,
		operands: &[rustc_span::Spanned<Operand<'tcx>>],
	) -> Build<Call<'tcx>> {
		let tcx = self.tcx;
		if let ty::FnPtr(_, header) = *func.ty(body, tcx).kind() {
			if !header.abi().is_rustic_abi() {
				return Err("foreign ABI call".into());
			}
			return Ok(Call::Indirect(self.input(body, func)?));
		}
		let ty::FnDef(id, signature) = *func.ty(body, tcx).kind() else {
			return Err("indirect call".into());
		};
		let args = signature.no_bound_vars().ok_or("higher-ranked function")?;
		if !tcx.fn_sig(id).skip_binder().skip_binder().abi().is_rustic_abi() {
			return Err("foreign ABI call".into());
		}
		let span = self.span;
		let mut enqueue = |callee| self.callees.push((callee, span));
		let call = if tcx.is_diagnostic_item(rustc_span::Symbol::intern("box_assume_init_into_vec_unsafe"), id) {
			Call::Literal
		} else if let Some(tr) = tcx.trait_of_assoc(id)
			&& tcx.is_fn_trait(tr)
		{
			let receiver = args.type_at(0);
			let target =
				callable(tcx, receiver.peel_refs()).ok_or_else(|| format!("unsupported callable {receiver}"))?;
			if let Some(target) = target {
				enqueue(target)
			}
			Call::Invoke {
				receiver,
				target,
				owned: Some(tr) == tcx.lang_items().fn_once_trait(),
			}
		} else if let Some(op) = format::resolve(tcx, body, id, args, operands, &mut self.methods, &mut enqueue)? {
			op
		} else if let Some(shim) = shim(tcx, id, args) {
			shim
		} else {
			let callee = Instance::try_resolve(tcx, TypingEnv::fully_monomorphized(), id, args)
				.ok()
				.flatten()
				.ok_or_else(|| format!("unresolved call {}", tcx.def_path_str(id)))?;
			Call::Function(callee)
		};
		match call {
			Call::Function(callee)
			| Call::SeqEq { ne: Some(callee), .. }
			| Call::ToVec(_, Some(callee))
			| Call::Extend(Some(callee)) => enqueue(callee),
			_ => (),
		}
		Ok(call)
	}

	pub fn function(&mut self, body: &mut Body<'tcx>) -> Build<Function<'tcx>> {
		self.boxes = boxes(body)?;
		for decl in body.local_decls.iter() {
			self.span = decl.source_info.span;
			self.plan(decl.ty)?;
		}
		let mut blocks = Vec::new();
		for data in body.basic_blocks.iter() {
			let mut statements = Vec::new();
			for statement in &data.statements {
				self.span = statement.source_info.span;
				let op = match &statement.kind {
					S::Assign(pair) => Statement::Assign(self.path(body, pair.0)?, self.expr(body, &pair.1)?),
					S::StorageLive(local) | S::StorageDead(local) => Statement::Reset(local.as_usize()),
					S::Intrinsic(op) if let mir::NonDivergingIntrinsic::Assume(arg) = &**op => {
						Statement::Assume(self.input(body, arg)?)
					}
					S::FakeRead(_)
					| S::Nop
					| S::PlaceMention(_)
					| S::AscribeUserType(..)
					| S::ConstEvalCounter
					| S::BackwardIncompatibleDropHint { .. } => continue,
					other => return Err(format!("unsupported statement {other:?}")),
				};
				statements.push((self.span, op));
			}
			let term = data.terminator();
			self.span = term.source_info.span;
			let cleanup = match term.unwind() {
				Some(mir::UnwindAction::Cleanup(bb)) => Some(bb.as_usize()),
				_ => None,
			};
			let end = match &term.kind {
				T::Goto { target, .. }
				| T::FalseEdge {
					real_target: target, ..
				}
				| T::FalseUnwind {
					real_target: target, ..
				} => End::Jump(target.as_usize()),
				T::Return | T::UnwindResume => End::Return,
				T::Unreachable | T::UnwindTerminate { .. } => End::Abort,
				T::Assert {
					cond, expected, target, ..
				} => End::Assert(self.input(body, cond)?, *expected, target.as_usize()),
				T::SwitchInt { discr, targets } => End::Switch(
					self.input(body, discr)?,
					targets.iter().map(|(n, b)| (n, b.as_usize())).collect(),
					targets.otherwise().as_usize(),
				),
				T::Drop { place, target, .. } => {
					let ty = place.ty(&*body, self.tcx).ty;
					self.plan(ty)?;
					End::Drop(self.path(body, *place)?, ty, target.as_usize())
				}
				T::Call {
					func,
					args,
					destination,
					target,
					..
				} => {
					let call = self.call(body, func, args)?;
					let args = args.iter().map(|a| self.input(body, &a.node)).collect::<Build<_>>()?;
					let dest = if let Some(bb) = target {
						Some((self.path(body, *destination)?, bb.as_usize()))
					} else {
						None
					};
					End::Call(call, args, dest)
				}
				T::InlineAsm { .. } => return Err("inline assembly".into()),
				other => return Err(format!("unsupported terminator {other:?}")),
			};
			blocks.push(Block {
				statements,
				span: self.span,
				end,
				cleanup,
			});
		}
		Ok(Function {
			locals: body.local_decls.len(),
			unit: body.return_ty().is_unit(),
			blocks,
		})
	}

	fn plan(&mut self, ty: ty::Ty<'tcx>) -> Build<()> {
		let tcx = self.tcx;
		let env = TypingEnv::fully_monomorphized();
		if self.drops.contains_key(&ty) || !ty.needs_drop(tcx, env) {
			return Ok(());
		}
		let mut plan = DropPlan {
			destructor: None,
			fields: vec![],
			element: None,
		};
		match *ty.kind() {
			ty::Tuple(types) => plan.fields.push(types.iter().collect()),
			ty::Closure(_, args) => plan.fields.push(args.as_closure().upvar_tys().iter().collect()),
			ty::Array(element, _) => plan.element = Some(element),
			ty::Adt(adt, args) if adt.is_box() => {
				let element = args.type_at(0);
				if !ty.is_box_global(tcx) || !element.is_sized(tcx, env) {
					return Err(format!("unsupported box {ty}"));
				}
				plan.element = Some(element);
			}
			ty::Adt(adt, args)
				if tcx.is_diagnostic_item(sym::Vec, adt.did())
					|| tcx.is_diagnostic_item(rustc_span::Symbol::intern("ArrayIntoIter"), adt.did()) =>
			{
				plan.element = Some(args.type_at(0))
			}
			ty::Adt(adt, _) if tcx.lang_items().string() == Some(adt.did()) => plan.element = Some(tcx.types.u8),
			ty::Adt(adt, _) if format::utf8_error(tcx, adt) => (),
			ty::Adt(adt, args) if !adt.is_union() => {
				if let Some(dtor) = adt.destructor(tcx) {
					let target = Instance::new_raw(dtor.did, args);
					plan.destructor = Some(target);
					self.callees.push((target, self.span));
				}
				plan.fields = adt
					.variants()
					.iter()
					.map(|variant| {
						variant
							.fields
							.iter()
							.map(|f| tcx.normalize_erasing_regions(env, f.ty(tcx, args)))
							.collect()
					})
					.collect();
			}
			_ => return Err(format!("unsupported drop for {ty}")),
		}
		let nested: Vec<_> = plan.fields.iter().flatten().copied().chain(plan.element).collect();
		self.drops.insert(ty, plan);
		for inner in nested {
			self.plan(inner)?
		}
		Ok(())
	}
}

// Checked MIR extracts a raw pointer from the private BoxRaw field. Only these
// compiler temporaries can bypass the alignment/null checks on a box allocation.
fn boxes(body: &mut Body<'_>) -> Build<HashSet<mir::Local>> {
	let mut pointers = HashSet::new();
	for data in body.basic_blocks.iter() {
		for stmt in &data.statements {
			if let S::Assign(pair) = &stmt.kind
				&& let Rvalue::Cast(mir::CastKind::BoxDerefTransmute, ..) = pair.1
			{
				pointers.insert(pair.0.as_local().ok_or("unsupported Box dereference")?);
			}
		}
	}
	if pointers.is_empty() {
		return Ok(pointers);
	}
	for data in body.basic_blocks.as_mut().iter_mut() {
		let T::Assert { msg, target, .. } = &data.terminator().kind else {
			continue;
		};
		if !matches!(
			**msg,
			mir::AssertKind::MisalignedPointerDereference { .. }
				| mir::AssertKind::NullPointerDereference
				| mir::AssertKind::NullReferenceConstructed
		) {
			continue;
		}
		let target = *target;
		let Some(i) = data.statements.iter().position(|s| {
			let S::Assign(pair) = &s.kind else { return false };
			let Rvalue::Cast(mir::CastKind::PtrToPtr, Operand::Copy(p), _) = &pair.1 else {
				return false;
			};
			p.as_local().is_some_and(|l| pointers.contains(&l))
		}) else {
			continue;
		};
		if data.statements[i..].iter().all(|s| {
			s.source_info.span == data.terminator().source_info.span
				&& matches!(&s.kind,S::Assign(pair) if pair.0.as_local().is_some())
		}) {
			data.statements.truncate(i);
			data.terminator_mut().kind = T::goto(target);
		}
	}
	Ok(pointers)
}
