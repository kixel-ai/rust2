use super::*;
use abi::{Back, Lent};

pub(super) struct Returned<'a> {
	pub back: &'a Back,
	pub owns_receiver: bool,
}

impl Gen<'_> {
	fn tag(&self, lent: &Lent) -> String {
		match lent {
			Lent::Object(i) => self.sw(&Type::Object(*i)),
			Lent::Str => "RustStr".into(),
			Lent::Bytes => "RustSliceU8".into(),
			Lent::Value(t @ (Type::Record(_) | Type::Enum(_) | Type::Int(_) | Type::Array(_))) => self.sw(t),
			Lent::Value(t) => format!("RustValue_{}", self.abi.value_stem(t)),
		}
	}

	pub(super) fn back(&self, returned: &Returned<'_>, expression: Option<&str>) -> String {
		let back = returned.back;
		let name = if back.m == Mutability::Mut { "RefMut" } else { "Ref" };
		let ty = format!("{name}<{}>", self.tag(&back.lent));
		let Some(e) = expression else {
			return if back.optional { format!("{ty}?") } else { ty };
		};
		let raw = match (&back.lent, back.m) {
			(Lent::Str, Mutability::Not) => format!("{e}.bytes.raw"),
			(Lent::Str, Mutability::Mut) => format!("{e}.shared.bytes.raw"),
			(_, Mutability::Mut) => format!("{e}.shared.raw"),
			_ => format!("{e}.raw"),
		};
		let owner = if returned.owns_receiver { ", c_owner_" } else { "" };
		if back.optional {
			format!("({raw}.ptr == nil ? nil : {ty}({raw}{owner}))")
		} else {
			format!("{ty}({raw}{owner})")
		}
	}

	pub(super) fn references(&mut self) {
		let abi = self.abi;
		let p = &abi.prefix;
		for (tag, ty, make, read, raw) in [
			("RustStr", "Swift.String", "str", "string", "bytes.raw"),
			("RustSliceU8", "Bytes", "buf", "bytes", "raw"),
		] {
			let _ = write!(
				self.types,
				r#"public enum {tag} {{}}

extension {ty} {{
	public func asRef() -> Ref<{tag}> {{
		Native.check()
		let buf = Native.view(self) {{ Native.copy($0) }}
		return Ref({p}_{make}_as_ref(buf).{raw}, Native.Loan {{ Native.free(buf) }})
	}}
}}

extension Ref where T == {tag} {{
	public func clone() throws(CheckError) -> {ty} {{
		defer {{ Swift.withExtendedLifetime(owner) {{}} }}
		var status: Swift.Int32 = 0
		let copy = {p}_ref_bytes(.init(raw: raw), &status)
		try Native.status(status, "clone")
		return Native.{read}(copy)
	}}
}}

"#
			);
		}
		for (stem, ty) in &abi.values {
			let tag = self.tag(&Lent::Value(ty.clone()));
			let sw = self.sw(ty);
			if tag != sw {
				let _ = writeln!(self.types, "public enum {tag} {{}}\n");
			}
			let (shared, exclusive) = abi.value_conversions(ty);
			let status = abi.value_status(ty);
			let on = abi.on(ty);
			let limited = !abi.api.on_all_static_targets(on);
			for (m, suffix, field, convert) in [(false, "", "", shared), (true, "Mut", ".shared", exclusive)] {
				if m && !abi::mutable_value(ty) {
					continue;
				}
				let name = camel(convert);
				let (open, close, value, decl) = if tag == sw {
					let ownership = if self.unique(ty) { "consuming " } else { "" };
					(
						format!("extension {sw} {{\n\t"),
						"\n}",
						"self",
						format!("public {ownership}func {name}()"),
					)
				} else {
					let ownership = if self.unique(ty) { "consuming " } else { "" };
					(
						String::new(),
						"",
						"value",
						format!("public func {name}_{}(_ value: {ownership}{sw})", self.bare(stem)),
					)
				};
				let mut body = vec!["Native.check()".to_string()];
				if limited {
					body.push(self.on(on, &name, "", true));
				}
				if self.arena(ty) {
					body.push(format!(
						"let a_ = Native.Arena(\"{name}\")\ndefer {{ a_.finish() }}\na_.mode = .element"
					));
				}
				let lowered = self.lower(ty, value);
				let throws = if status || limited { " throws(CheckError)" } else { "" };
				let arg = if status {
					body.push("var status: Swift.Int32 = 0".into());
					", &status"
				} else {
					""
				};
				body.push(format!("let loan = {stem}_{convert}({lowered}{arg}){field}"));
				if status {
					body.push(format!("try Native.status(status, \"{name}\")"));
				}
				body.push(format!(
					"return Ref{suffix}(loan.raw, Native.Loan {{ {stem}_ref_free(loan) }})"
				));
				let mut body = body.join("\n");
				if self.throwing(ty) {
					body = super::checked_body(&body);
				}
				let body = indent(&body);
				let body = if tag == sw {
					format!("{}\n\t", indent(&body))
				} else {
					format!("{body}\n")
				};
				let _ = writeln!(
					self.types,
					"{open}{decl}{throws} -> Ref{suffix}<{tag}> {{\n{body}}}{close}\n"
				);
			}
			if abi.clone_value(ty) {
				let lift = self.lift(ty, "copy");
				self.clone_ref(&tag, stem, &sw, &lift, on);
			}
		}
		for (view, (_, loan)) in &abi.views {
			let lent = match loan {
				Ty::BytesRef => Lent::Bytes,
				Ty::StrRef => Lent::Str,
				Ty::Ref(name) => Lent::Value(abi.values[name.strip_suffix("_ref").unwrap()].clone()),
				_ => unreachable!(),
			};
			self.view(view, &lent);
		}
	}

	fn clone_ref(&mut self, tag: &str, stem: &str, sw: &str, lift: &str, on: On) {
		let guard = self.on(on, "clone", "\n\t\t", true);
		let _ = write!(
			self.types,
			r#"extension Ref where T == {tag} {{
	public func clone() throws(CheckError) -> {sw} {{
		defer {{ Swift.withExtendedLifetime(owner) {{}} }}
		var status: Swift.Int32 = 0
		{guard}let copy = {stem}_clone_ref(.init(raw: raw), &status)
		try Native.status(status, "clone")
		return {lift}
	}}
}}

