//! Keep guest addresses in the arena. Resolve formatting methods and decode the
//! compiler's template before execution, then let host formatters render values.
use std::fmt::{self, Debug, Display, FormattingOptions};
use std::rc::Rc;

use super::*;

#[derive(Clone, Serialize, Deserialize)]
pub(super) enum Op {
	Argument(usize),
	PanicDisplay(usize),
	Assert(usize, usize),
	Arguments(Rc<[Piece]>),
	Literal,
	ToString(usize),
	Format,
	Print,
	WriteStr,
	WriteFmt,
	FromUtf8,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) enum Piece {
	Text(String),
	Arg(usize, Options),
}

#[derive(Serialize, Deserialize)]
pub(super) struct Method {
	depth: usize,
	kind: Kind,
	shapes: Vec<Vec<Variant>>,
	debug: bool,
}

#[derive(Serialize, Deserialize)]
enum Kind {
	Number(scalar::Number),
	Bool,
	Str,
	Utf8,
	Poison,
	Map(Box<Kind>, Box<Kind>),
	Sequence(Box<Kind>),
	Ref(Box<Kind>),
	Adt(usize),
	Guest(usize),
}

#[derive(Serialize, Deserialize)]
struct Variant {
	name: String,
	tuple: bool,
	fields: Vec<(String, Kind)>,
}

fn native<'tcx>(
	tcx: TyCtxt<'tcx>,
	ty: ty::Ty<'tcx>,
	debug: bool,
	shapes: &mut Vec<(ty::Ty<'tcx>, Vec<Variant>)>,
) -> Option<Kind> {
	if let ty::Ref(_, inner, _) = *ty.kind() {
		let kind = native(tcx, inner, debug, shapes)?;
		return Some(if inner.is_str() || inner.is_slice() {
			kind
		} else {
			Kind::Ref(Box::new(kind))
		});
	}
	if ty.is_bool() {
		return Some(Kind::Bool);
	}
	if ty.is_str() || is_string(tcx, ty) {
		return Some(Kind::Str);
	}
	if !ty.is_char()
		&& let Some(number) = scalar::Number::new(tcx, ty)
	{
		return Some(Kind::Number(number));
	}
	if !debug {
		return None;
	}
	if let ty::Array(t, _) | ty::Slice(t) = *ty.kind() {
		return Some(Kind::Sequence(Box::new(native(tcx, t, true, shapes)?)));
	}
	if let Some(id) = shapes.iter().position(|(t, _)| *t == ty) {
		return Some(Kind::Adt(id));
	}
	if let ty::Tuple(items) = *ty.kind() {
		let fields = items
			.iter()
			.map(|t| Some((String::new(), native(tcx, t, true, shapes)?)))
			.collect::<Option<_>>()?;
		let id = shapes.len();
		shapes.push((
			ty,
			vec![Variant {
				name: String::new(),
				tuple: true,
				fields,
			}],
		));
		return Some(Kind::Adt(id));
	}
	let ty::Adt(adt, args) = *ty.kind() else { return None };
	if map::family(tcx, ty) == Some(map::Family::Map) {
		return Some(Kind::Map(
			Box::new(native(tcx, args.type_at(0), true, shapes)?),
			Box::new(native(tcx, args.type_at(1), true, shapes)?),
		));
	}
	if shared::family(tcx, ty) == Some(shared::Family::Poison) {
		return Some(Kind::Poison);
	}
	if utf8_error(tcx, adt) {
		return Some(Kind::Utf8);
	}
	if tcx.is_diagnostic_item(sym::Vec, adt.did()) {
		return Some(Kind::Sequence(Box::new(native(tcx, args.type_at(0), true, shapes)?)));
	}
	let instance = formatter(tcx, ty, true)?;
	if !rust2_driver::builtin_derived(tcx, tcx.impl_of_assoc(instance.def_id())?) {
		return None;
	}
	// Reserve the shape before walking fields. A Vec of the same
	// derived type refers back to this entry.
	let id = shapes.len();
	shapes.push((ty, vec![]));
	for v in adt.variants() {
		let mut fields = Vec::new();
		for field in &v.fields {
			let ty = tcx.normalize_erasing_regions(TypingEnv::fully_monomorphized(), field.ty(tcx, args));
			fields.push((field.name.to_string(), native(tcx, ty, true, shapes)?));
		}
		shapes[id].1.push(Variant {
			name: v.name.to_string(),
			tuple: v.ctor.is_some(),
			fields,
		});
	}
	Some(Kind::Adt(id))
}

