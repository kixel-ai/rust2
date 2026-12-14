//! Keep guest addresses in the arena. Resolve formatting methods and decode the
//! compiler's template before execution, then let host formatters render values.
use std::fmt::{self, Debug, Display, FormattingOptions};
use std::rc::Rc;

use super::*;

#[derive(Clone)]
pub(super) enum Op {
	Argument(usize),
	Arguments(Rc<[Piece]>),
	Literal,
	ToString(usize),
	Format,
	Print,
	WriteStr,
	WriteFmt,
	FromUtf8,
}

#[derive(Debug)]
pub(super) enum Piece {
	Text(String),
	Arg(usize, FormattingOptions),
}

#[derive(Clone, Copy)]
pub(super) struct Method<'tcx> {
	ty: ty::Ty<'tcx>,
	guest: Option<Instance<'tcx>>,
	debug: bool,
}

fn method<'tcx>(tcx: TyCtxt<'tcx>, ty: ty::Ty<'tcx>, debug: bool) -> Option<Method<'tcx>> {
	let base = ty.peel_refs();
	let guest = if base.is_integral()
		|| base.is_bool()
		|| base.is_str()
		|| is_string(tcx, base)
		|| matches!(base.kind(), ty::Float(ty::FloatTy::F32 | ty::FloatTy::F64))
	{
		None
	} else {
		let trait_id = tcx.get_diagnostic_item(rustc_span::Symbol::intern(if debug { "Debug" } else { "Display" }))?;
		let fmt = tcx
			.associated_items(trait_id)
			.in_definition_order()
			.find(|item| item.is_fn())?;
		let instance = Instance::try_resolve(
			tcx,
			TypingEnv::fully_monomorphized(),
			fmt.def_id,
			tcx.mk_args(&[base.into()]),
		)
		.ok()??;
		if debug && native_debug(tcx, base, instance) {
			None
		} else if matches!(instance.def, ty::InstanceKind::Item(_)) && tcx.is_mir_available(instance.def_id()) {
			Some(instance)
		} else {
			return None;
		}
	};
	Some(Method { ty, guest, debug })
}

// A derived formatter can use the host's builders only when every field can
// too. A user-written implementation must run from its own validated MIR.
fn native_debug<'tcx>(tcx: TyCtxt<'tcx>, ty: ty::Ty<'tcx>, instance: Instance<'tcx>) -> bool {
	let ty::Adt(adt, args) = *ty.kind() else { return false };
	if utf8_error(tcx, adt) {
		return true;
	}
	tcx.impl_of_assoc(instance.def_id())
		.is_some_and(|imp| rust2_driver::builtin_derived(tcx, imp))
		&& adt.all_fields().all(|field| {
			let ty = tcx.normalize_erasing_regions(TypingEnv::fully_monomorphized(), field.ty(tcx, args));
			!ty.is_ref() && method(tcx, ty, true).is_some_and(|m| m.guest.is_none())
		})
}

pub(super) fn utf8_error(tcx: TyCtxt<'_>, adt: ty::AdtDef<'_>) -> bool {
	tcx.get_diagnostic_item(sym::Vec)
		.is_some_and(|v| v.krate == adt.did().krate)
		&& tcx.item_name(adt.did()).as_str() == "FromUtf8Error"
}

pub(super) type Site<'a, 'tcx> = (&'a Body<'tcx>, &'a [rustc_span::Spanned<Operand<'tcx>>]);

