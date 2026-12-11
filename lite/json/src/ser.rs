//! The one serializer: writes any shape's value as compact JSON, as `serde_json::to_string` does.

use alloc::string::String;
use alloc::vec::Vec;

use crate::shape::{EnumDesc, Field, Int, Kind, Shape, StructDesc, Tag, Variant, VariantKind};

pub(crate) struct Ser {
	pub(crate) out: Vec<u8>,
}

/// Writes object members, a comma before each but the first.
struct Members {
	first: bool,
}

impl Members {
	fn key(&mut self, ser: &mut Ser, key: &str) {
		if !core::mem::take(&mut self.first) {
			ser.out.push(b',');
		}
		ser.string(key);
		ser.out.push(b':');
	}
}

impl Ser {
	/// # Safety
	/// `ptr` points at an initialized value `shape` describes.
	pub(crate) unsafe fn value(&mut self, shape: &Shape, ptr: *const u8) {
		// SAFETY (every read below): the caller's pointer is a value of the shape's type, whose
		// tables name its parts' types and offsets.
		unsafe {
			match &shape.kind {
				Kind::Unit | Kind::Ignored => self.out.extend_from_slice(b"null"),
				Kind::Bool => self
					.out
					.extend_from_slice(if *ptr.cast::<bool>() { b"true" } else { b"false" }),
				Kind::Int(int) => self.int(*int, ptr),
				Kind::F32 => self.float(*ptr.cast::<f32>()),
				Kind::F64 => self.float(*ptr.cast::<f64>()),
				Kind::Char => {
					let mut buf = [0; 4];
					self.string((*ptr.cast::<char>()).encode_utf8(&mut buf));
				}
				Kind::String => self.string(&*ptr.cast::<String>()),
				Kind::Option(desc) => {
					let inner = (desc.get)(ptr);
					if inner.is_null() {
						self.out.extend_from_slice(b"null");
					} else {
						self.value((desc.inner)(), inner);
					}
				}
				Kind::Seq(desc) => {
					let elem = (desc.elem)();
					self.out.push(b'[');
					let mut first = true;
					(desc.each)(ptr, &mut |item| {
						if !core::mem::take(&mut first) {
							self.out.push(b',');
						}
						self.value(elem, item);
					});
					self.out.push(b']');
				}
				Kind::Map(desc) => {
					self.out.push(b'{');
					self.map_members(desc, ptr, &mut Members { first: true });
					self.out.push(b'}');
				}
				Kind::Tuple(fields) => {
					self.out.push(b'[');
					for (i, field) in fields.iter().enumerate() {
						if i > 0 {
							self.out.push(b',');
						}
						self.value((field.shape)(), ptr.add(field.offset));
					}
					self.out.push(b']');
				}
				Kind::Struct(desc) => {
					self.out.push(b'{');
					self.struct_members(desc, ptr, &mut Members { first: true });
					self.out.push(b'}');
				}
				Kind::Enum(desc) => self.enumeration(desc, ptr),
				Kind::Wrap(desc) => {
					let inner = (desc.ser)();
					(desc.encode)(ptr, &mut |value| self.value(inner, value));
				}
			}
		}
	}

	unsafe fn int(&mut self, int: Int, ptr: *const u8) {
		// SAFETY: the caller's pointer is an integer of this width.
		let (negative, magnitude) = unsafe {
			match int {
				Int::U8 => (false, u64::from(*ptr.cast::<u8>())),
				Int::U16 => (false, u64::from(*ptr.cast::<u16>())),
				Int::U32 => (false, u64::from(*ptr.cast::<u32>())),
				Int::U64 => (false, *ptr.cast::<u64>()),
				Int::Usize => (false, *ptr.cast::<usize>() as u64),
				Int::I8 => signed(i64::from(*ptr.cast::<i8>())),
				Int::I16 => signed(i64::from(*ptr.cast::<i16>())),
				Int::I32 => signed(i64::from(*ptr.cast::<i32>())),
				Int::I64 => signed(*ptr.cast::<i64>()),
				Int::Isize => signed(*ptr.cast::<isize>() as i64),
			}
		};
		if negative {
			self.out.push(b'-');
		}
		let mut buf = [0; 20];
		let mut at = buf.len();
		let mut rest = magnitude;
		loop {
			at -= 1;
			buf[at] = b'0' + (rest % 10) as u8;
			rest /= 10;
			if rest == 0 {
				break;
			}
		}
		self.out.extend_from_slice(&buf[at..]);
	}

