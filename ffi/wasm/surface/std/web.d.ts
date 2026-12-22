// std.ts
declare const brand: unique symbol;
export type U64Limbs = {
    readonly hi: number;
    readonly lo: number;
    readonly [brand]: "u64";
};
export type I64Limbs = {
    readonly hi: number;
    readonly lo: number;
    readonly [brand]: "i64";
};
export type U128Limbs = {
    readonly hi: number;
    readonly w2: number;
    readonly w1: number;
    readonly lo: number;
    readonly [brand]: "u128";
};
export type I128Limbs = {
    readonly hi: number;
    readonly w2: number;
    readonly w1: number;
    readonly lo: number;
    readonly [brand]: "i128";
};
type Num<T extends string> = number & {
    readonly [brand]?: T;
};
export type u64 = Num<"u64"> | U64Limbs;
export type i64 = Num<"i64"> | I64Limbs;
export type u128 = Num<"u128"> | U128Limbs;
export type i128 = Num<"i128"> | I128Limbs;
export type F32Nan = {
    readonly bits: number;
    readonly [brand]: "f32";
};
export type F64Nan = {
    readonly hi: number;
    readonly lo: number;
    readonly [brand]: "f64";
};
export type f32 = Num<"f32"> | F32Nan;
export type f64 = Num<"f64"> | F64Nan;
export type Result<T, E> = {
    readonly ok: true;
    readonly value: T;
} | {
    readonly ok: false;
    readonly error: E;
};
export declare function Ok<T>(value: T): Result<T, never>;
export declare function Err<E>(error: E): Result<never, E>;
export declare class UnitError extends Error {
    constructor();
}
export declare const None: unique symbol;
export type None = typeof None;
export type Option<T> = {
    readonly value: T;
} | None;
export declare function Some<T>(value: T): Option<T>;
export type Place<T> = {
    v: T;
};
export type Duration = {
    readonly secs: u64;
    readonly nanos: number;
};
export type PathBuf = {
    readonly bytes: Uint8Array;
};
export type Ipv4Addr = {
    readonly octets: Uint8Array;
};
export type Ipv6Addr = {
    readonly octets: Uint8Array;
};
export type IpAddr = {
    readonly tag: "V4";
    readonly _0: Ipv4Addr;
} | {
    readonly tag: "V6";
    readonly _0: Ipv6Addr;
};
export type SocketAddrV4 = {
    readonly ip: Ipv4Addr;
    readonly port: number;
};
export type SocketAddrV6 = {
    readonly ip: Ipv6Addr;
    readonly port: number;
    readonly flowinfo: number;
    readonly scopeId: number;
};
export type SocketAddr = {
    readonly tag: "V4";
    readonly _0: SocketAddrV4;
} | {
    readonly tag: "V6";
    readonly _0: SocketAddrV6;
};
export type SeekFrom = "Start" | "Current" | "End";
export interface Reader {
    read(buffer: Uint8Array): number;
    seek(offset: u64 | i64, from: SeekFrom): u64;
}
export type Call<T> = Promise<T> & {
    cancel(): void;
    withSignal(signal: AbortSignal): Call<T>;
};
export declare class Cancelled extends Error {
    constructor();
}
export type Waker = {
    wake(): void;
    [Symbol.dispose](): void;
};
export declare function int(v: number, min: number, max: number, what: string): number;
export declare function f32Number(v: f32): number;
export declare function f64Number(v: f64): number;
export declare function u64Of(hi: number, lo: number): u64;
export declare function i64Of(hi: number, lo: number): i64;
export declare function u64Halves(v: u64): [number, number];
export declare function i64Halves(v: i64): [number, number];
export declare function u64Big(v: u64): bigint;
export declare function i64Big(v: i64): bigint;
export declare function u64OfBig(v: bigint): u64;
export declare function i64OfBig(v: bigint): i64;
export declare function u64ToBig(v: u64): bigint;
export declare function i64ToBig(v: i64): bigint;
export declare function u128ToBig(v: u128): bigint;
export declare function i128ToBig(v: i128): bigint;
export declare function u64FromBig(v: bigint): u64;
export declare function i64FromBig(v: bigint): i64;
export declare function u128FromBig(v: bigint): u128;
export declare function i128FromBig(v: bigint): i128;
export declare function i128Of(hi: number, w2: number, w1: number, lo: number): i128;
export declare function i128Words(v: i128): [number, number, number, number];
export interface Lender {
    at(lent: unknown, b: Bytes, i: number): number;
    slice(lent: unknown, b: Bytes, from: number, to: number): Uint8Array<ArrayBuffer>;
    copyInto?(lent: unknown, b: Bytes, from: number, into: Uint8Array): void;
    clone(lent: unknown, b: Bytes): Bytes;
    free(lent: unknown, b: Bytes): void;
}
export declare class Bytes {
    #private;
    private constructor();
    get length(): number;
    at(index: number): number | undefined;
    slice(start?: number, end?: number): Uint8Array<ArrayBuffer>;
    clone(): Bytes;
    [Symbol.iterator](): IterableIterator<number>;
    [Symbol.dispose](): void;
}
export declare function bytes(data: Uint8Array): Bytes;
export declare function bytesFromLender(lender: Lender, lent: unknown, length: number): Bytes;
export declare function bytesFromCopy(copy: Uint8Array): Bytes;
export declare function bytesArg(b: Bytes, lender: Lender, hold: boolean): unknown;
export declare function bytesRelease(b: Bytes, lender: Lender): void;
export declare function bytesIsLent(b: Bytes): boolean;
export declare function bytesClosed(b: Bytes): boolean;
export declare function bytesCopy(b: Bytes): Uint8Array | undefined;
export declare class Str {
    #private;
    private constructor();
    toString(): string;
    toJSON(): string;
    utf8(): Uint8Array<ArrayBuffer>;
}
export declare function str(text: string): Str;
export declare function strFromUtf8(utf8: Uint8Array): Str;
export declare function strUtf8Length(s: Str): number;
export declare function strUtf8Into(s: Str, into: Uint8Array, at: number): void;
export declare class StaticStr {
    #private;
    constructor(text: string | Str);
}
export declare function staticStrLength(v: StaticStr): number;
export declare function staticStrInto(v: StaticStr, into: Uint8Array, at: number): void;
export declare class StaticBytes {
    #private;
    constructor(bytes: Uint8Array);
}
export declare function staticBytesLength(v: StaticBytes): number;
export declare function staticBytesInto(v: StaticBytes, into: Uint8Array, at: number): void;
export declare class Char {
    #private;
    private constructor();
    get codePoint(): number;
    toString(): string;
    toJSON(): string;
}
export declare function char(text: string): Char;
export declare function charCode(code: number): Char;
export declare function charOf(c: Char): number;
type Integer = number | u64 | i64 | u128 | i128;
export declare class NonZero<T extends Integer> {
    #private;
    private constructor();
    get value(): T;
    toString(): string;
    toJSON(): T;
}
export declare function nonZero(v: number): NonZero<number>;
export declare function nonZero<T extends Integer>(v: T): NonZero<T>;
export declare function nonZeroGet<T extends Integer>(n: NonZero<T>): T;
export declare function statusError(n: number, what: string, holder?: string): Error;
export declare function registerCall(call: Call<unknown>, cancel: (reason: unknown) => void): () => void;
export declare function callCancel(promise: Promise<unknown>): (() => void) | undefined;
export declare function ready<T>(value: T): Call<T>;
export declare function failed<T>(error: unknown): Call<T>;
declare const refBrand: unique symbol;
declare const refMutBrand: unique symbol;
declare const ownedBrand: unique symbol;
declare const sliceBrand: unique symbol;
declare const sliceMutBrand: unique symbol;
declare const strBrand: unique symbol;
declare const fixedLenBrand: unique symbol;
declare const rustTagBrand: unique symbol;
export type Tagged<T, Tag extends string> = T & {
    readonly [rustTagBrand]: Tag;
};
export interface str {
    readonly [strBrand]: "str";
}
export type FixedArray<T, N extends number> = readonly T[] & {
    readonly [fixedLenBrand]: N;
};
export type DeepReadonly<T> = T extends string | number | boolean | bigint | symbol | undefined | null | ((...args: never[]) => unknown) | U64Limbs | I64Limbs | U128Limbs | I128Limbs | F32Nan | F64Nan | Str | Char | Bytes | NonZero<Integer> | Ref<unknown> | Uint8Array | Int8Array | Uint16Array | Int16Array | Uint32Array | Int32Array | BigUint64Array | BigInt64Array | Float32Array | Float64Array ? T : T extends ReadonlyMap<infer K, infer V> ? ReadonlyMap<DeepReadonly<K>, DeepReadonly<V>> : T extends ReadonlySet<infer V> ? ReadonlySet<DeepReadonly<V>> : T extends readonly [infer H, ...infer Rest] ? readonly [DeepReadonly<H>, ...DeepReadonly<Rest>] : T extends readonly (infer U)[] ? readonly DeepReadonly<U>[] : {
    readonly [K in keyof T]: DeepReadonly<T[K]>;
};
export interface Ref<out T> {
    readonly [refBrand]: () => T;
}
export interface RefMut<in out T> extends Ref<T> {
    readonly [refMutBrand]: (value: T) => T;
}
export interface Owned<in out T> extends RefMut<T> {
    readonly [ownedBrand]: (value: T) => T;
    [Symbol.dispose](): void;
}
export interface Slice<out T> extends Ref<readonly T[]> {
    readonly [sliceBrand]: () => T;
    readonly length: number;
}
export interface SliceMut<in out T> extends Slice<T>, RefMut<readonly T[]> {
    readonly [sliceMutBrand]: (value: T) => T;
}
export interface ReadonlyBytes extends Slice<Tagged<number, "u8">> {
    readonly length: number;
    at(index: number): number | undefined;
    slice(start?: number, end?: number): Uint8Array<ArrayBuffer>;
    subarray(start?: number, end?: number): ReadonlyBytes;
    [Symbol.iterator](): IterableIterator<number>;
}
export interface StrRef extends Ref<str> {
    readonly length: number;
    toString(): string;
    toJSON(): string;
    utf8(): Uint8Array<ArrayBuffer>;
    asBytes(): ReadonlyBytes;
}
export interface BytesRefMut extends ReadonlyBytes, SliceMut<Tagged<number, "u8">> {
    readonly length: number;
}
export interface StrRefMut extends StrRef, RefMut<str> {
}
export interface OwnedRef<out T> extends Ref<T>, Disposable {
}
export interface OwnedRefMut<in out T> extends RefMut<T>, Disposable {
}
export interface OwnedSlice<out T> extends Slice<T>, Disposable {
}
export interface OwnedReadonlyBytes extends ReadonlyBytes, Disposable {
}
export interface OwnedStrRef extends StrRef, Disposable {
}
export declare function copyBytes(bytes: ReadonlyBytes): Uint8Array<ArrayBuffer>;
export interface RawRef {
    readonly ptr: number | bigint;
    readonly len: number | bigint;
    readonly node: number | bigint;
    readonly epoch: bigint;
}
export interface RefOps {
    check(): void;
    readBytes(ptr: number | bigint, len: number, node: number | bigint, epoch: bigint): Uint8Array<ArrayBuffer>;
    free(raw: RawRef, token: unknown): void;
}
export declare function refMake<T>(raw: RawRef, ops: RefOps, tag: string, length?: number, keep?: unknown): Ref<T>;
export declare function refMakeOwned<T>(raw: RawRef, ops: RefOps, tag: string, token: unknown, length?: number): OwnedRef<T>;
export declare function bytesRefMake(raw: RawRef, ops: RefOps, length?: number, keep?: unknown): ReadonlyBytes;
export declare function bytesRefMakeOwned(raw: RawRef, ops: RefOps, token: unknown, length?: number): OwnedReadonlyBytes;
export declare function strRefMake(raw: RawRef, ops: RefOps, length?: number, keep?: unknown): StrRef;
export declare function strRefMakeOwned(raw: RawRef, ops: RefOps, token: unknown, length?: number): OwnedStrRef;
export declare function refRead(v: unknown, ops: RefOps, tag?: string): RawRef | null | undefined;
export declare function isRef(v: unknown): boolean;
export type AddonOps = {
    close(id: number): void;
    free(id: number): void;
    at(id: number, i: number): number;
    slice(id: number, from: number, to: number): Uint8Array<ArrayBuffer>;
    clone(id: number): Bytes;
    readBytes(node: number | bigint, at: number, len: number): Uint8Array<ArrayBuffer>;
    wake(id: number): void;
    settle(id: number, rejected: boolean, result: unknown): void;
    cancel(id: number, reason: unknown): void;
    sink(...values: unknown[]): void;
};
export type Addon = {
    opaque(sealed: bigint): object;
    handle(id: number): object;
    lent(id: number): object;
    id(v: unknown): number | bigint | undefined;
    bytes(id: number, length: number): Bytes;
    copied(scratch: Uint8Array, length: number): Bytes;
    bytesArg(v: unknown): unknown;
    tagged(tag: string): readonly [Borrow, Refer];
    waker(id: number): Waker;
    subscribe(v: PromiseLike<unknown>, id: number): void;
    pend(call: Call<unknown>, id: number): void;
    settled(call: Call<unknown>): void;
    stream(next: (receiver: unknown) => Call<unknown>, receiver: unknown, none: unknown, fallible: boolean): Stream<unknown>;
    maker(names: readonly string[], how: readonly number[]): (...values: unknown[]) => object;
    reader(names: readonly string[], how: readonly number[]): Read;
    readonly done: Result<undefined, never>;
};
type Read = (v: Record<string, unknown>, borrow?: Borrow, receiver?: unknown) => void;
type Borrow = (v: unknown) => number | bigint | null | undefined;
type Refer = (node: number | bigint, len: number, length: number, keep: unknown) => object;
export declare function addonMake(ops: AddonOps): Addon;
export type Stream<T> = AsyncIterableIterator<T>;
export declare function values<T>(next: () => Call<unknown>, none: unknown, fallible: boolean): Stream<T>;
export declare function readableStream<T>(items: AsyncIterable<T>): ReadableStream<T>;
export type ByteChunk = Bytes | Uint8Array;
export declare function readableByteStream(chunks: AsyncIterable<ByteChunk | Result<ByteChunk, unknown>>): ReadableStream<Uint8Array<ArrayBuffer>>;
export interface ByteSink {
    write(chunk: Uint8Array, signal?: AbortSignal): unknown;
    close?(signal?: AbortSignal): unknown;
    abort?(reason: unknown): unknown;
}
export declare function writableByteStream(sink: ByteSink): WritableStream<Uint8Array>;
export {};
