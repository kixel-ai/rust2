//! The only executable representation. No rustc bodies survive graph construction.
use super::*;
use scalar::{Binary, Int, Number};

#[derive(Serialize, Deserialize)]
pub(super) struct Function {
	pub locals: usize,
	pub unit: bool,
	pub output: DropId,
	pub code: Vec<Op>,
	pub assignments: Vec<(Path, Expr)>,
	pub ends: Vec<End>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Op {
	pub span: usize,
	pub kind: Instruction,
}

#[derive(Serialize, Deserialize)]
pub(super) enum Instruction {
	Move(usize, usize),
	Borrow(usize, usize),
	Assign(usize),
	Reset(usize),
	Assume(Box<Input>),
	End(usize, Option<usize>),
}

#[derive(Serialize, Deserialize)]
pub(super) enum Assertion {
	Bounds(Input, Input),
	Message(String),
}

#[derive(Serialize, Deserialize)]
pub(super) enum End {
	Jump(usize),
	Switch(Input, Vec<(u128, usize)>, usize),
	Assert(Input, bool, usize, Box<Assertion>),
	Drop(Path, DropId, usize),
	Call(Call, Vec<Input>, Option<(Path, usize)>),
	Return,
	Abort,
}

#[derive(Serialize, Deserialize, Clone)]
pub(super) struct Path {
	pub local: usize,
	pub steps: Vec<Step>,
}

#[derive(Serialize, Deserialize, Clone, Copy)]
pub(super) enum Step {
	Deref,
	Field(usize),
	Variant(VariantIdx),
	Index(usize),
	Constant(usize, bool),
	Subslice(usize, usize, bool),
}

#[derive(Serialize, Deserialize, Clone)]
pub(super) enum Input {
	Copy(Path),
	Move(Path),
	Constant(Address),
}

#[derive(Serialize, Deserialize)]
pub(super) enum Expr {
	Read(Input),
	Borrow(Path),
	BoxAddress(Path),
	Tag(Path, Vec<u128>),
	Function(Input, usize),
	Cast(Input, Number, Number),
	Unsize(Input),
	Dynamic(Input, usize, DropId),
	Repeat(Input, usize),
	Aggregate(Option<VariantIdx>, Vec<Input>),
	Binary(Binary, Input, Input),
	Not(Int, Input),
	Neg(Number, Input),
	Length(Input),
}

#[derive(Serialize, Deserialize, Clone, Copy)]
pub(super) enum Location {
	Slot(Address),
	View(Slice),
}

impl Program {
	pub(super) fn locate(&self, locals: &[Address], path: &Path) -> Result<Location> {
		use Location::*;
		let mut loc = Slot(locals[path.local]);
		for &step in &path.steps {
			let view = || match loc {
				View(s) => Ok(s),
				Slot(at) => self.view(&Value::Ref(at)),
			};
			loc = match step {
				Step::Deref => {
					let Slot(at) = loc else { return Err(Failure::InvalidMir) };
					match self.arena.read(at)? {
						Value::Ref(at) | Value::Boxed(at) => Slot(*at),
						Value::Slice(slice) => {
							self.arena.resolve(*slice)?;
							View(*slice)
						}
						_ => return Err(Failure::InvalidMir),
					}
				}
				Step::Variant(expected) => {
					let Slot(at) = loc else { return Err(Failure::InvalidMir) };
					if !matches!(self.arena.read(at)?,Value::Enum(actual,_) if *actual == expected) {
						return Err(Trap::UseAfterMove.into());
					}
					loc
				}
				Step::Field(i) => {
					let Slot(at) = loc else { return Err(Failure::InvalidMir) };
					let (Value::Fields(fields) | Value::Enum(_, fields)) = self.arena.read(at)? else {
						return Err(Failure::InvalidMir);
					};
					Slot(*fields.get(i).ok_or(Failure::InvalidMir)?)
				}
				Step::Index(_) | Step::Constant(..) => {
					let slice = view()?;
					let i = match step {
						Step::Index(local) => self.arena.read(locals[local])?.clone().bits()? as usize,
						Step::Constant(offset, true) => slice.len.checked_sub(offset).ok_or(Failure::Panic)?,
						Step::Constant(offset, false) => offset,
						_ => unreachable!(),
					};
					Slot(*self.elements(slice)?.get(i).ok_or(Failure::Panic)?)
				}
				Step::Subslice(start, to, from_end) => {
					let mut slice = view()?;
					let end = if from_end {
						slice.len.checked_sub(to).ok_or(Failure::Panic)?
					} else {
						to
					};
					if end > slice.len || start > end {
						return Err(Failure::Panic);
					}
					slice.start += start;
					slice.len = end - start;
					View(slice)
				}
			};
		}
		Ok(loc)
	}

