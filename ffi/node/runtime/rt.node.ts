// Node's regions of rt.ts: each `// #region node <name>` stands in for rt.ts's region
// `// #region web <name>`, which rust2-ffi replaces as it writes Node's runtime. The rest
// of rt.ts, and so the generated TypeScript, is the web's: values lower into memory the
// addon lends, its scratch memory, as they lower into the module's, but at the native C
// ABI's layouts, whose pointers and `usize` are 64 bits. A pointer the TypeScript reads is
// Rust's, which only the addon's natives read through. Each native function of the C ABI
// holds its handles by their ids, throws the status it fails a check with, and converts its
// integers, so a call of numbers and handles alone is one call of it.

// #region node live
/**
 * Whether Rust may run: no call aborted. A call into the addon cannot trap, as a module's
 * can, since a panic there aborts the process, so `s.d` counts nothing here.
 */
function live(): boolean {
	return aborted === undefined;
}
// #endregion node live

// #region node memory
/** The scratch memory: one reservation, which never moves, so its views never detach. */
let view = new DataView(new ArrayBuffer(0));
let bytes: Uint8Array<ArrayBuffer> = new Uint8Array(0);

/** A view of the scratch memory. */
export function dv(): DataView {
	return view;
}

/** The scratch memory as bytes. */
export function mem(): Uint8Array<ArrayBuffer> {
	return bytes;
}

/** An address in Rust's memory: a `bigint`. */
export type Addr = bigint;
/** The null address. */
const NULL: Addr = 0n;
/** A pointer's size, and so a word's. */
const WORD = 8;

/** The scratch memory's address: its low and high 32 bits. */
let baseLo = 0;
let baseHi = 0;

/** The word at `p`, as a length. */
function lenGet(p: number): number {
	return view.getUint32(p, true) + view.getUint32(p + 4, true) * TWO32;
}

/** Write the word `n`, a length or a token, at `p`. */
function lenPut(p: number, n: number): void {
	view.setUint32(p, n % TWO32, true);
	view.setUint32(p + 4, Math.floor(n / TWO32), true);
}

/** The address at `p`. */
function addrGet(p: number): Addr {
	return view.getBigUint64(p, true);
}

/** Write the address `a` at `p`. */
function addrPut(p: number, a: Addr): void {
	view.setBigUint64(p, a, true);
}

/** Write at `p` the address of `at`, a place the stack took. */
function placePut(p: number, at: number): void {
	const lo = baseLo + at;
	view.setUint32(p, lo % TWO32, true);
	view.setUint32(p + 4, baseHi + Math.floor(lo / TWO32), true);
}

/**
 * A copy of the `len` bytes at `ptr`. Up to [LEND], through the scratch memory, as a native
 * call taking only numbers costs half one reading a typed array's place; past it, straight
 * into the copy, so the scratch memory, which stays committed, grows no larger than that.
 */
function lentCopy(ptr: Addr, len: number): Uint8Array<ArrayBuffer> {
	if (len > LEND) {
		const out = new Uint8Array(len);
		w.$into(out, ptr);
		return out;
	}
	const m = top;
	try {
		const at = alloc(len, 1);
		if (len > 0) w.$copy(at, ptr, len);
		return bytes.slice(at, at + len);
	} finally {
		top = m;
	}
}

/** What `read` makes of a view of the `len` bytes at `ptr`, which it holds only while it runs: copied as [lentCopy] copies them. */
function lentRead<T>(ptr: Addr, len: number, read: (view: Uint8Array) => T): T {
	if (len > LEND) {
		const out = new Uint8Array(len);
		w.$into(out, ptr);
		return read(out);
	}
	const m = top;
	try {
		const at = alloc(len, 1);
		if (len > 0) w.$copy(at, ptr, len);
		return read(bytes.subarray(at, at + len));
	} finally {
		top = m;
	}
}

/** The byte at `ptr + i`. */
function lentByte(ptr: Addr, i: number): number {
	return w.$byte(ptr, i);
}

/** Write `data` at `ptr`. */
function lentWrite(ptr: Addr, data: Uint8Array): void {
	w.$write(ptr, data);
}
// #endregion node memory

// #region node stack
/**
 * The first offset the stack takes: the words below hold how many tokens JavaScript holds,
 * which the addon reads, and keep any place's address apart from null.
 */
const BOTTOM = 16;
let top = BOTTOM;
/** How far the scratch memory is committed, which the addon extends. */
let committed = 0;
// #endregion node stack

// #region node alloc
/** `size` bytes aligned to `align`, a power of two, until the running call returns. */
export function alloc(size: number, align: number): number {
	// Not by bits, which are 32: the scratch memory is as large as wasm32's.
	const at = Math.ceil(top / align) * align;
	const end = at + size;
	if (end > committed) committed = w.$commit(end);
	top = end;
	return at;
}
// #endregion node alloc

