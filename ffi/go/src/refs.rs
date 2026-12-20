use super::*;
use abi::{Back, Lent};
use ir::Mutability;

impl Gen<'_> {
	pub(super) fn target(&mut self, lent: &Lent) -> String {
		match lent {
			Lent::Object(i) => self.qualified(&Type::Object(*i)),
			Lent::Str => self.go(&Type::Str),
			Lent::Bytes => self.go(&Type::Slice),
			Lent::Value(ty) => match ty {
				// Go erases container distinctions, e.g. Vec<u8> and Bytes both
				// become std.Bytes. A named slice keeps loans distinct while
				// still accepting the ordinary slice as the input to a view.
				Type::List(Collection::Slice, item)
					if matches!(
						**item,
						Type::Vec
							| Type::Box(_)
							| Type::List(..)
							| Type::Tuple(_)
							| Type::Option(_)
							| Type::Result(..)
							| Type::Arc(_)
							| Type::Ref(..)
					) =>
				{
					let slice = self.qualify(Packages::RT, "Slice");
					let tag = self.qualify(Packages::RT, &format!("Target_{}", self.abi.value_stem(ty)));
					format!("{slice}[{}, {tag}]", self.go(item))
				}
				Type::Record(_) | Type::Enum(_) | Type::Int(_) | Type::Array(_) | Type::List(Collection::Slice, _) => {
					self.go(ty)
				}
				_ => self.qualify(Packages::RT, &format!("Target_{}", self.abi.value_stem(ty))),
			},
		}
	}

	pub(super) fn reference(&mut self, lent: &Lent, mutable: bool) -> String {
		let name = self.qualify(Packages::RT, if mutable { "RefMut" } else { "Ref" });
		format!("{name}[{}]", self.target(lent))
	}

	pub(super) fn result_ref(&mut self, back: &Back) -> String {
		let prefix = if back.optional { "*" } else { "" };
		format!("{prefix}{}", self.reference(&back.lent, back.m == Mutability::Mut))
	}

	pub(super) fn borrowed(&mut self, back: &Back, out: &str, roots: &str) -> String {
		let target = self.target(&back.lent);
		let raw = format!("rawRef_({out})");
		let mut v = format!("p_rt.Borrow_[{target}]({raw}, {roots})");
		if back.m == Mutability::Mut {
			v = format!("p_rt.Exclusive_({v})");
		}
		if back.optional {
			v = format!("optionalRef_({v}, {raw})");
		}
		v
	}

	pub(super) fn ref_arg(&mut self, c: &Ty, ty: &Type, name: &str, k: &str, failed: &str) -> (String, String) {
		if let Ty::View(tag) = c {
			let (view, loan) = &self.abi.views[tag];
			let (v, l) = (self.c_go(view), self.c_go(loan));
			let lower = self.lower(ty, &format!("v{k}_"));
			let step = format!(
				"v{k}_, loan{k}_, view{k}_ := {name}.Parts_()\nvar value{k}_ {v}\nvar ref{k}_ {l}\nif view{k}_ {{\n\ta_.mode = element_\n\tvalue{k}_ = {lower}\n\ta_.mode = argument_\n}} else {{\n\traw_, slot_, err_ := loan{k}_.Acquire_()\n\tif err_ != nil {{ {failed} }}\n\tdefer loan{k}_.Release_(slot_)\n\tref{k}_ = typedRef_[{l}](raw_)\n}}"
			);
			return (step, format!("C.bool(view{k}_), value{k}_, ref{k}_"));
		}
		let step = format!(
			"raw{k}_, slot{k}_, err{k}_ := {name}.Acquire_()\nif err{k}_ != nil {{ {} }}\ndefer {name}.Release_(slot{k}_)",
			failed.replace("err_", &format!("err{k}_"))
		);
		(step, format!("typedRef_[{}](raw{k}_)", self.c_go(c)))
	}
}

