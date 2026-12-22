// The runtime every generated web binding imports, which rust2-ffi copies beside it: the
// module and its memory, the stack a call lowers its values into, handles, the lender of
// Rust's buffers to `@rust2/std`'s `Bytes`, futures as promises, what JavaScript implements
// for Rust, and the web APIs that stand in for what the module's std imports. What every
// export shares is `@rust2/std`'s.

import {
	Bytes,
	bytesArg,
	bytesClosed,
	bytesFromCopy,
	bytesFromLender,
	bytesRefMake,
	bytesRefMakeOwned,
	bytesRelease,
	callCancel,
	Cancelled,
	failed,
	i64OfBig,
	type Owned,
	type BytesRefMut,
	type OwnedReadonlyBytes,
	type OwnedRef,
	type OwnedRefMut,
	type OwnedSlice,
	type OwnedStrRef,
	type RawRef,
	type ReadonlyBytes,
	type Ref,
	refMake,
	refMakeOwned,
	type RefMut,
	type RefOps,
	refRead,
	registerCall,
	type Slice,
	type SliceMut,
	statusError,
	type StrRefMut,
	type StrRef,
	strRefMake,
	strRefMakeOwned,
	u64Of,
	u64OfBig,
	type Call,
	type Duration,
	type f32,
	type F32Nan,
	type f64,
	type F64Nan,
	type i64,
	i64Of,
	i64Halves,
	type i128,
	i128Of,
	i128Words,
	int,
	ready,
	u64Halves,
	type IpAddr,
	type Ipv4Addr,
	type Ipv6Addr,
	type Lender,
	type PathBuf,
	type Reader,
	type SeekFrom,
	type SocketAddr,
	type SocketAddrV4,
	type SocketAddrV6,
	type StaticBytes,
	staticBytesInto,
	staticBytesLength,
	type StaticStr,
	staticStrInto,
	staticStrLength,
	type Str,
	strFromUtf8,
	strUtf8Into,
	strUtf8Length,
	type u128,
	type U128Limbs,
	type u64,
	type Waker,
} from "@rust2/std";

// `Symbol.dispose` as `@rust2/std` defines it, though a bundler that evaluates a module at its
// first use runs that module only after the classes below key a method on it, under the
// string "undefined" where the engine lacks the symbol.
if (!Symbol.dispose) Object.defineProperty(Symbol, "dispose", { value: Symbol.for("Symbol.dispose") });

declare const brand: unique symbol;

/** The path of `text`, as UTF-8: a lone surrogate throws, as no Rust string holds one. */
export function pathFrom(text: string): PathBuf {
	return { bytes: encoded(text) };
}

/** A path's text: what is not UTF-8 is replaced, as Rust's `Path::display` shows it. */
export function pathText(path: PathBuf): string {
	return decoded(path.bytes);
}

// The key only `opaqueMade` holds, and the private field's accessors. Each binding has its
// own, so one never takes another's value: the same name may be another type in each.
const minting: unique symbol = Symbol("minting");
let made: (bytes: Uint8Array) => Opaque;
let bytesOf: (v: Opaque) => Uint8Array | undefined;

// Its brand, which a class field keyed by a symbol would not declare without a type checker.
export interface Opaque<T extends string = string> {
	readonly [brand]: T;
}

/**
 * A `Copy` type whose fields are private: its bytes, which only Rust makes or reads, so
 * JavaScript copies one but never makes one.
 */
export class Opaque<T extends string = string> {
	// Private, so no caller makes or changes one: the bytes may hold what Rust forbids, such
	// as a zero `NonZero`.
	readonly #bytes: Uint8Array;
	private constructor(bytes: Uint8Array, key: symbol) {
		if (key !== Opaque.#minting) throw new TypeError("only Rust makes an opaque value");
		this.#bytes = bytes;
	}
	// The key, whose initializer hands out the makers.
	static #minting = (() => {
		made = (bytes) => new Opaque(bytes, minting);
		bytesOf = (v) => (#bytes in v ? v.#bytes : undefined);
		return minting;
	})();
}

/** The generated glue's only: the opaque value of bytes Rust wrote. */
export function opaqueMade(bytes: Uint8Array): Opaque {
	return made(bytes);
}

/** The bytes of `v`, if it is an opaque value this binding's Rust made: never exported, so no caller changes them. */
function opaqueBytes(v: object): Uint8Array | undefined {
	return bytesOf(v as Opaque);
}

/** `v` as an error names it: an object as `an object`, so no getter of its runs. */
function shown(v: unknown): string {
	return v !== null && (typeof v === "object" || typeof v === "function") ? "an object" : String(v);
}

/** The `[key, value]` pairs of `v`, a `HashMap`'s, which throws a TypeError unless it is a `Map`. */
export function itemsMap<K, V>(v: Map<K, V>): [K, V][] {
	if (!(v instanceof Map)) throw new TypeError(`${shown(v)} is no Map`);
	return Array.from(v);
}

/** The items of `v`, a `HashSet`'s, which throws a TypeError unless it is a `Set`. */
export function itemsSet<T>(v: Set<T>): T[] {
	if (!(v instanceof Set)) throw new TypeError(`${shown(v)} is no Set`);
	return Array.from(v);
}

/**
 * Copy an opaque value's bytes into memory at `p`, throwing unless it is one Rust made, of
 * `n` bytes. It returns nothing, so the bytes never reach a caller to change.
 */
export function opaquePut(v: Opaque, n: number, p: number): void {
	const bytes = opaqueBytes(v);
	if (bytes === undefined || bytes.length !== n) throw new RangeError("a value Rust made is no other's");
	mem().set(bytes, p);
}

/** The module's exports, which generated code calls by their C names. */
type Exports = Record<string, any>;

/** What `w` is while no module is loaded. */
const unloadedExports: Exports = new Proxy(
	{},
	{
		get(_, name) {
			throw new Error(`${String(name)}: the module is not loaded: call load first`);
		},
	},
);

/** The module's exports, once `load` instantiated it. */
export let w: Exports = unloadedExports;

// #region web memory
let memory: WebAssembly.Memory | undefined;
let view = new DataView(new ArrayBuffer(0));
let bytes: Uint8Array<ArrayBuffer> = new Uint8Array(0);

/** A view of the module's memory, made again once memory grows, which detaches the last. */
export function dv(): DataView {
	// A detached view's length reads 0, a third the cost of reading `memory.buffer`, which
	// every value a call reads or writes through memory pays.
	if (bytes.byteLength === 0) {
		if (memory === undefined) throw new Error("the module is not loaded: call load first");
		// Never shared: the module is built without threads. Deno's types say it may be.
		const buffer = memory.buffer as ArrayBuffer;
		view = new DataView(buffer);
		bytes = new Uint8Array(buffer);
	}
	return view;
}

/** The module's memory as bytes, as [dv] keeps it. */
export function mem(): Uint8Array<ArrayBuffer> {
	dv();
	return bytes;
}

/** An address in Rust's memory: in the module's, a number. */
export type Addr = number;
/** The null address. */
const NULL: Addr = 0;
/** A pointer's size, and so a word's. */
const WORD = 4;

/** The word at `p`, as a length. */
function lenGet(p: number): number {
	return dv().getUint32(p, true);
}

/** Write the word `n`, a length or a token, at `p`. */
function lenPut(p: number, n: number): void {
	dv().setUint32(p, n, true);
}

/** The address at `p`. */
function addrGet(p: number): Addr {
	return dv().getUint32(p, true);
}

/** Write the address `a` at `p`. */
function addrPut(p: number, a: Addr): void {
	dv().setUint32(p, a, true);
}

/** Write at `p` the address of `at`, a place the stack took. */
function placePut(p: number, at: number): void {
	dv().setUint32(p, at, true);
}

/** A copy of the `len` bytes at `ptr`. */
function lentCopy(ptr: Addr, len: number): Uint8Array<ArrayBuffer> {
	return mem().slice(ptr, ptr + len);
}

/** What `read` makes of a view of the `len` bytes at `ptr`, which it holds only while it runs. */
function lentRead<T>(ptr: Addr, len: number, read: (view: Uint8Array) => T): T {
	return read(mem().subarray(ptr, ptr + len));
}

/** The byte at `ptr + i`. */
function lentByte(ptr: Addr, i: number): number {
	return mem()[ptr + i]!;
}

/** Write `data` at `ptr`. */
function lentWrite(ptr: Addr, data: Uint8Array): void {
	mem().set(data, ptr);
}
// #endregion web memory

/**
 * The state calls share: how many calls into the module are running less how many calls
 * out of it, which each call into it from JavaScript finds at 0 unless a call trapped,
 * when a call in did not return.
 */
export const s = { d: 0 };

/** Why the module aborted, after which every call throws: nothing of Rust's state is sound. */
let aborted: unknown;

/**
 * The instance's generation, which `unload` advances: what holds an address of Rust's keeps
 * the generation it was made in, so one of an unloaded instance never reaches the next.
 */
let gen = 0;

/** The error of `what`, made by an instance since unloaded. */
function unloaded(what: string): Error {
	return new Error(`${what}: the module it belongs to was unloaded`);
}

/** How many calls out of the module into JavaScript are running, which `unload` waits out. */
let outs = 0;

// #region web live
/**
 * Whether Rust may run: no call aborted, nor trapped, which unwinds past the `s.d--` after
 * it and leaves `s.d` raised wherever JavaScript runs next.
 */
function live(): boolean {
	if (s.d !== 0) aborted ??= new Error("a call into the module trapped");
	return aborted === undefined;
}
// #endregion web live

/** The error of a call into a module that aborted. */
function dead(): Error {
	return new Error("the module aborted, so no call into it runs", { cause: aborted });
}

/** Abort the module with `message`: Rust's own abort, which prints it and traps. */
export function abort(message: string): never {
	// Rust's diagnostic needs an encoder here and a decoder in WASI fd_write.
	if (aborted === undefined && typeof TextEncoder !== "undefined" && typeof TextDecoder !== "undefined") {
		const m = top;
		const max = message.length * 3;
		const p = alloc(max, 1);
		const { written } = textEncoder().encodeInto(message, mem().subarray(p, p + max));
		try {
			w[`${inst.space}_abort`](p, written);
		} catch (e) {
			aborted = e;
		}
		top = m;
	}
	aborted ??= new Error(message);
	throw dead();
}

// The stack: memory each call lowers its values into, taking what it needs from the top and
// giving it back once it returns, so a call Rust makes into JavaScript meanwhile takes and
// gives back above it.
// #region web stack
const STACK = 1 << 16;
let base = 0;
let top = 0;
// #endregion web stack
/** What did not fit, each its pointer, size, and alignment, freed as the stack falls back. */
const big: number[] = [];
/** The handles, and lent bytes, each running call holds, released once it returns. */
const held: (Handle<any> | Bytes)[] = [];
/** Views this frame will give Rust once lowering can no longer throw. */
const shares: [number, Lent][] = [];
/** The tokens of what each running call lends Rust, forgotten once it returns. */
const lent: number[] = [];
/** Where each running call found the stack: its top, then the length of each list. */
const frames: number[] = [];

/** Start a call: what [leave] takes back to. */
export function enter(): number {
	if (!live()) throw dead();
	frames.push(top, big.length, held.length, lent.length, shares.length);
	return frames.length;
}

