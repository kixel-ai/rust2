//! A second small API, which the tests export beside the api fixture's to check that two
//! exports in one program share rust2-std's types.

/// `bytes`, reversed.
pub fn reversed(mut bytes: Vec<u8>) -> Vec<u8> {
	bytes.reverse();
	bytes
}

/// `duration` doubled.
pub fn doubled(duration: std::time::Duration) -> std::time::Duration {
	duration * 2
}

/// Accept both kinds of permanent borrow from a second export.
pub fn intern(text: &'static str, bytes: &'static [u8]) -> bool {
	text.as_bytes() == bytes
}

/// How a [`Release`] opens.
#[derive(Clone, Copy)]
pub enum Format {
	/// The first.
	Hang,
	/// The second.
	Msf,
}

/// Why a [`Release`] did not open.
#[derive(Debug)]
pub struct Late(String);

impl std::fmt::Display for Late {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_str(&self.0)
	}
}

impl std::error::Error for Late {}

/// What a [`Release`] opens from.
pub struct Source(String);

impl Source {
	/// A source named `name`.
	pub fn new(name: String) -> Self {
		Self(name)
	}
}

/// An object only an async constructor makes, from a handle, an enum and a duration: the call
/// whose Swift crashes an optimizing compiler where its status check throws a typed error.
pub struct Release(String);

impl Release {
	/// Open `source`, failing for a delay over a second.
	pub async fn open(source: Source, format: Format, delay: std::time::Duration) -> Result<Release, Late> {
		if delay > std::time::Duration::from_secs(1) {
			return Err(Late(source.0));
		}
		Ok(Release(match format {
			Format::Hang => source.0,
			Format::Msf => source.0 + ".msf",
		}))
	}

	/// What it opened.
	pub fn name(&self) -> String {
		self.0.clone()
	}
}