// #region node handles
/**
 * What each object type's handles do: its name, its free's index among the addon's, and its
 * drop, if Rust checks it.
 */
export type Kind = {
	readonly name: string;
	readonly free: number;
	readonly drop?: string;
};

/** The id of a closed handle, which each native function refuses as closed. */
const CLOSED = -1;

/** The handles the garbage collector closes, of each that left the nursery undisposed. */
const collected = new FinalizationRegistry<[number, number]>(([i, free]) => {
	w.$close(i, free, true);
});

/**
 * A handle to a Rust object, by its id in the addon's table, which counts the calls holding
 * it: its slot's index and generation, so an id read before the handle closed is refused,
 * never another object's. An owned one of a value Rust checks is Rust's to account: disposing it drops
 * the value as Rust's own drop does, failing while a call borrows it, so a call after it
 * throws. Any other throws if disposed while a call holds it. Either is freed once closed
 * and no call holds it, by the addon, or once the garbage collector finds it unreachable,
 * if it was never disposed. A lent one's free forgets its id alone.
 */
export class Handle<T extends string = string> {
	/** The id each call passes, which the addon holds for the call: [CLOSED] once closed. */
	p: number;
	/** Its id, which outlives its close until the last call holding it returns. */
	readonly i: number;
	readonly k: Kind;
	readonly owned: boolean;
	/** Its slot in the nursery, or whether it registered once it left. */
	n: number;

	constructor(p: number, k: Kind, owned: boolean) {
		this.p = p;
		this.i = p;
		this.k = k;
		this.owned = owned;
		this.n = nurse(this);
	}

	/** Leave the nursery, registering unless closed. */
	evict(): void {
		if (this.p === CLOSED) {
			this.n = UNREGISTERED;
			return;
		}
		collected.register(this, [this.i, this.owned ? this.k.free : 0], this);
		this.n = REGISTERED;
	}

	/** Release the hold [putHandle] took for a call. */
	release(): void {
		w.$release(this.i);
	}

	/** Close it as `Handle` says; again, it does nothing. */
	[Symbol.dispose](): void {
		const p = this.p;
		if (p === CLOSED) return;
		// Closed before its drop and its free, either of which may call JavaScript that
		// disposes it again or calls it.
		this.p = CLOSED;
		// Dropped, so a call that still holds it fails Rust's check, and none can hold it
		// again: it is freed with its last hold. A drop Rust refuses leaves it open.
		const checked = this.owned && this.k.drop !== undefined;
		if (checked) {
			try {
				w[this.k.drop!](p);
			} catch (e) {
				this.p = p;
				// The drop may have run JavaScript that evicted it from the nursery meanwhile,
				// as closed, so unregistered: register it now it is open again.
				if (this.n === UNREGISTERED) this.evict();
				throw e;
			}
		}
		if (!w.$close(p, this.owned ? this.k.free : 0, checked)) {
			this.p = p;
			throw new Error(`${this.k.name}: a handle is already borrowed`);
		}
		if (this.n >= 0) inst.nursery[this.n] = undefined;
		else if (this.n === REGISTERED) collected.unregister(this);
		this.n = UNREGISTERED;
	}
}

/**
 * `handle`'s id, for a call that reads it once nothing left to lower can run JavaScript, so
 * it is still open when the addon holds it and no value the call gives is given in vain: a
 * closed one throws.
 */
export function open(handle: Handle<any>): number {
	const p = handle.p;
	if (p === CLOSED) throw new Error(`${handle.k.name} is closed`);
	return p;
}

/** [open] of a handle, or 0 for none. */
export function openOr(handle: Handle<any> | undefined): number {
	return handle === undefined ? 0 : open(handle);
}
// #endregion node handles

// #region node lends
/** Whether bytes of `len` a call returned are lent: past [LEND], as the addon tells V8 what they hold. */
function lends(len: number): boolean {
	return len > LEND;
}

/** A copy of the bytes from `from` up to `to` of the `len` at `ptr`, as `Uint8Array`'s `slice`: of those alone. */
function lentSlice(ptr: Addr, len: number, from?: number, to?: number): Uint8Array<ArrayBuffer> {
	// `slice`'s relative index: from the end where negative, clamped to the bytes.
	const at = (index: number | undefined, unset: number): number => {
		if (index === undefined) return unset;
		const i = Math.trunc(index) || 0;
		return i < 0 ? Math.max(len + i, 0) : Math.min(i, len);
	};
	const start = at(from, 0);
	return lentCopy(ptr + BigInt(start), Math.max(at(to, len) - start, 0));
}

