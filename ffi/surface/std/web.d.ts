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
export declare function strFromRust(utf8: Uint8Array<ArrayBuffer>): Str;
export declare function strUtf8(s: Str): Uint8Array<ArrayBuffer>;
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
export declare function registerCall(call: Call<unknown>, cancel: () => void): void;
export declare function callCancel(promise: Promise<unknown>): (() => void) | undefined;
export declare function ready<T>(value: T): Call<T>;
export declare function failed<T>(error: unknown): Call<T>;
export type Stream<T> = AsyncIterableIterator<T>;
export declare function values<T>(next: () => Call<unknown>, none: unknown, fallible: boolean): Stream<T>;
export {};
