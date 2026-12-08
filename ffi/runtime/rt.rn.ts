// The runtime every generated React Native binding imports, which rust2-ffi copies beside
// it: handles, the lender of Rust's buffers to `@rust2/std`'s `Bytes`, and futures over the
// JSI module the app's library holds, which converts each value itself. What every export
// shares is `@rust2/std`'s.

import {
	Bytes,
	bytesCopy,
	bytesFromCopy,
	bytesFromLender,
	callCancel,
	Cancelled,
	char,
	i64Halves,
	i128Words,
	int,
	None,
	failed,
	ready,
	registerCall,
	u64Halves,
	UnitError,
	type Call,
	type f32,
	type f64,
	type Lender,
	type PathBuf,
	type u128,
} from "@rust2/std";
import { TurboModuleRegistry, type TurboModule } from "react-native";

const TWO32 = 4294967296;
/** The bits of Rust's `f32::NAN`, and the high bits of its `f64::NAN`, whose low are 0. */
const F32_NAN = 0x7fc00000;
const F64_NAN_HI = 0x7ff80000;

// #shared

// The JSI module.

/** The JSI module's functions, by each C function's name without the prefix. */
// biome-ignore lint/suspicious/noExplicitAny: each generated module types what it calls.
export let n: Record<string, (...args: any[]) => any> = new Proxy(
	{},
	{
		get(): never {
			throw new Error("the binding is not loaded: await its `load()` first");
		},
	},
);

/** The index of the library's target among those the binding serves, once it is read. */
let target: number | undefined;

/** Throw unless the library's target is one of `targets`, as the item `what` is. */
export function on(targets: readonly number[], what: string): void {
	target ??= n.$target() as number;
	if (!targets.includes(target)) {
		throw new Error(`${what}: the library's target lacks it`);
	}
}

/** Text as UTF-8, and back, through the module, as Hermes has no `TextDecoder`. */
const loose = { decode: (bytes: Uint8Array): string => n.$decode(bytes) as string };

/** `text`'s UTF-8, throwing where it holds a lone surrogate, which no Rust string does. */
export function encoded(text: string): Uint8Array {
	return n.$encode(text) as Uint8Array;
}

// Handles.

// Its brand, which a class field keyed by a symbol would not declare without a type checker.
export interface Handle<T extends string = string> {
	readonly [brand]: T;
}

/**
 * A handle to a Rust object, which the JSI module makes: disposing it drops the value, as
 * Rust's own drop does, and the garbage collector frees one never disposed.
 */
export class Handle<T extends string = string> {
	private constructor() {
		throw new TypeError("only Rust makes a handle");
	}

	/** Close it; again, it does nothing. */
	[Symbol.dispose](): void {
		n.$dispose(this);
	}
}

/**
 * This runtime as the lender of the buffers its `Bytes` view, which `@rust2/std` reads them
 * through: the JSI module keeps each in the state of its `Bytes`, and checks it open and in
 * bounds itself. Its copies are of 4 KiB at most.
 */
const lender: Lender = {
	at: (_lent, b, i) => n.$bytesAt(b, i) as number,
	slice: (_lent, b, from, to) => n.$bytesSlice(b, from, to) as Uint8Array<ArrayBuffer>,
	free: (_lent, b) => n.$bytesFree(b),
};

/** A waker Rust returned, which the JSI module makes. */
class Wakes {
	private constructor() {
		throw new TypeError("only Rust makes a waker");
	}

	wake(): void {
		n.$wake(this);
	}

	[Symbol.dispose](): void {
		n.$wakerDrop(this);
	}
}

// Futures.

/** The JSI module's: a `Call` that `cancel` cancels in Rust, and how it settles. */
function pending(cancel: () => void): [Call<unknown>, (v: unknown) => void, (e: unknown) => void] {
	let resolve!: (v: unknown) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise((res, rej) => {
		resolve = res;
		reject = rej;
	}) as Call<unknown>;
	registerCall(promise, cancel);
	// A cancelled call rejects with `Cancelled`, which a caller that stopped waiting ignores.
	promise.catch(() => {});
	return [promise, resolve, reject];
}

// Loading.

/** What a binding's `load` passes: its global and TurboModule, and what it was built with. */
export type Module = {
	readonly global: string;
	readonly module: string;
	readonly file: string;
	readonly contract: bigint;
	/** The glue contract, which the JSI module checks before it installs anything. */
	readonly glue: bigint;
	readonly stdAbi: number;
	readonly targets: readonly number[];
};

type Installer = { install(kit: object): boolean };

let loaded: Promise<void> | undefined;
/** The natives this runtime's module was installed with, once, which a load tried again reuses. */
let installed: Record<string, (...args: unknown[]) => unknown> | undefined;

/**
 * Install the JSI module into this runtime, from `globalThis[global]` if a host installed
 * it, or else through React Native's TurboModule `module`, and check that the library was
 * built with this binding and for one of its targets.
 */
