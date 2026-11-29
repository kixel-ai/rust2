// `rand`'s thread-local generator, for rust2-ts output: each value comes from the
// platform's cryptographic source, `crypto.getRandomValues`, as `rand::rng()` seeds from
// the OS's. The values are uniform as `rand`'s are, but not its stream: no seed reproduces
// them on either side. A generator of the crate's own is another matter: its values are
// `rand`'s, bit for bit, from the same draws of its `next_u32` and `next_u64`, as the `*With`
// functions sample them. `rs.ts` re-exports all of it.

import { Ok, OK, panic, type RangeInclusive, type Result } from "../rs.ts";
import { intFromBig, intToBig, type Limbs, type u32, type u64 } from "./int.ts";
import type { Location } from "./location.ts";

/** `rand::rngs::ThreadRng`: a handle to the platform's source, which holds no state. */
export class ThreadRng {}

/** `rand::rng()`. A handle is made each time, as a bundler keeps a constant object. */
export function randRng(): ThreadRng {
	return new ThreadRng();
}

/** `bits` uniform random bits, as a nonnegative bigint. */
function randomBits(bits: number): bigint {
	const words = crypto.getRandomValues(new Uint32Array(Math.ceil(bits / 32)));
	let v = 0n;
	for (const word of words) v = (v << 32n) | BigInt(word);
	return v & ((1n << BigInt(bits)) - 1n);
}

/** A uniform value below `span`, which is positive: the fewest bits that hold it, redrawn past it. */
function below(span: bigint): bigint {
	const bits = (span - 1n).toString(2).length;
	for (;;) {
		const v = randomBits(bits);
		if (v < span) return v;
	}
}

/** A draw of `randBelow`, reused so a draw makes no array. */
const WORD = /* @__PURE__ */ new Uint32Array(1);

/** A uniform `u32` below `n`, which is positive: a word redrawn past the last whole multiple of `n` below 2^32. */
export function randBelow(n: number): number {
	const limit = 2 ** 32 - (2 ** 32 % n);
	for (;;) {
		crypto.getRandomValues(WORD);
		if (WORD[0] < limit) return WORD[0] % n;
	}
}

/** `random::<T>()` of an integer type of `bits`, signed or not: each value equally likely. */
export function randInt(bits: number, signed: boolean): number | Limbs {
	const v = randomBits(bits);
	return intFromBig(signed && v >> BigInt(bits - 1) ? v - (1n << BigInt(bits)) : v, bits, signed);
}

/** `random::<bool>()`. */
export function randBool(): boolean {
	return randomBits(1) === 1n;
}

/** `random_range(lo..hi)` of an integer type of `bits`, panicking on an empty range as `rand` does. */
export function randRange(lo: number | Limbs, hi: number | Limbs, bits: number, signed: boolean, at?: Location): number | Limbs {
	const [l, h] = [intToBig(lo), intToBig(hi)];
	if (l >= h) panic("cannot sample empty range", at);
	return intFromBig(l + below(h - l), bits, signed);
}

/** `random_range(lo..=hi)`, from its bounds alone, as `rand` reads even an exhausted range. */
export function randRangeInclusive<T extends number | Limbs>(range: RangeInclusive<T>, bits: number, signed: boolean, at?: Location): number | Limbs {
	const [l, h] = [intToBig(range.lo), intToBig(range.hi)];
	if (l > h) panic("cannot sample empty range", at);
	return intFromBig(l + below(h - l + 1n), bits, signed);
}

/** `random_range(..=hi)` of an unsigned integer type of `bits`, which is never empty. */
export function randRangeToInclusive(hi: number | Limbs, bits: number): number | Limbs {
	return intFromBig(below(intToBig(hi) + 1n), bits, false);
}

/** `TryRng::try_next_u32`, or `try_next_u64`, of a generator that cannot fail: its next draw. */
export type Draw = () => Result<number | Limbs, never>;

/** `TryRng::try_next_u32` of the thread's generator. */
export function randNextU32(): Result<u32, never> {
	return Ok(randInt(32, false) as u32);
}

/** `TryRng::try_next_u64` of the thread's generator. */
export function randNextU64(): Result<u64, never> {
	return Ok(randInt(64, false) as u64);
}

