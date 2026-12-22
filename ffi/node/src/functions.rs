use super::*;

impl Gen<'_> {
	pub(super) fn emit_value_helpers(
		&mut self,
		stem: &str,
		ty: &Type,
		index_prefix: Option<&str>,
		taken: &mut BTreeSet<String>,
	) {
		let abi = self.abi;
		let free_name = format!("{stem}_ref_free");
		let consume = abi.value_status(ty);
		let (shared_suffix, exclusive_suffix) = abi.value_conversions(ty);
		let on = abi.on(ty);
		let module_name = self.module.clone();
		let claim_member = |g: &mut Self, taken: &mut BTreeSet<String>, suffix: &str| -> String {
			match index_prefix {
				Some(bare) => {
					let base = camel(&format!("{bare}_{suffix}"));
					let claimed = abi::claim(
						&mut g.names,
						|n| RESERVED.contains(&n) || taken.contains(n),
						&base,
						format!("{bare}_{suffix}"),
					);
					taken.insert(claimed.clone());
					claimed
				}
				None => {
					let mut member = camel(suffix);
					while taken.contains(&member) {
						member.push('_');
					}
					taken.insert(member.clone());
					member
				}
			}
		};
		let value_param_t = self.param_t(ty);

		for (suffix, m) in [(shared_suffix, Mutability::Not), (exclusive_suffix, Mutability::Mut)] {
			if m == Mutability::Mut && !abi::mutable_value(ty) {
				continue;
			}
			let member = claim_member(self, taken, suffix);
			let fn_name = format!("{stem}_{suffix}");
			let host = match index_prefix {
				Some(_) => member.clone(),
				None => format!("{module_name}.{member}"),
			};

			let read = self.lower(ty, "args[0]");
			let status = if consume { ",&mut status" } else { "" };
			// A slice value node owns a Vec. Its ABI reference points at the
			// node, so only the input list carries the logical element count.
			let length = if matches!(ty, Type::List(Collection::Slice, _)) {
				"value.len"
			} else {
				"raw.len"
			};
			self.bind(
				&member,
				1,
				format!(
					"cx.on({on},{host:?})?;
					 let value={read};
					 let mut status=0;
					 cx.commit()?;
					 let raw=runtime::serve(||{fn_name}(value{status}));
					 cx.check(status,{host:?})?;
					 cx.owned_ref(raw,{stem:?},{free_name},{length})",
					on = on.0,
				),
			);
			let ret_t = self.owned_ref_t(m, ty);
			let doc = match (m, consume) {
				(Mutability::Not, false) => {
					"Own a Rust value node for a checked shared borrow, freed by `[Symbol.dispose]`."
				}
				(Mutability::Mut, false) => {
					"Own a Rust value node for a checked mutable borrow, freed by `[Symbol.dispose]`."
				}
				(Mutability::Not, true) => {
					"Move handles into a Rust value node for a checked shared borrow, freed by `[Symbol.dispose]`."
				}
				(Mutability::Mut, true) => {
					"Move handles into a Rust value node for a checked mutable borrow, freed by `[Symbol.dispose]`."
				}
			};

			self.out().body.push_str(&format!(
				"/** {doc} */\nexport declare function {member}(value: {value_param_t}): {ret_t};\n"
			));
		}
		if abi.clone_value(ty) {
			let member = claim_member(self, taken, "clone_ref");
			let lent = Lent::Value(ty.clone());
			let param = self.ref_t(Mutability::Not, &lent);
			let output = self.returned_t(ty);
			let arg = self.borrow(&lent, Mutability::Not, "args[0]");
			let val = self.returned(ty, "r");
			self.bind(
				&member,
				1,
				format!(
					"cx.on({on},{member:?})?;
					 let arg={arg};
					 let mut s=0;
					 cx.commit()?;
					 let r=runtime::serve(||{stem}_clone_ref(arg,&mut s));
					 cx.check(s,{member:?})?;
					 Ok({val})",
					on = on.0,
				),
			);
			self.out()
				.body
				.push_str(&format!("export declare function {member}(self: {param}): {output};\n"));
		}
	}

	/// The functions a type's std traits export, into its module: `Display` is `toString`,
	/// `Debug` `debug`, `Clone` an object's `clone`, `PartialEq` `eq`, with `Hash` `hash`,
	/// and `Default` `default`.
	pub(super) fn traits(
		&mut self,
		ty: &Type,
		c: &str,
		t: rust2_ir::ir::Traits,
		on: rust2_ir::ir::On,
		taken: &mut BTreeSet<String>,
	) {
		let c_ = rust2_c::abi::stem(c);
		let abi = self.abi;
		let name = self.tt(ty);
		let object = matches!(ty, Type::Object(_));
		let use_ref = matches!(ty, Type::Object(i) if abi.refable(*i));
		let homed_ref = match ty {
			Type::Object(i) if use_ref && !abi.api.objects[*i].send => "_homed",
			_ => "",
		};
		let ref_param = match use_ref {
			true => format!("std.Ref<{name}>"),
			false => name.clone(),
		};

		let mut emit = |tr: &str, member: &str, what: &str, count: usize, ret: &str, result: &str| {
			rust2_c::keys::trait_member(&mut self.locked, abi.api.shown(ty), tr, member);
			taken.insert(member.to_string());
			let suffix = if count == 0 && abi.unsent(ty) {
				"_homed".to_string()
			} else if count > 0 && use_ref {
				format!("_ref{homed_ref}")
			} else {
				String::new()
			};
			let mut body = format!("cx.on({},{member:?})?;let mut status=0;", on.0);
			let mut args = Vec::new();
			for k in 0..count {
				let v = format!("args[{k}]");
				let read = if let Type::Object(i) = ty
					&& use_ref
				{
					self.borrow(&Lent::Object(*i), Mutability::Not, &v)
				} else {
					self.lower(ty, &v)
				};
				let _ = write!(body, "let a{k}={read};");
				args.push(if object { format!("a{k}") } else { format!("&a{k}") });
			}
			if count != 0 && (use_ref || abi.value_status(ty)) {
				args.push("&mut status".to_string());
			}
			let lift = if result.is_empty() {
				self.lift(ty, "r")
			} else {
				result.to_string()
			};
			let _ = write!(
				body,
				"cx.commit()?;let r=runtime::serve(||{c_}_{what}{suffix}({}));cx.check(status,\"{name}.{member}\")?;Ok({lift})",
				args.join(",")
			);
			self.bind(member, count, body);
			let params = match count {
				0 => String::new(),
				1 => format!("self: {ref_param}"),
				_ => format!("a: {ref_param}, b: {ref_param}"),
			};
			self.declare(member, &params, ret, "", &format!("/** Rust's `{tr}`. */\n"));
		};
		if t.display {
			emit("Display", "toString", "to_string", 1, "string", "cx.text(r,false)?");
		}
		if t.debug {
			emit("Debug", "debug", "debug", 1, "string", "cx.text(r,false)?");
		}
		if object && t.clone {
			emit("Clone", "clone", "clone", 1, &name, "");
		}
		if t.eq && !matches!(ty,Type::Enum(i) if abi.api.enums[*i].plain()) {
			emit("PartialEq", "eq", "eq", 2, "boolean", "cx.boolean(r)");
			if t.hash {
				emit("Hash", "hash", "hash", 1, "std.u64", "cx.u64v(r)");
			}
		}
		for &(_, suffix) in rust2_c::header::comparisons(t.ord) {
			if suffix == "cmp" {
				emit("Ord", "cmp", suffix, 2, "number", "cx.int32(r as i32)");
			} else {
				emit(
					"PartialOrd",
					"partialCmp",
					suffix,
					2,
					"number | undefined",
					"if r==2{cx.undefined()}else{cx.int32(r as i32)}",
				);
			}
		}
		if t.default {
			emit("Default", "default", "default", 0, &name, "");
		}
	}

	fn declare(&mut self, name: &str, params: &str, result: &str, generic: &str, docs: &str) {
		let code = declaration(name, params, result, generic, docs);
		self.out().body.push_str(&code);
	}

	/// `function`'s TypeScript form `member`, of `owner` (whose IR type is `owner_ty`) if it
	/// has one, which `taken` then holds.
	pub(super) fn function(
		&mut self,
		function: &Function,
		(owner, owner_ty): (Option<&Ty>, Option<&Type>),
		member: &str,
		taken: &mut BTreeSet<String>,
	) -> Option<String> {
		let abi = self.abi;
		if !self.here(function.on) {
			return None;
		}
		let module = self.module.clone();
		// Prefer C's checked `_ref` twin whenever one exists; fall back to `handed_back` or
		// the plain export only where no twin exists (such as `lends_mut`, unsent futures, or
		// unrefable objects).
		let twin = abi.twin(function, owner);
		let class = abi.call_class(function, owner_ty, twin.as_ref());
		let (handed, twin_receiver, twin_params, twin_returns, export, call_name) = match twin {
			Some(twin) => {
				let export = twin.export.on_home();
				let name = export.call.name.clone();
				(None, twin.receiver, twin.params, twin.returns, export, name)
			}
			None => {
				// A value is copied into JavaScript, so its `&mut self` method returns it as the call
				// left it, calling the C function in place on a copy the glue hands back.
				let handed = (owner.zip(owner_ty)).and_then(|(owner, ty)| abi.handed_back(function, owner, ty));
				let (handed, export, call_name) = match handed {
					Some((back, export, handed)) => {
						let handed = handed.on_home();
						let name = format!("{}_h_{}", "node", self.bare(&export.call.name));
						let decls: Vec<String> = (export.call.params.iter().enumerate())
							.map(|(n, (_, ty))| format!("p{n}: {}", rs(ty)))
							.collect();
						let args: Vec<String> = (0..export.call.params.len()).map(|n| format!("p{n}")).collect();
						let _ = write!(
							self.rust,
							"pub unsafe extern \"C\" fn {name}({}) -> {} {{\n\t{}\n}}\n\n",
							decls.join(", "),
							rs(&export.call.ret),
							handed.call(&args)
						);
						(Some(back), export, name)
					}
					None => {
						let export = abi.export(function, owner).on_home();
						let name = export.call.name.clone();
						(None, export, name)
					}
				};
				(handed, None, Vec::new(), Vec::new(), export, call_name)
			}
		};
		let function = handed.as_ref().unwrap_or(function);
		let c_name = export.call.name.clone();
		let member = match owner {
			None => abi::claim(
				&mut self.names,
				|_| false,
				member,
				format!("fn `{}`", function.path.join("::")),
			),
			Some(_) => {
				let mut member = member.to_string();
				while taken.contains(&member) {
					member.push('_');
				}
				member
			}
		};

		taken.insert(member.clone());
		rust2_c::keys::function(&mut self.locked, function, &member);
		// Its TypeScript name, which a failed check's error names each of its calls by.
		let host = match owner {
			Some(Ty::Struct(c) | Ty::Enum(c) | Ty::Handle { name: c, .. }) => format!("{}.{member}", self.class(c)),
			_ => member.clone(),
		};
		if export.call.status().is_some() && abi::holds(function) {
			self.holders.insert(export.held.clone(), abi::holder(function, &host));
		}

		let receiver = function.receiver.filter(|_| owner.is_some());
		let names = abi::distinct(&function.params, param_name, |name| {
			receiver.is_some() && name == "self"
		});
		let mut params = Vec::new();
		let mut args = Vec::new();
		// Whether each borrow it passes costs what a handle does to check.
		let mut directs = Vec::new();
		let mut body = format!("cx.on({},{c_name:?})?;", function.on.0);
		// Subscribe before checking handles. A thenable may close one, and a
		// rejected promise still needs a handler when the call is refused.
		let mut inputs = export.call.params.iter();
		for (k, p) in function.params.iter().enumerate() {
			if matches!(p.ty, Type::ValueFuture(_) | Type::PayloadFuture(_) | Type::Future) {
				let index = k + usize::from(receiver.is_some());
				let expr = self.lower(&p.ty, &format!("args[{index}]"));
				let _ = write!(body, "let a{k}={expr};");
			}
		}
		// A record right after the receiver is read in the same call into JavaScript.
		let reads_record = function.params.first().is_some_and(|p| {
			twin_params.first().is_none_or(Option::is_none)
				&& !p.ty.written()
				&& matches!(p.ty.base(), Type::Record(_))
				&& !self.opaque(&p.ty)
		});
		let mut received = None;
		if let Some(r) = receiver {
			let (_, c) = inputs.next().unwrap();
			let ty = owner_ty.unwrap();
			let (decl, read) = if let Some(l) = &twin_receiver {
				let m = if r == Receiver::Mut {
					Mutability::Mut
				} else {
					Mutability::Not
				};
				directs.push(abi::direct(c, l, "this"));
				let read = if matches!(l, Lent::Object(_)) && reads_record {
					let (receive, read) = self.receive(l, m, "args[0]");
					body.push_str(&receive);
					received = Some(format!("let this={read};"));
					String::new()
				} else {
					self.borrow(l, m, "args[0]")
				};
				(self.ref_t(m, l), read)
			} else {
				(self.tt(ty), self.lower(ty, "args[0]"))
			};
			params.push(format!("self: {decl}"));
			if received.is_none() {
				let _ = write!(body, "let this={read};");
			}
			args.push(if matches!(c, Ty::In(_)) { "&this" } else { "this" }.to_owned());
		}
		let mut writes = String::new();
		for (k, (p, name)) in function.params.iter().zip(&names).enumerate() {
			let (_, c) = inputs.next().unwrap();
			let n = params.len();
			let v = format!("args[{n}]");
			if matches!(p.ty, Type::ValueFuture(_) | Type::PayloadFuture(_) | Type::Future) {
				params.push(format!("{name}: {}", self.param_t(&p.ty)));
				// Box a payload adapter only inside the committed ABI call. A
				// refused call owns just the staged subscription.
				args.push(if matches!(p.ty, Type::PayloadFuture(_)) {
					format!("{}_payload_future_from(a{k})", abi.prefix)
				} else {
					format!("a{k}")
				});
				continue;
			}
			let (decl, read) = if let Some(l) = twin_params.get(k).and_then(Option::as_ref) {
				directs.push(abi::direct(c, l, &format!("a{k}")));
				if let Ty::View(view) = c {
					(self.view_param_t(p.ty.base()), self.view(view, l, p.ty.base(), &v))
				} else {
					let m = match p.ty {
						Type::Ref(m, _) => m,
						_ => Mutability::Not,
					};
					(self.ref_t(m, l), self.borrow(l, m, &v))
				}
			} else if p.ty.written() {
				let t = p.ty.base();
				let out = Abi::written(function, &abi::escape(&p.name));
				let lift = self.lift(t, &format!("o_{out}"));
				let _ = write!(writes, "cx.set({v},c\"v\",{lift})?;");
				(
					format!("std.Place<{}>", self.tt(t)),
					self.lower(t, &format!("cx.get({v},c\"v\")?")),
				)
			} else if matches!(c, Ty::StaticStr | Ty::StaticBytes) {
				let kind = if *c == Ty::StaticStr {
					"StaticStr"
				} else {
					"StaticBytes"
				};
				(
					format!("std.{kind}"),
					format!("cx.snapshot({v},runtime::Key::{kind}Length,runtime::Key::{kind}Into)?"),
				)
			} else if let Type::Closure(cl) = &p.ty {
				let f = self.closure(cl);
				inputs.next().unwrap();
				args.push(format!("Some({f})"));
				let _ = write!(
					body,
					"let a{k}=cx.token({v},runtime::Token::{})?;",
					if cl.kept { "Owned" } else { "Lent" }
				);
				args.push(format!("a{k}"));
				if cl.kept {
					inputs.next().unwrap();
					args.push("Some(runtime::free)".into());
				}
				params.push(format!("{name}: {}", self.param_t(&p.ty)));
				continue;
			} else {
				(self.param_t(&p.ty), self.lower(&p.ty, &v))
			};
			params.push(format!("{name}: {decl}"));
			if twin_params.get(k).is_some_and(Option::is_some) {
				let _ = write!(body, "let a{k}={read};");
			} else {
				let _ = write!(body, "let a{k}=cx.argument(||Ok({read}))?;");
			}
			if let Some(this) = received.take() {
				body.push_str(&this);
			}
			args.push(format!("a{k}"));
		}
		let ok = strip_refs(&function.ok);

		let err = function.err.as_ref().map(strip_refs);
		let ok_t = match &function.ok {
			Type::Tuple(elements) if twin_returns.iter().take(elements.len()).any(Option::is_some) => {
				let parts: Vec<String> = (elements.iter().enumerate())
					.map(|(n, e)| match twin_returns.get(n).and_then(|b| b.as_ref()) {
						Some(back) => self.back_t(back),
						None => self.type_at(&strip_refs(e), Position::Output),
					})
					.collect();
				format!("[{}]", parts.join(", "))
			}
			_ if let Some(back) = twin_returns.first().and_then(|b| b.as_ref()) => self.back_t(back),
			_ => self.returned_t(&ok),
		};
		let err_back = function
			.err
			.as_ref()
			.and_then(|_| twin_returns.last().and_then(|b| b.as_ref()));
		let value_t = match &err {
			Some(err) => {
				let err_t = match err_back {
					Some(back) => self.back_t(back),
					None => self.err_t(err, Position::Output),
				};
				format!("std.Result<{}, {err_t}>", self.value(&ok, &ok_t))
			}
			None => ok_t.clone(),
		};

		let ret_t = if export.future.is_some() {
			format!("std.Call<{value_t}>")
		} else {
			value_t
		};
		let keeps = function
			.slots()
			.map(|(_, lenders, _)| {
				let mut args = Vec::new();
				for arg in lenders {
					let i = match arg {
						Arg::Receiver => 0,
						Arg::Param(i) => i + usize::from(receiver.is_some()),
						Arg::Static | Arg::Unpassed => continue,
					};
					if !args.contains(&i) {
						args.push(i);
					}
				}
				match args.as_slice() {
					[] => "cx.undefined()".to_string(),
					[i] => format!("args[{i}]"),
					_ => format!(
						"cx.array(&[{}])?",
						args.iter().map(|i| format!("args[{i}]")).collect::<Vec<_>>().join(",")
					),
				}
			})
			.collect::<Vec<_>>();
		let (value, how) = match &function.ok {
			Type::Tuple(items) => {
				let parts = items
					.iter()
					.enumerate()
					.map(|(i, item)| {
						let v = format!("o_out{i}");
						match twin_returns.get(i).and_then(Option::as_ref) {
							Some(b) => self.back(b, &v, &keeps[i]),
							None => self.lift(&strip_refs(item), &v),
						}
					})
					.collect::<Vec<_>>();
				(format!("cx.array(&[{}])?", parts.join(",")), 0)
			}
			_ => {
				// Write-back pointers are independent of the ABI's return convention.
				let v = if export.future.is_none() && err.is_none() {
					"r"
				} else {
					"o_out"
				};
				if let Some(b) = twin_returns.first().and_then(Option::as_ref) {
					(self.back(b, v, &keeps[0]), 0)
				} else if err.is_some() && self.opaque(&ok) {
					self.lift_field(&ok, v)
				} else {
					(self.returned(&ok, v), 0)
				}
			}
		};
		let result = if let Some(e) = &err {
			let error = if let Some(b) = err_back {
				(self.back(b, "o_err", keeps.last().unwrap()), 0)
			} else if *e == Type::Unit {
				("cx.unit_error()?".into(), 0)
			} else {
				self.lift_field(e, "o_err")
			};
			let test = if export.future.is_some() { "r==1" } else { "r" };
			format!(
				"if {test}{{{}}}else{{{}}}",
				Self::wrap("Ok", (value, how)),
				Self::wrap("Err", error)
			)
		} else {
			value
		};
		if let Some(f) = &export.future {
			let poll = invoke(&f.poll, vec!["future".into(), "waker".into()], &host, "false");
			let start = invoke(&f.start, args, &host, "false");
			let free = &f.free.name;
			let _ = write!(
				body,
				"{start} if r==0{{cx.pending(o_future,{free},|cx,future,waker|{{{poll} if r==0{{Ok(None)}}else{{Ok(Some({result}))}}}})}}else{{cx.ready(||Ok({result}))}}"
			);
		} else {
			let call = Sig {
				name: call_name,
				..export.call
			};
			// The glue converts what crosses outside the call, so adds nothing to its class.
			let direct = match class.bounded() {
				true if directs.is_empty() => "true".to_string(),
				true => directs.join("&&"),
				false => "false".to_string(),
			};
			body.push_str(&invoke(&call, args, &host, &direct));
			let _ = write!(body, "{writes}Ok({result})");
		}
		self.module = module;
		self.bind(&member, params.len(), body);
		let mut text = doc::sections(&function.docs).body;
		if handed.is_some() {
			text.push_str(
				"\n\nRust changes a copy of this value, which it returns first, as the call left it: this one never changes.",
			);
		}
		for (param, name) in function.params.iter().zip(&names) {
			if let Type::Closure(closure) = &param.ty {
				text.push_str(&match closure.kept {
					true => format!("\n\nRust keeps `{name}` until it drops it."),
					false => format!("\n\nRust calls `{name}` only during the call."),
				});
				if closure.params.iter().any(|p| matches!(p.base(), Type::Object(_))) {
					text.push_str(&format!(
						"\nAn object it lends lives only for that call of `{name}`: keep none past it."
					));
				}
				if closure.err.is_some() {
					text.push_str("\nIt fails by returning an `Err`; anything it throws aborts.");
				}
			}
			if let Type::ValueFuture(output) = &param.ty {
				text.push_str(&match output.err {
					Some(_) => format!("\n\nTo fail, `{name}` resolves to an `Err`; a rejection aborts."),
					None => format!("\n\nA rejection of `{name}` aborts."),
				});
			}
		}
		if function.future {
			text.push_str("\n\nCancelling it cancels it in Rust, losing nothing.");
		}
		let ret_t = match ok {
			Type::Unit if err.is_none() && !function.future => "void".to_string(),
			_ => ret_t,
		};
		let text = self.function_docs(function, text);
		// Generic over what the inputs whose output it returns produce.
		let generic = match function.params.iter().any(|p| p.ty == Type::PayloadFuture(true)) {
			true => "<T>",
			false => "",
		};

		Some(declaration(
			&member,
			&params.join(", "),
			&ret_t,
			generic,
			&docs(&text, function.deprecated.as_deref(), ""),
		))
	}
}
fn declaration(name: &str, params: &str, result: &str, generic: &str, docs: &str) -> String {
	let (local, alias) = if RESERVED.contains(&name) {
		(format!("{name}$"), format!("export {{ {name}$ as {name} }};\n"))
	} else {
		(name.into(), String::new())
	};

	format!("{docs}export declare function {local}{generic}({params}): {result};\n{alias}")
}
fn invoke(sig: &Sig, mut args: Vec<String>, host: &str, direct: &str) -> String {
	let mut body = String::new();
	for (n, t) in &sig.params[args.len()..] {
		let Ty::Out(t) = t else {
			unreachable!("{t:?} is not an out of {}", sig.name)
		};
		let _ = write!(body, "let mut o_{n}:{}=std::mem::zeroed();", rs(t));
		args.push(format!("&mut o_{n}"));
	}
	let call = format!("{}({})", sig.name, args.join(","));
	let _ = write!(body, "cx.commit()?;let r=runtime::invoke({direct},||{call});");
	if let Some(n) = sig.status() {
		let _ = write!(body, "cx.check(o_{n},{host:?})?;");
	}
	body
}
