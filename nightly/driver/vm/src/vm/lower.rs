//! Resolve the whole selected graph before handing any entry point to the interpreter.
use super::*;
use rustc_middle::mir::interpret::AllocId;
use scalar::{Binary, Int, Number};

type Build<T> = std::result::Result<T, String>;

pub(super) struct Lower<'tcx> {
	pub tcx: TyCtxt<'tcx>,
	pub arena: Arena<Value>,
	pub references: HashMap<(AllocId, rustc_abi::Size, ty::Ty<'tcx>), Address>,
	pub methods: Vec<format::Method>,
	pub targets: Vec<(Receiver, Call)>,
	pub callees: Vec<(Instance<'tcx>, Span)>,
	pub span: Span,
	pub observe_message: bool,
	pub spans: HashMap<Span, usize>,
	functions: HashMap<Instance<'tcx>, usize>,
	types: HashMap<ty::Ty<'tcx>, usize>,
	pub drops: Vec<DropPlan>,
	boxes: HashSet<mir::Local>,
}

#[derive(Default, Serialize, Deserialize)]
pub(super) struct DropPlan {
	pub destructor: Option<usize>,
	pub fields: Vec<Vec<DropId>>,
	pub element: Option<DropId>,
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
			observe_message: true,
			drops: vec![],
			functions: HashMap::new(),
			types: HashMap::new(),
			spans: HashMap::new(),
			boxes: HashSet::new(),
		}
	}

	pub fn register(&mut self, instance: Instance<'tcx>) -> usize {
		let next = self.functions.len();
		*self.functions.entry(instance).or_insert_with(|| {
			self.callees.push((instance, self.span));
			next
		})
	}

	pub fn location(&mut self, span: Span) -> usize {
		let next = self.spans.len();
		*self.spans.entry(span).or_insert(next)
	}

	fn receiver(&mut self, ty: ty::Ty<'tcx>) -> Build<Receiver> {
		let mut base = ty;
		let mut depth = 0;
		while let ty::Ref(_, inner, _) = *base.kind() {
			depth += 1;
			base = inner;
		}
		let closure = if let ty::Closure(_, params) = *base.kind() {
			Some((
				params.as_closure().kind() == ty::ClosureKind::FnOnce,
				self.drop_id(base)?,
			))
		} else {
			None
		};
		Ok(Receiver { depth, closure })
	}

	pub fn clone_method(&mut self, element: ty::Ty<'tcx>) -> Option<Option<usize>> {
		if trivial_clone(self.tcx, element)? {
			return Some(None);
		}
		let method = self.tcx.lang_items().clone_fn()?;
		let args = self.tcx.mk_args(&[element.into()]);
		let source = ty::Ty::new_fn_def(self.tcx, method, ty::Binder::dummy(args));
		Some(Some(self.pointer(source).ok()?))
	}

	// Reified functions and Fn-trait receivers use exactly the same resolved
	// operation as a direct call. Only closure bodies also need an environment.
	pub fn pointer(&mut self, source: ty::Ty<'tcx>) -> Build<usize> {
		let call = match *source.kind() {
			ty::Closure(id, args) => {
				let target = Instance::new_raw(id, args);
				Call::Function(self.register(target))
			}
			ty::FnDef(..) => self.resolve(source, None)?,
			_ => return Err(format!("unsupported pointer target {source}")),
		};
		let receiver = self.receiver(source)?;
		self.targets.push((receiver, call));
		Ok(self.targets.len() - 1)
	}

	fn path(&self, body: &Body<'tcx>, place: Place<'tcx>) -> Build<Path> {
		let mut steps = Vec::new();
		for (base, proj) in place.iter_projections() {
			if matches!(proj, ProjectionElem::Field(..) | ProjectionElem::Downcast(..)) {
				let ty = base.ty(&body.local_decls, self.tcx).ty;
				if opaque(self.tcx, ty) {
					return Err(format!("opaque field of {ty}"));
				}
			}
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
				ProjectionElem::Downcast(_, variant) => Step::Variant(variant.into()),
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
				if opaque(tcx, p.ty(body, tcx).ty) {
					return Err("unsupported opaque discriminant".into());
				}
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
				Expr::Function(self.input(body, op)?, self.pointer(source)?)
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
			Rvalue::Cast(PointerCoercion(Coercion::Unsize, _), op, target)
				if target.is_box_global(tcx)
					&& target.boxed_ty().is_some_and(|ty| matches!(ty.kind(), ty::Dynamic(..)))
					&& op.ty(body, tcx).is_box_global(tcx)
					&& let Some(source) = op.ty(body, tcx).boxed_ty()
					&& source.is_closure() =>
			{
				Expr::Dynamic(self.input(body, op)?, self.pointer(source)?, self.drop_id(source)?)
			}
			// Pinned core inlines NonZero::get inside its comparison and hash impls.
			Rvalue::Cast(Transmute, op, target)
				if target.is_integral()
					&& nonzero(tcx, op.ty(body, tcx))
					&& let ty::Adt(_, args) = *op.ty(body, tcx).kind()
					&& args.type_at(0) == *target =>
			{
				Expr::Read(self.input(body, op)?)
			}
			Rvalue::Cast(kind @ (BoxDerefTransmute | Transmute), Operand::Copy(p) | Operand::Move(p), target)
				if target.is_raw_ptr() =>
			{
				// Drop elaboration extracts BoxRaw.0 before calling Box::drop on
				// a moved-out allocation. Ordinary derefs skip that extra field.
				let p = if *kind == Transmute {
					let Some((base, ProjectionElem::Field(f, _))) = p.as_ref().last_projection() else {
						return Err("unsupported transmute".into());
					};
					if f.as_usize() != 0 {
						return Err("unsupported transmute".into());
					}
					base.to_place(tcx)
				} else {
					*p
				};
				let Some((base, ProjectionElem::Field(field, _))) = p.as_ref().last_projection() else {
					return Err("unknown box pointer representation".into());
				};
				if field.as_usize() != 0 || !base.ty(&body.local_decls, tcx).ty.is_box_global(tcx) {
					return Err("unsupported box pointer".into());
				}
				Expr::BoxAddress(self.path(body, base.to_place(tcx))?)
			}
			Rvalue::Repeat(op, count) => {
				let input = self.input(body, op)?;
				match count.try_to_target_usize(tcx).ok_or("unknown array length")? {
					// A singleton repeat can move a non-Copy value, including a Box.
					1 => Expr::Aggregate(None, vec![input]),
					n => Expr::Repeat(input, n as usize),
				}
			}
			Rvalue::Aggregate(kind, ops) => {
				let variant = match **kind {
					mir::AggregateKind::Adt(id, v, args, _, None) => {
						let ty = ty::Ty::new_adt(tcx, tcx.adt_def(id), args);
						if is_string(tcx, ty)
							&& let [bytes] = ops.raw.as_slice()
						{
							return Ok(Expr::Read(self.input(body, bytes)?));
						}
						if opaque(tcx, ty) {
							return Err(format!("opaque aggregate {ty}"));
						}
						tcx.adt_def(id).is_enum().then_some(v.into())
					}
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
	) -> Build<Call> {
		let tcx = self.tcx;
		if let ty::FnPtr(_, header) = *func.ty(body, tcx).kind() {
			if !header.abi().is_rustic_abi() {
				return Err("foreign ABI call".into());
			}
			return Ok(Call::Indirect(self.input(body, func)?));
		}
		self.resolve(func.ty(body, tcx), Some((body, operands)))
	}

	fn resolve(&mut self, source: ty::Ty<'tcx>, site: Option<format::Site<'_, 'tcx>>) -> Build<Call> {
		let tcx = self.tcx;
		let ty::FnDef(id, signature) = *source.kind() else {
			return Err("indirect call".into());
		};
		let args = signature.no_bound_vars().ok_or("higher-ranked function")?;
		if !tcx.fn_sig(id).skip_binder().skip_binder().abi().is_rustic_abi() {
			return Err("foreign ABI call".into());
		}
		// A function pointer decoded by CTFE names the concrete impl. Recover
		// the trait method (including Self) that direct MIR calls name.
		let (id, args) = if let Some(imp) = tcx.trait_impl_of_assoc(id)
			&& let Some(item) = tcx.associated_item(id).trait_item_def_id()
		{
			let trait_ref = tcx.impl_trait_ref(imp).instantiate(tcx, args).skip_norm_wip();
			(item, args.rebase_onto(tcx, imp, trait_ref.args))
		} else {
			(id, args)
		};

		let call = if tcx.is_diagnostic_item(rustc_span::Symbol::intern("box_assume_init_into_vec_unsafe"), id) {
			Call::Literal
		} else if let Some(tr) = tcx.trait_of_assoc(id)
			&& tcx.is_fn_trait(tr)
		{
			let receiver = args.type_at(0);
			let base = receiver.peel_refs();
			if matches!(base.kind(), ty::Dynamic(..))
				|| (base.is_box_global(tcx) && base.boxed_ty().is_some_and(|ty| matches!(ty.kind(), ty::Dynamic(..))))
			{
				if Some(tr) == tcx.lang_items().fn_once_trait() {
					return Err("owned dynamic call".into());
				}
				return Ok(Call::Dynamic);
			}
			let target = if receiver.peel_refs().is_fn_ptr() {
				None
			} else {
				Some(self.pointer(receiver.peel_refs())?)
			};
			return Ok(Call::Invoke {
				receiver: self.receiver(receiver)?,
				target,
				owned: Some(tr) == tcx.lang_items().fn_once_trait(),
			});
		} else if let Some(op) = format::resolve(self, site, id, args)? {
			op
		} else if let Some(shim) = shim(self, id, args) {
			shim
		} else {
			let callee = Instance::try_resolve(tcx, TypingEnv::fully_monomorphized(), id, args)
				.ok()
				.flatten()
				.ok_or_else(|| format!("unresolved call {}", tcx.def_path_str(id)))?;
			Call::Function(self.register(callee))
		};
		Ok(call)
	}

	pub fn function(&mut self, body: &mut Body<'tcx>) -> Build<Function> {
		self.boxes = boxes(body)?;
		for decl in body.local_decls.iter() {
			self.span = decl.source_info.span;
			self.drop_id(decl.ty)?;
		}
		let mut code = Vec::new();
		let mut assignments = Vec::new();
		let mut ends = Vec::new();
		let mut offsets = Vec::new();
		for data in body.basic_blocks.iter() {
			offsets.push(code.len());
			for statement in &data.statements {
				self.span = statement.source_info.span;
				let op = match &statement.kind {
					S::Assign(pair) => {
						let dst = self.path(body, pair.0)?;
						let expr = self.expr(body, &pair.1)?;
						match &expr {
							Expr::Read(Input::Move(src)) if dst.steps.is_empty() && src.steps.is_empty() => {
								Instruction::Move(dst.local, src.local)
							}
							Expr::Borrow(src) if dst.steps.is_empty() && src.steps.is_empty() => {
								Instruction::Borrow(dst.local, src.local)
							}
							_ => {
								assignments.push((dst, expr));
								Instruction::Assign(assignments.len() - 1)
							}
						}
					}
					S::StorageLive(local) | S::StorageDead(local) => Instruction::Reset(local.as_usize()),
					S::Intrinsic(op) if let mir::NonDivergingIntrinsic::Assume(arg) = &**op => {
						Instruction::Assume(Box::new(self.input(body, arg)?))
					}
					S::FakeRead(_)
					| S::Nop
					| S::PlaceMention(_)
					| S::AscribeUserType(..)
					| S::ConstEvalCounter
					| S::BackwardIncompatibleDropHint { .. } => continue,
					other => return Err(format!("unsupported statement {other:?}")),
				};
				code.push(Op {
					span: self.location(self.span),
					kind: op,
				});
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
					cond,
					expected,
					target,
					msg,
					..
				} => {
					use mir::AssertKind::*;
					let assertion = match &**msg {
						BoundsCheck { len, index } => {
							Assertion::Bounds(self.input(body, len)?, self.input(body, index)?)
						}
						Overflow(op, ..) => Assertion::Message(
							match op {
								mir::BinOp::Add => "attempt to add with overflow",
								mir::BinOp::Sub => "attempt to subtract with overflow",
								mir::BinOp::Mul => "attempt to multiply with overflow",
								mir::BinOp::Div => "attempt to divide with overflow",
								mir::BinOp::Rem => "attempt to calculate the remainder with overflow",
								mir::BinOp::Shl => "attempt to shift left with overflow",
								mir::BinOp::Shr => "attempt to shift right with overflow",
								_ => return Err(format!("unsupported overflow {op:?}")),
							}
							.into(),
						),
						OverflowNeg(_) => Assertion::Message("attempt to negate with overflow".into()),
						DivisionByZero(_) => Assertion::Message("attempt to divide by zero".into()),
						RemainderByZero(_) => {
							Assertion::Message("attempt to calculate the remainder with a divisor of zero".into())
						}
						_ => return Err(format!("unsupported assertion {msg:?}")),
					};
					End::Assert(
						self.input(body, cond)?,
						*expected,
						target.as_usize(),
						Box::new(assertion),
					)
				}
				T::SwitchInt { discr, targets } => End::Switch(
					self.input(body, discr)?,
					targets.iter().map(|(n, b)| (n, b.as_usize())).collect(),
					targets.otherwise().as_usize(),
				),
				T::Drop { place, target, .. } => {
					let ty = place.ty(&*body, self.tcx).ty;
					End::Drop(self.path(body, *place)?, self.drop_id(ty)?, target.as_usize())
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
			ends.push(end);
			code.push(Op {
				span: self.location(self.span),
				kind: Instruction::End(ends.len() - 1, cleanup),
			});
		}
		// Every edge is a program counter, including the unwind edge.
		for op in &mut code {
			if let Instruction::End(_, Some(pc)) = &mut op.kind {
				*pc = offsets[*pc];
			}
		}
		for end in &mut ends {
			match end {
				End::Jump(pc) | End::Drop(_, _, pc) | End::Assert(_, _, pc, _) | End::Call(_, _, Some((_, pc))) => {
					*pc = offsets[*pc]
				}
				End::Switch(_, cases, otherwise) => {
					for (_, pc) in cases {
						*pc = offsets[*pc];
					}
					*otherwise = offsets[*otherwise];
				}
				_ => (),
			}
		}
		Ok(Function {
			locals: body.local_decls.len(),
			unit: body.return_ty().is_unit(),
			output: self.drop_id(body.return_ty())?,
			code,
			assignments,
			ends,
		})
	}

	pub fn drop_id(&mut self, ty: ty::Ty<'tcx>) -> Build<DropId> {
		let tcx = self.tcx;
		let env = TypingEnv::fully_monomorphized();
		if let Some(&id) = self.types.get(&ty) {
			return Ok(Some(id));
		}
		if !ty.needs_drop(tcx, env) {
			return Ok(None);
		}
		let index = self.drops.len();
		self.types.insert(ty, index);
		self.drops.push(DropPlan::default());
		let mut fields: Vec<Vec<ty::Ty<'tcx>>> = Vec::new();
		let mut item = None;
		let mut destructor = None;
		match *ty.kind() {
			ty::Tuple(types) => fields.push(types.iter().collect()),
			ty::Closure(_, args) => fields.push(args.as_closure().upvar_tys().iter().collect()),
			ty::Array(element, _) => item = Some(element),
			ty::Slice(t) => item = Some(t),
			ty::Adt(_, args) if let Some(kind) = map::family(tcx, ty) => {
				use map::Family::*;
				match kind {
					Map => fields.push(args.types().take(2).collect()),
					Set => fields.push(args.types().take(1).collect()),
					Entry | IntoIter => item = args.types().next(),
					Iter => (),
				}
			}
			ty::Adt(_, args) if let Some(kind) = shared::family(tcx, ty) => match kind {
				shared::Family::Guard | shared::Family::Borrow => (),
				shared::Family::Poison => fields.push(vec![args.type_at(0)]),
				_ => item = Some(args.type_at(0)),
			},
			ty::Adt(_, args) if hash::family(tcx, ty) == Some("HashTable") => item = Some(args.type_at(0)),
			ty::Adt(_, args) if iter::family(tcx, ty).is_some() => {
				item = Some(args.types().next().ok_or("missing iterator element")?)
			}
			ty::Adt(adt, args) if adt.is_box() => {
				let element = args.type_at(0);
				if matches!(element.kind(), ty::Dynamic(..)) && ty.is_box_global(tcx) {
				} else if element.is_slice() {
					item = Some(element);
				} else if !ty.is_box_global(tcx) || !element.is_sized(tcx, env) {
					return Err(format!("unsupported box {ty}"));
				} else {
					item = Some(element);
				}
			}
			ty::Adt(adt, args)
				if tcx.is_diagnostic_item(sym::Vec, adt.did())
					|| tcx.is_diagnostic_item(rustc_span::Symbol::intern("ArrayIntoIter"), adt.did()) =>
			{
				item = Some(args.type_at(0))
			}
			ty::Adt(_, _) if is_string(tcx, ty) || buffer::is_buffer(tcx, ty) => item = Some(tcx.types.u8),
			ty::Adt(adt, _) if format::utf8_error(tcx, adt) => (),
			ty::Adt(adt, args) if !adt.is_union() => {
				if let Some(dtor) = adt.destructor(tcx) {
					let target = Instance::new_raw(dtor.did, args);
					destructor = Some(self.register(target));
				}
				fields = adt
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
		let element = item.map(|t| self.drop_id(t)).transpose()?;
		let fields = fields
			.into_iter()
			.map(|v| v.into_iter().map(|t| self.drop_id(t)).collect::<Build<_>>())
			.collect::<Build<_>>()?;
		self.drops[index] = DropPlan {
			destructor,
			element,
			fields,
		};
		Ok(Some(index))
	}
}

// These types have dedicated Value variants instead of guest struct fields.
pub(super) fn opaque<'tcx>(tcx: TyCtxt<'tcx>, ty: ty::Ty<'tcx>) -> bool {
	let ty::Adt(adt, _) = *ty.kind() else { return false };
	let id = adt.did();
	adt.is_box()
		|| map::family(tcx, ty).is_some()
		|| iter::family(tcx, ty).is_some()
		|| shared::family(tcx, ty).is_some()
		|| hash::family(tcx, ty).is_some()
		|| is_string(tcx, ty)
		|| buffer::is_buffer(tcx, ty)
		|| tcx.is_diagnostic_item(sym::Vec, id)
		|| tcx.is_diagnostic_item(rustc_span::Symbol::intern("ArrayIntoIter"), id)
		|| atomic::integer(tcx, ty).is_some()
		|| format::utf8_error(tcx, adt)
		|| matches!(
			rustc_middle::ty::print::with_no_visible_paths!(tcx.def_path_str(id)).as_str(),
			"core::fmt::Formatter"
				| "core::fmt::Arguments"
				| "core::fmt::rt::Argument"
				| "core::slice::iter::Iter"
				| "core::slice::iter::IterMut"
		)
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
