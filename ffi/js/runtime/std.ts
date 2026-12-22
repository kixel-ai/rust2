// @rust2/std: what every rust2-ffi binding for the web and Node shares, the
// same in every export, so two exports in one app agree on each type: Rust's integers past
// 32 bits and its floats' NaNs, its text, `char`, and `NonZero` as values checked once,
// `Result`, `Duration`, addresses, `Bytes` a call returned, the errors of run-time checks,
// and futures as promises. It names no export's C function:
// a `Bytes` reaches the library that lent it through that binding's runtime, its `Lender`.
// Its version, `0.<ABI>.<patch>`, is its own, in ffi/release/std.json, on the std ABI's line.

// `Symbol.dispose` where the engine lacks it, as stable Safari does: the registry's symbol,
// which esbuild's `using` helper falls back to too, though TypeScript's throws without one.
// It runs before any class below keys a method on it.
if (!Symbol.dispose) Object.defineProperty(Symbol, "dispose", { value: Symbol.for("Symbol.dispose") });

declare const brand: unique symbol;

/** A `u64` past 2^53: its high and low 32 bits, each a uint32. */
export type U64Limbs = { readonly hi: number; readonly lo: number; readonly [brand]: "u64" };
/** An `i64` past 2^53 in magnitude: its high 32 bits as an int32, and its low as a uint32. */
export type I64Limbs = { readonly hi: number; readonly lo: number; readonly [brand]: "i64" };
/** A `u128` past 2^53: four 32-bit limbs, `hi`, `w2`, `w1`, and `lo`, each a uint32. */
export type U128Limbs = {
	readonly hi: number;
	readonly w2: number;
	readonly w1: number;
	readonly lo: number;
	readonly [brand]: "u128";
};
/**
 * An `i128` past 2^53 in magnitude: four 32-bit limbs of its two's complement bits, `hi` an
 * int32, and `w2`, `w1`, and `lo` each a uint32.
 */
export type I128Limbs = {
	readonly hi: number;
	readonly w2: number;
	readonly w1: number;
	readonly lo: number;
	readonly [brand]: "i128";
};

/**
 * A number of the Rust integer type `T`: its brand is type-only, so a plain number, such
 * as a literal, passes for any.
 */
type Num<T extends string> = number & { readonly [brand]?: T };

/**
 * Rust's `u64`: a number while it is a safe integer, at most 2^53 - 1, and its limbs past
 * that. Each value has one form, so two compare with `===` only as numbers.
 */
export type u64 = Num<"u64"> | U64Limbs;
/** Rust's `i64`: a number while it is a safe integer, and its limbs past that. */
export type i64 = Num<"i64"> | I64Limbs;
/** Rust's `u128`: a number while it is a safe integer, and its limbs past that. */
export type u128 = Num<"u128"> | U128Limbs;
/** Rust's `i128`: a number while it is a safe integer, and its limbs past that. */
export type i128 = Num<"i128"> | I128Limbs;

/** An `f32` NaN other than `NaN`, which stands for Rust's `f32::NAN`: its bits, a uint32. */
export type F32Nan = { readonly bits: number; readonly [brand]: "f32" };
/** An `f64` NaN other than `NaN`, which stands for Rust's `f64::NAN`: its high and low 32
 * bits, each a uint32. */
export type F64Nan = { readonly hi: number; readonly lo: number; readonly [brand]: "f64" };

/**
 * Rust's `f32`: a number, `NaN` among them as Rust's `f32::NAN`, and the bits of any other
 * NaN, which no number keeps: an engine may quiet or canonicalize a NaN it converts. Each
 * value has one form.
 */
export type f32 = Num<"f32"> | F32Nan;
/** Rust's `f64`: a number, `NaN` as `f64::NAN`, and the bits of any other NaN. */
export type f64 = Num<"f64"> | F64Nan;

/** Rust's `Result`: `{ ok: true, value }` or `{ ok: false, error }`. */
export type Result<T, E> = { readonly ok: true; readonly value: T } | { readonly ok: false; readonly error: E };

/** An `Ok`. */
export function Ok<T>(value: T): Result<T, never> {
	return { ok: true, value };
}

/** An `Err`. */
export function Err<E>(error: E): Result<never, E> {
	return { ok: false, error };
}

/**
 * The error of a `Result` whose error is Rust's `()`, which holds nothing: a new one each
 * time, so tell one apart by `instanceof`.
 */
export class UnitError extends Error {
	constructor() {
		super("()");
		this.name = "UnitError";
	}
}

/**
 * The `None` of an `Option` whose `Some` may be `undefined`, as `Option<()>`'s is. Registered,
 * so two copies of this package in one app, as a conflicting peer installs, agree on it.
 */
export const None: unique symbol = Symbol.for("@rust2/std None");
export type None = typeof None;

/**
 * Rust's `Option` inside another, `Option<Option<T>>`, whose outer `None` is `undefined`:
 * `{ value }` for a `Some`, and `None` for its own `None`.
 */
export type Option<T> = { readonly value: T } | None;

/** A `Some` of an `Option` inside another. */
export function Some<T>(value: T): Option<T> {
	return { value };
}

/** A place a call writes back what Rust left a `&mut` value as, in `v`. */
export type Place<T> = { v: T };

/** Rust's `Duration`: whole seconds, and the nanoseconds below one. */
export type Duration = { readonly secs: u64; readonly nanos: number };

/** Rust's `PathBuf`: the path's bytes as the OS holds them, which may not be UTF-8. */
export type PathBuf = { readonly bytes: Uint8Array };

/** Rust's `Ipv4Addr`: its 4 bytes in network order. */
export type Ipv4Addr = { readonly octets: Uint8Array };
/** Rust's `Ipv6Addr`: its 16 bytes in network order. */
export type Ipv6Addr = { readonly octets: Uint8Array };
/** Rust's `IpAddr`. */
export type IpAddr = { readonly tag: "V4"; readonly _0: Ipv4Addr } | { readonly tag: "V6"; readonly _0: Ipv6Addr };
/** Rust's `SocketAddrV4`. */
export type SocketAddrV4 = { readonly ip: Ipv4Addr; readonly port: number };
/** Rust's `SocketAddrV6`: with its flow label and scope. */
export type SocketAddrV6 = {
	readonly ip: Ipv6Addr;
	readonly port: number;
	readonly flowinfo: number;
	readonly scopeId: number;
};
/** Rust's `SocketAddr`. */
export type SocketAddr =
	| { readonly tag: "V4"; readonly _0: SocketAddrV4 }
	| { readonly tag: "V6"; readonly _0: SocketAddrV6 };

/** Where a reader's seek counts from, as Rust's `SeekFrom` does. */
export type SeekFrom = "Start" | "Current" | "End";

/**
 * Bytes Rust reads and seeks, as its `Read + Seek`, lent for the call it is passed to.
 * What either method throws reaches Rust as an `io::Error` of its message.
 */
export interface Reader {
	/** Read up to `buffer.length` bytes into `buffer`, returning how many: 0 only at the end. */
	read(buffer: Uint8Array): number;
	/**
	 * Move to `offset` from `from`, returning the position from the start. From `"Start"`,
	 * `offset` is a `u64`, else an `i64`.
	 */
	seek(offset: u64 | i64, from: SeekFrom): u64;
}

/** The value of a call into Rust's async API: a promise of its result, which `cancel` cancels. */
export type Call<T> = Promise<T> & {
	/** Cancel it in Rust unless it finished, losing nothing: it then rejects with `Cancelled`. */
	cancel(): void;
	/**
	 * Cancel it once `signal` aborts, at once if it already has, and stop listening to
	 * `signal` once it settles: it then rejects with `signal.reason`, as `fetch` does, where
	 * `cancel` rejects with `Cancelled`. Returns the same call.
	 */
	withSignal(signal: AbortSignal): Call<T>;
};

/** What a cancelled `Call` rejects with. */
export class Cancelled extends Error {
	constructor() {
		super("Cancelled");
		this.name = "Cancelled";
	}
}

/** A waker Rust returned: `wake` wakes its task through Rust, and disposing it drops it. */
export type Waker = { wake(): void; [Symbol.dispose](): void };

// Integers.

const TWO32 = 4294967296;

/** `v`, unless it is no integer from `min` through `max`, which throws naming `what`. */
export function int(v: number, min: number, max: number, what: string): number {
	if (Number.isInteger(v) && v >= min && v <= max) return v;
	throw new RangeError(`${v} is no ${what}`);
}

/** An `f32` as a number: a NaN of its own bits as `NaN`, which loses them. */
export function f32Number(v: f32): number {
	return typeof v === "number" ? v : NaN;
}

/** An `f64` as a number: a NaN of its own bits as `NaN`, which loses them. */
export function f64Number(v: f64): number {
	return typeof v === "number" ? v : NaN;
}

/** The `u64` of its halves, each a uint32. */
export function u64Of(hi: number, lo: number): u64 {
	return hi < 0x200000 ? hi * TWO32 + lo : ({ hi, lo } as U64Limbs);
}

/** The `i64` of its halves, `hi` an int32 and `lo` a uint32. */
export function i64Of(hi: number, lo: number): i64 {
	if (hi >= -0x200000 && hi < 0x200000) {
		const v = hi * TWO32 + lo;
		if (Number.isSafeInteger(v)) return v;
	}
	return { hi, lo } as I64Limbs;
}

/** A `u64`'s halves, `[hi, lo]`, each a uint32: one out of range throws. */
export function u64Halves(v: u64): [number, number] {
	if (typeof v === "number") {
		if (!Number.isSafeInteger(v) || v < 0) throw new RangeError(`${v} is no u64`);
		return [Math.floor(v / TWO32), v % TWO32];
	}
	// Each read once, so a getter's value is the one checked.
	const { hi, lo } = v;
	if (!(hi >= 0x200000 && hi <= 0xffffffff && Number.isInteger(hi) && lo >>> 0 === lo)) {
		throw new RangeError(`${JSON.stringify(v)} is no u64 in its one form`);
	}
	return [hi, lo];
}

/** An `i64`'s halves, `[hi, lo]`, `hi` an int32 and `lo` a uint32: one out of range throws. */
export function i64Halves(v: i64): [number, number] {
	if (typeof v === "number") {
		if (!Number.isSafeInteger(v)) throw new RangeError(`${v} is no i64`);
		const hi = Math.floor(v / TWO32);
		return [hi | 0, v - hi * TWO32];
	}
	const { hi, lo } = v;
	const safe = hi >= -0x200000 && hi < 0x200000 && Number.isSafeInteger(hi * TWO32 + lo);
	if (safe || hi !== (hi | 0) || lo >>> 0 !== lo) {
		throw new RangeError(`${JSON.stringify(v)} is no i64 in its one form`);
	}
	return [hi, lo];
}

/** A `u64` as the `bigint` a wasm `i64` takes. */
export function u64Big(v: u64): bigint {
	if (typeof v === "number" && Number.isSafeInteger(v) && v >= 0) return BigInt(v);
	const [hi, lo] = u64Halves(v);
	return BigInt.asIntN(64, (BigInt(hi) << 32n) | BigInt(lo));
}

/** An `i64` as the `bigint` a wasm `i64` takes. */
export function i64Big(v: i64): bigint {
	if (typeof v === "number" && Number.isSafeInteger(v)) return BigInt(v);
	const [hi, lo] = i64Halves(v);
	return (BigInt(hi) << 32n) | BigInt(lo);
}

