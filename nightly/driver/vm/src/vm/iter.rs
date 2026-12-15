//! Drive the guest's Iterator::next, including closures and short-circuiting.
use super::*;

#[derive(Clone, Serialize, Deserialize)]
pub(super) enum Op {
	Collect {
		into: Option<usize>,
		next: usize,
		growth: Option<Growth>,
		drop: DropId,
		item: DropId,
		boxed: bool,
	},
	Remove(bool),
	HeapPush(usize),
	HeapPop(usize, DropId),
	Peek,
	Split,
	Front,
	Repeat(Option<usize>, DropId),
	Retain(usize, DropId),
	Size(bool),
	RandomAccess,
	ArrayClone,
	TupleClone(Vec<Option<usize>>),
	Owned,
	Drain(bool),
	Back,
	PushBack,
	New,
	Len,
	Clear(DropId),
	Copy,
}

// Vec::from_iter consults the iterator after its first element and
// again whenever extend_desugared runs out of room. Guest size_hint
// may have side effects even though the VM stores only addresses.
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Growth {
	hint: usize,
	minimum: usize,
}

impl Growth {
	fn reserve(&self, vm: &mut Program, it: Address, len: usize) -> Result<usize> {
		let hint = vm.call_target(self.hint, vec![Value::Ref(it)])?;
		let Value::Fields(fields) = &hint else {
			return Err(Failure::InvalidMir);
		};
		let lower = vm.arena.read(fields[0])?.clone().bits()? as usize;
		vm.arena.discard(hint)?;
		Ok(self
			.minimum
			.max(len.saturating_mul(2))
			.max(len.saturating_add(lower).saturating_add(1)))
	}
}

