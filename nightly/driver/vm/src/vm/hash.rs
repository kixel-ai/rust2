//! Native hashing and bucket selection. Guest callbacks still run validated code.
use super::*;
use siphasher::sip128::{Hasher128, SipHasher13};
use std::hash::{DefaultHasher, Hasher};

#[derive(Clone, Debug)]
pub(super) enum State {
	Default(DefaultHasher),
	Sip(SipHasher13),
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) enum Op {
	Start(bool),
	Finish(bool),
	Write(Option<usize>),
	WriteStr,
	Table,
	Lookup {
		eq: Option<usize>,
		rehash: Option<Option<usize>>,
	},
	Insert,
}

pub(super) fn family(tcx: TyCtxt<'_>, ty: ty::Ty<'_>) -> Option<&'static str> {
	let ty::Adt(adt, _) = *ty.kind() else { return None };
	let id = adt.did();
	match (tcx.crate_name(id.krate).as_str(), tcx.item_name(id).as_str()) {
		("std" | "hashbrown", "DefaultHasher") => Some("DefaultHasher"),
		("siphasher", "SipHasher13") if tcx.def_path_str(id).contains("sip128") => Some("SipHasher13"),
		("hashbrown", "HashTable") => Some("HashTable"),
		("hashbrown", "VacantEntry") if tcx.def_path_str(id).contains("hash_table") => Some("VacantEntry"),
		_ => None,
	}
}

pub(super) fn resolve<'tcx>(
	lower: &mut Lower<'tcx>,
	id: rustc_span::def_id::DefId,
	args: ty::GenericArgs<'tcx>,
) -> Option<Call> {
	let tcx = lower.tcx;
	let name = tcx.item_name(id);
	let owner = if let Some(imp) = tcx.inherent_impl_of_assoc(id) {
		tcx.type_of(imp).instantiate_identity().skip_norm_wip()
	} else {
		let tr = tcx.trait_of_assoc(id)?;
		if !matches!(tcx.item_name(tr).as_str(), "Hasher" | "Hasher128" | "Default") {
			return None;
		}
		args.types().next()?
	};
	let kind = family(tcx, owner)?;
	Some(Call::Hash(match (kind, name.as_str()) {
		("HashTable", "new") => Op::Table,
		("HashTable", "entry" | "find") => {
			let mut types = args.types().skip(2);
			let mut callback = || {
				let f = types.next()?;
				if f.needs_drop(tcx, TypingEnv::fully_monomorphized()) {
					return None;
				}
				if f.is_fn_ptr() {
					Some(None)
				} else {
					Some(Some(lower.pointer(f).ok()?))
				}
			};
			let eq = callback()?;
			let rehash = if name.as_str() == "entry" {
				Some(callback()?)
			} else {
				None
			};
			Op::Lookup { eq, rehash }
		}
		("VacantEntry", "insert") => Op::Insert,
		("DefaultHasher" | "SipHasher13", "new" | "default") => Op::Start(kind == "SipHasher13"),
		("DefaultHasher" | "SipHasher13", "finish" | "finish128") => Op::Finish(name.as_str() == "finish128"),
		("DefaultHasher" | "SipHasher13", "write_str") => Op::WriteStr,
		("DefaultHasher" | "SipHasher13", "write") => Op::Write(None),
		("DefaultHasher" | "SipHasher13", s) => Op::Write(Some(match s {
			"write_usize" | "write_isize" | "write_length_prefix" => std::mem::size_of::<usize>(),
			"write_u8" | "write_i8" => 1,
			"write_u16" | "write_i16" => 2,
			"write_u32" | "write_i32" => 4,
			"write_u64" | "write_i64" => 8,
			"write_u128" | "write_i128" => 16,
			_ => return None,
		})),
		_ => return None,
	}))
}

impl Program {
	fn predicate(&mut self, target: Option<usize>, env: Address, field: Address) -> Result<u128> {
		let value = if let Some(index) = target {
			self.invoke(
				self.targets[index].0,
				Some(index),
				false,
				Value::Ref(env),
				vec![Value::Ref(field)],
			)?
		} else {
			self.indirect(self.arena.read(env)?.clone(), vec![Value::Ref(field)])?
		};
		value.bits()
	}