/** The `u64` of what a wasm `i64` returned. */
export function u64OfBig(v: bigint): u64 {
	const u = BigInt.asUintN(64, v);
	return u <= 0x1fffffffffffffn ? Number(u) : u64Of(Number(u >> 32n), Number(u & 0xffffffffn));
}

/** The `i64` of what a wasm `i64` returned. */
export function i64OfBig(v: bigint): i64 {
	return v >= -0x1fffffffffffffn && v <= 0x1fffffffffffffn
		? Number(v)
		: i64Of(Number(v >> 32n), Number(BigInt.asUintN(32, v)));
}

/** A `u64` as a `bigint`, for printing or arithmetic. */
export function u64ToBig(v: u64): bigint {
	return BigInt.asUintN(64, u64Big(v));
}

/** An `i64` as a `bigint`. */
export function i64ToBig(v: i64): bigint {
	return i64Big(v);
}

/** A `u128` as a `bigint`. */
export function u128ToBig(v: u128): bigint {
	if (typeof v === "number") return BigInt(v);
	return (BigInt(v.hi) << 96n) | (BigInt(v.w2) << 64n) | (BigInt(v.w1) << 32n) | BigInt(v.lo);
}

/** An `i128` as a `bigint`. */
export function i128ToBig(v: i128): bigint {
	if (typeof v === "number") return BigInt(v);
	return (BigInt(v.hi) << 96n) | (BigInt(v.w2) << 64n) | (BigInt(v.w1) << 32n) | BigInt(v.lo);
}

/** The `u64` of a `bigint`, which throws outside its range. */
export function u64FromBig(v: bigint): u64 {
	if (v < 0n || v > 0xffffffffffffffffn) throw new RangeError(`${v} is no u64`);
	return u64OfBig(v);
}

/** The `i64` of a `bigint`, which throws outside its range. */
export function i64FromBig(v: bigint): i64 {
	if (v < -0x8000000000000000n || v > 0x7fffffffffffffffn) throw new RangeError(`${v} is no i64`);
	return i64OfBig(v);
}

/** The `u128` of a `bigint`, which throws outside its range. */
export function u128FromBig(v: bigint): u128 {
	if (v < 0n || v >> 128n !== 0n) throw new RangeError(`${v} is no u128`);
	if (v <= 0x1fffffffffffffn) return Number(v);
	const word = (n: bigint) => Number(BigInt.asUintN(32, v >> n));
	return { hi: word(96n), w2: word(64n), w1: word(32n), lo: word(0n) } as U128Limbs;
}

/** The `i128` of a `bigint`, which throws outside its range. */
export function i128FromBig(v: bigint): i128 {
	if (BigInt.asIntN(128, v) !== v) throw new RangeError(`${v} is no i128`);
	if (v >= -0x1fffffffffffffn && v <= 0x1fffffffffffffn) return Number(v);
	const word = (n: bigint) => Number(BigInt.asUintN(32, v >> n));
	return { hi: word(96n) | 0, w2: word(64n), w1: word(32n), lo: word(0n) } as I128Limbs;
}

/** The `i128` of its two's complement bits' 32-bit words, `hi` an int32 and the rest uint32s. */
export function i128Of(hi: number, w2: number, w1: number, lo: number): i128 {
	if (hi === 0 && w2 === 0 && w1 < 0x200000) return w1 * TWO32 + lo;
	if (hi === -1 && w2 === 0xffffffff && w1 >= 0xffe00000) {
		const v = (w1 - TWO32) * TWO32 + lo;
		if (Number.isSafeInteger(v)) return v;
	}
	return { hi, w2, w1, lo } as I128Limbs;
}

/**
 * An `i128`'s two's complement bits as 32-bit words, low first, each a uint32: one out of
 * range, or limbs of a safe integer, throws.
 */
export function i128Words(v: i128): [number, number, number, number] {
	if (typeof v === "number") {
		if (!Number.isSafeInteger(v)) throw new RangeError(`${v} is no i128`);
		const hi = Math.floor(v / TWO32);
		const sign = v < 0 ? 0xffffffff : 0;
		return [v - hi * TWO32, hi >>> 0, sign, sign];
	}
	// Each read once, so a getter's value is the one checked.
	const { hi, w2, w1, lo } = v;
	const words = [lo, w1, w2];
	if (hi !== (hi | 0) || !words.every((x) => x >>> 0 === x) || typeof i128Of(hi, w2, w1, lo) === "number") {
		throw new RangeError(`${JSON.stringify(v)} is no i128 in its one form`);
	}
	return [lo, w1, w2, hi >>> 0];
}

// Bytes.

/**
 * The runtime of the library whose buffer a `Bytes` lends, which reads and frees it: each
 * binding's own, which keeps what it needs of the buffer as `lent`. A binding runtime's only.
 */
export interface Lender {
	/** The byte at `i` of the buffer, an index in bounds. */
	at(lent: unknown, b: Bytes, i: number): number;
	/** A copy of the buffer's bytes from `from` up to `to`, in bounds, `from` no more than `to`. */
	slice(lent: unknown, b: Bytes, from: number, to: number): Uint8Array<ArrayBuffer>;
	/** Copy the buffer's bytes from `from` into all of `into`, in bounds, as `slice` would without the copy it makes. */
	copyInto?(lent: unknown, b: Bytes, from: number, into: Uint8Array): void;
	/** An independent owner of the same buffer. */
	clone(lent: unknown, b: Bytes): Bytes;
	/** Free the buffer: its `Bytes` is disposed, and no call holds it. */
	free(lent: unknown, b: Bytes): void;
}

// Taken at load, before any caller's code can replace them.
const U8 = Uint8Array;
// `set`, which copies a typed array's bytes at once and runs no JavaScript, as `slice`'s
// species lookup would.
const setInto = Function.prototype.call.bind(U8.prototype.set) as (into: Uint8Array, from: Uint8Array, at?: number) => void;
const typedArray = Object.getPrototypeOf(U8.prototype) as object;
const bufferOf = Function.prototype.call.bind(Object.getOwnPropertyDescriptor(typedArray, "buffer")!.get!) as (
	v: Uint8Array,
) => ArrayBuffer;
const offsetOf = Function.prototype.call.bind(Object.getOwnPropertyDescriptor(typedArray, "byteOffset")!.get!) as (
	v: Uint8Array,
) => number;
const lengthOf = Function.prototype.call.bind(Object.getOwnPropertyDescriptor(typedArray, "length")!.get!) as (
	v: Uint8Array,
) => number;
// An `ArrayBuffer`'s length, which throws for a `SharedArrayBuffer`.
const unsharedLength = Function.prototype.call.bind(Object.getOwnPropertyDescriptor(ArrayBuffer.prototype, "byteLength")!.get!) as (
	v: ArrayBuffer,
) => number;
// "Uint8Array" for a `Uint8Array` of any realm, whatever its prototype, and else no string.
const kindOf = Function.prototype.call.bind(Object.getOwnPropertyDescriptor(typedArray, Symbol.toStringTag)!.get!) as (
	v: unknown,
) => string | undefined;

/** A `slice` bound: `v` as an integer, from the end of `length` where negative, or `missing`. */
function clamp(v: number | undefined, missing: number, length: number): number {
	if (v === undefined) return missing;
	const i = Math.trunc(+v) || 0;
	return i < 0 ? Math.max(length + i, 0) : Math.min(i, length);
}

// The key only `bytesMade` holds, and the private fields' accessors, which only the binding
// runtimes reach.
const minting: unique symbol = Symbol("minting");
let bytesMade: (lender: Lender | undefined, lent: unknown, length: number, copy: Uint8Array | undefined) => Bytes;
let bytesArgOf: (b: Bytes, lender: Lender, hold: boolean) => unknown;
let bytesReleaser: (b: Bytes, lender: Lender) => void;
let bytesOpenOf: (v: unknown, lender: Lender) => unknown;
let bytesIsClosed: (b: Bytes) => boolean;
let bytesLentOf: (b: Bytes) => boolean;
let bytesCopyOf: (b: Bytes) => Uint8Array | undefined;
// Copy `b`'s bytes from `from` into all of `into`, in bounds: once, where its lender copies into.
let bytesCopyInto: (b: Bytes, from: number, into: Uint8Array) => void;
// `b`'s length, which no own `length` a caller defines changes.
let bytesLength: (b: Bytes) => number;

/**
 * Immutable bytes made by `bytes(data)` or returned by Rust, including inside values.
 * `slice()` copies them into a `Uint8Array`, `at(i)` reads one, and `clone()` shares the
 * bytes with an independent lifetime. A lend passes back to the same library without a
 * copy. Short buffers, callbacks' borrows, and transfers between libraries use copies.
 * Dispose with `using` or leave cleanup to the collector. A read after disposing throws.
 * No view of Rust's buffer reaches a
 * caller: it would outlive the buffer, and write what other owners of the bytes read.
 */
export class Bytes {
	// How many bytes it holds, private so that no caller's write reaches what Rust reads.
	readonly #length: number;
	// The runtime that lent Rust's buffer and what it keeps of it, or none for a copy.
	readonly #lender: Lender | undefined;
	readonly #lent: unknown;
	// A copy's bytes, a view only `bytesArg` and `bytesCopy` hand out, so a write through it
	// reaches the caller's own value alone: a call copies them again as it reads them.
	readonly #copy: Uint8Array | undefined;
	/** The owner's hold until disposed, and one for each call viewing Rust's buffer. */
	#h = 1;
	#closed = false;

