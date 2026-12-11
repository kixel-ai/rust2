// The inputs this crate's cases name, which run with the generated ones.

import { op } from "./lang.ts";

export { ops, run } from "./lang.ts";

/**
 * `bounds` with each kind of bound at each end, over every pair of values around and past
 * four items, so ranges are empty, backwards, equal, and out of bounds, and of no items.
 */
const boundsOp = op("bounds::bounds");
const bounds = Array.from({ length: 6 * 9 * 36 }, (_, n) => {
	const [kind, ends, at] = [n % 6, Math.floor(n / 6) % 9, Math.floor(n / 54)];
	const [a, b] = [at % 6, Math.floor(at / 6)];
	return [Uint8Array.of(...boundsOp, kind, ends % 3, Math.floor(ends / 3), a, b, 1, 3, 2, 5), Uint8Array.of(...boundsOp, kind, ends % 3, Math.floor(ends / 3), a, b)];
}).flat();

/**
 * `lengths::lengths` at each length, with `0xff` among the rows `copied` copies, which
 * clones none, and as the value each `vec![x; n]` clones, which panics, in a body generic
 * over a type and in one over none.
 */
const lengthsOp = op("lengths::lengths");
const lengthsCases: Uint8Array[] = [0, 1, 2, 3].flatMap((kind) =>
	[[0xff, 0, 0, 0xff], [0, 0xff, 0], [0, 0, 0xff]].map((data) => Uint8Array.of(...lengthsOp, kind, ...data)),
);

/**
 * `separated::separated` of every form and order of reads, over data whose bytes its bounds
 * make separators of alone, in runs, and at either end, and over one element and none.
 */
const separatedOp = op("separated::separated");
const separated = [[], [0], [0x90], [0, 0, 0], [5, 0x90, 0, 0x7f, 0, 0xff, 3], [0x80, 1, 2, 0], [0xff, 0x7f, 0x80, 0x81]].flatMap((data) =>
	Array.from({ length: 256 }, (_, kind) => Uint8Array.of(...separatedOp, kind, ...data)),
);

/**
 * `subslices` of each kind over zero to four items, at every pair of bounds up to one past
 * the end, so parts are empty, at the end, backwards, and out of bounds.
 */
const subslicesOp = op("slices::subslices");
const subslices = [0, 1, 2, 3, 4].flatMap((n) =>
	Array.from({ length: 8 * (n + 2) ** 2 }, (_, i) => {
		const [kind, a, b] = [i % 8, Math.floor(i / 8) % (n + 2), Math.floor(i / 8 / (n + 2))];
		return Uint8Array.of(...subslicesOp, kind, a, b, ...[0x31, 0xc2, 0x07, 0xfe].slice(0, n));
	}),
);

/**
 * `ranges` of each kind, and each kind of `Bound` at the end, over zero to four items, at
 * every pair of bounds up to one past the end and at `usize::MAX`.
 */
const rangesOp = op("slices::ranges");
const ranges = [0, 1, 2, 3, 4].flatMap((n) => {
	const ends = [...Array(n + 2).keys(), 0xff];
	return Array.from({ length: 24 * ends.length ** 2 }, (_, i) => {
		const [kind, a, b] = [i % 24, ends[Math.floor(i / 24) % ends.length], ends[Math.floor(i / 24 / ends.length)]];
		return Uint8Array.of(...rangesOp, kind, a, b, ...[0x31, 0xc2, 0x07, 0xfe].slice(0, n));
	});
});

/**
 * `edits` of each kind over zero to four items, at every three bounds up to one past the
 * end, so parts are empty, at the end, backwards, and out of bounds.
 */
const editsSlicesOp = op("slices::edits");
const sliceEdits = [0, 1, 2, 3, 4].flatMap((n) =>
	Array.from({ length: 8 * (n + 2) ** 3 }, (_, i) => {
		const [kind, a, b, c] = [i % 8, Math.floor(i / 8) % (n + 2), Math.floor(i / 8 / (n + 2)) % (n + 2), Math.floor(i / 8 / (n + 2) ** 2)];
		return Uint8Array.of(...editsSlicesOp, kind, a, b, c, ...[0x31, 0xc2, 0x07, 0xfe].slice(0, n));
	}),
);

export const cases: Uint8Array[] = [...bounds, ...lengthsCases, ...separated, ...subslices, ...ranges, ...sliceEdits];
