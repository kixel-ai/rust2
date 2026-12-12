import * as $api from "./candidate.ts";
namespace $compat {
type Check<T, U extends T> = U;
type Writable<T> = { -readonly [K in keyof T]: T[K] };
type Equal<X, Y> = (<T>() => T extends X ? 1 : 2) extends (<T>() => T extends Y ? 1 : 2) ? true : false;
type WriteKeys<T> = { [K in keyof T]-?: Equal<Pick<T,K>, Writable<Pick<T,K>>> extends true ? K : never }[keyof T];
export type $old0_Offset = number & { readonly [brand]: true };
type $check1 = Check<$old0_Offset, $api.Offset>;
type $check2 = Check<$api.Offset, $old0_Offset>;
type $check3 = Check<keyof $api.Offset, keyof $old0_Offset>;
type $check4 = Check<WriteKeys<$api.Offset>, WriteKeys<$old0_Offset>>;
export declare class $old5_Bytes { #private; private constructor(); at(index: number): number; }
type $check6 = Check<Pick<$old5_Bytes, keyof $old5_Bytes>, $api.Bytes>;
type $check7 = Check<keyof $api.Bytes, keyof $old5_Bytes>;
type $check8 = Check<WriteKeys<$api.Bytes>, WriteKeys<$old5_Bytes>>;
type $check9 = Check<Omit<typeof $old5_Bytes, "prototype">, typeof $api.Bytes>;
function $call10(index: number) { { const $result: number = (null! as $api.Bytes)["at"](index); } }
export declare function $old11_bytesRead(b: Bytes, offset: Offset): number;
type $check12 = Check<typeof $old11_bytesRead, typeof $api.bytesRead>;
function $call13(b: Bytes, offset: Offset) { { const $result: number = $api.bytesRead(b, offset); } }
}
