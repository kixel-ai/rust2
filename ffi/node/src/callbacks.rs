use super::*;

impl Gen<'_> {
	pub(super) fn callback_arg(&mut self, i: usize, v: &str) -> String {
		let abi = self.abi;
		let c = abi.callback(i);
		let vt = format!("{}_vtable", abi::stem(&c));
		let mut fields = String::from("free:Some(runtime::free),");
		let methods = &abi.api.callbacks[i].methods;
		for (method, member) in methods.iter().zip(method_names(methods)) {
			let params = method.params.iter().map(|p| p.ty.clone()).collect::<Vec<_>>();
			let types = params.iter().map(|p| abi.ty(p)).collect::<Vec<_>>();
			let result = self.output(&method.ok, "result");
			let f = self.trampoline(
				&params,
				&types,
				&abi.ty(&method.ok),
				&format!("Some(c{member:?})"),
				&format!("{}::{}", abi.api.callbacks[i].path.join("::"), method.name()),
				&result,
			);
			let _ = write!(fields, "{}:Some({f}),", abi::member(method));
		}
		format!("{c}{{vtable:&{vt}{{{fields}}},data:cx.token({v},runtime::Token::Callback)?}}")
	}
	fn output(&mut self, t: &Type, v: &str) -> String {
		// Extraction admits a direct String, scalars and opaque Copy records.
		// Ordinary records (also inside Option) go through a Rust slot.
		let read = self.lower(t, v);
		if *t == Type::String {
			format!("rt::Buf::vec(({read}).bytes(\"callback\").to_vec())")
		} else {
			read
		}
	}
	fn trampoline(
		&mut self,
		params: &[Type],
		types: &[Ty],
		ret: &Ty,
		member: &str,
		what: &str,
		result: &str,
	) -> String {
		let name = format!("callback_{}", self.rust.len());
		let decl = types
			.iter()
			.enumerate()
			.map(|(i, t)| format!(",p{i}:{}", rs(t)))
			.collect::<String>();
		let args = params
			.iter()
			.enumerate()
			.map(|(i, t)| {
				if let Type::Ref(_, inner) = t
					&& let Type::Object(n) = **inner
				{
					format!("cx.lent(p{i},{})?", self.kind(n))
				} else {
					self.lift(t, &format!("p{i}"))
				}
			})
			.collect::<Vec<_>>()
			.join(",");
		let _ = writeln!(
			self.rust,
			"unsafe extern \"C\" fn {name}(data:*mut c_void{decl})->{}{{unsafe{{runtime::callback(data,{what:?},|cx,receiver|{{let result=cx.apply(receiver,{member},&[{args}])?;Ok({result})}})}}}}",
			rs(ret)
		);
		name
	}
	pub(super) fn closure(&mut self, cl: &Closure) -> String {
		let abi = self.abi;
		let Ty::Fn(types, ret) = abi.closure(cl) else {
			unreachable!()
		};
		let i = cl.params.len();
		let result = if let Some(o) = abi.closure_output(cl) {
			self.set_slot(&o, &format!("p{i}"))
		} else if let Some(err) = &cl.err {
			let success = if cl.ok == Type::Unit {
				String::new()
			} else {
				format!("p{i}.write({});", self.output(&cl.ok, "cx.get(result,c\"value\")?"))
			};
			let failure = self.output(err, "cx.get(result,c\"error\")?");
			format!(
				"if cx.bool(cx.get(result,c\"ok\")?)?{{{success}true}}else{{p{}.write({failure});false}}",
				types.len() - 1
			)
		} else {
			self.output(&cl.ok, "result")
		};
		self.trampoline(&cl.params, &types, &ret, "None", "a closure", &result)
	}
	fn set_slot(&mut self, o: &FutureOutput, slot: &str) -> String {
		let abi = self.abi;
		let mut setter = |sig: Sig, t: &Type, v: &str| {
			let (read, arg) = if *t == Type::Unit {
				(String::new(), "")
			} else {
				(format!("let value=cx.argument(||Ok({}))?;", self.lower(t, v)), ",value")
			};
			let status = if sig.status().is_some() { ",&mut status" } else { "" };
			let name = sig.name;
			format!("{{{read}cx.commit()?;let mut status=0;{name}({slot}{arg}{status});cx.check(status,{name:?})?;}}")
		};
		match (&o.err, abi.slot_fail(o)) {
			(Some(e), Some(fail)) => format!(
				"if cx.bool(cx.get(result,c\"ok\")?)?{{{}}}else{{{}}}",
				setter(abi.slot_set(o), &o.ok, "cx.get(result,c\"value\")?"),
				setter(fail, e, "cx.get(result,c\"error\")?")
			),
			_ => setter(abi.slot_set(o), &o.ok, "result"),
		}
	}
	pub(super) fn value_future(&mut self, o: &FutureOutput, c: &str, v: &str) -> String {
		let slot = Abi::output_slot(&self.abi.output(o));
		let body = self.set_slot(o, "slot");
		let name = format!("poll_{}", self.rust.len());
		let _ = writeln!(
			self.rust,
			"unsafe extern \"C\" fn {name}(data:*mut c_void,w:rt::Waker,slot:*mut {slot})->bool{{unsafe{{runtime::poll(data,w,|cx,result|{{{body}Ok(())}})}}}}"
		);
		format!("{c}{{poll:Some({name}),free:Some(runtime::free),data:cx.promise({v},false)?}}")
	}
}