/** End the call [enter] started, giving back what it took. */
export function leave(mark: number): void {
	frames.length = mark;
	shares.length = frames.pop()!;
	const l = frames.pop()!;
	const h = frames.pop()!;
	const b = frames.pop()!;
	top = frames.pop()!;
	if (lent.length > l) {
		while (lent.length > l) inst.tokens.delete(lent.pop()!);
		relayed();
	}
	// After a trap, Rust's state is unsound: forget what the call took, calling none of it.
	if (!live()) {
		held.length = h;
		big.length = b;
		return;
	}
	while (held.length > h) {
		const x = held.pop()!;
		if (x instanceof Handle) x.release();
		else bytesRelease(x, lender);
	}
	while (big.length > b) {
		const align = big.pop()!;
		const size = big.pop()!;
		w[`${inst.space}_free`](big.pop()!, size, align);
	}
}

// #region web alloc
/** `size` bytes aligned to `align`, a power of two, until the running call returns. */
export function alloc(size: number, align: number): number {
	const at = (top + align - 1) & -align;
	if (at + size <= STACK) {
		top = at + size;
		return base + at;
	}
	const p = w[`${inst.space}_alloc`](size, align) as number;
	big.push(p, size, align);
	return p;
}
// #endregion web alloc

/** Throw unless the call `what` wrote no status at `p`: a run-time check failed. */
export function status(p: number, what: string): void {
	const n = dv().getInt32(p, true);
	if (n !== 0) throw statusError(n, what, holder());
}

/** What holds the borrow the check that failed last met, if `<prefix>_status_holder` names one: the call the binding made, or its C name. */
function holder(): string | undefined {
	const p = w[`${inst.prefix}_status_holder`]() as number;
	if (p === 0) return undefined;
	const m = mem();
	// Decode the UTF-8 C name even in worklets without TextDecoder.
	let name = "";
	for (let i = p; m[i] !== 0; i++) name += `%${m[i]!.toString(16).padStart(2, "0")}`;
	const c = decodeURIComponent(name);
	return Object.hasOwn(inst.holders, c) ? inst.holders[c] : c;
}

/**
 * How many of the latest owned handles and lent bytes returned the nursery holds: one
 * disposed while there is freed without the garbage collector's registry, which costs a
 * return more than the rest of it and its disposal together. One that leaves it open,
 * pushed out by later returns or by [flush], registers then, so this bounds what a
 * dropped one keeps of Rust's.
 */
const NURSERY = 64;

/** A slot of what is in the nursery is its index; of what left it, one of these. */
const REGISTERED = -1;
const UNREGISTERED = -2;

/** Put `x` in the nursery, pushing out the oldest: its slot. */
function nurse(x: Handle<any> | Lent): number {
	const { nursery } = inst;
	const i = inst.next;
	inst.next = (i + 1) & (NURSERY - 1);
	const old = nursery[i];
	if (old !== undefined) evict(old);
	nursery[i] = x;
	return i;
}

/** Push `x` out of the nursery, registering it unless disposed. */
function evict(x: Handle<any> | Lent): void {
	if (x instanceof Handle) x.evict();
	else lentEvict(x);
}

/**
 * Push out all the nursery holds, once a collection ran: so an idle nursery keeps what it
 * holds for two collections, the one that ran this and the one that finds them, not
 * forever. A collected sentinel runs it, as a `WeakRef` to the nursery would only lose it.
 */
function flush(): void {
	const { nursery } = inst;
	for (let i = 0; i < NURSERY; i++) {
		const x = nursery[i];
		if (x !== undefined) evict(x);
		nursery[i] = undefined;
	}
}

const collections = new FinalizationRegistry<undefined>(() => {
	flush();
	watch();
});

/** Register a sentinel, which nothing reaches, so the next collection runs [flush]. */
function watch(): void {
	collections.register({}, undefined);
}

watch();

// Its brand, which a class field keyed by a symbol would not declare without a type checker.
export interface Handle<T extends string = string> extends Owned<Handle<T>> {
	readonly [brand]: T;
}

// #region web handles
/** What each object type's handles do: its name, its free, and its drop, if Rust checks it. */
export type Kind = {
	readonly name: string;
	readonly free: string;
	readonly drop?: string;
};

/**
 * Whether a handle Rust lends is freed too, through [FORGET]: not a handle of the module,
 * which is its address.
 */
const FORGETS = false;
/** What frees a lent handle, where [FORGETS]. */
const FORGET = "";

/** The handles' frees the garbage collector makes, of each that left the nursery undisposed. */
const collected = new FinalizationRegistry<[number, string, number]>(([p, free, g]) => {
	if (g !== gen || !live()) return;
	s.d++;
	w[free](p);
	s.d--;
});

/**
 * A handle to a Rust object, which counts the calls holding it. An owned one of a value
 * Rust checks is Rust's to account: disposing it drops the value as Rust's own drop does,
 * failing while a call borrows it, so a call after it throws. Any other throws if disposed
 * while a call holds it. Either is freed once disposed and no call holds it, since a call
 * still lowering its arguments has passed its pointer, or once the garbage collector finds
 * it unreachable, if it was never disposed.
 */
export class Handle<T extends string = string> {
	/** The handle's pointer. */
	readonly p: number;
	readonly k: Kind;
	/** The owner's hold until disposed, and one for each call. */
	h = 1;
	closed = false;
	readonly owned: boolean;
	/** Whether disposing it drops its value through Rust's `_drop`. */
	readonly checked: boolean;
	/** An owned one's slot in the nursery, or whether it registered once it left. */
	n: number;
	/** The generation of the instance whose object it is. */
	readonly g: number = gen;

	constructor(p: number, k: Kind, owned: boolean) {
		this.p = p;
		this.k = k;
		this.owned = owned;
		this.checked = owned && k.drop !== undefined;
		this.n = owned || FORGETS ? nurse(this) : UNREGISTERED;
	}

	/** Leave the nursery, registering unless disposed, as its last hold then frees it. */
	evict(): void {
		if (this.closed) {
			this.n = UNREGISTERED;
			return;
		}
		collected.register(this, [this.p, this.owned ? this.k.free : FORGET, this.g], this);
		this.n = REGISTERED;
	}

	hold(): number {
		if (this.closed) throw new Error(`${this.k.name} is closed`);
		if (this.g !== gen) throw unloaded(this.k.name);
		this.h++;
		return this.p;
	}

	release(): void {
		if (--this.h === 0 && (this.owned || FORGETS)) this.free();
	}

	free(): void {
		if (this.n >= 0) inst.nursery[this.n] = undefined;
		else if (this.n === REGISTERED) collected.unregister(this);
		const m = enter();
		try {
			s.d++;
			w[this.owned ? this.k.free : FORGET](this.p);
			s.d--;
		} finally {
			leave(m);
		}
	}

	/** Close it as `Handle` says; again, it does nothing. Of an unloaded instance, it throws once. */
	[Symbol.dispose](): void {
		if (this.closed) return;
		if (this.g !== gen) {
			// Its instance, nursery slot, and registration are gone: nothing is left to free.
			this.closed = true;
			throw unloaded(this.k.name);
		}
		if (this.checked) {
			this.closed = true;
			const m = enter();
			try {
				const st = alloc(4, 4);
				dv().setInt32(st, 0, true);
				s.d++;
				w[this.k.drop!](this.p, st);
				s.d--;
				status(st, `${this.k.name}[Symbol.dispose]`);
			} catch (e) {
				this.closed = false;
				if (this.n === UNREGISTERED) this.evict();
				throw e;
			} finally {
				leave(m);
			}
			// Dropped, so a call that still holds it fails Rust's check, and none can hold it
			// again: it is freed with its last hold, rather than by the garbage collector, whose
			// registry costs a returned object ten times its call once it holds many.
		} else if (this.h !== 1) {
			throw new Error(`${this.k.name}: a handle is already borrowed`);
		}
		this.closed = true;
		this.release();
	}
}

/** `handle`'s pointer, held until the running call returns: a closed one throws. */
export function hold(handle: Handle<any>): number {
	const p = handle.hold();
	held.push(handle);
	return p;
}

/** [hold] of a handle, or 0 for none. */
export function holdOr(handle: Handle<any> | undefined): number {
	return handle === undefined ? 0 : hold(handle);
}

// #endregion web handles

/** A handle Rust lends for a call, closed after it. */
export function lentHandle<T extends string>(p: number, k: Kind): Handle<T> {
	return new Handle<T>(p, k, false);
}

// A write the generated code makes of a value it reads: the value is an argument, so a getter
// it runs, which may grow memory, runs before the view it is written through is taken.

/** Write the low byte of `v` at `p`, of either sign. */
export function put8(p: number, v: number): void {
	dv().setUint8(p, v);
}

/** Write the low 16 bits of `v` at `p`, of either sign. */
export function put16(p: number, v: number): void {
	dv().setUint16(p, v, true);
}

/** Write the low 32 bits of `v` at `p`, of either sign. */
export function put32(p: number, v: number): void {
	dv().setUint32(p, v, true);
}

const TWO32 = 4294967296;
/** The bits of Rust's `f32::NAN`, and the high bits of its `f64::NAN`, whose low are 0. */
const F32_NAN = 0x7fc00000;
const F64_NAN_HI = 0x7ff80000;

/** The `f32` at `p`: a NaN by its bits, which no number read through a float keeps. */
export function f32Get(p: number): f32 {
	const d = dv();
	const bits = d.getUint32(p, true);
	if ((bits & 0x7fffffff) <= 0x7f800000) return d.getFloat32(p, true);
	return bits === F32_NAN ? NaN : ({ bits } as F32Nan);
}

/** Write the `f32` `v` at `p`: a number a single holds exactly, `NaN` as `f32::NAN`, or a
 * NaN's bits. Any other throws. */
export function f32Put(p: number, v: f32): void {
	if (typeof v === "number") {
		const d = dv();
		if (v !== v) d.setUint32(p, F32_NAN, true);
		else if (Math.fround(v) === v) d.setFloat32(p, v, true);
		else throw new RangeError(`${v} is no f32`);
		return;
	}
	const bits = v.bits;
	if (bits >>> 0 !== bits || (bits & 0x7fffffff) <= 0x7f800000 || bits === F32_NAN) {
		throw new RangeError(`${JSON.stringify(v)} is no f32 NaN in its one form`);
	}
	// Taken after the payload's getters, which may run code that grows memory.
	dv().setUint32(p, bits, true);
}

/** The `f64` at `p`: a NaN by its bits. */
export function f64Get(p: number): f64 {
	const d = dv();
	const hi = d.getUint32(p + 4, true);
	const lo = d.getUint32(p, true);
	const high = hi & 0x7fffffff;
	if (high < 0x7ff00000 || (high === 0x7ff00000 && lo === 0)) return d.getFloat64(p, true);
	return hi === F64_NAN_HI && lo === 0 ? NaN : ({ hi, lo } as F64Nan);
}

/** Write the `f64` `v` at `p`: a number, `NaN` as `f64::NAN`, or a NaN's bits. */
export function f64Put(p: number, v: f64): void {
	if (typeof v === "number") {
		const d = dv();
		if (v === v) d.setFloat64(p, v, true);
		else {
			d.setUint32(p, 0, true);
			d.setUint32(p + 4, F64_NAN_HI, true);
		}
		return;
	}
	const { hi, lo } = v;
	const high = hi & 0x7fffffff;
	const nan = high > 0x7ff00000 || (high === 0x7ff00000 && lo !== 0);
	if (hi >>> 0 !== hi || lo >>> 0 !== lo || !nan || (hi === F64_NAN_HI && lo === 0)) {
		throw new RangeError(`${JSON.stringify(v)} is no f64 NaN in its one form`);
	}
	const d = dv();
	d.setUint32(p, lo, true);
	d.setUint32(p + 4, hi, true);
}

/** The `u64` at `p`. */
export function u64Get(p: number): u64 {
	const d = dv();
	return u64Of(d.getUint32(p + 4, true), d.getUint32(p, true));
}

