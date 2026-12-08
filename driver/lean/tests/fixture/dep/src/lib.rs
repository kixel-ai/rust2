//! A dependency of the fixture, which rust2-lean translates from its MIR as it does the
//! fixture's own code.

use std::time::Duration;

/// A trait whose only requirement is `Ord`, so a bound by it orders as `Ord` does.
pub trait Ordered: Ord {}

impl<T: Ord> Ordered for T {}

/// A trait sharing `core::ops::Sub`'s names, which no `std` model may take for it.
pub trait Sub {
	fn sub(self, other: Self) -> std::time::Duration;
}

impl Sub for kio::clock::instant::Instant {
	fn sub(self, other: Self) -> std::time::Duration {
		std::time::Duration::from_nanos(self.0.wrapping_sub(other.0))
	}
}

/// A clock reading in nanoseconds, written as kio writes its `Instant`: a private constant
/// its public methods reach, `?` on a conversion's `Result::ok`, and a constructor and
/// `Duration::from_nanos` passed as functions.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Ticks(u64);

impl Ticks {
	pub(crate) const MAX: Self = Self(u64::MAX);

	/// The reading of the crate below this one.
	pub fn of(i: kio::clock::instant::Instant) -> Self {
		Self(i.0)
	}

	pub fn get(self) -> u64 {
		self.0
	}

	/// `None` past the clock's range.
	pub fn checked_add(self, d: Duration) -> Option<Self> {
		let nanos = u64::try_from(d.as_nanos()).ok()?;
		self.0.checked_add(nanos).map(Self)
	}

	pub fn saturating_add(self, d: Duration) -> Self {
		self.checked_add(d).unwrap_or(Self::MAX)
	}

	/// Zero if `earlier` is later.
	pub fn since(self, earlier: Self) -> Duration {
		self.0.checked_sub(earlier.0).map(Duration::from_nanos).unwrap_or_default()
	}
}

/// The larger of two, generically, which the fixture instantiates with its own types.
pub fn larger<T: Ord + Copy>(a: T, b: T) -> T {
	if a < b { b } else { a }
}

/// Items without a body beside one with, which a `--start-from` over the module reaches.
pub mod bodiless {
	pub trait Named {
		fn name(&self) -> u8;
	}

	unsafe extern "C" {
		pub safe fn abs(x: i32) -> i32;
	}

	pub fn one() -> u8 {
		1
	}
}

/// A string held as moq-net's `Path` holds one: inline bytes it reads back through
/// `from_utf8_unchecked`, a static literal, or a shared suffix, compared and ordered by its
/// string whichever way it is held, which a type deriving the traits over it inherits.
pub mod short {
	use std::borrow::Borrow;
	use std::cmp::Ordering;
	use std::sync::Arc;

	const CAP: usize = 6;

	#[derive(Clone)]
	pub struct Short(Repr);

	#[derive(Clone)]
	enum Repr {
		Inline { len: u8, buf: [u8; CAP] },
		Static(&'static str),
		Shared { start: u16, buf: Arc<str> },
	}

	impl Short {
		/// Inline when it fits, else shared.
		pub fn new(s: &str) -> Self {
			if s.len() <= CAP {
				let mut buf = [0; CAP];
				buf[..s.len()].copy_from_slice(s.as_bytes());
				Short(Repr::Inline { len: s.len() as u8, buf })
			} else {
				Short(Repr::Shared { start: 0, buf: s.into() })
			}
		}

		pub fn from_static(s: &'static str) -> Self {
			Short(Repr::Static(s))
		}

		/// `a/b`, built in place when it fits.
		pub fn join(a: &str, b: &str) -> Self {
			let len = a.len() + 1 + b.len();
			if len <= CAP {
				let mut buf = [0; CAP];
				buf[..a.len()].copy_from_slice(a.as_bytes());
				buf[a.len()] = b'/';
				buf[a.len() + 1..len].copy_from_slice(b.as_bytes());
				Short(Repr::Inline { len: len as u8, buf })
			} else {
				Short::new(&format!("{a}/{b}"))
			}
		}

		/// The same string held shared, a suffix of a longer buffer.
		pub fn shared(&self) -> Self {
			let padded = format!("/{}", self.as_str());
			Short(Repr::Shared { start: 1, buf: padded.as_str().into() })
		}

		pub fn as_str(&self) -> &str {
			match &self.0 {
				// SAFETY: `new` and `join` fill `buf[..len]` only from whole `str`s and ASCII.
				Repr::Inline { len, buf } => unsafe { std::str::from_utf8_unchecked(&buf[..*len as usize]) },
				Repr::Static(s) => s,
				Repr::Shared { start, buf } => &buf[*start as usize..],
			}
		}
	}

	impl PartialEq for Short {
		fn eq(&self, other: &Self) -> bool {
			self.as_str() == other.as_str()
		}
	}

	impl Eq for Short {}

	impl PartialOrd for Short {
		fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
			Some(self.cmp(other))
		}
	}

	impl Ord for Short {
		fn cmp(&self, other: &Self) -> Ordering {
			self.as_str().cmp(other.as_str())
		}
	}

	impl Borrow<str> for Short {
		fn borrow(&self) -> &str {
			self.as_str()
		}
	}

	/// A struct deriving its comparisons over a `Short`, which compare by its string.
	#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
	pub struct Named {
		pub name: Short,
		pub n: u8,
	}

	/// An enum deriving them, as moq-net's `Role` does.
	#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
	pub enum Tag {
		Bare,
		Of(Vec<Short>),
	}
}
