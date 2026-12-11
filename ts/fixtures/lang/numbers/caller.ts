// The inputs this crate's cases name, which run with the generated ones.

import { double, op } from "./lang.ts";

export { ops, run } from "./lang.ts";

/**
 * `methods::*` of every kind at every width, over operands at the edges of its range:
 * both ends and their neighbors, the sign bit's, small values, and where they reach,
 * either side of 2^53 and 2^64 and their negations. Each meets 0, 1, -1, 2, 10, and
 * either end, which make `MIN / -1`, `MIN % -1`, and a zero divisor or base, and
 * exponents and shifts in, at, and past the width.
 */
function methods(): Uint8Array[] {
	const widths: [string, number, boolean][] = [["u8s", 8, false], ["u16s", 16, false], ["u32s", 32, false], ["u64s", 64, false], ["u128s", 128, false], ["usizes", 32, false], ["i8s", 8, true], ["i16s", 16, true], ["i32s", 32, true], ["i64s", 64, true], ["i128s", 128, true], ["isizes", 32, true]];
	// The kinds that read the `u32`, and the others, which read `b`.
	const exponents = new Set([3, 4, 7, 8, 21, 22, 23, 38, 39, 40, 45, 46, 47]);
	const cases: Uint8Array[] = [];
	for (const [name, bits, signed] of widths) {
		const o = op(`methods::${name}`);
		const width = BigInt(bits);
		const min = signed ? -(1n << (width - 1n)) : 0n;
		const max = (1n << (signed ? width - 1n : width)) - 1n;
		const sign = 1n << (width - 1n);
		const values = [min, min + 1n, min + 2n, -2n, -1n, 0n, 1n, 2n, 3n, 10n, 99n, max - 1n, max, sign - 1n, sign, sign + 1n];
		for (const k of [53n, 64n]) {
			if (k < width) values.push(...[-1n, 0n, 1n].flatMap((d) => [(1n << k) + d, -(1n << k) + d]));
		}
		const edges = [...new Set(values.filter((v) => v >= min && v <= max))];
		const others = [0n, 1n, -1n, 2n, 10n, min, max].filter((v) => v >= min && v <= max);
		const shifts = [0, 1, 2, bits - 1, bits, bits + 1, 2 * bits, 3 * bits - 1, 0x80000000, 0xffffffff];
		const be = (v: bigint) => Array.from({ length: bits / 8 }, (_, i) => Number((v >> BigInt(bits - 8 - 8 * i)) & 0xffn));
		const u32 = (n: number) => [n >>> 24, (n >>> 16) & 0xff, (n >>> 8) & 0xff, n & 0xff];
		let i = 0;
		for (let kind = 0; kind < 51; kind++) {
			for (const a of edges) {
				if (exponents.has(kind)) {
					for (const n of shifts) cases.push(Uint8Array.of(...o, kind, ...be(a), ...be(others[i++ % others.length]), ...u32(n)));
				} else {
					for (const b of others) cases.push(Uint8Array.of(...o, kind, ...be(a), ...be(b), ...u32(shifts[i++ % shifts.length])));
				}
			}
		}
	}
	return cases;
}

/**
 * `operators::*` of every integer kind at every width, over operands at the edges of its
 * range: 0, 1, either end, the sign bit's neighbors, which make `MIN / -1`, and at 128 bits
 * values past 2^64. Shift amounts are at, past, and many times past the width, and negative
 * as an `i16`. Each form takes its turn at each pair.
 */
function ints(): Uint8Array[] {
	const widths: [string, number][] = [["u8s", 8], ["u16s", 16], ["u32s", 32], ["u64s", 64], ["u128s", 128], ["usizes", 32], ["i8s", 8], ["i16s", 16], ["i32s", 32], ["i64s", 64], ["i128s", 128], ["isizes", 32]];
	const cases: Uint8Array[] = [];
	for (const [name, bits] of widths) {
		const o = op(`operators::${name}`);
		const width = BigInt(bits);
		const mask = (1n << width) - 1n;
		const sign = 1n << (width - 1n);
		const edges = [0n, 1n, 3n, mask, mask - 1n, sign, sign - 1n, sign + 1n];
		if (bits === 128) edges.push(1n << 64n, (1n << 64n) + 3n, 0x9e3779b97f4a7c150123456789abcdefn);
		const be = (v: bigint) => Array.from({ length: bits / 8 }, (_, i) => Number((v >> BigInt(bits - 8 - 8 * i)) & 0xffn));
		// The amount's low byte and its high byte, which reads as `high << 24`; `0xff`
		// reads as a negative `i16`.
		const shifts = [[0, 0], [1, 0], [bits - 1, 0], [bits, 0], [bits + 1, 0], [2 * bits + 3, 0], [5, 1], [0xff, 0x80]];
		let i = 0;
		for (const a of edges) {
			for (const b of edges) {
				const [low, high] = shifts[i % shifts.length];
				for (let kind = 0; kind < 32; kind++) cases.push(Uint8Array.of(...o, kind, (i + kind) % 6, ...be(a), ...be(b), low, high));
				i++;
			}
		}
	}
	return cases;
}

