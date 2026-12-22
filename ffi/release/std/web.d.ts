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
	/**
	* Cancel it once `signal` aborts, at once if it already has, and stop listening to
	* `signal` once it settles: it then rejects with `signal.reason`, as `fetch` does, where
	* `cancel` rejects with `Cancelled`. Returns the same call.
	*/
	withSignal(signal: AbortSignal): Call<T>;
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
	/** Copy the buffer's bytes from `from` into all of `into`, in bounds, as `slice` would without the copy it makes. */
	copyInto?(lent: unknown, b: Bytes, from: number, into: Uint8Array): void;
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
* checks them. No caller gets a view of the bytes one holds, so every `Str` is UTF-8.
* `toString()` gives the string, and `utf8()` a copy of its bytes. Two compare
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
/** The length of `s`'s UTF-8, in bytes, throwing a `TypeError` unless `s` is a `Str`. */
export declare function strUtf8Length(s: Str): number;
/**
* Copy `s`'s UTF-8 into `into` at `at`, as a binding copies it into Rust, throwing a
* `TypeError` unless `s` is a `Str` and a `RangeError` for an offset that is no
* non-negative integer or where it does not fit. Nothing gets
* a view of the bytes `s` holds, so every `Str` stays UTF-8.
*/
export declare function strUtf8Into(s: Str, into: Uint8Array, at: number): void;
/** Text to intern permanently in each export that receives it. */
export declare class StaticStr {
	#private;
	constructor(text: string | Str);
}
/** A binding runtime's only: the byte length of a StaticStr snapshot. */
export declare function staticStrLength(v: StaticStr): number;
/** A binding runtime's only: copy a StaticStr snapshot into Rust memory. */
export declare function staticStrInto(v: StaticStr, into: Uint8Array, at: number): void;
/** An immutable byte snapshot to intern permanently in each receiving export. */
export declare class StaticBytes {
	#private;
	constructor(bytes: Uint8Array);
}
/** A binding runtime's only: the byte length of a StaticBytes snapshot. */
export declare function staticBytesLength(v: StaticBytes): number;
/** A binding runtime's only: copy a StaticBytes snapshot into Rust memory. */
export declare function staticBytesInto(v: StaticBytes, into: Uint8Array, at: number): void;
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
/**
* A binding runtime's only: install a pending call's cancellation, which rejects it with
* the reason it is given (`Cancelled` from `cancel`, `signal.reason` from `withSignal`),
* and keep the original closure. The runtime calls what it returns as the call settles,
* however it settles, which stops it listening to its signals.
*/
export declare function registerCall(call: Call<unknown>, cancel: (reason: unknown) => void): () => void;
/** A binding runtime's only: a call's original cancellation, from any binding runtime. */
export declare function callCancel(promise: Promise<unknown>): (() => void) | undefined;
/** The `Call` of a future ready at its first poll, with `value`. */
export declare function ready<T>(value: T): Call<T>;
/** The `Call` of a future whose first poll failed with `error`. */
export declare function failed<T>(error: unknown): Call<T>;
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
export type Tagged<
	T,
	Tag extends string
> = T & {
	readonly [rustTagBrand]: Tag;
};
/** Rust's unsized UTF-8 text `str`, the referent of `StrRef` (`Ref<str>`), distinct from owned `Str`. */
export interface str {
	readonly [strBrand]: "str";
}
/** Rust's fixed-size array `[T; N]` as a borrow referent, distinct from slices and `Vec<T>`. */
export type FixedArray<
	T,
	N extends number
