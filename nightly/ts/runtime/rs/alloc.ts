// `std::alloc`'s types, for rust2-ts output: a `Layout`, and the `TryReserveError` a
// collection's `try_reserve` gives. Translation refuses `std::alloc`'s functions, so nothing
// here allocates. `rs.ts` re-exports all of it.

import { Err, type Fmt, type FmtResult, type Formatter, fmtDebugStructFields, fmtPad, fmtWriteFmt, type Result } from "../rs.ts";
import { type u32, u32Debug, type usize, usizeDebug } from "./int.ts";

/** `core::alloc::Layout`: a size, and an alignment that is a power of two. */
export interface Layout {
	readonly size: usize;
	readonly align: usize;
}

/** `core::alloc::LayoutError`, which holds nothing. */
export class LayoutError {}

/** The one `LayoutError`. */
export const LAYOUT_ERROR = /* @__PURE__ */ new LayoutError();

/** `Debug` of a `Layout`, as std's: its size by the formatter's flags, and its alignment also as a power of two, by none. */
export function fmtLayoutDebug(l: Layout, f: Formatter): FmtResult {
	return fmtDebugStructFields(
		f,
		"Layout",
		["size", "align"],
		[(f) => usizeDebug(l.size, f), (f) => fmtWriteFmt(f, [(f) => usizeDebug(l.align, f), " (1 << ", (f) => u32Debug((31 - Math.clz32(l.align)) as u32, f), ")"])],
	);
}

/** `Debug` of a `LayoutError`. */
export function fmtLayoutErrorDebug(_: LayoutError, f: Formatter): FmtResult {
	return f.out.writeStr("LayoutError");
}

/** `Display` of a `LayoutError`. */
export function fmtLayoutErrorDisplay(_: LayoutError, f: Formatter): FmtResult {
	return f.out.writeStr("invalid parameters to Layout::from_size_align");
}

/**
 * `alloc::collections::TryReserveError`, never changed once made: why `try_reserve` failed,
 * the capacity past what the collection holds, or no `layout` for it.
 */
export class TryReserveError {
	/** The layout whose allocation failed, or none where the capacity overflowed. */
	readonly layout: Layout | undefined;

	constructor(layout?: Layout) {
		this.layout = layout;
	}
}

/** `Err` of the capacity's overflow, which every `try_reserve` shares. */
export const CAPACITY_OVERFLOW: Result<never, TryReserveError> = /* @__PURE__ */ Object.freeze(/* @__PURE__ */ Err(/* @__PURE__ */ new TryReserveError()));

/** `Err` of the allocation of `size` bytes, if `e` is what JS throws for one it can't make; else `e` again. */
export function allocError(e: unknown, size: usize): Result<never, TryReserveError> {
	if (e instanceof RangeError) return Err(new TryReserveError({ size, align: 1 }));
	throw e;
}

/** `PartialEq` of `TryReserveError`s. */
export function tryReserveErrorEq(a: TryReserveError, b: TryReserveError): boolean {
	if (a.layout === undefined || b.layout === undefined) return a.layout === b.layout;
	return a.layout.size === b.layout.size && a.layout.align === b.layout.align;
}

/** `Debug` of a `TryReserveError`, derived as std's is, of its `TryReserveErrorKind`. */
export function fmtTryReserveErrorDebug(e: TryReserveError, f: Formatter): FmtResult {
	const layout = e.layout;
	const kind: Fmt =
		layout === undefined
			? (f) => f.out.writeStr("CapacityOverflow")
			: (f) => fmtDebugStructFields(f, "AllocError", ["layout", "non_exhaustive"], [(f) => fmtLayoutDebug(layout, f), (f) => fmtPad(f, "()")]);
	return fmtDebugStructFields(f, "TryReserveError", ["kind"], [kind]);
}

/** `Display` of a `TryReserveError`, unpadded as std's. */
export function fmtTryReserveErrorDisplay(e: TryReserveError, f: Formatter): FmtResult {
	const reason =
		e.layout === undefined ? " because the computed capacity exceeded the collection's maximum" : " because the memory allocator returned an error";
	const r = f.out.writeStr("memory allocation failed");
	return r.ok ? f.out.writeStr(reason) : r;
}