pub(super) fn resolve<'tcx>(
	tcx: TyCtxt<'tcx>,
	site: Option<Site<'_, 'tcx>>,
	id: rustc_span::def_id::DefId,
	args: ty::GenericArgs<'tcx>,
	methods: &mut Vec<Method<'tcx>>,
	mut enqueue: impl FnMut(Instance<'tcx>),
) -> std::result::Result<Option<Call<'tcx>>, &'static str> {
	if id.is_local() {
		return Ok(None);
	}
	let name = tcx.item_name(id);
	let diagnostic = |item| tcx.is_diagnostic_item(rustc_span::Symbol::intern(item), id);
	let mut register = |debug| -> std::result::Result<usize, &'static str> {
		let m = method(tcx, args.types().next().ok_or("missing formatting type")?, debug)
			.ok_or("unsupported formatting method")?;
		if let Some(target) = m.guest {
			enqueue(target);
		}
		methods.push(m);
		Ok(methods.len() - 1)
	};
	let owner = tcx
		.inherent_impl_of_assoc(id)
		.map(|imp| tcx.type_of(imp).instantiate_identity().skip_norm_wip());
	let op = if diagnostic("to_string_method") {
		if args.type_at(0).is_str() || is_string(tcx, args.type_at(0)) {
			return Ok(Some(Call::ToVec(tcx.types.u8, None)));
		}
		Op::ToString(register(false)?)
	} else if diagnostic("string_from_utf8") {
		Op::FromUtf8
	} else if let Some(ty::Adt(adt, _)) = owner.map(|t| *t.kind()) {
		let did = adt.did();
		let core = tcx
			.get_diagnostic_item(sym::Debug)
			.is_some_and(|d| d.krate == did.krate);
		let family = tcx.item_name(did);
		match (family.as_str(), name.as_str()) {
			("Argument", "new_display" | "new_debug") if core => Op::Argument(register(name.as_str() == "new_debug")?),
			("Arguments", "new") if core => {
				let (body, operands) = site.ok_or("indirect format template")?;
				let [template, values] = operands else {
					return Err("unknown formatting arguments");
				};
				let ty::Array(_, n) = *values.node.ty(body, tcx).peel_refs().kind() else {
					return Err("unknown argument array");
				};
				let count = n.try_to_target_usize(tcx).ok_or("unknown argument count")? as usize;
				let bytes = template_bytes(tcx, body, &template.node).ok_or("nonconstant format template")?;
				Op::Arguments(decode(&bytes, count).ok_or("unsupported format template")?.into())
			}
			("Arguments", "from_str" | "from_str_nonconst") if core => Op::Literal,
			("Formatter", "write_str") if core => Op::WriteStr,
			("Formatter", "write_fmt") if core => Op::WriteFmt,
			_ => return Ok(None),
		}
	} else if tcx.crate_name(id.krate).as_str() == "alloc"
		&& name.as_str() == "format"
		&& tcx.item_name(tcx.parent(id)).as_str() == "fmt"
	{
		Op::Format
	} else if tcx.crate_name(id.krate).as_str() == "std" && name.as_str() == "_print" {
		Op::Print
	} else {
		return Ok(None);
	};
	Ok(Some(Call::Format(op)))
}

fn template_bytes<'tcx>(tcx: TyCtxt<'tcx>, body: &Body<'tcx>, op: &Operand<'tcx>) -> Option<Vec<u8>> {
	let c = if let Operand::Constant(c) = op {
		c
	} else {
		let mut local = op.place()?.as_local()?;
		// At mir-opt-level=0 the compiler reborrows the byte literal.
		let mut constant = None;
		for _ in 0..body.local_decls.len() {
			let mut defs = body
				.basic_blocks
				.iter()
				.flat_map(|bb| &bb.statements)
				.filter_map(|stmt| {
					let S::Assign(pair) = &stmt.kind else { return None };
					(pair.0.as_local() == Some(local)).then_some(&pair.1)
				});
			let def = defs.next()?;
			if defs.next().is_some() {
				return None;
			}
			match def {
				Rvalue::Use(Operand::Constant(c), _) => {
					constant = Some(c);
					break;
				}
				Rvalue::Ref(_, _, place) if matches!(place.projection.as_slice(), [ProjectionElem::Deref]) => {
					local = place.local
				}
				_ => return None,
			}
		}
		constant?
	};
	let ty::Array(_, n) = *c.const_.ty().peel_refs().kind() else {
		return None;
	};
	let len = n.try_to_target_usize(tcx)? as usize;
	let mir::ConstValue::Scalar(Scalar::Ptr(ptr, _)) =
		c.const_.eval(tcx, TypingEnv::fully_monomorphized(), c.span).ok()?
	else {
		return None;
	};
	let (prov, offset) = ptr.prov_and_relative_offset();
	let GlobalAlloc::Memory(mem) = tcx.global_alloc(prov.alloc_id()) else {
		return None;
	};
	let start = offset.bytes() as usize;
	Some(
		mem.inner()
			.inspect_with_uninit_and_ptr_outside_interpreter(start..start + len)
			.to_vec(),
	)
}

