//! Types that can keep a borrow of a one-element slice alive.

use rustc_data_structures::fx::FxHashSet;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, Ty, TyCtxt, TypingEnv};

use crate::lower::copy::field_ty;

/// The types the slice mirror considers when following a borrow.
pub(super) struct PointerTypes<'tcx> {
	pub(super) tcx: TyCtxt<'tcx>,
	pub(super) env: TypingEnv<'tcx>,
}

impl<'tcx> PointerTypes<'tcx> {
	/// Whether a value of `ty` could hold a pointer or a reference, in any field of any type.
	pub(super) fn carries(&self, ty: Ty<'tcx>) -> bool {
		self.holds_pointer(ty, false)
	}

	/// Whether safe code could put a pointer or a reference in a value of `ty`: as
	/// [`Self::carries`], but std's types hold only what their type arguments do, as the
	/// pointers of their own are private.
	pub(super) fn takes_pointer(&self, ty: Ty<'tcx>) -> bool {
		self.holds_pointer(ty, true)
	}

	/// Whether a value of `ty` points at memory safe code could put a pointer or a
	/// reference in, as [`Self::takes_pointer`] tells, through a pointer it holds.
	pub(super) fn points_at_taker(&self, ty: Ty<'tcx>) -> bool {
		let tcx = self.tcx;
		let mut seen = FxHashSet::default();
		let mut stack = vec![ty];
		while let Some(ty) = stack.pop() {
			if !seen.insert(ty) {
				continue;
			}
			match ty.kind() {
				ty::Bool
				| ty::Char
				| ty::Int(_)
				| ty::Uint(_)
				| ty::Float(_)
				| ty::Str
				| ty::Never
				| ty::FnDef(..)
				| ty::FnPtr(..) => {}
				ty::Ref(_, inner, _) | ty::RawPtr(inner, _) if self.takes_pointer(*inner) => return true,
				ty::Ref(..) | ty::RawPtr(..) => {}
				ty::Array(elem, _) | ty::Slice(elem) | ty::Pat(elem, _) => stack.push(*elem),
				ty::Tuple(tys) => stack.extend(tys.iter()),
				ty::Closure(_, args) => stack.extend(args.as_closure().upvar_tys()),
				// A raw pointer of std's points as one does.
				ty::Adt(adt, args) if raw_carrier(tcx, adt.did()) => {
					if args.types().any(|t| self.takes_pointer(t)) {
						return true;
					}
				}
				ty::Adt(adt, args) if crate::lower::library::is_std(tcx, adt.did()) => stack.extend(args.types()),
				ty::Adt(adt, args) => {
					stack.extend(adt.all_fields().map(|field| field_ty(tcx, self.env, field.did, *args)))
				}
				_ => return true,
			}
		}
		false
	}

	/// Whether a value of `ty` could hold a raw pointer, which names no region of the
	/// reference it was made from: in a field, behind a reference, in a std type's type
	/// argument or a [`raw_carrier`], in a type parameter's value, or in a trait object's.
	pub(super) fn hides_raw_pointer(&self, ty: Ty<'tcx>) -> bool {
		let tcx = self.tcx;
		let mut seen = FxHashSet::default();
		let mut stack = vec![ty];
		while let Some(ty) = stack.pop() {
			if !seen.insert(ty) {
				continue;
			}
			match ty.kind() {
				ty::Bool
				| ty::Char
				| ty::Int(_)
				| ty::Uint(_)
				| ty::Float(_)
				| ty::Str
				| ty::Never
				| ty::FnDef(..)
				| ty::FnPtr(..) => {}
				ty::Ref(_, inner, _) | ty::Array(inner, _) | ty::Slice(inner) | ty::Pat(inner, _) => stack.push(*inner),
				ty::Tuple(tys) => stack.extend(tys.iter()),
				ty::Closure(_, args) => stack.extend(args.as_closure().upvar_tys()),
				ty::Adt(adt, _) if raw_carrier(tcx, adt.did()) => return true,
				ty::Adt(adt, args) if crate::lower::library::is_std(tcx, adt.did()) => stack.extend(args.types()),
				ty::Adt(adt, args) => {
					stack.extend(adt.all_fields().map(|field| field_ty(tcx, self.env, field.did, *args)))
				}
				_ => return true,
			}
		}
		false
	}

	/// Whether the type may carry a pointer. With `std_args`, inspect the public
	/// type arguments of standard library types instead of their private fields.
	fn holds_pointer(&self, ty: Ty<'tcx>, std_args: bool) -> bool {
		let mut seen = FxHashSet::default();
		let mut stack = vec![ty];
		while let Some(ty) = stack.pop() {
			if !seen.insert(ty) {
				continue;
			}
			match ty.kind() {
				ty::Bool
				| ty::Char
				| ty::Int(_)
				| ty::Uint(_)
				| ty::Float(_)
				| ty::Str
				| ty::Never
				| ty::FnDef(..)
				| ty::FnPtr(..) => {}
				ty::Array(elem, _) | ty::Slice(elem) | ty::Pat(elem, _) => stack.push(*elem),
				ty::Tuple(tys) => stack.extend(tys.iter()),
				// It holds no value, whatever its type argument, such as a `JsValue`'s
				// `PhantomData<*mut u8>`.
				ty::Adt(adt, _) if adt.is_phantom_data() => {}
				ty::Adt(adt, args) if std_args && crate::lower::library::is_std(self.tcx, adt.did()) => {
					if args.regions().next().is_some() || raw_carrier(self.tcx, adt.did()) {
						return true;
					}
					stack.extend(args.types());
				}
				ty::Adt(adt, args) => stack.extend(
					adt.all_fields()
						.map(|field| field_ty(self.tcx, self.env, field.did, *args)),
				),
				_ => return true,
			}
		}
		false
	}
}

/// Whether `did` is one of std's types that hold a raw pointer safe code puts in and gets
/// back, unlike std's others, whose pointers are private.
fn raw_carrier(tcx: ty::TyCtxt<'_>, did: DefId) -> bool {
	matches!(
		crate::lower::library::std_path(tcx, did).as_slice(),
		[.., m, name] if matches!(
			(m.as_str(), name.as_str()),
			("non_null", "NonNull")
				| ("atomic", "AtomicPtr")
				| ("wake", "RawWaker" | "Waker" | "LocalWaker" | "Context")
		)
	)
}
