//! Shared allocations and single-threaded lock guards stay inside the arena.
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Family {
	Mutex,
	Guard,
	Shared,
	Cell,
	RefCell,
	Borrow,
	Poison,
}

pub(super) fn family(tcx: TyCtxt<'_>, ty: ty::Ty<'_>) -> Option<Family> {
	let ty::Adt(adt, _) = *ty.kind() else { return None };
	let id = adt.did();
	Some(match (tcx.crate_name(id.krate).as_str(), tcx.item_name(id).as_str()) {
		("std", "Mutex") => Family::Mutex,
		("std", "MutexGuard") => Family::Guard,
		("std", "PoisonError") => Family::Poison,
		("alloc", "Arc" | "Rc") => Family::Shared,
		("core", "Cell") => Family::Cell,
		("core", "RefCell") => Family::RefCell,
		("core", "Ref" | "RefMut") if tcx.def_path_str(id).contains("cell::") => Family::Borrow,
		_ => return None,
	})
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) enum Op {
	Default(usize, bool),
	New,
	Clone,
	Deref,
	Lock,
	GetMut,
	Guard,
	Inner,
	CellGet,
	CellNew,
	CellReplace,
	CellMut,
	RefCell,
	Borrow { mutable: bool, fallible: bool },
	Borrowed,
	RefInner,
	RefGetMut,
	CellSet(DropId),
	Poisoned,
	ClearPoison,
	Mutex,
}

pub(super) fn resolve<'tcx>(
	lower: &mut Lower<'tcx>,
	id: rustc_span::def_id::DefId,
	args: ty::GenericArgs<'tcx>,
) -> Option<Call> {
	let tcx = lower.tcx;
	let ty = if let Some(imp) = tcx.inherent_impl_of_assoc(id) {
		tcx.type_of(imp).instantiate_identity().skip_norm_wip()
	} else {
		let tr = tcx.trait_of_assoc(id)?;
		if tcx.crate_name(tr.krate).as_str() != "core" {
			return None;
		}
		args.types().next()?
	};
	use Family::*;
	let op = match (family(tcx, ty)?, tcx.item_name(id).as_str()) {
		(k @ (Shared | Cell), "default") => {
			let ty::Adt(_, params) = *ty.kind() else { return None };
			Op::Default(
				lower
					.method(tcx.trait_of_assoc(id)?, "default", &[params.type_at(0)])?
					.0,
				k == Shared,
			)
		}
		(Shared, "new") => Op::New,
		(Shared, "clone") => Op::Clone,
		(Shared, "deref") => Op::Deref,
		(Cell, "new") => Op::CellNew,
		(Cell, "get_mut") => Op::CellMut,
		(Cell, "into_inner") => Op::Inner,
		(Cell, "get") => Op::CellGet,
		(RefCell, "new") => Op::RefCell,
		(RefCell, "borrow" | "borrow_mut" | "try_borrow" | "try_borrow_mut") => {
			let name = tcx.item_name(id);
			Op::Borrow {
				mutable: name.as_str().ends_with("_mut"),
				fallible: name.as_str().starts_with("try_"),
			}
		}
		(RefCell, "get_mut") => Op::RefGetMut,
		(RefCell, "into_inner") => Op::RefInner,
		(Borrow, "deref" | "deref_mut") => Op::Borrowed,
		(Cell, "replace") => Op::CellReplace,
		(Cell, "set") => Op::CellSet(lower.drop_id(args.type_at(0)).ok()?),
		(Mutex, "new") => Op::Mutex,
		(Mutex, "get_mut") => Op::GetMut,
		(Mutex, "lock") => Op::Lock,
		(Mutex, "is_poisoned") => Op::Poisoned,
		(Mutex, "clear_poison") => Op::ClearPoison,
		(Guard, "deref" | "deref_mut") => Op::Guard,
		(Poison, "into_inner") => Op::Inner,
		_ => return None,
	};
	Some(Call::Shared(op))
}

#[derive(Clone, Debug)]
pub(super) struct Lock {
	pub field: Address,
	pub held: bool,
	pub poisoned: bool,
}