/** Signed zeros, rounding, each type's extremes and subnormals, infinities, and NaN. */
const doubles = [0, -0, 1, -1, 0.1, 1 / 3, 1.5, -2.5, 2 ** 53, 3.4028235677973366e38, 1e-40, 5e-324, Number.MAX_VALUE, Infinity, -Infinity, NaN];

/** `operators::f64s` and `f32s` of every kind, over each pair of doubles. */
function floats(): Uint8Array[] {
	const cases: Uint8Array[] = [];
	for (const name of ["f64s", "f32s"]) {
		const o = op(`operators::${name}`);
		let i = 0;
		for (const a of doubles) {
			for (const b of doubles) {
				for (let kind = 0; kind < 16; kind++) cases.push(Uint8Array.of(...o, kind, (i + kind) % 6, ...double(a), ...double(b)));
				i++;
			}
		}
	}
	return cases;
}

/** `operators::bools` of every kind, pair, and form. */
const boolsOp = op("operators::bools");
const bools = Array.from({ length: 10 * 6 * 4 }, (_, i) => Uint8Array.of(...boolsOp, i % 10, Math.floor(i / 10) % 6, Math.floor(i / 60)));

/**
 * `saturates::*` of every kind at every width, over operands at the edges of its range and
 * across them: 0, 1, either end, the sign bit's neighbors, which make `MIN / -1` and
 * `MIN % -1`, and at 128 bits values past 2^64.
 */
function saturates(): Uint8Array[] {
	const widths: [string, number][] = [["u8s", 8], ["u16s", 16], ["u32s", 32], ["u64s", 64], ["u128s", 128], ["usizes", 32], ["i8s", 8], ["i16s", 16], ["i32s", 32], ["i64s", 64], ["i128s", 128], ["isizes", 32]];
	const cases: Uint8Array[] = [];
	for (const [name, bits] of widths) {
		const o = op(`saturates::${name}`);
		const width = BigInt(bits);
		const mask = (1n << width) - 1n;
		const sign = 1n << (width - 1n);
		const half = sign >> 1n;
		const edges = [0n, 1n, 3n, mask, mask - 1n, sign, sign - 1n, sign + 1n, half, half + 1n, mask - half];
		if (bits === 128) edges.push(1n << 64n, (1n << 64n) + 3n, 0x9e3779b97f4a7c150123456789abcdefn);
		const be = (v: bigint) => Array.from({ length: bits / 8 }, (_, i) => Number((v >> BigInt(bits - 8 - 8 * i)) & 0xffn));
		let i = 0;
		for (const a of edges) {
			for (const b of edges) {
				const c = edges[(i++ * 5 + 3) % edges.length];
				for (let kind = 0; kind < 24; kind++) cases.push(Uint8Array.of(...o, kind, ...be(a), ...be(b), ...be(c)));
			}
		}
	}
	return cases;
}

/**
 * `wraps::*` of every kind at every width, over operands at the edges of its range: 0, 1,
 * either end, the sign bit's neighbors, which make `MIN / -1`, and at 128 bits values past
 * 2^64. Shift amounts are at, past, and many times past the width, which std masks.
 */
function wraps(): Uint8Array[] {
	const widths: [string, number][] = [["u8s", 8], ["u16s", 16], ["u32s", 32], ["u64s", 64], ["u128s", 128], ["usizes", 32], ["i8s", 8], ["i16s", 16], ["i32s", 32], ["i64s", 64], ["i128s", 128], ["isizes", 32]];
	const cases: Uint8Array[] = [];
	for (const [name, bits] of widths) {
		const o = op(`wraps::${name}`);
		const width = BigInt(bits);
		const mask = (1n << width) - 1n;
		const sign = 1n << (width - 1n);
		const edges = [0n, 1n, 3n, mask, mask - 1n, sign, sign - 1n, sign + 1n];
		if (bits === 128) edges.push(1n << 64n, (1n << 64n) + 3n, 0x9e3779b97f4a7c150123456789abcdefn);
		const be = (v: bigint) => Array.from({ length: bits / 8 }, (_, i) => Number((v >> BigInt(bits - 8 - 8 * i)) & 0xffn));
		// The amount's low byte and its high byte, which reads as `high << 24`.
		const shifts = [[0, 0], [1, 0], [bits - 1, 0], [bits, 0], [bits + 1, 0], [2 * bits + 3, 0], [5, 1]];
		let i = 0;
		for (const a of edges) {
			for (const b of edges) {
				const c = edges[(i * 5 + 3) % edges.length];
				const [low, high] = shifts[i++ % shifts.length];
				for (let kind = 0; kind < 24; kind++) cases.push(Uint8Array.of(...o, kind, ...be(a), ...be(b), ...be(c), low, high));
			}
		}
	}
	return cases;
}

export const cases: Uint8Array[] = [...methods(), ...ints(), ...floats(), ...bools, ...saturates(), ...wraps()];
