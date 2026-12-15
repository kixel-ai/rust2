//! What collection found besides the API: each item refused, and why, and what it left
//! out, which the census ranks and the export reports.

use crate::span::SourceSpan;

/// Why something is refused: a construct, ranked by the census, and what it names.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Why<S = &'static str> {
	pub construct: S,
	pub detail: String,
	/// Where else the reason lies, and what is there.
	pub note: Option<(SourceSpan, String)>,
}

/// An item the export refuses, with every reason found.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Refusal<S = &'static str> {
	/// Its path from its crate's root.
	pub path: String,
	/// What kind of item it is: `fn`, `method`, `struct`, ...
	pub kind: S,
	pub span: SourceSpan,
	pub why: Vec<Why<S>>,
}

/// What collection found in the facade, by paths from its root.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Report<S = &'static str> {
	pub package: String,
	/// The facade's root, the first segment of its items' paths in the IR.
	pub root: String,
	pub refusals: Vec<Refusal<S>>,
	/// Records and enums exported as objects, since a field does not map: the first.
	pub opaque: Vec<(String, Why<S>)>,
	/// Traits no foreign implementation can implement, left out: the first reason.
	pub traits: Vec<(String, Why<S>)>,
	/// `poll_x` methods that do not map, left out since `x` exports as a future.
	pub twins: Vec<String>,
	/// `#[doc(hidden)]` items, by path.
	pub hidden: Vec<String>,
	/// Items C can never hold or call, by path, and why.
	pub unheld: Vec<(String, Why<S>)>,
	/// Type aliases, which export nothing of their own.
	pub aliases: Vec<String>,
}