	/// Writes a float as serde_json does, with zmij's shortest round-tripping digits, and a
	/// non-finite one as `null`.
	fn float<F: zmij::Float + Copy>(&mut self, value: F) {
		let mut buffer = zmij::Buffer::new();
		let text = buffer.format(value);
		match text.as_bytes().last() {
			Some(b'0'..=b'9') => self.out.extend_from_slice(text.as_bytes()),
			_ => self.out.extend_from_slice(b"null"),
		}
	}

	pub(crate) fn string(&mut self, value: &str) {
		const HEX: &[u8; 16] = b"0123456789abcdef";
		self.out.push(b'"');
		let bytes = value.as_bytes();
		let mut start = 0;
		for (i, &byte) in bytes.iter().enumerate() {
			let escape: &[u8] = match byte {
				b'"' => b"\\\"",
				b'\\' => b"\\\\",
				b'\n' => b"\\n",
				b'\r' => b"\\r",
				b'\t' => b"\\t",
				0x08 => b"\\b",
				0x0c => b"\\f",
				0..0x20 => &[
					b'\\',
					b'u',
					b'0',
					b'0',
					HEX[usize::from(byte >> 4)],
					HEX[usize::from(byte & 15)],
				],
				_ => continue,
			};
			self.out.extend_from_slice(&bytes[start..i]);
			self.out.extend_from_slice(escape);
			start = i + 1;
		}
		self.out.extend_from_slice(&bytes[start..]);
		self.out.push(b'"');
	}

	/// Writes a map key: a string as itself, an integer quoted.
	unsafe fn key(&mut self, shape: &Shape, ptr: *const u8) {
		// SAFETY: the caller's pointer is a key of the shape's type.
		unsafe {
			match &shape.kind {
				Kind::String => self.string(&*ptr.cast::<String>()),
				Kind::Int(int) => {
					self.out.push(b'"');
					self.int(*int, ptr);
					self.out.push(b'"');
				}
				_ => unreachable!("MapKey admits only strings and integers"),
			}
		}
	}

	unsafe fn map_members(&mut self, desc: &crate::shape::MapDesc, ptr: *const u8, members: &mut Members) {
		let (key, value) = ((desc.key)(), (desc.value)());
		// SAFETY: the caller's pointer is this map, which yields its keys and values.
		unsafe {
			(desc.each)(ptr, &mut |k, v| {
				if !core::mem::take(&mut members.first) {
					self.out.push(b',');
				}
				self.key(key, k);
				self.out.push(b':');
				self.value(value, v);
			});
		}
	}

	unsafe fn struct_members(&mut self, desc: &StructDesc, ptr: *const u8, members: &mut Members) {
		for field in desc.fields {
			// SAFETY: the field's offset is into the caller's struct.
			unsafe { self.field(field, ptr.add(field.offset), members) };
		}
	}

	unsafe fn field(&mut self, field: &Field, ptr: *const u8, members: &mut Members) {
		// SAFETY: the caller's pointer is this field's value.
		unsafe {
			if !field.ser || field.skip_if.is_some_and(|skip| skip(ptr)) {
				return;
			}
			if field.flatten {
				self.inline((field.shape)(), ptr, members);
			} else {
				members.key(self, field.name);
				self.value((field.shape)(), ptr);
			}
		}
	}

