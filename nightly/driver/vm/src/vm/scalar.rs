//! Select scalar semantics at lowering time. Float operations run at the source precision.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Int {
	pub width: u32,
	pub signed: bool,
}

impl Int {
	pub fn new<'tcx>(tcx: TyCtxt<'tcx>, ty: ty::Ty<'tcx>) -> Option<Self> {
		if !(ty.is_integral() || ty.is_bool() || ty.is_char()) {
			return None;
		}
		let width = if ty.is_bool() {
			1
		} else {
			tcx.layout_of(TypingEnv::fully_monomorphized().as_query_input(ty))
				.ok()?
				.size
				.bits() as u32
		};
		Some(Self {
			width,
			signed: ty.is_signed(),
		})
	}

	pub fn extend(self, n: u128) -> i128 {
		((n << (128 - self.width)) as i128) >> (128 - self.width)
	}

	pub fn truncate(self, n: u128) -> u128 {
		n & mask(self.width)
	}
}

#[derive(Clone, Copy)]
pub(super) enum Number {
	Int(Int),
	F32,
	F64,
}

impl Number {
	pub fn new<'tcx>(tcx: TyCtxt<'tcx>, ty: ty::Ty<'tcx>) -> Option<Self> {
		Some(match ty.kind() {
			ty::Float(ty::FloatTy::F32) => Self::F32,
			ty::Float(ty::FloatTy::F64) => Self::F64,
			_ => Self::Int(Int::new(tcx, ty)?),
		})
	}

	pub fn cast(self, dst: Self, bits: u128) -> u128 {
		macro_rules! float {
			($value:expr) => {{
				let f = $value;
				match dst {
					Self::F32 => (f as f32).to_bits().into(),
					Self::F64 => (f as f64).to_bits().into(),
					Self::Int(int) if int.signed => {
						let max = (mask(int.width) >> 1) as i128;
						int.truncate((f as i128).clamp(!max, max) as u128)
					}
					Self::Int(int) => (f as u128).min(mask(int.width)),
				}
			}};
		}
		match self {
			Self::F32 => float!(f32::from_bits(bits as u32)),
			Self::F64 => float!(f64::from_bits(bits as u64)),
			Self::Int(int) => match dst {
				Self::F32 if int.signed => (int.extend(bits) as f32).to_bits().into(),
				Self::F64 if int.signed => (int.extend(bits) as f64).to_bits().into(),
				Self::F32 => (bits as f32).to_bits().into(),
				Self::F64 => (bits as f64).to_bits().into(),
				Self::Int(target) => target.truncate(if int.signed { int.extend(bits) as u128 } else { bits }),
			},
		}
	}

	pub fn negate(self, n: u128) -> u128 {
		match self {
			Self::Int(int) => int.truncate(n.wrapping_neg()),
			Self::F32 => n ^ (1 << 31),
			Self::F64 => n ^ (1 << 63),
		}
	}
}

pub(super) enum Binary {
	Float(fn(u128, u128) -> u128),
	Integer(Int, Integer),
}

pub(super) enum Integer {
	Eq,
	Ne,
	Lt,
	Le,
	Gt,
	Ge,
	Cmp,
	BitAnd,
	BitOr,
	BitXor,
	Shl,
	Shr,
	Add,
	Sub,
	Mul,
	Div,
	Rem,
	AddWithOverflow,
	SubWithOverflow,
	MulWithOverflow,
}