/** The `i64` at `p`. */
export function i64Get(p: number): i64 {
	const d = dv();
	return i64Of(d.getInt32(p + 4, true), d.getUint32(p, true));
}

/** Write the `u64` `v` at `p`. */
export function u64Put(p: number, v: u64): void {
	const [hi, lo] = u64Halves(v);
	const d = dv();
	d.setUint32(p, lo, true);
	d.setUint32(p + 4, hi, true);
}

/** Write the `i64` `v` at `p`. */
export function i64Put(p: number, v: i64): void {
	const [hi, lo] = i64Halves(v);
	const d = dv();
	d.setUint32(p, lo, true);
	d.setInt32(p + 4, hi, true);
}

/** The `u128` at `p`, as its low then high 64 bits. */
export function u128Get(p: number): u128 {
	const d = dv();
	const lo = d.getUint32(p, true);
	const w1 = d.getUint32(p + 4, true);
	const w2 = d.getUint32(p + 8, true);
	const hi = d.getUint32(p + 12, true);
	if (hi === 0 && w2 === 0 && w1 < 0x200000) return w1 * TWO32 + lo;
	return { hi, w2, w1, lo } as U128Limbs;
}

/** Write the `u128` `v` at `p`. */
export function u128Put(p: number, v: u128): void {
	let words: number[];
	if (typeof v === "number") {
		if (!Number.isSafeInteger(v) || v < 0) throw new RangeError(`${v} is no u128`);
		words = [v % TWO32, Math.floor(v / TWO32), 0, 0];
	} else {
		words = [v.lo, v.w1, v.w2, v.hi];
		const [, w1, w2, hi] = words;
		const one = words.every((x) => x >>> 0 === x) && (hi !== 0 || w2 !== 0 || w1! >= 0x200000);
		if (!one) throw new RangeError(`${JSON.stringify(v)} is no u128 in its one form`);
	}
	const d = dv();
	for (let i = 0; i < 4; i++) d.setUint32(p + 4 * i, words[i], true);
}

/** The `i128` at `p`, as its two's complement bits, low 64 first. */
export function i128Get(p: number): i128 {
	const d = dv();
	return i128Of(d.getInt32(p + 12, true), d.getUint32(p + 8, true), d.getUint32(p + 4, true), d.getUint32(p, true));
}

/** Write the `i128` `v` at `p`. */
export function i128Put(p: number, v: i128): void {
	const words = i128Words(v);
	const d = dv();
	for (let i = 0; i < 4; i++) d.setUint32(p + 4 * i, words[i]!, true);
}

// Typed arrays, read as the engine keeps them.

// `%TypedArray%.prototype`'s own getters, taken at load and called through no method a
// caller can replace: no subclass's, caller's, or Proxy's `length`, `byteOffset`, `buffer`,
// or tag reaches them, and each but the tag's throws a TypeError on any other value.
const typedArray = Object.getPrototypeOf(Uint8Array.prototype) as object;
function getter<T>(key: PropertyKey): (v: unknown) => T {
	return Function.prototype.call.bind(Object.getOwnPropertyDescriptor(typedArray, key)!.get!) as (v: unknown) => T;
}
const lengthOf = getter<number>("length");
const offsetOf = getter<number>("byteOffset");
const bufferOf = getter<ArrayBufferLike>("buffer");
const tagOf = getter<string | undefined>(Symbol.toStringTag);

/** The items of `v`, a list's, which throws a TypeError unless it is an array. */
export function items<T>(v: readonly T[]): readonly T[] {
	if (!Array.isArray(v)) throw new TypeError(`${shown(v)} is no array`);
	return v;
}

/** How many items `v` holds, throwing a TypeError unless the engine holds it as a `kind`. */
function typedLength(v: unknown, kind: string): number {
	if (tagOf(v) !== kind) throw new TypeError(`${shown(v)} is no ${kind}`);
	return lengthOf(v);
}

/** A view of the bytes of `v`, a `kind` of `size`-byte items, which throws unless it is one. */
export function typedBytes(v: unknown, kind: string, size: number): Uint8Array {
	const n = typedLength(v, kind);
	return new Uint8Array(bufferOf(v), offsetOf(v), n * size);
}

// Text and bytes.

let encoder: TextEncoder | undefined;
let loose: TextDecoder | undefined;

function textEncoder(): TextEncoder {
	if (typeof TextEncoder === "undefined") throw new Error("encoding UTF-8 requires TextEncoder");
	return (encoder ??= new TextEncoder());
}

// Each output stream needs its own decoder for characters split across writes.
function textDecoder(): TextDecoder {
	if (typeof TextDecoder === "undefined") throw new Error("decoding UTF-8 requires TextDecoder");
	return new TextDecoder("utf-8", { ignoreBOM: true });
}

function decoded(bytes: Uint8Array): string {
	return (loose ??= textDecoder()).decode(bytes);
}

/** `text`'s UTF-8, throwing where it holds a lone surrogate, which no Rust string does. */
export function encoded(text: string): Uint8Array {
	if (!text.isWellFormed()) throw new RangeError("a string holds a lone surrogate, which no Rust string does");
	return textEncoder().encode(text);
}

/** Write a view of a copy of `text`'s UTF-8 on the stack into the buffer at `dst`: checked as it was made, so no check here. */
export function putStr(dst: number, text: Str): void {
	putSnapshot(dst, text, strUtf8Length(text), strUtf8Into);
}

/** Copy checked text into the stack for interning. */
export function putStaticStr(dst: number, text: StaticStr): void {
	putSnapshot(dst, text, staticStrLength(text), staticStrInto);
}

/** Copy a byte snapshot into the stack for interning. */
export function putStaticBytes(dst: number, bytes: StaticBytes): void {
	putSnapshot(dst, bytes, staticBytesLength(bytes), staticBytesInto);
}

function putSnapshot<T>(dst: number, value: T, n: number, copy: (v: T, into: Uint8Array, at: number) => void): void {
	const p = alloc(n, 1);
	copy(value, mem(), p);
	placePut(dst, p);
	lenPut(dst + WORD, n);
	lenPut(dst + 2 * WORD, 0);
}

/**
 * Write a view of `data` into the buffer at `dst`: of Rust's buffer it lent, in place,
 * which the call holds until it returns, else of a copy on the stack. For a Rust `Bytes`,
 * `share` says whether the glue takes a second owner or reads the held owner in place.
 * Omit it for a plain view, including the old value an in-place receiver frees on success.
 */
export function putBytes(dst: number, data: Uint8Array | Bytes, share?: boolean): void {
	if (data instanceof Bytes) {
		// This runtime's own buffer, or else a copy: of copied bytes, or of another library's
		// buffer, which this one's memory may not hold, as another web instance's does not.
		const read = bytesArg(data, lender, true);
		if (read instanceof Lent) {
			if (read.g !== gen) {
				bytesRelease(data, lender);
				throw unloaded("Bytes");
			}
			held.push(data);
			addrPut(dst, read.ptr);
			lenPut(dst + WORD, read.length);
			addrPut(dst + 2 * WORD, share === false ? read.owner : NULL);
			if (share) shares.push([dst, read]);
			return;
		}
		data = read as Uint8Array;
	}
	// `set` copies as many bytes as the engine keeps, which no getter changes.
	const n = typedLength(data, "Uint8Array");
	const p = alloc(n, 1);
	mem().set(data, p);
	placePut(dst, p);
	lenPut(dst + WORD, n);
	lenPut(dst + 2 * WORD, 0);
}

/** Give only this call's views to Rust. A reentrant getter may have left earlier frames pending. */
export function shareAll(): void {
	const start = frames[frames.length - 1]!;
	while (shares.length > start) {
		const [dst, l] = shares.pop()!;
		cloneInto(dst, l);
	}
}

/** Write a second owner of the held buffer into `dst`. */
function cloneInto(dst: number, l: Lent): void {
	const m = top;
	const view = alloc(3 * WORD, WORD);
	addrPut(view, l.ptr);
	lenPut(view + WORD, l.length);
	addrPut(view + 2 * WORD, l.owner);
	s.d++;
	w[`${inst.prefix}_buf_clone`](dst, view);
	s.d--;
	top = m;
}

/** Write the null buffer, `None`, at `dst`. */
export function putNone(dst: number): void {
	lenPut(dst, 0);
	lenPut(dst + WORD, 0);
	lenPut(dst + 2 * WORD, 0);
}

/** Whether the buffer at `p` is `None`. */
export function isNone(p: number): boolean {
	return lenGet(p) === 0;
}

/** A copy of the bytes the buffer at `p` views. */
export function bytesLent(p: number): Uint8Array<ArrayBuffer> {
	return lentCopy(addrGet(p), lenGet(p + WORD));
}

/** The text of a copy of the UTF-8 the buffer at `p` views, checked as `std.strFromUtf8` checks any. */
export function strLent(p: number): Str {
	return lentRead(addrGet(p), lenGet(p + WORD), strFromUtf8);
}

/** A copy of the bytes of the buffer Rust returned at `p`, which it frees. */
export function bytes_(p: number): Uint8Array<ArrayBuffer> {
	const out = bytesLent(p);
	w[`${inst.prefix}_buf_free`](p);
	return out;
}

// Checked Rust borrows over `std_ref`: zero-allocation call-scoped null-lender `std_ref` for
// owned handles at the FFI boundary, single-check forwarding of existing `Ref`/`RefMut`, and
// disposable value-node / buffer conversions.

// #region web refs
/** Offset of `epoch_and_kind` in `std_ref`: 16 on wasm32 (24 bytes). */
const REF_EPOCH = 16;
/** Size of `std_ref` in bytes. */
const REF_SIZE = 24;

function rawRefRead(p: number): RawRef {
	return {
		ptr: addrGet(p),
		len: lenGet(p + WORD),
		node: addrGet(p + 2 * WORD),
		epoch: dv().getBigUint64(p + REF_EPOCH, true),
	};
}

function rawRefWrite(p: number, r: RawRef): void {
	addrPut(p, r.ptr as Addr);
	lenPut(p + WORD, Number(r.len));
	addrPut(p + 2 * WORD, r.node as Addr);
	dv().setUint32(p + 12, 0, true);
	dv().setBigUint64(p + REF_EPOCH, r.epoch, true);
}

/** Write a call-scoped null-lender `std_ref` for an owned handle at `p` (zero allocation). */
function putOwnedHandleRef(p: number, h: Handle<any>, mut: boolean): void {
	addrPut(p, hold(h));
	lenPut(p + WORD, 0);
	addrPut(p + 2 * WORD, NULL);
	dv().setUint32(p + 12, 0, true);
	dv().setBigUint64(p + REF_EPOCH, mut ? 1n : 0n, true);
}

/** Validate `arg` (`std_bytes_ref`) through `{prefix}_ref_bytes` and write the copied `Buf` at `rp`. */
function callRefBytes(rp: number, arg: number): void {
	const st = alloc(4, 4);
	dv().setInt32(st, 0, true);
	s.d++;
	w[`${inst.prefix}_ref_bytes`](rp, arg, st);
	s.d--;
	status(st, "ReadonlyBytes");
}
// #endregion web refs

type RefFreeToken =
	| { readonly kind: "value"; readonly free: string; readonly g: number; readonly raw: RawRef }
	| { readonly kind: "buf"; readonly owner: Addr; readonly g: number };

const refCollected = new FinalizationRegistry<RefFreeToken>((token) => {
	if (token.g !== gen || !live()) return;
	freeRefToken(token);
});