	pub(super) fn hash_op(&mut self, op: Op, args: Vec<Value>) -> Result<Value> {
		let mut args = args.into_iter();
		match op {
			Op::Start(sip) => {
				return Ok(Value::Hasher(Box::new(if sip {
					State::Sip(SipHasher13::new())
				} else {
					State::Default(DefaultHasher::new())
				})));
			}
			Op::Table => return Ok(Value::Table(Box::default())),
			Op::Insert => {
				let Some(Value::Vacant(container, hash)) = args.next() else {
					return Err(Failure::InvalidMir);
				};
				let at = self.arena.owner(container)?;
				let Value::Table(mut table) = self.arena.take(at)? else {
					return Err(Failure::InvalidMir);
				};
				let field = self.arena.alloc(args.next());
				// entry reserved the position before returning the vacant handle.
				if table.len() == table.capacity() {
					return Err(Trap::StaleSlice.into());
				}
				table.insert_unique(hash, field, |_| unreachable!());
				self.arena.store(at, Value::Table(table))?;
				return Ok(Value::Ref(field));
			}
			_ => (),
		}
		let Some(Value::Ref(at)) = args.next() else {
			return Err(Failure::InvalidMir);
		};
		match op {
			Op::WriteStr => {
				let text = String::from_utf8(self.bytes(&args.next().ok_or(Failure::InvalidMir)?)?)
					.map_err(|_| Failure::InvalidMir)?;
				let Value::Hasher(mut hash) = self.arena.take(at)? else {
					return Err(Failure::InvalidMir);
				};
				match hash.as_mut() {
					State::Default(h) => std::hash::Hash::hash(&text, h),
					State::Sip(h) => std::hash::Hash::hash(&text, h),
				}
				self.arena.store(at, Value::Hasher(hash))?;
				Ok(Value::Fields(vec![]))
			}
			Op::Write(width) => {
				let arg = args.next().ok_or(Failure::InvalidMir)?;
				let mut state = self.arena.take(at)?;
				let Value::Hasher(ref mut hash) = state else {
					return Err(Failure::InvalidMir);
				};
				let h: &mut dyn Hasher = match hash.as_mut() {
					State::Default(h) => h,
					State::Sip(h) => h,
				};
				if let Some(width) = width {
					let n = arg.bits()?;
					match width {
						1 => h.write_u8(n as u8),
						2 => h.write_u16(n as u16),
						4 => h.write_u32(n as u32),
						8 => h.write_u64(n as u64),
						16 => h.write_u128(n),
						_ => return Err(Failure::InvalidMir),
					}
				} else {
					h.write(&self.bytes(&arg)?)
				}
				self.arena.store(at, state)?;
				Ok(Value::Fields(vec![]))
			}
			Op::Finish(wide) => {
				let Value::Hasher(hash) = self.arena.read(at)? else {
					return Err(Failure::InvalidMir);
				};
				Ok(match hash.as_ref() {
					State::Default(h) => Value::Bits(h.finish().into()),
					State::Sip(h) if wide => {
						let hash = h.finish128();
						self.fields(vec![Value::Bits(hash.h1.into()), Value::Bits(hash.h2.into())])
					}
					State::Sip(h) => Value::Bits(h.finish().into()),
				})
			}
			Op::Lookup { eq, rehash } => {
				let hash = args.next().ok_or(Failure::InvalidMir)?.bits()? as u64;
				let pred = self.arena.alloc(args.next());
				let Some(rehash) = rehash else {
					let Value::Table(table) = self.arena.read(at)? else {
						return Err(Failure::InvalidMir);
					};
					// The shared predicate can itself read this table.
					let candidates: Vec<_> = table.iter_hash(hash).copied().collect();
					let mut found = None;
					for field in candidates {
						if self.predicate(eq, pred, field)? != 0 {
							found = Some(Value::Ref(field));
							break;
						}
					}
					self.arena.release(pred)?;
					return Ok(self.option(found));
				};
				let Value::Table(mut table) = self.arena.take(at)? else {
					return Err(Failure::InvalidMir);
				};
				// Only a growth can invoke the guest rehasher. Roll back
				// that growth if a callback fails midway through it.
				let backup = (table.len() == table.capacity()).then(|| table.clone());
				let vm = std::cell::RefCell::new((self, None));
				let apply = |target, env, field| {
					let mut ctx = vm.borrow_mut();
					if ctx.1.is_some() {
						return 0;
					}
					match ctx.0.predicate(target, env, field) {
						Ok(n) => n,
						Err(e) => {
							ctx.1 = Some(e);
							0
						}
					}
				};
				let matches = |&field: &Address| apply(eq, pred, field) != 0;
				let result = {
					let hasher = vm.borrow_mut().0.arena.alloc(args.next());
					let entry = table.entry(hash, matches, |&field| apply(rehash, hasher, field) as u64);
					let occupied = match entry {
						hashbrown::hash_table::Entry::Occupied(e) => Some(*e.get()),
						hashbrown::hash_table::Entry::Vacant(_) => None,
					};
					let mut ctx = vm.borrow_mut();
					ctx.0.arena.release(hasher)?;
					occupied
				};
				let (vm, error) = vm.into_inner();
				if error.is_some()
					&& let Some(original) = backup
				{
					table = original;
				}
				vm.arena.store(at, Value::Table(table))?;
				vm.arena.release(pred)?;
				if let Some(e) = error {
					return Err(e);
				}
				let (variant, handle) = match result {
					Some(addr) => (0, Value::Ref(addr)),
					None => (1, Value::Vacant(vm.arena.container(at)?, hash)),
				};
				Ok(Value::Enum(VariantIdx(variant), vec![vm.arena.alloc(Some(handle))]))
			}
			_ => Err(Failure::InvalidMir),
		}
	}
}
