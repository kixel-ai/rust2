// The inputs this crate's cases name, which run with the generated ones.

import { Logged } from "./drops.Logged.ts";
import { op, ops } from "./lang.ts";
import { mutateParameter } from "./pointers.ts";
import * as rs from "./rs.ts";

export { ops, run } from "./lang.ts";

// Create another owner, fill the slot with its Weak, then drop that owner and the first entry.
// The Drop implementation compares the Weak with self and records both answers.
const countsCases: Uint8Array[] = ["counts::pointed_arcs", "counts::pointed_rcs"].map((name) =>
	Uint8Array.of(...ops.get(name)!, 0, 8, 9, 11, 20, 16, 4),
);

/** `drops::drops`: each shape, by each pick of its variants and each way it drops. */
const dropsCases = Array.from({ length: 12 * 16 * 12 }, (_, i) => Uint8Array.of(...op("drops::drops"), i % 12, Math.floor(i / 12) % 16, Math.floor(i / 192)));

/** `drops::if_lets`: each element type, by each variant of the temporary. */
const ifLetsCases = Array.from({ length: 3 * 5 }, (_, i) => Uint8Array.of(...op("drops::if_lets"), i % 3, Math.floor(i / 3)));


// A consumer's `using` runs the drop the translation defines, as `Symbol.dispose` is on an engine
// that has it and on one that lacks it, as stable Safari does: a drop at the end of the block, once.
{
	const log = new rs.RefCell(new rs.ByteVec());
	const logged = (): number => log.value.length;
	{
		using _logged = new Logged(7, log);
		if (logged() !== 0) throw new Error("a `using` value dropped before its scope ended");
	}
	if (logged() !== 1 || log.value.data[0] !== 7) throw new Error("a `using` value did not drop at the end of its scope");
}

/** `uninit::uninits` of inputs whose first byte copies a slice of mismatched length into one of bytes and one of `u16`s. */
const copies: Uint8Array[] = [
	[0xfe, 3, 1, 2],
	[0xff, 3, 1, 2],
].map((data) => Uint8Array.of(...op("uninit::uninits"), ...data));

/** `uninit::boxed_uninits` of inputs whose first byte clones a slice of mismatched length into one of bytes and one of values that count their clones. */
const clones: Uint8Array[] = [
	[0xfc, 3, 1, 2],
	[0xfd, 3, 1, 2],
].map((data) => Uint8Array.of(...op("uninit::boxed_uninits"), ...data));

/**
 * `nested::consumers`, whose first byte is also `nth`'s index: of no items, one `Some` or
 * `None`, `None` before `Some`, `nth` past the end, only `None`s, keys all tied, and
 * `find` stopping early.
 */
const consumers = [[], [6], [5], [1, 2], [7, 2], [1, 3, 5], [2, 6, 10, 14], [4, 3, 0x90, 0x92, 5]].map((bytes) => Uint8Array.of(...op("nested::nested"), 3, ...bytes));

/**
 * `nested::closures`, whose bytes `pick` each `None` (0 mod 3), `Some(None)` (1), or
 * `Some(Some(_))` (2): of no bytes, only `None`s, only `Some(None)`s, `Some(None)` before
 * a `None` and after it, a seed of each, and a `successors` whose size hint reserves past
 * `isize::MAX`.
 */
const closures = [[], [3], [0, 3], [1], [4, 7, 1], [1, 2, 0, 4, 5], [4, 0, 1, 3, 5], [2, 1, 4, 3, 8], [5, 4], [0, 1, 2], [0xf0], [0xf1]].map((bytes) => Uint8Array.of(...op("nested::nested"), 5, ...bytes));

/**
 * `nested::elements`, whose first byte is also the index and whose odd bytes are each a
 * `None` element: of no elements, one of each, only `None`s, and an index in range and
 * past the end of each mix.
 */
const elements = [[], [1], [2], [1, 3], [3, 1, 5], [0, 1, 2], [2, 6, 1, 8], [5, 4, 3, 0x10, 7, 0x40], [7, 0x22, 9, 0x22, 1, 0x80, 3, 6]].map((bytes) => Uint8Array.of(...op("nested::nested"), 6, ...bytes));

const payload = { tag: "Value" as const, _0: 7 };
if (mutateParameter(payload) !== 248 || payload._0 !== 7) {
	throw new Error("a by-value parameter changed the caller's enum");
}

/**
 * `refs::compared` of a split and the bytes either side of it, whose remainders by 3 and 5
 * make the bytes and floats: sides that are equal, empty, or a prefix of the other, and
 * floats with a NaN before, after, or where they differ, and a `-0.0` against `0.0`.
 */
const placeCompares = [
	[2, 1, 2, 1, 2],
	[0],
	[0, 1],
	[1, 1, 1, 2],
	[2, 1, 2, 1],
	[2, 0, 3, 0, 3],
	[2, 0, 3, 1, 3],
	[1, 3, 3, 1],
	[2, 3, 0, 3, 1],
	[1, 4, 0],
].map(([split, ...data]) => Uint8Array.of(...op("refs::compared"), split, ...data));

/** `zeros::zeros` of each case, on up to three bytes. */
const zerosOp = op("zeros::zeros");
const zeros = Array.from({ length: 7 * 4 }, (_, i) => Uint8Array.of(...zerosOp, i % 7, ...Array.from({ length: Math.floor(i / 7) }, (_, b) => b)));

/** `zeros::writes` of each case, on up to three bytes: the last past the slice it swaps in. */
const writesOp = op("zeros::writes");
const writes = Array.from({ length: 5 * 4 }, (_, i) => Uint8Array.of(...writesOp, i % 5, ...Array.from({ length: Math.floor(i / 5) }, (_, b) => b)));

export const cases: Uint8Array[] = [...countsCases, ...dropsCases, ...ifLetsCases, ...copies, ...clones, ...consumers, ...closures, ...elements, ...placeCompares, ...zeros, ...writes];
