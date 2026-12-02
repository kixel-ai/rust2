//! Models of `format!`, `write!` into a `Display` impl's `Formatter`, and `panic!`'s message,
//! as `Rust.Fmt`: a function from the text written so far to whether it failed and the text
//! after.
//!
//! A template's placeholders must have no options, so a `Formatter` holds only its text, and
//! each takes the next argument, by `Display`: of a `str`, a `String`, a `char`, a `bool`, an
//! integer, or a translated type, whose own `fmt` is called.

use super::*;

/// A piece of a `fmt::Arguments` template, as [`decode`] reads it.
#[derive(Debug, PartialEq)]
pub(super) enum Piece {
	Lit(String),
	Arg,
}

/// The pieces of a `fmt::Arguments` template, encoded as `core::fmt`'s `Arguments` documents:
/// text prefixed by its length, a placeholder's byte and the options it flags, and a zero.
pub(super) fn decode(bytes: &[u8]) -> Result<Vec<Piece>, String> {
	let mut out = Vec::new();
	let mut i = 0;
	let text = |from: usize, len: usize| -> Result<String, String> {
		let bytes = bytes.get(from..from + len).ok_or("a truncated format template")?;
		std::str::from_utf8(bytes)
			.map(str::to_string)
			.map_err(|_| "a format template that is not UTF-8".to_string())
	};
	loop {
		let Some(&n) = bytes.get(i) else {
			return Err("a format template without its end".into());
		};
		i += 1;
		match n {
			0 => return Ok(out),
			1..0x80 => {
				out.push(Piece::Lit(text(i, n.into())?));
				i += usize::from(n);
			}
			0x80 => {
				let len = bytes.get(i..i + 2).ok_or("a truncated format template")?;
				let len = usize::from(u16::from_le_bytes([len[0], len[1]]));
				out.push(Piece::Lit(text(i + 2, len)?));
				i += 2 + len;
			}
			0xC0 => out.push(Piece::Arg),
			0xC1.. => {
				return Err(
					"a format placeholder with options, such as a width or an argument's position, is not supported"
						.into(),
				);
			}
			_ => return Err(format!("format template byte {n:#x} is not supported")),
		}
	}
}

impl<'tcx> Cx<'tcx> {
	/// Which of `core::fmt`'s types `did` is, of those modeled.
	pub(super) fn fmt_item(&self, did: DefId) -> Option<&'static str> {
		if !self.is_std(did) {
			return None;
		}
		let path = self.tcx.def_path(did);
		let names: Vec<_> = path.data.iter().filter_map(|d| d.data.get_opt_name()).collect();
		if names.first().is_none_or(|n| n.as_str() != "fmt") {
			return None;
		}
		match names.last()?.as_str() {
			"Formatter" => Some("Formatter"),
			"Arguments" => Some("Arguments"),
			"Argument" => Some("Argument"),
			"Error" => Some("Error"),
			_ => None,
		}
	}

	/// Whether `ty` is `String`, whose Lean `String` a `str` is too.
	pub(super) fn string(&self, ty: Ty<'tcx>) -> bool {
		matches!(ty.kind(), ty::Adt(def, _) if self.std_name(def.did()) == "String")
	}

	/// The Lean type of `core::fmt`'s type `item`.
	pub(super) fn fmt_ty(item: &str) -> &'static str {
		match item {
			// The text written so far.
			"Formatter" => "String",
			"Error" => "Unit",
			_ => "Rust.Fmt",
		}
	}
}