	pub(super) fn scalar(&mut self, locals: &[Address], input: &Input) -> Result<u128> {
		let at = match input {
			Input::Constant(at) => *at,
			Input::Copy(p) | Input::Move(p) if p.steps.is_empty() => locals[p.local],
			_ => return self.operand(locals, input)?.bits(),
		};
		if matches!(input, Input::Move(_)) {
			return self.arena.take(at)?.bits();
		}
		match self.arena.read(at)? {
			Value::Bits(n) => Ok(*n),
			_ => Err(Failure::InvalidMir),
		}
	}

	pub(super) fn operand(&mut self, locals: &[Address], op: &Input) -> Result<Value> {
		let path = match op {
			Input::Constant(at) => return self.copy(*at),
			Input::Copy(path) | Input::Move(path) => path,
		};
		let take = matches!(op, Input::Move(_));
		if path.steps.is_empty() {
			let at = locals[path.local];
			return if take { Ok(self.arena.take(at)?) } else { self.copy(at) };
		}
		let read = |vm: &mut Self, at| if take { Ok(vm.arena.take(at)?) } else { vm.copy(at) };
		match self.locate(locals, path)? {
			Location::Slot(at) => read(self, at),
			Location::View(slice) => {
				let fields = self.elements(slice)?.to_vec();
				let values = fields.into_iter().map(|at| read(self, at)).collect::<Result<_>>()?;
				Ok(self.fields(values))
			}
		}
	}

	#[inline]
	pub(super) fn write(&mut self, locals: &[Address], path: &Path, value: Value) -> Result<()> {
		if path.steps.is_empty() {
			return self.arena.store(locals[path.local], value);
		}
		match self.locate(locals, path)? {
			Location::Slot(at) => self.arena.store(at, value),
			Location::View(slice) => {
				let Value::Fields(fields) = value else {
					return Err(Failure::InvalidMir);
				};
				let targets = self.elements(slice)?.to_vec();
				if targets.len() != fields.len() {
					return Err(Failure::InvalidMir);
				}
				for (at, src) in targets.into_iter().zip(fields) {
					let value = self.arena.end(src)?.ok_or(Trap::UseAfterMove)?;
					self.arena.store(at, value)?;
				}
				Ok(())
			}
		}
	}

	pub(super) fn rvalue(&mut self, locals: &[Address], rv: &Expr) -> Result<Value> {
		Ok(match rv {
			Expr::Read(input) => self.operand(locals, input)?,
			Expr::Borrow(p) => match self.locate(locals, p)? {
				Location::Slot(at) => Value::Ref(at),
				Location::View(s) => Value::Slice(s),
			},
			Expr::BoxAddress(p) => {
				let Location::Slot(at) = self.locate(locals, p)? else {
					return Err(Failure::InvalidMir);
				};
				let (Value::Boxed(inner) | Value::Ref(inner)) = self.arena.read(at)? else {
					return Err(Failure::InvalidMir);
				};
				Value::Ref(*inner)
			}
			Expr::Function(input, index) => {
				let source = self.operand(locals, input)?;
				self.arena.discard(source)?;
				Value::FnPtr(*index)
			}
			Expr::Tag(p, tags) => {
				let Location::Slot(at) = self.locate(locals, p)? else {
					return Err(Failure::InvalidMir);
				};
				let Value::Enum(variant, _) = self.arena.read(at)? else {
					return Err(Failure::InvalidMir);
				};
				Value::Bits(tags[variant.as_usize()])
			}
			Expr::Cast(input, src, dst) => Value::Bits(src.cast(*dst, self.scalar(locals, input)?)),
			Expr::Dynamic(input, target, drop) => {
				let Value::Boxed(address) = self.operand(locals, input)? else {
					return Err(Failure::InvalidMir);
				};
				Value::Boxed(self.arena.alloc(Some(Value::Dyn(*target, address, *drop))))
			}
			Expr::Unsize(input) => {
				let value = self.operand(locals, input)?;
				Value::Slice(self.view(&value)?)
			}
			Expr::Repeat(input, len) => {
				let value = self.operand(locals, input)?;
				let at = self.arena.alloc(Some(value));
				let values = (0..*len).map(|_| self.copy(at)).collect::<Result<_>>()?;
				self.arena.release(at)?;
				self.fields(values)
			}
			Expr::Aggregate(variant, inputs) => {
				let mut fields = Vec::with_capacity(inputs.len());
				for input in inputs {
					let value = self.operand(locals, input)?;
					fields.push(self.arena.alloc(Some(value)));
				}
				match variant {
					Some(index) => Value::Enum(*index, fields),
					None => Value::Fields(fields),
				}
			}
			Expr::Binary(op, a, b) => {
				let a = self.scalar(locals, a)?;
				let b = self.scalar(locals, b)?;
				op.eval(self, a, b)?
			}
			Expr::Neg(ty, input) => Value::Bits(ty.negate(self.scalar(locals, input)?)),
			Expr::Not(ty, input) => Value::Bits(ty.truncate(!self.scalar(locals, input)?)),
			Expr::Length(input) => {
				let v = self.operand(locals, input)?;
				Value::Bits(self.view(&v)?.len as u128)
			}
		})
	}
}
