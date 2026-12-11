//! The one deserializer: reads any shape's value from JSON text, accepting and refusing what
//! `serde_json::from_str` does with serde's derived impls.
//!
//! Every decode writes into uninitialized memory and, on error, leaves it uninitialized, having
//! dropped whatever it initialized; [`Partial`] and [`Owned`] are the guards that do so, on unwind too.

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::alloc::Layout;

use crate::error::{Error, ErrorKind};
use crate::shape::{Default, EnumDesc, Field, Int, Kind, Shape, StructDesc, Tag, Variant, VariantKind};

type Result<T> = core::result::Result<T, Error>;

/// serde_json's nesting limit: the 128th open array or object is an error.
const DEPTH: u32 = 128;

pub(crate) struct De<'a> {
	src: &'a [u8],
	pos: usize,
	/// How many more arrays and objects may open.
	depth: u32,
}

/// An object member a struct has not claimed, kept for its flattened fields or an enum's tag.
struct Entry<'a> {
	key: Cow<'a, str>,
	/// Where the value starts.
	pos: usize,
	/// Whether a flattened struct took it.
	taken: bool,
}

enum Num {
	U(u64),
	I(i64),
	F(f64),
}

/// Where a struct's members come from.
enum Members<'e, 'a> {
	/// The object at the input's position.
	Stream,
	/// Members an enclosing object set aside.
	Entries(&'e mut Vec<Entry<'a>>),
}

impl<'a> De<'a> {
	pub(crate) fn new(src: &'a str) -> Self {
		Self {
			src: src.as_bytes(),
			pos: 0,
			depth: DEPTH,
		}
	}

	pub(crate) fn end(&mut self) -> Result<()> {
		self.ws();
		match self.pos < self.src.len() {
			true => Err(self.error(ErrorKind::TrailingCharacters)),
			false => Ok(()),
		}
	}

	fn error(&self, kind: ErrorKind) -> Error {
		Error::at(kind, self.pos)
	}

	fn ws(&mut self) {
		while let Some(b' ' | b'\n' | b'\r' | b'\t') = self.src.get(self.pos) {
			self.pos += 1;
		}
	}

	/// The next non-whitespace byte, not consumed.
	fn peek(&mut self) -> Result<u8> {
		self.ws();
		self.src
			.get(self.pos)
			.copied()
			.ok_or_else(|| self.error(ErrorKind::Eof))
	}

	fn expect(&mut self, byte: u8, message: &'static str) -> Result<()> {
		match self.peek()? == byte {
			true => {
				self.pos += 1;
				Ok(())
			}
			false => Err(self.error(ErrorKind::Syntax(message))),
		}
	}

	fn literal(&mut self, word: &'static [u8]) -> Result<()> {
		let end = self.pos + word.len();
		match self.src.get(self.pos..end) {
			Some(found) if found == word => {
				self.pos = end;
				Ok(())
			}
			Some(_) => Err(self.error(ErrorKind::Syntax("expected ident"))),
			None => Err(self.error(ErrorKind::Eof)),
		}
	}

	fn invalid_type(&self, expected: &'static str) -> Error {
		self.error(ErrorKind::InvalidType { expected })
	}

	fn open(&mut self) -> Result<()> {
		self.depth -= 1;
		if self.depth == 0 {
			return Err(self.error(ErrorKind::RecursionLimit));
		}
		self.pos += 1;
		Ok(())
	}

	fn close(&mut self) {
		self.depth += 1;
	}

	/// Steps to the next array element after `[`, returning false at `]`, which it consumes.
	fn next_elem(&mut self, first: &mut bool) -> Result<bool> {
		let byte = self.peek()?;
		if byte == b']' {
			if !*first && self.src[self.pos - 1] == b',' {
				return Err(self.error(ErrorKind::Syntax("trailing comma")));
			}
			self.pos += 1;
			return Ok(false);
		}
		if !core::mem::take(first) {
			if byte != b',' {
				return Err(self.error(ErrorKind::Syntax("expected `,` or `]`")));
			}
			self.pos += 1;
			if self.peek()? == b']' {
				return Err(self.error(ErrorKind::Syntax("trailing comma")));
			}
		}
		Ok(true)
	}