/** Copy the bytes from `from` of those at `ptr` into all of `into`, straight from Rust's buffer. */
function lentCopyInto(ptr: Addr, from: number, into: Uint8Array): void {
	if (into.length > 0) w.$into(into, ptr + BigInt(from));
}

/** Report each lend and release to V8. */
function external(delta: number): void {
	w.$external(delta);
}
// #endregion node lends

// #region node refs
/** Offset of `epoch_and_kind` in `std_ref`: 24 on 64-bit Node (32 bytes). */
const REF_EPOCH = 24;
/** Size of `std_ref` in bytes. */
const REF_SIZE = 32;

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
	dv().setBigUint64(p + REF_EPOCH, r.epoch, true);
}

/** Write a call-scoped null-lender `std_ref` for an owned handle at `p` (zero allocation). */
function putOwnedHandleRef(p: number, h: Handle<any>, mut: boolean): void {
	putHandle(p, h);
	lenPut(p + WORD, 0);
	addrPut(p + 2 * WORD, NULL);
	dv().setBigUint64(p + REF_EPOCH, mut ? 1n : 0n, true);
}

/** Validate `arg` (`std_bytes_ref`) through `{prefix}_ref_bytes` and write the copied `Buf` at `rp`. */
function callRefBytes(rp: number, arg: number): void {
	w[`${inst.prefix}_ref_bytes`](rp, arg);
}
// #endregion node refs

// #region node hooks
/** Tell the addon how many tokens JavaScript holds, once that changes, as a call it makes reads. */
function relayed(): void {
	if (loaded) view.setUint32(0, inst.tokens.size, true);
}

/** Keep the event loop alive while a call into Rust pends, which another thread may wake. */
function pends(pending: boolean): void {
	w.$pends(pending);
}
// #endregion node hooks

// #region node host
// The addon imports no host module and passes no JavaScript object, so it needs none of
// the web's helpers for them.
// #endregion node host

// #region node token
/** How many tokens a block holds, as the addon's `TOKENS` hands them. */
const TOKENS = 2 ** 20;
/** The last token of the block the addon handed this environment last. */
let blockEnd = 0;

/**
 * A new token: the next of this environment's block, or the first of a new block the addon
 * hands it, so each token names the environment whose JavaScript Rust calls through it.
 */
function fresh(): number {
	if (token !== blockEnd) return ++token;
	token = w.$tokens() as number;
	blockEnd = token + TOKENS - 1;
	return token;
}
// #endregion node token

// #region node natives
/** The word at `p`: a list's length, at `p + 8` of the list. */
export function lenAt(p: number): number {
	return lenGet(p);
}

/** A copy on the stack of the `n` bytes the pointer at `p` points to, aligned to `align`. */
export function mirror(p: number, n: number, align: number): number {
	const at = alloc(Math.max(n, 1), align);
	if (n > 0) w.$copy(at, addrGet(p), n);
	return at;
}

/** An array the generated code reads a list's block into: a typed array, which `$into` takes, never a `DataView`. */
type Block =
	| Uint8Array
	| Int8Array
	| Uint16Array
	| Int16Array
	| Uint32Array
	| Int32Array
	| BigUint64Array
	| BigInt64Array
	| Float32Array
	| Float64Array;

/** Copy into `out` the bytes the pointer at `p` points to, as many as it holds. */
export function readInto(p: number, out: Block): void {
	if (out.byteLength > 0) w.$into(out, addrGet(p));
}

/** Write at `p` the list of `n` elements at `at`, a place the stack took, or `None` at 0. */
export function putList(p: number, at: number, n: number): void {
	if (at === 0) addrPut(p, NULL);
	else placePut(p, at);
	lenPut(p + WORD, n);
	lenPut(p + 2 * WORD, 0);
}

/**
 * The id of the handle at `p`, which the addon's table holds until it is freed, or until its
 * environment's teardown frees it with `free`, its free's index among the addon's, 0 for a
 * lent one.
 */
export function handleAt(p: number, free: number): number {
	return w.$handle(p, free);
}

/**
 * `v`, checked, its limbs copied: a call that gives a value lowers each `u64` so, as the
 * addon's conversion after the give then cannot throw, nor a getter change what it reads.
 */
export function u64Plain(v: u64): u64 {
	return typeof v === "number" && Number.isSafeInteger(v) && v >= 0 ? v : u64Of(...u64Halves(v));
}

/** [u64Plain] of an `i64`. */
export function i64Plain(v: i64): i64 {
	return typeof v === "number" && Number.isSafeInteger(v) ? v : i64Of(...i64Halves(v));
}

/** Write at `p` the handle `h`, or null for none, held until the running call returns: a closed one throws. */
export function putHandle(p: number, h: Handle<any> | undefined): void {
	if (h === undefined) return addrPut(p, NULL);
	if (!w.$put(p, h.p)) throw new Error(`${h.k.name} is closed`);
	held.push(h);
}
// #endregion node natives