impl<'tcx> Lower<'tcx> {
	pub fn method(
		&mut self,
		tr: rustc_span::def_id::DefId,
		name: &str,
		types: &[ty::Ty<'tcx>],
	) -> Option<(usize, ty::Ty<'tcx>)> {
		let tcx = self.tcx;
		let id = tcx
			.associated_items(tr)
			.in_definition_order()
			.find(|i| i.is_fn() && tcx.item_name(i.def_id).as_str() == name)?
			.def_id;
		let args = tcx.mk_args(&types.iter().map(|&t| t.into()).collect::<Vec<_>>());
		let source = ty::Ty::new_fn_def(tcx, id, ty::Binder::dummy(args));
		let output = tcx.normalize_erasing_regions(
			TypingEnv::fully_monomorphized(),
			ty::set_aliases_to_non_rigid(tcx, tcx.fn_sig(id).instantiate(tcx, args).skip_binder().output()),
		);
		Some((self.pointer(source).ok()?, output))
	}
}

pub(super) fn family(tcx: TyCtxt<'_>, ty: ty::Ty<'_>) -> Option<&'static str> {
	let ty::Adt(adt, _) = *ty.kind() else { return None };
	let id = adt.did();
	let name = tcx.item_name(id);
	let krate = tcx.crate_name(id.krate);
	match (krate.as_str(), name.as_str()) {
		("alloc", "VecDeque") => Some("VecDeque"),
		("alloc", "BinaryHeap") => Some("BinaryHeap"),
		("alloc", "IntoIter" | "Drain")
			if rustc_middle::ty::print::with_no_visible_paths!(tcx.def_path_str(id)).starts_with("alloc::vec::") =>
		{
			Some("VecIter")
		}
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
	let owner = args.types().next()?;
	if name.as_str() == "from_elem_global" && tcx.crate_name(id.krate).as_str() == "alloc" {
		return Some(Call::Iter(Op::Repeat(
			lower.clone_method(owner)?,
			lower.drop_id(owner).ok()?,
		)));
	}
	let vec = |ty: ty::Ty<'tcx>| matches!(ty.kind(),ty::Adt(a,_) if tcx.is_diagnostic_item(sym::Vec,a.did()));
	let op = if let Some(tr) = tcx.trait_of_assoc(id) {
		if tcx.crate_name(tr.krate).as_str() != "core" {
			return None;
		}
		let path = if let ty::Adt(adt, _) = *owner.kind() {
			rustc_middle::ty::print::with_no_visible_paths!(tcx.def_path_str(adt.did()))
		} else {
			String::new()
		};
		let slice = matches!(path.as_str(), "core::slice::iter::Iter" | "core::slice::iter::IterMut");
		let array = matches!(owner.kind(),ty::Adt(a,_) if tcx.is_diagnostic_item(rustc_span::Symbol::intern("ArrayIntoIter"),a.did()));
		let copy_array = array && matches!(owner.kind(), ty::Adt(_, t) if trivial_clone(tcx, t.type_at(0))?);
		let iterable = slice
			|| array
			|| family(tcx, owner) == Some("VecIter")
			|| matches!(map::family(tcx, owner), Some(map::Family::Iter | map::Family::IntoIter));
		match (tcx.item_name(tr).as_str(), name.as_str()) {
			("Clone", "clone") if slice => Op::Copy,
			("Clone", "clone") if copy_array => Op::ArrayClone,
			("Clone", "clone") if let ty::Tuple(items) = *owner.kind() => {
				Op::TupleClone(items.iter().map(|t| lower.clone_method(t)).collect::<Option<_>>()?)
			}
			("From", "from") if family(tcx, owner) == Some("VecDeque") && args.type_at(1).is_array() => {
				return Some(Call::ArrayIter);
			}
			("Iterator", "size_hint") if iterable => Op::Size(true),
			("ExactSizeIterator", "len") if iterable => Op::Size(false),
			("Iterator", "__iterator_get_unchecked") if slice || copy_array => Op::RandomAccess,
			("Iterator", "fold" | "try_fold" | "nth" | "rposition" | "advance_by")
				if iterable || path.starts_with("core::iter::adapters::") =>
			{
				return Some(Call::Function(lower.register(Instance::new_raw(id, args))));
			}
			("DoubleEndedIterator", "try_rfold" | "rfold") if iterable => {
				return Some(Call::Function(lower.register(Instance::new_raw(id, args))));
			}
			("DoubleEndedIterator", "next_back") if slice => return Some(Call::SliceBack),
			("Extend", "extend_one")
				if vec(owner)
					&& let ty::Adt(_, params) = *owner.kind()
					&& params.type_at(0) == args.type_at(1) =>
			{
				return Some(Call::Push);
			}
			("Clone", "clone")
				if (owner.is_array() || matches!(owner.kind(), ty::Tuple(_))) && trivial_clone(tcx, owner)? =>
			{
				Op::Copy
			}
			("IntoIterator", "into_iter") if vec(owner) => Op::Owned,
			("Iterator", "next") if family(tcx, owner) == Some("VecIter") => return Some(Call::ArrayNext),
			("DoubleEndedIterator", "next_back") if family(tcx, owner) == Some("VecIter") => Op::Back,
			("Iterator", "collect") | ("Extend", "extend") if vec(owner) || name.as_str() == "collect" => {
				let extend = name.as_str() == "extend";
				let collection = if extend { owner } else { args.type_at(1) };
				let ty::Adt(adt, params) = *collection.kind() else {
					return None;
				};
				let boxed = adt.is_box() && collection.is_box_global(tcx) && params.type_at(0).is_slice();
				if !vec(collection) && !boxed {
					return None;
				}
				let item = if boxed {
					params.type_at(0).sequence_element_type(tcx)
				} else {
					params.type_at(0)
				};
				if extend && item != args.type_at(1) {
					return None;
				}
				let (into, iterator) = if extend {
					let (idx, ty) = lower.method(
						tcx.get_diagnostic_item(sym::IntoIterator)?,
						"into_iter",
						&[args.type_at(2)],
					)?;
					(Some(idx), ty)
				} else {
					(None, owner)
				};

				let (next, _) = lower.method(tcx.get_diagnostic_item(sym::Iterator)?, "next", &[iterator])?;
				let growth = if !extend {
					let size = tcx
						.layout_of(TypingEnv::fully_monomorphized().as_query_input(item))
						.ok()?
						.size
						.bytes();
					Some(Growth {
						hint: lower
							.method(tcx.get_diagnostic_item(sym::Iterator)?, "size_hint", &[iterator])?
							.0,
						minimum: match size {
							0 => usize::MAX,
							1 => 8,
							2..=1024 => 4,
							_ => 1,
						},
					})
				} else {
					None
				};
				Op::Collect {
					into,
					growth,
					next,
					drop: lower.drop_id(iterator).ok()?,
					item: lower.drop_id(item).ok()?,
					boxed,
				}
			}
			_ => return None,
		}
	} else {
		let imp = tcx.inherent_impl_of_assoc(id)?;
		let ty = tcx.type_of(imp).instantiate_identity().skip_norm_wip();
		if vec(ty) {
			match name.as_str() {
				"swap_remove" | "remove" => Op::Remove(name.as_str() == "swap_remove"),
				"split_off" => Op::Split,
				"with_capacity" => return Some(Call::VecNew),
				"retain" if !args.types().last()?.needs_drop(tcx, TypingEnv::fully_monomorphized()) => {
					Op::Retain(lower.pointer(args.types().last()?).ok()?, lower.drop_id(owner).ok()?)
				}
				"clear" => Op::Clear(lower.drop_id(owner).ok()?),
				"drain" if matches!(slice::Bounds::new(tcx, args.types().last()?)?, slice::Bounds::Full) => {
					Op::Drain(false)
				}
				"drain" if matches!(slice::Bounds::new(tcx, args.types().last()?)?, slice::Bounds::From) => {
					Op::Drain(true)
				}
				_ => return None,
			}
		} else if family(tcx, ty) == Some("BinaryHeap") {
			match name.as_str() {
				"new" => return Some(Call::VecNew),
				"len" => return Some(Call::Len),
				"is_empty" => return Some(Call::SliceOp(Operation::Empty)),
				"peek" => Op::Peek,
				"push" | "pop" => {
					let cmp = lower
						.method(tcx.lang_items().partial_ord_trait()?, "le", &[owner, owner])?
						.0;
					if name.as_str() == "push" {
						Op::HeapPush(cmp)
					} else {
						Op::HeapPop(cmp, lower.drop_id(owner).ok()?)
					}
				}
				_ => return None,
			}
		} else if family(tcx, ty) == Some("VecDeque") {
			match name.as_str() {
				"new" => Op::New,
				"push_back" => Op::PushBack,
				"front" => Op::Front,
				"pop_front" => return Some(Call::ArrayNext),
				"len" => Op::Len,
				_ => return None,
			}
		} else {
			return None;
		}
	};
	Some(Call::Iter(op))
}

impl Program {
	pub(super) fn iter(&mut self, op: Op, args: Vec<Value>) -> Result<Value> {
		let mut args = args.into_iter();
		if let Op::New = op {
			return Ok(Value::ArrayIter(Default::default()));
		}
		let first = args.next().ok_or(Failure::InvalidMir)?;
		if let Op::Repeat(target, drop) = op {
			let n = args.next().ok_or(Failure::InvalidMir)?.bits()? as usize;
			let at = self.arena.alloc(Some(first));
			let mut result = Vec::new();
			for _ in 1..n {
				let cloned = if let Some(t) = target {
					match self.call_target(t, vec![Value::Ref(at)]) {
						Ok(value) => value,
						Err(e) => {
							self.cleanup(std::iter::once(at).chain(result).map(|slot| (slot, drop)))?;
							return Err(e);
						}
					}
				} else {
					self.copy(at)?
				};
				result.push(self.arena.alloc(Some(cloned)));
			}
			if n == 0 {
				self.drop_slot(at, drop)?
			} else {
				result.push(at)
			}
			return Ok(Value::Vector(result));
		}
		if let Op::Collect {
			into,
			next,
			growth,
			drop,
			item,
			boxed,
		} = op
		{
			let (owner, it) = if let Some(into) = into {
				let Value::Ref(owner) = first else {
					return Err(Failure::InvalidMir);
				};
				(
					Some(owner),
					self.call_target(into, vec![args.next().ok_or(Failure::InvalidMir)?])?,
				)
			} else {
				(None, first)
			};
			let at = self.arena.alloc(Some(it));
			let mut fields = Vec::new();
			let mut capacity = 0;
			loop {
				let result = self.call_target(next, vec![Value::Ref(at)]);
				let value = match result {
					Ok(Value::Enum(index, mut values)) => {
						if index.0 == 0 {
							break;
						}
						values.pop().ok_or(Failure::InvalidMir)?
					}
					Err(e) => {
						self.cleanup(std::iter::once((at, drop)).chain(fields.into_iter().map(|slot| (slot, item))))?;
						return Err(e);
					}
					_ => return Err(Failure::InvalidMir),
				};
				if let Some(owner) = owner {
					let Value::Vector(mut v) = self.arena.take(owner)? else {
						return Err(Failure::InvalidMir);
					};
					v.push(value);
					self.arena.store(owner, Value::Vector(v))?;
				} else {
					if let Some(growth) = &growth
						&& fields.len() == capacity
					{
						capacity = match growth.reserve(self, at, fields.len()) {
							Ok(capacity) => capacity,
							Err(e) => {
								self.cleanup(
									std::iter::once((value, item))
										.chain(fields.into_iter().map(|slot| (slot, item)))
										.chain([(at, drop)]),
								)?;
								return Err(e);
							}
						};
					}
					fields.push(value)
				}
			}
			if let Err(e) = self.drop_slot(at, drop) {
				self.cleanup(fields.into_iter().map(|slot| (slot, item)))?;
				return Err(e);
			}
			return Ok(if owner.is_some() {
				Value::Fields(vec![])
			} else if boxed {
				Value::Boxed(self.arena.alloc(Some(Value::Vector(fields))))
			} else {
				Value::Vector(fields)
			});
		}
		if let (Op::Owned, Value::Vector(_)) = (&op, &first) {
			let Value::Vector(v) = first else { unreachable!() };
			return Ok(Value::ArrayIter(v.into()));
		}
		let Value::Ref(at) = first else {
			return Err(Failure::InvalidMir);
		};
		match op {
			Op::Peek => {
				let Value::Vector(v) = self.arena.read(at)? else {
					return Err(Failure::InvalidMir);
				};
				Ok(self.option(v.first().copied().map(Value::Ref)))
			}
			Op::HeapPush(cmp) | Op::HeapPop(cmp, _) => {
				let Value::Vector(mut v) = self.arena.take(at)? else {
					return Err(Failure::InvalidMir);
				};
				// Restore the heap owner even when a guest comparison unwinds.
				let push = if matches!(op, Op::HeapPush(_)) {
					v.push(self.arena.alloc(args.next()));
					true
				} else {
					false
				};
				let root = (!push && !v.is_empty()).then(|| v.swap_remove(0));
				let result = (|| {
					let mut le = |a, b| -> Result<bool> {
						Ok(self.call_target(cmp, vec![Value::Ref(a), Value::Ref(b)])?.bits()? != 0)
					};
					// Like alloc, move the replacement to the bottom before
					// sifting up. Stopping early exchanges equal-priority items.
					let mut i = if push { v.len() - 1 } else { 0 };
					while 2 * i + 1 < v.len() {
						let left = 2 * i + 1;
						let child = left + usize::from(left + 1 < v.len() && le(v[left], v[left + 1])?);
						v.swap(child, i);
						i = child;
					}
					while i > 0 {
						let parent = (i - 1) / 2;
						if le(v[i], v[parent])? {
							break;
						}
						v.swap(parent, i);
						i = parent;
					}
					Ok(if push {
						Value::Fields(vec![])
					} else {
						Value::Enum(VariantIdx(usize::from(root.is_some())), root.into_iter().collect())
					})
				})();
				self.arena.store(at, Value::Vector(v))?;
				if result.is_err()
					&& let (Some(root), Op::HeapPop(_, drop)) = (root, op)
				{
					self.cleanup([(root, drop)])?;
				}
				result
			}
			Op::Front => {
				let Value::ArrayIter(v) = self.arena.read(at)? else {
					return Err(Failure::InvalidMir);
				};
				Ok(self.option(v.front().copied().map(Value::Ref)))
			}
			Op::Size(hint) => {
				let n = match self.arena.read(at)? {
					Value::SliceIter(s) => {
						self.arena.resolve(*s)?;
						s.len
					}
					Value::ArrayIter(v) => v.len(),
					_ => return Err(Failure::InvalidMir),
				};
				let len = Value::Bits(n as u128);
				if !hint {
					return Ok(len);
				}
				let upper = self.option(Some(len.clone()));
				Ok(self.fields(vec![len, upper]))
			}
			Op::RandomAccess => {
				let i = args.next().ok_or(Failure::InvalidMir)?.bits()? as usize;
				match self.arena.read(at)? {
					Value::SliceIter(s) => Ok(Value::Ref(*self.elements(*s)?.get(i).ok_or(Trap::InvalidAssumption)?)),
					Value::ArrayIter(v) => self.copy(*v.get(i).ok_or(Trap::InvalidAssumption)?),
					_ => Err(Failure::InvalidMir),
				}
			}
			Op::ArrayClone => {
				let Value::ArrayIter(v) = self.arena.read(at)?.clone() else {
					return Err(Failure::InvalidMir);
				};
				let mut result = std::collections::VecDeque::new();
				for field in v {
					let value = self.copy(field)?;
					result.push_back(self.arena.alloc(Some(value)))
				}
				Ok(Value::ArrayIter(result))
			}
			Op::TupleClone(methods) => {
				let Value::Fields(fields) = self.arena.read(at)?.clone() else {
					return Err(Failure::InvalidMir);
				};
				let mut result = Vec::new();
				for (method, field) in methods.into_iter().zip(fields) {
					result.push(if let Some(m) = method {
						self.call_target(m, vec![Value::Ref(field)])?
					} else {
						self.copy(field)?
					})
				}
				Ok(self.fields(result))
			}
			Op::Retain(method, drop) => {
				let env = self.arena.alloc(args.next());
				let mut index = 0;
				loop {
					let Value::Vector(v) = self.arena.read(at)? else {
						return Err(Failure::InvalidMir);
					};
					let Some(&field) = v.get(index) else { break };
					let owner = self.arena.container(at)?;
					let keep = self
						.invoke(
							self.targets[method].0,
							Some(method),
							false,
							Value::Ref(env),
							vec![Value::Ref(field)],
						)?
						.bits()?;
					self.arena.owner(owner)?;
					if keep != 0 {
						index += 1;
						continue;
					}
					let Value::Vector(mut v) = self.arena.take(at)? else {
						return Err(Failure::InvalidMir);
					};
					v.remove(index);
					self.arena.store(at, Value::Vector(v))?;
					self.drop_slot(field, drop)?;
				}
				self.arena.release(env)?;
				Ok(Value::Fields(vec![]))
			}
			Op::Split | Op::Drain(true) => {
				let index = match args.next() {
					Some(Value::Fields(fields)) => {
						self.arena.end(fields[0])?.ok_or(Trap::UseAfterMove)?.bits()? as usize
					}
					Some(Value::Bits(n)) => n as usize,
					_ => return Err(Failure::InvalidMir),
				};
				let Value::Vector(mut v) = self.arena.take(at)? else {
					return Err(Failure::InvalidMir);
				};
				if index > v.len() {
					let len = v.len();
					self.arena.store(at, Value::Vector(v))?;
					return self.panic(if matches!(op, Op::Split) {
						format!("`at` split index (is {index}) should be <= len (is {len})")
					} else {
						format!("range start index {index} out of range for slice of length {len}")
					});
				}
				let tail = v.split_off(index);
				self.arena.store(at, Value::Vector(v))?;
				Ok(if matches!(op, Op::Split) {
					Value::Vector(tail)
				} else {
					Value::ArrayIter(tail.into())
				})
			}
			Op::Remove(swap) => {
				let index = args.next().ok_or(Failure::InvalidMir)?.bits()? as usize;
				let Value::Vector(mut v) = self.arena.take(at)? else {
					return Err(Failure::InvalidMir);
				};
				if index >= v.len() {
					let len = v.len();
					self.arena.store(at, Value::Vector(v))?;
					let action = if swap { "swap_remove" } else { "removal" };
					return self.panic(format!("{action} index (is {index}) should be < len (is {len})"));
				}
				let field = if swap { v.swap_remove(index) } else { v.remove(index) };
				self.arena.store(at, Value::Vector(v))?;
				Ok(self.arena.end(field)?.ok_or(Trap::UseAfterMove)?)
			}
			Op::Copy => self.copy(at),
			Op::Drain(false) | Op::Clear(_) => {
				let Value::Vector(v) = self
					.arena
					.replace(at, Some(Value::Vector(vec![])))?
					.ok_or(Trap::UseAfterMove)?
				else {
					return Err(Failure::InvalidMir);
				};
				if let Op::Clear(item) = op {
					let mut panic = None;
					for field in v {
						self.drop_field(field, item, &mut panic)?
					}
					if let Some(span) = panic {
						self.span = span;
						return Err(Failure::Panic);
					}
					Ok(Value::Fields(vec![]))
				} else {
					Ok(Value::ArrayIter(v.into()))
				}
			}
			Op::Len | Op::Back | Op::PushBack => {
				let Value::ArrayIter(mut v) = self.arena.take(at)? else {
					return Err(Failure::InvalidMir);
				};
				let result = match op {
					Op::Len => Value::Bits(v.len() as u128),
					Op::Back => {
						let last = v.pop_back();
						Value::Enum(VariantIdx(last.is_some() as usize), last.into_iter().collect())
					}
					_ => {
						v.push_back(self.arena.alloc(args.next()));
						Value::Fields(vec![])
					}
				};
				self.arena.store(at, Value::ArrayIter(v))?;
				Ok(result)
			}
			_ => Err(Failure::InvalidMir),
		}
	}
}
