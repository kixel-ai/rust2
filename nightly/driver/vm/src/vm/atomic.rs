//! A single guest thread observes each operation in program order. Orderings still
//! have the usual validity checks, including the failure ordering of a CAS.
use super::*;
use scalar::Int;

pub(super) fn integer<'tcx>(tcx: TyCtxt<'tcx>, ty: ty::Ty<'tcx>) -> Option<Int> {
	let ty::Adt(adt, args) = *ty.kind() else { return None };
	if !tcx.is_diagnostic_item(rustc_span::Symbol::intern("Atomic"), adt.did()) {
		return None;
	}
	Int::new(tcx, args.type_at(0))
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) enum Op {
	Load,
	Store,
	Swap,
	Compare,
	Add,
	Sub,
	And,
	Nand,
	Or,
	Xor,
	Max,
	Min,
	Not,
	GetMut,
	Fence,
}

impl Op {
	pub fn resolve(ty: Int, name: &str) -> Option<Call> {
		Some(Call::Atomic(
			ty,
			match name {
				"new" | "into_inner" => return Some(Call::Identity),
				"get_mut" => Self::GetMut,
				"load" => Self::Load,
				"store" => Self::Store,
				"swap" => Self::Swap,
				"compare_exchange" | "compare_exchange_weak" => Self::Compare,
				"fetch_add" => Self::Add,
				"fetch_sub" => Self::Sub,
				"fetch_and" => Self::And,
				"fetch_nand" => Self::Nand,
				"fetch_or" => Self::Or,
				"fetch_xor" => Self::Xor,
				"fetch_not" => Self::Not,
				"fetch_max" => Self::Max,
				"fetch_min" => Self::Min,
				_ => return None,
			},
		))
	}
}

impl Program {
	pub(super) fn atomic(&mut self, int: Int, op: Op, args: &[Value]) -> Result<Value> {
		let Some(Value::Enum(order, _)) = args.last() else {
			if matches!(op, Op::GetMut) {
				return Ok(args[0].clone());
			}
			return Err(Failure::InvalidMir);
		};
		use std::sync::atomic::Ordering::*;
		let order = order.as_usize();
		match op {
			Op::Load if order == Release as usize => return self.panic("there is no such thing as a release load"),
			Op::Load if order == AcqRel as usize => {
				return self.panic("there is no such thing as an acquire-release load");
			}
			Op::Compare if order == Release as usize => {
				return self.panic("there is no such thing as a release failure ordering");
			}
			Op::Compare if order == AcqRel as usize => {
				return self.panic("there is no such thing as an acquire-release failure ordering");
			}
			Op::Store if order == Acquire as usize => return self.panic("there is no such thing as an acquire store"),
			Op::Store if order == AcqRel as usize => {
				return self.panic("there is no such thing as an acquire-release store");
			}
			Op::Fence if order == Relaxed as usize => return self.panic("there is no such thing as a relaxed fence"),
			Op::Fence => return Ok(Value::Fields(vec![])),
			_ => (),
		}
		let Value::Ref(at) = args[0] else {
			return Err(Failure::InvalidMir);
		};
		let old = self.arena.read(at)?.clone().bits()?;
		if matches!(op, Op::Load) {
			return Ok(Value::Bits(old));
		}
		let arg = || args[1].clone().bits();
		let new = match op {
			Op::Swap | Op::Store => arg()?,
			Op::Compare => {
				let ok = old == arg()?;
				if ok {
					self.arena.store(at, args[2].clone())?
				}
				return Ok(Value::Enum(
					VariantIdx::from_usize(usize::from(!ok)),
					vec![self.arena.alloc(Some(Value::Bits(old)))],
				));
			}
			Op::Add => old.wrapping_add(arg()?),
			Op::Sub => old.wrapping_sub(arg()?),
			Op::And => old & arg()?,
			Op::Nand => !(old & arg()?),
			Op::Or => old | arg()?,
			Op::Xor => old ^ arg()?,
			Op::Not => !old,
			Op::Max if int.signed => int.extend(old).max(int.extend(arg()?)) as u128,
			Op::Min if int.signed => int.extend(old).min(int.extend(arg()?)) as u128,
			Op::Max => old.max(arg()?),
			Op::Min => old.min(arg()?),
			_ => return Err(Failure::InvalidMir),
		};
		self.arena.store(at, Value::Bits(int.truncate(new)))?;
		Ok(if matches!(op, Op::Store) {
			Value::Fields(vec![])
		} else {
			Value::Bits(old)
		})
	}
}
