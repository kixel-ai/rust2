//! Maps retain guest keys and values in separately addressable slots. The host
//! orders slots, while guest Ord, Hash, Eq, Clone and Drop supply their behavior.
use super::*;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) enum Compare {
	Ord(usize),
	Hash { hash: usize, eq: usize },
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) struct Layout {
	cmp: Compare,
	key: DropId,
	value: Option<DropId>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) enum Read {
	Get,
	Contains,
	Index,
	Remove,
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) enum Project {
	Pair,
	Key,
	Value,
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) enum Op {
	Empty,
	Lookup(Read, Option<usize>),
	Insert,
	BulkInsert,
	Entry,

	Collect {
		next: Option<usize>,
		source: DropId,
		map: DropId,
	},
	Iter(Project),
	IntoSet,
	Clone(Option<usize>, Option<usize>),
	Eq(usize, usize, bool),
	Retain(usize),
}

#[derive(Clone, Debug)]
pub(super) struct Node {
	pub key: Address,
	pub value: Option<Address>,
	hash: u64,
}

#[derive(Clone, Debug)]
pub(super) struct Entry {
	pub owner: crate::arena::Container,
	pub key: Address,
	pub found: std::result::Result<usize, usize>,
	hash: u64,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Family {
	Map,
	Set,
	Entry,
	Iter,
	IntoIter,
}

pub(super) fn family(tcx: TyCtxt<'_>, ty: ty::Ty<'_>) -> Option<Family> {
	let ty::Adt(adt, _) = *ty.kind() else { return None };
	let id = adt.did();
	if !matches!(tcx.crate_name(id.krate).as_str(), "std" | "alloc" | "hashbrown") {
		return None;
	}
	let path = rustc_middle::ty::print::with_no_visible_paths!(tcx.def_path_str(id));
	let name = tcx.item_name(id);
	Some(match name.as_str() {
		"BTreeMap" | "HashMap" => Family::Map,
		"BTreeSet" | "HashSet" => Family::Set,
		"Entry" if path.contains("map::") => Family::Entry,
		"Iter" | "IterMut" | "Keys" | "Values" | "ValuesMut" if path.contains("map::") || path.contains("set::") => {
			Family::Iter
		}
		"IntoIter" if path.contains("set::") => Family::IntoIter,
		_ => return None,
	})
}

pub(super) fn resolve<'tcx>(
	lower: &mut Lower<'tcx>,
	id: rustc_span::def_id::DefId,
	args: ty::GenericArgs<'tcx>,
) -> Option<Call> {
	let tcx = lower.tcx;
	let name = tcx.item_name(id);
	let mut owner = if let Some(imp) = tcx.inherent_impl_of_assoc(id) {
		tcx.type_of(imp).instantiate(tcx, args).skip_norm_wip()
	} else {
		let tr = tcx.trait_of_assoc(id)?;
		if tcx.crate_name(tr.krate).as_str() != "core" {
			return None;
		}
		args.types().next()?
	};
	let borrowed = owner.is_ref();
	let collecting = name.as_str() == "collect"
		&& tcx
			.trait_of_assoc(id)
			.is_some_and(|tr| tcx.is_diagnostic_item(sym::Iterator, tr));
	if collecting {
		owner = args.type_at(1)
	}
	let base = owner.peel_refs();
	let kind = family(tcx, base)?;
	let ty::Adt(adt, params) = *base.kind() else {
		return None;
	};
	let mut types = params.types();
	let k = types.next()?;
	let v = types.next();
	match kind {
		Family::Iter | Family::IntoIter => return (!borrowed && name.as_str() == "next").then_some(Call::ArrayNext),
		Family::Entry => {
			let value = v?;
			let default = match name.as_str() {
				"or_insert" => None,
				"or_default" => Some(
					lower
						.method(
							tcx.get_diagnostic_item(rustc_span::Symbol::intern("Default"))?,
							"default",
							&[value],
						)?
						.0,
				),
				_ => return None,
			};
			// or_default owns the vacant key across the callback.
			// or_insert instead owes a drop for an unused value.
			let unused = if default.is_some() { k } else { value };
			return Some(Call::MapEntry(default, lower.drop_id(unused).ok()?));
		}
		_ => (),
	}
	let set = kind == Family::Set;
	let mut query = k;
	let op = match name.as_str() {
		"new" | "default" => Op::Empty,
		"len" => return Some(Call::MapLen),
		"from" if set && args.type_at(1).is_array() => Op::Collect {
			next: None,
			source: lower.drop_id(args.type_at(1)).ok()?,
			map: lower.drop_id(base).ok()?,
		},
		"entry" => Op::Entry,
		"insert" => Op::Insert,
		"collect" if collecting => {
			let it = args.type_at(0);
			let next = lower.method(tcx.get_diagnostic_item(sym::Iterator)?, "next", &[it])?.0;
			Op::Collect {
				next: Some(next),
				source: lower.drop_id(it).ok()?,
				map: lower.drop_id(base).ok()?,
			}
		}
		"get" | "get_mut" | "remove" | "index" | "contains_key" | "contains" => {
			query = if name.as_str() == "index" {
				let ty::Ref(_, query, _) = *args.type_at(1).kind() else {
					return None;
				};
				query
			} else {
				args.types().last()?
			};
			let borrow = if query == k {
				None
			} else {
				Some(
					lower
						.method(
							tcx.get_diagnostic_item(rustc_span::Symbol::intern("Borrow"))?,
							"borrow",
							&[k, query],
						)?
						.0,
				)
			};
			Op::Lookup(
				match name.as_str() {
					"get" | "get_mut" => Read::Get,
					"contains_key" | "contains" => Read::Contains,
					"remove" => Read::Remove,
					_ => Read::Index,
				},
				borrow,
			)
		}
		"keys" => Op::Iter(Project::Key),
		"values" | "values_mut" => Op::Iter(Project::Value),
		"into_iter" if !borrowed && set => Op::IntoSet,
		"iter" | "iter_mut" | "into_iter" if borrowed || name.as_str() != "into_iter" => {
			Op::Iter(if set { Project::Key } else { Project::Pair })
		}
		"clone" if !borrowed && !set => Op::Clone(lower.clone_method(k)?, lower.clone_method(v?)?),
		"eq" | "ne" if !borrowed && !set => {
			let tr = tcx.get_diagnostic_item(sym::PartialEq)?;
			Op::Eq(
				lower.method(tr, "eq", &[k, k])?.0,
				lower.method(tr, "eq", &[v?, v?])?.0,
				name.as_str() == "ne",
			)
		}
		"retain" if !set => {
			let f = args.types().last()?;
			if f.needs_drop(tcx, TypingEnv::fully_monomorphized()) {
				return None;
			}
			Op::Retain(lower.pointer(f).ok()?)
		}
		_ => return None,
	};
	let cmp = if tcx.item_name(adt.did()).as_str().starts_with("BTree") {
		Compare::Ord(
			lower
				.method(
					tcx.get_diagnostic_item(rustc_span::Symbol::intern("Ord"))?,
					"cmp",
					&[query],
				)?
				.0,
		)
	} else {
		let state = params.types().nth(if set { 1 } else { 2 })?;
		let ty::Adt(s, _) = *state.kind() else { return None };
		if !matches!(
			(tcx.crate_name(s.did().krate).as_str(), tcx.item_name(s.did()).as_str()),
			("std", "RandomState") | ("hashbrown", "DefaultHashBuilder")
		) {
			return None;
		}
		let build = tcx.get_diagnostic_item(rustc_span::Symbol::intern("BuildHasher"))?;
		let method = tcx
			.associated_items(build)
			.in_definition_order()
			.find(|i| i.is_fn() && tcx.item_name(i.def_id).as_str() == "build_hasher")?;
		let out = tcx
			.fn_sig(method.def_id)
			.instantiate(tcx, tcx.mk_args(&[state.into()]))
			.skip_binder()
			.output();
		let hasher =
			tcx.normalize_erasing_regions(TypingEnv::fully_monomorphized(), ty::set_aliases_to_non_rigid(tcx, out));
		Compare::Hash {
			hash: lower
				.method(
					tcx.get_diagnostic_item(rustc_span::Symbol::intern("Hash"))?,
					"hash",
					&[query, hasher],
				)?
				.0,
			eq: lower
				.method(tcx.get_diagnostic_item(sym::PartialEq)?, "eq", &[query, query])?
				.0,
		}
	};
	let layout = Layout {
		cmp,
		key: lower.drop_id(k).ok()?,
		value: if set { None } else { Some(lower.drop_id(v?).ok()?) },
	};
	Some(Call::Map(layout, op))
}

