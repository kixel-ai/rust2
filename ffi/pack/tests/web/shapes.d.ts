// Each declaration form the generator reads, with the members it probes and those it skips.
export {};
declare const tag: unique symbol;
type Hidden<in out T extends object = {}> = { readonly [tag]: T };
export declare const Unique: unique symbol;
export declare let counter: Hidden<{ n: number }>;
export declare function nothing(this: Window, a?: string): void;
export declare function many<const T extends readonly unknown[], U = T>(first: T, second?: U, ...rest: Array<T[number]>): [T, U];
export declare function overload(a: number): number;
export declare function overload(a: string): string;
export declare abstract class Shape<T, U extends string = "s"> extends Object {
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
export declare class Plain {
	method(a: number, b?: number): string;
}
export interface Surface<T = string> extends Plain {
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
export type Alias<A, B = A, C extends B = B> = { a: A; b: B; c: C } | null;
export type Fn = (a: number) => void;