fn formatter<'tcx>(tcx: TyCtxt<'tcx>, ty: ty::Ty<'tcx>, debug: bool) -> Option<Instance<'tcx>> {
	let trait_id = tcx.get_diagnostic_item(rustc_span::Symbol::intern(if debug { "Debug" } else { "Display" }))?;
	let fmt = tcx
		.associated_items(trait_id)
		.in_definition_order()
		.find(|item| item.is_fn())?;
	Instance::try_resolve(
		tcx,
		TypingEnv::fully_monomorphized(),
		fmt.def_id,
		tcx.mk_args(&[ty.into()]),
	)
	.ok()?
}

pub(super) fn utf8_error(tcx: TyCtxt<'_>, adt: ty::AdtDef<'_>) -> bool {
	tcx.get_diagnostic_item(sym::Vec)
		.is_some_and(|v| v.krate == adt.did().krate)
		&& tcx.item_name(adt.did()).as_str() == "FromUtf8Error"
}

pub(super) type Site<'a, 'tcx> = (&'a Body<'tcx>, &'a [rustc_span::Spanned<Operand<'tcx>>]);

pub(super) fn method<'tcx>(
	lower: &mut Lower<'tcx>,
	mut ty: ty::Ty<'tcx>,
	debug: bool,
) -> std::result::Result<usize, &'static str> {
	let tcx = lower.tcx;
	let mut depth = 0;
	while let ty::Ref(_, inner, _) = *ty.kind() {
		if !inner.is_str() && !inner.is_slice() {
			depth += 1;
		}
		ty = inner;
	}
	let mut shapes = vec![];
	let kind = if let Some(kind) = native(tcx, ty, debug, &mut shapes) {
		kind
	} else {
		let instance = formatter(tcx, ty, debug).ok_or("unsupported formatting method")?;
		shapes.clear();
		Kind::Guest(lower.register(instance))
	};
	lower.methods.push(Method {
		kind,
		depth,
		debug,
		shapes: shapes.into_iter().map(|(_, v)| v).collect(),
	});
	Ok(lower.methods.len() - 1)
}