"#
		);
	}

	pub(super) fn object_refs(&mut self, i: usize, name: &str, stem: &str, unique: bool) {
		let name = unquote(name);
		let protocol = format!("{name}Ref");
		let protocol_mut = format!("{name}RefMut");
		let shared = if unique {
			format!("try body({stem}_as_ref(handle))")
		} else {
			format!("try handle.with(what) {{ try body({stem}_as_ref($0)) }}")
		};
		let exclusive = shared.replace("_as_ref(", "_as_mut(");
		let _ = write!(
			self.types,
			r#"public protocol {protocol}: ~Copyable {{
	func _with{name}<R: ~Copyable>(_ what: Swift.StaticString, _ body: ({stem}_ref) throws -> R) throws -> R
}}

public protocol {protocol_mut}: {protocol}, ~Copyable {{
	mutating func _with{name}Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: ({stem}_mut) throws -> R) throws -> R
}}

extension {name}: {protocol_mut} {{
	public func _with{name}<R: ~Copyable>(_ what: Swift.StaticString, _ body: ({stem}_ref) throws -> R) throws -> R {{
		{shared}
	}}

	public func _with{name}Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: ({stem}_mut) throws -> R) throws -> R {{
		{exclusive}
	}}
}}

extension Ref: {protocol} where T == {name} {{
	public func _with{name}<R: ~Copyable>(_ what: Swift.StaticString, _ body: ({stem}_ref) throws -> R) throws -> R {{
		try Swift.withExtendedLifetime(owner) {{ try body(.init(raw: raw)) }}
	}}
}}

extension RefMut: {protocol}, {protocol_mut} where T == {name} {{
	public func _with{name}<R: ~Copyable>(_ what: Swift.StaticString, _ body: ({stem}_ref) throws -> R) throws -> R {{
		try shared._with{name}(what, body)
	}}

	public mutating func _with{name}Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: ({stem}_mut) throws -> R) throws -> R {{
		try Swift.withExtendedLifetime(shared.owner) {{ try body(.init(shared: .init(raw: shared.raw))) }}
	}}
}}