function freeRefToken(token: RefFreeToken): void {
	const m = enter();
	try {
		if (token.kind === "value") {
			const p = alloc(REF_SIZE, 8);
			rawRefWrite(p, token.raw);
			s.d++;
			w[token.free](p);
			s.d--;
		} else {
			const buf = alloc(3 * WORD, WORD);
			lenPut(buf, 0);
			lenPut(buf + WORD, 0);
			addrPut(buf + 2 * WORD, token.owner);
			s.d++;
			w[`${inst.prefix}_buf_free`](buf);
			s.d--;
		}
	} finally {
		leave(m);
	}
}

function makeRefOps(g: number): RefOps {
	return {
		check() {
			if (g !== gen) throw unloaded("Ref");
		},
		readBytes(ptr, len, node, epoch) {
			if (g !== gen) throw unloaded("ReadonlyBytes");
			const m = enter();
			try {
				const arg = alloc(REF_SIZE, 8);
				rawRefWrite(arg, { ptr, len, node, epoch });
				const rp = alloc(3 * WORD, WORD);
				callRefBytes(rp, arg);
				return bytes_(rp);
			} finally {
				leave(m);
			}
		},
		free(_raw, token) {
			const t = token as RefFreeToken;
			if (t.g !== gen || !live()) {
				refCollected.unregister(t);
				return;
			}
			freeRefToken(t);
			refCollected.unregister(t);
		},
	};
}

/**
 * Write a `std_ref` at `p`: forwards an existing `Ref`/`RefMut`'s 4 words via a single check
 * (validating its Rust ABI `tag`), or produces a call-scoped null-lender `std_ref` directly
 * from an owned `Handle` with zero wrapper allocation (validating `kind` when provided).
 */
export function refPut(p: number, v: unknown, mut: boolean, tag: string, kind?: Kind): void {
	const raw = refRead(v, inst.refOps, tag);
	if (raw !== undefined) {
		if (raw === null) throw new Error("a borrow from another instance cannot cross as a reference");
		rawRefWrite(p, raw);
		return;
	}
	if (kind === undefined) {
		throw new TypeError(v instanceof Handle ? `expected Ref<${tag}>, got ${v.k.name}` : `expected Ref<${tag}>`);
	}
	if (!(v instanceof Handle)) throw new TypeError(`expected ${kind.name}`);
	if (v.k !== kind) {
		throw new TypeError(`expected ${kind.name}, got ${v.k.name}`);
	}
	putOwnedHandleRef(p, v, mut);
}

/** Write a tagged `Ty::View` for `&[u8]`: loan arm when `v` is a `ReadonlyBytes` of this instance, else view arm. */
export function viewPutBytes(p: number, offset: number, v: Uint8Array | Bytes | ReadonlyBytes): void {
	const raw = refRead(v, inst.refOps, "bytes");
	if (raw !== undefined) {
		if (raw !== null) {
			dv().setUint8(p, 0);
			rawRefWrite(p + offset, raw);
			return;
		}
		dv().setUint8(p, 1);
		putBytes(p + offset, (v as ReadonlyBytes).slice());
		return;
	}
	dv().setUint8(p, 1);
	putBytes(p + offset, v as Uint8Array | Bytes);
}

/** Write a tagged `Ty::View` for `&str`: loan arm when `v` is a `StrRef` of this instance, else view arm. */
export function viewPutStr(p: number, offset: number, v: Str | StrRef): void {
	const raw = refRead(v, inst.refOps, "str");
	if (raw !== undefined) {
		if (raw !== null) {
			dv().setUint8(p, 0);
			rawRefWrite(p + offset, raw);
			return;
		}
		dv().setUint8(p, 1);
		putBytes(p + offset, (v as StrRef).utf8());
		return;
	}
	dv().setUint8(p, 1);
	putStr(p + offset, v as Str);
}

/**
 * Write the tag (and loan arm, if `v` is a `Ref` matching `tag`) of a `Ty::View` for a record
 * or slice: returns `true` if the loan arm was written, `false` if the caller must write the
 * view arm.
 */
export function viewPutRef(p: number, offset: number, v: unknown, tag: string): boolean {
	const raw = refRead(v, inst.refOps, tag);
	if (raw === undefined) {
		if (v instanceof Handle) throw new TypeError(`expected ${tag}, got ${v.k.name}`);
		dv().setUint8(p, 1);
		return false;
	}
	if (raw === null) throw new Error("a borrow from another instance cannot cross as a reference");
	dv().setUint8(p, 0);
	rawRefWrite(p + offset, raw);
	return true;
}

/** Read a non-owning `Ref<T>` returned at `p`, keeping `keep` strongly reachable against GC. */
export function refGet<T>(p: number, tag: string, keep?: unknown): Ref<T> {
	const raw = rawRefRead(p);
	return refMake<T>(raw, inst.refOps, tag, Number(raw.len), keep);
}

/** Read an optional non-owning `Ref<T>` returned at `p` (null `ptr` is `undefined`). */
export function refGetOr<T>(p: number, tag: string, keep?: unknown): Ref<T> | undefined {
	const raw = rawRefRead(p);
	return raw.ptr === NULL ? undefined : refMake<T>(raw, inst.refOps, tag, Number(raw.len), keep);
}

/** Read a non-owning `RefMut<T>` returned at `p`. */
export function refMutGet<T>(p: number, tag: string, keep?: unknown): RefMut<T> {
	return refGet<T>(p, tag, keep) as unknown as RefMut<T>;
}

/** Read an optional non-owning `RefMut<T>` returned at `p`. */
export function refMutGetOr<T>(p: number, tag: string, keep?: unknown): RefMut<T> | undefined {
	return refGetOr<T>(p, tag, keep) as unknown as RefMut<T> | undefined;
}

/** Read a non-owning `Slice<T>` returned at `p`. */
export function sliceGet<T>(p: number, tag: string, keep?: unknown): Slice<T> {
	const raw = rawRefRead(p);
	return refMake<readonly T[]>(raw, inst.refOps, tag, Number(raw.len), keep) as unknown as Slice<T>;
}

/** Read an optional non-owning `Slice<T>` returned at `p`. */
export function sliceGetOr<T>(p: number, tag: string, keep?: unknown): Slice<T> | undefined {
	const raw = rawRefRead(p);
	return raw.ptr === NULL ? undefined : (refMake<readonly T[]>(raw, inst.refOps, tag, Number(raw.len), keep) as unknown as Slice<T>);
}

/** Read a non-owning `SliceMut<T>` returned at `p`. */
export function sliceMutGet<T>(p: number, tag: string, keep?: unknown): SliceMut<T> {
	return sliceGet<T>(p, tag, keep) as unknown as SliceMut<T>;
}

/** Read an optional non-owning `SliceMut<T>` returned at `p`. */
export function sliceMutGetOr<T>(p: number, tag: string, keep?: unknown): SliceMut<T> | undefined {
	return sliceGetOr<T>(p, tag, keep) as unknown as SliceMut<T> | undefined;
}

/** Read a non-owning `ReadonlyBytes` returned at `p`. */
export function bytesRefGet(p: number, keep?: unknown): ReadonlyBytes {
	const raw = rawRefRead(p);
	return bytesRefMake(raw, inst.refOps, Number(raw.len), keep);
}

/** Read an optional non-owning `ReadonlyBytes` returned at `p`. */
export function bytesRefGetOr(p: number, keep?: unknown): ReadonlyBytes | undefined {
	const raw = rawRefRead(p);
	return raw.ptr === NULL ? undefined : bytesRefMake(raw, inst.refOps, Number(raw.len), keep);
}

/** Read a non-owning `StrRef` returned at `p`. */
export function strRefGet(p: number, keep?: unknown): StrRef {
	const raw = rawRefRead(p);
	return strRefMake(raw, inst.refOps, Number(raw.len), keep);
}

/** Read an optional non-owning `StrRef` returned at `p`. */
export function strRefGetOr(p: number, keep?: unknown): StrRef | undefined {
	const raw = rawRefRead(p);
	return raw.ptr === NULL ? undefined : strRefMake(raw, inst.refOps, Number(raw.len), keep);
}

/** Read a non-owning `BytesRefMut` returned at `p`. */
export function bytesRefMutGet(p: number, keep?: unknown): BytesRefMut {
	return bytesRefGet(p, keep) as BytesRefMut;
}

/** Read an optional non-owning `BytesRefMut` returned at `p`. */
export function bytesRefMutGetOr(p: number, keep?: unknown): BytesRefMut | undefined {
	return bytesRefGetOr(p, keep) as BytesRefMut | undefined;
}

/** Read a non-owning `StrRefMut` returned at `p`. */
export function strRefMutGet(p: number, keep?: unknown): StrRefMut {
	return strRefGet(p, keep) as StrRefMut;
}

/** Read an optional non-owning `StrRefMut` returned at `p`. */
export function strRefMutGetOr(p: number, keep?: unknown): StrRefMut | undefined {
	return strRefGetOr(p, keep) as StrRefMut | undefined;
}

/** Read a disposable owned value-node `OwnedRef<T>` returned at `p`, freed by `free`. */
export function ownedRefGet<T>(p: number, free: string, tag: string, len?: number): OwnedRef<T> {
	const raw = rawRefRead(p);
	const token: RefFreeToken = { kind: "value", free, g: gen, raw };
	const r = refMakeOwned<T>(raw, inst.refOps, tag, token, len ?? Number(raw.len));
	refCollected.register(r, token, token);
	return r;
}

/** Read a disposable owned value-node `OwnedRefMut<T>` returned at `p`, freed by `free`. */
export function ownedRefMutGet<T>(p: number, free: string, tag: string, len?: number): OwnedRefMut<T> {
	return ownedRefGet<T>(p, free, tag, len) as unknown as OwnedRefMut<T>;
}

/** Read a disposable owned slice value-node `OwnedSlice<T>` returned at `p`, freed by `free`. */
export function ownedSliceGet<T>(p: number, free: string, tag: string, len: number): OwnedSlice<T> {
	return ownedRefGet<readonly T[]>(p, free, tag, len) as unknown as OwnedSlice<T>;
}

/** Own a Rust buffer copy of `data` as a disposable `ReadonlyBytes` (`&[u8]`). */
export function bufAsRef(data: Uint8Array | Bytes): OwnedReadonlyBytes {
	const m = enter();
	try {
		const src = alloc(3 * WORD, WORD);
		putBytes(src, data);
		const ownedBuf = alloc(3 * WORD, WORD);
		s.d++;
		w[`${inst.prefix}_buf_copy`](ownedBuf, src);
		s.d--;
		const owner = addrGet(ownedBuf + 2 * WORD);
		const len = lenGet(ownedBuf + WORD);
		const rp = alloc(REF_SIZE, 8);
		s.d++;
		w[`${inst.prefix}_buf_as_ref`](rp, ownedBuf);
		s.d--;
		const raw = rawRefRead(rp);
		const token: RefFreeToken = { kind: "buf", owner, g: gen };
		const r = bytesRefMakeOwned(raw, inst.refOps, token, len);
		refCollected.register(r, token, token);
		return r;
	} finally {
		leave(m);
	}
}

/** Own a Rust UTF-8 buffer copy of `text` as a disposable `StrRef` (`&str`). */
export function strAsRef(text: Str): OwnedStrRef {
	const m = enter();
	try {
		const src = alloc(3 * WORD, WORD);
		putStr(src, text);
		const ownedBuf = alloc(3 * WORD, WORD);
		s.d++;
		w[`${inst.prefix}_buf_copy`](ownedBuf, src);
		s.d--;
		const owner = addrGet(ownedBuf + 2 * WORD);
		const len = lenGet(ownedBuf + WORD);
		const rp = alloc(REF_SIZE, 8);
		s.d++;
		w[`${inst.prefix}_str_as_ref`](rp, ownedBuf);
		s.d--;
		const raw = rawRefRead(rp);
		const token: RefFreeToken = { kind: "buf", owner, g: gen };
		const r = strRefMakeOwned(raw, inst.refOps, token, len);
		refCollected.register(r, token, token);
		return r;
	} finally {
		leave(m);
	}
}

