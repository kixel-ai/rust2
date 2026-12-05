//! Where an item is in its source, as the API holds it: a handle on its file and offsets,
//! which api.json writes out and a later session loads that file for.

use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A span's file, relative to the root at its index if it is in one, with `/` between
/// its components whatever the host, else absolute; its offsets; and the file's length,
/// which tells a file changed since, or checked out with other line endings.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Location {
	pub root: Option<usize>,
	pub file: PathBuf,
	pub lo: u32,
	pub hi: u32,
	pub len: u32,
}

/// Where an item is, or nowhere: a handle, cheap to copy, as the compiler's own spans are.
/// Spans read from a file are equal where their locations are; one the extractor made
/// from the compiler's span equals only another made from that span, so it reports that
/// span as the compiler would, with its expansion.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SourceSpan(u32);

/// Every span's location, by its handle, the first none, for [`SourceSpan::DUMMY`].
struct Table {
	locations: Vec<Option<Location>>,
	interned: HashMap<Location, u32>,
}

static TABLE: LazyLock<Mutex<Table>> = LazyLock::new(|| {
	Mutex::new(Table {
		locations: vec![None],
		interned: HashMap::new(),
	})
});

fn table() -> std::sync::MutexGuard<'static, Table> {
	// A panic holding the lock leaves the table whole: each change is one push or insert.
	TABLE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl SourceSpan {
	/// No place, as a staged span whose file is not on this host as it was is.
	pub const DUMMY: Self = Self(0);

	/// The span at `location`, equal to every other at it.
	pub fn at(location: Location) -> Self {
		let mut table = table();
		if let Some(&at) = table.interned.get(&location) {
			return Self(at);
		}
		let at = Self::push(&mut table, Some(location.clone()));
		table.interned.insert(location, at.0);
		at
	}

	/// A span equal to no other, at `location` if it has one: for one compiler span, which
	/// may share its location with another, as two expansions of a macro do.
	pub fn fresh(location: Option<Location>) -> Self {
		Self::push(&mut table(), location)
	}

	fn push(table: &mut Table, location: Option<Location>) -> Self {
		let at = u32::try_from(table.locations.len()).expect("fewer than 2^32 spans");
		table.locations.push(location);
		Self(at)
	}

	/// Where it is, if it is in a file api.json can name.
	pub fn location(self) -> Option<Location> {
		table().locations[self.0 as usize].clone()
	}

	/// Whether it is no place at all.
	pub fn is_dummy(self) -> bool {
		self == Self::DUMMY
	}
}

impl std::fmt::Debug for SourceSpan {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self.location() {
			Some(at) => write!(f, "{}:{}..{}", at.file.display(), at.lo, at.hi),
			None if self.is_dummy() => f.write_str("DUMMY"),
			None => write!(f, "#{}", self.0),
		}
	}
}

thread_local! {
	/// Whether spans are written as none, for a key that an edit moving them keeps.
	static BLANK: Cell<bool> = const { Cell::new(false) };
}

/// Run `f` with every span written as none, as a dummy span is.
pub fn blank<R>(f: impl FnOnce() -> R) -> R {
	let previous = BLANK.replace(true);
	let result = f();
	BLANK.set(previous);
	result
}

impl Serialize for SourceSpan {
	fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
		match BLANK.get() {
			true => None::<Location>.serialize(s),
			false => self.location().serialize(s),
		}
	}
}

impl<'de> Deserialize<'de> for SourceSpan {
	fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
		Ok(Option::<Location>::deserialize(d)?.map_or(Self::DUMMY, Self::at))
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn location(lo: u32) -> Location {
		Location {
			root: Some(0),
			file: "src/lib.rs".into(),
			lo,
			hi: lo + 1,
			len: 10,
		}
	}

	/// A read span equals another at its location, a fresh one only itself, and each writes
	/// its location, as api.json has always spelled it.
	#[test]
	fn spans_compare_and_round_trip() {
		assert_eq!(SourceSpan::at(location(1)), SourceSpan::at(location(1)));
		assert_ne!(SourceSpan::at(location(1)), SourceSpan::at(location(2)));
		let fresh = SourceSpan::fresh(Some(location(1)));
		assert_ne!(fresh, SourceSpan::at(location(1)));
		assert!(!SourceSpan::fresh(None).is_dummy() && SourceSpan::DUMMY.is_dummy());

		let json = serde_json::to_string(&fresh).unwrap();
		assert_eq!(json, r#"{"root":0,"file":"src/lib.rs","lo":1,"hi":2,"len":10}"#);
		assert_eq!(
			serde_json::from_str::<SourceSpan>(&json).unwrap(),
			SourceSpan::at(location(1))
		);
		assert_eq!(serde_json::to_string(&SourceSpan::fresh(None)).unwrap(), "null");
		assert_eq!(blank(|| serde_json::to_string(&fresh).unwrap()), "null");
		assert!(serde_json::from_str::<SourceSpan>("null").unwrap().is_dummy());
	}
}