/** `TryRng::try_fill_bytes` of the thread's generator: `dst`, filled. */
export function randFill(dst: Uint8Array): Result<undefined, never> {
	// `getRandomValues` takes no more than 65536 bytes at a time, of a buffer that isn't shared.
	for (let at = 0; at < dst.length; at += 65536) {
		const chunk = new Uint8Array(Math.min(65536, dst.length - at));
		crypto.getRandomValues(chunk);
		dst.set(chunk, at);
	}
	return OK;
}

/** The value of a draw. */
function drawn(draw: Draw): bigint {
	return intToBig((draw() as { readonly value: number | Limbs }).value);
}

/**
 * `random::<T>()`'s bits as a generator of the crate's own draws them, as `rand` does: a type
 * of up to 32 bits takes the low bits of one `next_u32`, a `u64` one `next_u64`, and a `u128` two,
 * the second its high half.
 */
function drawBits(bits: number, next32: Draw, next64: Draw): bigint {
	if (bits <= 32) return BigInt.asUintN(bits, drawn(next32));
	if (bits === 64) return drawn(next64);
	const low = drawn(next64);
	return (drawn(next64) << 64n) | low;
}

/** `random::<T>()` of an integer type of `bits`, signed or not, from a generator's draws. */
export function randWith(bits: number, signed: boolean, next32: Draw, next64: Draw): number | Limbs {
	const v = drawBits(bits, next32, next64);
	return intFromBig(signed ? BigInt.asIntN(bits, v) : v, bits, signed);
}

/** `random::<bool>()` from a generator's draws: the sign of one `next_u32`, which `rand` takes for its best bit. */
export function randBoolWith(next32: Draw): boolean {
	return drawn(next32) >= 1n << 31n;
}

/**
 * `UniformInt::sample_single_inclusive` of `low..=high`, a type of `bits`: Canon's method, biased,
 * as `rand`'s. One draw of the sample type, `u32` for up to 32 bits and else the type's own,
 * multiplied by the range to a 2w-bit product; its low half past `-range` draws once more for
 * the carry. A range of every value is just `random`.
 */
function sample(low: bigint, high: bigint, bits: number, signed: boolean, next32: Draw, next64: Draw): number | Limbs {
	const width = bits <= 32 ? 32 : bits;
	const range = BigInt.asUintN(bits, high - low + 1n);
	if (range === 0n) return randWith(bits, signed, next32, next64);
	const product = drawBits(width, next32, next64) * range;
	let result = product >> BigInt(width);
	const lo = BigInt.asUintN(width, product);
	if (lo > BigInt.asUintN(width, -range)) {
		const carry = (drawBits(width, next32, next64) * range) >> BigInt(width);
		if (lo + carry >= 1n << BigInt(width)) result += 1n;
	}
	const value = low + result;
	return intFromBig(signed ? BigInt.asIntN(bits, value) : BigInt.asUintN(bits, value), bits, signed);
}

/** `random_range(lo..hi)` from a generator's draws, panicking on an empty range as `rand` does before it draws. */
export function randRangeWith(lo: number | Limbs, hi: number | Limbs, bits: number, signed: boolean, next32: Draw, next64: Draw, at?: Location): number | Limbs {
	const [l, h] = [intToBig(lo), intToBig(hi)];
	if (l >= h) panic("cannot sample empty range", at);
	return sample(l, h - 1n, bits, signed, next32, next64);
}

/** `random_range(lo..=hi)` from a generator's draws. */
export function randRangeInclusiveWith<T extends number | Limbs>(range: RangeInclusive<T>, bits: number, signed: boolean, next32: Draw, next64: Draw, at?: Location): number | Limbs {
	const [l, h] = [intToBig(range.lo), intToBig(range.hi)];
	if (l > h) panic("cannot sample empty range", at);
	return sample(l, h, bits, signed, next32, next64);
}

/** `random_range(..=hi)` of an unsigned integer type from a generator's draws, which is never empty. */
export function randRangeToInclusiveWith(hi: number | Limbs, bits: number, signed: boolean, next32: Draw, next64: Draw): number | Limbs {
	return sample(0n, intToBig(hi), bits, signed, next32, next64);
}