	/// Reads the next object key and its `:` after `{`, or None at `}`, which it consumes.
	fn next_key(&mut self, first: &mut bool) -> Result<Option<Cow<'a, str>>> {
		let mut byte = self.peek()?;
		if byte == b'}' && *first {
			self.pos += 1;
			return Ok(None);
		}
		if !core::mem::take(first) {
			match byte {
				b'}' => {
					self.pos += 1;
					return Ok(None);
				}
				b',' => {
					self.pos += 1;
					byte = self.peek()?;
					if byte == b'}' {
						return Err(self.error(ErrorKind::Syntax("trailing comma")));
					}
				}
				_ => return Err(self.error(ErrorKind::Syntax("expected `,` or `}`"))),
			}
		}
		if byte != b'"' {
			return Err(self.error(ErrorKind::Syntax("key must be a string")));
		}
		let key = self.string()?;
		self.expect(b':', "expected `:`")?;
		Ok(Some(key))
	}

	/// Reads a string at `"`.
	fn string(&mut self) -> Result<Cow<'a, str>> {
		self.pos += 1;
		let start = self.pos;
		let run = self.src[start..]
			.iter()
			.position(|&b| b == b'"' || b == b'\\' || b < 0x20);
		self.pos = run.map_or(self.src.len(), |run| start + run);
		match self.src.get(self.pos) {
			None => return Err(self.error(ErrorKind::Eof)),
			Some(b'"') => {
				// SAFETY: the input is a `str`, and this slice is between two ASCII quotes.
				let text = unsafe { core::str::from_utf8_unchecked(&self.src[start..self.pos]) };
				self.pos += 1;
				return Ok(Cow::Borrowed(text));
			}
			Some(b'\\') => {}
			Some(_) => return Err(self.error(ErrorKind::Syntax("control character in string"))),
		}
		let mut out = Vec::from(&self.src[start..self.pos]);
		loop {
			match self.src.get(self.pos) {
				None => return Err(self.error(ErrorKind::Eof)),
				Some(b'"') => {
					self.pos += 1;
					// SAFETY: `out` holds slices of the `str` input cut at ASCII bytes, and whole
					// chars encoded by `char::encode_utf8`.
					return Ok(Cow::Owned(unsafe { String::from_utf8_unchecked(out) }));
				}
				Some(b'\\') => {
					self.pos += 1;
					let escaped = self
						.src
						.get(self.pos)
						.copied()
						.ok_or_else(|| self.error(ErrorKind::Eof))?;
					self.pos += 1;
					let byte = match escaped {
						b'"' => b'"',
						b'\\' => b'\\',
						b'/' => b'/',
						b'b' => 0x08,
						b'f' => 0x0c,
						b'n' => b'\n',
						b'r' => b'\r',
						b't' => b'\t',
						b'u' => {
							let c = self.unicode_escape()?;
							out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
							continue;
						}
						_ => return Err(self.error(ErrorKind::Syntax("invalid escape"))),
					};
					out.push(byte);
				}
				Some(0..0x20) => return Err(self.error(ErrorKind::Syntax("control character in string"))),
				Some(&byte) => {
					out.push(byte);
					self.pos += 1;
				}
			}
		}
	}

	/// Reads the hex digits after `\u`, and a low surrogate's escape after a high one.
	fn unicode_escape(&mut self) -> Result<char> {
		let high = self.hex4()?;
		let code = match high {
			0xd800..0xdc00 => {
				if self.src.get(self.pos..self.pos + 2) != Some(b"\\u") {
					return Err(self.error(ErrorKind::Syntax("lone leading surrogate in hex escape")));
				}
				self.pos += 2;
				let low = self.hex4()?;
				if !(0xdc00..0xe000).contains(&low) {
					return Err(self.error(ErrorKind::Syntax("lone leading surrogate in hex escape")));
				}
				0x10000 + ((u32::from(high) - 0xd800) << 10) + (u32::from(low) - 0xdc00)
			}
			0xdc00..0xe000 => return Err(self.error(ErrorKind::Syntax("lone trailing surrogate in hex escape"))),
			_ => u32::from(high),
		};
		Ok(char::from_u32(code).expect("a scalar value outside the surrogates"))
	}

	fn hex4(&mut self) -> Result<u16> {
		let digits = self
			.src
			.get(self.pos..self.pos + 4)
			.ok_or_else(|| self.error(ErrorKind::Eof))?;
		let mut value = 0u16;
		for &digit in digits {
			let nibble = (digit as char)
				.to_digit(16)
				.ok_or_else(|| self.error(ErrorKind::Syntax("invalid escape")))?;
			value = value << 4 | nibble as u16;
		}
		self.pos += 4;
		Ok(value)
	}

	/// Lexes a number, returning whether it is an integer that fits a u64 with its magnitude.
	fn lex_number(&mut self) -> Result<Option<u64>> {
		let invalid = |de: &Self| de.error(ErrorKind::Syntax("invalid number"));
		if self.src.get(self.pos) == Some(&b'-') {
			self.pos += 1;
		}
		let mut magnitude = Some(0u64);
		match self.src.get(self.pos) {
			Some(b'0') => {
				self.pos += 1;
				if self.src.get(self.pos).is_some_and(u8::is_ascii_digit) {
					return Err(invalid(self));
				}
			}
			Some(b'1'..=b'9') => {
				while let Some(&digit @ b'0'..=b'9') = self.src.get(self.pos) {
					magnitude = magnitude
						.and_then(|m| m.checked_mul(10))
						.and_then(|m| m.checked_add(u64::from(digit - b'0')));
					self.pos += 1;
				}
			}
			Some(_) => return Err(invalid(self)),
			None => return Err(self.error(ErrorKind::Eof)),
		}
		if self.src.get(self.pos) == Some(&b'.') {
			self.pos += 1;
			magnitude = None;
			self.digits()?;
		}
		if let Some(b'e' | b'E') = self.src.get(self.pos) {
			self.pos += 1;
			magnitude = None;
			if let Some(b'+' | b'-') = self.src.get(self.pos) {
				self.pos += 1;
			}
			self.digits()?;
		}
		Ok(magnitude)
	}

	fn digits(&mut self) -> Result<()> {
		match self.src.get(self.pos) {
			Some(b'0'..=b'9') => {}
			Some(_) => return Err(self.error(ErrorKind::Syntax("invalid number"))),
			None => return Err(self.error(ErrorKind::Eof)),
		}
		while let Some(b'0'..=b'9') = self.src.get(self.pos) {
			self.pos += 1;
		}
		Ok(())
	}

	/// Reads a number as serde_json classifies it: a non-negative integer as a u64, a negative one
	/// as an i64, and anything else (a fraction, an exponent, `-0`, or an integer too wide) as an f64.
	///
	/// `single` parses a float to `f32` directly, as serde_json does for an `f32`, so it rounds
	/// once and fails past `f32`'s range.
	fn number(&mut self, single: bool) -> Result<Num> {
		let start = self.pos;
		let negative = self.src[start] == b'-';
		let magnitude = self.lex_number()?;
		Ok(match magnitude {
			Some(m) if !negative => Num::U(m),
			Some(m) => match (m as i64).wrapping_neg() {
				neg if neg >= 0 => Num::F(-(m as f64)),
				neg => Num::I(neg),
			},
			None => {
				// SAFETY: the lexer accepted only ASCII.
				let text = unsafe { core::str::from_utf8_unchecked(&self.src[start..self.pos]) };
				let value: f64 = match single {
					true => text.parse::<f32>().map(f64::from),
					false => text.parse(),
				}
				.expect("the lexer accepts only Rust's float grammar");
				if value.is_infinite() {
					return Err(Error::at(ErrorKind::NumberOutOfRange, start));
				}
				Num::F(value)
			}
		})
	}

	/// Skips one value, checking its syntax, with no nesting limit, as serde_json ignores values.
	fn skip(&mut self) -> Result<()> {
		let mut stack = Vec::new();
		'value: loop {
			match self.peek()? {
				b'"' => {
					self.string()?;
				}
				b'-' | b'0'..=b'9' => {
					self.lex_number()?;
				}
				b't' => self.literal(b"true")?,
				b'f' => self.literal(b"false")?,
				b'n' => self.literal(b"null")?,
				b'[' => {
					self.pos += 1;
					if self.peek()? != b']' {
						stack.push(b']');
						continue 'value;
					}
					self.pos += 1;
				}
				b'{' => {
					self.pos += 1;
					if self.peek()? != b'}' {
						stack.push(b'}');
						self.member_key()?;
						continue 'value;
					}
					self.pos += 1;
				}
				_ => return Err(self.error(ErrorKind::Syntax("expected value"))),
			}
			loop {
				let Some(&close) = stack.last() else { return Ok(()) };
				match self.peek()? {
					b',' => {
						self.pos += 1;
						if close == b'}' {
							self.member_key()?;
						} else if self.peek()? == b']' {
							return Err(self.error(ErrorKind::Syntax("trailing comma")));
						}
						continue 'value;
					}
					byte if byte == close => {
						self.pos += 1;
						stack.pop();
					}
					_ => return Err(self.error(ErrorKind::Syntax("expected `,` or a close"))),
				}
			}
		}
	}

	fn member_key(&mut self) -> Result<()> {
		if self.peek()? != b'"' {
			return Err(self.error(ErrorKind::Syntax("key must be a string")));
		}
		self.string()?;
		self.expect(b':', "expected `:`")
	}

	/// Reads a value of `shape` into `dst`.
	///
	/// # Safety
	/// `dst` is valid for writes of the shape's type, and uninitialized; on error it stays so.
	pub(crate) unsafe fn value(&mut self, shape: &Shape, dst: *mut u8) -> Result<()> {
		// Each arm is its own fn, so this frame, one per nesting level, stays small.
		// SAFETY: the caller's contract, passed on.
		unsafe {
			match &shape.kind {
				Kind::Option(desc) => match self.peek()? {
					b'n' => {
						self.literal(b"null")?;
						(desc.none)(dst);
						Ok(())
					}
					_ => {
						let inner = (desc.inner)();
						(desc.some)(dst, &mut |slot| self.value(inner, slot))
					}
				},
				Kind::Seq(_) => self.seq(shape, dst),
				Kind::Map(_) => self.map(shape, dst),
				Kind::Tuple(fields) => self.tuple(fields, dst, "a tuple"),
				Kind::Struct(desc) => self.structure(desc, shape.layout, dst),
				Kind::Enum(desc) => self.enumeration(desc, shape.drop, dst),
				Kind::Wrap(desc) => {
					let inner = (desc.de)();
					(desc.decode)(dst, &mut |slot| self.value(inner, slot))
				}
				_ => self.scalar(shape, dst),
			}
		}
	}

	#[inline(never)]
	unsafe fn scalar(&mut self, shape: &Shape, dst: *mut u8) -> Result<()> {
		// SAFETY (every write below): `dst` is the shape's type.
		unsafe {
			match &shape.kind {
				Kind::Unit => match self.peek()? {
					b'n' => self.literal(b"null"),
					_ => Err(self.invalid_type("unit")),
				},
				Kind::Ignored => self.skip(),
				Kind::Bool => {
					let value = match self.peek()? {
						b't' => self.literal(b"true").map(|()| true)?,
						b'f' => self.literal(b"false").map(|()| false)?,
						_ => return Err(self.invalid_type("a boolean")),
					};
					dst.cast::<bool>().write(value);
					Ok(())
				}
				Kind::Int(int) => {
					let num = match self.peek()? {
						b'-' | b'0'..=b'9' => self.number(false)?,
						_ => return Err(self.invalid_type(int_name(*int))),
					};
					write_int(*int, num, dst).map_err(|kind| self.error(kind))
				}
				Kind::F32 | Kind::F64 => {
					let value = match self.peek()? {
						b'-' | b'0'..=b'9' => match self.number(matches!(shape.kind, Kind::F32))? {
							Num::U(v) => v as f64,
							Num::I(v) => v as f64,
							Num::F(v) => v,
						},
						_ => return Err(self.invalid_type("a float")),
					};
					match shape.kind {
						Kind::F32 => dst.cast::<f32>().write(value as f32),
						_ => dst.cast::<f64>().write(value),
					}
					Ok(())
				}
				Kind::Char => {
					if self.peek()? != b'"' {
						return Err(self.invalid_type("a character"));
					}
					let text = self.string()?;
					let mut chars = text.chars();
					match (chars.next(), chars.next()) {
						(Some(c), None) => {
							dst.cast::<char>().write(c);
							Ok(())
						}
						_ => Err(self.error(ErrorKind::InvalidValue {
							expected: "a character",
						})),
					}
				}
				Kind::String => {
					if self.peek()? != b'"' {
						return Err(self.invalid_type("a string"));
					}
					let text = self.string()?;
					dst.cast::<String>().write(text.into_owned());
					Ok(())
				}
				_ => unreachable!("value() reads the composite kinds"),
			}
		}
	}

	#[inline(never)]
	unsafe fn seq(&mut self, shape: &Shape, dst: *mut u8) -> Result<()> {
		let Kind::Seq(desc) = &shape.kind else {
			unreachable!("value() passes a sequence")
		};
		if self.peek()? != b'[' {
			return Err(self.invalid_type("a sequence"));
		}
		self.open()?;
		// SAFETY: `dst` is this sequence, uninitialized, and `seq` drops it on error.
		unsafe {
			(desc.new)(dst);
			let seq = Owned {
				ptr: dst,
				drop: shape.drop,
			};
			let elem = (desc.elem)();
			let mut first = true;
			while self.next_elem(&mut first)? {
				(desc.push)(dst, &mut |slot| self.value(elem, slot))?;
			}
			seq.keep();
		}
		self.close();
		Ok(())
	}

	#[inline(never)]
	unsafe fn map(&mut self, shape: &Shape, dst: *mut u8) -> Result<()> {
		let Kind::Map(desc) = &shape.kind else {
			unreachable!("value() passes a map")
		};
		if self.peek()? != b'{' {
			return Err(self.invalid_type("a map"));
		}
		self.open()?;
		// SAFETY: `dst` is this map, uninitialized, and `map` drops it on error.
		unsafe {
			(desc.new)(dst);
			let map = Owned {
				ptr: dst,
				drop: shape.drop,
			};
			let (key, value) = ((desc.key)(), (desc.value)());
			let mut first = true;
			while let Some(name) = self.next_key(&mut first)? {
				let at = self.pos;
				(desc.insert)(
					dst,
					&mut |slot| decode_key(key, &name, slot).map_err(|e| e.or_at(at)),
					&mut |slot| self.value(value, slot),
				)?;
			}
			map.keep();
		}
		self.close();
		Ok(())
	}

	#[inline(never)]
	unsafe fn structure(&mut self, desc: &StructDesc, layout: Layout, dst: *mut u8) -> Result<()> {
		// SAFETY: the caller's contract, passed on.
		unsafe {
			match self.peek()? {
				b'{' => {
					self.open()?;
					self.members(desc, layout, dst, Members::Stream)?;
					self.close();
					Ok(())
				}
				b'[' if !desc.fields.iter().any(|f| f.flatten) => self.struct_seq(desc, layout, dst),
				_ => Err(self.invalid_type("a struct")),
			}
		}
	}

	/// Reads exactly `fields.len()` array elements into the fields' offsets from `dst`.
	unsafe fn tuple(&mut self, fields: &[Field], dst: *mut u8, expected: &'static str) -> Result<()> {
		if self.peek()? != b'[' {
			return Err(self.invalid_type(expected));
		}
		self.open()?;
		let mut partial = Partial::new(dst, fields);
		let mut first = true;
		for (i, field) in fields.iter().enumerate() {
			if !self.next_elem(&mut first)? {
				return Err(self.error(ErrorKind::InvalidLength { expected: fields.len() }));
			}
			// SAFETY: the field's offset is into `dst`, and the field is not yet initialized.
			unsafe { self.value((field.shape)(), dst.add(field.offset))? };
			partial.seen.set(i);
		}
		if self.next_elem(&mut first)? {
			return Err(self.error(ErrorKind::InvalidLength { expected: fields.len() }));
		}
		self.close();
		partial.keep();
		Ok(())
	}

	/// Reads a struct from an array, as serde's derived `visit_seq` does: its read fields in order.
	unsafe fn struct_seq(&mut self, desc: &StructDesc, layout: Layout, dst: *mut u8) -> Result<()> {
		self.open()?;
		let mut first = true;
		// SAFETY: the caller's contract.
		unsafe { self.seq_fields(desc, layout, dst, &mut first)? };
		self.close();
		Ok(())
	}

	/// Reads a struct's fields from the rest of an open array, through its `]`.
	unsafe fn seq_fields(&mut self, desc: &StructDesc, layout: Layout, dst: *mut u8, first: &mut bool) -> Result<()> {
		let mut partial = Partial::new(dst, desc.fields);
		let mut more = true;
		for (i, field) in desc.fields.iter().enumerate() {
			if !field.de {
				continue;
			}
			more = more && self.next_elem(first)?;
			if more {
				// SAFETY: the field's offset is into `dst`, and the field is not yet initialized.
				unsafe { self.value((field.shape)(), dst.add(field.offset))? };
				partial.seen.set(i);
			} else if matches!(field.default, Default::None) && desc.default.is_none() {
				let expected = desc.fields.iter().filter(|f| f.de).count();
				return Err(self.error(ErrorKind::InvalidLength { expected }));
			}
		}
		if more && self.next_elem(first)? {
			return Err(self.error(ErrorKind::Syntax("trailing elements")));
		}
		// SAFETY: `partial` tracks which fields of `dst` are initialized.
		unsafe { fill_missing(desc, layout, &mut partial, false)? };
		partial.keep();
		Ok(())
	}

	/// Reads a struct's members after its `{`, or from members set aside, then fills the rest.
	unsafe fn members(
		&mut self,
		desc: &StructDesc,
		layout: Layout,
		dst: *mut u8,
		source: Members<'_, 'a>,
	) -> Result<()> {
		let mut partial = Partial::new(dst, desc.fields);
		let flatten = desc.fields.iter().any(|f| f.flatten && f.de);
		let mut entries = match source {
			Members::Stream => {
				let mut rest = Vec::new();
				let mut first = true;
				while let Some(key) = self.next_key(&mut first)? {
					match find_field(desc, &key) {
						Some(i) => self.field(desc, i, &mut partial)?,
						None if desc.deny_unknown => return Err(self.error(ErrorKind::UnknownField(key.into_owned()))),
						None if flatten => {
							rest.push(Entry {
								key,
								pos: self.pos,
								taken: false,
							});
							self.skip()?;
						}
						None => self.skip()?,
					}
				}
				EntriesSource::Own(rest)
			}
			Members::Entries(entries) => {
				let end = self.pos;
				for entry in entries.iter_mut().filter(|entry| !entry.taken) {
					match find_field(desc, &entry.key) {
						Some(i) => {
							self.pos = entry.pos;
							entry.taken = true;
							self.field(desc, i, &mut partial)?;
						}
						None if desc.deny_unknown => {
							return Err(Error::at(
								ErrorKind::UnknownField(entry.key.clone().into_owned()),
								entry.pos,
							));
						}
						None => {}
					}
				}
				self.pos = end;
				EntriesSource::Borrowed(entries)
			}
		};
		if flatten {
			let end = self.pos;
			let entries = entries.get();
			for (i, field) in desc.fields.iter().enumerate() {
				if field.flatten && field.de {
					// SAFETY: the field's offset is into `dst`, and the field is not yet initialized.
					unsafe { self.flat((field.shape)(), dst.add(field.offset), entries)? };
					partial.seen.set(i);
				}
			}
			self.pos = end;
		}
		// SAFETY: `partial` tracks which fields of `dst` are initialized.
		unsafe { fill_missing(desc, layout, &mut partial, true)? };
		partial.keep();
		Ok(())
	}

	/// Reads field `i`'s value, at the input's position.
	fn field(&mut self, desc: &StructDesc, i: usize, partial: &mut Partial<'_>) -> Result<()> {
		let field = &desc.fields[i];
		if partial.seen.get(i) {
			return Err(self.error(ErrorKind::DuplicateField(field.name)));
		}
		// SAFETY: the field's offset is into the partial struct, and the field is not yet initialized.
		unsafe { self.value((field.shape)(), partial.base.add(field.offset))? };
		partial.seen.set(i);
		Ok(())
	}

	/// Reads a flattened field from the members its container set aside.
	unsafe fn flat(&mut self, shape: &Shape, dst: *mut u8, entries: &mut Vec<Entry<'a>>) -> Result<()> {
		// SAFETY: `dst` is the shape's type, uninitialized.
		unsafe {
			match &shape.kind {
				Kind::Struct(desc) => self.members(desc, shape.layout, dst, Members::Entries(entries)),
				Kind::Map(desc) => {
					(desc.new)(dst);
					let map = Owned {
						ptr: dst,
						drop: shape.drop,
					};
					let (key, value) = ((desc.key)(), (desc.value)());
					for entry in entries.iter().filter(|entry| !entry.taken) {
						self.pos = entry.pos;
						(desc.insert)(
							dst,
							&mut |slot| decode_key(key, &entry.key, slot).map_err(|e| e.or_at(entry.pos)),
							&mut |slot| self.value(value, slot),
						)?;
					}
					map.keep();
					Ok(())
				}
				Kind::Enum(desc) => match desc.tag {
					Tag::Internal(tag) => self.internal(desc, tag, dst, entries),
					Tag::External => {
						let found = entries
							.iter_mut()
							.find(|entry| !entry.taken && find_variant(desc, &entry.key).is_some());
						let Some(entry) = found else {
							return Err(Error::new(ErrorKind::NoVariant));
						};
						entry.taken = true;
						self.pos = entry.pos;
						let variant = &desc.variants[find_variant(desc, &entry.key).expect("found above")];
						self.content(variant, dst, false)
					}
					Tag::Untagged => unreachable!("flatten refuses untagged enums at compile time"),
				},
				_ => unreachable!("flatten refuses this shape at compile time"),
			}
		}
	}

	unsafe fn enumeration(&mut self, desc: &EnumDesc, drop: unsafe fn(*mut u8), dst: *mut u8) -> Result<()> {
		// SAFETY: `dst` is the enum, uninitialized.
		unsafe {
			match desc.tag {
				Tag::External => match self.peek()? {
					b'"' => {
						let at = self.pos;
						let name = self.string()?;
						let variant = variant_or_other(desc, &name).map_err(|e| e.or_at(at))?;
						if variant.kind != VariantKind::Unit {
							return Err(Error::at(
								ErrorKind::InvalidType {
									expected: "a variant's content",
								},
								at,
							));
						}
						(variant.build)(dst, &mut |_| Ok(()))
					}
					b'{' => {
						self.open()?;
						let mut first = true;
						let at = self.pos;
						let Some(name) = self.next_key(&mut first)? else {
							return Err(Error::at(ErrorKind::InvalidValue { expected: "a variant" }, at));
						};
						let variant = variant_or_other(desc, &name).map_err(|e| e.or_at(at))?;
						self.content(variant, dst, false)?;
						let owned = Owned { ptr: dst, drop };
						if self.next_key(&mut first)?.is_some() {
							return Err(self.error(ErrorKind::Syntax("expected `}` after a variant")));
						}
						owned.keep();
						self.close();
						Ok(())
					}
					_ => Err(self.invalid_type("an enum")),
				},
				Tag::Internal(tag) => {
					match self.peek()? {
						b'{' => {}
						b'[' => return self.internal_seq(desc, dst),
						_ => return Err(self.invalid_type("an internally tagged enum")),
					}
					self.open()?;
					let mut entries = Vec::new();
					let mut first = true;
					while let Some(key) = self.next_key(&mut first)? {
						entries.push(Entry {
							key,
							pos: self.pos,
							taken: false,
						});
						self.skip()?;
					}
					let end = self.pos;
					self.internal(desc, tag, dst, &mut entries)?;
					self.pos = end;
					self.close();
					Ok(())
				}
				Tag::Untagged => {
					let (start, depth) = (self.pos, self.depth);
					self.peek()?;
					for variant in desc.variants {
						let attempt = match variant.kind {
							VariantKind::Unit => match self.peek()? {
								b'n' => self
									.literal(b"null")
									.and_then(|()| (variant.build)(dst, &mut |_| Ok(()))),
								_ => Err(self.invalid_type("unit")),
							},
							_ => self.content(variant, dst, true),
						};
						match attempt {
							Ok(()) => return Ok(()),
							Err(_) => (self.pos, self.depth) = (start, depth),
						}
					}
					Err(self.error(ErrorKind::NoVariant))
				}
			}
		}
	}

	/// Reads an internally tagged enum's tag, a variant's name.
	fn tag<'d>(&mut self, desc: &'d EnumDesc) -> Result<&'d Variant> {
		let at = self.pos;
		if self.peek()? != b'"' {
			return Err(self.invalid_type("a variant identifier"));
		}
		let name = self.string()?;
		variant_or_other(desc, &name).map_err(|e| e.or_at(at))
	}

	/// Reads an internally tagged enum from an array, as serde does: the tag, then the
	/// variant's fields in order.
	unsafe fn internal_seq(&mut self, desc: &EnumDesc, dst: *mut u8) -> Result<()> {
		self.open()?;
		let mut first = true;
		if !self.next_elem(&mut first)? {
			return Err(self.error(ErrorKind::MissingField("tag")));
		}
		let variant = self.tag(desc)?;
		let fields = variant.fields.fields;
		// SAFETY: `build` passes the variant's field tuple, uninitialized, to the init.
		unsafe {
			match variant.kind {
				VariantKind::Unit => {
					if self.next_elem(&mut first)? {
						return Err(self.error(ErrorKind::InvalidLength { expected: 0 }));
					}
					(variant.build)(dst, &mut |_| Ok(()))?;
				}
				VariantKind::Struct => (variant.build)(dst, &mut |slot| {
					self.seq_fields(&variant.fields, Layout::new::<()>(), slot, &mut first)
				})?,
				VariantKind::Newtype => (variant.build)(dst, &mut |slot| match &(fields[0].shape)().kind {
					Kind::Struct(inner) if !inner.fields.iter().any(|f| f.flatten) => {
						self.seq_fields(inner, (fields[0].shape)().layout, slot, &mut first)
					}
					_ => Err(self.invalid_type("a struct")),
				})?,
				VariantKind::Tuple => unreachable!("tagged tuple variants are refused at compile time"),
			}
		}
		self.close();
		Ok(())
	}

	/// Reads an internally tagged enum from its object's members.
	unsafe fn internal(
		&mut self,
		desc: &EnumDesc,
		tag: &'static str,
		dst: *mut u8,
		entries: &mut Vec<Entry<'a>>,
	) -> Result<()> {
		let mut found = None;
		for (i, entry) in entries.iter().enumerate() {
			if !entry.taken && entry.key == tag {
				if found.is_some() {
					return Err(Error::at(ErrorKind::DuplicateField(tag), entry.pos));
				}
				found = Some(i);
			}
		}
		let Some(i) = found else {
			return Err(self.error(ErrorKind::MissingField(tag)));
		};
		entries[i].taken = true;
		self.pos = entries[i].pos;
		let variant = self.tag(desc)?;
		let fields = variant.fields.fields;
		// SAFETY: `build` passes the variant's field tuple, uninitialized, to the init.
		unsafe {
			match variant.kind {
				VariantKind::Unit => (variant.build)(dst, &mut |_| Ok(())),
				VariantKind::Struct => (variant.build)(dst, &mut |slot| {
					self.members(&variant.fields, Layout::new::<()>(), slot, Members::Entries(entries))
				}),
				VariantKind::Newtype => (variant.build)(dst, &mut |slot| self.flat((fields[0].shape)(), slot, entries)),
				VariantKind::Tuple => unreachable!("tagged tuple variants are refused at compile time"),
			}
		}
	}

	/// Reads a variant's content: `null`, its one field, an array, or an object.
	/// An untagged struct variant takes only an object, as serde derives no `visit_seq` for it.
	unsafe fn content(&mut self, variant: &Variant, dst: *mut u8, untagged: bool) -> Result<()> {
		let fields = variant.fields.fields;
		// SAFETY: `build` passes the variant's field tuple, uninitialized, to the init.
		unsafe {
			match variant.kind {
				VariantKind::Unit => match self.peek()? {
					b'n' => self
						.literal(b"null")
						.and_then(|()| (variant.build)(dst, &mut |_| Ok(()))),
					_ => Err(self.invalid_type("unit")),
				},
				VariantKind::Newtype => (variant.build)(dst, &mut |slot| self.value((fields[0].shape)(), slot)),
				VariantKind::Tuple => (variant.build)(dst, &mut |slot| self.tuple(fields, slot, "a tuple variant")),
				VariantKind::Struct => (variant.build)(dst, &mut |slot| match self.peek()? {
					b'{' => {
						self.open()?;
						self.members(&variant.fields, Layout::new::<()>(), slot, Members::Stream)?;
						self.close();
						Ok(())
					}
					b'[' if !untagged => self.struct_seq(&variant.fields, Layout::new::<()>(), slot),
					_ => Err(self.invalid_type("a struct variant")),
				}),
			}
		}
	}
}

