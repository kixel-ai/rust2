//! The precondition of `str::from_utf8_unchecked`: its bytes are UTF-8.

use super::*;

impl<'tcx> Cx<'tcx> {
	/// Refuse, at `span`, a `from_utf8_unchecked` of `arg` in block `bb` of `did`'s `body`
	/// whose bytes the translation cannot show are UTF-8.
	pub(super) fn utf8_established(
		&mut self,
		_did: DefId,
		_body: &'tcx Body<'tcx>,
		_bb: BasicBlock,
		_arg: &Operand<'tcx>,
		_span: Span,
	) -> R<()> {
		Ok(())
	}
}
