import * as $api from "./candidate.ts";
namespace $compat {
type Check<T, U extends T> = U;
type Writable<T> = { -readonly [K in keyof T]: T[K] };
type Equal<X, Y> = (<T>() => T extends X ? 1 : 2) extends (<T>() => T extends Y ? 1 : 2) ? true : false;
type WriteKeys<T> = { [K in keyof T]-?: Equal<Pick<T,K>, Writable<Pick<T,K>>> extends true ? K : never }[keyof T];
export type $old0_U64Limbs = {
	readonly hi: number;
	readonly lo: number;
	readonly [brand]: "u64";
};
type $check1 = Check<$old0_U64Limbs, $api.U64Limbs>;
type $check2 = Check<$api.U64Limbs, $old0_U64Limbs>;
type $check3 = Check<keyof $api.U64Limbs, keyof $old0_U64Limbs>;
type $check4 = Check<WriteKeys<$api.U64Limbs>, WriteKeys<$old0_U64Limbs>>;
export type $old5_I64Limbs = {
	readonly hi: number;
	readonly lo: number;
	readonly [brand]: "i64";
};
type $check6 = Check<$old5_I64Limbs, $api.I64Limbs>;
type $check7 = Check<$api.I64Limbs, $old5_I64Limbs>;
type $check8 = Check<keyof $api.I64Limbs, keyof $old5_I64Limbs>;
type $check9 = Check<WriteKeys<$api.I64Limbs>, WriteKeys<$old5_I64Limbs>>;
export type $old10_U128Limbs = {
	readonly hi: number;
	readonly w2: number;
	readonly w1: number;
	readonly lo: number;
	readonly [brand]: "u128";
};
type $check11 = Check<$old10_U128Limbs, $api.U128Limbs>;
type $check12 = Check<$api.U128Limbs, $old10_U128Limbs>;
type $check13 = Check<keyof $api.U128Limbs, keyof $old10_U128Limbs>;
type $check14 = Check<WriteKeys<$api.U128Limbs>, WriteKeys<$old10_U128Limbs>>;
export type $old15_I128Limbs = {
	readonly hi: number;
	readonly w2: number;
	readonly w1: number;
	readonly lo: number;
	readonly [brand]: "i128";
};
type $check16 = Check<$old15_I128Limbs, $api.I128Limbs>;
type $check17 = Check<$api.I128Limbs, $old15_I128Limbs>;
type $check18 = Check<keyof $api.I128Limbs, keyof $old15_I128Limbs>;
type $check19 = Check<WriteKeys<$api.I128Limbs>, WriteKeys<$old15_I128Limbs>>;
type Num<T extends string> = number & {
	readonly [brand]?: T;
};
export type $old20_u64 = Num<"u64"> | U64Limbs;
type $check21 = Check<$old20_u64, $api.u64>;
type $check22 = Check<$api.u64, $old20_u64>;
type $check23 = Check<keyof $api.u64, keyof $old20_u64>;
type $check24 = Check<WriteKeys<$api.u64>, WriteKeys<$old20_u64>>;
export type $old25_i64 = Num<"i64"> | I64Limbs;
type $check26 = Check<$old25_i64, $api.i64>;
type $check27 = Check<$api.i64, $old25_i64>;
type $check28 = Check<keyof $api.i64, keyof $old25_i64>;
type $check29 = Check<WriteKeys<$api.i64>, WriteKeys<$old25_i64>>;
export type $old30_u128 = Num<"u128"> | U128Limbs;
type $check31 = Check<$old30_u128, $api.u128>;
type $check32 = Check<$api.u128, $old30_u128>;
type $check33 = Check<keyof $api.u128, keyof $old30_u128>;
type $check34 = Check<WriteKeys<$api.u128>, WriteKeys<$old30_u128>>;
export type $old35_i128 = Num<"i128"> | I128Limbs;
type $check36 = Check<$old35_i128, $api.i128>;
type $check37 = Check<$api.i128, $old35_i128>;
type $check38 = Check<keyof $api.i128, keyof $old35_i128>;
type $check39 = Check<WriteKeys<$api.i128>, WriteKeys<$old35_i128>>;
export type $old40_F32Nan = {
	readonly bits: number;
	readonly [brand]: "f32";
};
type $check41 = Check<$old40_F32Nan, $api.F32Nan>;
type $check42 = Check<$api.F32Nan, $old40_F32Nan>;
type $check43 = Check<keyof $api.F32Nan, keyof $old40_F32Nan>;
type $check44 = Check<WriteKeys<$api.F32Nan>, WriteKeys<$old40_F32Nan>>;
export type $old45_F64Nan = {
	readonly hi: number;
	readonly lo: number;
	readonly [brand]: "f64";
};
type $check46 = Check<$old45_F64Nan, $api.F64Nan>;
type $check47 = Check<$api.F64Nan, $old45_F64Nan>;
type $check48 = Check<keyof $api.F64Nan, keyof $old45_F64Nan>;
type $check49 = Check<WriteKeys<$api.F64Nan>, WriteKeys<$old45_F64Nan>>;
export type $old50_f32 = Num<"f32"> | F32Nan;
type $check51 = Check<$old50_f32, $api.f32>;
type $check52 = Check<$api.f32, $old50_f32>;
type $check53 = Check<keyof $api.f32, keyof $old50_f32>;
type $check54 = Check<WriteKeys<$api.f32>, WriteKeys<$old50_f32>>;
export type $old55_f64 = Num<"f64"> | F64Nan;
type $check56 = Check<$old55_f64, $api.f64>;
type $check57 = Check<$api.f64, $old55_f64>;
type $check58 = Check<keyof $api.f64, keyof $old55_f64>;
type $check59 = Check<WriteKeys<$api.f64>, WriteKeys<$old55_f64>>;
export type $old60_Result<
	T,
	E
> = {
	readonly ok: true;
	readonly value: T;
} | {
	readonly ok: false;
	readonly error: E;
};
type $check61<T, E> = Check<$old60_Result<T, E>, $api.Result<T, E>>;
type $check62<T, E> = Check<$api.Result<T, E>, $old60_Result<T, E>>;
type $check63<T, E> = Check<keyof $api.Result<T, E>, keyof $old60_Result<T, E>>;
type $check64<T, E> = Check<WriteKeys<$api.Result<T, E>>, WriteKeys<$old60_Result<T, E>>>;
export declare function $old65_Ok<T>(value: T): Result<T, never>;
type $check66 = Check<typeof $old65_Ok, typeof $api.Ok>;
function $call67<T>(value: T) { { const $result: Result<T, never> = $api.Ok<T>(value); } }
export declare function $old68_Err<E>(error: E): Result<never, E>;
type $check69 = Check<typeof $old68_Err, typeof $api.Err>;
function $call70<E>(error: E) { { const $result: Result<never, E> = $api.Err<E>(error); } }
export declare class $old71_UnitError extends Error {
	constructor();
}
type $check72 = Check<Pick<$old71_UnitError, keyof $old71_UnitError>, $api.UnitError>;
type $check73 = Check<keyof $api.UnitError, keyof $old71_UnitError>;
type $check74 = Check<WriteKeys<$api.UnitError>, WriteKeys<$old71_UnitError>>;
type $check75 = Check<Omit<typeof $old71_UnitError, "prototype">, typeof $api.UnitError>;
function $call76() { new $api.UnitError(); }
type $check78 = Check<true, typeof $api.None extends symbol ? symbol extends typeof $api.None ? false : true : false>;
export type $old79_None = typeof None;
type $check80 = Check<$old79_None, $api.None>;
type $check81 = Check<$api.None, $old79_None>;
type $check82 = Check<keyof $api.None, keyof $old79_None>;
type $check83 = Check<WriteKeys<$api.None>, WriteKeys<$old79_None>>;
export type $old84_Option<T> = {
	readonly value: T;
} | None;
type $check85<T> = Check<$old84_Option<T>, $api.Option<T>>;
type $check86<T> = Check<$api.Option<T>, $old84_Option<T>>;
type $check87<T> = Check<keyof $api.Option<T>, keyof $old84_Option<T>>;
type $check88<T> = Check<WriteKeys<$api.Option<T>>, WriteKeys<$old84_Option<T>>>;
export declare function $old89_Some<T>(value: T): Option<T>;
type $check90 = Check<typeof $old89_Some, typeof $api.Some>;
function $call91<T>(value: T) { { const $result: Option<T> = $api.Some<T>(value); } }
export type $old92_Place<T> = {
	v: T;
};
type $check93<T> = Check<$old92_Place<T>, $api.Place<T>>;
type $check94<T> = Check<$api.Place<T>, $old92_Place<T>>;
type $check95<T> = Check<keyof $api.Place<T>, keyof $old92_Place<T>>;
type $check96<T> = Check<WriteKeys<$api.Place<T>>, WriteKeys<$old92_Place<T>>>;
export type $old97_Duration = {
	readonly secs: u64;
	readonly nanos: number;
};
type $check98 = Check<$old97_Duration, $api.Duration>;
type $check99 = Check<$api.Duration, $old97_Duration>;
type $check100 = Check<keyof $api.Duration, keyof $old97_Duration>;
type $check101 = Check<WriteKeys<$api.Duration>, WriteKeys<$old97_Duration>>;
export type $old102_PathBuf = {
	readonly bytes: Uint8Array;
};
type $check103 = Check<$old102_PathBuf, $api.PathBuf>;
type $check104 = Check<$api.PathBuf, $old102_PathBuf>;
type $check105 = Check<keyof $api.PathBuf, keyof $old102_PathBuf>;
type $check106 = Check<WriteKeys<$api.PathBuf>, WriteKeys<$old102_PathBuf>>;
export type $old107_Ipv4Addr = {
	readonly octets: Uint8Array;
};
type $check108 = Check<$old107_Ipv4Addr, $api.Ipv4Addr>;
type $check109 = Check<$api.Ipv4Addr, $old107_Ipv4Addr>;
type $check110 = Check<keyof $api.Ipv4Addr, keyof $old107_Ipv4Addr>;
type $check111 = Check<WriteKeys<$api.Ipv4Addr>, WriteKeys<$old107_Ipv4Addr>>;
export type $old112_Ipv6Addr = {
	readonly octets: Uint8Array;
};
type $check113 = Check<$old112_Ipv6Addr, $api.Ipv6Addr>;
type $check114 = Check<$api.Ipv6Addr, $old112_Ipv6Addr>;
type $check115 = Check<keyof $api.Ipv6Addr, keyof $old112_Ipv6Addr>;
type $check116 = Check<WriteKeys<$api.Ipv6Addr>, WriteKeys<$old112_Ipv6Addr>>;
export type $old117_IpAddr = {
	readonly tag: "V4";
	readonly _0: Ipv4Addr;
} | {
	readonly tag: "V6";
	readonly _0: Ipv6Addr;
};
type $check118 = Check<$old117_IpAddr, $api.IpAddr>;
type $check119 = Check<$api.IpAddr, $old117_IpAddr>;
type $check120 = Check<keyof $api.IpAddr, keyof $old117_IpAddr>;
type $check121 = Check<WriteKeys<$api.IpAddr>, WriteKeys<$old117_IpAddr>>;
export type $old122_SocketAddrV4 = {
	readonly ip: Ipv4Addr;
	readonly port: number;
};
type $check123 = Check<$old122_SocketAddrV4, $api.SocketAddrV4>;
type $check124 = Check<$api.SocketAddrV4, $old122_SocketAddrV4>;
type $check125 = Check<keyof $api.SocketAddrV4, keyof $old122_SocketAddrV4>;
type $check126 = Check<WriteKeys<$api.SocketAddrV4>, WriteKeys<$old122_SocketAddrV4>>;
export type $old127_SocketAddrV6 = {
	readonly ip: Ipv6Addr;
	readonly port: number;
	readonly flowinfo: number;
	readonly scopeId: number;
};
type $check128 = Check<$old127_SocketAddrV6, $api.SocketAddrV6>;
type $check129 = Check<$api.SocketAddrV6, $old127_SocketAddrV6>;
type $check130 = Check<keyof $api.SocketAddrV6, keyof $old127_SocketAddrV6>;
type $check131 = Check<WriteKeys<$api.SocketAddrV6>, WriteKeys<$old127_SocketAddrV6>>;
export type $old132_SocketAddr = {
	readonly tag: "V4";
	readonly _0: SocketAddrV4;
} | {
	readonly tag: "V6";
	readonly _0: SocketAddrV6;
};
type $check133 = Check<$old132_SocketAddr, $api.SocketAddr>;
type $check134 = Check<$api.SocketAddr, $old132_SocketAddr>;
type $check135 = Check<keyof $api.SocketAddr, keyof $old132_SocketAddr>;
type $check136 = Check<WriteKeys<$api.SocketAddr>, WriteKeys<$old132_SocketAddr>>;
export type $old137_SeekFrom = "Start" | "Current" | "End";
type $check138 = Check<$old137_SeekFrom, $api.SeekFrom>;
type $check139 = Check<$api.SeekFrom, $old137_SeekFrom>;
type $check140 = Check<keyof $api.SeekFrom, keyof $old137_SeekFrom>;
type $check141 = Check<WriteKeys<$api.SeekFrom>, WriteKeys<$old137_SeekFrom>>;
export interface $old142_Reader {
	/** Read up to `buffer.length` bytes into `buffer`, returning how many: 0 only at the end. */
	read(buffer: Uint8Array): number;
	/**
	* Move to `offset` from `from`, returning the position from the start. From `"Start"`,
	* `offset` is a `u64`, else an `i64`.
	*/
	seek(offset: u64 | i64, from: SeekFrom): u64;
}
type $check143 = Check<$old142_Reader, $api.Reader>;
type $check144 = Check<$api.Reader, $old142_Reader>;
type $check145 = Check<keyof $api.Reader, keyof $old142_Reader>;
type $check146 = Check<WriteKeys<$api.Reader>, WriteKeys<$old142_Reader>>;
function $call147(buffer: Uint8Array) { { const $result: number = (null! as $api.Reader)["read"](buffer); } }
function $call148(offset: u64 | i64, from: SeekFrom) { { const $result: u64 = (null! as $api.Reader)["seek"](offset, from); } }
export type $old149_Call<T> = Promise<T> & {
	/** Cancel it in Rust unless it finished, losing nothing: it then rejects with `Cancelled`. */
	cancel(): void;
};
type $check150<T> = Check<$old149_Call<T>, $api.Call<T>>;
type $check151<T> = Check<$api.Call<T>, $old149_Call<T>>;
type $check152<T> = Check<keyof $api.Call<T>, keyof $old149_Call<T>>;
type $check153<T> = Check<WriteKeys<$api.Call<T>>, WriteKeys<$old149_Call<T>>>;
export declare class $old154_Cancelled extends Error {
	constructor();
}
type $check155 = Check<Pick<$old154_Cancelled, keyof $old154_Cancelled>, $api.Cancelled>;
type $check156 = Check<keyof $api.Cancelled, keyof $old154_Cancelled>;
type $check157 = Check<WriteKeys<$api.Cancelled>, WriteKeys<$old154_Cancelled>>;
type $check158 = Check<Omit<typeof $old154_Cancelled, "prototype">, typeof $api.Cancelled>;
function $call159() { new $api.Cancelled(); }
export type $old160_Waker = {
	wake(): void;
	[Symbol.dispose](): void;
};
type $check161 = Check<$old160_Waker, $api.Waker>;
type $check162 = Check<$api.Waker, $old160_Waker>;
type $check163 = Check<keyof $api.Waker, keyof $old160_Waker>;
type $check164 = Check<WriteKeys<$api.Waker>, WriteKeys<$old160_Waker>>;
export declare function $old165_int(v: number, min: number, max: number, what: string): number;
type $check166 = Check<typeof $old165_int, typeof $api.int>;
function $call167(v: number, min: number, max: number, what: string) { { const $result: number = $api.int(v, min, max, what); } }
export declare function $old168_f32Number(v: f32): number;
type $check169 = Check<typeof $old168_f32Number, typeof $api.f32Number>;
function $call170(v: f32) { { const $result: number = $api.f32Number(v); } }
export declare function $old171_f64Number(v: f64): number;
type $check172 = Check<typeof $old171_f64Number, typeof $api.f64Number>;
function $call173(v: f64) { { const $result: number = $api.f64Number(v); } }
export declare function $old174_u64Of(hi: number, lo: number): u64;
type $check175 = Check<typeof $old174_u64Of, typeof $api.u64Of>;
function $call176(hi: number, lo: number) { { const $result: u64 = $api.u64Of(hi, lo); } }
export declare function $old177_i64Of(hi: number, lo: number): i64;
type $check178 = Check<typeof $old177_i64Of, typeof $api.i64Of>;
function $call179(hi: number, lo: number) { { const $result: i64 = $api.i64Of(hi, lo); } }
export declare function $old180_u64Halves(v: u64): [number, number];
type $check181 = Check<typeof $old180_u64Halves, typeof $api.u64Halves>;
function $call182(v: u64) { { const $result: [number, number] = $api.u64Halves(v); } }
export declare function $old183_i64Halves(v: i64): [number, number];
type $check184 = Check<typeof $old183_i64Halves, typeof $api.i64Halves>;
function $call185(v: i64) { { const $result: [number, number] = $api.i64Halves(v); } }
export declare function $old186_u64Big(v: u64): bigint;
type $check187 = Check<typeof $old186_u64Big, typeof $api.u64Big>;
function $call188(v: u64) { { const $result: bigint = $api.u64Big(v); } }
export declare function $old189_i64Big(v: i64): bigint;
type $check190 = Check<typeof $old189_i64Big, typeof $api.i64Big>;
function $call191(v: i64) { { const $result: bigint = $api.i64Big(v); } }
export declare function $old192_u64OfBig(v: bigint): u64;
type $check193 = Check<typeof $old192_u64OfBig, typeof $api.u64OfBig>;
function $call194(v: bigint) { { const $result: u64 = $api.u64OfBig(v); } }
export declare function $old195_i64OfBig(v: bigint): i64;
type $check196 = Check<typeof $old195_i64OfBig, typeof $api.i64OfBig>;
function $call197(v: bigint) { { const $result: i64 = $api.i64OfBig(v); } }
export declare function $old198_u64ToBig(v: u64): bigint;
type $check199 = Check<typeof $old198_u64ToBig, typeof $api.u64ToBig>;
function $call200(v: u64) { { const $result: bigint = $api.u64ToBig(v); } }
export declare function $old201_i64ToBig(v: i64): bigint;
type $check202 = Check<typeof $old201_i64ToBig, typeof $api.i64ToBig>;
function $call203(v: i64) { { const $result: bigint = $api.i64ToBig(v); } }
export declare function $old204_u128ToBig(v: u128): bigint;
type $check205 = Check<typeof $old204_u128ToBig, typeof $api.u128ToBig>;
function $call206(v: u128) { { const $result: bigint = $api.u128ToBig(v); } }
export declare function $old207_i128ToBig(v: i128): bigint;
type $check208 = Check<typeof $old207_i128ToBig, typeof $api.i128ToBig>;
function $call209(v: i128) { { const $result: bigint = $api.i128ToBig(v); } }
export declare function $old210_u64FromBig(v: bigint): u64;
type $check211 = Check<typeof $old210_u64FromBig, typeof $api.u64FromBig>;
function $call212(v: bigint) { { const $result: u64 = $api.u64FromBig(v); } }
export declare function $old213_i64FromBig(v: bigint): i64;
type $check214 = Check<typeof $old213_i64FromBig, typeof $api.i64FromBig>;
function $call215(v: bigint) { { const $result: i64 = $api.i64FromBig(v); } }
export declare function $old216_u128FromBig(v: bigint): u128;
type $check217 = Check<typeof $old216_u128FromBig, typeof $api.u128FromBig>;
function $call218(v: bigint) { { const $result: u128 = $api.u128FromBig(v); } }
export declare function $old219_i128FromBig(v: bigint): i128;
type $check220 = Check<typeof $old219_i128FromBig, typeof $api.i128FromBig>;
function $call221(v: bigint) { { const $result: i128 = $api.i128FromBig(v); } }
export declare function $old222_i128Of(hi: number, w2: number, w1: number, lo: number): i128;
type $check223 = Check<typeof $old222_i128Of, typeof $api.i128Of>;
function $call224(hi: number, w2: number, w1: number, lo: number) { { const $result: i128 = $api.i128Of(hi, w2, w1, lo); } }
export declare function $old225_i128Words(v: i128): [number, number, number, number];
type $check226 = Check<typeof $old225_i128Words, typeof $api.i128Words>;
function $call227(v: i128) { { const $result: [number, number, number, number] = $api.i128Words(v); } }
export interface $old228_Lender {
	/** The byte at `i` of the buffer, an index in bounds. */
	at(lent: unknown, b: Bytes, i: number): number;
	/** A copy of the buffer's bytes from `from` up to `to`, in bounds, `from` no more than `to`. */
	slice(lent: unknown, b: Bytes, from: number, to: number): Uint8Array<ArrayBuffer>;
	/** Free the buffer: its `Bytes` is disposed, and no call holds it. */
	free(lent: unknown, b: Bytes): void;
}
type $check229 = Check<$old228_Lender, $api.Lender>;
type $check230 = Check<$api.Lender, $old228_Lender>;
type $check231 = Check<keyof $api.Lender, keyof $old228_Lender>;
type $check232 = Check<WriteKeys<$api.Lender>, WriteKeys<$old228_Lender>>;
function $call233(lent: unknown, b: Bytes, i: number) { { const $result: number = (null! as $api.Lender)["at"](lent, b, i); } }
function $call234(lent: unknown, b: Bytes, from: number, to: number) { { const $result: Uint8Array<ArrayBuffer> = (null! as $api.Lender)["slice"](lent, b, from, to); } }
function $call235(lent: unknown, b: Bytes) { (null! as $api.Lender)["free"](lent, b); }
export declare class $old236_Bytes {
	#private;
	private constructor();
	/** How many bytes it holds. */
	get length(): number;
	/** The byte at `index`, from the end where it is negative, as `Uint8Array`'s `at`. */
	at(index: number): number | undefined;
	/** A copy of the bytes from `start` up to `end`, as `Uint8Array`'s `slice`. */
	slice(start?: number, end?: number): Uint8Array<ArrayBuffer>;
	/** Each byte in turn, each read as `at` reads it. */
	[Symbol.iterator](): IterableIterator<number>;
	/** Free Rust's buffer, once no call views it; again, it does nothing. */
	[Symbol.dispose](): void;
}
type $check237 = Check<Pick<$old236_Bytes, keyof $old236_Bytes>, $api.Bytes>;
type $check238 = Check<keyof $api.Bytes, keyof $old236_Bytes>;
type $check239 = Check<WriteKeys<$api.Bytes>, WriteKeys<$old236_Bytes>>;
type $check240 = Check<Omit<typeof $old236_Bytes, "prototype">, typeof $api.Bytes>;
function $call241(index: number) { { const $result: number | undefined = (null! as $api.Bytes)["at"](index); } }
function $call242(start?: number, end?: number) { { const $result: Uint8Array<ArrayBuffer> = (null! as $api.Bytes)["slice"](); } { const $result: Uint8Array<ArrayBuffer> = (null! as $api.Bytes)["slice"](start); } { const $result: Uint8Array<ArrayBuffer> = (null! as $api.Bytes)["slice"](start, end); } }
function $call243() { { const $result: IterableIterator<number> = (null! as $api.Bytes)[Symbol.iterator](); } }
function $call244() { (null! as $api.Bytes)[Symbol.dispose](); }
export declare function $old245_bytesFromLender(lender: Lender, lent: unknown, length: number): Bytes;
type $check246 = Check<typeof $old245_bytesFromLender, typeof $api.bytesFromLender>;
function $call247(lender: Lender, lent: unknown, length: number) { { const $result: Bytes = $api.bytesFromLender(lender, lent, length); } }
export declare function $old248_bytesFromCopy(copy: Uint8Array): Bytes;
type $check249 = Check<typeof $old248_bytesFromCopy, typeof $api.bytesFromCopy>;
function $call250(copy: Uint8Array) { { const $result: Bytes = $api.bytesFromCopy(copy); } }
export declare function $old251_bytesArg(b: Bytes, lender: Lender, hold: boolean): unknown;
type $check252 = Check<typeof $old251_bytesArg, typeof $api.bytesArg>;
function $call253(b: Bytes, lender: Lender, hold: boolean) { { const $result: unknown = $api.bytesArg(b, lender, hold); } }
export declare function $old254_bytesRelease(b: Bytes, lender: Lender): void;
type $check255 = Check<typeof $old254_bytesRelease, typeof $api.bytesRelease>;
function $call256(b: Bytes, lender: Lender) { $api.bytesRelease(b, lender); }
export declare function $old257_bytesIsLent(b: Bytes): boolean;
type $check258 = Check<typeof $old257_bytesIsLent, typeof $api.bytesIsLent>;
function $call259(b: Bytes) { { const $result: boolean = $api.bytesIsLent(b); } }
export declare function $old260_bytesClosed(b: Bytes): boolean;
type $check261 = Check<typeof $old260_bytesClosed, typeof $api.bytesClosed>;
function $call262(b: Bytes) { { const $result: boolean = $api.bytesClosed(b); } }
export declare function $old263_bytesCopy(b: Bytes): Uint8Array | undefined;
type $check264 = Check<typeof $old263_bytesCopy, typeof $api.bytesCopy>;
function $call265(b: Bytes) { { const $result: Uint8Array | undefined = $api.bytesCopy(b); } }
export declare class $old266_Str {
	#private;
	private constructor();
	/** Its text as a string. */
	toString(): string;
	/** Its text, as `JSON.stringify` writes it. */
	toJSON(): string;
	/** A copy of its UTF-8. */
	utf8(): Uint8Array<ArrayBuffer>;
}
type $check267 = Check<Pick<$old266_Str, keyof $old266_Str>, $api.Str>;
type $check268 = Check<keyof $api.Str, keyof $old266_Str>;
type $check269 = Check<WriteKeys<$api.Str>, WriteKeys<$old266_Str>>;
type $check270 = Check<Omit<typeof $old266_Str, "prototype">, typeof $api.Str>;
function $call271() { { const $result: string = (null! as $api.Str)["toString"](); } }
function $call272() { { const $result: string = (null! as $api.Str)["toJSON"](); } }
function $call273() { { const $result: Uint8Array<ArrayBuffer> = (null! as $api.Str)["utf8"](); } }
export declare function $old274_str(text: string): Str;
type $check275 = Check<typeof $old274_str, typeof $api.str>;
function $call276(text: string) { { const $result: Str = $api.str(text); } }
export declare function $old277_strFromUtf8(utf8: Uint8Array): Str;
type $check278 = Check<typeof $old277_strFromUtf8, typeof $api.strFromUtf8>;
function $call279(utf8: Uint8Array) { { const $result: Str = $api.strFromUtf8(utf8); } }
export declare function $old280_strFromRust(utf8: Uint8Array<ArrayBuffer>): Str;
type $check281 = Check<typeof $old280_strFromRust, typeof $api.strFromRust>;
function $call282(utf8: Uint8Array<ArrayBuffer>) { { const $result: Str = $api.strFromRust(utf8); } }
export declare function $old283_strUtf8(s: Str): Uint8Array<ArrayBuffer>;
type $check284 = Check<typeof $old283_strUtf8, typeof $api.strUtf8>;
function $call285(s: Str) { { const $result: Uint8Array<ArrayBuffer> = $api.strUtf8(s); } }
export declare class $old286_Char {
	#private;
	private constructor();
	/** Its code point. */
	get codePoint(): number;
	/** Its string, of the one code point. */
	toString(): string;
	/** Its string, as `JSON.stringify` writes it. */
	toJSON(): string;
}
type $check287 = Check<Pick<$old286_Char, keyof $old286_Char>, $api.Char>;
type $check288 = Check<keyof $api.Char, keyof $old286_Char>;
type $check289 = Check<WriteKeys<$api.Char>, WriteKeys<$old286_Char>>;
type $check290 = Check<Omit<typeof $old286_Char, "prototype">, typeof $api.Char>;
function $call291() { { const $result: string = (null! as $api.Char)["toString"](); } }
function $call292() { { const $result: string = (null! as $api.Char)["toJSON"](); } }
export declare function $old293_char(text: string): Char;
type $check294 = Check<typeof $old293_char, typeof $api.char>;
function $call295(text: string) { { const $result: Char = $api.char(text); } }
export declare function $old296_charCode(code: number): Char;
type $check297 = Check<typeof $old296_charCode, typeof $api.charCode>;
function $call298(code: number) { { const $result: Char = $api.charCode(code); } }
export declare function $old299_charOf(c: Char): number;
type $check300 = Check<typeof $old299_charOf, typeof $api.charOf>;
function $call301(c: Char) { { const $result: number = $api.charOf(c); } }
type Integer = number | u64 | i64 | u128 | i128;
export declare class $old302_NonZero<T extends Integer> {
	#private;
	private constructor();
	/** Its integer. */
	get value(): T;
	/** Its integer in decimal. */
	toString(): string;
	/** Its integer, as `JSON.stringify` writes it: limbs as their object. */
	toJSON(): T;
}
type $check303<T extends Integer> = Check<Pick<$old302_NonZero<T>, keyof $old302_NonZero<T>>, $api.NonZero<T>>;
type $check304<T extends Integer> = Check<keyof $api.NonZero<T>, keyof $old302_NonZero<T>>;
type $check305<T extends Integer> = Check<WriteKeys<$api.NonZero<T>>, WriteKeys<$old302_NonZero<T>>>;
type $check306 = Check<Omit<typeof $old302_NonZero, "prototype">, typeof $api.NonZero>;
function $call307<T extends Integer>() { { const $result: string = (null! as $api.NonZero<T>)["toString"](); } }
function $call308<T extends Integer>() { { const $result: T = (null! as $api.NonZero<T>)["toJSON"](); } }
export declare function $old309_nonZero(v: number): NonZero<number>;
type $check310 = Check<typeof $old309_nonZero, typeof $api.nonZero>;
function $call311(v: number) { { const $result: NonZero<number> = $api.nonZero(v); } }
export declare function $old312_nonZero<T extends Integer>(v: T): NonZero<T>;
type $check313 = Check<typeof $old312_nonZero, typeof $api.nonZero>;
function $call314<T extends Integer>(v: T) { { const $result: NonZero<T> = $api.nonZero<T>(v); } }
export declare function $old315_nonZeroGet<T extends Integer>(n: NonZero<T>): T;
type $check316 = Check<typeof $old315_nonZeroGet, typeof $api.nonZeroGet>;
function $call317<T extends Integer>(n: NonZero<T>) { { const $result: T = $api.nonZeroGet<T>(n); } }
export declare function $old318_statusError(n: number, what: string, holder?: string): Error;
type $check319 = Check<typeof $old318_statusError, typeof $api.statusError>;
function $call320(n: number, what: string, holder?: string) { { const $result: Error = $api.statusError(n, what); } { const $result: Error = $api.statusError(n, what, holder); } }
export declare function $old321_registerCall(call: Call<unknown>, cancel: () => void): void;
type $check322 = Check<typeof $old321_registerCall, typeof $api.registerCall>;
function $call323(call: Call<unknown>, cancel: () => void) { $api.registerCall(call, cancel); }
export declare function $old324_callCancel(promise: Promise<unknown>): (() => void) | undefined;
type $check325 = Check<typeof $old324_callCancel, typeof $api.callCancel>;
function $call326(promise: Promise<unknown>) { { const $result: (() => void) | undefined = $api.callCancel(promise); } }
export declare function $old327_ready<T>(value: T): Call<T>;
type $check328 = Check<typeof $old327_ready, typeof $api.ready>;
function $call329<T>(value: T) { { const $result: Call<T> = $api.ready<T>(value); } }
export declare function $old330_failed<T>(error: unknown): Call<T>;
type $check331 = Check<typeof $old330_failed, typeof $api.failed>;
function $call332<T>(error: unknown) { { const $result: Call<T> = $api.failed<T>(error); } }
export type $old333_Stream<T> = AsyncIterableIterator<T>;
type $check334<T> = Check<$old333_Stream<T>, $api.Stream<T>>;
type $check335<T> = Check<$api.Stream<T>, $old333_Stream<T>>;
type $check336<T> = Check<keyof $api.Stream<T>, keyof $old333_Stream<T>>;
type $check337<T> = Check<WriteKeys<$api.Stream<T>>, WriteKeys<$old333_Stream<T>>>;
export declare function $old338_values<T>(next: () => Call<unknown>, none: unknown, fallible: boolean): Stream<T>;
type $check339 = Check<typeof $old338_values, typeof $api.values>;
function $call340<T>(next: () => Call<unknown>, none: unknown, fallible: boolean) { { const $result: Stream<T> = $api.values<T>(next, none, fallible); } }
}
