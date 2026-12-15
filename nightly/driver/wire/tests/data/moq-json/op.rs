//! The group header and wire ops, shared by the encoder and decoder.

use serde::{Deserialize, Serialize};

/// The first frame in every group, naming the retained window and a decodable suffix.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(super) struct Header<T> {
	/// Absolute index of the oldest retained record.
	pub offset: u64,
	/// Absolute index of `records[0]`; omitted when it equals `offset`.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub start: Option<u64>,
	/// A suffix of the retained records, oldest first.
	pub records: Vec<T>,
}

/// An incremental frame after the group header.
///
/// A `push` takes the next index and a `pop` drops from the front, both positional against the
/// header that opened the group. That is sound because a reader never sees a subset of a group.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(super) enum Op<T> {
	/// Append one record to the back.
	Push(T),
	/// Drop this many records from the front.
	Pop(u64),
}