	/// Writes a flattened value's members into the enclosing object.
	unsafe fn inline(&mut self, shape: &Shape, ptr: *const u8, members: &mut Members) {
		// SAFETY: the caller's pointer is a value of the shape's type.
		unsafe {
			match &shape.kind {
				Kind::Struct(desc) => self.struct_members(desc, ptr, members),
				Kind::Map(desc) => self.map_members(desc, ptr, members),
				Kind::Enum(desc) => {
					let variant = &desc.variants[(desc.index)(ptr)];
					match desc.tag {
						Tag::Internal(tag) => {
							members.key(self, tag);
							self.string(variant.name);
							self.variant_members(variant, ptr, members);
						}
						Tag::External => {
							members.key(self, variant.name);
							self.variant_content(variant, ptr);
						}
						Tag::Untagged => unreachable!("flatten refuses untagged enums at compile time"),
					}
				}
				_ => unreachable!("flatten refuses this shape at compile time"),
			}
		}
	}

	unsafe fn enumeration(&mut self, desc: &EnumDesc, ptr: *const u8) {
		// SAFETY: the caller's pointer is this enum.
		unsafe {
			let variant = &desc.variants[(desc.index)(ptr)];
			match desc.tag {
				Tag::External => match variant.kind {
					VariantKind::Unit => self.string(variant.name),
					_ => {
						self.out.push(b'{');
						self.string(variant.name);
						self.out.push(b':');
						self.variant_content(variant, ptr);
						self.out.push(b'}');
					}
				},
				Tag::Internal(tag) => {
					self.out.push(b'{');
					let mut members = Members { first: true };
					members.key(self, tag);
					self.string(variant.name);
					self.variant_members(variant, ptr, &mut members);
					self.out.push(b'}');
				}
				Tag::Untagged => match variant.kind {
					VariantKind::Unit => self.out.extend_from_slice(b"null"),
					_ => self.variant_content(variant, ptr),
				},
			}
		}
	}

	/// Writes a variant's content: `null`, its one field, an array, or an object.
	unsafe fn variant_content(&mut self, variant: &Variant, ptr: *const u8) {
		let fields = variant.fields.fields;
		// SAFETY: the caller's pointer is the enum holding this variant, which `project` reads.
		unsafe {
			match variant.kind {
				VariantKind::Unit => self.out.extend_from_slice(b"null"),
				VariantKind::Newtype => (variant.project)(ptr, &mut |value| self.value((fields[0].shape)(), value)),
				VariantKind::Tuple => {
					self.out.push(b'[');
					let mut i = 0;
					(variant.project)(ptr, &mut |value| {
						if i > 0 {
							self.out.push(b',');
						}
						self.value((fields[i].shape)(), value);
						i += 1;
					});
					self.out.push(b']');
				}
				VariantKind::Struct => {
					self.out.push(b'{');
					self.variant_members(variant, ptr, &mut Members { first: true });
					self.out.push(b'}');
				}
			}
		}
	}

	/// Writes an internally tagged or flattened variant's fields as members.
	unsafe fn variant_members(&mut self, variant: &Variant, ptr: *const u8, members: &mut Members) {
		let fields = variant.fields.fields;
		// SAFETY: the caller's pointer is the enum holding this variant, which `project` reads.
		unsafe {
			match variant.kind {
				VariantKind::Unit => {}
				VariantKind::Newtype => {
					(variant.project)(ptr, &mut |value| self.inline((fields[0].shape)(), value, members))
				}
				VariantKind::Struct => {
					let mut i = 0;
					(variant.project)(ptr, &mut |value| {
						self.field(&fields[i], value, members);
						i += 1;
					});
				}
				VariantKind::Tuple => unreachable!("tagged tuple variants are refused at compile time"),
			}
		}
	}
}

fn signed(value: i64) -> (bool, u64) {
	(value < 0, value.unsigned_abs())
}