/// Entries a struct set aside itself, or borrowed from its container.
enum EntriesSource<'e, 'a> {
	Own(Vec<Entry<'a>>),
	Borrowed(&'e mut Vec<Entry<'a>>),
}

impl<'a> EntriesSource<'_, 'a> {
	fn get(&mut self) -> &mut Vec<Entry<'a>> {
		match self {
			Self::Own(entries) => entries,
			Self::Borrowed(entries) => entries,
		}
	}
}

fn find_field(desc: &StructDesc, key: &str) -> Option<usize> {
	desc.fields
		.iter()
		.position(|f| f.de && !f.flatten && (f.name == key || f.aliases.contains(&key)))
}

fn find_variant(desc: &EnumDesc, name: &str) -> Option<usize> {
	desc.variants
		.iter()
		.position(|v| v.name == name || v.aliases.contains(&name))
}

fn variant_or_other<'d>(desc: &'d EnumDesc, name: &str) -> Result<&'d Variant> {
	match find_variant(desc, name) {
		Some(i) => Ok(&desc.variants[i]),
		None => desc
			.variants
			.iter()
			.find(|v| v.other)
			.ok_or_else(|| Error::new(ErrorKind::UnknownVariant(name.into()))),
	}
}

/// Gives each missing field its default: the field's own, the container's, `None` for an
/// `Option`, or a skipped field's `Default`; else fails with the first missing field.
/// `option_none` is false for a struct read from an array, where serde gives `Option` no pass.
unsafe fn fill_missing(desc: &StructDesc, layout: Layout, partial: &mut Partial<'_>, option_none: bool) -> Result<()> {
	let mut container: Option<Temp> = None;
	for (i, field) in desc.fields.iter().enumerate() {
		if partial.seen.get(i) {
			continue;
		}
		// SAFETY: the field's offset is into the partial struct, and the field is not yet initialized.
		let dst = unsafe { partial.base.add(field.offset) };
		match (&field.default, desc.default) {
			// SAFETY: the default fn writes a value of the field's type.
			(Default::Field(default), _) => unsafe { default(dst) },
			(_, Some(default)) => {
				let temp = container.get_or_insert_with(|| Temp::new(layout, default, desc.fields));
				// SAFETY: the temporary holds an initialized container, whose field moves here once.
				unsafe { temp.take(i, dst) };
			}
			// SAFETY: the default fn writes a value of the field's type.
			(Default::Skipped(default), None) => unsafe { default(dst) },
			(Default::None, None) => match &(field.shape)().kind {
				// SAFETY: `none` writes an `Option`'s `None`.
				Kind::Option(option) if option_none => unsafe { (option.none)(dst) },
				_ => return Err(Error::new(ErrorKind::MissingField(field.name))),
			},
		}
		partial.seen.set(i);
	}
	Ok(())
}

