// @rust2/std: what every rust2-ffi binding for the web and Node shares, the
// same in every export, so two exports in one app agree on each type: Rust's integers past
// 32 bits and its floats' NaNs, its text, `char`, and `NonZero` as values checked once,
// `Result`, `Duration`, addresses, `Bytes` a call returned, the errors of run-time checks,
// and futures as promises. It names no export's C function:
// a `Bytes` reaches the library that lent it through that binding's runtime, its `Lender`.
// Its version, `0.<ABI>.<patch>`, is its own, in ffi/release/std.json, on the std ABI's line.
declare const brand: unique symbol;
/** A `u64` past 2^53: its high and low 32 bits, each a uint32. */
export type U64Limbs = {
	readonly hi: number;
	readonly lo: number;
	readonly [brand]: "u64";
};
/** An `i64` past 2^53 in magnitude: its high 32 bits as an int32, and its low as a uint32. */
export type I64Limbs = {
	readonly hi: number;
	readonly lo: number;
	readonly [brand]: "i64";
};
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
type Num<T extends string> = number & {
	readonly [brand]?: T;
};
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
export type F32Nan = {
	readonly bits: number;
	readonly [brand]: "f32";
};
/** An `f64` NaN other than `NaN`, which stands for Rust's `f64::NAN`: its high and low 32
* bits, each a uint32. */
export type F64Nan = {
	readonly hi: number;
	readonly lo: number;
	readonly [brand]: "f64";
};
/**
* Rust's `f32`: a number, `NaN` among them as Rust's `f32::NAN`, and the bits of any other
* NaN, which no number keeps: an engine may quiet or canonicalize a NaN it converts. Each
* value has one form.
*/
export type f32 = Num<"f32"> | F32Nan;
/** Rust's `f64`: a number, `NaN` as `f64::NAN`, and the bits of any other NaN. */
export type f64 = Num<"f64"> | F64Nan;
/** Rust's `Result`: `{ ok: true, value }` or `{ ok: false, error }`. */
export type Result<
	T,
	E
