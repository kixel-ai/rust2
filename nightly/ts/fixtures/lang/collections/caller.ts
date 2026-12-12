// The inputs this crate's cases name, which run with the generated ones.

import { op } from "./lang.ts";

export { ops, run } from "./lang.ts";

/**
 * `capacity` cases of each element type: each step of a vector, a deque, and a heap, by a
 * few, past what it may hold, and within eight of `usize::MAX`, once it grew past its
 * least capacity, made by `new` and by `with_capacity`; each step after a `reserve` or
 * `reserve_exact` that needed no room; a run of pushes that doubles it from each; a heap
 * that a `reserve` gave room past its length, remade from its `Vec` and cleared, which
 * keeps that room; pushes past pops, a truncate, and a clear of a vector and a heap,
 * which grow only past the most each held; each way `collects` makes one, of each length
 * it tries; each splice of a vector a run of pushes grew; and each step of a string, of a
 * char and a text of each width, by a few, past what it may hold, and within eight of
 * `usize::MAX`, from each way it is made, once pushes grew it.
 */
const capacityCases = [
	...[["capacity::vecs", 41], ["capacity::deques", 28], ["capacity::heaps", 15]].flatMap(([name, steps]) =>
		Array.from({ length: 5 * 2 * (steps as number) * 4 }, (_, i) => {
			const [kind, first, step, arg] = [i % 5, (Math.floor(i / 5) % 2) * 0x11, Math.floor(i / 10) % (steps as number), [3, 0xc1, 0xe3, 0x16][Math.floor(i / (10 * (steps as number)))]];
			return Uint8Array.of(...op(name as string), kind, first, ...[0, 1, 0, 2, 0, 3, 0, 4, 0, 5].map((b, j) => (j % 2 === 0 ? b : b * 41)), step, arg, step, arg ^ 1);
		}),
	),
	...[["capacity::vecs", 41], ["capacity::deques", 28], ["capacity::heaps", 15]].flatMap(([name, steps]) =>
		Array.from({ length: 5 * 2 * (steps as number) }, (_, i) => Uint8Array.of(...op(name as string), i % 5, 0, 0, 1, 3 + (Math.floor(i / 5) % 2), 3, Math.floor(i / 10), 0)),
	),
	...["capacity::vecs", "capacity::deques", "capacity::heaps"].flatMap((name) =>
		Array.from({ length: 5 * 2 }, (_, i) => Uint8Array.of(...op(name), i % 5, Math.floor(i / 5) * 0x11, ...Array.from({ length: 40 }, (_, p) => [0, p]).flat())),
	),
	...Array.from({ length: 5 }, (_, kind) => Uint8Array.of(...op("capacity::heaps"), kind, 0, 8, 15, 3, 0, 12, 0, 7, 0)),
	...["capacity::vecs", "capacity::heaps"].flatMap((name) =>
		Array.from({ length: 5 * 2 }, (_, i) => Uint8Array.of(...op(name), i % 5, Math.floor(i / 5) * 0x11, ...[0, 0, 0, 0, 0, 2, 2, 2, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0].flatMap((o) => [o, 1]))),
	),
	...Array.from({ length: 5 * 2 * 256 }, (_, i) => Uint8Array.of(...op("capacity::vecs"), i % 5, (Math.floor(i / 5) % 2) * 0x11, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 35, Math.floor(i / 10))),
	...Array.from({ length: 8 * 6 }, (_, i) => Uint8Array.of(...op("capacity::collects"), i % 8, [0, 1, 2, 5, 9, 23][Math.floor(i / 8)], 1, 2, 3, 4, 5, 6, 7, 8, 9, 10)),
	...Array.from({ length: 54 * 4 * 4 }, (_, i) => {
		const [step, first, arg] = [i % 54, [0, 0x29, 0x0e, 0x0f][Math.floor(i / 54) % 4], [1, 6, 0xc3, 0xe2][Math.floor(i / 216)]];
		return Uint8Array.of(...op("capacity::strings"), first, 1, 3, 0, 2, 1, 1, step, arg, step, arg ^ 3, 0, 1);
	}),
];

/**
 * `collections::deque_ranges` of each form of range, over no items and over items whose
 * front wraps past the buffer's end, at bounds empty, at either end, past it, and backwards.
 */
const dequeRangesOp = op("collections::deque_ranges");
const dequeRanges = [0, 0x18, 0xa8].flatMap((high) =>
	Array.from({ length: 8 }, (_, form) =>
		[[0, 0], [0, 3], [2, 2], [1, 4], [5, 5], [3, 1], [6, 7]].flatMap(([a, b]) => [[], [7, 8, 9]].map((items) => Uint8Array.of(...dequeRangesOp, high | form, a, b, ...items))),
	).flat(),
);

