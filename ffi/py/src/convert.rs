//! The glue's conversions between Python's objects and Rust's own values, and the calls made
//! with them, as [`rust2_c::glue::Direct`] says: a value is parsed attached to the interpreter,
//! the call is made of what was parsed, and what it returned is made Python's attached again.

use rust2_ir::ir::Closure;

use super::*;

/// Who holds what Python passes for as long as Rust reads it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Hold {
	/// The call's own argument, which lends its text and bytes.
	Lent,
	/// The call's own argument, which a future outlives, so owns what it reads.
	Owned,
	/// What holds it may let go of it meanwhile, so the call owns what it reads.
	Nested,
}

/// What the scope of what Python hands back that holds objects starts with.
const HELD: &str = "let s = &mut py::Held::default();";

/// The steps of a call Python makes, each a function of the glue's that captures nothing, so
/// the runtime's one copy of what runs them serves every call of the same types.
pub(super) struct Steps {
	/// The statements parsing the arguments `a`, which hold in `s` what the call must outlive.
	pub(super) parse: Vec<String>,
	/// The locals they parse into, which `body` reads.
	pub(super) values: Vec<String>,
	pub(super) class: CallClass,
	pub(super) body: rust2_c::glue::Body,
	/// The expression, an `R<Obj>`, of the result `r`.
	pub(super) lower: String,
	/// For a future, whether its call ran it already, so its first poll waits for its `await`.
	pub(super) future: Option<bool>,
}

impl Steps {
	/// Those of a synchronous call of `class`, parsing each of `values` as its statement says.
	pub(super) fn new(values: &[(&str, String)], class: CallClass, body: rust2_c::glue::Body, lower: String) -> Self {
		Self {
			parse: values.iter().map(|(p, read)| format!("let {p} = {read};")).collect(),
			values: values.iter().map(|(p, _)| p.to_string()).collect(),
			class,
			body,
			lower,
			future: None,
		}
	}
}

/// What a Python function a [`Gen::upcall`] calls is, and what it takes and returns.
pub(super) struct Upcall<'t> {
	/// What an abort names it by.
	pub(super) what: &'t str,
	/// Each value Rust lends it, in the locals `c0`, `c1`, and so on.
	pub(super) lent: Vec<&'t Type>,
	pub(super) ret: &'t Type,
	/// The registry's index of the exception whose error its `Result` fails with.
	pub(super) exception: Option<String>,
}

