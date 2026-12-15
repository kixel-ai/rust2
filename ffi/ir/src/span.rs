//! Where an item is in its source, as the API holds it: a handle on its file and offsets,
//! which api.json writes out and a later session loads that file for.

use std::cell::{Cell, RefCell};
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

/// The compiler sends its handles directly. The generator allocates a local handle per
/// foreign ID so even sparse IDs are safe to debug and never index a foreign table.
pub enum Session {
	Compiler,
	Generator {
		local: HashMap<u32, SourceSpan>,
		remote: HashMap<SourceSpan, u32>,
	},
}
impl Session {
	/// A new generator's empty correspondence.
	pub fn generator() -> Self {
		Self::Generator {
			local: HashMap::new(),
			remote: HashMap::new(),
		}
	}
}

thread_local! {
	static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
	static BLANK: Cell<bool> = const { Cell::new(false) };
}

/// Run the private request/reply codec in one session, restoring disk serde on unwind.
pub fn session<R>(side: Session, f: impl FnOnce() -> R) -> R {
	struct Restore(Option<Session>);
	impl Drop for Restore {
		fn drop(&mut self) {
			SESSION.replace(self.0.take());
		}
	}
	let _restore = Restore(SESSION.replace(Some(side)));
	f()
}

/// Run `f` with every span written as none, even in the generator's session.
pub fn blank<R>(f: impl FnOnce() -> R) -> R {
	struct Restore(bool);
	impl Drop for Restore {
		fn drop(&mut self) {
			BLANK.set(self.0);
		}
	}
	let _restore = Restore(BLANK.replace(true));
	f()
}

impl SourceSpan {
	/// The handle the compiler sent, for census locations.
	pub fn session_id(self) -> u32 {
		SESSION.with_borrow(|side| match side {
			Some(Session::Generator { remote, .. }) if !self.is_dummy() => remote[&self],
			_ => self.0,
		})
	}
}

impl Serialize for SourceSpan {
	fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
		if BLANK.get() {
			None::<Location>.serialize(s)
		} else if SESSION.with_borrow(Option::is_some) {
			self.session_id().serialize(s)
		} else {
			self.location().serialize(s)
		}
	}
}

impl<'de> Deserialize<'de> for SourceSpan {
	fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
		if SESSION.with_borrow(Option::is_none) {
			return Ok(Option::<Location>::deserialize(d)?.map_or(Self::DUMMY, Self::at));
		}
		let id = u32::deserialize(d)?;
		if id == 0 {
			return Ok(Self::DUMMY);
		}
		SESSION.with_borrow_mut(|side| match side {
			Some(Session::Generator { local, remote }) => Ok(*local.entry(id).or_insert_with(|| {
				let span = Self::fresh(None);
				remote.insert(span, id);
				span
			})),
			// The extractor additionally checks membership in its live rustc span map.
			_ if (id as usize) < table().locations.len() => Ok(Self(id)),
			_ => Err(serde::de::Error::custom(format!("unknown session span {id}"))),
		})
	}
}

#[cfg(test)]
mod test;
