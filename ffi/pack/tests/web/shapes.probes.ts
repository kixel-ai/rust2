import * as $api from "./candidate.ts";
namespace $compat {
type Check<T, U extends T> = U;
type Writable<T> = { -readonly [K in keyof T]: T[K] };
type Equal<X, Y> = (<T>() => T extends X ? 1 : 2) extends (<T>() => T extends Y ? 1 : 2) ? true : false;
type WriteKeys<T> = { [K in keyof T]-?: Equal<Pick<T,K>, Writable<Pick<T,K>>> extends true ? K : never }[keyof T];
type Hidden<in out T extends object = {}> = { readonly [tag]: T };
type $check1 = Check<true, typeof $api.Unique extends symbol ? symbol extends typeof $api.Unique ? false : true : false>;
export declare let $old2_counter: Hidden<{ n: number }>;
type $check3 = Check<typeof $old2_counter, typeof $api.counter>;
export declare function $old4_nothing(this: Window, a?: string): void;
type $check5 = Check<typeof $old4_nothing, typeof $api.nothing>;
function $call6(a?: string) { $api.nothing(); $api.nothing(a); }
export declare function $old7_many<const T extends readonly unknown[], U = T>(first: T, second?: U, ...rest: Array<T[number]>): [T, U];
type $check8 = Check<typeof $old7_many, typeof $api.many>;
function $call9<const T extends readonly unknown[], U = T>(first: T, second?: U, ...rest: Array<T[number]>) { { const $result: [T, U] = $api.many<T, U>(first); } { const $result: [T, U] = $api.many<T, U>(first, second); } { const $result: [T, U] = $api.many<T, U>(first, second, ...rest); } }
export declare function $old10_overload(a: number): number;
type $check11 = Check<typeof $old10_overload, typeof $api.overload>;
function $call12(a: number) { { const $result: number = $api.overload(a); } }
export declare function $old13_overload(a: string): string;
type $check14 = Check<typeof $old13_overload, typeof $api.overload>;
function $call15(a: string) { { const $result: string = $api.overload(a); } }
export declare abstract class $old16_Shape<T, U extends string = "s"> extends Object {
	#hidden;
	private secret(): void;
	protected guarded(x: T): void;
	static create<V>(this: void, v: V, label?: U): Shape<V>;
	constructor(size: number, ...labels: U[]);
	constructor(size: string);
	abstract area(): number;
	optional?(): void;
	get size(): number;
	set size(v: number);
	["computed" + "Key"](x: T): T;
	[Symbol.iterator](): Iterator<T>;
	"quoted-name"(a: number): void;
	0(): void;
	readonly field: T;
	[index: string]: unknown;
}
type $check17<T, U extends string = "s"> = Check<Pick<$old16_Shape<T, U>, keyof $old16_Shape<T, U>>, $api.Shape<T, U>>;
type $check18<T, U extends string = "s"> = Check<keyof $api.Shape<T, U>, keyof $old16_Shape<T, U>>;
type $check19<T, U extends string = "s"> = Check<WriteKeys<$api.Shape<T, U>>, WriteKeys<$old16_Shape<T, U>>>;
type $check20 = Check<Omit<typeof $old16_Shape, "prototype">, typeof $api.Shape>;
function $call21<T, U extends string = "s", V>(v: V, label?: U) { { const $result: Shape<V> = $api.Shape["create"]<V>(v); } { const $result: Shape<V> = $api.Shape["create"]<V>(v, label); } }
function $call22<T, U extends string = "s">(size: number, ...labels: U[]) { new $api.Shape<T, U>(size); new $api.Shape<T, U>(size, ...labels); }
function $call23<T, U extends string = "s">(size: string) { new $api.Shape<T, U>(size); }
function $call24<T, U extends string = "s">() { { const $result: number = (null! as $api.Shape<T, U>)["area"](); } }
function $call25<T, U extends string = "s">(x: T) { { const $result: T = (null! as $api.Shape<T, U>)["computed" + "Key"](x); } }
function $call26<T, U extends string = "s">() { { const $result: Iterator<T> = (null! as $api.Shape<T, U>)[Symbol.iterator](); } }
function $call27<T, U extends string = "s">(a: number) { (null! as $api.Shape<T, U>)["quoted-name"](a); }
function $call28<T, U extends string = "s">() { (null! as $api.Shape<T, U>)[0](); }
export declare class $old29_Plain {
	method(a: number, b?: number): string;
}
type $check30 = Check<Pick<$old29_Plain, keyof $old29_Plain>, $api.Plain>;
type $check31 = Check<keyof $api.Plain, keyof $old29_Plain>;
type $check32 = Check<WriteKeys<$api.Plain>, WriteKeys<$old29_Plain>>;
type $check33 = Check<Omit<typeof $old29_Plain, "prototype">, typeof $api.Plain>;
function $new34(...args: ConstructorParameters<typeof $old29_Plain>) { return new $api.Plain(...args); }
function $call35(a: number, b?: number) { { const $result: string = (null! as $api.Plain)["method"](a); } { const $result: string = (null! as $api.Plain)["method"](a, b); } }
export interface $old36_Surface<T = string> extends Plain {
	readonly id: T;
	label?: string;
	(call: number): void;
	new (make: number): Surface<T>;
	[key: number]: T;
	method(a: number, b?: number): string;
	generic<K extends keyof T>(key: K, ...more: K[]): T[K];
	maybe?(): void;
	get value(): T;
	set value(v: T);
	"string key"(): void;
	[Symbol.toPrimitive](hint: string): T;
}
type $check37 = Check<$old36_Surface, $api.Surface>;
type $check38 = Check<$api.Surface, $old36_Surface>;
type $check39 = Check<keyof $api.Surface, keyof $old36_Surface>;
type $check40 = Check<WriteKeys<$api.Surface>, WriteKeys<$old36_Surface>>;
type $check41<T = string> = Check<$old36_Surface<T>, $api.Surface<T>>;
type $check42<T = string> = Check<$api.Surface<T>, $old36_Surface<T>>;
type $check43<T = string> = Check<keyof $api.Surface<T>, keyof $old36_Surface<T>>;
type $check44<T = string> = Check<WriteKeys<$api.Surface<T>>, WriteKeys<$old36_Surface<T>>>;
function $call45<T = string>(a: number, b?: number) { { const $result: string = (null! as $api.Surface<T>)["method"](a); } { const $result: string = (null! as $api.Surface<T>)["method"](a, b); } }
function $call46<T = string, K extends keyof T>(key: K, ...more: K[]) { { const $result: T[K] = (null! as $api.Surface<T>)["generic"]<K>(key); } { const $result: T[K] = (null! as $api.Surface<T>)["generic"]<K>(key, ...more); } }
function $call47<T = string>() { (null! as $api.Surface<T>)["string key"](); }
function $call48<T = string>(hint: string) { { const $result: T = (null! as $api.Surface<T>)[Symbol.toPrimitive](hint); } }
export type $old49_Alias<A, B = A, C extends B = B> = { a: A; b: B; c: C } | null;
type $check50<A> = Check<$old49_Alias<A>, $api.Alias<A>>;
type $check51<A> = Check<$api.Alias<A>, $old49_Alias<A>>;
type $check52<A> = Check<keyof $api.Alias<A>, keyof $old49_Alias<A>>;
type $check53<A> = Check<WriteKeys<$api.Alias<A>>, WriteKeys<$old49_Alias<A>>>;
type $check54<A, B = A> = Check<$old49_Alias<A, B>, $api.Alias<A, B>>;
type $check55<A, B = A> = Check<$api.Alias<A, B>, $old49_Alias<A, B>>;
type $check56<A, B = A> = Check<keyof $api.Alias<A, B>, keyof $old49_Alias<A, B>>;
type $check57<A, B = A> = Check<WriteKeys<$api.Alias<A, B>>, WriteKeys<$old49_Alias<A, B>>>;
type $check58<A, B = A, C extends B = B> = Check<$old49_Alias<A, B, C>, $api.Alias<A, B, C>>;
type $check59<A, B = A, C extends B = B> = Check<$api.Alias<A, B, C>, $old49_Alias<A, B, C>>;
type $check60<A, B = A, C extends B = B> = Check<keyof $api.Alias<A, B, C>, keyof $old49_Alias<A, B, C>>;
type $check61<A, B = A, C extends B = B> = Check<WriteKeys<$api.Alias<A, B, C>>, WriteKeys<$old49_Alias<A, B, C>>>;
export type $old62_Fn = (a: number) => void;
type $check63 = Check<$old62_Fn, $api.Fn>;
type $check64 = Check<$api.Fn, $old62_Fn>;
type $check65 = Check<keyof $api.Fn, keyof $old62_Fn>;
type $check66 = Check<WriteKeys<$api.Fn>, WriteKeys<$old62_Fn>>;
}
