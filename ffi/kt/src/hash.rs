//! Project between wire values, checked key payloads, and immutable hash keys.
use super::{Collection as C, Gen, Type, block, boxed, inline, ir, keys::Kind, ordinal};
use std::fmt::Write;

fn pair(ty: &Type) -> (&Type, &Type) {
	let Type::Tuple(pair) = ty else { unreachable!() };
	(&pair[0], &pair[1])
}

impl Gen<'_> {
	pub(super) fn hash_key_ty(&mut self, ty: &Type) -> String {
		let payload = self.key_payload_ty(ty);
		if self.key_kind(ty) == Kind::Wrapped {
			format!("_StdKey<{payload}>")
		} else {
			payload
		}
	}

	fn key_payload_ty(&mut self, ty: &Type) -> String {
		match ty {
			Type::Path | Type::PathBuf => {
				self.path_keys = true;
				"_StdPathKey".into()
			}
			Type::List(C::Array(n), elem) => self.own(&self.key_arrays[&((**elem).clone(), *n)]),
			Type::List(C::BTreeSet, t) => format!("_StdBTreeSetKey<{}>", self.hash_key_ty(t)),
			Type::List(C::BTreeMap, p) => {
				let (k, v) = pair(p);
				format!("_StdBTreeMapKey<{}, {}>", self.hash_key_ty(k), self.hash_key_ty(v))
			}
			Type::List(_, t) if ty.block().is_none() => format!("kotlin.collections.List<{}>", self.key_payload_ty(t)),
			Type::Tuple(ts) => {
				let types = ts.iter().map(|t| self.key_payload_ty(t)).collect();
				self.tuple_of(ts, types)
			}
			Type::Option(t) if let Type::Option(inner) = t.base() => {
				format!("{}<{}>?", self.own("Option"), self.key_payload_ty(inner))
			}
			Type::Option(t) => format!("{}?", self.key_payload_ty(t)),
			Type::Result(a, b) => format!(
				"{}<{}, {}>",
				self.own("Result"),
				self.key_payload_ty(a),
				self.key_payload_ty(b)
			),
			Type::Box(t) | Type::Ref(_, t) | Type::Arc(t) => self.key_payload_ty(t),
			_ => self.kt(ty),
		}
	}

	pub(super) fn write_key_arrays(&mut self) {
		let mut arrays: Vec<_> = self.key_arrays.clone().into_iter().collect();
		arrays.sort_by(|a, b| a.1.cmp(&b.1));
		for ((elem, n), name) in arrays {
			let kt = self.hash_key_ty(&elem);
			let bridge = if inline(self.abi.api, &elem) && self.key_kind(&elem) == Kind::Native {
				if boxed(self.abi.api, &elem) {
					format!(
						"\t@kotlin.jvm.JvmName(\"get\")\n\tinternal fun `get-java`(index: kotlin.Int): {kt}? = values[index]\n\t@kotlin.jvm.JvmName(\"get-kotlin\")\n"
					)
				} else {
					"\t@kotlin.jvm.JvmName(\"get\")\n".into()
				}
			} else {
				String::new()
			};
			let _ = write!(
				self.types,
				"/** A checked Rust array key with {n} elements. */\nclass {name}(items: kotlin.collections.List<{kt}>) : _HandleBearing {{\n\tprivate val values = items.toList()\n\tinit {{ if (values.size != {n}) throw rust2.std.InvalidValueException(\"expected {n} elements\") }}\n\t@rust2.std.RuntimeApi\n\toverride val __hasHandle = values.any {{ _eq.member(it) }}\n\tval size: kotlin.Int get() = values.size\n{bridge}\toperator fun get(index: kotlin.Int): {kt} = values[index]\n\tfun toList(): kotlin.collections.List<{kt}> = values.toList()\n\toverride fun equals(other: kotlin.Any?): kotlin.Boolean = other is {name} && values == other.values\n\toverride fun hashCode(): kotlin.Int = values.hashCode()\n}}\n\n"
			);
		}
	}

	pub(super) fn read_key(&mut self, ty: &Type, r: &str, owned: bool) -> String {
		let value = self.read(ty, r, owned);
		self.adapt_key(ty, &value, true)
	}

	pub(super) fn encode_key(&mut self, ty: &Type, w: &str, e: &str, moves: bool) -> String {
		let value = self.adapt_key(ty, e, false);
		self.encode(ty, w, &value, moves)
	}

	fn adapt_key(&mut self, ty: &Type, e: &str, wrap: bool) -> String {
		if self.key_kind(ty) != Kind::Wrapped {
			return self.payload(ty, e, wrap);
		}
		if wrap {
			format!("_StdKey<{}>({})", self.key_payload_ty(ty), self.payload(ty, e, true))
		} else {
			self.payload(ty, &format!("{e}.raw"), false)
		}
	}

	fn payload(&mut self, ty: &Type, e: &str, wrap: bool) -> String {
		// The ordinary codec already has the right type unless a boundary changes it.
		let mut change = false;
		ir::each(ty, &mut |t| {
			change |= matches!(
				t,
				Type::Path | Type::PathBuf | Type::List(C::BTreeMap | C::BTreeSet | C::Array(_), _)
			)
		});
		if !change {
			return e.into();
		}
		let v = self.fresh("item");
		match ty {
			Type::Box(t) | Type::Arc(t) | Type::Ref(_, t) => self.payload(t, e, wrap),
			Type::Path | Type::PathBuf => {
				if wrap {
					format!("_StdPathKey({e})")
				} else {
					format!("{e}.path")
				}
			}
			Type::List(C::BTreeMap, p) => {
				let (k, t) = pair(p);
				let a = self.adapt_key(k, &format!("{v}.first"), wrap);
				let b = self.adapt_key(t, &format!("{v}.second"), wrap);
				if wrap {
					format!("_StdBTreeMapKey({e}.map {{ {v} -> kotlin.Pair({a}, {b}) }})")
				} else {
					let Type::Tuple(ts) = p.as_ref() else { unreachable!() };
					format!("{e}.toList().map {{ {v} -> {}({a}, {b}) }}", self.tuple_class(ts))
				}
			}
			Type::List(C::BTreeSet | C::Array(_), t) => {
				let item = self.adapt_key(t, &v, wrap);
				if wrap {
					let name = self.key_payload_ty(ty);
					format!("{name}({e}.map {{ {v} -> {item} }})")
				} else {
					let to = ty.block().map(|b| format!(".to{}()", block(b).kt)).unwrap_or_default();
					format!("{e}.toList().map {{ {v} -> {item} }}{to}")
				}
			}
			Type::List(_, t) => format!("{e}.map {{ {v} -> {} }}", self.payload(t, &v, wrap)),
			Type::Tuple(ts) => {
				let parts: Vec<_> = ts
					.iter()
					.enumerate()
					.map(|(i, t)| self.payload(t, &format!("{v}.{}", ordinal(i)), wrap))
					.collect();
				format!("{e}.let {{ {v} -> {}({}) }}", self.tuple_class(ts), parts.join(", "))
			}
			Type::Option(t) if let Type::Option(inner) = t.base() => {
				let opt = self.own("Option");
				let value = self.payload(inner, &format!("{v}.value"), wrap);
				format!(
					"{e}?.let {{ {v} -> when ({v}) {{ is {opt}.Some -> {opt}.Some({value}); {opt}.None -> {opt}.None }} }}"
				)
			}
			Type::Option(t) => format!("{e}?.let {{ {v} -> {} }}", self.payload(t, &v, wrap)),
			Type::Result(a, b) => {
				let res = self.own("Result");
				let ok = self.payload(a, &format!("{v}.value"), wrap);
				let err = self.payload(b, &format!("{v}.error"), wrap);
				format!(
					"{e}.let {{ {v} -> when ({v}) {{ is {res}.Ok -> {res}.Ok({ok}); is {res}.Err -> {res}.Err({err}) }} }}"
				)
			}
			_ => unreachable!(),
		}
	}

	pub(super) fn key_interface(&self, ty: &Type, supers: &mut String) {
		let mut handles = Vec::new();
		self.abi.api.handles(ty, &mut handles, &mut Vec::new());
		let name = match self.key_kind(ty) {
			Kind::Wrapped => "_Keyable",
			Kind::Native if !handles.is_empty() => "_HandleBearing",
			_ => return,
		};
		supers.push_str(if supers.is_empty() { " : " } else { ", " });
		supers.push_str(name);
	}

	pub(super) fn snapshot(&mut self, ty: &Type, class: &str, fields: &[ir::Field], names: &[String]) -> String {
		let (traits, c) = match ty {
			Type::Record(i) => (self.abi.api.records[*i].traits, self.abi.record(*i)),
			Type::Enum(i) => (self.abi.api.enums[*i].traits, self.abi.enumeration(*i)),
			_ => unreachable!(),
		};
		let mut init = "";
		let mut values = Vec::new();
		let mut args = Vec::new();
		let mut clones = Vec::new();
		let mut payload_handles = Vec::new();
		for (f, name) in fields.iter().zip(names) {
			ir::each(&f.ty, &mut |t| {
				if matches!(t, Type::Path | Type::PathBuf) {
					init = "_Native.ensureLoaded()\n\t\t";
				}
			});
			let clone = format!("_eq.keyClone(this.{name}) as {}", self.kt(&f.ty));
			clones.push(clone.clone());
			// Only Rust compares custom payloads such as floats. Copy them without
			// asking the structural key runtime to hash them.
			let i = values.len();
			if self.key_kind(&f.ty) == Kind::Payload {
				self.abi.api.handles(&f.ty, &mut payload_handles, &mut Vec::new());
				args.push(clone);
				continue;
			}
			values.push(self.payload(&f.ty, &format!("this.{name}"), true));
			let raw = format!("(parts[{i}] as {})", self.key_payload_ty(&f.ty));
			args.push(self.payload(&f.ty, &raw, false));
		}
		let snap = if fields.is_empty() {
			"_KeySnapshot(this)".into()
		} else if values.is_empty() {
			"_KeySnapshot(__keyClone())".into()
		} else {
			format!(
				"_eq.composite({class}::class.java, _listOf({})) {{ parts -> {class}({}) }}",
				values.join(", "),
				args.join(", ")
			)
		};
		let snap = if payload_handles.is_empty() {
			snap
		} else {
			format!("_KeySnapshot({snap}.raw, hasHandle = true)")
		};
		let custom = if traits.derived_eq && traits.derived_hash {
			String::new()
		} else {
			let base = self.qualified(&c);
			format!(".custom({base}::class.java, {{ a, b -> a.__keyEq(b) }}, {{ it.__keyHash() }})")
		};
		let rebuild = if fields.is_empty() {
			String::new()
		} else {
			format!(
				"\t@rust2.std.RuntimeApi\n\toverride fun __keyClone(): kotlin.Any = {class}({})\n",
				clones.join(", ")
			)
		};
		format!(
			"{rebuild}\t@rust2.std.RuntimeApi\n\toverride fun __keySnapshot(): _KeySnapshot {{\n\t\t{init}return {snap}{custom}\n\t}}\n"
		)
	}
}
