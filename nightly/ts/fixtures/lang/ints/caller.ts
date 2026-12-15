// The inputs `ints`' cases name, which run with the generated ones.

import { be, edges, op } from "./lang.ts";

export { ops, run } from "./lang.ts";

// Each input is independent. Split the cost of fresh wasm instances after panics.
export const workers = 2;

/**
 * The 64- and 128-bit cases over operands that random bytes rarely make: every pair of
 * values next to a power of two.
 */
function* ints(): Generator<Uint8Array> {
	const [u64, u128, i64, i128] = ["ints::u64_op", "ints::u128_op", "ints::i64_op", "ints::i128_op"].map(op);
	const [neg, cast, convert] = ["ints::neg", "ints::cast", "ints::convert"].map(op);
	const values = edges();
	// Shift amounts in and past each limb, and past the width, which panics.
	const shifts = [0, 1, 7, 31, 32, 33, 63, 64, 65, 95, 96, 127, 128, 200];
	let i = 0;
	for (const x of values) {
		const xb = be(x);
		for (const y of values) {
			// A 64-bit case's operands are `x` and `y`. A 128-bit case's are `x:y` and `u:v`,
			// whose high halves are equal a third of the time, so the low half decides.
			const u = i % 3 === 0 ? x : values[(i * 7) % values.length];
			const v = values[(i * 13 + 5) % values.length];
			const shift = shifts[i++ % shifts.length];
			const yb = be(y), ub = be(u), vb = be(v);
			for (let kind = 0; kind < 31; kind++) {
				for (const o of [u64, i64]) yield Uint8Array.of(...o, kind, ...xb, ...yb, shift);
				for (const o of [u128, i128]) yield Uint8Array.of(...o, kind, ...xb, ...yb, ...ub, ...vb, shift);
			}
			// `clamp` between two values of the sweep, whose third operand follows the shift's place.
			for (const o of [u64, i64]) yield Uint8Array.of(...o, 26, ...xb, ...yb, ...ub);
			for (const o of [u128, i128]) yield Uint8Array.of(...o, 26, ...xb, ...yb, ...ub, ...vb, ...yb, ...xb);
			// Negating an `i64` and an `i128`.
			yield Uint8Array.of(...neg, 3, ...xb);
			yield Uint8Array.of(...neg, 4, ...xb, ...yb);
			// `x * y`, `checked_mul`, `saturating_mul`, and `wrapping_mul` at 128 bits, extended in
			// each type's sign: a product of two numbers, past 2^53, multiplies their halves.
			const signs = (v: bigint) => (v >> 63n === 1n ? 0xffffffffffffffffn : 0n);
			for (const kind of [2, 13, 24, 25]) {
				yield Uint8Array.of(...u128, kind, ...be(0n), ...xb, ...be(0n), ...yb);
				yield Uint8Array.of(...i128, kind, ...be(signs(x)), ...xb, ...be(signs(y)), ...yb);
			}
			// `x:y / d`, `x:y % d`, `div_ceil`, and `is_multiple_of` at 128 bits by a divisor
			// below 2^32 in magnitude, which divides limbs by a number, extended in each type's
			// sign: -1 overflows `i128::MIN`.
			for (const d of [3n, 1_000_000n, 0xffffffffn, -1n, -0xffffffffn]) {
				for (const kind of [3, 4, 27, 28]) {
					for (const o of [u128, i128]) yield Uint8Array.of(...o, kind, ...xb, ...yb, ...be(signs(d & 0xffffffffffffffffn)), ...be(d & 0xffffffffffffffffn));
				}
			}
		}
		// Conversions, and halves joined back.
		yield Uint8Array.of(...convert, 0, ...xb, ...xb);
		for (const y of [0n, 1n, 1n << 32n, 1n << 63n, 0xffffffffffffffffn]) {
			const yb = be(y);
			for (const from of [3, 4, 9, 10]) {
				// A cast to every type.
				for (let to = 0; to < 12; to++) yield Uint8Array.of(...cast, from, to, ...xb, ...yb);
			}
		}
	}
}

/**
 * The first eight cases, each integer type's operators, over full-width values: each
 * `u64` boundary 2^k - 1, 2^k, and 2^k + 1, as each operand and with each selector.
 */
function* boundaries(): Generator<Uint8Array> {
	for (const name of ["u8_op", "u16_op", "u32_op", "u64_op", "u128_op", "usize_op", "i8_op", "i16_op"]) {
		const prefix = op(`ints::${name}`);
		for (let k = 0n; k <= 64n; k++) {
			for (const delta of [-1n, 0n, 1n]) {
				const value = be(((1n << k) + delta) & 0xffffffffffffffffn);
				for (const selector of [0, 1, 2, 3, 4, 5, 6]) yield Uint8Array.of(...prefix, selector, ...value, ...value, ...value);
			}
		}
	}
}

// Stream the grid so each fresh wasm instance after a panic leaves little for GC to trace.
export const cases = {
	*[Symbol.iterator](): Generator<Uint8Array> {
		yield* ints();
		yield* boundaries();
	},
};