/**
 * Bytes up to this many that a call returns are copied out: an engine keeps a typed array
 * this short in its own heap, so the copy costs less than lending Rust's buffer, and past
 * it V8's copy, which needs a buffer of its own, costs more than the lend. SpiderMonkey's
 * lend costs more than its copy up to about 4 KiB, as bench/ffi/README.md measures.
 */
const LEND = 64;

// #region web lends
/**
 * Whether bytes of `len` a call returned are lent: so that lent bytes a caller forgot to
 * dispose, which the collector frees only once it runs for its own heap, make memory grow
 * by no more than a third, they lend while their length stays under a quarter of memory,
 * and while memory has grown by no more than a third since none were lent, which bounds
 * what slices keep that their length does not.
 */
function lends(len: number): boolean {
	const size = memory!.buffer.byteLength;
	if (inst.lentLength === 0) inst.unlentSize = size;
	return len > LEND && inst.lentLength + len <= size / 4 && size - inst.unlentSize <= inst.unlentSize / 3;
}

/** A copy of the bytes from `from` up to `to` of the `len` at `ptr`, as `Uint8Array`'s `slice`. */
function lentSlice(ptr: Addr, len: number, from?: number, to?: number): Uint8Array<ArrayBuffer> {
	return mem().subarray(ptr, ptr + len).slice(from, to);
}

// `set`, taken at load, which copies at once and runs no JavaScript.
const setInto = Function.prototype.call.bind(Uint8Array.prototype.set) as (into: Uint8Array, from: Uint8Array) => void;

/** Copy the bytes from `from` of those at `ptr` into all of `into`, as [lentSlice] would without its copy. */
function lentCopyInto(ptr: Addr, from: number, into: Uint8Array): void {
	setInto(into, mem().subarray(ptr + from, ptr + from + lengthOf(into)));
}

/** Only Node reports changes to the engine's external memory. */
function external(_delta: number): void {}
// #endregion web lends

/** The frees the garbage collector makes of lent bytes never disposed: each owner and length. */
const unlent = new FinalizationRegistry<[Addr, number, number]>(([owner, length, g]) => {
	if (g === gen && live()) ownerFree(owner, length);
});

/** Free the owner of `length` lent bytes, which frees Rust's buffer once it is the last. */
function ownerFree(owner: Addr, length: number): void {
	inst.lentLength -= length;
	external(-length);
	const m = enter();
	try {
		const buf = alloc(3 * WORD, WORD);
		lenPut(buf, 0);
		lenPut(buf + WORD, 0);
		addrPut(buf + 2 * WORD, owner);
		s.d++;
		w[`${inst.prefix}_buf_free`](buf);
		s.d--;
	} finally {
		leave(m);
	}
}

/**
 * What this runtime keeps of Rust's buffer a `Bytes` lends: where it is, its owner and
 * length, and its slot in the nursery, or whether it registered once it left.
 */
class Lent {
	readonly ptr: Addr;
	readonly owner: Addr;
	readonly length: number;
	b!: Bytes;
	n = UNREGISTERED;
	/** The generation of the instance whose buffer it is. */
	readonly g: number = gen;

	constructor(ptr: Addr, owner: Addr, length: number) {
		this.ptr = ptr;
		this.owner = owner;
		this.length = length;
	}
}

/** This runtime as the lender of the buffers its `Bytes` view, which `@rust2/std` reads them through. */
const lender: Lender = {
	at: (lent, _b, i) => lentByte(current(lent as Lent).ptr, i),
	slice: (lent, _b, from, to) => lentSlice(current(lent as Lent).ptr, (lent as Lent).length, from, to),
	copyInto: (lent, _b, from, into) => lentCopyInto(current(lent as Lent).ptr, from, into),
	clone(lent) {
		const l = current(lent as Lent);
		const m = enter();
		try {
			const dst = alloc(3 * WORD, WORD);
			cloneInto(dst, l);
			return lendBytes(dst, l.length);
		} finally {
			leave(m);
		}
	},
	free(lent) {
		// Of an unloaded instance, whose nursery and registry are gone: nothing is left to free.
		const l = current(lent as Lent);
		if (l.n >= 0) inst.nursery[l.n] = undefined;
		else if (l.n === REGISTERED) unlent.unregister(l.b);
		ownerFree(l.owner, l.length);
	},
};

/** `l`, throwing if its instance was unloaded. */
function current(l: Lent): Lent {
	if (l.g !== gen) throw unloaded("Bytes");
	return l;
}

/** Push the bytes `l` lends out of the nursery, registering them unless disposed. */
function lentEvict(l: Lent): void {
	if (bytesClosed(l.b)) {
		l.n = UNREGISTERED;
		return;
	}
	unlent.register(l.b, [l.owner, l.length, l.g], l.b);
	l.n = REGISTERED;
}

/** The bytes of the buffer Rust returned at `p`: lent past [LEND] bytes, else copied and freed. */
export function returnedBytes(p: number): Bytes {
	const len = lenGet(p + WORD);
	return lends(len) ? lendBytes(p, len) : bytesFromCopy(bytes_(p));
}

/** Register every new owner, including an explicit clone, with the same accounting as its free. */
function lendBytes(p: number, len: number): Bytes {
	const l = new Lent(addrGet(p), addrGet(p + 2 * WORD), len);
	l.b = bytesFromLender(lender, l, len);
	inst.lentLength += len;
	external(len);
	l.n = nurse(l);
	return l.b;
}

/** The text of the buffer Rust returned at `p`, which it frees. */
export function str(p: number): Str {
	const out = strLent(p);
	w[`${inst.prefix}_buf_free`](p);
	return out;
}

/**
 * The string of the text Rust returned at `p`, which it frees: what `toString` and `debug`
 * give, decoded in place, with no `Str` to discard.
 */
export function text(p: number): string {
	const out = lentRead(addrGet(p), lenGet(p + WORD), decoded);
	w[`${inst.prefix}_buf_free`](p);
	return out;
}

/** Rust's own copy of `text`, as `buf_copy` makes it, written at `dst`: what a closure returns. */
export function copied(dst: number, text: Str): void {
	const m = top;
	const view = alloc(3 * WORD, WORD);
	putStr(view, text);
	s.d++;
	w[`${inst.prefix}_buf_copy`](dst, view);
	s.d--;
	top = m;
}

/** Give a callback result to Rust. `out` has no call frame to release a hold for us. */
export function copiedBytes(dst: number, data: Uint8Array | Bytes): void {
	if (data instanceof Bytes) {
		const read = bytesArg(data, lender, true);
		if (read instanceof Lent) {
			try {
				cloneInto(dst, current(read));
			} finally {
				bytesRelease(data, lender);
			}
			return;
		}
		data = read as Uint8Array;
	}
	const m = top;
	const view = alloc(3 * WORD, WORD);
	putBytes(view, data);
	s.d++;
	w[`${inst.prefix}_buf_copy`](dst, view);
	s.d--;
	top = m;
}

/** Write the `[u8; n]` `data` at `p`, which throws unless it holds exactly `n` bytes. */
export function arrayPut(p: number, data: Uint8Array, n: number): void {
	const length = typedLength(data, "Uint8Array");
	if (length !== n) throw new RangeError(`${length} bytes are no [u8; ${n}]`);
	mem().set(data, p);
}

/** A path's bytes, which may be any on wasm32, as on Unix. */
export function pathBytes(path: PathBuf): Uint8Array {
	return path.bytes;
}

// Values of std's types, as the C ABI lays them out.

/** The `Duration` at `p`. */
export function durationGet(p: number): Duration {
	return { secs: u64Get(p), nanos: dv().getUint32(p + 8, true) };
}

/** Write the `Duration` `v` at `p`: nanoseconds of a second or more throw. */
export function durationPut(p: number, v: Duration): void {
	const nanos = int(v.nanos, 0, 999999999, "Duration's nanoseconds");
	u64Put(p, v.secs);
	put32(p + 8, nanos);
}

function octets(p: number, n: number): Uint8Array {
	return mem().slice(p, p + n);
}

function putOctets(p: number, v: Uint8Array, n: number): void {
	if (typedLength(v, "Uint8Array") !== n) throw new RangeError(`an address is no ${n} bytes`);
	mem().set(v, p);
}

export function ipv4Get(p: number): Ipv4Addr {
	return { octets: octets(p, 4) };
}

export function ipv4Put(p: number, v: Ipv4Addr): void {
	putOctets(p, v.octets, 4);
}

export function ipv6Get(p: number): Ipv6Addr {
	return { octets: octets(p, 16) };
}

export function ipv6Put(p: number, v: Ipv6Addr): void {
	putOctets(p, v.octets, 16);
}

export function ipGet(p: number): IpAddr {
	return dv().getUint8(p) !== 0 ? { tag: "V6", _0: ipv6Get(p + 1) } : { tag: "V4", _0: ipv4Get(p + 1) };
}

export function ipPut(p: number, v: IpAddr): void {
	const { tag, _0 } = v;
	if (tag === "V6") ipv6Put(p + 1, _0);
	else if (tag === "V4") ipv4Put(p + 1, _0);
	else throw new RangeError("an IpAddr is V4 or V6");
	put8(p, tag === "V6" ? 1 : 0);
}

export function socketV4Get(p: number): SocketAddrV4 {
	return { ip: ipv4Get(p), port: dv().getUint16(p + 4, true) };
}

export function socketV4Put(p: number, v: SocketAddrV4): void {
	ipv4Put(p, v.ip);
	put16(p + 4, int(v.port, 0, 0xffff, "port"));
}

export function socketV6Get(p: number): SocketAddrV6 {
	const d = dv();
	return {
		ip: ipv6Get(p),
		port: d.getUint16(p + 16, true),
		flowinfo: d.getUint32(p + 20, true),
		scopeId: d.getUint32(p + 24, true),
	};
}

export function socketV6Put(p: number, v: SocketAddrV6): void {
	ipv6Put(p, v.ip);
	const port = int(v.port, 0, 0xffff, "port");
	const flowinfo = int(v.flowinfo, 0, 0xffffffff, "flow label");
	const scope = int(v.scopeId, 0, 0xffffffff, "scope");
	const d = dv();
	d.setUint16(p + 16, port, true);
	d.setUint32(p + 20, flowinfo, true);
	d.setUint32(p + 24, scope, true);
}

export function socketGet(p: number): SocketAddr {
	return dv().getUint8(p) !== 0 ? { tag: "V6", _0: socketV6Get(p + 4) } : { tag: "V4", _0: socketV4Get(p + 4) };
}

export function socketPut(p: number, v: SocketAddr): void {
	const { tag, _0 } = v;
	if (tag === "V6") socketV6Put(p + 4, _0);
	else if (tag === "V4") socketV4Put(p + 4, _0);
	else throw new RangeError("a SocketAddr is V4 or V6");
	put8(p, tag === "V6" ? 1 : 0);
}

// What JavaScript implements for Rust, each found by its token.

/** The last token handed out. */
let token = 0;

// #region web token
/** A new token. */
function fresh(): number {
	return ++token;
}
// #endregion web token

// #region web hooks
/** Tell Rust how many tokens JavaScript holds, once that changes: the module has no other thread to call them. */
function relayed(): void {}