// The pinned core::fmt::Arguments encoding. Dynamic counts require a separate
// Argument::from_usize and are refused until the VM models that argument.
fn decode(mut bytes: &[u8], count: usize) -> Option<Vec<Piece>> {
	let mut pieces = Vec::new();
	let mut next = 0;
	loop {
		let tag = *bytes.split_off_first()?;
		match tag {
			0 if bytes.is_empty() => return Some(pieces),
			1..=0x80 => {
				let len = if tag == 0x80 {
					u16::from_le_bytes(bytes.split_off(..2)?.try_into().ok()?) as usize
				} else {
					tag as usize
				};
				pieces.push(Piece::Text(
					std::str::from_utf8(bytes.split_off(..len)?).ok()?.to_owned(),
				));
			}
			0xc0..=0xcf => {
				let mut options = FormattingOptions::new();
				if tag & 1 != 0 {
					let flags = u32::from_le_bytes(bytes.split_off(..4)?.try_into().ok()?);
					options
						.fill(char::from_u32(flags & 0x1fffff)?)
						.sign(match (flags >> 21) & 3 {
							0 => None,
							1 => Some(fmt::Sign::Plus),
							2 => Some(fmt::Sign::Minus),
							_ => return None,
						})
						.alternate(flags & (1 << 23) != 0)
						.sign_aware_zero_pad(flags & (1 << 24) != 0)
						.debug_as_hex(match (flags >> 25) & 3 {
							0 => None,
							1 => Some(fmt::DebugAsHex::Lower),
							2 => Some(fmt::DebugAsHex::Upper),
							_ => return None,
						})
						.align(match flags >> 29 {
							0 => Some(fmt::Alignment::Left),
							1 => Some(fmt::Alignment::Right),
							2 => Some(fmt::Alignment::Center),
							3 => None,
							_ => return None,
						});
				}
				if tag & 2 != 0 {
					options.width(Some(u16::from_le_bytes(bytes.split_off(..2)?.try_into().ok()?)));
				}
				if tag & 4 != 0 {
					options.precision(Some(u16::from_le_bytes(bytes.split_off(..2)?.try_into().ok()?)));
				}
				if tag & 8 != 0 {
					next = u16::from_le_bytes(bytes.split_off(..2)?.try_into().ok()?) as usize;
				}
				if next >= count {
					return None;
				}
				pieces.push(Piece::Arg(next, options));
				next += 1;
			}
			_ => return None,
		}
	}
}

// Host debug builders supply field punctuation and pretty indentation.
struct Native<'a, 'tcx> {
	vm: &'a Machine<'tcx>,
	at: Address,
	ty: ty::Ty<'tcx>,
}