export function load(m: Module): Promise<void> {
	loaded ??= (async () => {
		let natives = installed;
		if (natives === undefined) {
			const g = globalThis as Record<string, unknown>;
			let installer = g[m.global] as Installer | undefined;
			installer ??= TurboModuleRegistry.getEnforcing<Installer & TurboModule>(m.module);
			natives = {};
			installer.install({ ...kit, natives, glue: m.glue });
			installed = natives;
		}
		const contract = natives.$contract() as bigint;
		if (contract !== m.contract) {
			throw new Error(
				`${m.file}: the library's contract is 0x${contract.toString(16)}, but this binding's is 0x${m.contract.toString(16)}: rebuild one of them`,
			);
		}
		const stdAbi = natives.$stdAbi() as number;
		if (stdAbi !== m.stdAbi) {
			throw new Error(`${m.file}: the library's std ABI is ${stdAbi}, but this binding's is ${m.stdAbi}: rebuild one of them`);
		}
		const target = natives.$target() as number;
		if (!m.targets.includes(target)) {
			throw new Error(`${m.file}: the library's target, ${target}, is none this binding serves`);
		}
		n = natives;
	})().catch((e: unknown) => {
		// A load that failed leaves the next free to try again.
		loaded = undefined;
		throw e;
	});
	return loaded;
}

// Taken at load, so no caller's replacement of the global sees a copy Rust returned.
const U8 = Uint8Array;
const M = Map;
const S = Set;

/** What the JSI module calls of this runtime. */
const kit = {
	None,
	// A typed array's kind as the engine holds it, or undefined for any other value.
	typedTag: Object.getOwnPropertyDescriptor(Object.getPrototypeOf(Uint8Array.prototype), Symbol.toStringTag)!.get!,
	Handle: Handle.prototype,
	Waker: Wakes.prototype,
	Uint8Array,
	// Each typed array a call returns a copy as, taken at load rather than from the global a
	// caller may replace.
	typedArrays: {
		Uint8Array,
		Int8Array,
		Uint16Array,
		Int16Array,
		Uint32Array,
		Int32Array,
		BigUint64Array,
		BigInt64Array,
		Float32Array,
		Float64Array,
	},
	RangeError,
	TypeError,
	Error,
	bytes: (buffer: ArrayBuffer | undefined, lent: boolean, length: number) =>
		lent ? bytesFromLender(lender, undefined, length) : bytesFromCopy(new U8(buffer!)),
	bytesCopy: (v: unknown) => (v instanceof Bytes ? bytesCopy(v) : undefined),
	opaqueMade,
	opaqueBytes: (v: unknown) => {
		const bytes = typeof v === "object" && v !== null ? opaqueBytes(v) : undefined;
		if (bytes === undefined) throw new RangeError("a value Rust made is no other's");
		return bytes;
	},
	int,
	char,
	u64Halves,
	i64Halves,
	u128Words,
	i128Words,
	f32Bits,
	f64Bits,
	pending,
	ready,
	failed,
	cancelled: () => new Cancelled(),
	unitError: () => new UnitError(),
	// A `HashMap` or `HashSet` that crosses as a `Map` or `Set`: the items of one passed in,
	// and one made of the items Rust returns.
	itemsMap,
	itemsSet,
	map: (pairs: [unknown, unknown][]) => new M(pairs),
	set: (items: unknown[]) => new S(items),
	isCancelled: (e: unknown) => e instanceof Cancelled,
	cancelCall: (p: Promise<unknown>) => callCancel(p)?.(),
};

/** A `u128`'s 32-bit words, low first: one out of range throws. */
function u128Words(v: u128): number[] {
	if (typeof v === "number") {
		if (!Number.isSafeInteger(v) || v < 0) throw new RangeError(`${v} is no u128`);
		return [v % TWO32, Math.floor(v / TWO32), 0, 0];
	}
	const words = [v.lo, v.w1, v.w2, v.hi];
	const one = words.every((x) => x >>> 0 === x) && (v.hi !== 0 || v.w2 !== 0 || v.w1 >= 0x200000);
	if (!one) throw new RangeError(`${JSON.stringify(v)} is no u128 in its one form`);
	return words;
}

/** An `f32`'s bits that no number the JSI module took holds: a NaN's, or one that throws. */
function f32Bits(v: f32): number {
	if (typeof v === "number") {
		if (v !== v) return F32_NAN;
		throw new RangeError(`${v} is no f32`);
	}
	const bits = v.bits;
	if (bits >>> 0 !== bits || (bits & 0x7fffffff) <= 0x7f800000 || bits === F32_NAN) {
		throw new RangeError(`${JSON.stringify(v)} is no f32 NaN in its one form`);
	}
	return bits;
}

/** An `f64` NaN's bits, `[hi, lo]`: `NaN` as `f64::NAN`, or its own, or one that throws. */
function f64Bits(v: f64): [number, number] {
	if (typeof v === "number") return [F64_NAN_HI, 0];
	const { hi, lo } = v;
	const high = hi & 0x7fffffff;
	const nan = high > 0x7ff00000 || (high === 0x7ff00000 && lo !== 0);
	if (hi >>> 0 !== hi || lo >>> 0 !== lo || !nan || (hi === F64_NAN_HI && lo === 0)) {
		throw new RangeError(`${JSON.stringify(v)} is no f64 NaN in its one form`);
	}
	return [hi, lo];
}
