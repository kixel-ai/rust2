//! Rustdoc carried into every binding, as [`rust2_ir::doc`] writes it, with each link
//! rendered by the names of an export's ABI.

pub(crate) use rust2_ir::doc::*;

use crate::abi::Abi;

/// `out`, generated code, with each resolved link in its docs as `render` writes it, or
/// its label where `render` writes none, as for an item the binding lacks.
pub(crate) fn links(out: &str, abi: &Abi<'_>, render: impl FnMut(&Link<'_>) -> Option<String>) -> String {
	rust2_ir::doc::links(out, abi.api, abi.links(), render)
}
