//! Generate typed conversions. Each composite is built in Rust's own ABI type. In
//! particular no padding, pointer, or inactive union arm crosses into JavaScript.
use super::*;

impl Gen<'_> {
	pub(super) fn kind(&self, i: usize) -> String {
		let name = self.abi.object(i);
		let stem = abi::stem(&name);
		let class = self.class(&name);
		let drop = if self.abi.checked[i] {
			format!("Some({stem}_drop)")
		} else {
			"None".into()
		};
		format!("runtime::Kind{{name:{class:?},tag:{name:?},free:{stem}_free,drop:{drop}}}")
	}
	pub(super) fn borrow(&self, lent: &Lent, m: Mutability, v: &str) -> String {
		wrap_ref(lent, &format!("cx.borrow({v},{})?", self.borrowing(lent, m)))
	}

	/// Borrow the receiver as the call reads the record after it: what does so, and the
	/// receiver after.
	pub(super) fn receive(&self, lent: &Lent, m: Mutability, v: &str) -> (String, String) {
		(
			format!("cx.receive({v},{});", self.borrowing(lent, m)),
			wrap_ref(lent, "cx.receiver()?"),
		)
	}

	/// The runtime's `Borrow` of `lent`.
	fn borrowing(&self, lent: &Lent, m: Mutability) -> String {
		let tag = self.ref_tag(lent);
		let kind = match lent {
			Lent::Object(i) => format!("Some({})", self.kind(*i)),
			_ => "None".into(),
		};
		let exclusive = m == Mutability::Mut;
		format!("runtime::Borrow{{tag:{tag:?},kind:{kind},exclusive:{exclusive}}}")
	}
	pub(super) fn view(&mut self, name: &str, lent: &Lent, t: &Type, v: &str) -> String {
		let tag = self.ref_tag(lent);
		let raw = wrap_ref(lent, "raw");
		let plain = self.lower(t, "plain");
		format!(
			"match cx.view({v},{tag:?})? {{runtime::View::Loan(raw)=>{name}{{is_view:false,value:ViewValue{{loan:{raw}}}}},runtime::View::Plain(plain)=>{name}{{is_view:true,value:ViewValue{{view:{plain}}}}}}}"
		)
	}
	pub(super) fn back(&self, b: &Back, e: &str, keep: &str) -> String {
		let tag = self.ref_tag(&b.lent);
		let raw = match b.lent {
			_ if b.m == Mutability::Mut => "",
			Lent::Bytes => ".raw",
			Lent::Str => ".bytes.raw",
			_ => "",
		};
		let result = format!("cx.reference({e}{raw},{tag:?},{keep})?");
		if b.optional {
			format!("if {e}{raw}.ptr.is_null(){{cx.undefined()}}else{{{result}}}")
		} else {
			result
		}
	}

	pub(super) fn lower(&mut self, t: &Type, v: &str) -> String {
		let abi = self.abi;
		let c = rs(&abi.ty(t));
		match t {
			Type::Box(x) | Type::Arc(x) | Type::Ref(_, x) => self.lower(x, v),
			Type::Bool => format!("cx.bool({v})?"),
			Type::Int(i) => format!("cx.{}({v})?", i.rust()),
			Type::NonZero(i) => self.lower(&Type::Int(*i), &format!("cx.std(runtime::Key::NonZeroGet,&[{v}])?")),
			Type::NonZeroU128 | Type::NonZeroI128 => self.lower(
				if *t == Type::NonZeroU128 {
					&Type::U128
				} else {
					&Type::I128
				},
				&format!("cx.std(runtime::Key::NonZeroGet,&[{v}])?"),
			),
			Type::U128 | Type::I128 => format!("cx.wide({v},{})?", *t == Type::I128),
			Type::F32 | Type::F64 => format!("cx.{c}({v})?"),
			Type::Char => format!("cx.u32(cx.std(runtime::Key::CharOf,&[{v}])?)?"),
			Type::Object(i) => format!("cx.handle({v},{})?", self.kind(*i)),
			Type::Str | Type::String => format!("cx.str_view({v})?"),
			Type::Bytes | Type::Vec | Type::Slice => format!("cx.bytes({v})?"),
			Type::Path | Type::PathBuf => format!("cx.bytes(cx.get({v},c\"bytes\")?)?"),
			Type::Array(_) => format!("{c}{{items:cx.fixed({v})?}}"),
			Type::Duration | Type::SocketAddr(_) | Type::IpAddr(_) => format!("cx.read::<{c}>({v})?"),
			Type::Unit => "()".into(),
			Type::Callback(i, _) => self.callback_arg(*i, v),
			Type::Waker => format!("cx.waker({v})?"),
			Type::Reader => format!("cx.reader({v})?"),
			Type::Future => format!("cx.foreign({v},false)?"),
			Type::PayloadFuture(_) => format!("cx.foreign({v},true)?"),
			Type::ValueFuture(o) => self.value_future(o, &c, v),
			_ => {
				let key = (false, t.clone());
				if let Some(f) = self.helpers.get(&key) {
					return format!("{f}(cx,{v})?");
				}
				let name = format!("lower{}", self.helpers.len());
				self.helpers.insert(key, name.clone());
				let expr = match t {
					Type::Record(i) if abi.api.records[*i].opaque.is_some() => format!("cx.opaque::<{c}>(v)?"),
					Type::Record(i) => {
						let fields = &abi.api.records[*i].fields;
						self.fields_in(fields, field_names(fields), |init| format!("{c}{{{init}}}"))
					}
					Type::Enum(i) => {
						let en = &abi.api.enums[*i];
						let mut arms = String::new();
						for (n, var) in en.variants.iter().enumerate() {
							if !self.here(var.on) {
								continue;
							}
							let result = if en.plain() {
								var.discriminant.to_string()
							} else if var.fields.is_empty() {
								format!("{c}{{tag:{n},u:std::mem::zeroed()}}")
							} else {
								let payload = abi::payload(&c, &var.name);
								self.fields_in(&var.fields, variant_fields(&var.fields), |init| {
									format!("{c}{{tag:{n},u:{c}_union{{v{n}:{payload}{{{init}}}}}}}")
								})
							};
							let _ = write!(
								arms,
								"{:?}=>{{cx.on({},{:?})?;{result}}},",
								var.name, var.on.0, var.name
							);
						}
						let tag = if en.plain() { "v" } else { "cx.get(v,c\"tag\")?" };
						format!(
							"match cx.string({tag})?.as_str(){{{arms} _=>return cx.range(\"invalid variant of {c}\")}}"
						)
					}
					Type::Tuple(items) => {
						let fields = items
							.iter()
							.enumerate()
							.map(|(i, t)| format!("_{i}: {},", self.lower(t, &format!("cx.at(v,{i})?"))))
							.collect::<String>();
						format!("{c}{{{fields}}}")
					}
					Type::Option(inner) => {
						let none = if undefinable(inner) {
							"cx.none(v)?"
						} else {
							"cx.absent(v)"
						};
						let item = if let Some(some) = nested(inner) {
							// A nested option has its own tag even if its payload can be undefined.
							let item = self.lower(some, "cx.get(v,c\"value\")?");
							let ty = rs(&abi.ty(inner));
							let inner = if Abi::nullable(some) {
								item
							} else {
								format!("{ty}{{some:true,value:{item}}}")
							};
							format!("if cx.none(v)?{{std::mem::zeroed()}}else{{{inner}}}")
						} else {
							self.lower(inner, "v")
						};
						let some = if Abi::nullable(inner) {
							item
						} else {
							format!("{c}{{some:true,value:{item}}}")
						};
						format!("if {none}{{std::mem::zeroed()}}else{{{some}}}")
					}
					Type::Result(ok, err) => {
						let mut branches = vec![];
						for (kind, field, ty) in [(true, "value", ok), (false, "error", err)] {
							let init = if **ty == Type::Unit {
								String::new()
							} else {
								format!("{field}: {},", self.lower(ty, &format!("cx.get(v,c{field:?})?")))
							};
							branches.push(format!("{c}{{ok:{kind},{init}..std::mem::zeroed()}}"));
						}
						format!(
							"if cx.bool(cx.get(v,c\"ok\")?)?{{{}}}else{{{}}}",
							branches[0], branches[1]
						)
					}
					Type::List(coll, item) => {
						let length = if let Collection::Array(n) = coll {
							format!("Some({n})")
						} else {
							"None".into()
						};
						if let Some(block) = t.block() {
							format!("cx.block(v,{:?},{length})?", typed_array(block))
						} else {
							let class = self
								.native(t)
								.map_or("None".to_string(), |n| format!("Some(runtime::Key::{})", n.class()));
							let read = self.lower(item, "item");
							format!("cx.list(v,{class},{length},|item|Ok({read}))?")
						}
					}
					Type::Range(i) | Type::Bounds(i) => {
						let ty = if matches!(t, Type::Bounds(_)) {
							Type::Bound(*i)
						} else {
							Type::Int(*i)
						};
						let (a, b) = (self.lower(&ty, "a0"), self.lower(&ty, "a1"));
						let shape = shape(["start", "end"], &[0, 0]);
						format!("cx.fields(v,{shape},|[a0,a1]|Ok({c}{{start:{a},end:{b}}}))?")
					}
					Type::Bound(i) => format!("cx.bound(v,|x|Ok({}))?", self.lower(&Type::Int(*i), "x")),
					_ => unreachable!("no Node input {t:?}"),
				};
				let _ = writeln!(
					self.rust,
					"unsafe fn {name}(cx:&Cx,v:Value)->JsResult<{c}>{{unsafe{{Ok({expr})}}}}"
				);
				format!("{name}(cx,{v})?")
			}
		}
	}

	/// Read the fields `names` of `v`, each converted into the C struct `make` writes.
	fn fields_in(&mut self, fields: &[Field], names: Vec<String>, make: impl FnOnce(String) -> String) -> String {
		let how: Vec<u8> = fields.iter().map(|field| self.how(&field.ty)).collect();
		let mut init = String::new();
		for (i, (field, how)) in fields.iter().zip(&how).enumerate() {
			let value = match how {
				0 => self.lower(&field.ty, &format!("a{i}")),
				_ => self.lower_opened(&field.ty, &format!("a{i}")),
			};
			let _ = write!(init, "f{i}: {value},");
		}
		let args: Vec<String> = (0..fields.len()).map(|i| format!("a{i}")).collect();
		format!(
			"cx.fields(v,{},|[{}]|Ok({}))?",
			shape(&names, &how),
			args.join(","),
			make(init)
		)
	}

	/// How `@rust2/std` passes a field of type `t`, as its `reader` numbers it: opening an
	/// object there saves a call of its own.
	fn how(&self, t: &Type) -> u8 {
		match t.base() {
			Type::Object(_) => 1,
			_ if self.opaque(t) => 1,
			Type::Bytes | Type::Vec | Type::Slice => 2,
			_ => 0,
		}
	}

	/// [`Gen::lower`] of a field that `how` had `@rust2/std` open.
	fn lower_opened(&self, t: &Type, v: &str) -> String {
		match t.base() {
			Type::Object(i) => format!("cx.opened_handle({v},{})?", self.kind(*i)),
			t @ Type::Record(_) => format!("cx.opened_opaque::<{}>({v})?", rs(&self.abi.ty(t))),
			_ => format!("cx.opened_bytes({v})?"),
		}
	}

	pub(super) fn returned(&mut self, t: &Type, v: &str) -> String {
		match t {
			t if lends(t) => format!("cx.return_bytes({v})?"),
			Type::Option(x) if lends(x) => format!("if {v}.is_none(){{cx.undefined()}}else{{cx.return_bytes({v})?}}"),
			_ => self.lift(t, v),
		}
	}

	pub(super) fn lift(&mut self, t: &Type, v: &str) -> String {
		let abi = self.abi;
		match t {
			Type::Box(x) | Type::Arc(x) | Type::Ref(_, x) => self.lift(x, v),
			Type::Unit => "cx.undefined()".into(),
			Type::Bool => format!("cx.boolean({v})"),
			Type::Int(Int::U64 | Int::Usize) => format!("cx.u64v({v} as u64)"),
			Type::Int(Int::I64 | Int::Isize) => format!("cx.i64v({v} as i64)"),
			Type::Int(_) => format!("cx.number({v} as f64)"),
			Type::U128 | Type::I128 => format!("cx.wide_value({v},{})?", *t == Type::I128),
			Type::NonZero(_) | Type::NonZeroU128 | Type::NonZeroI128 => {
				let number = match t {
					Type::NonZero(i) => Type::Int(*i),
					Type::NonZeroU128 => Type::U128,
					_ => Type::I128,
				};
				format!("cx.std(runtime::Key::NonZero,&[{}])?", self.lift(&number, v))
			}
			Type::F32 | Type::F64 | Type::Duration | Type::SocketAddr(_) | Type::IpAddr(_) => format!("cx.write({v})?"),
			Type::Char => format!("cx.std(runtime::Key::CharCode,&[cx.uint32({v})])?"),
			Type::Object(i) => format!("cx.owned({v},{})?", self.kind(*i)),
			Type::Str | Type::String => format!("cx.text({v},true)?"),
			Type::Bytes => format!("cx.return_bytes({v})?"),
			Type::Slice | Type::Vec => format!("cx.copy({v})?"),
			Type::Path | Type::PathBuf => format!("cx.object({},[cx.copy({v})?])?", shape(["bytes"], &[])),
			Type::Array(_) => format!("cx.uint8(&{v}.items)?"),
			Type::Waker => format!("cx.waker_value({v})?"),
			Type::Payload => format!("cx.payload({v}.data)?"),
			_ => {
				let key = (true, t.clone());
				if let Some(f) = self.helpers.get(&key) {
					return format!("{f}(cx,{v})?");
				}
				let name = format!("lift{}", self.helpers.len());
				self.helpers.insert(key, name.clone());
				let c = rs(&abi.ty(t));
				let expr = match t {
					Type::Record(i) if abi.api.records[*i].opaque.is_some() => "cx.make_opaque(v)?".into(),
					Type::Record(i) => {
						let fields = &abi.api.records[*i].fields;
						let (values, how) = self.fields_out(fields, "v");
						format!("cx.object({},[{values}])?", shape(field_names(fields), &how))
					}
					Type::Enum(i) => {
						let en = &abi.api.enums[*i];
						let mut arms = String::new();
						for (n, var) in en.variants.iter().enumerate() {
							if !self.here(var.on) {
								continue;
							}
							let tag = format!("cx.str({:?})", var.name);
							if en.plain() {
								let _ = write!(arms, "{}=>{tag},", var.discriminant);
							} else {
								let (values, mut how) = self.fields_out(&var.fields, &format!("v.u.v{n}"));
								how.insert(0, 0);
								let names = std::iter::once("tag".to_owned()).chain(variant_fields(&var.fields));
								let shape = shape(names, &how);
								let _ = write!(arms, "{n}=>cx.object({shape},[{tag},{values}])?,");
							}
						}
						let tag = if en.plain() { "v" } else { "v.tag" };
						format!("match {tag}{{{arms}_=>return cx.range(\"invalid variant of {c}\")}}")
					}
					Type::Tuple(items) => {
						let fields = items
							.iter()
							.enumerate()
							.map(|(i, t)| self.lift(t, &format!("v._{i}")))
							.collect::<Vec<_>>();
						format!("cx.array(&[{}])?", fields.join(","))
					}
					Type::Option(inner) => {
						let (test, value) = if Abi::nullable(inner) {
							(
								if matches!(inner.base(), Type::Object(_)) {
									"v.is_null()"
								} else {
									"v.ptr.is_null()"
								},
								"v",
							)
						} else {
							("!v.some", "v.value")
						};
						let none = if undefinable(inner) {
							"cx.cached(runtime::Key::None)"
						} else {
							"cx.undefined()"
						};
						let some = if let Some(x) = nested(inner) {
							let (none, item) = if Abi::nullable(x) {
								let null = if matches!(x.base(), Type::Object(_)) {
									"is_null()"
								} else {
									"ptr.is_null()"
								};
								(format!("{value}.{null}"), value.to_string())
							} else {
								(format!("!{value}.some"), format!("{value}.value"))
							};
							let some = Self::wrap("Some", self.lift_field(x, &item));
							format!("if {none}{{cx.cached(runtime::Key::None)}}else{{{some}}}")
						} else {
							self.lift(inner, value)
						};
						format!("if {test}{{{none}}}else{{{some}}}")
					}
					Type::Result(ok, err) => {
						let yes = Self::wrap("Ok", self.lift_field(ok, "v.value"));
						let no = if **err == Type::Unit {
							("cx.unit_error()?".into(), 0)
						} else {
							self.lift_field(err, "v.error")
						};
						let no = Self::wrap("Err", no);
						format!("if v.ok{{{yes}}}else{{{no}}}")
					}
					Type::List(_, item) => {
						let free = abi::stem(&c);
						let list = if let Some(block) = t.block() {
							format!("cx.block_value(v,{:?})?", typed_array(block))
						} else {
							let elem = self.lift(item, "item");
							format!("cx.list_value(v,|item|Ok({elem}))?")
						};
						let result = self.native(t).map_or("items".to_string(), |n| {
							format!("cx.collection(runtime::Key::{},items)?", n.class())
						});
						format!("{{let items={list}; {free}_free({c}{{len:0,..v}});{result}}}")
					}
					Type::Range(i) | Type::Bounds(i) => {
						let ty = if matches!(t, Type::Bounds(_)) {
							Type::Bound(*i)
						} else {
							Type::Int(*i)
						};
						let (start, end) = (self.lift(&ty, "v.start"), self.lift(&ty, "v.end"));
						format!("cx.object({},[{start},{end}])?", shape(["start", "end"], &[]))
					}
					Type::Bound(i) => format!("cx.bound_value(v.kind,{})?", self.lift(&Type::Int(*i), "v.value")),
					_ => unreachable!("no Node output {t:?}"),
				};
				let _ = writeln!(
					self.rust,
					"unsafe fn {name}(cx:&Cx,v:{c})->JsResult<Value>{{unsafe{{Ok({expr})}}}}"
				);
				format!("{name}(cx,{v})?")
			}
		}
	}

	/// The fields' values, and how `@rust2/std` makes each, as its `maker` numbers it.
	fn fields_out(&mut self, fields: &[Field], v: &str) -> (String, Vec<u8>) {
		let mut values = String::new();
		let mut how = Vec::new();
		for (i, field) in fields.iter().enumerate() {
			let (value, made) = self.lift_field(&field.ty, &format!("{v}.f{i}"));
			let _ = write!(values, "{value},");
			how.push(made);
		}
		(values, how)
	}

	/// [`Gen::lift`] of a field, and how `@rust2/std` makes it: making an opaque value there
	/// saves a call of its own.
	pub(super) fn lift_field(&mut self, t: &Type, v: &str) -> (String, u8) {
		if self.opaque(t) {
			(format!("cx.sealed({v})?"), 1)
		} else {
			(self.lift(t, v), 0)
		}
	}

	pub(super) fn opaque(&self, t: &Type) -> bool {
		matches!(t.base(), Type::Record(i) if self.abi.api.records[*i].opaque.is_some())
	}

	/// The `Ok`, `Err` or `Some`, as `key` names it, of a `value` made as `how` says.
	pub(super) fn wrap(key: &str, (value, how): (String, u8)) -> String {
		if key == "Ok" && value == "cx.undefined()" {
			return "cx.cached(runtime::Key::Done)".into();
		}
		if how == 0 {
			return format!("cx.std(runtime::Key::{key},&[{value}])?");
		}
		let (names, tag): (&[_], _) = match key {
			"Ok" => (&["ok", "value"], "cx.boolean(true),"),
			"Err" => (&["ok", "error"], "cx.boolean(false),"),
			_ => (&["value"], ""),
		};
		let mut hows = vec![0; names.len()];
		hows[names.len() - 1] = how;
		format!("cx.object({},[{tag}{value}])?", shape(names, &hows))
	}
}
/// The runtime's `Shape` of an object's fields, read or built as `how` says.
fn shape(names: impl IntoIterator<Item = impl AsRef<str>>, how: &[u8]) -> String {
	let names: String = names.into_iter().map(|name| format!("c{:?},", name.as_ref())).collect();
	format!("&runtime::Shape{{names:&[{names}],how:&{how:?}}}")
}
fn wrap_ref(lent: &Lent, raw: &str) -> String {
	match lent {
		Lent::Bytes => format!("rt::BytesRef{{raw:{raw}}}"),
		Lent::Str => format!("rt::StrRef{{bytes:rt::BytesRef{{raw:{raw}}}}}"),
		_ => raw.into(),
	}
}