/** Tell the runtime whether a call into Rust pends, once that changes: the page lives on regardless. */
function pends(_pending: boolean): void {}
// #endregion web hooks

/** A token for `value`, which Rust frees through `free`, calling `drop` then. */
export function give(value: unknown, drop?: () => void): number {
	const t = fresh();
	inst.tokens.set(t, value);
	relayed();
	if (drop) inst.drops.set(t, drop);
	return t;
}

/** Release the token `t` Rust dropped, calling what its drop does. */
function freeToken(t: number): void {
	const drop = inst.drops.get(t);
	inst.tokens.delete(t);
	relayed();
	inst.drops.delete(t);
	inst.frees.delete(t);
	drop?.();
}

// #region web host
/** Release the token `t` a host module's import dropped, calling what its drop does. */
export function dropToken(t: number): void {
	freeToken(t);
}

/** The value of the token `t` Rust handed over with a `Js<C>` it returned, which JavaScript now owns. */
export function jsTake<T>(t: number): T {
	if (!inst.tokens.has(t)) abort("a JavaScript object Rust returned: its token is no live one");
	const value = inst.tokens.get(t) as T;
	inst.tokens.delete(t);
	relayed();
	inst.frees.delete(t);
	return value;
}

/**
 * Run `unload` if the module unloads while Rust still holds the token `t`, once the instance
 * is torn down: how a host module frees what Rust's drop would have, such as a codec no
 * collection frees in time. It must not call into the module.
 */
export function onTokenUnload(t: number, unload: () => void): void {
	if (!inst.tokens.has(t)) abort("a JavaScript value Rust holds: its token is no live one");
	inst.frees.set(t, unload);
}

/** A token for `value`, as `give`'s, which runs `unload` as `onTokenUnload` does. */
export function giveUnload(value: unknown, unload: () => void): number {
	const t = give(value);
	inst.frees.set(t, unload);
	return t;
}

/** Whether `v` is an instance of the global class `name`: never, where this runtime has none. */
export function isInstance(v: unknown, name: string): boolean {
	const c: unknown = (globalThis as Record<string, unknown>)[name];
	if (typeof c !== "function") return false;
	try {
		return v instanceof c;
	} catch {
		// A constructor without a prototype object, such as an arrow function, has no instances.
		return false;
	}
}

/** `v`, which a `Js<C>` parameter takes: a TypeError unless it is an instance of the global class `name`. */
export function jsCheck<T>(v: T, name: string): T {
	if (!isInstance(v, name)) throw new TypeError(`${shown(v)} is no ${name}`);
	return v;
}

/** The text of the `len` bytes of UTF-8 at `p`, which a host module's import passes. */
export function textAt(p: Addr, len: number): string {
	return decoded(mem().subarray(p, p + len));
}
/** Cancel `promise` on a microtask of its own, if it is a `std.Call`: its cancel may call into a module, which a call out of Rust must not. */
export function cancelLater(promise: Promise<unknown>): void {
	const cancel = callCancel(promise);
	if (cancel !== undefined) queueMicrotask(cancel);
}

/** The loaded instance's generation, which a host module's callback keeps to wake only that instance. */
export function generation(): number {
	return gen;
}

/** Whether the instance of generation `g` is loaded and may run Rust: none of its calls aborted or trapped. */
export function alive(g: number): boolean {
	return g === gen && live();
}

/**
 * Call the C function `f` with `data` from a callback, outside any call into the module, as
 * a host module's wake does: nothing, once the instance of generation `g` was unloaded or
 * aborted. kio's clock advances first, as each call into the module does.
 */
export function callIn(g: number, f: Addr, data: Addr): void {
	if (!alive(g)) return;
	const m = enter();
	try {
		s.d++;
		w[`${inst.space}_call`](f, data);
		s.d--;
	} finally {
		leave(m);
	}
}

// #endregion web host

/** Write at `p` the implementation `value` of a callback interface, which Rust calls through
 * `vtable` and closes once it drops it. */
export function callbackPut(p: number, vtable: Addr, value: { close?(): void }): void {
	const t = give(value, () => value.close?.());
	addrPut(p, vtable);
	lenPut(p + WORD, t);
}

/** A token for `value`, forgotten once the running call returns. */
export function lend(value: unknown): number {
	const t = fresh();
	inst.tokens.set(t, value);
	relayed();
	lent.push(t);
	return t;
}

/** The value of `t`. */
export function find<T>(t: number): T {
	return inst.tokens.get(t) as T;
}

/** The table index of each C function the runtime's values take, as `fns` gives them. */
type Fns = { readonly wake: Addr; readonly wakerDrop: Addr; readonly free: Addr; readonly poll: Addr; readonly read: Addr; readonly seek: Addr; readonly valuePoll: Addr };
/** The names of [Fns], in the order `fns` writes them. */
const FNS = ["wake", "wakerDrop", "free", "poll", "read", "seek", "valuePoll"] as const;
/** [Fns] with no module loaded. */
const NO_FNS: Fns = { wake: NULL, wakerDrop: NULL, free: NULL, poll: NULL, read: NULL, seek: NULL, valuePoll: NULL };
/** The loaded instance's [Fns]. */
export let fn: Fns = NO_FNS;

/**
 * Run `f`, which JavaScript does for Rust inside a call, aborting the module on what it
 * throws, since Rust has nowhere to unwind to.
 */
export function out<T>(what: string, f: () => T): T {
	// What `f` takes of the stack, it gives back: a value lowered there is read by now.
	const m = top;
	s.d--;
	outs++;
	try {
		return f();
	} catch (e) {
		if (aborted !== undefined) throw e;
		return abort(`${what}: a call into JavaScript threw ${thrown(e)}`);
	} finally {
		outs--;
		s.d++;
		top = m;
	}
}

/**
 * What `e` says, with its stack: V8's begins with its message, which SpiderMonkey's lacks.
 * It never throws, so [out] always aborts: a stack `Error.prepareStackTrace` made no string,
 * or a value no string shows, says so instead.
 */
function thrown(e: unknown): string {
	try {
		if (!(e instanceof Error) || typeof e.stack !== "string") return String(e);
		return e.stack.startsWith(String(e)) ? e.stack : `${e}\n${e.stack}`;
	} catch {
		return "what no string shows";
	}
}

/** Write a waker of `t`'s wakes at `dst`. */
function putWaker(dst: number, t: number): void {
	addrPut(dst, fn.wake);
	addrPut(dst + WORD, fn.wakerDrop);
	lenPut(dst + 2 * WORD, t);
}

/** Write at `dst` a waker Rust holds until it drops it, calling `wake` on a microtask. */
export function wakerOf(dst: number, wake: () => void): void {
	const t = fresh();
	inst.wakes.set(t, wake);
	inst.drops.set(t, () => inst.wakes.delete(t));
	putWaker(dst, t);
}

/** A waker Rust returned at `p`, the caller's to wake through Rust and drop once. */
export function wakerGet(p: number): Waker {
	const wake = addrGet(p);
	const drop = addrGet(p + WORD);
	const data = addrGet(p + 2 * WORD);
	const g = gen;
	let dropped = false;
	const waker = {
		wake() {
			if (dropped) throw new Error("Waker is closed");
			if (g !== gen) throw unloaded("Waker");
			const m = enter();
			try {
				s.d++;
				w[`${inst.space}_call`](wake, data);
				s.d--;
			} finally {
				leave(m);
			}
		},
		[Symbol.dispose]() {
			if (dropped) return;
			dropped = true;
			wakers.unregister(waker);
			if (g !== gen) throw unloaded("Waker");
			const m = enter();
			try {
				s.d++;
				w[`${inst.space}_call`](drop, data);
				s.d--;
			} finally {
				leave(m);
			}
		},
	};
	wakers.register(waker, [drop, data, g], waker);
	return waker;
}

const wakers = new FinalizationRegistry<[Addr, Addr, number]>(([drop, data, g]) => {
	if (g !== gen || !live()) return;
	s.d++;
	w[`${inst.space}_call`](drop, data);
	s.d--;
});

/**
 * A future JavaScript gave Rust: its promise's outcome, and the waker of Rust's last poll. One
 * of a payload keeps what its promise settled to, which Rust hands back as its payload; one of
 * a value keeps what its promise resolved to, which Rust's ready poll lends `set` the slot of.
 */
type Foreign = {
	given: boolean;
	done: boolean;
	failed: unknown;
	wake: Addr;
	drop: Addr;
	data: Addr;
	call?: Call<unknown>;
	payload: boolean;
	rejected: boolean;
	settled: unknown;
	set: ((slot: Addr, value: unknown) => void) | undefined;
	/** The generation of the instance it was given to, whose waker alone it calls. */
	g: number;
};

/**
 * Subscribe to a future before validating handles or transferring any value to Rust: of a
 * payload if `payload`, whose value or rejection Rust hands back, or else of nothing, or of a
 * value `set` sets in the slot of Rust's ready poll, whose rejection aborts.
 */
export function futurePrepare(
	promise: Promise<unknown>,
	payload = false,
	set?: (slot: Addr, value: unknown) => void,
): Foreign {
	const f: Foreign = { given: false, done: false, failed: undefined, wake: NULL, drop: NULL, data: NULL, payload, rejected: false, settled: undefined, set, g: gen };
	if (callCancel(promise) !== undefined) f.call = promise as Call<unknown>;
	promise.then(
		(v) => settle(f, false, v),
		(e) => settle(f, true, e),
	);
	return f;
}

/** Transfer a prepared future to Rust without running user JavaScript. */
export function futurePut(dst: number, f: Foreign): void {
	f.given = true;
	if (f.failed !== undefined && !(f.failed instanceof Cancelled)) abort(`a future given to Rust: it rejected with ${f.failed}`);
	const t = give(f, () => {
		f.done = true;
		release(f);
		if (f.call) callCancel(f.call)?.();
	});
	addrPut(dst, f.set === undefined ? fn.poll : fn.valuePoll);
	addrPut(dst + WORD, fn.free);
	lenPut(dst + 2 * WORD, t);
}

/** Write at `dst` the future Rust polls of `promise`, until it completes. */
export function futureOf(dst: number, promise: Promise<unknown>): void {
	futurePut(dst, futurePrepare(promise));
}

/**
 * The value of the payload Rust handed back at `p`, which a future of a payload this runtime
 * gave Rust produced, released here as Rust's drop would: it throws what its promise rejected
 * with. Any other payload aborts, before its data is read.
 */
export function payloadGet(p: number): unknown {
	const t = lenGet(p);
	const f = inst.tokens.get(t) as Foreign | undefined;
	if (addrGet(p + 2 * WORD) !== fn.poll || f === undefined || !f.payload) {
		return abort("a payload Rust handed back: no future of this runtime produced it");
	}
	inst.tokens.delete(t);
	relayed();
	const drop = inst.drops.get(t);
	inst.drops.delete(t);
	drop?.();
	if (f.rejected) throw f.settled;
	return f.settled;
}

/** The `Call` of a future ready at its first poll, whose value `value` gives, or else which rejects with what it throws. */
export function readyWith<T>(value: () => T): Call<T> {
	try {
		return ready(value());
	} catch (e) {
		return failed(e);
	}
}

function settle(f: Foreign, rejected: boolean, outcome: unknown): void {
	// Given to an unloaded instance, which nothing of it reaches, so neither does its outcome.
	if (f.done || f.g !== gen) return;
	if (f.payload || (f.set !== undefined && !rejected)) {
		f.rejected = rejected;
		f.settled = outcome;
	} else if (rejected) {
		const failed = outcome ?? new Error("a future given to Rust rejected");
		if (f.given && !(failed instanceof Cancelled)) abort(`a future given to Rust: it rejected with ${failed}`);
		f.failed = failed;
	}
	f.done = true;
	const { wake, data } = f;
	if (data === NULL || aborted !== undefined) return;
	const m = enter();
	try {
		s.d++;
		w[`${inst.space}_call`](wake, data);
		s.d--;
	} finally {
		leave(m);
	}
	release(f);
}