/// A container's `Default`, from which missing fields move out; the rest drop with it.
struct Temp {
	ptr: *mut u8,
	layout: Layout,
	fields: &'static [Field],
	/// The fields still in the container, which drop with it.
	owned: Seen,
}

impl Temp {
	fn new(layout: Layout, default: unsafe fn(*mut u8), fields: &'static [Field]) -> Self {
		let ptr = match layout.size() {
			0 => layout.align() as *mut u8,
			// SAFETY: the layout has a nonzero size.
			_ => unsafe { alloc::alloc::alloc(layout) },
		};
		if ptr.is_null() {
			alloc::alloc::handle_alloc_error(layout);
		}
		// Owning no field until `default` returns, so a panic in it frees only the allocation.
		let mut temp = Self {
			ptr,
			layout,
			fields,
			owned: Seen::new(fields.len()),
		};
		// SAFETY: the allocation fits the container, which `default` writes.
		unsafe { default(ptr) };
		for i in 0..fields.len() {
			temp.owned.set(i);
		}
		temp
	}

	/// Moves field `i` to `dst`.
	unsafe fn take(&mut self, i: usize, dst: *mut u8) {
		let field = &self.fields[i];
		let size = (field.shape)().layout.size();
		// SAFETY: field `i` of the initialized container is moved out once, into the caller's slot.
		unsafe { core::ptr::copy_nonoverlapping(self.ptr.add(field.offset), dst, size) };
		self.owned.clear(i);
	}
}