impl Gen<'_> {
	/// Whether a value of `ty` Python passes holds an object, which the call then holds.
	pub(super) fn keeps(&self, ty: &Type) -> bool {
		let mut handles = Vec::new();
		self.abi.api.handles(ty, &mut handles, &mut Vec::new());
		!handles.is_empty()
	}

	/// The `#[cfg]` an item only some targets have takes, on `on`.
	pub(super) fn gate(&self, on: On) -> String {
		(self.abi.cfg(on)).map_or_else(String::new, |cfg| format!("#[cfg({cfg})]\n"))
	}

	/// The glue's constant for the fields `names` of the class registered under `key`, defined
	/// once.
	pub(super) fn fields(&mut self, key: &str, names: &[String]) -> String {
		let fields = format!("F_{key}");
		if self.helpers.insert(fields.clone()) {
			let keys: Vec<String> = names.iter().map(|name| self.key(name)).collect();
			let _ = writeln!(
				self.glue,
				"static {fields}: py::Fields<{}> = py::Fields({}, [{}]);\n",
				names.len(),
				self.t(key),
				keys.join(", ")
			);
		}
		format!("&{fields}")
	}

	/// The glue's expression, an `R` of the form [`rust2_c::glue::Direct::parsed`] says, of the
	/// Python object `o`, a value of `ty`. An object in it is held in the scope `s`.
	pub(super) fn lift(&mut self, ty: &Type, o: &str, hold: Hold) -> String {
		self.lift_mode(ty, o, hold, Mode::Value)
	}

	fn lift_mode(&mut self, ty: &Type, o: &str, hold: Hold, mode: Mode) -> String {
		if mode == Mode::Key && self.key_kind(ty) == keys::Kind::Wrapped {
			let class = self.register("HASH_KEY", "_std.Key".into());
			let raw = self.key("_raw");
			let read = self.lift_mode(ty, "payload.ptr()", Hold::Nested, Mode::Payload);
			return format!("py::field({o}, {class}, {raw}).and_then(|payload| {read})");
		}
		let mode = if mode == Mode::Key { Mode::Payload } else { mode };
		if mode == Mode::Payload {
			match ty {
				Type::Vec | Type::Slice => return format!("py::key_in({o})"),
				Type::Bytes => return format!("py::key_in({o}).map(::bytes::Bytes::from)"),
				Type::Path | Type::PathBuf | Type::SocketAddr(_) => {
					let (class, attr) = if let Type::SocketAddr(family) = ty {
						let class = match family {
							Family::Any => self.register("SOCKET_KEY", "_std.SocketKey".into()),
							_ => self.key_class(ty),
						};
						(class, self.key("_tuple"))
					} else {
						(self.register("PATH_KEY", "_std.PathKey".into()), self.key("path"))
					};
					let read = self.lift(ty, "value.ptr()", Hold::Nested);
					return format!("py::field({o}, {class}, {attr}).and_then(|value| {read})");
				}
				Type::List(Collection::BTreeSet | Collection::BTreeMap | Collection::Array(_), _) => {
					let class = self.key_class(ty);
					let read = self.lift_list(ty, o, mode);
					return format!("py::check({o}, {class}).and_then(|_| {read})");
				}
				_ => {}
			}
		}
		let abi = self.abi;
		let s = match self.keeps(ty) {
			true => ", s",
			false => "",
		};
		// An object nested in a value is kept, as what holds it may let go of it.
		let held = match hold {
			Hold::Lent | Hold::Owned => "py::hold",
			Hold::Nested => "py::held",
		};
		match ty {
			Type::ValueFuture(output) => format!("py::value_future_in({o}, {})", self.value_future(output)),
			Type::Const(_) => unreachable!("a const argument is no value"),
			Type::Jni(_) => unreachable!("only Kotlin exports what takes a JNI value"),
			Type::Js(_) => unreachable!("only the web binding exports what takes or returns a JavaScript object"),
			Type::Array(n) => format!("py::array_in::<{n}>({o})"),
			Type::Bool => format!("py::bool_in({o})"),
			Type::Int(int) => format!("py::int_in::<{}>({o})", int.rust()),
			Type::NonZero(int) => format!(
				"py::nonzero_in({o}, py::int_in::<{}>, ::std::num::NonZero::new)",
				int.rust()
			),
			Type::F32 => format!("py::f32_in({o})"),
			Type::F64 => format!("py::float_in({o})"),
			Type::Char => format!("py::char_in({o})"),
			Type::Str if hold == Hold::Lent => format!("py::str_in({o})"),
			Type::Str | Type::String => format!("py::string_in({o})"),
			Type::Slice if hold == Hold::Lent => format!("py::bytes_in({o})"),
			Type::Slice | Type::Vec => format!("py::vec_in({o})"),
			Type::Bytes => format!("py::shared_in({o})"),
			Type::Path | Type::PathBuf => format!("py::path_in({o})"),
			Type::U128 => format!("py::u128_in({o})"),
			Type::I128 => format!("py::i128_in({o})"),
			Type::NonZeroU128 => format!("py::nonzero_in({o}, py::u128_in, ::std::num::NonZero::new)"),
			Type::NonZeroI128 => format!("py::nonzero_in({o}, py::i128_in, ::std::num::NonZero::new)"),
			Type::Duration => format!("py::duration_in({o})"),
			Type::SocketAddr(family) | Type::IpAddr(family) => format!("py::{}_in({o})", addr_fn(ty, *family)),
			Type::List(..) => self.lift_list(ty, o, mode),
			Type::Result(ok, err) => {
				let t_ok = self.register("OK", "_std.Ok".to_string());
				let t_err = self.register("ERR", "_std.Err".to_string());
				let (value, error) = (self.key("value"), self.key("error"));
				let mut side = |ty: &Type| match ty {
					Type::Unit => "py::unit_in(x.ptr())".to_string(),
					ty => self.lift_mode(ty, "x.ptr()", Hold::Nested, mode),
				};
				let (ok, err) = (side(ok), side(err));
				format!(
					"(if py::is({o}, {t_ok}) {{ py::attr({o}, {value}).and_then(|x| {ok}).map(Ok) }} else {{ py::field({o}, {t_err}, {error}).and_then(|x| {err}).map(Err) }})"
				)
			}
			Type::Option(inner) => match inner.base() {
				Type::Object(i) => format!("py::opt({o}, {}, s, {held})", self.t(&abi.object(*i))),
				// An `Option` inside is the runtime's, holding its `T` or `None`.
				Type::Option(_) => {
					let t = self.register("OPTION", "_std.Option".to_string());
					let value = self.key("value");
					let some = self.lift_mode(inner, "x.ptr()", Hold::Nested, mode);
					format!(
						"(if py::is_none({o}) {{ Ok(None) }} else {{ py::field({o}, {t}, {value}).and_then(|x| {some}).map(Some) }})"
					)
				}
				_ => {
					let some = self.lift_mode(inner, o, hold, mode);
					format!("(if py::is_none({o}) {{ Ok(None) }} else {{ {some}.map(Some) }})")
				}
			},
			// Parsed as what it holds, where that is parsed apart.
			Type::Box(inner) if !self.rust.deferred(ty) => {
				format!("{}.map(::std::boxed::Box::new)", self.lift_mode(inner, o, hold, mode))
			}
			// An `Arc` is its object's handle, whose owned value Rust moves into a new one.
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.lift_mode(inner, o, hold, mode),
			Type::Record(i) => format!("r_{}({o}{s})", abi.record(*i)),
			Type::Enum(i) => format!("r_{}({o}{s})", abi.enumeration(*i)),
			Type::Object(i) => format!("{held}({o}, {}, s)", self.t(&abi.object(*i))),
			Type::Callback(i, form) => {
				let c = abi.callback(*i);
				let given = self.rust.callback(*form, &format!("Py_{c}(given)"));
				format!("py::callback({o}, {}, |given| {given})", self.t(&c))
			}
			Type::Waker => format!("py::waker_in({o})"),
			Type::Reader => format!("py::reader_in({o})"),
			Type::Future => format!("py::future_in({o})"),
			Type::PayloadFuture(_) => format!("py::payload_future_in({o})"),
			Type::Range(int) => format!("py::range_in::<{}>({o})", int.rust()),
			Type::Bound(_) | Type::Bounds(_) => format!("r_{}({o})", abi.range(ty)),
			Type::Tuple(elements) => {
				let names: Vec<String> = (0..elements.len()).map(|k| format!("x{k}")).collect();
				let items: String = (elements.iter().zip(&names).enumerate())
					.map(|(k, (ty, x))| self.lift_mode(ty, x, Hold::Nested, element(mode, k)) + "?, ")
					.collect();
				format!("py::items({o}).and_then(|[{}]| Ok(({items})))", names.join(", "))
			}
			Type::Unit | Type::Payload | Type::Closure(..) => unreachable!("{ty:?} is no value Python passes"),
		}
	}

	/// [`Gen::lift_mode`] of a list of any collection: a mapping's pairs or any iterable's items.
	fn lift_list(&mut self, ty: &Type, o: &str, mode: Mode) -> String {
		let Type::List(collection, elem) = ty else {
			unreachable!("{ty:?} is no list")
		};
		if let Some(number) = ty.block()
			&& (mode == Mode::Value || !matches!(collection, Collection::Array(_)))
		{
			let read = format!("py::block_in::<{}>({o})", super::number(number));
			return self.gathered(ty, read);
		}
		let item = items(*collection, mode);
		let read = self.lift_mode(elem, "o", Hold::Nested, item);
		let each = match item {
			Mode::Entry | Mode::TreeEntry => "map_in",
			_ => "list_in",
		};
		self.gathered(ty, format!("py::{each}({o}, |o| {read})"))
	}

	/// The parsed form of the list `ty` of `items`, an `R` of a `Vec` of its own.
	fn gathered(&self, ty: &Type, items: String) -> String {
		match ty {
			Type::List(Collection::Array(n), _) if self.rust.deferred(ty) => format!("py::counted({items}, {n})"),
			Type::List(Collection::Array(n), _) => format!("py::sized::<_, {n}>({items})"),
			ty => match self.rust.collected(ty, "v") {
				same if same == "v" => items,
				made => format!("{items}.map(|v| {made})"),
			},
		}
	}

	/// The glue's expression, an `R<Obj>`, of the Rust value `v` of `ty`, which owns all it holds.
	pub(super) fn lower(&mut self, ty: &Type, v: &str) -> String {
		self.lower_mode(ty, v, Mode::Value)
	}

	fn lower_mode(&mut self, ty: &Type, v: &str, mode: Mode) -> String {
		if mode == Mode::Key && self.key_kind(ty) == keys::Kind::Wrapped {
			let class = self.register("HASH_KEY", "_std.Key".into());
			let write = self.lower_mode(ty, v, Mode::Payload);
			return format!("py::call_py(py::ty({class}), [{write}])");
		}
		let mode = if mode == Mode::Key { Mode::Payload } else { mode };
		if mode == Mode::Payload {
			match ty {
				Type::Vec | Type::Bytes | Type::Slice => return format!("py::lent_bytes(&{v}[..])"),
				Type::Path | Type::PathBuf => {
					let class = self.register("PATH_DECODE", "_std.PathKey._decoded".into());
					return format!("py::path_key(&{v}, {class})");
				}
				Type::SocketAddr(_) => {
					let class = self.register("SOCKET_DECODE", "_std.socket_key".into());
					let write = self.lower(ty, v);
					return format!("py::call_py(py::ty({class}), [{write}])");
				}
				Type::List(Collection::BTreeSet | Collection::BTreeMap | Collection::Array(_), _) => {
					let class = self.key_class(ty);
					let list = self.lower_list(ty, v, mode);
					return format!("py::call_py(py::ty({class}), [{list}])");
				}
				_ => {}
			}
		}
		let abi = self.abi;
		match ty {
			Type::Const(_) => unreachable!("a const argument is no value"),
			Type::Jni(_) => unreachable!("only Kotlin exports what takes a JNI value"),
			Type::Js(_) => unreachable!("only the web binding exports what takes or returns a JavaScript object"),
			Type::Array(n) => format!("py::array_out(&{v}, {})", self.t(&abi.array(*n))),
			Type::Unit => "py::none()".to_string(),
			Type::Bool => format!("py::bool_out({v})"),
			Type::Int(int) => integer(*int, v),
			Type::NonZero(int) => format!("py::nonzero_out({})", integer(*int, &format!("{v}.get()"))),
			Type::F32 => format!("py::f32_out({v})"),
			Type::F64 => format!("py::float_out({v})"),
			Type::Char => format!("py::char_out({v})"),
			Type::Str | Type::String => format!("py::str_out(&{v}[..])"),
			Type::Slice | Type::Vec => format!("py::bytes_out(::bytes::Bytes::from({v}))"),
			Type::Bytes => format!("py::bytes_out({v})"),
			Type::Path | Type::PathBuf => format!("py::path_out(&{v})"),
			Type::U128 => format!("py::u128_out({v})"),
			Type::I128 => format!("py::i128_out({v})"),
			Type::NonZeroU128 => format!("py::nonzero_out(py::u128_out({v}.get()))"),
			Type::NonZeroI128 => format!("py::nonzero_out(py::i128_out({v}.get()))"),
			Type::Duration => format!("py::duration_out({v})"),
			Type::SocketAddr(family) | Type::IpAddr(family) => format!("py::{}_out({v})", addr_fn(ty, *family)),
			Type::List(..) => self.lower_list(ty, v, mode),
			Type::Result(ok, err) => {
				self.register("OK", "_std.Ok".to_string());
				self.register("ERR", "_std.Err".to_string());
				let f_ok = self.fields("OK", &["value".to_string()]);
				let f_err = self.fields("ERR", &["error".to_string()]);
				let (ok, err) = (self.lower_mode(ok, "v", mode), self.lower_mode(err, "v", mode));
				format!("match {v} {{ Ok(v) => py::record({f_ok}, [{ok}]), Err(v) => py::record({f_err}, [{err}]) }}")
			}
			Type::Option(inner) => {
				let v = self.rust.option(inner, v);
				let mut some = self.lower_mode(inner, "v", mode);
				// An `Option` inside is the runtime's, holding its `T` or `None`.
				if let Type::Option(_) = inner.base() {
					self.register("OPTION", "_std.Option".to_string());
					let fields = self.fields("OPTION", &["value".to_string()]);
					some = format!("py::record({fields}, [{some}])");
				}
				format!("match {v} {{ Some(v) => {some}, None => py::none() }}")
			}
			Type::Box(inner) => self.lower_mode(inner, &format!("(*{v})"), mode),
			// A returned `Arc` is an owned handle sharing it.
			Type::Arc(inner) => {
				let Type::Object(i) = **inner else {
					unreachable!("an Arc is of an object")
				};
				let handle = self.rust.handle_arc(i, v);
				self.lower_handle(i, &handle)
			}
			// The call made it the value it borrowed.
			Type::Ref(_, inner) => self.lower_mode(inner, v, mode),
			Type::Record(i) => format!("w_{}({v})", abi.record(*i)),
			Type::Enum(i) => format!("w_{}({v})", abi.enumeration(*i)),
			Type::Object(i) => {
				let handle = match self.handles {
					true => v.to_string(),
					false => self.rust.handle(*i, v),
				};
				self.lower_handle(*i, &handle)
			}
			Type::Range(int) => format!(
				"{{ let r = {v}; py::range_out({}, {}) }}",
				integer(*int, "r.start"),
				integer(*int, "r.end")
			),
			Type::Bound(_) | Type::Bounds(_) => format!("w_{}({v})", abi.range(ty)),
			Type::Tuple(elements) => {
				let names: String = (0..elements.len()).map(|k| format!("t{k}, ")).collect();
				let items: Vec<String> = (elements.iter().enumerate())
					.map(|(k, ty)| self.lower_mode(ty, &format!("t{k}"), element(mode, k)))
					.collect();
				format!("{{ let ({names}) = {v}; py::tuple([{}]) }}", items.join(", "))
			}
			Type::Waker => format!("py::waker_out({v})"),
			// What one of its awaitables produced, handed back: its value, or its exception raised.
			Type::Payload => format!("py::payload_out({v})"),
			Type::Callback(..)
			| Type::Closure(..)
			| Type::Future
			| Type::PayloadFuture(_)
			| Type::ValueFuture(_)
			| Type::Reader => {
				unreachable!("{ty:?} is no value Rust returns")
			}
		}
	}

	/// [`Gen::lower`] of the new handle `handle` of object `i`.
	fn lower_handle(&self, i: usize, handle: &str) -> String {
		let object = match self.abi.api.objects[i].send {
			true => "object",
			false => "unsent",
		};
		format!(
			"py::{object}({handle}, {}, {})",
			self.t(&self.abi.object(i)),
			self.rust.free(i)
		)
	}

	/// [`Gen::lower_mode`] of a list of any collection, item by item but for a block.
	fn lower_list(&mut self, ty: &Type, v: &str, mode: Mode) -> String {
		let Type::List(collection, elem) = ty else {
			unreachable!("{ty:?} is no list")
		};
		if ty.block().is_some() && (mode == Mode::Value || !matches!(collection, Collection::Array(_))) {
			return match collection {
				Collection::VecDeque | Collection::BinaryHeap => {
					format!("py::block_out(&::std::vec::Vec::from({v})[..])")
				}
				_ => format!("py::block_out(&{v}[..])"),
			};
		}
		let item = items(*collection, mode);
		let (make, each) = match (collection, &**elem) {
			(Collection::HashMap, Type::Tuple(pair)) => {
				let key = self.lower_mode(&pair[0], "k", element(item, 0));
				let value = self.lower_mode(&pair[1], "v", element(item, 1));
				("dict_out", format!("|(k, v)| [{key}, {value}]"))
			}
			(Collection::HashSet, elem) => ("set_out", format!("|v| {}", self.lower_mode(elem, "v", item))),
			(_, elem) => ("list_out", format!("|v| {}", self.lower_mode(elem, "v", item))),
		};
		format!("py::{make}(::std::iter::IntoIterator::into_iter({v}), {each})")
	}

	/// The glue's expression, an `R` of the parsed form, of the Python object `o` a closure
	/// returns or an awaitable produces or raises, a value of `ty`: text any `str`, which Python
	/// hands back rather than passing to a call.
	fn handed(&mut self, ty: &Type, o: &str) -> String {
		match ty {
			Type::Str | Type::String => format!("py::text_in({o})"),
			_ => self.lift(ty, o, Hold::Nested),
		}
	}

	/// The glue's expression, an `R<Obj>`, of the value `v` of `ty` that Rust lends a callback:
	/// text is copied as when returned, and bytes into `bytes`, since a `memoryview` could
	/// outlive the call.
	fn lent_value(&mut self, ty: &Type, v: &str) -> String {
		match ty {
			Type::Option(inner) => match inner.base() {
				Type::Option(_) => {
					self.register("OPTION", "_std.Option".to_string());
					let fields = self.fields("OPTION", &["value".to_string()]);
					let some = self.lent_value(inner, "v");
					format!("match {v} {{ Some(v) => py::record({fields}, [{some}]), None => py::none() }}")
				}
				_ => {
					let e = self.rust.option(inner, v);
					let some = self.lent_value(inner, "v");
					format!("match {e} {{ Some(v) => {some}, None => py::none() }}")
				}
			},
			Type::Slice | Type::Vec | Type::Bytes => format!("py::lent_bytes(&{v}[..])"),
			Type::Ref(_, inner) => match &**inner {
				Type::Str => format!("py::str_out({v})"),
				Type::Slice => format!("py::lent_bytes({v})"),
				Type::Path => format!("py::path_out({v})"),
				// An opaque value is `Copy`, lent as a copy.
				inner => self.lower(inner, &format!("(*{v})")),
			},
			ty => self.lower(ty, v),
		}
	}

	/// The Rust of a call from Rust of the Python function `of` names, of the value it returns:
	/// `call` makes the expression calling it, an `R<Obj>`, of its arguments' own.
	pub(super) fn upcall(&mut self, of: Upcall<'_>, call: impl FnOnce(String) -> String) -> String {
		let Upcall {
			what,
			lent,
			ret,
			exception,
		} = of;
		let mut lends = Vec::new();
		let args: Vec<String> = (lent.iter().enumerate())
			.map(|(k, ty)| {
				let handle = format!("h{k}");
				let base = match strip_box(ty) {
					Type::Ref(m, inner) => match strip_box(&inner) {
						Type::Object(i) => Some((i, m)),
						_ => None,
					},
					_ => None,
				};
				match (self.lent_object(ty), base) {
					(Some((lent, m)), Some((i, _))) => {
						lends.push((k, i, m));
						self.lent_ref(&lent, m, &handle)
					}
					(_, Some((i, m))) => {
						lends.push((k, i, m));
						format!("py::lent({handle}, {}, l)", self.t(&self.abi.object(i)))
					}
					_ => self.lent_value(ty, &format!("c{k}")),
				}
			})
			.collect();
		let call = call(args.join(", "));
		let held = match self.keeps(ret) {
			true => format!("{HELD}\n\t\t\t"),
			false => String::new(),
		};
		let read = match ret {
			Type::Unit => "()".to_string(),
			ret => format!("{}?", self.handed(ret, "r.ptr()")),
		};
		// One holding handles is taken while they are held, and any other once its objects are gone.
		let kept = self.keeps(ret);
		let taken = |g: &Self, e: &str| match ret {
			Type::Unit => e.to_string(),
			ret => g.rust.taken(ret, e),
		};
		let read = match kept {
			true => format!("{{ let v = {read}; py::call(|| {}) }}", taken(self, "v")),
			false => read,
		};
		let body = match &exception {
			None => format!("let r = {call}?;\n\t\t\tOk({read})"),
			Some(exception) => format!(
				"match {call} {{\n\t\t\t\tOk(r) => Ok(Ok({read})),\n\t\t\t\tErr(py::Raised) => Ok(Err(py::closure_error({exception})?)),\n\t\t\t}}"
			),
		};
		let lending = match lends.is_empty() {
			true => "",
			false => "let l = &mut py::Lends::default();\n\t\t\t",
		};
		let mut made = format!("py::upcall(w, || unsafe {{\n\t\t\t{lending}{held}{body}\n\t\t}})");
		for (k, i, m) in lends.into_iter().rev() {
			made = self.rust.lend(i, m, &format!("c{k}"), &format!("h{k}"), &made);
		}
		let value = match (kept, &exception) {
			(true, _) => made,
			(false, None) => format!("{{ let r = {made}; {} }}", taken(self, "r")),
			(false, Some(_)) => format!("{made}.map(|r| {})", taken(self, "r")),
		};
		format!("let w = {what:?};\n\t\t{value}")
	}

	/// The Rust closure, an argument a call lends or gives Rust, that calls the Python callable
	/// `f`, a local.
	pub(super) fn closure(&mut self, closure: &Closure, what: &str) -> String {
		let exception = closure.err.as_ref().map(|e| self.exception(e));
		let params: Vec<String> = (closure.params.iter().enumerate())
			.map(|(k, ty)| format!("c{k}: {}", self.rust.rust(ty)))
			.collect();
		let ok = self.rust.rust(&closure.ok);
		let ret = match &closure.err {
			Some(err) => format!("::std::result::Result<{ok}, {}>", self.rust.rust(err)),
			None => ok,
		};
		let of = Upcall {
			what,
			lent: closure.params.iter().collect(),
			ret: &closure.ok,
			exception,
		};
		let body = self.upcall(of, |args| format!("py::call_py(f.get(), [{args}])"));
		format!("move |{}| -> {ret} {{\n\t\t{body}\n\t\t}}", params.join(", "))
	}

	/// The glue's function making what an awaitable of `output` yields of its outcome, defined
	/// once: its value, or for a `Result`, the error of the exception holding it. Any other
	/// exception, or a value of another type, aborts, as does a failed check.
	fn value_future(&mut self, output: &FutureOutput) -> String {
		let abi = self.abi;
		let slot = format!("slot_{}", self.bare(&abi.output(output)));
		if !self.helpers.insert(slot.clone()) {
			return slot;
		}
		let taken = |g: &Self, ty: &Type| match ty {
			Type::Unit => "v".to_string(),
			ty => g.rust.taken(ty, "v"),
		};
		// Each side parsed, and taken while its handles are held if it has any.
		let mut side = |ty: &Type, o: &str| match ty {
			Type::Unit => "()".to_string(),
			ty => {
				let read = self.handed(ty, o);
				match self.keeps(ty) {
					true => format!("{{ {HELD} let v = {read}?; py::call(|| {}) }}", taken(self, ty)),
					false => format!("{read}?"),
				}
			}
		};
		let value = side(&output.ok, "v.get()");
		let error = output.err.as_ref().map(|err| side(err, "e.ptr()"));
		let (value, raised) = match (&output.err, error) {
			(Some(err), Some(error)) => (
				format!("Ok(Ok({value}))"),
				format!(
					"{{ let e = py::raised_error(&e, {})?; Ok(Err({error})) }}",
					self.exception(err)
				),
			),
			_ => (format!("Ok({value})"), "py::reraise(&e)".to_string()),
		};
		let later = |g: &Self, ty: &Type| match g.keeps(ty) {
			true => "v".to_string(),
			false => taken(g, ty),
		};
		let made = match &output.err {
			None => format!("{{ let v = r; {} }}", later(self, &output.ok)),
			Some(err) => format!(
				"match r {{ Ok(v) => Ok({}), Err(v) => Err({}) }}",
				later(self, &output.ok),
				later(self, err)
			),
		};
		let gate = self.gate(abi.output_on(output));
		let ty = self.rust.output(output);
		let _ = write!(
			self.glue,
			"{gate}fn {slot}(outcome: Option<py::Outcome>) -> {ty} {{\n\tlet w = \"poll\";\n\tlet r = py::upcall(w, || unsafe {{\n\t\tmatch outcome.expect(\"a kept outcome\") {{\n\t\t\tpy::Outcome::Value(v) => {value},\n\t\t\tpy::Outcome::Raised(e) => {raised},\n\t\t}}\n\t}});\n\t{made}\n}}\n\n"
		);
		slot
	}

	/// The Rust of the extension function that runs `steps`, whose arguments are `passed`: the
	/// call's name `host` and its parameters `names`, or on a target the item being written is
	/// not on, what raises that it is missing.
	pub(super) fn entry(&self, bare: &str, host: &str, names: &[String], passed: &str, steps: &Steps) -> String {
		let region = match steps.class {
			CallClass::Open => "Open",
			CallClass::Quiet => "Quiet",
			CallClass::Allocating | CallClass::Bounded => "Bounded",
		};
		let call = format!("&py::Call {{ name: {host:?}, names: &{names:?}, region: py::Region::{region} }}, {passed}");
		let parse: String = steps.parse.iter().map(|stmt| format!("{stmt}\n\t\t")).collect();
		let values = match &steps.values[..] {
			[] => "()".to_string(),
			values => format!("({},)", values.join(", ")),
		};
		let body = match steps.body.fallible {
			true => format!("Ok({{ {} }})", steps.body.code),
			false => format!("Ok({{\n\t{} }})", steps.body.code),
		};
		let lower = &steps.lower;
		let entry = match steps.future {
			None => format!(
				"py::run({call},\n\t\t|a, s| {{ {parse}Ok({values}) }},\n\t\t|{values}, w| {body},\n\t\t|r, a| {lower})"
			),
			Some(eager) => format!(
				"py::spawn({call},\n\t\t|a, s| {{ {parse}Ok({values}) }},\n\t\t|{values}, w, finish| {body},\n\t\t|r| {lower}, {eager})"
			),
		};
		match self.abi.cfg(self.on) {
			None => format!("unsafe {{ {entry} }}"),
			Some(cfg) => format!(
				"#[cfg(not({cfg}))]\n\tunsafe {{ py::run({call}, |_, _| py::missing::<()>(\"{}_{bare}\"), |(), _| Ok(()), |(), _| py::none()) }}\n\t#[cfg({cfg})]\n\tunsafe {{ {entry} }}",
				self.abi.prefix
			),
		}
	}

	/// The glue's expression, an `R<Obj>`, of `r`, what a call of `function` returned: its value,
	/// after the value `first` the call left its receiver, or what it raises as `exception`, whose
	/// slots `lenders` are borrows of.
	pub(super) fn outcome(
		&mut self,
		function: &Function,
		exception: Option<&str>,
		first: Option<&str>,
		lenders: &[Lender],
		handles: bool,
	) -> String {
		let mut values: Vec<String> = first.into_iter().map(str::to_string).collect();
		self.handles = handles;
		let ok = match &function.ok {
			Type::Unit => values.pop().unwrap_or_else(|| "py::none()".to_string()),
			Type::Tuple(elements) => {
				let names: String = (0..elements.len()).map(|k| format!("t{k}, ")).collect();
				for (k, ty) in elements.iter().enumerate() {
					values.push(self.returned(ty, &format!("t{k}"), lenders.get(k)));
				}
				format!("{{ let ({names}) = v; py::tuple([{}]) }}", values.join(", "))
			}
			ty => {
				values.push(self.returned(ty, "v", lenders.first()));
				match values.len() {
					1 => values.remove(0),
					_ => format!("py::tuple([{}])", values.join(", ")),
				}
			}
		};
		self.handles = false;
		match (&function.err, exception) {
			(Some(err), Some(exception)) => {
				let error = self.returned(err, "e", lenders.last());
				format!("match r {{ Ok(v) => {ok}, Err(e) => py::raise_error({exception}, {error}) }}")
			}
			_ => format!("{{ let v = r; {ok} }}"),
		}
	}

	/// Define `r_<name>`, which reads the Python object `o` as a `parsed`, by `read`, and
	/// `w_<name>`, which writes `v`, a `rust`, by `write`, on the targets of `on`.
	pub(super) fn convert(&mut self, name: &str, on: On, keeps: bool, read: (&str, &str), write: (&str, &str)) {
		let gate = self.gate(on);
		let s = match keeps {
			true => ", s: &mut py::Held",
			false => "",
		};
		let ((parsed, read), (rust, write)) = (read, write);
		let _ = write!(
			self.glue,
			"{gate}fn r_{name}(o: *mut PyObject{s}) -> R<{parsed}> {{\n\t{read}\n}}\n\n{gate}fn w_{name}(v: {rust}) -> R<Obj> {{\n\t{write}\n}}\n\n"
		);
	}

	/// The glue of a class registered under `key`, whose fields `names` are `types`: the pattern
	/// binding each to `x0`, `x1`, and so on, what binds them of the object `o`, each field's
	/// value read, and the class's instance of the locals `f0`, `f1`, and so on.
	pub(super) fn class_glue(&mut self, key: &str, names: &[String], types: &[&Type]) -> (String, Vec<String>, String) {
		let fields = self.fields(key, names);
		let binds: Vec<String> = (0..names.len()).map(|k| format!("x{k}")).collect();
		let bind = match names.is_empty() {
			true => format!("py::check(o, {})?;", self.t(key)),
			false => format!("let [{}] = py::fields(o, {fields})?;", binds.join(", ")),
		};
		let reads = (types.iter().enumerate())
			.map(|(k, ty)| self.lift(ty, &format!("x{k}.ptr()"), Hold::Nested) + "?")
			.collect();
		let writes: Vec<String> = (types.iter().enumerate())
			.map(|(k, ty)| self.lower(ty, &format!("f{k}")))
			.collect();
		(bind, reads, format!("py::record({fields}, [{}])", writes.join(", ")))
	}
}

/// How the items of `collection`, converted as `mode`, convert.
fn items(collection: Collection, mode: Mode) -> Mode {
	match collection {
		Collection::HashMap => Mode::Entry,
		Collection::HashSet => Mode::Key,
		Collection::BTreeMap if mode != Mode::Value => Mode::TreeEntry,
		Collection::BTreeSet | Collection::Array(_) if mode != Mode::Value => Mode::Key,
		_ => mode,
	}
}

/// How element `k` of a tuple converted as `mode` converts.
fn element(mode: Mode, k: usize) -> Mode {
	match mode {
		Mode::Entry if k == 1 => Mode::Value,
		Mode::Entry | Mode::TreeEntry => Mode::Key,
		mode => mode,
	}
}

/// The glue's expression, an `R<Obj>`, of the integer `v`, an `int`.
fn integer(int: Int, v: &str) -> String {
	match signed(int) {
		true => format!("py::int_out({v} as i64)"),
		false => format!("py::uint_out({v} as u64)"),
	}
}