"#
		);
		for (suffix, mutation, kind, shared) in [
			("", "", "ref", " || id == Swift.ObjectIdentifier(Ref<OWNER>.self)"),
			("Mut", "mutating ", "mut", ""),
		] {
			let shared = shared.replace("OWNER", &name);
			let _ = write!(
				self.types,
				r#"extension {protocol}{suffix} where Self: ~Copyable {{
	{mutation}func checked{name}{suffix}<R: ~Copyable>(_ what: Swift.StaticString, _ body: ({stem}_{kind}) throws -> R) throws -> R {{
		let id = Swift.ObjectIdentifier(Self.self)
		guard id == Swift.ObjectIdentifier({name}.self) || id == Swift.ObjectIdentifier(RefMut<{name}>.self){shared} else {{
			throw CheckError(function: "borrow", message: "invalid borrow capability")
		}}
		return try _with{name}{suffix}(what, body)
	}}
}}

"#
			);
		}
		let traits = self.abi.api.objects[i].traits;
		for (enabled, member, suffix) in [
			(traits.display, "description", "to_string"),
			(traits.debug, "debugDescription", "debug"),
		] {
			if enabled {
				let _ = write!(
					self.types,
					r#"extension Ref where T == {name} {{
	public var {member}: Swift.String {{
		get throws(CheckError) {{
			var status: Swift.Int32 = 0
			let text = {stem}_{suffix}_ref(.init(raw: raw), &status)
			try Native.status(status, "{name}.{member}")
			return Native.string(text)
		}}
	}}
}}

"#
				);
			}
		}
		if traits.clone {
			self.clone_ref(
				&name,
				stem,
				&name,
				&format!("{name}(raw: copy)"),
				self.abi.api.objects[i].on,
			);
		}
	}

	fn view(&mut self, c: &str, lent: &Lent) {
		let tag = self.tag(lent);
		let protocol = format!("View_{c}");
		let (ext, bound, input, open, close) = match lent {
			Lent::Str => (
				"Swift.String".to_string(),
				String::new(),
				"Swift.String".to_string(),
				"return try Native.view(self) { value in".to_string(),
				"\n}".to_string(),
			),
			Lent::Bytes => (
				"Swift.Span".to_string(),
				" where Element == Swift.UInt8".to_string(),
				"Swift.Span<Swift.UInt8>".to_string(),
				"return try Native.view(self) { value in".to_string(),
				"\n}".to_string(),
			),
			Lent::Value(t @ Type::List(Collection::Slice, elem)) if t.block().is_some() => {
				let sw = self.sw(elem);
				(
					"Swift.Span".to_string(),
					format!(" where Element == {sw}"),
					format!("Swift.Span<{sw}>"),
					format!(
						"return try Native.view(self, {}.init(ptr:len:owner:)) {{ value in",
						self.abi.list(elem)
					),
					"\n}".to_string(),
				)
			}
			Lent::Value(t) => {
				let sw = self.sw(t);
				let (ext, bound) = match t {
					Type::List(_, elem) => (
						"Swift.Array".to_string(),
						format!(" where Element == {}", self.sw(elem)),
					),
					_ => (sw.clone(), String::new()),
				};
				let mut open = String::new();
				if self.arena(t) {
					open.push_str("let a_ = Native.Arena(\"view\")\ndefer { a_.finish() }\na_.mode = .element\n");
				}
				let _ = write!(open, "let value = {}", self.lower(t, "self"));
				(ext, bound, sw, open, String::new())
			}
			_ => unreachable!(),
		};
		let set = "var arg = ".to_string() + c + "()\narg.is_view = true\narg.view = value\nreturn try body(arg)";
		let set = if close.is_empty() { set } else { indent(&set) };
		let body = indent(&indent(&format!("{open}\n{set}{close}")));
		let loan = Self::shared(lent, "raw");
		let _ = write!(
			self.types,
			r#"public protocol {protocol}: ~Copyable, ~Escapable {{
	func _{c}<R: ~Copyable>(_ body: ({c}) throws -> R) throws -> R
}}

extension {ext}: {protocol}{bound} {{
	public func _{c}<R: ~Copyable>(_ body: ({c}) throws -> R) throws -> R {{
{body}
	}}
}}