impl Drop for Temp {
	fn drop(&mut self) {
		for (i, field) in self.fields.iter().enumerate() {
			if self.owned.get(i) {
				// SAFETY: the container is initialized, and this field was not moved out.
				unsafe { ((field.shape)().drop)(self.ptr.add(field.offset)) };
			}
		}
		if self.layout.size() != 0 {
			// SAFETY: allocated in `new` with this layout.
			unsafe { alloc::alloc::dealloc(self.ptr, self.layout) };
		}
	}
}

/// Which fields are set: a word inline for up to 64, as nearly every struct has.
enum Seen {
	Inline(u64),
	Heap(Vec<bool>),
}

impl Seen {
	fn new(len: usize) -> Self {
		match len <= 64 {
			true => Self::Inline(0),
			false => Self::Heap(vec![false; len]),
		}
	}

	fn get(&self, i: usize) -> bool {
		match self {
			Self::Inline(bits) => bits >> i & 1 == 1,
			Self::Heap(bits) => bits[i],
		}
	}

	fn set(&mut self, i: usize) {
		match self {
			Self::Inline(bits) => *bits |= 1 << i,
			Self::Heap(bits) => bits[i] = true,
		}
	}

	fn clear(&mut self, i: usize) {
		match self {
			Self::Inline(bits) => *bits &= !(1 << i),
			Self::Heap(bits) => bits[i] = false,
		}
	}
}

