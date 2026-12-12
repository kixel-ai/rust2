//! bytemuck's `cast_slice` and `cast_slice_mut` of a slice of numbers into its bytes, which
//! translation maps, as their MIR reinterprets memory through raw pointers. Such a cast
//! never fails: a byte's alignment and size divide every type's. A shared one is a copy of
//! the bytes, which nothing writes while the borrow lives; a mutable one is a copy too, a
//! mirror that `mir::mirror` writes back into the numbers after each write through what
//! may hold it, as it writes back a slice of one byte's place. Each element's bytes are its
//! own little-endian ones, as wasm32's memory holds them. Every other cast, which may fail
//! on an alignment only WASM's addresses decide, translates from its MIR, which refuses it.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, GenericArgs, Ty, TyCtxt};

use super::float::Float;
use super::num::Int;
use crate::ts::Expr;

/// A cast of a slice of `elem`s into its bytes.
pub(crate) struct Cast<'tcx> {
	pub(crate) elem: Ty<'tcx>,
	/// `cast_slice_mut`'s, rather than `cast_slice`'s.
	pub(crate) mutable: bool,
}

impl<'tcx> Cast<'tcx> {
	/// The cast a call of `did` with `args` is, if it is one translation maps.
	pub(crate) fn of(tcx: TyCtxt<'tcx>, did: DefId, args: GenericArgs<'tcx>) -> Option<Self> {
		if did.is_local()
			|| tcx.crate_name(did.krate).as_str() != "bytemuck"
			|| !tcx.opt_parent(did).is_some_and(|p| p.is_crate_root())
		{
			return None;
		}
		let mutable = match tcx.opt_item_name(did)?.as_str() {
			"cast_slice" => false,
			"cast_slice_mut" => true,
			_ => return None,
		};
		let (elem, to) = (args.types().next()?, args.types().nth(1)?);
		(matches!(to.kind(), ty::Uint(ty::UintTy::U8)) && Codec::of(elem).is_some()).then_some(Self { elem, mutable })
	}

	/// What makes the cast's slice of `src`: an `rs.ByteSlice` of a shared one's bytes, or
	/// an `rs.CastMirror` of a mutable one's, whose `s` is that slice. A byte's own slice is
	/// already its bytes.
	pub(crate) fn lower(&self, src: Expr) -> Expr {
		let Some(codec) = Codec::of(self.elem) else {
			unreachable!("a cast translation maps has its elements' codec")
		};
		match (codec.size, self.mutable) {
			(1, _) if super::byte(self.elem) => src,
			(_, false) => Expr::rs("castBytes", vec![src, Expr::lit(codec.size.to_string()), codec.to_be]),
			(_, true) => Expr::rs(
				"castMirror",
				vec![src, Expr::lit(codec.size.to_string()), codec.to_be, codec.from_be],
			),
		}
	}

	/// Whether the cast's slice is a mirror to write back, rather than a copy no one writes
	/// or the slice it was given.
	pub(crate) fn mirrored(&self) -> bool {
		self.mutable && !super::byte(self.elem)
	}
}

/// How the runtime reads and writes an element's bytes: its size, and its type's
/// `to_be_bytes` and `from_be_bytes`, uncalled.
struct Codec {
	size: u32,
	to_be: Expr,
	from_be: Expr,
}

impl Codec {
	fn of(ty: Ty<'_>) -> Option<Self> {
		let (name, size) = match (Int::of(ty), Float::of(ty)) {
			(Some(int), _) => (int.rs(), int.bits / 8),
			(_, Some(Float::F32)) => ("f32", 4),
			(_, Some(Float::F64)) => ("f64", 8),
			_ => return None,
		};
		Some(Self {
			size,
			to_be: Expr::rs_of(name, "toBeBytes"),
			from_be: Expr::rs_of(name, "fromBeBytes"),
		})
	}
}