/**
 * `collections::set_ops` of one key against 30, which std's B-tree looks up in the larger
 * rather than merging, of each key type: a key below the rest, at either end, between, and
 * above. Then `Nibble`s equal to another set's but for their high bits, of hash sets as
 * large as each other and one larger, where std's picks which set's to yield by size.
 */
const setOpsOp = op("collections::set_ops");
const setOps = [
	...[15, 16, 17, 18, 19].flatMap((kind) => [0x20, 0x21, 0x25, 0x3e, 0x3f].map((single) => Uint8Array.of(...setOpsOp, kind, single, ...Array.from({ length: 30 }, (_, i) => 0x41 + i)))),
	...[
		[0x01, 0x02, 0x13, 0x21, 0x32, 0x44],
		[0x01, 0x02, 0x13, 0x21, 0x32, 0x44, 0x55],
		[0x01, 0x02, 0x13, 0x55, 0x21, 0x32, 0x44],
	].map((data) => Uint8Array.of(...setOpsOp, 3, ...data)),
];

/**
 * `collections::unlike_eqs` of every pair of positions where `eq` and `ne` disagree and each
 * length the right side may lose, over no items, one, two, a wrapped deque's four, and nine,
 * whose positions are all within it.
 */
const unlikeEqsOp = op("collections::unlike_eqs");
const unlikeEqs = [[], [5], [1, 2], [0, 7, 2, 9], [3, 3, 3, 3, 3, 3, 3, 3, 3]].flatMap((bytes) =>
	Array.from({ length: 128 }, (_, kind) => Uint8Array.of(...unlikeEqsOp, kind, ...bytes)),
);

/** `collections::own_nes` of the same positions, lengths, and items as `unlike_eqs`. */
const ownNesOp = op("collections::own_nes");
const ownNes = unlikeEqs.map((input) => Uint8Array.of(...ownNesOp, ...input.subarray(2)));

/** `collections::unlike_compares` of the same positions, lengths, and items as `unlike_eqs`. */
const unlikeComparesOp = op("collections::unlike_compares");
const unlikeCompares = unlikeEqs.map((input) => Uint8Array.of(...unlikeComparesOp, ...input.subarray(2)));

/**
 * `collections::ref_orders` of no items, one, repeats, and runs whose remainders by 2, 3,
 * 4, and 5 agree and disagree.
 */
const refOrdersOp = op("collections::ref_orders");
const refOrders = [[], [5], [3, 3, 3], [1, 2], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], [7, 2, 9, 4, 4, 11, 15, 6], [12, 6, 0, 30, 60]].map((data) => Uint8Array.of(...refOrdersOp, 0, ...data));

/**
 * `rings::slices` of each item type, from a deque made by `new`, `with_capacity` of 5, and
 * from a `Vec` of 7: pushed at both ends and popped at the front to wrap it, past a few
 * capacities, then each step by a few arguments, twice.
 */
const ringsCases = Array.from({ length: 5 * 3 * 4 * 35 * 3 }, (_, i) => {
	const [kind, first, wraps, step, arg] = [i % 5, [0, 0x15, 0x1e][Math.floor(i / 5) % 3], [1, 3, 6, 10][Math.floor(i / 15) % 4], Math.floor(i / 60) % 35, [0, 0x5b, 0xe7][Math.floor(i / 2100)]];
	const wrap = Array.from({ length: wraps }, (_, j) => [j % 3 === 2 ? 4 : 0, j * 3, 6, 0, 4, j]).flat();
	return Uint8Array.of(...op("rings::slices"), kind, first, ...wrap, step, arg, step, arg ^ 0x25);
});

/**
 * `rings::slices` remaking each wrapped deque each way and with a few skips: a clone,
 * `clone_from`, `clone_into`, its `into_iter` read in part and by `nth`, from a `Vec` as it
 * is and filtered in place, and a `Vec`'s `into_iter` read in part, collected as it is and
 * cloned; then pushed at both ends.
 */
const remadeCases = [0, 5, 0x2d, 0x37, 0x64, 0x6e, 1, 0x10, 2, 0x11, 3, 0x21, 0x0e, 0x13, 0x45, 0x5f].flatMap((arg) =>
	Array.from({ length: 5 * 3 * 4 }, (_, i) => {
		const [kind, first, wraps] = [i % 5, [0, 0x15, 0x1e][Math.floor(i / 5) % 3], [1, 3, 6, 10][Math.floor(i / 15)]];
		const wrap = Array.from({ length: wraps }, (_, j) => [j % 3 === 2 ? 4 : 0, j * 3, 6, 0, 4, j]).flat();
		return Uint8Array.of(...op("rings::slices"), kind, first, ...wrap, 22, arg, 0, 9, 4, 9);
	}),
);

export const cases: Uint8Array[] = [...capacityCases, ...dequeRanges, ...setOps, ...unlikeEqs, ...ownNes, ...unlikeCompares, ...refOrders, ...ringsCases, ...remadeCases];