/// A struct or tuple being filled, which drops the fields it holds unless kept.
struct Partial<'f> {
	base: *mut u8,
	fields: &'f [Field],
	seen: Seen,
}

impl<'f> Partial<'f> {
	fn new(base: *mut u8, fields: &'f [Field]) -> Self {
		Self {
			base,
			fields,
			seen: Seen::new(fields.len()),
		}
	}

	fn keep(mut self) {
		self.seen = Seen::Inline(0);
	}
}

impl Drop for Partial<'_> {
	fn drop(&mut self) {
		for (i, field) in self.fields.iter().enumerate() {
			if self.seen.get(i) {
				// SAFETY: the field was initialized, and the struct around it is being abandoned.
				unsafe { ((field.shape)().drop)(self.base.add(field.offset)) };
			}
		}
	}
}

/// A value being filled, which drops unless kept.
struct Owned {
	ptr: *mut u8,
	drop: unsafe fn(*mut u8),
}

impl Owned {
	fn keep(self) {
		core::mem::forget(self);
	}
}

impl Drop for Owned {
	fn drop(&mut self) {
		// SAFETY: the value is initialized, and is being abandoned.
		unsafe { (self.drop)(self.ptr) };
	}
}

fn int_name(int: Int) -> &'static str {
	match int {
		Int::U8 => "u8",
		Int::U16 => "u16",
		Int::U32 => "u32",
		Int::U64 => "u64",
		Int::Usize => "usize",
		Int::I8 => "i8",
		Int::I16 => "i16",
		Int::I32 => "i32",
		Int::I64 => "i64",
		Int::Isize => "isize",
	}
}