impl Binary {
	pub fn new(ty: Number, op: mir::BinOp) -> Option<Self> {
		use mir::BinOp::*;
		macro_rules! float {
			($t:ty, $e:expr) => {
				Self::Float(|a, b| ($e)(<$t>::from_bits(a as _), <$t>::from_bits(b as _)))
			};
		}
		macro_rules! operation {
			($t:ty) => {
				match op {
					Eq => float!($t, |a, b| u128::from(a == b)),
					Ne => float!($t, |a, b| u128::from(a != b)),
					Lt => float!($t, |a, b| u128::from(a < b)),
					Le => float!($t, |a, b| u128::from(a <= b)),
					Gt => float!($t, |a, b| u128::from(a > b)),
					Ge => float!($t, |a, b| u128::from(a >= b)),
					Add => float!($t, |a: $t, b: $t| (a + b).to_bits().into()),
					Sub => float!($t, |a: $t, b: $t| (a - b).to_bits().into()),
					Mul => float!($t, |a: $t, b: $t| (a * b).to_bits().into()),
					Div => float!($t, |a: $t, b: $t| (a / b).to_bits().into()),
					Rem => float!($t, |a: $t, b: $t| (a % b).to_bits().into()),
					_ => return None,
				}
			};
		}
		Some(match ty {
			Number::F32 => operation!(f32),
			Number::F64 => operation!(f64),
			Number::Int(int) => Self::Integer(
				int,
				match op {
					Eq => Integer::Eq,
					Ne => Integer::Ne,
					Lt => Integer::Lt,
					Le => Integer::Le,
					Gt => Integer::Gt,
					Ge => Integer::Ge,
					Cmp => Integer::Cmp,
					BitAnd => Integer::BitAnd,
					BitOr => Integer::BitOr,
					BitXor => Integer::BitXor,
					Shl | ShlUnchecked => Integer::Shl,
					Shr | ShrUnchecked => Integer::Shr,
					Add | AddUnchecked => Integer::Add,
					Sub | SubUnchecked => Integer::Sub,
					Mul | MulUnchecked => Integer::Mul,
					Div => Integer::Div,
					Rem => Integer::Rem,
					AddWithOverflow => Integer::AddWithOverflow,
					SubWithOverflow => Integer::SubWithOverflow,
					MulWithOverflow => Integer::MulWithOverflow,
					_ => return None,
				},
			),
		})
	}
	pub fn eval(&self, vm: &mut Machine<'_>, a: u128, b: u128) -> Result<Value> {
		let (int, op) = match self {
			Self::Float(f) => return Ok(Value::Bits(f(a, b))),
			Self::Integer(int, op) => (*int, op),
		};
		use Integer::*;
		let width = int.width;
		let signed = int.signed;
		let mask = mask(width);
		let extend = |n| int.extend(n);
		let (x, y) = (extend(a), extend(b));
		let order = if signed { x.cmp(&y) } else { a.cmp(&b) };
		let shift = (b % u128::from(width)) as u32;
		let value = match op {
			Eq => (a == b) as u128,
			Ne => (a != b) as u128,
			Lt => order.is_lt() as u128,
			Le => order.is_le() as u128,
			Gt => order.is_gt() as u128,
			Ge => order.is_ge() as u128,
			BitAnd => a & b,
			BitOr => a | b,
			BitXor => a ^ b,
			Shl => a << shift,
			Shr if signed => (x >> shift) as u128,
			Shr => a >> shift,
			Add => a.wrapping_add(b),
			Sub => a.wrapping_sub(b),
			Mul => a.wrapping_mul(b),
			Div if signed => x.checked_div(y).ok_or(Failure::Panic)? as u128,
			Rem if signed => x.checked_rem(y).ok_or(Failure::Panic)? as u128,
			Div => a.checked_div(b).ok_or(Failure::Panic)?,
			Rem => a.checked_rem(b).ok_or(Failure::Panic)?,
			AddWithOverflow | SubWithOverflow | MulWithOverflow => {
				let (n, overflow) = if signed {
					let (n, overflow) = match op {
						AddWithOverflow => x.overflowing_add(y),
						SubWithOverflow => x.overflowing_sub(y),
						_ => x.overflowing_mul(y),
					};
					(n as u128, overflow || extend(n as u128) != n)
				} else {
					let (n, overflow) = match op {
						AddWithOverflow => a.overflowing_add(b),
						SubWithOverflow => a.overflowing_sub(b),
						_ => a.overflowing_mul(b),
					};
					(n, overflow || n > mask)
				};
				return Ok(vm.fields(vec![Value::Bits(n & mask), Value::Bits(overflow.into())]));
			}
			Cmp => return Ok(Value::Enum(VariantIdx::from_usize((order as i8 + 1) as usize), vec![])),
		};
		Ok(Value::Bits(value & mask))
	}
}