> = {
	readonly ok: true;
	readonly value: T;
} | {
	readonly ok: false;
	readonly error: E;
};
/** An `Ok`. */
export declare function Ok<T>(value: T): Result<T, never>;
/** An `Err`. */
export declare function Err<E>(error: E): Result<never, E>;
/**
* The error of a `Result` whose error is Rust's `()`, which holds nothing: a new one each
* time, so tell one apart by `instanceof`.
*/
export declare class UnitError extends Error {
	constructor();
}
/**
* The `None` of an `Option` whose `Some` may be `undefined`, as `Option<()>`'s is. Registered,
* so two copies of this package in one app, as a conflicting peer installs, agree on it.
*/
export declare const None: unique symbol;
export type None = typeof None;
/**
* Rust's `Option` inside another, `Option<Option<T>>`, whose outer `None` is `undefined`:
* `{ value }` for a `Some`, and `None` for its own `None`.
*/
export type Option<T> = {
	readonly value: T;
} | None;
/** A `Some` of an `Option` inside another. */
export declare function Some<T>(value: T): Option<T>;
/** A place a call writes back what Rust left a `&mut` value as, in `v`. */
export type Place<T> = {
	v: T;
};
/** Rust's `Duration`: whole seconds, and the nanoseconds below one. */
export type Duration = {
	readonly secs: u64;
	readonly nanos: number;
};
/** Rust's `PathBuf`: the path's bytes as the OS holds them, which may not be UTF-8. */
export type PathBuf = {
	readonly bytes: Uint8Array;
};
/** Rust's `Ipv4Addr`: its 4 bytes in network order. */
export type Ipv4Addr = {
	readonly octets: Uint8Array;
};
/** Rust's `Ipv6Addr`: its 16 bytes in network order. */
export type Ipv6Addr = {
	readonly octets: Uint8Array;
};
/** Rust's `IpAddr`. */
export type IpAddr = {
	readonly tag: "V4";
	readonly _0: Ipv4Addr;
} | {
	readonly tag: "V6";
	readonly _0: Ipv6Addr;
};
/** Rust's `SocketAddrV4`. */
export type SocketAddrV4 = {
	readonly ip: Ipv4Addr;
	readonly port: number;
};
/** Rust's `SocketAddrV6`: with its flow label and scope. */
export type SocketAddrV6 = {
	readonly ip: Ipv6Addr;
	readonly port: number;
	readonly flowinfo: number;
	readonly scopeId: number;
};
/** Rust's `SocketAddr`. */
export type SocketAddr = {
	readonly tag: "V4";
	readonly _0: SocketAddrV4;
} | {
	readonly tag: "V6";
	readonly _0: SocketAddrV6;
};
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
};
/** What a cancelled `Call` rejects with. */
export declare class Cancelled extends Error {
	constructor();
}
/** A waker Rust returned: `wake` wakes its task through Rust, and disposing it drops it. */
export type Waker = {
	wake(): void;
	[Symbol.dispose](): void;
};
/** `v`, unless it is no integer from `min` through `max`, which throws naming `what`. */
export declare function int(v: number, min: number, max: number, what: string): number;
/** An `f32` as a number: a NaN of its own bits as `NaN`, which loses them. */
export declare function f32Number(v: f32): number;
/** An `f64` as a number: a NaN of its own bits as `NaN`, which loses them. */
export declare function f64Number(v: f64): number;
/** The `u64` of its halves, each a uint32. */
export declare function u64Of(hi: number, lo: number): u64;
/** The `i64` of its halves, `hi` an int32 and `lo` a uint32. */
export declare function i64Of(hi: number, lo: number): i64;
/** A `u64`'s halves, `[hi, lo]`, each a uint32: one out of range throws. */
export declare function u64Halves(v: u64): [number, number];
/** An `i64`'s halves, `[hi, lo]`, `hi` an int32 and `lo` a uint32: one out of range throws. */
export declare function i64Halves(v: i64): [number, number];
/** A `u64` as the `bigint` a wasm `i64` takes. */
export declare function u64Big(v: u64): bigint;
/** An `i64` as the `bigint` a wasm `i64` takes. */
export declare function i64Big(v: i64): bigint;
/** The `u64` of what a wasm `i64` returned. */
export declare function u64OfBig(v: bigint): u64;
/** The `i64` of what a wasm `i64` returned. */
export declare function i64OfBig(v: bigint): i64;
/** A `u64` as a `bigint`, for printing or arithmetic. */
export declare function u64ToBig(v: u64): bigint;
/** An `i64` as a `bigint`. */
export declare function i64ToBig(v: i64): bigint;
/** A `u128` as a `bigint`. */
export declare function u128ToBig(v: u128): bigint;
/** An `i128` as a `bigint`. */
export declare function i128ToBig(v: i128): bigint;
/** The `u64` of a `bigint`, which throws outside its range. */
export declare function u64FromBig(v: bigint): u64;
/** The `i64` of a `bigint`, which throws outside its range. */
export declare function i64FromBig(v: bigint): i64;
/** The `u128` of a `bigint`, which throws outside its range. */
export declare function u128FromBig(v: bigint): u128;
/** The `i128` of a `bigint`, which throws outside its range. */
export declare function i128FromBig(v: bigint): i128;
/** The `i128` of its two's complement bits' 32-bit words, `hi` an int32 and the rest uint32s. */
export declare function i128Of(hi: number, w2: number, w1: number, lo: number): i128;
/**
* An `i128`'s two's complement bits as 32-bit words, low first, each a uint32: one out of
* range, or limbs of a safe integer, throws.
*/
export declare function i128Words(v: i128): [number, number, number, number];
/**
* The runtime of the library whose buffer a `Bytes` lends, which reads and frees it: each
* binding's own, which keeps what it needs of the buffer as `lent`. A binding runtime's only.
*/
export interface Lender {
	/** The byte at `i` of the buffer, an index in bounds. */
	at(lent: unknown, b: Bytes, i: number): number;
	/** A copy of the buffer's bytes from `from` up to `to`, in bounds, `from` no more than `to`. */
	slice(lent: unknown, b: Bytes, from: number, to: number): Uint8Array<ArrayBuffer>;
	/** An independent owner of the same buffer. */
	clone(lent: unknown, b: Bytes): Bytes;
	/** Free the buffer: its `Bytes` is disposed, and no call holds it. */
	free(lent: unknown, b: Bytes): void;
}
/**
* Immutable bytes made by `bytes(data)` or returned by Rust, including inside values.
* `slice()` copies them into a `Uint8Array`, `at(i)` reads one, and `clone()` shares the
* bytes with an independent lifetime. A lend passes back to the same library without a
* copy. Short buffers, callbacks' borrows, and transfers between libraries use copies.
* Dispose with `using` or leave cleanup to the collector. A read after disposing throws.
* No view of Rust's buffer reaches a
* caller: it would outlive the buffer, and write what other owners of the bytes read.
*/
export declare class Bytes {
	#private;
	private constructor();
	/** How many bytes it holds. */
	get length(): number;
	/** The byte at `index`, from the end where it is negative, as `Uint8Array`'s `at`. */
	at(index: number): number | undefined;
	/** A copy of the bytes from `start` up to `end`, as `Uint8Array`'s `slice`. */
	slice(start?: number, end?: number): Uint8Array<ArrayBuffer>;
	/** Share the same immutable bytes with an independently disposable owner. */
	clone(): Bytes;
	/** Each byte in turn, each read as `at` reads it. */
	[Symbol.iterator](): IterableIterator<number>;
	/** Free Rust's buffer, once no call views it; again, it does nothing. */
	[Symbol.dispose](): void;
}
/** Make immutable bytes from a copy of `data`. */
export declare function bytes(data: Uint8Array): Bytes;
/** A binding runtime's only: `length` bytes of Rust's buffer `lender` lends, keeping `lent` of it. */
export declare function bytesFromLender(lender: Lender, lent: unknown, length: number): Bytes;
/** A binding runtime's only: bytes copied out of Rust's buffer, `copy`, a view no other holds. */
export declare function bytesFromCopy(copy: Uint8Array): Bytes;
/**
* A binding runtime's only: what a call into `lender`'s library reads of `b`: what `lender`
* keeps of Rust's buffer it lent, else a `Uint8Array`, a copy's view or a copy of the buffer
* another library lent. With `hold`, it throws if `b` is closed, and `lender`'s buffer stays
* until [bytesRelease]. Named apart from ABI 1's `bytesRead`, whose runtimes take what any
* lent bytes read as their own buffer, so one paired with this package fails at import
* rather than pass Rust another library's copy as an address.
*/
export declare function bytesArg(b: Bytes, lender: Lender, hold: boolean): unknown;
/** A binding runtime's only: give back a hold [bytesArg] took of what `lender` lent. */
export declare function bytesRelease(b: Bytes, lender: Lender): void;
/** A binding runtime's only: whether `b` is Rust's buffer some library lent in place, rather than a copy. */
export declare function bytesIsLent(b: Bytes): boolean;
/** A binding runtime's only: whether `b` is disposed. */
export declare function bytesClosed(b: Bytes): boolean;
/** A binding runtime's only: a copy's view, throwing if it is closed, or none for Rust's lent buffer. */
export declare function bytesCopy(b: Bytes): Uint8Array | undefined;
/**
* Rust's text, a `String` or a `&str`: its UTF-8, checked once as it is made, by
* [str] of a string, which throws for a lone surrogate, which UTF-8 has no form of, or by
* [strFromUtf8] of bytes, which throws unless they are UTF-8. So a call taking one copies
* its bytes into Rust with no check or encoding in JavaScript; Rust's shared glue still
* checks them. `toString()` gives the string, and `utf8()` a copy of its bytes. Two compare
* as Rust's text does only by their strings: as objects, `===` compares their identity. A
* private field crosses no `postMessage`, so send `String(s)` or `s.utf8()` to a worker.
*/
export declare class Str {
	#private;
	private constructor();
	/** Its text as a string. */
	toString(): string;
	/** Its text, as `JSON.stringify` writes it. */
	toJSON(): string;
	/** A copy of its UTF-8. */
	utf8(): Uint8Array<ArrayBuffer>;
}
/** The `Str` of `text`, which throws a `RangeError` where it holds a lone surrogate, which no Rust text does. */
export declare function str(text: string): Str;
/** The `Str` of a copy of `utf8`, which throws a `TypeError` unless it is UTF-8. */
export declare function strFromUtf8(utf8: Uint8Array): Str;
/**
* A binding runtime's only: the text Rust returned, its UTF-8 copied out, a view no other
* holds, decoded only once read.
*/
export declare function strFromRust(utf8: Uint8Array<ArrayBuffer>): Str;
/**
* A binding runtime's only: the UTF-8 `s` holds, which it copies into Rust and never writes,
* throwing a `TypeError` unless `s` is a `Str`.
*/
export declare function strUtf8(s: Str): Uint8Array<ArrayBuffer>;
/**
* Rust's `char`: a Unicode scalar value, checked once as it is made, by [char] of a string of
* one, or by [charCode] of its code point. `codePoint` gives the number, and `toString()` the
* string of one. As objects, `===` compares their identity.
*/
export declare class Char {
	#private;
	private constructor();
	/** Its code point. */
	get codePoint(): number;
	/** Its string, of the one code point. */
	toString(): string;
	/** Its string, as `JSON.stringify` writes it. */
	toJSON(): string;
}
/**
* The `Char` of `text`, a string of exactly one Unicode scalar value, which throws a
* `RangeError` for anything else: an empty string, more than one, or a lone surrogate.
*/
export declare function char(text: string): Char;
/** The `Char` of the code point `code`, which throws a `RangeError` unless it is a Unicode scalar value. */
export declare function charCode(code: number): Char;
/** A binding runtime's only: the code point `c` holds, throwing a `TypeError` unless it is a `Char`. */
export declare function charOf(c: Char): number;
/** Any of Rust's integers, as it crosses. */
type Integer = number | u64 | i64 | u128 | i128;
/**
* Rust's `NonZero<T>` of an integer: one that is not zero, checked once as [nonZero] makes
* it, which also takes a copy of limbs, so no later write or getter changes it. Its width is
* checked where a call takes it, as any integer's is. `value` gives the integer. As objects,
* `===` compares their identity.
*/
export declare class NonZero<T extends Integer> {
	#private;
	private constructor();
	/** Its integer. */
	get value(): T;
	/** Its integer in decimal. */
	toString(): string;
	/** Its integer, as `JSON.stringify` writes it: limbs as their object. */
	toJSON(): T;
}
/**
* The `NonZero` of `v`, which throws a `RangeError` for zero or for what is no integer: of
* limbs, a copy of their words, each read once, so a getter's value is the one kept. A
* number's is a `NonZero<number>`, not of its literal type, so a variable holds another.
*/
export declare function nonZero(v: number): NonZero<number>;
export declare function nonZero<T extends Integer>(v: T): NonZero<T>;
/** A binding runtime's only: the integer `n` holds, throwing a `TypeError` unless it is a `NonZero`. */
export declare function nonZeroGet<T extends Integer>(n: NonZero<T>): T;
/**
* A binding runtime's only: the error of the call `what`, which failed a run-time check with
* status `n`, naming `holder`, what holds the borrow it met, if known.
*/
export declare function statusError(n: number, what: string, holder?: string): Error;
/** A binding runtime's only: install a pending call's cancellation and keep the original closure. */
export declare function registerCall(call: Call<unknown>, cancel: () => void): void;
/** A binding runtime's only: a call's original cancellation, from any binding runtime. */
export declare function callCancel(promise: Promise<unknown>): (() => void) | undefined;
/** The `Call` of a future ready at its first poll, with `value`. */
export declare function ready<T>(value: T): Call<T>;
/** The `Call` of a future whose first poll failed with `error`. */
export declare function failed<T>(error: unknown): Call<T>;
/** A stream's items, as `for await` takes them, by a name no export's can hide. */
export type Stream<T> = AsyncIterableIterator<T>;
/**
* A stream's items, as an async iterator calling `next` once for each: it ends where
* `next` gives `none`, or with `fallible` at an `Ok` of `none`, and yields an `Err` last.
* It reads nothing ahead, and `return` cancels a pending `next` in Rust.
*/
export declare function values<T>(next: () => Call<unknown>, none: unknown, fallible: boolean): Stream<T>;
export {};