impl Gen<'_> {
	pub(super) fn conversions_for(&mut self, lent: &Lent) {
		let abi = self.abi;
		let p = &abi.prefix;
		let (ty, stem, label) = match lent {
			Lent::Object(i) => {
				if !abi.api.objects[*i].traits.clone {
					return;
				}
				let c = abi.object(*i);
				(Type::Object(*i), abi::stem(&c).to_string(), pascal(self.bare(&c)))
			}
			Lent::Value(t) => {
				let stem = abi.value_stem(t);
				(t.clone(), stem.clone(), pascal(self.bare(&stem)))
			}
			Lent::Str => (Type::Str, format!("{p}_str"), "Str".into()),
			Lent::Bytes => (Type::Slice, format!("{p}_buf"), "SliceU8".into()),
		};
		let key = format!("borrow_{stem}");
		self.helper(&key, |g| g.conversion_code(lent, ty, stem, label));
	}

	fn conversion_code(&mut self, lent: &Lent, ty: Type, stem: String, label: String) -> String {
		let abi = self.abi;
		let p = &abi.prefix;
		let target = self.target(lent);
		let go = self.go(&ty);
		let shared = self.reference(lent, false);
		let mut out = String::new();
		let buffer = matches!(lent, Lent::Str | Lent::Bytes);
		if buffer {
			let input = if ty == Type::Str { "bufStr_(v)" } else { "a_.bufView(v)" };
			let _ = write!(
				out,
				"// {label}AsRef copies the view into stable Rust storage.\nfunc {label}AsRef(v {go}) {shared} {{\n\ta_ := &arena_{{}}\n\tdefer a_.finish()\n\tbuf := C.{p}_buf_copy({input})\n\tr := rawRef_(C.{stem}_as_ref(buf))\n\treturn p_rt.Storage_[{target}](r, buf.owner, func(unsafe.Pointer) {{ cBufFree(buf) }})\n}}\n\n"
			);
		} else if matches!(lent, Lent::Value(_)) {
			let (a, b) = abi.value_conversions(&ty);
			for (mutable, suffix) in [(false, a), (true, b)] {
				if mutable && !abi::mutable_value(&ty) {
					continue;
				}
				let name = self.claim(&format!("{label}{}", pascal(suffix)), format!("{stem}_{suffix}"));
				let result = self.reference(lent, mutable);
				let lower = self.lower(&ty, "v");
				let mut body = vec![
					"a_ := &arena_{}\ndefer a_.finish()".to_string(),
					format!("value_ := {lower}"),
				];
				let fails = self.fails(&ty) || abi.value_status(&ty);
				let ret = if fails {
					format!("({result}, error)")
				} else {
					result.clone()
				};
				if fails {
					body.push(format!("if a_.err != nil {{ return {result}{{}}, a_.err }}"));
				}
				let call = format!("{stem}_{suffix}");
				if abi.value_status(&ty) {
					let (step, value) = self.call(
						&call,
						&[
							("value".into(), abi.ty(&ty)),
							("status".into(), Ty::Out(Box::new(Ty::Status))),
						],
						&Ty::Ref(format!("{stem}_{}", if mutable { "mut" } else { "ref" })),
						&["value_".into()],
					);
					body.push(step);
					body.push(format!("if c_status_ != 0 {{ return {result}{{}}, p_rt.Status_(int32(c_status_), C.GoString(c_ret_.holder), \"{name}\") }}"));
					body.push(format!("raw_ := rawRef_({value})"));
					body.push("for _, held_ := range a_.held { held_.h.Moved() }".into());
				} else {
					body.push(format!("raw_ := rawRef_(C.{call}(value_))"));
				}
				body.push(format!("r_ := p_rt.Storage_[{target}](raw_, typedRef_[C.std_ref](raw_).ptr, func(unsafe.Pointer) {{ C.{stem}_ref_free(typedRef_[C.{stem}_ref](raw_)) }})"));
				let v = if mutable { "p_rt.Exclusive_(r_)" } else { "r_" };
				body.push(format!("return {v}{}", if fails { ", nil" } else { "" }));
				let _ = write!(
					out,
					"// {name} places v in stable Rust storage. Close the loan when done.\nfunc {name}(v {go}) {ret} {{\n{}\n}}\n\n",
					indent(&body.join("\n"))
				);
			}
		}
		if buffer || abi.clone_value(&ty) {
			let (c, input, ret) = if buffer {
				(format!("{p}_ref_bytes"), Ty::BytesRef, Ty::Buf)
			} else {
				(format!("{stem}_clone_ref"), Ty::Ref(format!("{stem}_ref")), abi.ty(&ty))
			};
			let name = self.claim(&format!("{label}CloneRef"), format!("clone of {stem}"));
			let zero = self.zero(&ty);
			let arg = format!("typedRef_[{}](raw_)", self.c_go(&input));
			let (step, value) = self.call(
				&c,
				&[
					("value".into(), input),
					("status".into(), Ty::Out(Box::new(Ty::Status))),
				],
				&ret,
				&[arg],
			);
			let lift = self.lift(&ty, &value);
			let _ = write!(
				out,
				"// {name} explicitly copies a checked borrow.\nfunc {name}(r {shared}) ({go}, error) {{\n\traw_, slot_, err_ := r.Acquire_()\n\tif err_ != nil {{ return {zero}, err_ }}\n\tdefer r.Release_(slot_)\n{}\n\tif c_status_ != 0 {{ return {zero}, p_rt.Status_(int32(c_status_), C.GoString(c_ret_.holder), \"{name}\") }}\n\treturn {lift}, nil\n}}\n\n",
				indent(&step)
			);
		}
		out
	}
}
