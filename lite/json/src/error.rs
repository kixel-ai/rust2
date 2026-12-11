use alloc::string::String;
use core::fmt;

/// Why reading JSON failed, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
	kind: ErrorKind,
	/// The byte offset into the input, where known.
	offset: Option<usize>,
}

/// What went wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
	/// The input ended inside a value.
	Eof,
	/// The input is not JSON, as the message says.
	Syntax(&'static str),
	/// A number does not fit an `f64`.
	NumberOutOfRange,
	/// Non-whitespace follows the value.
	TrailingCharacters,
	/// Arrays and objects nest deeper than 128 levels.
	RecursionLimit,
	/// The value is of the wrong JSON type for the Rust type named.
	InvalidType { expected: &'static str },
	/// The value is the right JSON type but out of the Rust type's range.
	InvalidValue { expected: &'static str },
	/// An array has the wrong number of elements.
	InvalidLength { expected: usize },
	/// A key names no field of a struct that denies unknown fields.
	UnknownField(String),
	/// A required field is absent.
	MissingField(&'static str),
	/// A field appears twice.
	DuplicateField(&'static str),
	/// A name matches no variant.
	UnknownVariant(String),
	/// No variant of an untagged enum, or of a flattened externally tagged one, accepts the value.
	NoVariant,
	/// A conversion or adapter refused the value.
	Custom(String),
}

impl Error {
	pub(crate) fn new(kind: ErrorKind) -> Self {
		Self { kind, offset: None }
	}

	pub(crate) fn at(kind: ErrorKind, offset: usize) -> Self {
		Self {
			kind,
			offset: Some(offset),
		}
	}

	/// An error carrying a conversion's message.
	pub fn custom(message: impl fmt::Display) -> Self {
		Self::new(ErrorKind::Custom(alloc::format!("{message}")))
	}

	/// What went wrong.
	pub fn kind(&self) -> &ErrorKind {
		&self.kind
	}

	/// The byte offset into the input where it went wrong, where known.
	pub fn offset(&self) -> Option<usize> {
		self.offset
	}

	pub(crate) fn or_at(mut self, offset: usize) -> Self {
		self.offset.get_or_insert(offset);
		self
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match &self.kind {
			ErrorKind::Eof => f.write_str("EOF while parsing a value")?,
			ErrorKind::Syntax(message) => f.write_str(message)?,
			ErrorKind::NumberOutOfRange => f.write_str("number out of range")?,
			ErrorKind::TrailingCharacters => f.write_str("trailing characters")?,
			ErrorKind::RecursionLimit => f.write_str("recursion limit exceeded")?,
			ErrorKind::InvalidType { expected } => write!(f, "invalid type, expected {expected}")?,
			ErrorKind::InvalidValue { expected } => write!(f, "invalid value, expected {expected}")?,
			ErrorKind::InvalidLength { expected } => write!(f, "invalid length, expected {expected} elements")?,
			ErrorKind::UnknownField(name) => write!(f, "unknown field `{name}`")?,
			ErrorKind::MissingField(name) => write!(f, "missing field `{name}`")?,
			ErrorKind::DuplicateField(name) => write!(f, "duplicate field `{name}`")?,
			ErrorKind::UnknownVariant(name) => write!(f, "unknown variant `{name}`")?,
			ErrorKind::NoVariant => f.write_str("data did not match any variant")?,
			ErrorKind::Custom(message) => f.write_str(message)?,
		}
		if let Some(offset) = self.offset {
			write!(f, " at byte {offset}")?;
		}
		Ok(())
	}
}

impl core::error::Error for Error {}