	private constructor(key: symbol, lender: Lender | undefined, lent: unknown, length: number, copy: Uint8Array | undefined) {
		if (key !== Bytes.#minting) throw new TypeError("only Rust makes bytes it returned");
		this.#lender = lender;
		this.#lent = lent;
		this.#length = length;
		this.#copy = copy;
	}

	/** How many bytes it holds. */
	get length(): number {
		return this.#length;
	}

	/** The byte at `index`, from the end where it is negative, as `Uint8Array`'s `at`. */
	at(index: number): number | undefined {
		// Converted first, so a `valueOf` that disposes these bytes finds them closed.
		let i = Math.trunc(index) || 0;
		if (this.#closed) throw new Error("Bytes is closed");
		if (i < 0) i += this.#length;
		if (i < 0 || i >= this.#length) return undefined;
		return this.#lender === undefined ? this.#copy![i] : this.#lender.at(this.#lent, this, i);
	}

	/** A copy of the bytes from `start` up to `end`, as `Uint8Array`'s `slice`. */
	slice(start?: number, end?: number): Uint8Array<ArrayBuffer> {
		// Converted first, as `at`'s index is.
		const from = clamp(start, 0, this.#length);
		const to = Math.max(clamp(end, this.#length, this.#length), from);
		if (this.#closed) throw new Error("Bytes is closed");
		return this.#sliced(from, to);
	}

	// A copy of the bytes from `from` up to `to`, of bytes not yet disposed.
	#sliced(from: number, to: number): Uint8Array<ArrayBuffer> {
		if (this.#lender === undefined) {
			// Copied by `U8` and `set` alone, which run no JavaScript, so no caller's code
			// sees the copy's view.
			const copy = this.#copy!;
			const out = new U8(to - from);
			setInto(out, new U8(bufferOf(copy), offsetOf(copy) + from, to - from));
			return out;
		}
		// A lender's copy may run JavaScript, such as a species lookup: a hold keeps Rust's
		// buffer until it returns.
		this.#h++;
		try {
			return this.#lender.slice(this.#lent, this, from, to);
		} finally {
			this.#release();
		}
	}

	/** Share the same immutable bytes with an independently disposable owner. */
	clone(): Bytes {
		if (this.#closed) throw new Error("Bytes is closed");
		if (this.#lender === undefined) return bytesMade(undefined, undefined, this.#length, this.#copy);
		this.#h++;
		try {
			return this.#lender.clone(this.#lent, this);
		} finally {
			this.#release();
		}
	}

	/** Each byte in turn, each read as `at` reads it. */
	*[Symbol.iterator](): IterableIterator<number> {
		for (let i = 0; i < this.#length; i++) yield this.at(i)!;
	}

	/** Free Rust's buffer, once no call views it; again, it does nothing. */
	[Symbol.dispose](): void {
		if (this.#closed) return;
		this.#closed = true;
		this.#release();
	}

	#release(): void {
		if (--this.#h === 0) this.#lender?.free(this.#lent, this);
	}

	// The key, whose initializer hands out the accessors.
	static #minting = (() => {
		bytesMade = (lender, lent, length, copy) => new Bytes(minting, lender, lent, length, copy);
		bytesArgOf = (b, lender, hold) => {
			// A read without a hold is the call's own, which took its hold first, so disposing
			// since closes nothing it reads.
			if (hold && b.#closed) throw new Error("Bytes is closed");
			if (b.#lender === undefined) return b.#copy;
			if (b.#lender !== lender) {
				// Another library's buffer, whose address means nothing to this one, as another
				// web instance's memory is not this one's: a copy, which no call holds, so
				// disposed bytes throw even without `hold`. Its lender still frees the buffer.
				if (b.#closed) throw new Error("Bytes is closed");
				return b.#sliced(0, b.#length);
			}
			if (hold) b.#h++;
			return b.#lent;
		};
		bytesOpenOf = (v, lender) => {
			if (!isObject(v) || !(#h in v)) return undefined;
			const b = v as Bytes;
			if (b.#closed) throw new Error("Bytes is closed");
			if (b.#lender === undefined) return b.#copy;
			return b.#lender === lender ? b.#lent : b.#sliced(0, b.#length);
		};
		bytesReleaser = (b, lender) => {
			// Only the lender's runtime, and only a hold it took: the last one frees Rust's buffer.
			if (b.#lender === undefined || b.#lender !== lender) throw new Error("Bytes is no buffer this library lent");
			if (b.#h <= (b.#closed ? 0 : 1)) throw new Error("Bytes has no hold to release");
			b.#release();
		};
		bytesIsClosed = (b) => b.#closed;
		bytesLentOf = (b) => b.#lender !== undefined;
		bytesCopyOf = (b) => {
			if (b.#lender !== undefined) return undefined;
			if (b.#closed) throw new Error("Bytes is closed");
			return b.#copy;
		};
		bytesLength = (b) => b.#length;
		bytesCopyInto = (b, from, into) => {
			if (b.#closed) throw new Error("Bytes is closed");
			const n = lengthOf(into);
			if (b.#lender === undefined) {
				const copy = b.#copy!;
				setInto(into, new U8(bufferOf(copy), offsetOf(copy) + from, n));
			} else if (b.#lender.copyInto !== undefined) {
				// Held as `#sliced` holds it, as the lender's copy may run JavaScript.
				b.#h++;
				try {
					b.#lender.copyInto(b.#lent, b, from, into);
				} finally {
					b.#release();
				}
			} else {
				setInto(into, b.#sliced(from, from + n));
			}
		};
		return minting;
	})();
}

/** Make immutable bytes from a copy of `data`. */
export function bytes(data: Uint8Array): Bytes {
	const copy = copyOf(data, "bytes");
	return bytesMade(undefined, undefined, copy.length, copy);
}

/** A binding runtime's only: `length` bytes of Rust's buffer `lender` lends, keeping `lent` of it. */
export function bytesFromLender(lender: Lender, lent: unknown, length: number): Bytes {
	return bytesMade(lender, lent, length, undefined);
}

/** A binding runtime's only: bytes copied out of Rust's buffer, `copy`, a view no other holds. */
export function bytesFromCopy(copy: Uint8Array): Bytes {
	// Read through the intrinsics, which no caller's prototype or getter changes.
	if (kindOf(copy) !== "Uint8Array") throw new TypeError("a copy of bytes is a Uint8Array");
	return bytesMade(undefined, undefined, lengthOf(copy), copy);
}

/**
 * A binding runtime's only: what a call into `lender`'s library reads of `b`: what `lender`
 * keeps of Rust's buffer it lent, else a `Uint8Array`, a copy's view or a copy of the buffer
 * another library lent. With `hold`, it throws if `b` is closed, and `lender`'s buffer stays
 * until [bytesRelease]. Named apart from ABI 1's `bytesRead`, whose runtimes take what any
 * lent bytes read as their own buffer, so one paired with this package fails at import
 * rather than pass Rust another library's copy as an address.
 */
export function bytesArg(b: Bytes, lender: Lender, hold: boolean): unknown {
	return bytesArgOf(b, lender, hold);
}

/** A binding runtime's only: give back a hold [bytesArg] took of what `lender` lent. */
export function bytesRelease(b: Bytes, lender: Lender): void {
	bytesReleaser(b, lender);
}

/** A binding runtime's only: whether `b` is Rust's buffer some library lent in place, rather than a copy. */
export function bytesIsLent(b: Bytes): boolean {
	return bytesLentOf(b);
}

/** A binding runtime's only: whether `b` is disposed. */
export function bytesClosed(b: Bytes): boolean {
	return bytesIsClosed(b);
}

/** A binding runtime's only: a copy's view, throwing if it is closed, or none for Rust's lent buffer. */
export function bytesCopy(b: Bytes): Uint8Array | undefined {
	return bytesCopyOf(b);
}

// Checked values: text, `char`, and `NonZero`, each checked once, as it is made, so no call
// taking one checks it again. Each holds what it checked in a private field that only this
// module reads, so neither a caller's write nor a stand-in object, such as a `Proxy`, passes
// for one.

// Taken at load, as `U8` is, so no caller's replacement changes what a check sees.
const wellFormed = Function.prototype.call.bind(String.prototype.isWellFormed) as (v: string) => boolean;
// Worklets can run numeric calls without either text codec. Capture available
// intrinsics before callers can replace them, but allocate codecs only on use.
const Encoder = globalThis.TextEncoder;
const Decoder = globalThis.TextDecoder;
const encode = Encoder?.prototype.encode;
const decode = Decoder?.prototype.decode;
let encoder: TextEncoder | undefined;
let loose: TextDecoder | undefined;
let decoder: TextDecoder | undefined;
const includes = Function.prototype.call.bind(String.prototype.includes) as (v: string, part: string) => boolean;

/**
 * The text of `utf8`, which throws a `TypeError` unless it is UTF-8: what is not decodes
 * loosely to at least one U+FFFD, so only text holding one decodes again, strictly.
 */
function utf8Text(utf8: Uint8Array): string {
	if (!Decoder) throw new Error("decoding UTF-8 requires TextDecoder");
	// Keep a leading U+FEFF. Only a replacement character needs the slower fatal decoder.
	loose ??= new Decoder("utf-8", { ignoreBOM: true });
	const text = decode.call(loose, utf8);
	if (!includes(text, "\ufffd")) return text;
	decoder ??= new Decoder("utf-8", { fatal: true, ignoreBOM: true });
	return decode.call(decoder, utf8);
}
const fromCodePoint = String.fromCodePoint;
const codePointAt = Function.prototype.call.bind(String.prototype.codePointAt) as (
	v: string,
	at: number,
) => number | undefined;
const freeze = Object.freeze;

/** A copy of `v`'s bytes, through the intrinsics, which throws unless it is a `Uint8Array`. */
function copyOf(v: Uint8Array, what: string): Uint8Array<ArrayBuffer> {
	if (kindOf(v) !== "Uint8Array") throw new TypeError(`${what} is a Uint8Array`);
	const out = new U8(lengthOf(v));
	setInto(out, v);
	return out;
}

// The key only the checked classes' makers hold, and their private fields' accessors.
const checked: unique symbol = Symbol("checked");
let strMade: (utf8: Uint8Array<ArrayBuffer>, text: string) => Str;
let strUtf8Of: (s: Str) => Uint8Array<ArrayBuffer>;
let staticStrBytesOf: (v: StaticStr) => Uint8Array<ArrayBuffer>;
let staticBytesOf: (v: StaticBytes) => Uint8Array<ArrayBuffer>;
let charMade: (code: number) => Char;
let charCodeOf: (c: Char) => number;
let nonZeroMade: <T extends Integer>(v: T) => NonZero<T>;
let nonZeroOf: <T extends Integer>(n: NonZero<T>) => T;

/**
 * Rust's text, a `String` or a `&str`: its UTF-8, checked once as it is made, by
 * [str] of a string, which throws for a lone surrogate, which UTF-8 has no form of, or by
 * [strFromUtf8] of bytes, which throws unless they are UTF-8. So a call taking one copies
 * its bytes into Rust with no check or encoding in JavaScript; Rust's shared glue still
 * checks them. No caller gets a view of the bytes one holds, so every `Str` is UTF-8.
 * `toString()` gives the string, and `utf8()` a copy of its bytes. Two compare
 * as Rust's text does only by their strings: as objects, `===` compares their identity. A
 * private field crosses no `postMessage`, so send `String(s)` or `s.utf8()` to a worker.
 */
export class Str {
	// A view no caller holds, so no write of theirs reaches what Rust reads.
	readonly #utf8: Uint8Array<ArrayBuffer>;
	// Its string, which checking its UTF-8 decoded.
	readonly #text: string;

	private constructor(key: symbol, utf8: Uint8Array<ArrayBuffer>, text: string) {
		if (key !== checked) throw new TypeError("a Str is made by std.str or std.strFromUtf8");
		this.#utf8 = utf8;
		this.#text = text;
	}

	/** Its text as a string. */
	toString(): string {
		return this.#text;
	}

	/** Its text, as `JSON.stringify` writes it. */
	toJSON(): string {
		return this.toString();
	}

	/** A copy of its UTF-8. */
	utf8(): Uint8Array<ArrayBuffer> {
		return copyOf(this.#utf8, "a Str's UTF-8");
	}

	static {
		strMade = (utf8, text) => new Str(checked, utf8, text);
		strUtf8Of = (s) => {
			if (!isObject(s) || !(#utf8 in s)) throw new TypeError(`${shown(s)} is no std.Str: make one with std.str`);
			return s.#utf8;
		};
	}
}

/** The `Str` of `text`, which throws a `RangeError` where it holds a lone surrogate, which no Rust text does. */
export function str(text: string): Str {
	if (typeof text !== "string") throw new TypeError(`${shown(text)} is no string`);
	if (!wellFormed(text)) throw new RangeError("a string holds a lone surrogate, which no Rust text does");
	if (!Encoder) throw new Error("encoding UTF-8 requires TextEncoder");
	encoder ??= new Encoder();
	return strMade(encode.call(encoder, text), text);
}

/** The `Str` of a copy of `utf8`, which throws a `TypeError` unless it is UTF-8. */
export function strFromUtf8(utf8: Uint8Array): Str {
	const copy = copyOf(utf8, "a Str's UTF-8");
	// Decoding `utf8` rather than the copy skips the cost Node puts on decoding a new small
	// array, which V8 then moves off its heap. Only another thread could write `utf8` between
	// the decode and the copy, so a shared one's copy is what decodes.
	let shared = false;
	try {
		unsharedLength(bufferOf(utf8));
	} catch {
		shared = true;
	}
	return strMade(copy, utf8Text(shared ? copy : utf8));
}

/** The length of `s`'s UTF-8, in bytes, throwing a `TypeError` unless `s` is a `Str`. */
export function strUtf8Length(s: Str): number {
	return lengthOf(strUtf8Of(s));
}

/**
 * Copy `s`'s UTF-8 into `into` at `at`, as a binding copies it into Rust, throwing a
 * `TypeError` unless `s` is a `Str` and a `RangeError` for an offset that is no
 * non-negative integer or where it does not fit. Nothing gets
 * a view of the bytes `s` holds, so every `Str` stays UTF-8.
 */
export function strUtf8Into(s: Str, into: Uint8Array, at: number): void {
	copyInto(strUtf8Of(s), into, at);
}

function copyInto(bytes: Uint8Array, into: Uint8Array, at: number): void {
	if (kindOf(into) !== "Uint8Array") throw new TypeError("expected a Uint8Array destination");
	if (!Number.isSafeInteger(at) || at < 0) throw new RangeError(`${shown(at)} is no offset`);
	setInto(into, bytes, at);
}

/** Text to intern permanently in each export that receives it. */
export class StaticStr {
	readonly #bytes: Uint8Array<ArrayBuffer>;

	constructor(text: string | Str) {
		this.#bytes = strUtf8Of(typeof text === "string" ? str(text) : text);
	}

	static {
		staticStrBytesOf = (v) => {
			if (!isObject(v) || !(#bytes in v)) throw new TypeError(`${shown(v)} is no std.StaticStr`);
			return v.#bytes;
		};
	}
}

/** A binding runtime's only: the byte length of a StaticStr snapshot. */
export function staticStrLength(v: StaticStr): number {
	return lengthOf(staticStrBytesOf(v));
}

/** A binding runtime's only: copy a StaticStr snapshot into Rust memory. */
export function staticStrInto(v: StaticStr, into: Uint8Array, at: number): void {
	copyInto(staticStrBytesOf(v), into, at);
}

/** An immutable byte snapshot to intern permanently in each receiving export. */
export class StaticBytes {
	readonly #bytes: Uint8Array<ArrayBuffer>;

	constructor(bytes: Uint8Array) {
		this.#bytes = copyOf(bytes, "StaticBytes");
	}

	static {
		staticBytesOf = (v) => {
			if (!isObject(v) || !(#bytes in v)) throw new TypeError(`${shown(v)} is no std.StaticBytes`);
			return v.#bytes;
		};
	}
}

/** A binding runtime's only: the byte length of a StaticBytes snapshot. */
export function staticBytesLength(v: StaticBytes): number {
	return lengthOf(staticBytesOf(v));
}

/** A binding runtime's only: copy a StaticBytes snapshot into Rust memory. */
export function staticBytesInto(v: StaticBytes, into: Uint8Array, at: number): void {
	copyInto(staticBytesOf(v), into, at);
}

/** Whether `v` is an object, which a private field's `in` takes: it throws for anything else. */
function isObject(v: unknown): v is object {
	return v !== null && (typeof v === "object" || typeof v === "function");
}

/** `v` as an error names it: an object as `an object`, so no getter of its runs. */
function shown(v: unknown): string {
	if (typeof v === "string") return JSON.stringify(v);
	return v !== null && (typeof v === "object" || typeof v === "function") ? "an object" : String(v);
}

/** Whether `v` is a Unicode scalar value, a code point but a surrogate's. */
function scalar(v: number): boolean {
	return Number.isInteger(v) && v >= 0 && v <= 0x10ffff && (v < 0xd800 || v > 0xdfff);
}

/**
 * Rust's `char`: a Unicode scalar value, checked once as it is made, by [char] of a string of
 * one, or by [charCode] of its code point. `codePoint` gives the number, and `toString()` the
 * string of one. As objects, `===` compares their identity.
 */
export class Char {
	readonly #code: number;

	private constructor(key: symbol, code: number) {
		if (key !== checked) throw new TypeError("a Char is made by std.char or std.charCode");
		this.#code = code;
	}

	/** Its code point. */
	get codePoint(): number {
		return this.#code;
	}

	/** Its string, of the one code point. */
	toString(): string {
		return fromCodePoint(this.#code);
	}

	/** Its string, as `JSON.stringify` writes it. */
	toJSON(): string {
		return this.toString();
	}

	static {
		charMade = (code) => new Char(checked, code);
		charCodeOf = (c) => {
			if (!isObject(c) || !(#code in c)) throw new TypeError(`${shown(c)} is no std.Char: make one with std.${typeof c === "number" ? "charCode" : "char"}`);
			return c.#code;
		};
	}
}

/**
 * The `Char` of `text`, a string of exactly one Unicode scalar value, which throws a
 * `RangeError` for anything else: an empty string, more than one, or a lone surrogate.
 */
export function char(text: string): Char {
	if (typeof text !== "string") throw new TypeError(`${shown(text)} is no string`);
	const code = codePointAt(text, 0);
	// One code point, and not a surrogate's half: a pair's is past 0xffff, two units long.
	if (code === undefined || text.length !== (code > 0xffff ? 2 : 1) || !scalar(code)) {
		throw new RangeError(`${shown(text)} is no one char`);
	}
	return charMade(code);
}

/** The `Char` of the code point `code`, which throws a `RangeError` unless it is a Unicode scalar value. */
export function charCode(code: number): Char {
	if (typeof code !== "number" || !scalar(code)) throw new RangeError(`${shown(code)} is no char`);
	return charMade(code);
}

/** A binding runtime's only: the code point `c` holds, throwing a `TypeError` unless it is a `Char`. */
export function charOf(c: Char): number {
	return charCodeOf(c);
}

/** Any of Rust's integers, as it crosses. */
type Integer = number | u64 | i64 | u128 | i128;

/**
 * Rust's `NonZero<T>` of an integer: one that is not zero, checked once as [nonZero] makes
 * it, which also takes a copy of limbs, so no later write or getter changes it. Its width is
 * checked where a call takes it, as any integer's is. `value` gives the integer. As objects,
 * `===` compares their identity.
 */
export class NonZero<T extends Integer> {
	readonly #value: T;

	private constructor(key: symbol, value: T) {
		if (key !== checked) throw new TypeError("a NonZero is made by std.nonZero");
		this.#value = value;
	}

	/** Its integer. */
	get value(): T {
		return this.#value;
	}

	/** Its integer in decimal. */
	toString(): string {
		const v: Integer = this.#value;
		if (typeof v === "number") return String(v);
		// `hi` an int32 for a signed integer and a uint32 for an unsigned one: either way the
		// value of its two's complement bits, as the type's own conversion gives it.
		if ("w2" in v) return String((BigInt(v.hi) << 96n) | (BigInt(v.w2) << 64n) | (BigInt(v.w1) << 32n) | BigInt(v.lo));
		return String((BigInt(v.hi) << 32n) | BigInt(v.lo));
	}

	/** Its integer, as `JSON.stringify` writes it: limbs as their object. */
	toJSON(): T {
		return this.#value;
	}

	static {
		nonZeroMade = (v) => new NonZero(checked, v);
		nonZeroOf = <T extends Integer>(n: NonZero<T>): T => {
			if (!isObject(n) || !(#value in n)) throw new TypeError(`${shown(n)} is no std.NonZero: make one with std.nonZero`);
			return n.#value;
		};
	}
}

/** Whether `v` is an integer, a number's. */
function integral(v: unknown): v is number {
	return typeof v === "number" && Number.isInteger(v);
}

/**
 * The `NonZero` of `v`, which throws a `RangeError` for zero or for what is no integer: of
 * limbs, a copy of their words, each read once, so a getter's value is the one kept. A
 * number's is a `NonZero<number>`, not of its literal type, so a variable holds another.
 */
export function nonZero(v: number): NonZero<number>;
export function nonZero<T extends Integer>(v: T): NonZero<T>;
export function nonZero<T extends Integer>(v: T): NonZero<T> {
	if (typeof v === "number") {
		if (v === 0 || !Number.isInteger(v)) throw new RangeError(`${shown(v)} is no NonZero`);
		return nonZeroMade(v);
	}
	if (v === null || typeof v !== "object") throw new RangeError(`${shown(v)} is no NonZero`);
	const limbs: Integer = v;
	let copy: Integer;
	if ("w2" in limbs) {
		const { hi, w2, w1, lo } = limbs;
		if (!(integral(hi) && integral(w2) && integral(w1) && integral(lo)) || (hi === 0 && w2 === 0 && w1 === 0 && lo === 0)) {
			throw new RangeError(`${JSON.stringify({ hi, w2, w1, lo })} is no NonZero`);
		}
		copy = freeze({ hi, w2, w1, lo }) as U128Limbs;
	} else {
		const { hi, lo } = limbs;
		if (!(integral(hi) && integral(lo)) || (hi === 0 && lo === 0)) {
			throw new RangeError(`${JSON.stringify({ hi, lo })} is no NonZero`);
		}
		copy = freeze({ hi, lo }) as U64Limbs;
	}
	return nonZeroMade(copy as T);
}

/** A binding runtime's only: the integer `n` holds, throwing a `TypeError` unless it is a `NonZero`. */
export function nonZeroGet<T extends Integer>(n: NonZero<T>): T {
	return nonZeroOf(n);
}

// How Node, Bun, and Deno print each, which would show an empty object of private fields:
// as the call that makes it again.
for (const [type, made] of [
	[Str, (v: Str) => `std.str(${JSON.stringify(String(v))})`],
	[Char, (v: Char) => `std.charCode(0x${v.codePoint.toString(16)})`],
	[NonZero, (v: NonZero<Integer>) => `std.nonZero(${JSON.stringify(v.value)})`],
] as const) {
	for (const key of ["nodejs.util.inspect.custom", "Deno.customInspect"]) {
		Object.defineProperty(type.prototype, Symbol.for(key), {
			value(this: never) {
				return (made as (v: unknown) => string)(this);
			},
		});
	}
}

// Statuses.

const STATUSES = [
	"a handle's value was moved out",
	"a handle is borrowed exclusively",
	"a handle is already borrowed",
	"a handle is borrowed on another thread",
	"a handle a call lent is borrowed exclusively or moved out, or a shared borrow is used as a &mut one",
	"a handle or borrow lent from another is invalid, as the other was borrowed exclusively, moved out, or freed since: get it from the other again",
	"a value that is not Send is used on another thread than the one that made it",
];

/**
 * A binding runtime's only: the error of the call `what`, which failed a run-time check with
 * status `n`, naming `holder`, what holds the borrow it met, if known.
 */
export function statusError(n: number, what: string, holder?: string): Error {
	const by = holder === undefined ? "" : ` by ${holder}`;
	return new Error(`${what}: ${STATUSES[n - 1] ?? "an unknown status"}${by}`);
}

// Futures.

/** Returns the object it is given, so a class extending it adds its private fields to that object. */
class Existing {
	constructor(object: object) {
		return object;
	}
}

/**
 * What a binding keeps of a call, in the promise's own private fields: a `WeakMap` of every
 * call costs ten times as much, and each collection walks it.
 */
class Registration extends Existing {
	/** The original cancellation, which rejects the call with the reason it is given: [noop] of one made settled. */
	readonly #cancel: (reason: unknown) => void;
	/** What the call undoes as it settles, its signals' cancels: none once it has. */
	#undos: (() => void)[] | undefined;

	constructor(call: Promise<unknown>, cancel: (reason: unknown) => void) {
		super(call);
		this.#cancel = cancel;
		this.#undos = cancel === noop ? undefined : [];
	}

	static cancelOf(call: Promise<unknown>): ((reason: unknown) => void) | undefined {
		return isObject(call) && #cancel in call ? (call as unknown as Registration).#cancel : undefined;
	}

	static undosOf(call: Promise<unknown>): (() => void)[] | undefined {
		return (call as unknown as Registration).#undos;
	}

	static settle(call: Promise<unknown>): void {
		const registration = call as unknown as Registration;
		const undos = registration.#undos;
		registration.#undos = undefined;
		if (undos !== undefined) for (const undo of undos) undo();
	}
}

// Worklets may lack the signal APIs. Only withSignal needs the brand-checking getters.
function signalMethods() {
	if (typeof AbortSignal === "undefined" || typeof EventTarget === "undefined") {
		throw new Error("withSignal requires AbortSignal and EventTarget");
	}
	const aborted = Object.getOwnPropertyDescriptor(AbortSignal.prototype, "aborted")!.get!;
	const reason = Object.getOwnPropertyDescriptor(AbortSignal.prototype, "reason")!.get!;
	return {
		abortedOf: (signal: AbortSignal): boolean => aborted.call(signal),
		reasonOf: (signal: AbortSignal): unknown => reason.call(signal),
		listen: EventTarget.prototype.addEventListener,
		unlisten: EventTarget.prototype.removeEventListener,
	};
}
let signalOps: ReturnType<typeof signalMethods> | undefined;
// Each signal a pending call listens to: its one listener and the cancels it runs, so a signal
// shared by many calls holds one listener, not one per call.
const watched = new WeakMap<AbortSignal, { readonly cancels: Set<(reason: unknown) => void>; readonly abort: () => void }>();

function withSignal<T>(this: Call<T>, signal: AbortSignal): Call<T> {
	const cancel = Registration.cancelOf(this);
	const { abortedOf, reasonOf, listen, unlisten } = (signalOps ??= signalMethods());
	const aborted = abortedOf(signal);
	if (cancel === undefined) throw new TypeError("withSignal is a std.Call's");
	// A call ready or failed at its first poll has settled: nothing to cancel or listen for.
	if (cancel === noop) return this;
	// Settled already: the runtime ran its undos, so no listener is added after them.
	const undos = Registration.undosOf(this);
	if (undos === undefined) return this;
	if (aborted) {
		cancel(reasonOf(signal));
		return this;
	}
	let watch = watched.get(signal);
	if (watch === undefined) {
		const cancels = new Set<(reason: unknown) => void>();
		const abort = () => {
			watched.delete(signal);
			const reason = reasonOf(signal);
			for (const each of [...cancels]) each(reason);
		};
		watch = { cancels, abort };
		watched.set(signal, watch);
		listen.call(signal, "abort", abort, { once: true });
	}
	const { cancels, abort } = watch;
	cancels.add(cancel);
	undos.push(() => {
		cancels.delete(cancel);
		if (cancels.size === 0 && watched.get(signal) === watch) {
			watched.delete(signal);
			unlisten.call(signal, "abort", abort);
		}
	});
	return this;
}

function noop(): void {}

// Cancel `call` with `Cancelled` unless it settled.
function cancelOf(call: Promise<unknown>, cancel: (reason: unknown) => void): () => void {
	return () => {
		if (Registration.undosOf(call) !== undefined) cancel(new Cancelled());
	};
}

/**
 * A binding runtime's only: install a pending call's cancellation, which rejects it with
 * the reason it is given (`Cancelled` from `cancel`, `signal.reason` from `withSignal`),
 * and keep the original closure. The runtime calls what it returns as the call settles,
 * however it settles, which stops it listening to its signals.
 */
export function registerCall(call: Call<unknown>, cancel: (reason: unknown) => void): () => void {
	new Registration(call, cancel);
	call.cancel = cancel === noop ? noop : cancelOf(call, cancel);
	call.withSignal = withSignal;
	return cancel === noop ? noop : () => Registration.settle(call);
}

/** A binding runtime's only: a call's original cancellation, from any binding runtime. */
export function callCancel(promise: Promise<unknown>): (() => void) | undefined {
	const cancel = Registration.cancelOf(promise);
	return cancel === undefined ? undefined : cancelOf(promise, cancel);
}

/** The `Call` of a future ready at its first poll, with `value`. */
export function ready<T>(value: T): Call<T> {
	const promise = Promise.resolve(value) as Call<T>;
	// `value` itself, if it is a promise, whose own registration, if any, stays.
	if (Registration.cancelOf(promise) === undefined) registerCall(promise, noop);
	return promise;
}

/** The `Call` of a future whose first poll failed with `error`. */
export function failed<T>(error: unknown): Call<T> {
	const promise = Promise.reject(error) as Call<T>;
	registerCall(promise, noop);
	return promise;
}

// Checked Rust borrows over `std_ref`: nominal variance brands (`Owned<T> <: RefMut<T> <: Ref<T>`,
// covariant `Slice<out T>` vs invariant `SliceMut<in out T>`), `ReadonlyBytes`, strict `StrRef`
// (`Ref<str>`), and `DeepReadonly<T>`.

declare const refBrand: unique symbol;
declare const refMutBrand: unique symbol;
declare const ownedBrand: unique symbol;
declare const sliceBrand: unique symbol;
declare const sliceMutBrand: unique symbol;
declare const strBrand: unique symbol;
declare const fixedLenBrand: unique symbol;
declare const rustTagBrand: unique symbol;

/**
 * Nominally brands a borrow referent `T` with its exact Rust ABI tag `Tag`, preventing
 * structurally compatible TypeScript types (such as `number` for `u8`/`u32` or field-compatible
 * records) from crossing as mismatched `std_ref` pointers.
 */
export type Tagged<T, Tag extends string> = T & { readonly [rustTagBrand]: Tag };

/** Rust's unsized UTF-8 text `str`, the referent of `StrRef` (`Ref<str>`), distinct from owned `Str`. */
export interface str {
	readonly [strBrand]: "str";
}

/** Rust's fixed-size array `[T; N]` as a borrow referent, distinct from slices and `Vec<T>`. */
export type FixedArray<T, N extends number> = readonly T[] & {
	readonly [fixedLenBrand]: N;
};

/**
 * Recursively marks every property and array of `T` as `readonly`, leaving branded handles,
 * primitives, typed arrays, and std value classes untouched.
 */
export type DeepReadonly<T> = T extends
	| string
	| number
	| boolean
	| bigint
	| symbol
	| undefined
	| null
	| ((...args: never[]) => unknown)
	| U64Limbs
	| I64Limbs
	| U128Limbs
	| I128Limbs
	| F32Nan
	| F64Nan
	| Str
	| Char
	| Bytes
	| NonZero<Integer>
	| Ref<unknown>
	| Uint8Array
	| Int8Array
	| Uint16Array
	| Int16Array
	| Uint32Array
	| Int32Array
	| BigUint64Array
	| BigInt64Array
	| Float32Array
	| Float64Array
	? T
	: T extends ReadonlyMap<infer K, infer V>
		? ReadonlyMap<DeepReadonly<K>, DeepReadonly<V>>
		: T extends ReadonlySet<infer V>
			? ReadonlySet<DeepReadonly<V>>
			: T extends readonly [infer H, ...infer Rest]
				? readonly [DeepReadonly<H>, ...DeepReadonly<Rest>]
				: T extends readonly (infer U)[]
					? readonly DeepReadonly<U>[]
					: { readonly [K in keyof T]: DeepReadonly<T[K]> };

/**
 * A shared Rust borrow `&T`, covariant in `T` (`Owned<T> <: RefMut<T> <: Ref<T>`).
 * Every Rust call checks the borrow's liveness, aliasing, and thread affinity.
 */
export interface Ref<out T> {
	readonly [refBrand]: () => T;
}

/**
 * An exclusive Rust borrow `&mut T`, invariant in `T`.
 * A `RefMut<T>` is a subtype of `Ref<T>` and reborrows directly where `&T` is expected.
 */
export interface RefMut<in out T> extends Ref<T> {
	readonly [refMutBrand]: (value: T) => T;
}

/**
 * An owned Rust handle `T` (`Owned<T> <: RefMut<T> <: Ref<T>`): passes directly to `&T` and
 * `&mut T` parameters without wrapper allocation and owns `[Symbol.dispose]`.
 */
export interface Owned<in out T> extends RefMut<T> {
	readonly [ownedBrand]: (value: T) => T;
	[Symbol.dispose](): void;
}

/** A shared Rust slice borrow `&[T]`, covariant in `T`. */
export interface Slice<out T> extends Ref<readonly T[]> {
	readonly [sliceBrand]: () => T;
	/** How many elements the borrowed slice holds. */
	readonly length: number;
}

/** An exclusive Rust slice borrow `&mut [T]`, invariant in `T`, reborrowable as `Slice<T>`. */
export interface SliceMut<in out T> extends Slice<T>, RefMut<readonly T[]> {
	readonly [sliceMutBrand]: (value: T) => T;
}

/**
 * A borrowed Rust byte slice `&[u8]`, extending `Slice<Tagged<number, "u8">>` (`Ref<readonly Tagged<number, "u8">[]>`).
 * Exposes read-only members only (`length`, `at`, `slice`, `subarray`, `[Symbol.iterator]`),
 * with no `.buffer` and no mutators. Reads validate liveness, aliasing, and thread affinity
 * in Rust.
 */
export interface ReadonlyBytes extends Slice<Tagged<number, "u8">> {
	/** How many bytes the borrowed slice holds. */
	readonly length: number;
	/** The byte at `index`, from the end where it is negative, as `Uint8Array`'s `at`. */
	at(index: number): number | undefined;
	/** A fresh transferable `Uint8Array<ArrayBuffer>` copy of the bytes from `start` up to `end`. */
	slice(start?: number, end?: number): Uint8Array<ArrayBuffer>;
	/** A narrowed `ReadonlyBytes` view over the same Rust loan from `start` up to `end`. */
	subarray(start?: number, end?: number): ReadonlyBytes;
	/** Each byte in turn. */
	[Symbol.iterator](): IterableIterator<number>;
}

/**
 * A strict borrowed Rust `&str` (`Ref<str>`): decode explicitly with `toString()` or `utf8()`,
 * or view its bytes with `asBytes()`.
 */
export interface StrRef extends Ref<str> {
	/** Length of the borrowed UTF-8 text in bytes. */
	readonly length: number;
	/** Decode the borrowed UTF-8 text to a string, validating the Rust loan. */
	toString(): string;
	/** Decode the borrowed UTF-8 text, as `JSON.stringify` writes it. */
	toJSON(): string;
	/** A fresh transferable `Uint8Array<ArrayBuffer>` copy of the borrowed UTF-8 bytes. */
	utf8(): Uint8Array<ArrayBuffer>;
	/** View the borrowed UTF-8 text as `ReadonlyBytes` sharing the same Rust loan. */
	asBytes(): ReadonlyBytes;
}

/** An exclusive Rust byte slice borrow `&mut [u8]`, readable and reborrowable as `ReadonlyBytes`. */
export interface BytesRefMut extends ReadonlyBytes, SliceMut<Tagged<number, "u8">> {
	readonly length: number;
}

/**
 * An exclusive Rust text borrow `&mut str`, readable and reborrowable as `StrRef`. It lends no
 * writable bytes, which must stay UTF-8.
 */
export interface StrRefMut extends StrRef, RefMut<str> {}

/** A `Ref<T>` backed by a Rust-owned value node, which `[Symbol.dispose]` frees. */
export interface OwnedRef<out T> extends Ref<T>, Disposable {}
/** A `RefMut<T>` backed by a Rust-owned value node, which `[Symbol.dispose]` frees. */
export interface OwnedRefMut<in out T> extends RefMut<T>, Disposable {}
/** A `Slice<T>` backed by a Rust-owned value node, which `[Symbol.dispose]` frees. */
export interface OwnedSlice<out T> extends Slice<T>, Disposable {}
/** A `ReadonlyBytes` backed by a Rust-owned buffer, which `[Symbol.dispose]` frees. */
export interface OwnedReadonlyBytes extends ReadonlyBytes, Disposable {}
/** A `StrRef` backed by a Rust-owned UTF-8 buffer, which `[Symbol.dispose]` frees. */
export interface OwnedStrRef extends StrRef, Disposable {}

/** Copy a borrowed `ReadonlyBytes` into a fresh transferable `Uint8Array<ArrayBuffer>`. */
export function copyBytes(bytes: ReadonlyBytes): Uint8Array<ArrayBuffer> {
	return bytes.slice();
}

/** A binding runtime's only: the 4 words of a Rust `std_ref`. */
export interface RawRef {
	readonly ptr: number | bigint;
	readonly len: number | bigint;
	readonly node: number | bigint;
	readonly epoch: bigint;
}

/** A binding runtime's only: operations a binding provides for borrowed `std_ref` values. */
export interface RefOps {
	/** Verify the owning instance is still live (not unloaded) before reading or forwarding. */
	check(): void;
	/** Validate a `std_bytes_ref` slice through Rust and return a fresh copy of its bytes. */
	readBytes(ptr: number | bigint, len: number, node: number | bigint, epoch: bigint): Uint8Array<ArrayBuffer>;
	/** Free an owned value-node or buffer backing a disposable ref. */
	free(raw: RawRef, token: unknown): void;
}

function offsetPtr(ptr: number | bigint, delta: number): number | bigint {
	if (delta === 0) return ptr;
	return typeof ptr === "bigint" ? ptr + BigInt(delta) : (ptr + delta) >>> 0;
}

let refReadOf: (v: unknown, ops: RefOps, tag?: string) => RawRef | null | undefined;
let refIsBox: (v: unknown) => boolean;

class RefBox {
	readonly #raw: RawRef;
	readonly #ops: RefOps;
	readonly #tag: string;
	readonly #length: number;
	readonly #keep: unknown;
	#token: unknown;
	#disposed = false;

	constructor(raw: RawRef, ops: RefOps, tag: string, length: number, keep?: unknown, token?: unknown) {
		this.#raw = raw;
		this.#ops = ops;
		this.#tag = tag;
		this.#length = length;
		this.#keep = keep;
		this.#token = token;
	}

	get length(): number {
		return this.#length;
	}

	protected _raw(): RawRef {
		if (this.#disposed) throw new Error("Ref is closed");
		this.#ops.check();
		return this.#raw;
	}

	protected _ops(): RefOps {
		return this.#ops;
	}

	protected _dispose(): void {
		if (this.#disposed || this.#token === undefined) return;
		const token = this.#token;
		this.#ops.free(this.#raw, token);
		this.#disposed = true;
		this.#token = undefined;
	}

	static {
		refIsBox = (v: unknown): boolean => isObject(v) && #raw in v;
		refReadOf = (v: unknown, ops: RefOps, tag?: string): RawRef | null | undefined => {
			if (!isObject(v) || !(#raw in v)) return undefined;
			const box = v as RefBox;
			void box.#keep;
			if (box.#disposed) throw new Error("Ref is closed");
			if (tag !== undefined && box.#tag !== tag) {
				throw new TypeError(`expected Ref<${tag}>, got Ref<${box.#tag}>`);
			}
			box.#ops.check();
			return box.#ops === ops ? box.#raw : null;
		};
	}
}

class OwnedRefBox extends RefBox {
	[Symbol.dispose](): void {
		this._dispose();
	}
}

class ReadonlyBytesBox extends RefBox {
	at(index: number): number | undefined {
		let i = Math.trunc(index) || 0;
		const raw = this._raw();
		const len = this.length;
		if (i < 0) i += len;
		if (i < 0 || i >= len) {
			this._ops().readBytes(raw.ptr, 0, raw.node, raw.epoch);
			return undefined;
		}
		return this._ops().readBytes(offsetPtr(raw.ptr, i), 1, raw.node, raw.epoch)[0];
	}

	slice(start?: number, end?: number): Uint8Array<ArrayBuffer> {
		const len = this.length;
		const from = clamp(start, 0, len);
		const to = Math.max(clamp(end, len, len), from);
		const raw = this._raw();
		return this._ops().readBytes(offsetPtr(raw.ptr, from), to - from, raw.node, raw.epoch);
	}

	subarray(start?: number, end?: number): ReadonlyBytes {
		const len = this.length;
		const from = clamp(start, 0, len);
		const to = Math.max(clamp(end, len, len), from);
		const raw = this._raw();
		return new ReadonlyBytesBox(
			{ ptr: offsetPtr(raw.ptr, from), len: to - from, node: raw.node, epoch: raw.epoch },
			this._ops(),
			"bytes",
			to - from,
			this,
		) as unknown as ReadonlyBytes;
	}

	[Symbol.iterator](): IterableIterator<number> {
		return this.slice()[Symbol.iterator]();
	}
}

class OwnedReadonlyBytesBox extends ReadonlyBytesBox {
	[Symbol.dispose](): void {
		this._dispose();
	}
}

class StrRefBox extends RefBox {
	utf8(): Uint8Array<ArrayBuffer> {
		const raw = this._raw();
		return this._ops().readBytes(raw.ptr, this.length, raw.node, raw.epoch);
	}

	toString(): string {
		return utf8Text(this.utf8());
	}

	toJSON(): string {
		return this.toString();
	}

	asBytes(): ReadonlyBytes {
		const raw = this._raw();
		return new ReadonlyBytesBox(raw, this._ops(), "bytes", this.length, this) as unknown as ReadonlyBytes;
	}
}

class OwnedStrRefBox extends StrRefBox {
	[Symbol.dispose](): void {
		this._dispose();
	}
}

/** A binding runtime's only: construct a non-owning `Ref<T>` over a Rust `std_ref`. */
export function refMake<T>(
	raw: RawRef,
	ops: RefOps,
	tag: string,
	length: number = Number(raw.len),
	keep?: unknown,
): Ref<T> {
	return new RefBox(raw, ops, tag, length, keep) as unknown as Ref<T>;
}

/** A binding runtime's only: construct a disposable `OwnedRef<T>` over a Rust value node. */
export function refMakeOwned<T>(
	raw: RawRef,
	ops: RefOps,
	tag: string,
	token: unknown,
	length: number = Number(raw.len),
): OwnedRef<T> {
	return new OwnedRefBox(raw, ops, tag, length, undefined, token) as unknown as OwnedRef<T>;
}

/** A binding runtime's only: construct a non-owning `ReadonlyBytes` over a Rust `std_bytes_ref`. */
export function bytesRefMake(
	raw: RawRef,
	ops: RefOps,
	length: number = Number(raw.len),
	keep?: unknown,
): ReadonlyBytes {
	return new ReadonlyBytesBox(raw, ops, "bytes", length, keep) as unknown as ReadonlyBytes;
}

/** A binding runtime's only: construct a disposable `OwnedReadonlyBytes` over a Rust buffer. */
export function bytesRefMakeOwned(
	raw: RawRef,
	ops: RefOps,
	token: unknown,
	length: number = Number(raw.len),
): OwnedReadonlyBytes {
	return new OwnedReadonlyBytesBox(raw, ops, "bytes", length, undefined, token) as unknown as OwnedReadonlyBytes;
}

/** A binding runtime's only: construct a non-owning `StrRef` over a Rust `std_str_ref`. */
export function strRefMake(
	raw: RawRef,
	ops: RefOps,
	length: number = Number(raw.len),
	keep?: unknown,
): StrRef {
	return new StrRefBox(raw, ops, "str", length, keep) as unknown as StrRef;
}

/** A binding runtime's only: construct a disposable `OwnedStrRef` over a Rust UTF-8 buffer. */
export function strRefMakeOwned(
	raw: RawRef,
	ops: RefOps,
	token: unknown,
	length: number = Number(raw.len),
): OwnedStrRef {
	return new OwnedStrRefBox(raw, ops, "str", length, undefined, token) as unknown as OwnedStrRef;
}

/**
 * A binding runtime's only: read the 4-word `RawRef` of `v` if it is a borrowed ref from `ops`
 * matching `tag`, `null` if it is a borrowed ref from another runtime instance, or `undefined`
 * if it is not a ref wrapper (e.g., an owned handle or JS value). Throws if an owned ref was
 * already disposed or its Rust ABI tag does not match `tag`.
 */
export function refRead(v: unknown, ops: RefOps, tag?: string): RawRef | null | undefined {
	return refReadOf(v, ops, tag);
}

/** A binding runtime's only: whether `v` is a borrowed ref wrapper from any runtime instance. */
export function isRef(v: unknown): boolean {
	return refIsBox(v);
}

// Node addons. An addon's object holds no native wrapper, whose private symbol and finalizer
// cost more than the rest of a call: it is one of the classes below, holding in a private field
// the id of what the addon keeps, which no caller reads or makes. An id is never handed out
// twice, and the addon checks the type of what it finds by one, so a stale id finds nothing.

/** A binding runtime's only: what a Node addon does for this library, to an object by its id. */
export type AddonOps = {
	/** Dispose the object, throwing while a call borrows it: again, it does nothing. */
	close(id: number): void;
	/** Drop what the object holds, which the collector found unreachable. */
	free(id: number): void;
	/** The byte at `i` of the lent buffer. */
	at(id: number, i: number): number;
	/** A copy of the lent buffer's bytes from `from` up to `to`. */
	slice(id: number, from: number, to: number): Uint8Array<ArrayBuffer>;
	/** An independent owner of the lent buffer. */
	clone(id: number): Bytes;
	/** A copy of the `len` bytes `at` bytes into what the reference `node` borrows. */
	readBytes(node: number | bigint, at: number, len: number): Uint8Array<ArrayBuffer>;
	/** Wake the waker. */
	wake(id: number): void;
	/** Take the `result` of the promise Rust awaits, or what rejected it. */
	settle(id: number, rejected: boolean, result: unknown): void;
	/** Cancel the pending call for `reason`. */
	cancel(id: number, reason: unknown): void;
	/** Take what the [Addon] function the addon called read. */
	sink(...values: unknown[]): void;
};

/** A binding runtime's only: what this library does for one environment's Node addon. */
export type Addon = {
	/** A `Copy` value no caller reads, of the words `sealed` the addon signed. */
	opaque(sealed: bigint): object;
	/** A handle to the object `id`, which the collector frees too. */
	handle(id: number): object;
	/** A handle to the object `id`, which the addon closes itself. */
	lent(id: number): object;
	/** The id of `v`, an [opaque], [handle] or [lent] of this addon's, or none for any other value. */
	id(v: unknown): number | bigint | undefined;
	/** The `length` bytes the addon lends as `id`. */
	bytes(id: number, length: number): Bytes;
	/** Bytes copied out of the first `length` of `scratch`, which the addon writes again. */
	copied(scratch: Uint8Array, length: number): Bytes;
	/**
	 * What a call reads of the bytes `v`: the id the addon lent, else a `Uint8Array`, or none
	 * for what is neither. A closed `Bytes` throws.
	 */
	bytesArg(v: unknown): unknown;
	/** What borrows as a `tag`, and what makes a reference to one. */
	tagged(tag: string): readonly [Borrow, Refer];
	/** The waker `id`, which stays open until disposed or collected. */
	waker(id: number): Waker;
	/** Settle `id` once `v` does. */
	subscribe(v: PromiseLike<unknown>, id: number): void;
	/** Register the pending call `id`. */
	pend(call: Call<unknown>, id: number): void;
	/** Stop the settled `call` listening to its signals. */
	settled(call: Call<unknown>): void;
	/** The [values] of the stream whose `next` takes `receiver`. */
	stream(next: (receiver: unknown) => Call<unknown>, receiver: unknown, none: unknown, fallible: boolean): Stream<unknown>;
	/**
	 * What makes each object of the fields `names`, in one call however many it has: as
	 * [opaque] makes one `how` marks 1, else as it is.
	 */
	maker(names: readonly string[], how: readonly number[]): (...values: unknown[]) => object;
	/**
	 * What sinks the fields `names` of each object, read in order: as [id] reads one `how`
	 * marks 1, as [bytesArg] one it marks 2, else as it is.
	 */
	reader(names: readonly string[], how: readonly number[]): Read;
	/** The `Ok` of every call that returns nothing. */
	readonly done: Result<undefined, never>;
};

/**
 * Sinks the fields of `v`, then what `borrow`, if any, reads of `receiver`, which it reads
 * first.
 */
type Read = (v: Record<string, unknown>, borrow?: Borrow, receiver?: unknown) => void;

/**
 * Reads `v` as a borrow: the id of a handle the addon made, the node of a reference it made,
 * `null` for another's reference, or none for any other value. It sinks the node, offset and
 * length of a reference to bytes instead.
 */
type Borrow = (v: unknown) => number | bigint | null | undefined;

/** Makes the reference to what `node` borrows: owned, by its id, or a sealed one, which `keep` outlives. */
type Refer = (node: number | bigint, len: number, length: number, keep: unknown) => object;

/**
 * How many of the latest objects made the registry has yet to watch: one disposed by then
 * never registers, which costs more than the rest of making and disposing it. One pushed out
 * by a later object registers, so this bounds what a dropped one keeps of Rust's.
 */
const NURSERY = 64;

/** Frees each object the collector finds unreachable. */
class Collected {
	readonly #registry: FinalizationRegistry<number | undefined>;
	// The latest objects, each in the slot its id picks.
	readonly #objects: (object | undefined)[] = new Array(NURSERY).fill(undefined);
	readonly #keys: (object | undefined)[] = new Array(NURSERY).fill(undefined);
	readonly #ids: number[] = new Array(NURSERY).fill(0);

	constructor(free: (id: number) => void) {
		this.#registry = new FinalizationRegistry((id) => (id === undefined ? this.#flush() : free(id)));
		this.#registry.register({}, undefined);
	}

	/** Free `id` once `object` is unreachable, unless [forget] is given `key` first. */
	watch(object: object, id: number, key: object = object): void {
		const i = id % NURSERY;
		this.#evict(i);
		this.#objects[i] = object;
		this.#keys[i] = key;
		this.#ids[i] = id;
	}

	/** Leave the disposed `id` alone. */
	forget(id: number, key: object): void {
		const i = id % NURSERY;
		if (this.#ids[i] === id) this.#objects[i] = this.#keys[i] = undefined;
		else this.#registry.unregister(key);
	}

	/** Watch the object in the slot `i`, if one is open. */
	#evict(i: number): void {
		const object = this.#objects[i];
		if (object !== undefined) this.#registry.register(object, this.#ids[i]!, this.#keys[i]!);
		this.#objects[i] = this.#keys[i] = undefined;
		this.#ids[i] = 0;
	}

	/**
	 * Push out every object once a collection ran, which finding a sentinel shows, so an idle
	 * addon keeps a dropped one for two collections, not forever.
	 */
	#flush(): void {
		for (let i = 0; i < NURSERY; i++) this.#evict(i);
		this.#registry.register({}, undefined);
	}
}

/** What an addon's object disposes itself by. */
type Closer = (id: number, key: object) => void;

/** An object an addon made, by its id: a `Copy` value's holds the value itself, sealed. */
class Opaque {
	/** Which addon made it. */
	readonly #close: Closer;
	readonly #id: number | bigint;

	constructor(close: Closer, id: number | bigint) {
		this.#close = close;
		this.#id = id;
	}

	/** `v`'s id, if the addon of `close` made it. */
	static idOf(close: Closer, v: unknown): number | bigint | undefined {
		if (!isObject(v) || !(#id in v)) return undefined;
		const object = v as Opaque;
		return object.#close === close ? object.#id : undefined;
	}

	protected static close(handle: Opaque): void {
		handle.#close(handle.#id as number, handle);
	}
}

/** A handle to a Rust object. */
class Handle extends Opaque {
	[Symbol.dispose](): void {
		Opaque.close(this);
	}
}

/** A binding runtime's only: what this library does for the addon of `ops`. */
export function addonMake(ops: AddonOps): Addon {
	const { sink } = ops;
	const collected = new Collected(ops.free);
	const close = (id: number, key: object): void => {
		ops.close(id);
		collected.forget(id, key);
	};
	const lender: Lender = {
		at: (id, _, i) => ops.at(id as number, i),
		slice: (id, _, from, to) => ops.slice(id as number, from, to),
		clone: (id) => ops.clone(id as number),
		free: (id, b) => close(id as number, b),
	};
	const refs: RefOps = {
		check() {},
		readBytes: (at, len, node) => ops.readBytes(node, Number(at), len),
		free: (raw, id) => close(id as number, raw),
	};
	// Takes the waker, so what holds only its `wake` keeps it open.
	const wake = (_: Waker, id: number): void => ops.wake(id);
	const id = (v: unknown) => Opaque.idOf(close, v);
	const bytesArg = (v: unknown): unknown => {
		const read = bytesOpenOf(v, lender);
		return read === undefined && kindOf(v) === "Uint8Array" ? v : read;
	};
	return {
		opaque: (sealed) => new Opaque(close, sealed),
		handle(id) {
			const handle = new Handle(close, id);
			collected.watch(handle, id);
			return handle;
		},
		lent: (id) => new Handle(close, id),
		id,
		bytes(id, length) {
			const b = bytesMade(lender, id, length, undefined);
			collected.watch(b, id);
			return b;
		},
		copied(scratch, length) {
			const copy = new U8(length);
			for (let i = 0; i < length; i++) copy[i] = scratch[i]!;
			return bytesMade(undefined, undefined, length, copy);
		},
		bytesArg,
		tagged(tag) {
			const text = tag === "str";
			const borrow: Borrow = (v) => {
				const handle = id(v);
				if (handle !== undefined) return handle;
				const raw = refReadOf(v, refs, tag);
				// Only a reference to bytes narrows what its node borrows.
				if (!raw || tag !== "bytes") return raw && (raw.node as number | bigint);
				sink(raw.node, Number(raw.ptr), Number(raw.len));
				return undefined;
			};
			const refer: Refer = (node, len, length, keep) => {
				const raw = { ptr: 0n, len, node, epoch: 0n };
				if (typeof node === "bigint") {
					if (tag === "bytes") return bytesRefMake(raw, refs, length, keep);
					if (text) return strRefMake(raw, refs, length, keep);
					return refMake(raw, refs, tag, length, keep);
				}
				const ref =
					tag === "bytes"
						? bytesRefMakeOwned(raw, refs, node, length)
						: text
							? strRefMakeOwned(raw, refs, node, length)
							: refMakeOwned(raw, refs, tag, node, length);
				collected.watch(ref, node, raw);
				return ref;
			};
			return [borrow, refer];
		},
		waker(id) {
			const waker: Waker = {
				wake: () => wake(waker, id),
				[Symbol.dispose]: () => close(id, waker),
			};
			collected.watch(waker, id);
			return waker;
		},
		subscribe(v, id) {
			v.then(
				(value) => ops.settle(id, false, value),
				(error) => ops.settle(id, true, error),
			);
		},
		pend(call, id) {
			registerCall(call, (reason) => ops.cancel(id, reason));
		},
		settled: (call) => Registration.settle(call),
		stream: (next, receiver, none, fallible) => values(() => next(receiver), none, fallible),
		maker: (names, how) =>
			(...values) => {
				const object: Record<string, unknown> = {};
				for (let i = 0; i < names.length; i++) {
					object[names[i]!] = how[i] === 1 ? new Opaque(close, values[i] as bigint) : values[i];
				}
				return object;
			},
		reader(names, how) {
			const read = (v: Record<string, unknown>, i: number): unknown => {
				const field = v[names[i]!];
				const as = how[i];
				return as === 1 ? id(field) : as === 2 ? bytesArg(field) : field;
			};
			// Written out for the usual sizes, as a spread costs more than reading them.
			const first = (borrow: Borrow | undefined, receiver: unknown) => (borrow === undefined ? undefined : borrow(receiver));
			switch (names.length) {
				case 1:
					return (v, borrow, receiver) => {
						const node = first(borrow, receiver);
						sink(read(v, 0), node);
					};
				case 2:
					return (v, borrow, receiver) => {
						const node = first(borrow, receiver);
						sink(read(v, 0), read(v, 1), node);
					};
				case 3:
					return (v, borrow, receiver) => {
						const node = first(borrow, receiver);
						sink(read(v, 0), read(v, 1), read(v, 2), node);
					};
				case 4:
					return (v, borrow, receiver) => {
						const node = first(borrow, receiver);
						sink(read(v, 0), read(v, 1), read(v, 2), read(v, 3), node);
					};
				default:
					return (v, borrow, receiver) => {
						const node = first(borrow, receiver);
						sink(...names.map((_, i) => read(v, i)), node);
					};
			}
		},
		done: Object.freeze(Ok(undefined)),
	};
}

/** A stream's items, as `for await` takes them, by a name no export's can hide. */
export type Stream<T> = AsyncIterableIterator<T>;

/**
 * A stream's items, as an async iterator calling `next` once for each: it ends where
 * `next` gives `none`, or with `fallible` at an `Ok` of `none`, and yields an `Err` last.
 * It reads nothing ahead, and `return` cancels a pending `next` in Rust.
 */
export function values<T>(next: () => Call<unknown>, none: unknown, fallible: boolean): Stream<T> {
	return new Values<T>(next, none, fallible);
}

const end: IteratorReturnResult<undefined> = { done: true, value: undefined };

class Values<T> implements AsyncIterableIterator<T> {
	readonly #next: () => Call<unknown>;
	readonly #none: unknown;
	readonly #fallible: boolean;
	#done = false;
	/** The `next` pending in Rust, which `return` cancels. */
	#call: Call<unknown> | undefined;
	/** The last `next` asked for, after which the next one runs, so they never overlap. */
	#queue: Promise<unknown> = Promise.resolve();

	constructor(next: () => Call<unknown>, none: unknown, fallible: boolean) {
		this.#next = next;
		this.#none = none;
		this.#fallible = fallible;
	}

	next(): Promise<IteratorResult<T, undefined>> {
		const result = this.#queue.then(() => this.#pull());
		this.#queue = result.catch(() => {});
		return result;
	}

	async #pull(): Promise<IteratorResult<T, undefined>> {
		if (this.#done) return end;
		let out: unknown;
		try {
			const call = this.#next();
			this.#call = call;
			// A `return` from a callback Rust called in the start, before there was a call
			// for it to cancel.
			if (this.#done) call.cancel();
			out = await call;
		} catch (e) {
			this.#done = true;
			if (e instanceof Cancelled) return end;
			throw e;
		} finally {
			this.#call = undefined;
		}
		// A `next` that finished as `return` cancelled it still gives its item, which would
		// otherwise be lost.
		if (this.#fallible) {
			const result = out as Result<unknown, unknown>;
			if (!result.ok) {
				this.#done = true;
				return { done: false, value: result as T };
			}
			if (result.value === this.#none) return this.#finish();
		} else if (out === this.#none) {
			return this.#finish();
		}
		return { done: false, value: out as T };
	}

	#finish(): IteratorReturnResult<undefined> {
		this.#done = true;
		return end;
	}

	async return(): Promise<IteratorReturnResult<undefined>> {
		this.#done = true;
		this.#call?.cancel();
		return end;
	}

	[Symbol.asyncIterator](): AsyncIterableIterator<T> {
		return this;
	}
}

// Web Streams over a stream's items, each pulling one item per read and none ahead, so
// cancelling loses nothing a read did not take.

/**
 * A `ReadableStream` of `items`, such as a type's `values(self)`, each read pulling the next
 * item, as given, and none ahead. Cancelling it returns the iterator, cancelling a pending
 * `next` in Rust, and disposes an item that arrives after.
 */
export function readableStream<T>(items: AsyncIterable<T>): ReadableStream<T> {
	const it = items[Symbol.asyncIterator]();
	let cancelled = false;
	return new ReadableStream<T>(
		{
			async pull(controller) {
				const next = await it.next();
				if (cancelled) {
					if (!next.done) disposeItem(next.value);
				} else if (next.done) {
					controller.close();
				} else {
					controller.enqueue(next.value);
				}
			},
			async cancel() {
				cancelled = true;
				await it.return?.();
			},
		},
		{ highWaterMark: 0 },
	);
}

/** A chunk a byte stream reads: Rust's `Bytes`, or bytes such as a `Vec<u8>` returns. */
export type ByteChunk = Bytes | Uint8Array;

/**
 * A `ReadableStream` of bytes (`type: "bytes"`) of `chunks`, such as a type's `values(self)`
 * of `Bytes` or `Vec<u8>`, each read pulling the next chunk only once the last is read
 * whole: a BYOB reader's (`getReader({ mode: "byob" })`) is copied into the reader's own
 * buffer, as much as fits, and a default reader's into a buffer of its own. The stream takes
 * ownership of each yielded `Bytes` chunk and disposes it once it is read whole or skipped
 * as empty; a producer that keeps a chunk yields `chunk.clone()`. A fallible stream's `Err`
 * errors it with the error. Cancelling it returns the iterator, cancelling a pending `next`
 * in Rust, and disposes the chunk it holds and one that arrives after.
 */
export function readableByteStream(
	chunks: AsyncIterable<ByteChunk | Result<ByteChunk, unknown>>,
): ReadableStream<Uint8Array<ArrayBuffer>> {
	const it = chunks[Symbol.asyncIterator]();
	let cancelled = false;
	// The chunk a read took only part of, and how far.
	let held: ByteChunk | undefined;
	let length = 0;
	let at = 0;
	// Cleared before disposing, so a dispose that throws leaves nothing held to dispose again.
	const drop = () => {
		const chunk = held;
		held = undefined;
		if (chunk instanceof Bytes) chunk[Symbol.dispose]();
	};
	// Return the iterator once, whichever of a cancel, an `Err`, or a failed read ends it first.
	let returned = false;
	const finish = async () => {
		if (returned) return;
		returned = true;
		await it.return?.();
	};
	// The next chunk, or none at the end, an `Err`, or a cancel, each of which settles the stream.
	const take = async (controller: ReadableByteStreamController): Promise<ByteChunk | undefined> => {
		for (;;) {
			const next = await it.next();
			if (cancelled) {
				if (!next.done) disposeItem(next.value);
				return undefined;
			}
			if (next.done) {
				controller.close();
				// A BYOB read pending at the end resolves done, with its buffer.
				controller.byobRequest?.respond(0);
				return undefined;
			}
			const item: unknown = next.value;
			let chunk: ByteChunk;
			if (isByteChunk(item)) {
				chunk = item;
			} else if (isResult(item) && !item.ok) {
				controller.error(item.error);
				await finish();
				return undefined;
			} else if (isResult(item) && item.ok && isByteChunk(item.value)) {
				chunk = item.value;
			} else {
				const error = new TypeError("a byte stream's chunk is Bytes or a Uint8Array");
				try {
					disposeItem(item);
				} catch {
					// The `TypeError` is what errors the stream, whether or not the item disposes.
				}
				throw error;
			}
			const n = chunk instanceof Bytes ? bytesLength(chunk) : lengthOf(chunk);
			if (n > 0) {
				length = n;
				return chunk;
			}
			if (chunk instanceof Bytes) chunk[Symbol.dispose]();
		}
	};
	return new ReadableStream({
		type: "bytes",
		async pull(controller) {
			try {
				if (held === undefined) {
					const chunk = await take(controller);
					if (chunk === undefined) return;
					// A cancel that landed as `take` resumed finds no chunk held to dispose.
					if (cancelled) {
						if (chunk instanceof Bytes) chunk[Symbol.dispose]();
						return;
					}
					held = chunk;
					at = 0;
				}
				const request = controller.byobRequest;
				const view = request?.view;
				const n = view ? Math.min(view.byteLength, length - at) : length - at;
				// Copied once, into the reader's own buffer, which the spec makes a `Uint8Array`, or
				// into one only the stream holds, so enqueueing it transfers no other's.
				const into = view ? new U8(bufferOf(view as Uint8Array), offsetOf(view as Uint8Array), n) : new U8(n);
				if (held instanceof Bytes) bytesCopyInto(held, at, into);
				else setInto(into, new U8(bufferOf(held), offsetOf(held) + at, n));
				if (request && view) request.respond(n);
				else controller.enqueue(into);
				at += n;
				if (at === length) drop();
			} catch (e) {
				// What is no bytes, a `next` that threw, or a chunk disposed under the stream ends
				// the iterator, disposes the chunk, and errors the stream with `e` first, so a read
				// sees it whether the cleanup throws or never settles.
				controller.error(e);
				try {
					drop();
				} catch {
					// `e` errors the stream.
				}
				try {
					await finish();
				} catch {
					// `e` errors the stream.
				}
				throw e;
			}
		},
		async cancel() {
			cancelled = true;
			try {
				drop();
			} finally {
				await finish();
			}
		},
	});
}

function isByteChunk(v: unknown): v is ByteChunk {
	return v instanceof Bytes || kindOf(v) === "Uint8Array";
}

/** Whether `v` is a `std.Result`. */
function isResult(v: unknown): v is Result<unknown, unknown> {
	return typeof v === "object" && v !== null && (("ok" in v && v.ok === true && "value" in v) || ("ok" in v && v.ok === false && "error" in v));
}

/** Dispose `item`, or what its `Result` holds, if it is disposable, as a stream does an item no read takes. */
function disposeItem(item: unknown): void {
	const value = isResult(item) && !(Symbol.dispose in item) ? (item.ok ? item.value : item.error) : item;
	if ((typeof value !== "object" && typeof value !== "function") || value === null) return;
	const dispose = (value as { [Symbol.dispose]?: unknown })[Symbol.dispose];
	if (typeof dispose === "function") dispose.call(value);
}

/**
 * Where a `writableByteStream` writes: `write` takes each chunk whole, as Rust's
 * `write_all` does, `close` ends it, and `abort` drops it. Each may return a promise, such
 * as a `std.Call`, and a `std.Result`, whose `Err` errors the stream with its error.
 */
export interface ByteSink {
	/** Write `chunk` whole; `signal` aborts once the stream does, for an `async` wrapper to pass on. */
	write(chunk: Uint8Array, signal?: AbortSignal): unknown;
	/** End it; `signal` aborts once the stream does. */
	close?(signal?: AbortSignal): unknown;
	abort?(reason: unknown): unknown;
}

/**
 * A `WritableStream` of bytes writing each `Uint8Array` chunk to `sink` in turn. A write's
 * or close's `std.Call` is cancelled in Rust once the stream aborts, rejecting with the
 * reason, as `withSignal` does, and `write` and `close` get the stream's signal, for calls
 * they make themselves. Any other chunk errors the stream with a `TypeError`, as a `sink`
 * with no `write` method throws one at once.
 */
export function writableByteStream(sink: ByteSink): WritableStream<Uint8Array> {
	if (typeof sink !== "object" || sink === null || typeof sink.write !== "function") {
		throw new TypeError("a byte sink is an object with a write method");
	}
	let signal: AbortSignal | undefined;
	// What a write or close returned, settled, a `std.Call` of any binding cancelled in Rust
	// once the stream aborts rather than waited for. An engine whose controller has no
	// signal, as Safari before 16.4, waits for it, as it does any other promise.
	const settled = async (pending: unknown): Promise<void> => {
		if (signal !== undefined && Registration.cancelOf(pending as Promise<unknown>) !== undefined) {
			withSignal.call(pending as Call<unknown>, signal);
		}
		okOf(await pending);
	};
	return new WritableStream<Uint8Array>({
		start(controller) {
			signal = controller.signal;
		},
		async write(chunk) {
			if (kindOf(chunk) !== "Uint8Array") throw new TypeError("a byte stream's chunk is a Uint8Array");
			await settled(sink.write(chunk, signal));
		},
		async close() {
			await settled(sink.close?.(signal));
		},
		async abort(reason) {
			okOf(await sink.abort?.(reason));
		},
	});
}

/** Throw the error of `value` if it is a `std.Result`'s `Err`. */
function okOf(value: unknown): void {
	if (isResult(value) && !value.ok) throw value.error;
}