/// Writes the number as the integer type, if it is an integer in range.
unsafe fn write_int(int: Int, num: Num, dst: *mut u8) -> core::result::Result<(), ErrorKind> {
	let name = int_name(int);
	let value: i128 = match num {
		Num::U(v) => v.into(),
		Num::I(v) => v.into(),
		Num::F(_) => return Err(ErrorKind::InvalidType { expected: name }),
	};
	let range = || ErrorKind::InvalidValue { expected: name };
	// SAFETY: `dst` is an integer of this width.
	unsafe {
		match int {
			Int::U8 => dst.cast::<u8>().write(value.try_into().map_err(|_| range())?),
			Int::U16 => dst.cast::<u16>().write(value.try_into().map_err(|_| range())?),
			Int::U32 => dst.cast::<u32>().write(value.try_into().map_err(|_| range())?),
			Int::U64 => dst.cast::<u64>().write(value.try_into().map_err(|_| range())?),
			Int::Usize => dst.cast::<usize>().write(value.try_into().map_err(|_| range())?),
			Int::I8 => dst.cast::<i8>().write(value.try_into().map_err(|_| range())?),
			Int::I16 => dst.cast::<i16>().write(value.try_into().map_err(|_| range())?),
			Int::I32 => dst.cast::<i32>().write(value.try_into().map_err(|_| range())?),
			Int::I64 => dst.cast::<i64>().write(value.try_into().map_err(|_| range())?),
			Int::Isize => dst.cast::<isize>().write(value.try_into().map_err(|_| range())?),
		}
	}
	Ok(())
}

/// Reads a map key from its string: the string itself, or an integer in JSON's grammar.
unsafe fn decode_key(shape: &Shape, key: &str, dst: *mut u8) -> Result<()> {
	// SAFETY: `dst` is a key of the shape's type, uninitialized.
	unsafe {
		match &shape.kind {
			Kind::String => {
				dst.cast::<String>().write(key.into());
				Ok(())
			}
			Kind::Int(int) => {
				let mut de = De {
					src: key.as_bytes(),
					pos: 0,
					depth: DEPTH,
				};
				let num = match key.as_bytes().first() {
					Some(b'-' | b'0'..=b'9') => de.number(false)?,
					_ => return Err(Error::new(ErrorKind::Syntax("expected a numeric key"))),
				};
				if de.pos != key.len() {
					return Err(Error::new(ErrorKind::Syntax("expected a numeric key")));
				}
				write_int(*int, num, dst).map_err(Error::new)
			}
			_ => unreachable!("MapKey admits only strings and integers"),
		}
	}
}