impl Program {
	pub(super) fn shared(&mut self, op: Op, args: Vec<Value>) -> Result<Value> {
		let mut args = args.into_iter();
		if let Op::Default(method, shared) = op {
			let inner = self.call_target(method, vec![])?;
			return Ok(if shared {
				Value::Shared(std::rc::Rc::new(self.arena.alloc(Some(inner))))
			} else {
				self.fields(vec![inner])
			});
		}
		let value = args.next().ok_or(Failure::InvalidMir)?;
		match op {
			Op::CellNew => return Ok(self.fields(vec![value])),
			Op::New => return Ok(Value::Shared(std::rc::Rc::new(self.arena.alloc(Some(value))))),
			Op::RefCell => return Ok(Value::RefCell(self.arena.alloc(Some(value)), 0)),
			Op::RefInner => {
				let Value::RefCell(field, _) = value else {
					return Err(Failure::InvalidMir);
				};
				return Ok(self.arena.end(field)?.ok_or(Trap::UseAfterMove)?);
			}
			Op::Mutex => {
				return Ok(Value::Mutex(Lock {
					field: self.arena.alloc(Some(value)),
					held: false,
					poisoned: false,
				}));
			}
			Op::Inner => {
				let Value::Fields(fields) = value else {
					return Err(Failure::InvalidMir);
				};
				return Ok(self.arena.end(fields[0])?.ok_or(Trap::UseAfterMove)?);
			}
			_ => (),
		}
		let Value::Ref(at) = value else {
			return Err(Failure::InvalidMir);
		};
		Ok(match op {
			Op::Clone => self.arena.read(at)?.clone(),
			Op::Deref => {
				let Value::Shared(addr) = self.arena.read(at)? else {
					return Err(Failure::InvalidMir);
				};
				Value::Ref(**addr)
			}
			Op::CellGet | Op::CellMut | Op::CellSet(_) | Op::CellReplace => {
				let Value::Fields(fields) = self.arena.read(at)? else {
					return Err(Failure::InvalidMir);
				};
				let at = fields[0];
				match op {
					Op::CellGet => self.copy(at)?,
					Op::CellMut => Value::Ref(at),
					Op::CellSet(drop) => {
						let old = self.arena.replace(at, args.next())?;
						let field = self.arena.alloc(old);
						self.drop_slot(field, drop)?;
						Value::Fields(vec![])
					}
					_ => self.arena.replace(at, args.next())?.ok_or(Trap::UseAfterMove)?,
				}
			}
			Op::Borrowed | Op::RefGetMut => {
				let owner = if matches!(op, Op::Borrowed) {
					let Value::Borrow(owner, _) = self.arena.read(at)? else {
						return Err(Failure::InvalidMir);
					};
					*owner
				} else {
					at
				};
				let Value::RefCell(field, _) = self.arena.read(owner)? else {
					return Err(Failure::InvalidMir);
				};
				Value::Ref(*field)
			}
			Op::Borrow { mutable, fallible } => {
				let Value::RefCell(field, count) = self.arena.read(at)? else {
					return Err(Failure::InvalidMir);
				};
				let conflict = *count < 0 || (mutable && *count != 0);
				let value = if conflict {
					if !fallible {
						self.panic_message = Some(
							if mutable {
								"RefCell already borrowed"
							} else {
								"RefCell already mutably borrowed"
							}
							.into(),
						);
						return Err(Failure::Panic);
					}
					Value::Fields(vec![])
				} else {
					let delta = if mutable { -1 } else { 1 };
					self.arena.replace(
						at,
						Some(Value::RefCell(
							*field,
							count.checked_add(delta).ok_or(Trap::InvalidAssumption)?,
						)),
					)?;
					Value::Borrow(at, delta)
				};
				if fallible {
					Value::Enum(VariantIdx(conflict as usize), vec![self.arena.alloc(Some(value))])
				} else {
					value
				}
			}
			Op::Guard => {
				let Value::Guard(owner, _) = self.arena.read(at)? else {
					return Err(Failure::InvalidMir);
				};
				let Value::Mutex(lock) = self.arena.read(*owner)? else {
					return Err(Failure::InvalidMir);
				};
				Value::Ref(lock.field)
			}
			Op::GetMut | Op::Lock | Op::Poisoned | Op::ClearPoison => {
				let Value::Mutex(mut lock) = self.arena.take(at)? else {
					return Err(Failure::InvalidMir);
				};
				let result = match op {
					Op::Poisoned => Value::Bits(lock.poisoned.into()),
					Op::ClearPoison => {
						lock.poisoned = false;
						Value::Fields(vec![])
					}
					_ => {
						if lock.held {
							return Err(Trap::InvalidAssumption.into());
						}
						let value = if matches!(op, Op::Lock) {
							lock.held = true;
							Value::Guard(at, self.unwinding != 0)
						} else {
							Value::Ref(lock.field)
						};
						let value = if lock.poisoned { self.fields(vec![value]) } else { value };
						Value::Enum(VariantIdx(lock.poisoned as usize), vec![self.arena.alloc(Some(value))])
					}
				};
				self.arena.store(at, Value::Mutex(lock))?;
				result
			}
			_ => return Err(Failure::InvalidMir),
		})
	}
}