pub(super) fn resolve<'tcx>(
	lower: &mut Lower<'tcx>,
	site: Option<Site<'_, 'tcx>>,
	id: rustc_span::def_id::DefId,
	args: ty::GenericArgs<'tcx>,
) -> std::result::Result<Option<Call>, &'static str> {
	if id.is_local() {
		return Ok(None);
	}
	let tcx = lower.tcx;
	let name = tcx.item_name(id);
	let diagnostic = |item| tcx.is_diagnostic_item(rustc_span::Symbol::intern(item), id);
	if tcx.lang_items().panic_display() == Some(id) {
		return Ok(Some(Call::Format(Op::PanicDisplay(method(
			lower,
			args.type_at(0),
			false,
		)?))));
	}
	if lower.observe_message
		&& name.as_str() == "assert_failed"
		&& rustc_middle::ty::print::with_no_visible_paths!(tcx.def_path_str(id)) == "core::panicking::assert_failed"
	{
		return Ok(Some(Call::Format(Op::Assert(
			method(lower, args.type_at(0), true)?,
			method(lower, args.type_at(1), true)?,
		))));
	}
	let mut register = |debug| method(lower, args.types().next().ok_or("missing formatting type")?, debug);
	let owner = tcx
		.inherent_impl_of_assoc(id)
		.map(|imp| tcx.type_of(imp).instantiate_identity().skip_norm_wip());
	let op = if diagnostic("to_string_method") {
		if args.type_at(0).is_str() || is_string(tcx, args.type_at(0)) {
			return Ok(Some(Call::ToVec(None, None)));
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
				let mut options = Options::default();
				if tag & 1 != 0 {
					options.flags = Some(u32::from_le_bytes(bytes.split_off(..4)?.try_into().ok()?));
					options.decode()?;
				}
				if tag & 2 != 0 {
					options.width = Some(u16::from_le_bytes(bytes.split_off(..2)?.try_into().ok()?));
				}
				if tag & 4 != 0 {
					options.precision = Some(u16::from_le_bytes(bytes.split_off(..2)?.try_into().ok()?));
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

#[derive(Debug, Default, Serialize, Deserialize)]
pub(super) struct Options {
	flags: Option<u32>,
	width: Option<u16>,
	precision: Option<u16>,
}
impl Options {
	fn decode(&self) -> Option<FormattingOptions> {
		let mut options = FormattingOptions::new();
		if let Some(flags) = self.flags {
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
		options.width(self.width).precision(self.precision);
		Some(options)
	}
}

struct Native<'a> {
	vm: &'a Program,
	shapes: &'a [Vec<Variant>],
	at: Address,
	kind: &'a Kind,
}

impl Debug for Native<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let value = self.vm.arena.read(self.at).map_err(|_| fmt::Error)?;
		match (self.kind, value) {
			(Kind::Ref(kind), Value::Ref(at)) => Debug::fmt(
				&Native {
					vm: self.vm,
					shapes: self.shapes,
					at: *at,
					kind,
				},
				f,
			),
			(Kind::Bool, Value::Bits(n)) => Debug::fmt(&(*n != 0), f),
			(Kind::Number(number), Value::Bits(n)) => match number {
				scalar::Number::F32 => Debug::fmt(&f32::from_bits(*n as u32), f),
				scalar::Number::F64 => Debug::fmt(&f64::from_bits(*n as u64), f),
				scalar::Number::Int(i) if !i.signed => Debug::fmt(n, f),
				scalar::Number::Int(i) => match i.width {
					8 => Debug::fmt(&(*n as i8), f),
					16 => Debug::fmt(&(*n as i16), f),
					32 => Debug::fmt(&(*n as i32), f),
					64 => Debug::fmt(&(*n as i64), f),
					128 => Debug::fmt(&(*n as i128), f),
					_ => Err(fmt::Error),
				},
			},
			(Kind::Str, _) => {
				let bytes = self.vm.bytes(&Value::Ref(self.at)).map_err(|_| fmt::Error)?;
				Debug::fmt(&String::from_utf8(bytes).map_err(|_| fmt::Error)?, f)
			}
			(Kind::Map(k, v), Value::Map(nodes)) => {
				let mut builder = f.debug_map();
				for node in nodes {
					builder.entry(
						&Native {
							vm: self.vm,
							shapes: self.shapes,
							at: node.key,
							kind: k,
						},
						&Native {
							vm: self.vm,
							shapes: self.shapes,
							at: node.value.ok_or(fmt::Error)?,
							kind: v,
						},
					);
				}
				builder.finish()
			}
			(Kind::Sequence(kind), _) => {
				let view = self.vm.view(&Value::Ref(self.at)).map_err(|_| fmt::Error)?;
				let fields = self.vm.elements(view).map_err(|_| fmt::Error)?;
				f.debug_list()
					.entries(fields.iter().map(|&at| Native {
						vm: self.vm,
						shapes: self.shapes,
						at,
						kind,
					}))
					.finish()
			}
			(Kind::Poison, _) => f.debug_struct("PoisonError").finish_non_exhaustive(),
			(Kind::Utf8, Value::Utf8Error(error)) => Debug::fmt(error, f),
			(Kind::Adt(id), Value::Fields(fields) | Value::Enum(_, fields)) => {
				let variants = &self.shapes[*id];
				let index = if let Value::Enum(i, _) = value { i.0 } else { 0 };
				let v = variants.get(index).ok_or(fmt::Error)?;
				let items = v.fields.iter().zip(fields).map(|((name, kind), &at)| {
					(
						name,
						Native {
							vm: self.vm,
							shapes: self.shapes,
							at,
							kind,
						},
					)
				});
				if v.tuple {
					if v.name.is_empty() && fields.is_empty() {
						return f.write_str("()");
					}
					let mut builder = f.debug_tuple(&v.name);
					for (_, item) in items {
						builder.field(&item);
					}
					builder.finish()
				} else {
					let mut builder = f.debug_struct(&v.name);
					for (name, item) in items {
						builder.field(name, &item);
					}
					builder.finish()
				}
			}
			_ => Err(fmt::Error),
		}
	}
}

impl Program {
	pub(super) fn bytes(&self, value: &Value) -> Result<Vec<u8>> {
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

	pub(super) fn render(&mut self, index: usize, mut at: Address, options: FormattingOptions) -> Result<String> {
		let Method {
			depth,
			ref kind,
			debug,
			ref shapes,
		} = self.methods[index];
		for _ in 0..depth {
			let Value::Ref(next) = self.arena.read(at)? else {
				return Err(Failure::InvalidMir);
			};
			at = *next;
		}
		if let Kind::Guest(target) = *kind {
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
			Debug::fmt(
				&Native {
					vm: self,
					at,
					kind,
					shapes,
				},
				&mut f,
			)
		} else if matches!(kind, Kind::Str) {
			let text = String::from_utf8(self.bytes(&Value::Ref(at))?).map_err(|_| Failure::InvalidMir)?;
			Display::fmt(&text, &mut f)
		} else {
			let n = self.arena.read(at)?.clone().bits()?;
			if matches!(kind, Kind::Number(scalar::Number::F32)) {
				Display::fmt(&f32::from_bits(n as u32), &mut f)
			} else if matches!(kind, Kind::Number(scalar::Number::F64)) {
				Display::fmt(&f64::from_bits(n as u64), &mut f)
			} else if matches!(kind, Kind::Bool) {
				Display::fmt(&(n != 0), &mut f)
			} else if let Kind::Number(scalar::Number::Int(i)) = kind
				&& i.signed
			{
				let shift = 128 - i.width;
				Display::fmt(&(((n << shift) as i128) >> shift), &mut f)
			} else {
				Display::fmt(&n, &mut f)
			}
		}
		.map_err(|_| Failure::InvalidMir)?;
		Ok(text)
	}

	fn render_operand(&mut self, method: usize, value: &Value) -> Result<String> {
		match value {
			Value::Ref(at) => self.render(method, *at, FormattingOptions::new()),
			Value::Slice(_) => {
				let at = self.arena.alloc(Some(value.clone()));
				let result = self.render(method, at, FormattingOptions::new());
				self.arena.release(at)?;
				result
			}
			_ => Err(Failure::InvalidMir),
		}
	}
	pub(super) fn format_args(&mut self, value: &Value) -> Result<String> {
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
					out.push_str(&self.render(*method, *at, options.decode().ok_or(Failure::InvalidMir)?)?);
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
			(Op::PanicDisplay(method), [value]) => {
				let site = self.span;
				self.panic_message = Some(self.render_operand(method, value)?);
				self.span = site;
				return Err(Failure::Panic);
			}
			(Op::Assert(left, right), [Value::Enum(kind, _), a, b, Value::Enum(_, message)]) => {
				let site = self.span;
				let op = match kind.0 {
					0 => "==",
					1 => "!=",
					_ => return Err(Failure::InvalidMir),
				};
				let mut out = format!("assertion `left {op} right` failed");
				if let Some(&at) = message.first() {
					let arguments = self.arena.read(at)?.clone();
					out.push_str(": ");
					out.push_str(&self.format_args(&arguments)?);
				}
				out.push_str("\n  left: ");
				out.push_str(&self.render_operand(left, a)?);
				out.push_str("\n right: ");
				out.push_str(&self.render_operand(right, b)?);
				self.span = site;
				self.panic_message = Some(out);
				return Err(Failure::Panic);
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
				let text = self.format_args(arguments)?;
				if let Some(output) = &mut self.output {
					std::io::Write::write_all(output, text.as_bytes()).map_err(|_| Failure::Output)?;
				} else {
					eprint!("{text}");
				}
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