/** Drop the waker `f` holds, if any. */
function release(f: Foreign): void {
	if (f.data === NULL || aborted !== undefined || f.g !== gen) return;
	const { drop, data } = f;
	f.data = NULL;
	const m = enter();
	try {
		s.d++;
		w[`${inst.space}_call`](drop, data);
		s.d--;
	} finally {
		leave(m);
	}
}

/** Write at `dst` `reader`, lent to Rust for the running call. */
export function readerOf(dst: number, reader: Reader): void {
	const t = lend(reader);
	addrPut(dst, fn.read);
	addrPut(dst + WORD, fn.seek);
	lenPut(dst + 2 * WORD, t);
}

/** Write the error `e` a reader threw at `err`, as an `io::Error`'s message. */
function readerError(err: number, e: unknown): false {
	// A lone surrogate of the message is replaced: it says what failed, which no caller checks.
	copiedBytes(err, textEncoder().encode(e instanceof Error ? e.message : String(e)));
	return false;
}

/** Poll `f` with the waker at `waker`, which it holds until it is done: whether it is. */
function polled(f: Foreign, waker: number): boolean {
	release(f);
	if (f.done) {
		s.d++;
		w[`${inst.space}_call`](addrGet(waker + WORD), addrGet(waker + 2 * WORD));
		s.d--;
		return true;
	}
	f.wake = addrGet(waker);
	f.drop = addrGet(waker + WORD);
	f.data = addrGet(waker + 2 * WORD);
	return false;
}

/** The module's clock reached the deadline its timer was armed for: Rust advances it. */
function deadlined(): void {
	inst.deadline = undefined;
	if (!live()) return;
	const m = enter();
	try {
		s.d++;
		w[`${inst.space}_deadline`]();
		s.d--;
	} finally {
		leave(m);
	}
}

/** The functions the module imports from `rust2`: the C functions of what JavaScript implements. */
function rust2(extra: Record<string, (...args: number[]) => unknown>): Record<string, unknown> {
	return {
		...extra,
		// Arm the clock's timer in place of the last, or with a negative `ms` disarm it. A
		// timer cut short by `setTimeout`'s limit fires early, and Rust arms it again.
		rust2_deadline(ms: number) {
			if (typeof setTimeout !== "function" || typeof clearTimeout !== "function") {
				throw new Error("WASI timers require setTimeout and clearTimeout in this global scope");
			}
			if (inst.deadline !== undefined) clearTimeout(inst.deadline);
			inst.deadline = ms < 0 ? undefined : setTimeout(deadlined, Math.min(Math.ceil(ms), 2 ** 31 - 1));
		},
		rust2_wake(t: number) {
			const wake = inst.wakes.get(t);
			if (wake) queueMicrotask(wake);
		},
		rust2_waker_drop(t: number) {
			inst.drops.get(t)?.();
			inst.drops.delete(t);
		},
		rust2_free(t: number) {
			out("a drop", () => freeToken(t));
		},
		rust2_future_poll(t: number, waker: number): number {
			return out("a future's poll", () => (polled(find<Foreign>(t), waker) ? 1 : 0));
		},
		// A future of a value's: once ready, it sets what its promise resolved to in `slot`.
		rust2_value_poll(t: number, waker: number, slot: Addr): number {
			return out("a future's poll", () => {
				const f = find<Foreign>(t);
				if (!polled(f, waker)) return 0;
				// One that ended with no value aborts: cancelled, or rejected before Rust took
				// it.
				if (f.failed !== undefined) {
					abort(
						f.failed instanceof Cancelled
							? "a future of a value given to Rust: it was cancelled, so it has no value"
							: `a future given to Rust: it rejected with ${f.failed}`,
					);
				}
				f.set!(slot, f.settled);
				return 1;
			});
		},
		rust2_reader_read(t: number, buf: Addr, len: number, n: number, err: number): number {
			return out("a reader's read", () => {
				const owned = new Uint8Array(len);
				let got: number;
				try {
					got = find<Reader>(t).read(owned);
				} catch (e) {
					return readerError(err, e) ? 1 : 0;
				}
				if (Number.isInteger(got) && got > 0 && got <= len) lentWrite(buf, owned.subarray(0, got));
				lenPut(n, got >>> 0 === got ? got : 0xffffffff);
				return 1;
			});
		},
		rust2_reader_seek(t: number, whence: number, offset: bigint, position: number, err: number): number {
			return out("a reader's seek", () => {
				const from: SeekFrom = whence === 0 ? "Start" : whence === 1 ? "Current" : "End";
				let at: u64;
				try {
					at = find<Reader>(t).seek(from === "Start" ? u64OfBig(offset) : i64OfBig(offset), from);
				} catch (e) {
					return readerError(err, e) ? 1 : 0;
				}
				u64Put(position, at);
				return 1;
			});
		},
	};
}

// Futures: a call into Rust's async API polls its future once as it is made, and again on a
// microtask each time Rust wakes it, never inside the wake.


/** A future in Rust that pended, until it finishes. */
class Pending<T> {
	f: number;
	/** The waker's token, whose wakes poll it again. */
	t = 0;
	polling = false;
	cancelled = false;
	/** What it rejects with once cancelled. */
	reason: unknown = undefined;
	resolve!: (value: T) => void;
	reject!: (error: unknown) => void;
	promise!: Call<T>;
	/** What `std` undoes as the call settles: its signals' listeners. */
	settled!: () => void;
	readonly poll: (f: number, waker: number) => [boolean, T];
	readonly free: string;

	constructor(f: number, poll: (f: number, waker: number) => [boolean, T], free: string) {
		this.f = f;
		this.poll = poll;
		this.free = free;
	}

	wake = () => {
		if (this.f !== 0 && !this.polling) this.step();
	};

	step(): void {
		this.polling = true;
		let done: boolean;
		let value: T;
		let m = 0;
		try {
			m = enter();
			const waker = alloc(3 * WORD, WORD);
			putWaker(waker, this.t);
			[done, value] = this.poll(this.f, waker);
		} catch (e) {
			// The promise settles whatever the cleanup throws.
			try {
				if (m !== 0) leave(m);
				this.polling = false;
				this.finish();
			} finally {
				this.reject(e);
			}
			return;
		}
		leave(m);
		this.polling = false;
		if (done) {
			this.finish();
			this.resolve(value);
		} else if (this.cancelled) {
			this.cancel();
		}
	}

	finish(): void {
		if (this.f === 0) return;
		const f = this.f;
		this.f = 0;
		this.settled();
		inst.calls.delete(this as Pending<unknown>);
		if (--inst.pendingCalls === 0) pends(false);
		inst.wakes.delete(this.t);
		if (!live()) return;
		const m = enter();
		try {
			s.d++;
			w[this.free](f);
			s.d--;
		} finally {
			leave(m);
		}
	}

	cancel(): void {
		this.finish();
		const reason = this.reason;
		this.reason = undefined;
		// A signal shared by calls awaited in turn rejects the later ones before they are awaited.
		this.promise.catch(() => {});
		this.reject(reason);
	}
}

/**
 * The `Call` of a future whose first poll gave `first`: its value if ready, or else the
 * handle of the future that pended, which `poll` polls with a waker and `free` frees.
 */
export function pending<T>(f: number, poll: (f: number, waker: number) => [boolean, T], free: string): Call<T> {
	const p = new Pending<T>(f, poll, free);
	const promise = new Promise<T>((resolve, reject) => {
		p.resolve = resolve;
		p.reject = reject;
	}) as Call<T>;
	p.promise = promise;
	p.settled = registerCall(promise, (reason) => {
		if (p.f === 0 || p.cancelled) return;
		p.cancelled = true;
		p.reason = reason;
		if (!p.polling) p.cancel();
	});
	if (++inst.pendingCalls === 1) pends(true);
	inst.calls.add(p as Pending<unknown>);
	p.t = fresh();
	inst.wakes.set(p.t, p.wake);
	p.step();
	return promise;
}

// The module, and the web APIs its std imports.

/**
 * What a loaded instance keeps besides the bindings each call's stack and memory access
 * read, replaced whole as one is loaded or unloaded, so none of it reaches the next.
 */
type Instance = {
	/** The C prefix of the library's names. */
	readonly prefix: string;
	/** The namespace of the glue's C names. */
	readonly space: string;
	/** What holds each borrow a call takes past it, as an error names it, by the C name `<prefix>_status_holder` gives. */
	readonly holders: Readonly<Record<string, string>>;
	/** The nursery, oldest at [next] once full. Each knows its slot, so disposing clears it. */
	readonly nursery: (Handle<any> | Lent | undefined)[];
	next: number;
	/** Each value Rust holds or a call lends, by token, and what Rust's drop of it calls. */
	readonly tokens: Map<number, unknown>;
	readonly drops: Map<number, () => void>;
	/** What each token Rust still holds runs once the instance is torn down, as `onTokenUnload` took it. */
	readonly frees: Map<number, () => void>;
	/** What each token's wake calls, and what dropping its last waker calls. */
	readonly wakes: Map<number, () => void>;
	/**
	 * How many bytes of Rust's buffers are lent and not yet freed, by their length: a `Vec`
	 * crosses with no spare capacity, but a `Bytes` may be a slice of a larger buffer it keeps
	 * whole, as Rust's own value does, which its length does not show.
	 */
	lentLength: number;
	/** Memory's size when no bytes were last lent. */
	unlentSize: number;
	/** The pending calls, which `unload` rejects, and their number, which keeps the Node event loop alive. */
	readonly calls: Set<Pending<unknown>>;
	pendingCalls: number;
	/** The line the module is writing to stdout and to stderr, and each one's decoder, which keeps a character a write splits for the next. */
	readonly text: { out: string; err: string };
	readonly streams: [TextDecoder | undefined, TextDecoder | undefined];
	/** The one timer the module's clock arms, for the earliest of kio's deadlines, if any, which `reset` clears. */
	deadline: ReturnType<typeof setTimeout> | undefined;
	/** Operations this instance provides to `@rust2/std` ref wrappers. */
	readonly refOps: RefOps;
};

/** A new instance's state, of the library of C prefix `prefix` and glue namespace `space`. */
function instance(prefix: string, space: string, holders: Readonly<Record<string, string>>): Instance {
	return {
		prefix,
		space,
		holders,
		nursery: new Array(NURSERY).fill(undefined),
		next: 0,
		tokens: new Map(),
		drops: new Map(),
		frees: new Map(),
		wakes: new Map(),
		lentLength: 0,
		unlentSize: 0,
		calls: new Set(),
		pendingCalls: 0,
		text: { out: "", err: "" },
		streams: [undefined, undefined],
		deadline: undefined,
		refOps: makeRefOps(gen),
	};
}

/** The loaded instance's state, or with none loaded, an empty one. */
let inst = instance("", "", {});

/** The library's target, by its index in the API's targets. */
let target = 0n;

/** Throw unless the library's target has `name`, which the targets of `mask` have. */
export function on(mask: bigint, name: string): void {
	if (((mask >> target) & 1n) === 0n) throw new Error(`${name}: the library's target lacks it`);
}

// #region web natives
// #endregion web natives

/** A glue contract as `load` reports it: `none` for a native build that reports none. */
function hex(contract: bigint | undefined): string {
	return contract === undefined ? "none" : `0x${BigInt.asUintN(64, contract).toString(16).padStart(16, "0")}`;
}

