import * as $api from "./candidate.ts";
namespace $compat {
type Check<T, U extends T> = U;
type Writable<T> = { -readonly [K in keyof T]: T[K] };
type Equal<X, Y> = (<T>() => T extends X ? 1 : 2) extends (<T>() => T extends Y ? 1 : 2) ? true : false;
type WriteKeys<T> = { [K in keyof T]-?: Equal<Pick<T,K>, Writable<Pick<T,K>>> extends true ? K : never }[keyof T];
export declare function $old0_bytesRead(n: number): number;
type $check1 = Check<typeof $old0_bytesRead, typeof $api.bytesRead>;
function $call2(n: number) { { const $result: number = $api.bytesRead(n); } }
}
