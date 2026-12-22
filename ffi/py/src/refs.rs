//! The classes of the borrows Rust returns, lends a callback, or takes no other way: for
//! each type one is of, `FooRef`, a `Ref[Foo]` with its `&self` methods, and where one is
//! `&mut`, its subclass `FooRefMut`, a `RefMut[Foo]` with its `&mut self` ones too. Each is a
//! checked `std_ref`, which owns nothing, or for a value Python holds itself, one a
//! conversion makes in a `Loan` that ends it.

use rust2_c::abi::{Back, Lent};
use rust2_ir::ir::{Arg, Mutability};

use super::*;

/// The classes of one type's borrows.
#[derive(Clone)]
pub(super) struct Refs {
	pub(super) lent: Lent,
	pub(super) shared: String,
	/// A `&mut`'s, where one is ever made.
	pub(super) exclusive: Option<String>,
}

/// What a returned slot's borrow holds: what it is of, and the arguments that lent it.
pub(super) type Lender = Option<(Back, String)>;

impl Gen<'_> {
	/// The C stem `lent`'s classes are known by.
	pub(super) fn ref_stem(&self, lent: &Lent) -> String {
		match lent {
			Lent::Object(i) => self.abi.object(*i),
			Lent::Value(ty) => self.abi.value_stem(ty),
			Lent::Str => self.abi.rt("str"),
			Lent::Bytes => self.abi.rt("buf"),
		}
	}

	/// What Python names a borrow of `lent`, of C stem `stem`, with no class of its own by:
	/// `slice_u8` for bytes, beside `vec_u8` and the `bytes` of a `bytes::Bytes`.
	fn plain<'n>(&self, lent: &Lent, stem: &'n str) -> &'n str {
		match lent {
			Lent::Bytes => "slice_u8",
			_ => self.bare(stem),
		}
	}

	pub(super) fn refs(&self, lent: &Lent) -> Option<&Refs> {
		self.refs.get(&self.ref_stem(lent))
	}

	/// The class of a `m` borrow of `lent`.
	pub(super) fn ref_class(&self, lent: &Lent, m: Mutability) -> Option<&String> {
		self.refs(lent).and_then(|refs| match m {
			Mutability::Not => Some(&refs.shared),
			Mutability::Mut => refs.exclusive.as_ref(),
		})
	}

	/// The glue's constants for the classes a `m` borrow of `lent` may be of: its own, and
	/// that one's subclass, or itself again for none.
	fn ref_consts(&self, lent: &Lent, m: Mutability) -> Option<(String, String)> {
		let stem = self.ref_stem(lent);
		let refs = self.refs.get(&stem)?;
		let shared = self.t(&format!("ref_{stem}"));
		let exclusive = (refs.exclusive.as_ref()).map(|_| self.t(&format!("ref_mut_{stem}")));
		match m {
			Mutability::Not => Some((shared.clone(), exclusive.unwrap_or(shared))),
			Mutability::Mut => exclusive.map(|t| (t.clone(), t)),
		}
	}

	/// The object a parameter of type `ty` that Rust lends a callback borrows, if a checked
	/// borrow names it.
	pub(super) fn lent_object(&self, ty: &Type) -> Option<(Lent, Mutability)> {
		match ty {
			Type::Ref(m, inner) => match strip_box(inner) {
				Type::Object(i) if self.abi.refable(i) => Some((Lent::Object(i), *m)),
				_ => None,
			},
			_ => None,
		}
	}

	/// Whether `native`, a value's method called on the value itself, can lend what it
	/// returns, which only a borrow of the value can.
	pub(super) fn lends_receiver(function: &Function, twin: &abi::Twin) -> bool {
		matches!(twin.receiver, Some(Lent::Value(_)))
			&& (function.slots().zip(&twin.returns))
				.any(|((_, lenders, _), back)| back.is_some() && lenders.contains(&Arg::Receiver))
	}

	/// Name and register a class for each borrow the API returns, lends a callback, or takes
	/// only as one.
	pub(super) fn name_refs(&mut self) {
		let api = self.abi.api;
		let mut found: Vec<(Lent, Mutability)> = Vec::new();
		let owned = (api.objects.iter().enumerate())
			.map(|(i, o)| (&o.methods, Type::Object(i)))
			.chain(
				api.records
					.iter()
					.enumerate()
					.map(|(i, r)| (&r.methods, Type::Record(i))),
			)
			.chain(api.enums.iter().enumerate().map(|(i, e)| (&e.methods, Type::Enum(i))));
		let functions = (api.functions.iter().map(|f| (f, None)))
			.chain(owned.flat_map(|(methods, ty)| {
				let owner = match self.abi.ty(&ty) {
					Ty::Handle { name, .. } => Ty::Handle { name, constant: false },
					owner => owner,
				};
				methods.iter().map(move |f| (f, Some(owner.clone())))
			}))
			.collect::<Vec<_>>();
		for (function, owner) in functions {
			for param in &function.params {
				if let Type::Closure(closure) = &param.ty {
					found.extend(closure.params.iter().filter_map(|ty| self.lent_object(ty)));
				}
			}
			let Some(twin) = self.abi.twin(function, owner.as_ref()) else {
				continue;
			};
			found.extend(twin.returns.iter().flatten().map(|back| (back.lent.clone(), back.m)));
			if let (true, Some(lent)) = (Self::lends_receiver(function, &twin), &twin.receiver) {
				found.push((lent.clone(), mutability(function.receiver)));
			}
			for (n, lent) in twin.params.iter().enumerate() {
				let (Some(lent), Type::Ref(m, _)) = (lent, &function.params[n].ty) else {
					continue;
				};
				if !matches!(lent, Lent::Object(_)) && !api.call_view(function, n) {
					found.push((lent.clone(), *m));
				}
			}
		}
		for method in api.callbacks.iter().flat_map(|c| &c.methods) {
			found.extend(method.params.iter().filter_map(|p| self.lent_object(&p.ty)));
		}
		let mut stems: BTreeMap<String, (Lent, bool)> = BTreeMap::new();
		for (lent, m) in found {
			let entry = stems.entry(self.ref_stem(&lent)).or_insert((lent, false));
			entry.1 |= m == Mutability::Mut;
		}
		for (stem, (lent, exclusive)) in stems {
			let of = match &lent {
				Lent::Object(_) | Lent::Value(Type::Record(_) | Type::Enum(_) | Type::Array(_)) => {
					self.py_ty(&lent_ty(&lent))
				}
				_ => pascal(self.plain(&lent, &stem)),
			};
			let shared = self.claim(&format!("{of}Ref"), format!("the borrow of `{of}`"));
			self.register(&format!("ref_{stem}"), shared.clone());
			let exclusive = exclusive.then(|| {
				let name = self.claim(&format!("{of}RefMut"), format!("the `&mut` borrow of `{of}`"));
				self.register(&format!("ref_mut_{stem}"), name.clone());
				name
			});
			self.refs.insert(
				stem,
				Refs {
					lent,
					shared,
					exclusive,
				},
			);
		}
	}

	/// The Python annotation of a parameter that borrows `lent`: an object's own handle too,
	/// which a call borrows directly.
	pub(super) fn borrow_ty(&self, lent: &Lent, m: Mutability) -> String {
		let generic = match m {
			Mutability::Not => "Ref",
			Mutability::Mut => "RefMut",
		};
		match lent {
			Lent::Object(_) => {
				let name = self.py_ty(&lent_ty(lent));
				match m {
					Mutability::Not => format!("{name} | Ref[{name}] | RefMut[{name}]"),
					Mutability::Mut => format!("{name} | RefMut[{name}]"),
				}
			}
			Lent::Value(ty @ (Type::Record(_) | Type::Enum(_))) => format!("{generic}[{}]", self.py_ty(ty)),
			// Several Rust types share one of Python's, so only its class tells a borrow's.
			_ => (self
				.ref_class(lent, m)
				.expect("each borrow a parameter takes has a class"))
			.clone(),
		}
	}

	/// The glue's expression, a `rt::Ref`, of the Python object `o` as a `m` borrow of `lent`.
	pub(super) fn borrow(&self, lent: &Lent, m: Mutability, o: &str) -> String {
		let consts = self.ref_consts(lent, m);
		match lent {
			Lent::Object(i) => {
				let refs = consts.map_or_else(
					|| "None".to_string(),
					|(own, subclass)| format!("Some(({own}, {subclass}))"),
				);
				format!(
					"rt::object_ref({o}, {}, {refs}, {}, s)?",
					self.t(&self.abi.object(*i)),
					m == Mutability::Mut
				)
			}
			_ => {
				let (own, subclass) = consts.expect("each borrow a parameter takes has a class");
				typed(lent, &format!("rt::borrow({o}, {own}, {subclass}, s)?"))
			}
		}
	}

	/// The Python annotation of a parameter a call views, a value of type `ty` or a borrow of
	/// one, and the glue's expression of the Python object `o` as the C struct `view`.
	pub(super) fn view(&mut self, view: &str, lent: &Lent, ty: &Type, o: &str) -> (String, String) {
		// Rust only reads it, so takes nothing of it.
		let plain = self.lift(ty, o, "false");
		let plain = format!("crate::{view} {{ is_view: true, value: crate::ViewValue {{ view: {plain}? }} }}");
		let annotation = self.py_param(ty);
		match self.ref_consts(lent, Mutability::Not) {
			None => (annotation, plain),
			Some((own, subclass)) => (
				format!("{annotation} | {}", self.borrow_ty(lent, Mutability::Not)),
				format!(
					"match rt::loaned({o}, {own}, {subclass}, s)? {{ Some(raw) => crate::{view} {{ is_view: false, value: crate::ViewValue {{ loan: {} }} }}, None => {plain} }}",
					typed(lent, "raw")
				),
			),
		}
	}

	/// The Python annotation of a returned borrow.
	pub(super) fn back_ty(&self, back: &Back) -> String {
		let class = self
			.ref_class(&back.lent, back.m)
			.expect("each returned borrow has a class");
		match back.optional {
			true => format!("{class} | None"),
			false => class.clone(),
		}
	}

	/// What each slot `function` returns through `twin` borrows, and the glue's expression of
	/// the arguments that lent it, which its Python object keeps alive.
	pub(super) fn lenders(function: &Function, twin: &abi::Twin) -> Vec<Lender> {
		let first = usize::from(function.receiver.is_some());
		(function.slots().zip(&twin.returns))
			.map(|((_, lenders, _), back)| {
				let mut args: Vec<String> = Vec::new();
				for lender in lenders {
					let arg = match lender {
						Arg::Receiver => "a[0]".to_string(),
						Arg::Param(n) => format!("a[{}]", n + first),
						Arg::Static | Arg::Unpassed => continue,
					};
					if !args.contains(&arg) {
						args.push(arg);
					}
				}
				back.clone().map(|back| (back, format!("&[{}]", args.join(", "))))
			})
			.collect()
	}

	/// The glue's expression, an `R<Obj>`, of what a call returned in `v`: a borrow, or else a
	/// value of type `ty`.
	pub(super) fn returned(&mut self, ty: &Type, v: &str, lender: Option<&Lender>) -> String {
		let Some(Some((back, lenders))) = lender else {
			return self.lower(&strip_refs(ty), v);
		};
		let raw = match back.lent {
			// A mutable carrier is the `std_ref` alone.
			_ if back.m == Mutability::Mut => "",
			Lent::Str => ".bytes.raw",
			Lent::Bytes => ".raw",
			_ => "",
		};
		let make = match back.optional {
			true => "reference_opt",
			false => "reference",
		};
		let (t, _) = self
			.ref_consts(&back.lent, back.m)
			.expect("each returned borrow has a class");
		format!("rt::{make}({v}{raw}, {t}, {lenders})")
	}

	/// The glue's expression, an `R<Obj>`, of the handle `p` Rust lends a callback as a `m`
	/// borrow of `lent`.
	pub(super) fn lent_ref(&self, lent: &Lent, m: Mutability, p: &str) -> String {
		let (t, _) = self.ref_consts(lent, m).expect("each lent borrow has a class");
		format!("rt::lent_ref({p}, {t}, {}, s)", m == Mutability::Mut)
	}

	/// The conversions of a value of `lent` that make a borrow Rust checks, each in a `Loan`:
	/// members of a record's or enum's own class, and functions of the module for any other
	/// type. Returns each one's declaration and, for a function, its binding.
	pub(super) fn conversions(&mut self, lent: &Lent) -> Vec<(String, Option<String>)> {
		let abi = self.abi;
		let Some(refs) = self.refs(lent).cloned() else {
			return Vec::new();
		};
		let ty = lent_ty(lent);
		let stem = self.ref_stem(lent);
		let bare = self.bare(&stem).to_string();
		let owner = match &ty {
			Type::Record(_) | Type::Enum(_) => Some((self.t(&self.c_owner(&ty)), self.py_ty(&ty))),
			_ => None,
		};
		let on = std::mem::replace(&mut self.on, abi.on(&ty));
		let maker = self.register("LOAN", "_loan".into());
		let handles = abi.value_status(&ty);
		let (names, c_names) = match lent {
			// Its handles are `Copy`, so borrowing it takes none from the caller.
			Lent::Value(ty) if abi.copy_handles(ty) => (("as_ref", "as_mut"), ("copy_ref", "copy_mut")),
			Lent::Value(ty) => (abi.value_conversions(ty), abi.value_conversions(ty)),
			_ => (("as_ref", "as_mut"), ("as_ref", "as_mut")),
		};
		let mut out = Vec::new();
		for (class, name, c_name, m) in [
			(Some(&refs.shared), names.0, c_names.0, Mutability::Not),
			(refs.exclusive.as_ref(), names.1, c_names.1, Mutability::Mut),
		] {
			let Some(class) =
				class.filter(|_| m == Mutability::Not || matches!(lent, Lent::Value(ty) if abi::mutable_value(ty)))
			else {
				continue;
			};
			let member = match &owner {
				Some(_) => name.to_string(),
				None => {
					let name = format!("{}_{name}", abi::snake(self.plain(lent, &stem)));
					self.claim(&name, format!("the conversion to `{class}`"))
				}
			};
			let host = match &owner {
				Some((_, owner)) => format!("{owner}.{member}"),
				None => member.clone(),
			};
			let docs = format!(
				"{} into Rust for `with` to lend as a `{class}`, freed as the block ends.",
				match name.starts_with("into") {
					true => "Move this value and its handles",
					false => "Copy this value",
				}
			);
			let read = self.lift(&ty, "a[0]", "false");
			let (t, _) = self.ref_consts(lent, m).expect("just named");
			let body = match lent {
				Lent::Str | Lent::Bytes => {
					format!("let p0 = {read}?;\n\t\trt::converted_bytes(p0, {t}, {maker})")
				}
				_ => {
					let (status, arg, check) = match handles {
						true => (
							"let mut status = 0;\n\t\t",
							", &mut status",
							format!("\n\t\ts.status(status, \"{host}\")?;"),
						),
						false => ("", "", String::new()),
					};
					format!(
						"let p0 = {read}?;\n\t\t{status}let ret = rt::call(|| crate::{stem}_{c_name}(p0{arg}));{check}\n\t\ts.done();\n\t\trt::converted(ret, {t}, rt::Made::Value(crate::{stem}_ref_free), {maker})"
					)
				}
			};
			let params = ["value".to_string()];
			let d = Direct {
				member: &member,
				place: match owner {
					Some(_) => Place::Member,
					None => Place::Top,
				},
				property: false,
				owners: owner.as_slice(),
				params: match owner {
					Some(_) => &[],
					None => &params,
				},
				docs: &docs,
			};
			self.direct(&format!("{bare}_{c_name}"), d, &body);
			let param = match owner {
				Some(_) => "self".to_string(),
				None => format!("value: {}", self.py_param(&ty)),
			};
			let code = format!(
				"def {member}({param}) -> Loan[{class}]:\n{}\t...",
				docstring(&docs, "\t")
			);
			out.push((code, (owner.is_none()).then(|| format!("{member} = _n.{member}\n"))));
		}
		self.on = on;
		out
	}

	/// Give `body`, the class of a record or enum, its [`Gen::conversions`], returning the
	/// names its borrows' class takes.
	pub(super) fn converts(&mut self, lent: &Lent, body: &mut Body) -> Vec<&'static str> {
		for (code, _) in self.conversions(lent) {
			body.native.push(indent_by(&code, 1));
		}
		match self.refs(lent).is_some() && self.abi.clone_value(&lent_ty(lent)) {
			true => vec!["clone"],
			false => Vec::new(),
		}
	}

	/// The C name of the class of the record or enum `ty`.
	fn c_owner(&self, ty: &Type) -> String {
		match ty {
			Type::Record(i) => self.abi.record(*i),
			Type::Enum(i) => self.abi.enumeration(*i),
			other => unreachable!("{other:?} has no class of its own"),
		}
	}

	/// The classes of `lent`'s borrows, if any, with the members its methods and traits left in
	/// [`Gen::lent`].
	pub(super) fn ref_classes(&mut self, lent: &Lent) {
		let [mut shared, exclusive] = std::mem::take(&mut self.lent);
		let Some(refs) = self.refs(lent).cloned() else {
			return;
		};
		let ty = lent_ty(lent);
		let of = self.py_ty(&ty);
		let clones = self.abi.clone_value(&ty);
		if !matches!(lent, Lent::Object(_)) && clones {
			self.clone_ref(lent, &refs, &of, &mut shared);
		}
		let what = match lent {
			Lent::Object(_) | Lent::Value(Type::Record(_) | Type::Enum(_)) => format!("`{of}`"),
			_ if clones => "value, which `clone` copies out".to_string(),
			_ => "value".to_string(),
		};
		let classes = [
			(
				Some(&refs.shared),
				format!("_n.Borrow, Ref[\"{of}\"]"),
				"A shared",
				shared,
			),
			(
				refs.exclusive.as_ref(),
				format!("{}, RefMut[\"{of}\"]", refs.shared),
				"An exclusive",
				exclusive,
			),
		];
		for (class, bases, how, body) in classes {
			let Some(class) = class else { continue };
			let mut members = vec!["\t__slots__ = ()\n".to_string()];
			members.extend(body.members());
			let _ = write!(
				self.py,
				"class {class}({bases}):\n\t\"\"\"{how} borrow of a Rust {what}: a use raises `ValueError` once what lent it changed, moved, or ended.\"\"\"\n\n{}\n\n",
				members.join("\n")
			);
		}
	}

	/// The members of a value's borrow that read it: `clone`, and equality and text, which
	/// read a copy.
	fn clone_ref(&mut self, lent: &Lent, refs: &Refs, of: &str, body: &mut Body) {
		let ty = lent_ty(lent);
		let stem = self.ref_stem(lent);
		let bare = self.bare(&stem).to_string();
		let class = &refs.shared;
		let on = std::mem::replace(&mut self.on, self.abi.on(&ty));
		let read = self.borrow(lent, Mutability::Not, "a[0]");
		let (c_name, arg) = match lent {
			Lent::Str => (self.abi.rt("ref_bytes"), "p0.bytes"),
			Lent::Bytes => (self.abi.rt("ref_bytes"), "p0"),
			_ => (format!("{stem}_clone_ref"), "p0"),
		};
		let lower = self.lower(&ty, "ret");
		let docs = "A copy of the value.";
		let d = Direct {
			member: "clone",
			place: Place::Member,
			property: false,
			owners: &[(self.t(&format!("ref_{stem}")), class.clone())],
			params: &[],
			docs,
		};
		self.direct(
			&format!("{bare}_clone_ref"),
			d,
			&format!(
				"let p0 = {read};\n\t\tlet mut status = 0;\n\t\tlet ret = rt::call(|| crate::{c_name}({arg}, &mut status));\n\t\ts.status(status, \"{class}.clone\")?;\n\t\ts.done();\n\t\t{lower}"
			),
		);
		self.on = on;
		body.native
			.push(format!("\tdef clone(self) -> {of}:\n\t\t\"\"\"{docs}\"\"\"\n\t\t...\n"));
		body.python.push(format!(
			"\tdef __eq__(self, other: _object) -> _bool:\n\t\treturn _same(self.clone(), other.clone() if _isinstance(other, {class}) else other)\n"
		));
		for text in ["str", "repr"] {
			body.python.push(format!(
				"\tdef __{text}__(self) -> _str:\n\t\treturn _{text}(self.clone())\n"
			));
		}
	}
}

/// How a method's receiver borrows its value.
pub(super) fn mutability(receiver: Option<Receiver>) -> Mutability {
	match receiver {
		Some(Receiver::Mut) => Mutability::Mut,
		_ => Mutability::Not,
	}
}

/// The type of what `lent` borrows.
pub(super) fn lent_ty(lent: &Lent) -> Type {
	match lent {
		Lent::Object(i) => Type::Object(*i),
		Lent::Value(ty) => ty.clone(),
		Lent::Str => Type::Str,
		Lent::Bytes => Type::Slice,
	}
}

/// The glue's expression of the `rt::Ref` `raw` as the C type of a borrow of `lent`.
fn typed(lent: &Lent, raw: &str) -> String {
	match lent {
		Lent::Str => format!("crate::rt::StrRef {{ bytes: crate::rt::BytesRef {{ raw: {raw} }} }}"),
		Lent::Bytes => format!("crate::rt::BytesRef {{ raw: {raw} }}"),
		_ => raw.to_string(),
	}
}
