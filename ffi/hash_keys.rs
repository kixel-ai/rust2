//! Key boundaries shared only by the Python and Kotlin generators.
use super::{Collection as C, Gen, KOTLIN, Type, ir, pascal};

#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub(super) enum Kind {
	Native,
	// A different immutable type at a key boundary. Inside a record the
	// field keeps its ordinary type, so the record needs a snapshot.
	Boundary,
	Wrapped,
	// Copyable as part of a custom comparison, never a structural key.
	Payload,
	Refused,
}

use Kind::*;

type Named = (bool, usize);

#[derive(Default)]
pub(super) struct Cache {
	completed: std::collections::HashMap<Named, Kind>,
	active: Vec<Named>,
	cuts: usize,
}

impl Cache {
	pub(super) fn classify(&mut self, api: &ir::Api, ty: &Type) -> Kind {
		match ty {
			Type::F32 | Type::F64 => Payload,
			Type::Waker
			| Type::Future
			| Type::PayloadFuture(_)
			| Type::ValueFuture(_)
			| Type::Payload
			| Type::Reader
			| Type::Jni(_)
			| Type::Js(_)
			| Type::Callback(..)
			| Type::Closure(_)
			| Type::Const(_) => Refused,
			Type::List(collection, inner) => match collection {
				C::HashMap | C::HashSet | C::JsonMap | C::BinaryHeap | C::Iter | C::IterRef => Refused,
				C::BTreeSet | C::BTreeMap | C::Array(_) => {
					if self.classify(api, inner) >= Payload {
						Refused
					} else {
						Boundary
					}
				}
				C::Vec | C::VecDeque | C::Box | C::SmallVec(_) | C::Slice => Wrapped.max(self.classify(api, inner)),
			},
			Type::Box(t) | Type::Ref(_, t) | Type::Arc(t) | Type::Option(t) => self.classify(api, t),
			Type::Result(a, b) => self.classify(api, a).max(self.classify(api, b)),
			Type::Tuple(ts) => ts.iter().map(|t| self.classify(api, t)).max().unwrap_or(Native),
			Type::Object(i) => {
				let t = api.objects[*i].traits;
				if t.eq && t.hash { Native } else { Payload }
			}
			Type::Record(i) | Type::Enum(i) => {
				let tag = (matches!(ty, Type::Enum(_)), *i);
				if let Some(kind) = self.completed.get(&tag) {
					return *kind;
				}
				if self.active.contains(&tag) {
					self.cuts += 1;
					return Native;
				}
				let cuts = self.cuts;
				self.active.push(tag);
				let (t, plain, fields) = if tag.0 {
					let e = &api.enums[*i];
					(
						e.traits,
						e.plain(),
						e.variants
							.iter()
							.flat_map(|v| &v.fields)
							.map(|f| self.classify(api, &f.ty))
							.max(),
					)
				} else {
					let r = &api.records[*i];
					if r.opaque.is_some() {
						self.active.pop();
						return if r.traits.eq && r.traits.hash { Native } else { Payload };
					}
					(
						r.traits,
						false,
						r.fields.iter().map(|f| self.classify(api, &f.ty)).max(),
					)
				};
				self.active.pop();
				let derived = t.derived_eq && t.derived_hash;
				let kind = if !t.eq || !t.hash || fields == Some(Refused) || derived && fields == Some(Payload) {
					Refused
				} else if derived && (plain || KOTLIN && fields.unwrap_or(Native) == Native) {
					Native
				} else {
					Wrapped
				};
				// A back edge temporarily assumes Native. Its ancestors depend on the root.
				if cuts == self.cuts {
					self.completed.insert(tag, kind);
				}
				kind
			}
			Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => {
				if KOTLIN {
					Native
				} else {
					Wrapped
				}
			}
			Type::Vec | Type::Slice | Type::Bytes => {
				if KOTLIN {
					Wrapped
				} else {
					Boundary
				}
			}
			Type::Path | Type::PathBuf => Boundary,
			Type::SocketAddr(_) if !KOTLIN => Boundary,
			Type::Unit
			| Type::Bool
			| Type::Int(_)
			| Type::U128
			| Type::I128
			| Type::NonZero(_)
			| Type::NonZeroU128
			| Type::NonZeroI128
			| Type::Char
			| Type::Str
			| Type::String
			| Type::Array(_)
			| Type::Duration
			| Type::IpAddr(_)
			| Type::SocketAddr(_) => Native,
		}
	}
}