impl<'tcx> Fx<'_, 'tcx> {
	/// Find each `fmt::Arguments::new` call's template, a constant reached through the
	/// temporaries that borrow it, which only the call reads: its locals get no variable.
	pub(super) fn find_templates(&mut self) {
		let tcx = self.cx.tcx;
		for (bb, data) in self.body.basic_blocks.iter_enumerated() {
			let TerminatorKind::Call { func, args, .. } = &data.terminator().kind else {
				continue;
			};
			let ty::FnDef(callee, _) = *func.ty(self.body, tcx).kind() else {
				continue;
			};
			if self.cx.std_key(callee) != "Arguments::new" {
				continue;
			}
			let mut locals = Vec::new();
			let mut op = args[0].node.clone();
			let found = loop {
				let place = match &op {
					Operand::Constant(c) => break self.template_bytes(c),
					Operand::Move(p) | Operand::Copy(p) if p.projection.is_empty() => *p,
					_ => break None,
				};
				let local = place.local;
				if self.defs[local.as_usize()] != 1 || self.uses[local.as_usize()] != 1 || locals.contains(&local) {
					break None;
				}
				let Some(rvalue) = self.defining(local) else {
					break None;
				};
				locals.push(local);
				op = match rvalue {
					Rvalue::Use(op, _) => op.clone(),
					Rvalue::Ref(_, _, p) | Rvalue::CopyForDeref(p) => {
						let base = match p.projection.as_slice() {
							[] | [ProjectionElem::Deref] => p.local,
							_ => break None,
						};
						Operand::Copy(Place::from(base))
					}
					_ => break None,
				};
			};
			let Some(bytes) = found else {
				continue;
			};
			self.templates.insert(bb, decode(&bytes));
			self.template_locals.extend(locals);
		}
	}

	/// The one statement assigning `local` whole, if one does.
	fn defining(&self, local: Local) -> Option<&'tcx Rvalue<'tcx>> {
		self.body
			.basic_blocks
			.iter()
			.flat_map(|bb| &bb.statements)
			.find_map(|s| match &s.kind {
				StatementKind::Assign(assign) if assign.0 == Place::from(local) => Some(&assign.1),
				_ => None,
			})
	}

	/// The bytes of a constant `&[u8; N]`.
	fn template_bytes(&self, c: &mir::ConstOperand<'tcx>) -> Option<Vec<u8>> {
		let tcx = self.cx.tcx;
		let ty::Ref(_, inner, _) = c.ty().kind() else {
			return None;
		};
		let ty::Array(elem, len) = inner.kind() else {
			return None;
		};
		if !matches!(elem.kind(), ty::Uint(ty::UintTy::U8)) {
			return None;
		}
		let len = len.try_to_target_usize(tcx)?;
		let Some(Scalar::Ptr(ptr, _)) = c.const_.try_eval_scalar(tcx, self.env) else {
			return None;
		};
		let (prov, offset) = ptr.prov_and_relative_offset();
		let GlobalAlloc::Memory(alloc) = tcx.global_alloc(prov.alloc_id()) else {
			return None;
		};
		let start = offset.bytes() as usize;
		let bytes = alloc
			.inner()
			.inspect_with_uninit_and_ptr_outside_interpreter(start..start + len as usize);
		Some(bytes.to_vec())
	}

	/// Lower `call` if a model here covers it: `false` if none does.
	pub(super) fn fmt_model(&mut self, key: &str, call: &model::Call<'_, 'tcx>, ops: &mut Vec<Op>) -> R<bool> {
		let tcx = self.cx.tcx;
		let span = call.span;
		let ex = match key {
			"Arguments::new" => {
				let pieces = match self.templates.get(&call.block) {
					Some(Ok(pieces)) => pieces,
					Some(Err(msg)) => return refuse(span.source_callsite(), msg.clone()),
					None => return refuse(span.source_callsite(), "a format template that is not a constant"),
				};
				let n = call.gargs.const_at(call.gargs.len() - 1).try_to_target_usize(tcx);
				if n != Some(pieces.iter().filter(|p| **p == Piece::Arg).count() as u64) {
					return refuse(
						span.source_callsite(),
						"a format template whose placeholders do not take each argument once in turn is not supported",
					);
				}
				let pieces: Vec<String> = pieces
					.iter()
					.map(|p| match p {
						Piece::Lit(s) => format!(".lit {}", model::lean_string(s)),
						Piece::Arg => ".arg".into(),
					})
					.collect();
				let args = self.operand(&call.args[1].node, span)?;
				compound(
					format!("Rust.Fmt.new [{}] {}.toList", pieces.join(", "), args.paren()),
					&[&args],
				)
			}
			"Arguments::from_str" | "Arguments::from_str_nonconst" => {
				let s = self.operand(&call.args[0].node, span)?;
				compound(format!("Rust.Fmt.str {}", s.paren()), &[&s])
			}
			"Argument::new_display" => {
				let (ex, translated) = self.display(
					call.gargs.type_at(call.gargs.len() - 1),
					&call.args[0].node,
					span,
					false,
				)?;
				if translated {
					self.displayed.insert(call.destination.local);
				}
				ex
			}
			"std::fmt::format" | "alloc::fmt::format" => {
				let a = self.operand(&call.args[0].node, span)?;
				bound(compound(format!("Rust.format {}", a.paren()), &[&a]))
			}
			"std::hint::must_use" | "core::hint::must_use" => self.operand(&call.args[0].node, span)?,
			"String::new" => atom("\"\"".into()),
			// The text a `Formatter` holds, with what the call writes appended.
			"Formatter::write_fmt" | "Formatter::write_str" => {
				let place = self.mutable_arg(&call.args[0].node, span)?;
				let cur = self.read_place(place, span)?;
				let a = self.operand(&call.args[1].node, span)?;
				let f = match key {
					"Formatter::write_fmt" => a.paren(),
					_ => format!("(Rust.Fmt.str {})", a.paren()),
				};
				let app = Application {
					call: compound(format!("{f} {}", cur.paren()), &[&a, &cur]),
					monadic: true,
					unit: false,
					writebacks: vec![place],
				};
				self.apply(app, call.destination, span, ops)?;
				return Ok(true);
			}
			_ => return Ok(false),
		};
		self.assign(call.destination, ex, span, ops)?;
		Ok(true)
	}

	/// A call of `core::panicking`'s or `std::rt`'s `callee`, which panics with its message: a
	/// string, or `panic!`'s formatted arguments, whose `Display` impls must be `std`'s, which
	/// neither fail nor panic: a translated one could, and Rust aborts on a panic while
	/// panicking, and keeps what was written before a failure.
	pub(super) fn panic(
		&mut self,
		callee: DefId,
		args: &[rustc_span::Spanned<Operand<'tcx>>],
		span: Span,
		ops: &mut Vec<Op>,
	) -> R<()> {
		let tcx = self.cx.tcx;
		// At the `panic!` the source wrote, not inside the macro's expansion.
		let at = span.source_callsite();
		let translated = || {
			refuse(
				at,
				"a panic message whose `Display` impls may be translated ones is not supported, since they may fail or panic while panicking",
			)
		};
		let msg = match tcx.item_name(callee).as_str() {
			"panic" => self.operand(&args[0].node, span)?,
			"unreachable_default_msg" => atom(model::lean_string("internal error: entered unreachable code")),
			"panic_fmt" if self.formats_translated(&args[0].node) => return translated(),
			"panic_fmt" => {
				let a = self.operand(&args[0].node, span)?;
				bound(compound(format!("Rust.panicMessage {}", a.paren()), &[&a]))
			}
			// `panic!("{}", x)`, which writes `x` alone.
			"panic_display" => {
				let t = args[0].node.ty(self.body, tcx);
				let (a, _) = self.display(t, &args[0].node, span, true)?;
				bound(compound(format!("Rust.panicMessage {}", a.paren()), &[&a]))
			}
			_ => return refuse(at, format!("`{}` has no Lean model", tcx.def_path_str(callee))),
		};
		self.flush_all(ops);
		ops.push(Op::Throw(msg));
		Ok(())
	}

	/// Whether the `fmt::Arguments` `op` holds may have an argument a translated `Display` impl
	/// formats: a local [`Self::displayed`] holds, among those it is made from, or one made other
	/// than by `std`'s formatting calls and moves, such as a parameter or another call's result,
	/// whose formatters the trace cannot see.
	fn formats_translated(&self, op: &Operand<'tcx>) -> bool {
		let tcx = self.cx.tcx;
		let (Operand::Move(p) | Operand::Copy(p)) = op else {
			return false;
		};
		let mut seen = HashSet::new();
		let mut todo = vec![p.local];
		let push = |todo: &mut Vec<Local>, op: &Operand<'tcx>| {
			if let Operand::Move(p) | Operand::Copy(p) = op {
				todo.push(p.local);
			}
		};
		while let Some(local) = todo.pop() {
			if !seen.insert(local) {
				continue;
			}
			if self.displayed.contains(&local) || local.as_usize() <= self.body.arg_count {
				return true;
			}
			let mut made = false;
			for bb in self.body.basic_blocks.iter() {
				for stmt in &bb.statements {
					let StatementKind::Assign(assign) = &stmt.kind else {
						continue;
					};
					if assign.0.local != local {
						continue;
					}
					made = true;
					match &assign.1 {
						Rvalue::Use(op, _) => push(&mut todo, op),
						Rvalue::Ref(_, _, p) | Rvalue::CopyForDeref(p) => todo.push(p.local),
						Rvalue::Aggregate(_, ops) => ops.iter().for_each(|op| push(&mut todo, op)),
						_ => return true,
					}
				}
				let TerminatorKind::Call {
					func,
					args,
					destination,
					..
				} = &bb.terminator().kind
				else {
					continue;
				};
				if destination.local != local {
					continue;
				}
				made = true;
				let ty::FnDef(callee, _) = *func.ty(self.body, tcx).kind() else {
					return true;
				};
				match self.cx.std_key(callee).as_str() {
					"Arguments::new" => push(&mut todo, &args[1].node),
					// A `std` formatter, or a translated one [`Self::displayed`] holds.
					"Arguments::from_str" | "Arguments::from_str_nonconst" | "Argument::new_display" => {}
					_ => return true,
				}
			}
			if !made {
				return true;
			}
		}
		false
	}

	/// The `Rust.Fmt` of `x`, a `&T`, by `Display`, and whether a translated impl writes it,
	/// which `std_only` refuses.
	fn display(&mut self, t: Ty<'tcx>, x: &Operand<'tcx>, span: Span, std_only: bool) -> R<(Ex, bool)> {
		let tcx = self.cx.tcx;
		let t = t.peel_refs();
		let shown = match t.kind() {
			ty::Str => None,
			ty::Adt(..) if self.cx.string(t) => None,
			ty::Char | ty::Bool => Some("toString"),
			ty::Uint(_) => Some(".toNat"),
			ty::Int(_) => Some(".toInt"),
			_ => {
				let display = tcx
					.get_diagnostic_item(rustc_span::sym::Display)
					.and_then(|d| {
						tcx.associated_items(d)
							.filter_by_name_unhygienic(rustc_span::sym::fmt)
							.next()
					})
					.map(|m| m.def_id);
				let Some((did, gargs)) =
					display.and_then(|m| resolve_local(tcx, self.env, m, tcx.mk_args(&[t.into()])))
				else {
					return refuse(span.source_callsite(), format!("`Display` of `{t}` has no Lean model"));
				};
				if std_only {
					return refuse(
						span.source_callsite(),
						"a panic message formatted by a translated `Display` impl is not supported, since it may fail or panic while panicking",
					);
				}
				self.implementation(did, span)?;
				let f = self.callee_text(did, gargs, span)?;
				let v = self.operand(x, span)?;
				let monadic = self.cx.shapes.get(&did).is_none_or(|s| s.monadic || s.failed);
				let text = match monadic {
					true => format!("({f} {})", v.paren()),
					false => format!("(fun out => pure ({f} {} out))", v.paren()),
				};
				return Ok((atom_of(text, &[&v]), true));
			}
		};
		// `std`'s `Display`, which writes the value as Lean's `toString` does with no options.
		self.cx.ty(t, span)?;
		let v = self.operand(x, span)?;
		let text = match shown {
			None => format!("(Rust.Fmt.str {})", v.paren()),
			Some("toString") => format!("(Rust.Fmt.str (toString {}))", v.paren()),
			Some(m) => format!("(Rust.Fmt.str (toString {}{m}))", v.paren()),
		};
		Ok((atom_of(text, &[&v]), false))
	}
}