extension Ref: {protocol} where T == {tag} {{
	public func _{c}<R: ~Copyable>(_ body: ({c}) throws -> R) throws -> R {{
		var arg = {c}()
		arg.loan = {loan}
		return try Swift.withExtendedLifetime(owner) {{ try body(arg) }}
	}}
}}

extension RefMut: {protocol} where T == {tag} {{
	public func _{c}<R: ~Copyable>(_ body: ({c}) throws -> R) throws -> R {{
		try shared._{c}(body)
	}}
}}

extension {protocol} where Self: ~Copyable & ~Escapable {{
	func checked_{c}<R: ~Copyable>(_ body: ({c}) throws -> R) throws -> R {{
		let id = Swift.ObjectIdentifier(Self.self)
		guard id == Swift.ObjectIdentifier({input}.self) || id == Swift.ObjectIdentifier(Ref<{tag}>.self) || id == Swift.ObjectIdentifier(RefMut<{tag}>.self) else {{
			throw CheckError(function: "view", message: "invalid borrow capability")
		}}
		return try _{c}(body)
	}}
}}

"#
		);
	}

	fn shared(lent: &Lent, raw: &str) -> String {
		match lent {
			Lent::Str => format!(".init(bytes: .init(raw: {raw}))"),
			_ => format!(".init(raw: {raw})"),
		}
	}

	fn c_ref(&self, c: &Ty, raw: &str, m: Mutability) -> String {
		let c = self.c_sw(c);
		match m {
			Mutability::Not => format!("{c}(raw: {raw})"),
			Mutability::Mut => {
				let shared = c
					.strip_suffix("_mut")
					.map(|c| format!("{c}_ref"))
					.expect("a mutable reference has a shared C type");
				format!("{c}(shared: {shared}(raw: {raw}))")
			}
		}
	}

	pub(super) fn checked_arg(&self, lent: &Lent, c: &Ty, name: &str, k: usize, m: Mutability) -> (String, Arg) {
		let tag = self.tag(lent);
		let mut arg = Arg::default();
		let local = format!("loan{k}_");
		let (mode, suffix) = match m {
			Mutability::Mut => ("inout", "Mut"),
			Mutability::Not => ("borrowing", ""),
		};
		let decl = match (c, lent) {
			(Ty::View(c), _) => {
				arg.open = Some((format!("try {name}.checked_{c} {{ {local} in"), "}".into()));
				format!("borrowing some View_{c} & ~Copyable & ~Escapable")
			}
			(_, Lent::Object(_)) => {
				arg.open = Some((
					format!("try {name}.checked{tag}{suffix}(\"{HOST}\") {{ {local} in"),
					"}".into(),
				));
				format!("{mode} some {tag}Ref{suffix} & ~Copyable")
			}
			_ => {
				let raw = match m {
					Mutability::Mut => format!("{name}.shared.raw"),
					Mutability::Not => format!("{name}.raw"),
				};
				arg.exprs.push(match lent {
					Lent::Value(_) => self.c_ref(c, &raw, m),
					_ => Self::shared(lent, &raw),
				});
				return (format!("{mode} Ref{suffix}<{tag}>"), arg);
			}
		};
		arg.exprs.push(local);
		(decl, arg)
	}

	pub(super) fn checked_output(
		&mut self,
		declared: &Type,
		ok: &Type,
		backs: &[Option<Returned<'_>>],
		lift: bool,
	) -> String {
		let n = if let Type::Tuple(parts) = declared {
			parts.len()
		} else {
			1
		};
		if !backs.iter().take(n).any(Option::is_some) {
			return if lift {
				self.lift_outs(declared, ok)
			} else {
				self.sw(ok)
			};
		}
		let Type::Tuple(parts) = declared else {
			return self.back(backs[0].as_ref().unwrap(), lift.then_some("c_out_"));
		};
		let mut values = Vec::new();
		for (i, part) in parts.iter().enumerate() {
			let e = format!("c_out{i}_");
			values.push(match &backs[i] {
				Some(back) => self.back(back, lift.then_some(&e)),
				None if lift => self.lift(&strip_nested_refs(part), &e),
				None => self.sw(&strip_nested_refs(part)),
			});
		}
		if values.len() == 1 {
			return values.remove(0);
		}
		format!("({})", values.join(", "))
	}
}