> = readonly T[] & {
	readonly [fixedLenBrand]: N;
};
/**
* Recursively marks every property and array of `T` as `readonly`, leaving branded handles,
* primitives, typed arrays, and std value classes untouched.
*/
export type DeepReadonly<T> = T extends string | number | boolean | bigint | symbol | undefined | null | ((...args: never[]) => unknown) | U64Limbs | I64Limbs | U128Limbs | I128Limbs | F32Nan | F64Nan | Str | Char | Bytes | NonZero<Integer> | Ref<unknown> | Uint8Array | Int8Array | Uint16Array | Int16Array | Uint32Array | Int32Array | BigUint64Array | BigInt64Array | Float32Array | Float64Array ? T : T extends ReadonlyMap<infer K, infer V> ? ReadonlyMap<DeepReadonly<K>, DeepReadonly<V>> : T extends ReadonlySet<infer V> ? ReadonlySet<DeepReadonly<V>> : T extends readonly [infer H, ...infer Rest] ? readonly [DeepReadonly<H>, ...DeepReadonly<Rest>] : T extends readonly (infer U)[] ? readonly DeepReadonly<U>[] : { readonly [K in keyof T]: DeepReadonly<T[K]> };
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
export declare function copyBytes(bytes: ReadonlyBytes): Uint8Array<ArrayBuffer>;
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
/** A binding runtime's only: construct a non-owning `Ref<T>` over a Rust `std_ref`. */
export declare function refMake<T>(raw: RawRef, ops: RefOps, tag: string, length?: number, keep?: unknown): Ref<T>;
/** A binding runtime's only: construct a disposable `OwnedRef<T>` over a Rust value node. */
export declare function refMakeOwned<T>(raw: RawRef, ops: RefOps, tag: string, token: unknown, length?: number): OwnedRef<T>;
/** A binding runtime's only: construct a non-owning `ReadonlyBytes` over a Rust `std_bytes_ref`. */
export declare function bytesRefMake(raw: RawRef, ops: RefOps, length?: number, keep?: unknown): ReadonlyBytes;
/** A binding runtime's only: construct a disposable `OwnedReadonlyBytes` over a Rust buffer. */
export declare function bytesRefMakeOwned(raw: RawRef, ops: RefOps, token: unknown, length?: number): OwnedReadonlyBytes;
/** A binding runtime's only: construct a non-owning `StrRef` over a Rust `std_str_ref`. */
export declare function strRefMake(raw: RawRef, ops: RefOps, length?: number, keep?: unknown): StrRef;
/** A binding runtime's only: construct a disposable `OwnedStrRef` over a Rust UTF-8 buffer. */
export declare function strRefMakeOwned(raw: RawRef, ops: RefOps, token: unknown, length?: number): OwnedStrRef;
/**
* A binding runtime's only: read the 4-word `RawRef` of `v` if it is a borrowed ref from `ops`
* matching `tag`, `null` if it is a borrowed ref from another runtime instance, or `undefined`
* if it is not a ref wrapper (e.g., an owned handle or JS value). Throws if an owned ref was
* already disposed or its Rust ABI tag does not match `tag`.
*/
export declare function refRead(v: unknown, ops: RefOps, tag?: string): RawRef | null | undefined;
/** A binding runtime's only: whether `v` is a borrowed ref wrapper from any runtime instance. */
export declare function isRef(v: unknown): boolean;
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
/** A binding runtime's only: what this library does for the addon of `ops`. */
export declare function addonMake(ops: AddonOps): Addon;
/** A stream's items, as `for await` takes them, by a name no export's can hide. */
export type Stream<T> = AsyncIterableIterator<T>;
/**
* A stream's items, as an async iterator calling `next` once for each: it ends where
* `next` gives `none`, or with `fallible` at an `Ok` of `none`, and yields an `Err` last.
* It reads nothing ahead, and `return` cancels a pending `next` in Rust.
*/
export declare function values<T>(next: () => Call<unknown>, none: unknown, fallible: boolean): Stream<T>;
/**
* A `ReadableStream` of `items`, such as a type's `values(self)`, each read pulling the next
* item, as given, and none ahead. Cancelling it returns the iterator, cancelling a pending
* `next` in Rust, and disposes an item that arrives after.
*/
export declare function readableStream<T>(items: AsyncIterable<T>): ReadableStream<T>;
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
export declare function readableByteStream(chunks: AsyncIterable<ByteChunk | Result<ByteChunk, unknown>>): ReadableStream<Uint8Array<ArrayBuffer>>;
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
export declare function writableByteStream(sink: ByteSink): WritableStream<Uint8Array>;
export {};
