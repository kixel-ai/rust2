//! Python key annotations and the static field descriptions used by record snapshots.
use super::{Collection as C, Family, Gen, Traits, Type, ir, keys::Kind, pair_of};
use std::fmt::Write;

impl Gen<'_> {
	pub(super) fn hash_key_ty(&self, ty: &Type) -> String {
		let inner = self.key_payload_ty(ty);
		if self.key_kind(ty) == Kind::Wrapped {
			format!("_std.Key[{inner}]")
		} else {
			inner
		}
	}

	fn key_payload_ty(&self, ty: &Type) -> String {
		match ty {
			Type::Path | Type::PathBuf => "_std.PathKey".into(),
			Type::Vec | Type::Slice | Type::Bytes => "_bytes".into(),
			Type::SocketAddr(f) => format!(
				"_std.SocketAddr{}",
				match f {
					Family::V4 => "V4",
					Family::V6 => "V6",
					Family::Any => "",
				}
			),
			Type::List(C::Array(n), t) => self.key_arrays[&((**t).clone(), *n)].clone(),
			Type::List(C::BTreeSet, t) => format!("_std.BTreeSetKey[{}]", self.hash_key_ty(t)),
			Type::List(C::BTreeMap, pair) => {
				let (k, v) = pair_of(pair);
				format!("_std.BTreeMapKey[{}, {}]", self.hash_key_ty(k), self.hash_key_ty(v))
			}
			Type::List(_, t) if ty.block().is_none() => format!("_list[{}]", self.key_payload_ty(t)),
			Type::Tuple(ts) => format!(
				"_tuple[{}]",
				ts.iter().map(|t| self.key_payload_ty(t)).collect::<Vec<_>>().join(", ")
			),
			Type::Result(a, b) => format!("_std.Result[{}, {}]", self.key_payload_ty(a), self.key_payload_ty(b)),
			Type::Option(t) => format!("{} | None", self.py_some(t, &|t| self.key_payload_ty(t))),
			Type::Box(t) | Type::Ref(_, t) | Type::Arc(t) => self.key_payload_ty(t),
			_ => self.py_ty(ty),
		}
	}

	pub(super) fn key_class(&mut self, ty: &Type) -> String {
		let class = self.key_payload_ty(ty);
		let name = class.split('[').next().unwrap();
		self.register(&format!("BOUNDARY_{}", name.trim_start_matches("_std.")), name.into())
	}

	pub(super) fn write_key_arrays(&mut self) {
		let mut arrays: Vec<_> = self.key_arrays.iter().collect();
		arrays.sort_by_key(|(_, name)| *name);
		for ((elem, n), name) in arrays {
			let ty = self.hash_key_ty(elem);
			let shape = self.shape(elem, true);
			let _ = write!(
				self.py,
				"class {name}(_std.ArrayKey[\"{ty}\"]):\n\t\"\"\"A checked Rust array key with {n} elements.\"\"\"\n\t__slots__ = ()\n\n\tdef __init__(self, items: _typing.Iterable[{ty}]) -> None:\n\t\tself._init_array(items, {n}, {shape})\n\n\n"
			);
		}
	}

	// A record still exposes ordinary field types. These descriptors say which
	// lists are sets, which strings are paths, and where to insert explicit keys.
	fn shape(&self, t: &Type, boundary: bool) -> String {
		if boundary && self.key_kind(t) == Kind::Wrapped {
			return format!("('key', {})", self.shape(t, false));
		}
		let sub = |t| self.shape(t, false);
		let item = |t| self.shape(t, true);
		let code = |inner: &Type| match super::number(inner) {
			"f32" => "f",
			"f64" => "d",
			"u8" => "B",
			"i8" => "b",
			"u16" => "H",
			"i16" => "h",
			"u32" => "I",
			"i32" => "i",
			"u64" => "Q",
			"i64" => "q",
			_ => unreachable!(),
		};
		match t {
			Type::Box(t) | Type::Ref(_, t) | Type::Arc(t) => sub(t),
			Type::List(C::Array(_), inner) => format!(
				"('array', {}, {}, {:?})",
				self.key_payload_ty(t),
				item(inner),
				t.block().map(code).unwrap_or("")
			),
			Type::List(C::BTreeSet, inner) => format!("('set', {})", item(inner)),
			Type::List(C::BTreeMap, pair) => {
				let (k, v) = pair_of(pair);
				format!("('map', {}, {})", item(k), item(v))
			}
			Type::List(_, inner) if t.block().is_some() => format!("('block', {:?})", code(inner)),
			Type::List(_, inner) => format!("('list', {})", sub(inner)),
			Type::Tuple(ts) => format!("('tuple', {})", ts.iter().map(sub).collect::<Vec<_>>().join(", ")),
			Type::Result(a, b) => format!("('result', {}, {})", sub(a), sub(b)),
			Type::Option(v) if matches!(v.base(), Type::Option(_)) => format!("('nested', {})", sub(v)),
			Type::Option(v) => format!("('option', {})", sub(v)),
			Type::Vec | Type::Slice | Type::Bytes => "'bytes'".into(),
			Type::Path | Type::PathBuf => "'path'".into(),
			Type::SocketAddr(_) => format!("('socket', {})", self.key_payload_ty(t)),
			Type::Unit => "_type(None)".into(),
			_ => self.py_ty(t),
		}
	}

	pub(super) fn key_hook(&self, ty: &Type, c: &str, t: Traits, fields: &[ir::Field]) -> Vec<String> {
		if self.key_kind(ty) != Kind::Wrapped {
			return Vec::new();
		}
		let shapes = fields
			.iter()
			.map(|f| self.shape(&f.ty, false))
			.collect::<Vec<_>>()
			.join(", ");
		let bare = self.bare(c);
		let custom = if t.derived_eq && t.derived_hash {
			String::new()
		} else {
			format!(", _n.{bare}_eq, _n.{bare}_hash")
		};
		vec![format!(
			"\tdef _key_snapshot(self) -> _std.Snapshot:\n\t\treturn _std.record_key(self, [{shapes}]{custom})\n"
		)]
	}
}