impl Program {
	fn search_map(
		&mut self,
		at: Address,
		cmp: Compare,
		query: Value,
		borrow: Option<usize>,
	) -> Result<(std::result::Result<usize, usize>, u64)> {
		let hash = if let Compare::Hash { hash, .. } = cmp {
			let h = self.hash_op(hash::Op::Start(false), vec![])?;
			let h = self.arena.alloc(Some(h));
			self.call_target(hash, vec![query.clone(), Value::Ref(h)])?;
			let bits = self.hash_op(hash::Op::Finish(false), vec![Value::Ref(h)])?.bits()?;
			self.arena.release(h)?;
			bits as u64
		} else {
			0
		};
		let owner = self.arena.container(at)?;
		let Value::Map(nodes) = self.arena.read(at)? else {
			return Err(Failure::InvalidMir);
		};
		let (mut lo, mut hi) = match cmp {
			Compare::Ord(_) => (0, nodes.len()),
			Compare::Hash { .. } => (
				nodes.partition_point(|node| node.hash < hash),
				nodes.partition_point(|node| node.hash <= hash),
			),
		};
		while lo < hi {
			let i = match cmp {
				Compare::Ord(_) => lo + (hi - lo) / 2,
				Compare::Hash { .. } => lo,
			};
			let Value::Map(nodes) = self.arena.read(self.arena.owner(owner)?)? else {
				return Err(Failure::InvalidMir);
			};
			let mut key = Value::Ref(nodes[i].key);
			if let Some(b) = borrow {
				key = self.call_target(b, vec![key])?
			}
			let order = match cmp {
				Compare::Ord(method) => {
					let Value::Enum(ord, _) = self.call_target(method, vec![query.clone(), key])? else {
						return Err(Failure::InvalidMir);
					};
					ord.0
				}
				Compare::Hash { eq, .. } => {
					if self.call_target(eq, vec![query.clone(), key])?.bits()? != 0 {
						1
					} else {
						2
					}
				}
			};
			self.arena.owner(owner)?;
			match order {
				0 => hi = i,
				1 => return Ok((Ok(i), hash)),
				_ => lo = i + 1,
			}
		}
		Ok((Err(lo), hash))
	}

