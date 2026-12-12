import * as $api from "./candidate.ts";
namespace $compat {
type Check<T, U extends T> = U;
type Writable<T> = { -readonly [K in keyof T]: T[K] };
type Equal<X, Y> = (<T>() => T extends X ? 1 : 2) extends (<T>() => T extends Y ? 1 : 2) ? true : false;
type WriteKeys<T> = { [K in keyof T]-?: Equal<Pick<T,K>, Writable<Pick<T,K>>> extends true ? K : never }[keyof T];
export type $old0_Place<T = number> = { v: T, label?: string };
type $check1 = Check<$old0_Place, $api.Place>;
type $check2 = Check<$api.Place, $old0_Place>;
type $check3 = Check<keyof $api.Place, keyof $old0_Place>;
type $check4 = Check<WriteKeys<$api.Place>, WriteKeys<$old0_Place>>;
type $check5<T = number> = Check<$old0_Place<T>, $api.Place<T>>;
type $check6<T = number> = Check<$api.Place<T>, $old0_Place<T>>;
type $check7<T = number> = Check<keyof $api.Place<T>, keyof $old0_Place<T>>;
type $check8<T = number> = Check<WriteKeys<$api.Place<T>>, WriteKeys<$old0_Place<T>>>;
}