// #region web load
/** Write `chunk` of stdout or stderr, each line to `console.log` or `console.error`. */
function written(fd: number, chunk: string): void {
	const { text } = inst;
	const key = fd === 1 ? "out" : "err";
	let pending = text[key] + chunk;
	for (let at = pending.indexOf("\n"); at >= 0; at = pending.indexOf("\n")) {
		(fd === 1 ? console.log : console.error)(pending.slice(0, at));
		pending = pending.slice(at + 1);
	}
	text[key] = pending;
}

/** What the module's std imports, each the web API standing in for it. */
const wasi = {
	clock_time_get(id: number, _precision: bigint, out: number): number {
		// The realtime clock from `Date.now`'s origin, at `performance.now`'s precision; every
		// other clock is monotonic.
		if (typeof performance === "undefined") throw new Error("WASI clock requires performance in this global scope");
		const ms = id === 0 ? performance.timeOrigin + performance.now() : performance.now();
		const ns = BigInt(Math.floor(ms * 1e6));
		dv().setBigUint64(out, ns, true);
		return 0;
	},
	clock_res_get(_id: number, out: number): number {
		dv().setBigUint64(out, 1000n, true);
		return 0;
	},
	random_get(buf: number, len: number): number {
		if (typeof crypto === "undefined") throw new Error("WASI random requires crypto in this global scope");
		// `getRandomValues` fills at most 64 KiB at a time.
		for (let at = 0; at < len; at += 65536) {
			crypto.getRandomValues(mem().subarray(buf + at, buf + Math.min(len, at + 65536)));
		}
		return 0;
	},
	fd_write(fd: number, iovs: number, n: number, nwritten: number): number {
		// A web page has no stream but the console's.
		if (fd !== 1 && fd !== 2) return 8;
		const d = dv();
		let total = 0;
		for (let i = 0; i < n; i++) {
			const ptr = d.getUint32(iovs + 8 * i, true);
			const len = d.getUint32(iovs + 8 * i + 4, true);
			const stream = (inst.streams[fd - 1] ??= textDecoder());
			written(fd, stream.decode(mem().subarray(ptr, ptr + len), { stream: true }));
			total += len;
		}
		dv().setUint32(nwritten, total, true);
		return 0;
	},
	// A web page has no environment and no arguments.
	environ_sizes_get(count: number, size: number): number {
		const d = dv();
		d.setUint32(count, 0, true);
		d.setUint32(size, 0, true);
		return 0;
	},
	environ_get(): number {
		return 0;
	},
	args_sizes_get(count: number, size: number): number {
		return wasi.environ_sizes_get(count, size);
	},
	args_get(): number {
		return 0;
	},
	// One thread, with nothing to yield to.
	sched_yield(): number {
		return 0;
	},
	proc_exit(code: number): never {
		aborted ??= new Error(`the module exited with ${code}`);
		throw dead();
	},
};

/**
 * What `load` takes the module from: a compiled module, its bytes, a `Response` such as
 * `fetch` gives, or its URL, which a `file:` URL reads through Node's file system where the
 * runtime has one, as Node's `fetch` refuses that scheme, and any other fetches.
 */
export type Source = WebAssembly.Module | BufferSource | Response | PromiseLike<Response> | URL;

/** Node's file system, where the runtime has one: Node, Bun, and Deno, but no browser. */
type Files = { readFile(path: URL): Promise<Uint8Array<ArrayBuffer>> };

/**
 * The bytes or the response at `url`. Node's file system is found by
 * `process.getBuiltinModule`, a call no bundler follows, so a browser's bundle imports none.
 */
async function fetchUrl(url: URL): Promise<BufferSource | Response> {
	const node = (globalThis as { process?: { getBuiltinModule?(id: string): unknown } }).process;
	const files = url.protocol === "file:" ? (node?.getBuiltinModule?.("node:fs/promises") as Files | undefined) : undefined;
	if (files) return files.readFile(url);
	if (typeof fetch !== "function") throw new Error("URL loading requires fetch in this global scope");
	const response = await fetch(url);
	if (!response.ok) throw new TypeError(`could not fetch ${url}: HTTP ${response.status}`);
	return response;
}

/** What a binding's `load` passes: its C prefix and glue's namespace, its contract, glue contract, std ABI, and target, and its imports. */
export type Glue = {
	readonly prefix: string;
	readonly space: string;
	readonly file: string;
	readonly contract: bigint;
	readonly glue: bigint;
	readonly stdAbi: number;
	readonly targets: readonly number[];
	readonly imports: Record<string, (...args: never[]) => unknown>;
	/** The host modules `host.ts` holds, by name: those the export found the module reaching. */
	readonly host: Readonly<Record<string, Readonly<Record<string, (...args: never[]) => unknown>>>>;
	readonly holders: Readonly<Record<string, string>>;
};

/**
 * Compile and instantiate the module from `source`, checking it is the build `glue` was
 * generated with, before any call. It refuses an import with no web API standing in for it.
 */
export async function load(source: Source, glue: Glue): Promise<void> {
	if (loading || loaded) throw new Error(`${glue.file}: the module is loaded already`);
	// Taken before the first await, so a second load meanwhile is refused; given back on a
	// failure, so a load after one may succeed.
	loading = true;
	try {
		// Nothing awaits past `instantiate`, so no call runs between `install`'s first step
		// and its last: none reaches the instance before it is whole, and none of what one
		// left, such as a trap past its `s.d--` on the unloaded exports, survives into it.
		install(await instantiate(source, glue), glue);
	} catch (e) {
		// A refused instance's state, such as a `proc_exit` in its initializer, is not the next
		// one's; the refusal is what the caller hears, not what freeing its tokens threw.
		reset();
		throw e;
	} finally {
		loading = false;
	}
}

let loading = false;
let loaded = false;

/**
 * Tear down the loaded module, live or aborted, so `load` may instantiate it again: every
 * object, bytes, and waker it returned throws once used, and every pending call rejects,
 * with the abort's error if it aborted. Once it is torn down, each token Rust still held runs
 * what `onTokenUnload` took, and an `AggregateError` says which threw. It
 * throws while any call into the module or out of it into JavaScript runs, or a load does,
 * and does nothing when no module is loaded.
 */
export function unload(): void {
	if (loading) throw new Error("unload: the module is loading");
	if (frames.length !== 0 || outs !== 0) throw new Error("unload: a call into the module is running");
	if (!loaded) return;
	// A trap unwinds past the `s.d--` of the call it ended, which no call runs after it.
	live();
	const error = aborted === undefined ? new Error("the module was unloaded before the call finished") : dead();
	gen++;
	for (const p of inst.calls) {
		// Rejected, not freed: its future was the instance's.
		p.f = 0;
		p.settled();
		p.promise.catch(() => {});
		p.reject(error);
	}
	if (inst.pendingCalls !== 0) pends(false);
	const thrown = reset();
	if (thrown.length !== 0) throw new AggregateError(thrown, "unload: freeing what Rust held threw");
}

/**
 * Set every binding of an instance as no module is loaded: what `unload` and a refused load
 * leave. Then each token Rust still held runs what `onTokenUnload` took, each whatever another
 * throws: what they threw.
 */
function reset(): unknown[] {
	// Its deadlines were the instance's, and a live timer would keep Node's event loop alive.
	if (inst.deadline !== undefined) clearTimeout(inst.deadline);
	const { frees } = inst;
	loaded = false;
	w = unloadedExports;
	memory = undefined;
	view = new DataView(new ArrayBuffer(0));
	bytes = new Uint8Array(0);
	base = top = 0;
	big.length = held.length = lent.length = shares.length = frames.length = 0;
	s.d = 0;
	aborted = undefined;
	fn = NO_FNS;
	inst = instance("", "", {});
	relayed();
	// Last, so none sees the old instance, nor can one that throws leave a binding of it behind.
	const thrown: unknown[] = [];
	for (const free of frees.values()) {
		try {
			free();
		} catch (e) {
			thrown.push(e);
		}
	}
	return thrown;
}

/**
 * Make `exports`, checked to be the build `glue` was generated with, the loaded instance:
 * synchronous, so no call runs between its first step and its last.
 */
function install(exports: Exports, glue: Glue): void {
	reset();
	// What the initializer writes, through the web APIs standing in for its imports, goes
	// through these.
	memory = exports.memory as WebAssembly.Memory;
	inst = instance(glue.prefix, glue.space, glue.holders);
	// Before the module's initializer runs any Rust: every file of the binding, hashed, so a
	// module and TypeScript of different generations of one C header refuse each other.
	const built = exports[`${glue.space}_contract`]?.() as bigint | undefined;
	if (built !== BigInt.asIntN(64, glue.glue)) {
		throw new Error(
			`${glue.file} and the module are from different builds: the module's glue contract is ${hex(built)}, but this binding's is ${hex(glue.glue)}: rebuild one of them`,
		);
	}
	exports._initialize?.();
	const header = exports[`${glue.prefix}_contract`]() as bigint;
	const expected = BigInt.asIntN(64, glue.contract);
	if (header !== expected && ~header !== expected) {
		throw new Error(`${glue.file} and the module are from different builds`);
	}
	if (exports[`${glue.prefix}_std_abi`]() !== glue.stdAbi) {
		throw new Error(`${glue.file} and the module use different std ABIs`);
	}
	const targetIndex = exports[`${glue.prefix}_target`]() as number;
	if (!glue.targets.includes(targetIndex)) {
		throw new Error(`${glue.file}: the module was built for another target than wasm32-wasip1`);
	}
	target = BigInt(targetIndex);
	base = exports[`${glue.space}_alloc`](STACK, 16);
	const p = exports[`${glue.space}_fns`]();
	const d = dv();
	fn = Object.fromEntries(FNS.map((name, i) => [name, d.getUint32(p + 4 * i, true)])) as Fns;
	// A trap in the initializer throws out of it; what remains raised is of a call the
	// initializer's output made into the unloaded exports, which the instance never ran.
	s.d = 0;
	aborted = undefined;
	w = exports;
	loaded = true;
}

/** The exports of the module from `source`, instantiated but not initialized, refusing an import with no web API standing in for it. */
async function instantiate(source: Source, glue: Glue): Promise<Exports> {
	let module: WebAssembly.Module;
	if (typeof URL === "function" && source instanceof URL) source = await fetchUrl(source);
	if (source instanceof WebAssembly.Module) module = source;
	else if (source instanceof ArrayBuffer || ArrayBuffer.isView(source)) module = await WebAssembly.compile(source);
	// A promise of its own, as Deno's types take no other thenable.
	else module = await WebAssembly.compileStreaming(Promise.resolve(source as Response | PromiseLike<Response>));
	const rust = rust2(glue.imports as Record<string, (...args: number[]) => unknown>);
	for (const i of WebAssembly.Module.imports(module)) {
		// Its own, not what every object inherits, such as `toString`.
		const known =
			i.module === "wasi_snapshot_preview1"
				? Object.hasOwn(wasi, i.name)
				: i.module === "rust2"
					? Object.hasOwn(rust, i.name)
					: Object.hasOwn(glue.host, i.module) && Object.hasOwn(glue.host[i.module]!, i.name);
		if (!known) {
			throw new Error(`${glue.file}: the module imports ${i.module}.${i.name}, which no web API stands in for`);
		}
	}
	const { exports } = await WebAssembly.instantiate(module, {
		...(glue.host as WebAssembly.Imports),
		wasi_snapshot_preview1: wasi,
		rust2: rust as WebAssembly.ModuleImports,
	});
	return exports as Exports;
}
// #endregion web load
