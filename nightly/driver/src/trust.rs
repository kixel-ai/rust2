//! What a proof may take on trust, decided by what defines an item rather than by its name.

use rustc_ast::expand::allocator::ALLOCATOR_METHODS;
use rustc_hir::def::DefKind;
use rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags;
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::{CrateNum, DefId, DefIndex, LOCAL_CRATE};

/// Whether `krate` ships with the compiler, rather than being the user's or a dependency's.
pub fn sysroot(tcx: TyCtxt<'_>, krate: CrateNum) -> bool {
	let dir = tcx.sess.opts.sysroot.path();
	krate != LOCAL_CRATE && tcx.used_crate_source(krate).paths().any(|path| path.starts_with(dir))
}

/// The crate whose `#[global_allocator]` replaces the system's, if one the compiler loaded has it.
pub fn global_allocator(tcx: TyCtxt<'_>) -> Option<CrateNum> {
	std::iter::once(LOCAL_CRATE)
		.chain(tcx.crates(()).iter().copied())
		.find(|&krate| tcx.has_global_allocator(krate))
}

/// Whether `name` is a shim that alloc calls to reach the global allocator.
pub fn allocator_shim(name: &str) -> bool {
	name.strip_prefix("__rust_")
		.is_some_and(|name| ALLOCATOR_METHODS.iter().any(|method| method.name.as_str() == name))
}

/// The function that `#[global_allocator]` in `krate` generates for the shim `name`.
pub fn allocator_method(tcx: TyCtxt<'_>, krate: CrateNum, name: &str) -> Option<DefId> {
	let defines = |&id: &DefId| {
		tcx.def_kind(id) == DefKind::Fn
			&& tcx.item_name(id).as_str() == name
			&& !tcx.is_foreign_item(id)
			&& (tcx.codegen_fn_attrs(id).flags).contains(CodegenFnAttrFlags::RUSTC_STD_INTERNAL_SYMBOL)
	};
	if krate == LOCAL_CRATE {
		return tcx
			.hir_crate_items(())
			.definitions()
			.map(|id| id.to_def_id())
			.find(defines);
	}
	// A crate `cargo check` compiled records no symbols it exports.
	let count = rustc_metadata::creader::CStore::from_tcx(tcx).num_def_ids_untracked(krate);
	(0..count)
		.map(|index| DefId {
			krate,
			index: DefIndex::from_usize(index),
		})
		.find(defines)
}

/// How many steps an intrinsic that only computes takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Steps {
	Fixed,
	/// As many as its third argument counts.
	Counted,
}