// #region node load
import { i64Big, u64Big } from "@rust2/std";

/** The Node protocol of rust2-std's natives this runtime calls, as `PROTOCOL` of rust2-std's `node.rs`. */
const PROTOCOL = 1;

/** What a binding's `load` passes: its C prefix and the glue's namespace, its contract, its glue contract, its std ABI, the targets it serves, and its imports. */
export type Glue = {
	readonly prefix: string;
	readonly space: string;
	readonly file: string;
	readonly contract: bigint;
	readonly glue: bigint;
	readonly stdAbi: number;
	readonly targets: readonly number[];
	readonly imports: Record<string, (...args: never[]) => unknown>;
};

/** What `load` needs of Node's modules, which Node, Bun, and Deno each have. */
type Process = {
	getBuiltinModule(id: "node:module"): { createRequire(from: string | URL): (id: string) => unknown };
	getBuiltinModule(id: "node:url"): { fileURLToPath(url: URL): string };
	getBuiltinModule(id: "node:path"): { resolve(path: string): string };
};

/**
 * Load the addon at `path`, a URL or a path from the working directory, checking it is the
 * build `glue` was generated with, for a target it serves, before any call. Each environment,
 * such as a worker's, loads its own: a second copy of the binding in one throws.
 */
export async function load(path: string | URL, glue: Glue): Promise<void> {
	if (loading || loaded) throw new Error(`${glue.file}: the addon is loaded already`);
	loading = true;
	try {
		instantiate(path, glue);
		loaded = true;
		view.setUint32(0, inst.tokens.size, true);
	} finally {
		loading = false;
	}
}

let loading = false;
let loaded = false;

function instantiate(path: string | URL, glue: Glue): void {
	const process = (globalThis as unknown as { process: Process }).process;
	// A relative path from the working directory, as a caller means it, not from this module,
	// as `require` reads one.
	const file =
		path instanceof URL ? process.getBuiltinModule("node:url").fileURLToPath(path) : process.getBuiltinModule("node:path").resolve(path);
	const exports = process.getBuiltinModule("node:module").createRequire(import.meta.url)(file) as Exports;
	// Every file of the binding, hashed, so an addon and TypeScript of different generations of
	// one C header refuse each other before `$init`.
	const own = exports[`${glue.space}_contract`]?.() as bigint | undefined;
	if (own !== BigInt.asIntN(64, glue.glue)) {
		throw new Error(
			`${glue.file} and the addon are from different builds: the addon's glue contract is ${hex(own)}, but this binding's is ${hex(glue.glue)}: rebuild one of them`,
		);
	}
	// What the natives of the rust2-std the addon links take and give, which a rust2-std
	// of the same std ABI may change only with it.
	const protocol = exports.$protocol?.() as number | undefined;
	if (protocol !== PROTOCOL) {
		throw new Error(
			`${glue.file}: the addon links a rust2-std whose Node protocol is ${protocol ?? "none"}, but this binding's is ${PROTOCOL}: rebuild the addon with the rust2-std this binding was generated with`,
		);
	}
	const header = exports[`${glue.prefix}_contract`]() as bigint;
	const expected = BigInt.asIntN(64, glue.contract);
	if (header !== expected && ~header !== expected) {
		throw new Error(`${glue.file} and the addon are from different builds`);
	}
	if (exports[`${glue.prefix}_std_abi`]() !== glue.stdAbi) {
		throw new Error(`${glue.file} and the addon use different std ABIs`);
	}
	const built = exports[`${glue.prefix}_target`]() as number;
	if (!glue.targets.includes(built)) {
		throw new Error(`${glue.file}: the addon was built for a target the binding does not serve`);
	}
	const imports = {
		...rust2(glue.imports as Record<string, (...args: number[]) => unknown>),
		// The event loop's run of what Rust's other threads queued, which the addon calls
		// around it to learn whether the environment is torn down.
		rust2_idle(_entering: number) {},
		// What the addon makes of a 64-bit integer that is no safe one, or throws for.
		rust2_u64: u64Big,
		rust2_i64: i64Big,
	};
	const memory = exports.$init(imports) as ArrayBuffer;
	const base = exports.$base() as bigint;
	baseLo = Number(base & 0xffffffffn);
	baseHi = Number(base >> 32n);
	view = new DataView(memory);
	bytes = new Uint8Array(memory);
	inst = instance(glue.prefix, glue.space, {});
	target = BigInt(built);
	w = exports;
	committed = 0;
	top = BOTTOM;
	const p = alloc(7 * WORD, WORD);
	exports.$fns(p);
	fn = Object.fromEntries(FNS.map((name, i) => [name, addrGet(p + WORD * i)])) as Fns;
	top = BOTTOM;
}
// #endregion node load