impl Debug for Native<'_, '_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let value = self.vm.arena.read(self.at).map_err(|_| fmt::Error)?;
		match value {
			Value::Bits(n) => match self.ty.kind() {
				ty::Float(ty::FloatTy::F32) => Debug::fmt(&f32::from_bits(*n as u32), f),
				ty::Float(ty::FloatTy::F64) => Debug::fmt(&f64::from_bits(*n as u64), f),
				ty::Bool => Debug::fmt(&(*n != 0), f),
				ty::Uint(_) => Debug::fmt(n, f),
				ty::Int(_) => match self.vm.width(self.ty).map_err(|_| fmt::Error)? {
					8 => Debug::fmt(&(*n as i8), f),
					16 => Debug::fmt(&(*n as i16), f),
					32 => Debug::fmt(&(*n as i32), f),
					64 => Debug::fmt(&(*n as i64), f),
					128 => Debug::fmt(&(*n as i128), f),
					_ => Err(fmt::Error),
				},
				_ => Err(fmt::Error),
			},
			Value::Vector(_) if is_string(self.vm.tcx, self.ty) => {
				let bytes = self.vm.bytes(&Value::Ref(self.at)).map_err(|_| fmt::Error)?;
				Debug::fmt(&String::from_utf8(bytes).map_err(|_| fmt::Error)?, f)
			}
			Value::Utf8Error(error) => Debug::fmt(error, f),
			Value::Fields(fields) | Value::Enum(_, fields) => {
				let ty::Adt(adt, args) = *self.ty.kind() else {
					return Err(fmt::Error);
				};
				let variant = match value {
					Value::Enum(index, _) => adt.variant(*index),
					_ => adt.non_enum_variant(),
				};
				let name = variant.name.as_str();
				let items = variant.fields.iter().zip(fields).map(|(field, &at)| {
					let tcx = self.vm.tcx;
					let ty = tcx.normalize_erasing_regions(TypingEnv::fully_monomorphized(), field.ty(tcx, args));
					(field.name, Native { vm: self.vm, at, ty })
				});
				if variant.ctor.is_some() {
					let mut builder = f.debug_tuple(name);
					for (_, v) in items {
						builder.field(&v);
					}
					builder.finish()
				} else {
					let mut builder = f.debug_struct(name);
					for (key, v) in items {
						builder.field(key.as_str(), &v);
					}
					builder.finish()
				}
			}
			_ => Err(fmt::Error),
		}
	}
}

impl<'tcx> Machine<'tcx> {
	fn bytes(&self, value: &Value) -> Result<Vec<u8>> {
		self.elements(self.view(value)?)?
			.iter()
			.map(|&at| Ok(self.arena.read(at)?.clone().bits()? as u8))
			.collect()
	}

	fn string(&mut self, text: String) -> Value {
		Value::Vector(
			text.bytes()
				.map(|b| self.arena.alloc(Some(Value::Bits(b.into()))))
				.collect(),
		)
	}

	fn render(&mut self, index: usize, mut at: Address, options: FormattingOptions) -> Result<String> {
		let Method { mut ty, guest, debug } = self.methods[index];
		while let ty::Ref(_, inner, _) = *ty.kind() {
			if inner.is_str() {
				let s = String::from_utf8(self.bytes(self.arena.read(at)?)?).map_err(|_| Failure::InvalidMir)?;
				let mut text = String::new();
				let mut f = options.create_formatter(&mut text);
				if debug {
					Debug::fmt(&s, &mut f)
				} else {
					Display::fmt(&s, &mut f)
				}
				.map_err(|_| Failure::InvalidMir)?;
				return Ok(text);
			}
			let Value::Ref(next) = self.arena.read(at)? else {
				return Err(Failure::InvalidMir);
			};
			at = *next;
			ty = inner;
		}
		if let Some(target) = guest {
			let out = self.arena.alloc(Some(Value::Writer(String::new())));
			let result = self.call(target, vec![Value::Ref(at), Value::Ref(out)])?;
			let Some(Value::Writer(s)) = self.arena.end(out)? else {
				return Err(Failure::InvalidMir);
			};
			let Value::Enum(variant, fields) = result else {
				return Err(Failure::InvalidMir);
			};
			for field in fields {
				self.arena.release(field)?;
			}
			if variant.as_usize() != 0 {
				return Err(Failure::Panic);
			}
			return Ok(s);
		}
		let mut text = String::new();
		let mut f = options.create_formatter(&mut text);
		if debug {
			Debug::fmt(&Native { vm: self, at, ty }, &mut f)
		} else if is_string(self.tcx, ty) {
			let text = String::from_utf8(self.bytes(&Value::Ref(at))?).map_err(|_| Failure::InvalidMir)?;
			Display::fmt(&text, &mut f)
		} else {
			let n = self.arena.read(at)?.clone().bits()?;
			if ty == self.tcx.types.f32 {
				Display::fmt(&f32::from_bits(n as u32), &mut f)
			} else if ty == self.tcx.types.f64 {
				Display::fmt(&f64::from_bits(n as u64), &mut f)
			} else if ty.is_bool() {
				Display::fmt(&(n != 0), &mut f)
			} else if ty.is_signed() {
				let shift = 128 - self.width(ty)?;
				Display::fmt(&(((n << shift) as i128) >> shift), &mut f)
			} else {
				Display::fmt(&n, &mut f)
			}
		}
		.map_err(|_| Failure::InvalidMir)?;
		Ok(text)
	}

