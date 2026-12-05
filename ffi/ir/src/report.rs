//! What collection found besides the API: each item refused, and why, and what it left
//! out, which the census ranks and the export reports.

use crate::span::SourceSpan;

/// Why something is refused: a construct, ranked by the census, and what it names.
#[derive(Clone, Debug)]
pub struct Why {
	pub construct: &'static str,
	pub detail: String,
	/// Where else the reason lies, and what is there.
	pub note: Option<(SourceSpan, String)>,
}

/// An item the export refuses, with every reason found.
pub struct Refusal {
	/// Its path from its crate's root.
	pub path: String,
	/// What kind of item it is: `fn`, `method`, `struct`, ...
	pub kind: &'static str,
	pub span: SourceSpan,
	pub why: Vec<Why>,
}

/// What collection found in the facade, by paths from its root.
pub struct Report {
	pub package: String,
	/// The facade's root, the first segment of its items' paths in the IR.
	pub root: String,
	pub refusals: Vec<Refusal>,
	/// Records and enums exported as objects, since a field does not map: the first.
	pub opaque: Vec<(String, Why)>,
	/// Traits no foreign implementation can implement, left out: the first reason.
	pub traits: Vec<(String, Why)>,
	/// `poll_x` methods that do not map, left out since `x` exports as a future.
	pub twins: Vec<String>,
	/// `#[doc(hidden)]` items, by path.
	pub hidden: Vec<String>,
	/// Items C can never hold or call, by path, and why.
	pub unheld: Vec<(String, Why)>,
	/// Type aliases, which export nothing of their own.
	pub aliases: Vec<String>,
}