	pub(super) fn map_entry(&mut self, default: Option<usize>, drop: DropId, args: Vec<Value>) -> Result<Value> {
		let mut args = args.into_iter();
		let Some(Value::Entry(entry)) = args.next() else {
			return Err(Failure::InvalidMir);
		};
		let mut arg = args.next();
		let value = match entry.found {
			Ok(i) => {
				if let Some(unused) = arg.take() {
					self.dispatch(Call::Drop(drop), &[], vec![unused])?;
				}
				let Value::Map(nodes) = self.arena.read(self.arena.owner(entry.owner)?)? else {
					return Err(Failure::InvalidMir);
				};
				nodes[i].value.ok_or(Failure::InvalidMir)?
			}
			Err(i) => {
				if let Some(target) = default {
					arg = Some(match self.call_target(target, vec![]) {
						Ok(v) => v,
						Err(e) => {
							self.cleanup([(entry.key, drop)])?;
							return Err(e);
						}
					})
				}
				let value = self.arena.alloc(arg);
				let owner = self.arena.owner(entry.owner)?;
				let Value::Map(mut nodes) = self.arena.take(owner)? else {
					return Err(Failure::InvalidMir);
				};
				nodes.insert(
					i,
					Node {
						key: entry.key,
						value: Some(value),
						hash: entry.hash,
					},
				);
				self.arena.store(owner, Value::Map(nodes))?;
				value
			}
		};
		Ok(Value::Ref(value))
	}