/// The steps of the intrinsic `id` if it only computes: it runs no other code, waits on
/// nothing, and cannot panic. Any other, such as `catch_unwind`, is `None`, as is one the
/// compiler adds later or a crate declares for itself.
pub fn computes(tcx: TyCtxt<'_>, id: DefId) -> Option<Steps> {
	if !sysroot(tcx, id.krate) {
		return None;
	}
	match tcx.intrinsic(id)?.name.as_str() {
		"compare_bytes"
		| "copy"
		| "copy_nonoverlapping"
		| "volatile_copy_memory"
		| "volatile_copy_nonoverlapping_memory"
		| "volatile_set_memory"
		| "write_bytes" => Some(Steps::Counted),
		"add_with_overflow"
		| "aggregate_raw_ptr"
		| "align_of"
		| "align_of_val"
		| "arith_offset"
		| "assume"
		| "atomic_and"
		| "atomic_cxchg"
		| "atomic_cxchgweak"
		| "atomic_fence"
		| "atomic_load"
		| "atomic_max"
		| "atomic_min"
		| "atomic_nand"
		| "atomic_or"
		| "atomic_singlethreadfence"
		| "atomic_store"
		| "atomic_umax"
		| "atomic_umin"
		| "atomic_xadd"
		| "atomic_xchg"
		| "atomic_xor"
		| "atomic_xsub"
		| "bitreverse"
		| "black_box"
		| "bswap"
		| "caller_location"
		| "carrying_mul_add"
		| "carryless_mul"
		| "ceil"
		| "cold_path"
		| "copysignf128"
		| "copysignf16"
		| "copysignf32"
		| "copysignf64"
		| "cos"
		| "ctlz"
		| "ctlz_nonzero"
		| "ctpop"
		| "cttz"
		| "cttz_nonzero"
		| "discriminant_value"
		| "disjoint_bitor"
		| "exact_div"
		| "exp"
		| "exp2"
		| "fabs"
		| "fadd_algebraic"
		| "fadd_fast"
		| "fdiv_algebraic"
		| "fdiv_fast"
		| "field_offset"
		| "float_to_int_unchecked"
		| "floor"
		| "fma"
		| "fmul_algebraic"
		| "fmul_fast"
		| "fmuladd"
		| "forget"
		| "frem_algebraic"
		| "frem_fast"
		| "fsub_algebraic"
		| "fsub_fast"
		| "integer_max"
		| "integer_min"
		| "is_val_statically_known"
		| "log"
		| "log10"
		| "log2"
		| "maximum_number_nsz_f128"
		| "maximum_number_nsz_f16"
		| "maximum_number_nsz_f32"
		| "maximum_number_nsz_f64"
		| "maximumf128"
		| "maximumf16"
		| "maximumf32"
		| "maximumf64"
		| "minimum_number_nsz_f128"
		| "minimum_number_nsz_f16"
		| "minimum_number_nsz_f32"
		| "minimum_number_nsz_f64"
		| "minimumf128"
		| "minimumf16"
		| "minimumf32"
		| "minimumf64"
		| "mul_with_overflow"
		| "needs_drop"
		| "nontemporal_store"
		| "offset"
		| "offset_of"
		| "overflow_checks"
		| "powf"
		| "powi"
		| "prefetch_read_data"
		| "prefetch_read_instruction"
		| "prefetch_write_data"
		| "prefetch_write_instruction"
		| "ptr_guaranteed_cmp"
		| "ptr_mask"
		| "ptr_metadata"
		| "ptr_offset_from"
		| "ptr_offset_from_unsigned"
		| "raw_eq"
		| "read_via_copy"
		| "rotate_left"
		| "rotate_right"
		| "round"
		| "round_ties_even"
		| "saturating_add"
		| "saturating_sub"
		| "select_unpredictable"
		| "simd_add"
		| "simd_and"
		| "simd_arith_offset"
		| "simd_as"
		| "simd_bitmask"
		| "simd_bitreverse"
		| "simd_bswap"
		| "simd_carryless_mul"
		| "simd_cast"
		| "simd_cast_ptr"
		| "simd_ceil"
		| "simd_ctlz"
		| "simd_ctpop"
		| "simd_cttz"
		| "simd_div"
		| "simd_eq"
		| "simd_expose_provenance"
		| "simd_extract"
		| "simd_extract_dyn"
		| "simd_fabs"
		| "simd_fcos"
		| "simd_fexp"
		| "simd_fexp2"
		| "simd_flog"
		| "simd_flog10"
		| "simd_flog2"
		| "simd_floor"
		| "simd_fma"
		| "simd_fsin"
		| "simd_fsqrt"
		| "simd_funnel_shl"
		| "simd_funnel_shr"
		| "simd_gather"
		| "simd_ge"
		| "simd_gt"
		| "simd_insert"
		| "simd_insert_dyn"
		| "simd_le"
		| "simd_lt"
		| "simd_masked_load"
		| "simd_masked_store"
		| "simd_maximum_number_nsz"
		| "simd_minimum_number_nsz"
		| "simd_mul"
		| "simd_ne"
		| "simd_neg"
		| "simd_or"
		| "simd_reduce_add_ordered"
		| "simd_reduce_add_unordered"
		| "simd_reduce_all"
		| "simd_reduce_and"
		| "simd_reduce_any"
		| "simd_reduce_max"
		| "simd_reduce_min"
		| "simd_reduce_mul_ordered"
		| "simd_reduce_mul_unordered"
		| "simd_reduce_or"
		| "simd_reduce_xor"
		| "simd_relaxed_fma"
		| "simd_rem"
		| "simd_round"
		| "simd_round_ties_even"
		| "simd_saturating_add"
		| "simd_saturating_sub"
		| "simd_scatter"
		| "simd_select"
		| "simd_select_bitmask"
		| "simd_shl"
		| "simd_shr"
		| "simd_shuffle"
		| "simd_splat"
		| "simd_sub"
		| "simd_trunc"
		| "simd_with_exposed_provenance"
		| "simd_xor"
		| "sin"
		| "size_of"
		| "size_of_val"
		| "slice_get_unchecked"
		| "sqrt"
		| "sub_with_overflow"
		| "sve_tuple_create2"
		| "sve_tuple_create3"
		| "sve_tuple_create4"
		| "sve_tuple_get"
		| "sve_tuple_set"
		| "three_way_compare"
		| "transmute"
		| "transmute_unchecked"
		| "trunc"
		| "type_id"
		| "type_id_eq"
		| "type_name"
		| "typed_swap_nonoverlapping"
		| "ub_checks"
		| "unaligned_volatile_load"
		| "unaligned_volatile_store"
		| "unchecked_add"
		| "unchecked_div"
		| "unchecked_funnel_shl"
		| "unchecked_funnel_shr"
		| "unchecked_mul"
		| "unchecked_rem"
		| "unchecked_shl"
		| "unchecked_shr"
		| "unchecked_sub"
		| "unreachable"
		| "va_arg"
		| "va_copy"
		| "va_end"
		| "variant_count"
		| "volatile_load"
		| "volatile_store"
		| "vtable_align"
		| "vtable_size"
		| "widen"
		| "wrapping_add"
		| "wrapping_mul"
		| "wrapping_sub"
		| "write_via_move" => Some(Steps::Fixed),
		_ => None,
	}
}