	fn format_args(&mut self, value: &Value) -> Result<String> {
		let Value::Arguments(pieces, args) = value else {
			return Err(Failure::InvalidMir);
		};
		let mut out = String::new();
		for piece in pieces.iter() {
			match piece {
				Piece::Text(s) => out.push_str(s),
				Piece::Arg(index, options) => {
					let Some(Value::Argument(method, at)) = args.get(*index) else {
						return Err(Failure::InvalidMir);
					};
					out.push_str(&self.render(*method, *at, *options)?);
				}
			}
		}
		Ok(out)
	}

	pub(super) fn format_op(&mut self, op: Op, args: Vec<Value>) -> Result<Value> {
		Ok(match (op, args.as_slice()) {
			(Op::FromUtf8, [value]) => {
				let Value::Vector(fields) = value else {
					return Err(Failure::InvalidMir);
				};
				let bytes = fields
					.iter()
					.map(|&at| Ok(self.arena.read(at)?.clone().bits()? as u8))
					.collect::<Result<_>>()?;
				match String::from_utf8(bytes) {
					Ok(_) => Value::Enum(VariantIdx::from_usize(0), vec![self.arena.alloc(Some(value.clone()))]),
					Err(err) => {
						for &field in fields {
							self.arena.release(field)?;
						}
						Value::Enum(
							VariantIdx::from_usize(1),
							vec![self.arena.alloc(Some(Value::Utf8Error(err)))],
						)
					}
				}
			}
			(Op::Argument(method), [Value::Ref(at)]) => Value::Argument(method, *at),
			(Op::Arguments(pieces), [_, values]) => {
				let args = self
					.elements(self.view(values)?)?
					.iter()
					.map(|&at| self.arena.read(at).cloned())
					.collect::<std::result::Result<_, _>>()?;
				Value::Arguments(pieces, args)
			}
			(Op::Literal, [s]) => {
				let text = String::from_utf8(self.bytes(s)?).map_err(|_| Failure::InvalidMir)?;
				Value::Arguments(Rc::from([Piece::Text(text)]), vec![])
			}
			(Op::ToString(method), [Value::Ref(at)]) => {
				let text = self.render(method, *at, FormattingOptions::new())?;
				self.string(text)
			}
			(Op::Format, [arguments]) => {
				let text = self.format_args(arguments)?;
				self.string(text)
			}
			(Op::Print, [arguments]) => {
				eprint!("{}", self.format_args(arguments)?);
				Value::Fields(vec![])
			}
			(op @ (Op::WriteStr | Op::WriteFmt), [Value::Ref(at), value]) => {
				let s = if matches!(op, Op::WriteStr) {
					String::from_utf8(self.bytes(value)?).map_err(|_| Failure::InvalidMir)?
				} else {
					self.format_args(value)?
				};
				let Value::Writer(mut out) = self.arena.take(*at)? else {
					return Err(Failure::InvalidMir);
				};
				out.push_str(&s);
				self.arena.replace(*at, Some(Value::Writer(out)))?;
				Value::Enum(
					VariantIdx::from_usize(0),
					vec![self.arena.alloc(Some(Value::Fields(vec![])))],
				)
			}
			_ => return Err(Failure::InvalidMir),
		})
	}
}