	pub(super) fn map_op(&mut self, layout: Layout, op: Op, args: Vec<Value>) -> Result<Value> {
		let mut args = args.into_iter();
		if matches!(op, Op::Empty) {
			return Ok(Value::Map(vec![]));
		}
		let first = args.next().ok_or(Failure::InvalidMir)?;
		if let Op::Collect {
			next,
			source,
			map: map_drop,
		} = op
		{
			let map = self.arena.alloc(Some(Value::Map(vec![])));
			let add = |vm: &mut Self, entry: Value| -> Result<()> {
				let mut args = vec![Value::Ref(map)];
				if layout.value.is_some() {
					let Value::Fields(fields) = entry else {
						return Err(Failure::InvalidMir);
					};
					for field in fields {
						args.push(vm.arena.end(field)?.ok_or(Trap::UseAfterMove)?)
					}
				} else {
					args.push(entry)
				}
				// BTree bulk construction keeps the last entire pair
				// in each equal-key run, while insert preserves the first key.
				let op = if matches!(layout.cmp, Compare::Ord(_)) {
					Op::BulkInsert
				} else {
					Op::Insert
				};
				let old = vm.map_op(layout, op, args)?;
				if let Value::Enum(_, fields) = old {
					for at in fields {
						vm.drop_slot(at, layout.value.flatten())?
					}
				}
				Ok(())
			};
			let input = match (next, first) {
				(None, Value::Fields(fields)) => Value::ArrayIter(fields.into()),
				(None, _) => return Err(Failure::InvalidMir),
				(Some(_), it) => it,
			};
			let it = self.arena.alloc(Some(input));
			let fill = (|| {
				loop {
					let args = vec![Value::Ref(it)];
					let item = match next {
						Some(target) => self.call_target(target, args)?,
						None => self.dispatch(Call::ArrayNext, &[], args)?,
					};
					let Value::Enum(i, fields) = item else {
						return Err(Failure::InvalidMir);
					};
					if i.0 == 0 {
						return Ok(());
					}
					let entry = self.arena.end(fields[0])?.ok_or(Trap::UseAfterMove)?;
					add(self, entry)?;
				}
			})();
			if let Err(e) = fill {
				self.cleanup([(it, source), (map, map_drop)])?;
				return Err(e);
			}
			if let Err(e) = self.drop_slot(it, source) {
				self.cleanup([(map, map_drop)])?;
				return Err(e);
			}
			return Ok(self.arena.end(map)?.ok_or(Trap::UseAfterMove)?);
		}
		if matches!(op, Op::IntoSet) {
			let Value::Map(nodes) = first else {
				return Err(Failure::InvalidMir);
			};
			return Ok(Value::ArrayIter(nodes.into_iter().map(|node| node.key).collect()));
		}
		let Value::Ref(at) = first else {
			return Err(Failure::InvalidMir);
		};
		let nodes = |vm: &Self, at| -> Result<Vec<Node>> {
			let Value::Map(v) = vm.arena.read(at)? else {
				return Err(Failure::InvalidMir);
			};
			Ok(v.clone())
		};
		match op {
			Op::Entry | Op::Insert | Op::BulkInsert => {
				let mut key = self.arena.alloc(args.next());
				let (found, hash) = match self.search_map(at, layout.cmp, Value::Ref(key), None) {
					Ok(found) => found,
					Err(e) => {
						let value = args.next().map(|v| (self.arena.alloc(Some(v)), layout.value.flatten()));
						self.cleanup(std::iter::once((key, layout.key)).chain(value))?;
						return Err(e);
					}
				};
				if let Ok(i) = found {
					if matches!(op, Op::BulkInsert) {
						let Value::Map(mut nodes) = self.arena.take(at)? else {
							return Err(Failure::InvalidMir);
						};
						std::mem::swap(&mut key, &mut nodes[i].key);
						self.arena.store(at, Value::Map(nodes))?;
					}
					self.drop_slot(key, layout.key)?
				}
				if matches!(op, Op::Entry) {
					return Ok(Value::Entry(Box::new(Entry {
						owner: self.arena.container(at)?,
						key,
						found,
						hash,
					})));
				}
				let Value::Map(mut nodes) = self.arena.take(at)? else {
					return Err(Failure::InvalidMir);
				};
				let old = match found {
					Ok(i) => {
						if let Some(field) = nodes[i].value {
							self.arena.replace(field, args.next())?
						} else {
							None
						}
					}
					Err(i) => {
						nodes.insert(
							i,
							Node {
								key,
								value: args.next().map(|v| self.arena.alloc(Some(v))),
								hash,
							},
						);
						None
					}
				};
				self.arena.store(at, Value::Map(nodes))?;
				Ok(if layout.value.is_some() {
					self.option(old)
				} else {
					Value::Bits(found.is_err().into())
				})
			}
			Op::Lookup(action, borrow) => {
				let (found, _) = self.search_map(at, layout.cmp, args.next().ok_or(Failure::InvalidMir)?, borrow)?;
				if matches!(action, Read::Contains)
					|| matches!(action, Read::Remove) && layout.value.is_none() && found.is_err()
				{
					return Ok(Value::Bits(found.is_ok().into()));
				}
				let Ok(i) = found else {
					return if matches!(action, Read::Index) {
						self.panic_message = Some("no entry found for key".into());
						Err(Failure::Panic)
					} else {
						Ok(self.option(None))
					};
				};
				if matches!(action, Read::Remove) {
					let Value::Map(mut v) = self.arena.take(at)? else {
						return Err(Failure::InvalidMir);
					};
					let node = v.remove(i);
					self.arena.store(at, Value::Map(v))?;
					self.drop_slot(node.key, layout.key)?;
					let Some(value) = node.value else {
						return Ok(Value::Bits(1));
					};
					let value = self.arena.end(value)?;
					return Ok(self.option(value));
				}
				let Value::Map(v) = self.arena.read(at)? else {
					return Err(Failure::InvalidMir);
				};
				let value = Value::Ref(v[i].value.unwrap_or(v[i].key));
				Ok(if matches!(action, Read::Index) {
					value
				} else {
					self.option(Some(value))
				})
			}
			Op::Iter(proj) => {
				let mut out = std::collections::VecDeque::new();
				for node in nodes(self, at)? {
					let item = match proj {
						Project::Key => Value::Ref(node.key),
						Project::Value => Value::Ref(node.value.ok_or(Failure::InvalidMir)?),
						Project::Pair => self.fields(vec![
							Value::Ref(node.key),
							Value::Ref(node.value.ok_or(Failure::InvalidMir)?),
						]),
					};
					out.push_back(self.arena.alloc(Some(item)));
				}
				Ok(Value::ArrayIter(out))
			}
			Op::Clone(k, v) => {
				let mut copy = Vec::new();
				for node in nodes(self, at)? {
					let mut clone = |target, at| -> Result<Address> {
						let value = if let Some(t) = target {
							self.call_target(t, vec![Value::Ref(at)])?
						} else {
							self.copy(at)?
						};
						Ok(self.arena.alloc(Some(value)))
					};
					copy.push(Node {
						key: clone(k, node.key)?,
						value: Some(clone(v, node.value.ok_or(Failure::InvalidMir)?)?),
						hash: node.hash,
					})
				}
				Ok(Value::Map(copy))
			}
			Op::Eq(k, v, negate) => {
				let Some(Value::Ref(other)) = args.next() else {
					return Err(Failure::InvalidMir);
				};
				let (a, b) = (nodes(self, at)?, nodes(self, other)?);
				let mut equal = a.len() == b.len();
				if equal {
					for (i, a) in a.into_iter().enumerate() {
						// Equal hash maps can visit colliding keys in opposite
						// orders. BTreeMap instead compares the ordered pairs.
						let b = match layout.cmp {
							Compare::Hash { .. } => {
								let (found, _) = self.search_map(other, layout.cmp, Value::Ref(a.key), None)?;
								let Ok(i) = found else {
									equal = false;
									break;
								};
								&b[i]
							}
							Compare::Ord(_) => {
								if self
									.call_target(k, vec![Value::Ref(a.key), Value::Ref(b[i].key)])?
									.bits()?
									== 0
								{
									equal = false;
									break;
								}
								&b[i]
							}
						};
						if self
							.call_target(v, vec![Value::Ref(a.value.unwrap()), Value::Ref(b.value.unwrap())])?
							.bits()?
							== 0
						{
							equal = false;
							break;
						}
					}
				}
				Ok(Value::Bits((equal != negate).into()))
			}
			Op::Retain(target) => {
				let env = self.arena.alloc(args.next());
				let mut i = 0;
				loop {
					let Value::Map(nodes) = self.arena.read(at)? else {
						return Err(Failure::InvalidMir);
					};
					let Some(node) = nodes.get(i).cloned() else { break };
					let owner = self.arena.container(at)?;
					let keep = self
						.invoke(
							self.targets[target].0,
							Some(target),
							false,
							Value::Ref(env),
							vec![Value::Ref(node.key), Value::Ref(node.value.unwrap())],
						)?
						.bits()?;
					self.arena.owner(owner)?;
					if keep != 0 {
						i += 1;
						continue;
					}
					let Value::Map(mut v) = self.arena.take(at)? else {
						return Err(Failure::InvalidMir);
					};
					v.remove(i);
					self.arena.store(at, Value::Map(v))?;
					self.drop_slot(node.key, layout.key)?;
					self.drop_slot(node.value.unwrap(), layout.value.flatten())?;
				}
				self.arena.release(env)?;
				Ok(Value::Fields(vec![]))
			}
			_ => Err(Failure::InvalidMir),
		}
	}
}