impl Gen<'_> {
	pub(super) fn key_kind(&self, ty: &Type) -> Kind {
		self.key_kinds.borrow_mut().classify(self.abi.api, ty)
	}

	fn key_name(&self, ty: &Type, lock: bool) -> String {
		let child = |t| self.key_name(t, lock);
		if lock {
			// The C key erases collection kind. The lock also has to survive
			// a rename of an exported class and distinguish two tuples.
			return match ty {
				Type::Record(_) | Type::Enum(_) | Type::Object(_) => self.abi.api.shown(ty).join("::"),
				Type::List(c, t) => format!("{c:?}<{}>", child(t)),
				Type::Option(t) => format!("Option<{}>", child(t)),
				Type::Box(t) => format!("Box<{}>", child(t)),
				Type::Ref(_, t) => format!("&{}", child(t)),
				Type::Arc(t) => format!("Arc<{}>", child(t)),
				Type::Result(a, b) => format!("Result<{}, {}>", child(a), child(b)),
				Type::Tuple(ts) => format!("({})", ts.iter().map(child).collect::<Vec<_>>().join(", ")),
				_ => format!("{ty:?}"),
			};
		}
		match ty {
			Type::List(C::Array(n), t) => format!("Array{}x{n}", child(t)),
			Type::Array(n) => format!("ArrayU8x{n}"),
			Type::List(c, t) => format!(
				"{}{}",
				match c {
					C::BTreeSet => "BTreeSet",
					C::BTreeMap => "BTreeMap",
					_ => "Vec",
				},
				child(t)
			),
			Type::Option(t) => format!("Option{}", child(t)),
			Type::Result(a, b) => format!("Result{}{}", child(a), child(b)),
			Type::Tuple(ts) => format!("Tuple{}{}", ts.len(), ts.iter().map(child).collect::<String>()),
			Type::Box(t) | Type::Arc(t) | Type::Ref(_, t) => child(t),
			Type::Record(i) => self.class(&self.abi.record(*i)),
			Type::Enum(i) => self.class(&self.abi.enumeration(*i)),
			Type::Object(i) => self.class(&self.abi.object(*i)),
			_ => pascal(&self.abi.key(ty)),
		}
	}

	pub(super) fn prepare_keys(&mut self) -> Result<(), String> {
		let api = self.abi.api;
		let mut errors = Vec::new();
		let mut arrays = Vec::new();
		let mut key_types = std::collections::BTreeMap::new();
		let mut check = |ty: &Type, span: rust2_ir::span::SourceSpan, field: bool| {
			ir::each(ty, &mut |t| {
				let key = match t {
					Type::List(C::HashSet, k) => k.as_ref(),
					Type::List(C::HashMap, kv) => {
						let Type::Tuple(parts) = kv.as_ref() else {
							unreachable!()
						};
						&parts[0]
					}
					Type::List(C::Array(_), _) if field => t,
					_ => return,
				};
				if self.key_kind(key) >= Payload {
					errors.push(format!(
						"{span:?}: unsupported hash key {key:?}, expected exported Eq and Hash"
					));
					return;
				}
				ir::each(key, &mut |v| match v {
					Type::List(C::Array(n), elem) => arrays.push(((**elem).clone(), *n)),
					Type::Record(_) | Type::Enum(_) => {
						let name = format!("type {} / hash key", api.shown(v).join("::"));
						key_types.insert(
							name,
							if self.key_kind(v) == Wrapped { "Key" } else { "native" }.to_owned(),
						);
					}
					_ => {}
				});
			});
		};
		for f in api
			.functions
			.iter()
			.chain(api.records.iter().flat_map(|r| &r.methods))
			.chain(api.enums.iter().flat_map(|e| &e.methods))
			.chain(api.objects.iter().flat_map(|o| &o.methods))
			.chain(api.callbacks.iter().flat_map(|c| &c.methods))
		{
			for ty in f.params.iter().map(|p| &p.ty).chain([&f.ok]).chain(f.errors()) {
				check(ty, f.span, false);
			}
		}
		for (i, r) in api.records.iter().enumerate() {
			let snapshot = self.key_kind(&Type::Record(i)) == Wrapped;
			for f in &r.fields {
				check(&f.ty, r.span, snapshot);
			}
		}
		for (i, e) in api.enums.iter().enumerate() {
			let snapshot = self.key_kind(&Type::Enum(i)) == Wrapped;
			for f in e.variants.iter().flat_map(|v| &v.fields) {
				check(&f.ty, e.span, snapshot);
			}
		}
		if !errors.is_empty() {
			return Err(errors.join("\n"));
		}
		self.locked.extend(key_types);
		for (elem, n) in arrays {
			if self.key_arrays.contains_key(&(elem.clone(), n)) {
				continue;
			}
			let stem = format!("Array{}x{n}", self.key_name(&elem, false));
			let lock = format!("key array [{}; {n}]", self.key_name(&elem, true));
			let name = self.claim(&stem, lock.clone());
			self.locked.insert(lock, name.clone());
			self.key_arrays.insert((elem, n), name);
		}
		Ok(())
	}
}
