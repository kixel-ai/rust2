// The api fixture's React Native test: tests/api.ts's script and cases through the React
// Native binding, which tests/fixtures.rs bundles with a copy of api.ts importing it. It
// runs on Hermes, in tests/rn_host.cpp off a device, whose `process` and `print` stand in
// for Node's, and exits as api.ts's `main` does: with an argument, the case of that name.

import * as api from "./react-native/index.ts";
import * as check from "./api.ts";
import * as Badge from "./react-native/Badge.ts";
import * as Badged from "./react-native/Badged.ts";
import * as Badging from "./react-native/Badging.ts";
import * as Barrier from "./react-native/Barrier.ts";
import * as Channel from "./react-native/Channel.ts";
import * as Epilogue from "./react-native/Epilogue.ts";
import * as Local from "./react-native/Local.ts";
import type { Log } from "./react-native/Log.ts";
import * as Logger from "./react-native/Logger.ts";
import * as rt from "./react-native/rt.ts";
import * as std from "@rust2/std";
import * as Spawned from "./react-native/Spawned.ts";
import * as Tally from "./react-native/Tally.ts";
import { TurboModuleRegistry } from "react-native";

declare const process: { argv: string[]; exit(code: number): never; stderr: { write(text: string): boolean } };

/**
 * A call into JavaScript another thread makes while the JavaScript thread waits in a call
 * into Rust runs as that call serves it, and ends before the call returns, even while it
 * waits in a call into Rust of its own: two threads' JavaScript never interleaves. The
 * spawned thread's task runs during one of the JavaScript thread's short calls, then makes a
 * long one of its own.
 */
function interleaved(): void {
	let inside = false;
	let done = false;
	const spawned = Spawned.new(() => {
		inside = true;
		api.filter(new Uint8Array(1000), () => true);
		inside = false;
		done = true;
		return 0;
	});
	while (!done) {
		api.filter(new Uint8Array(10), () => true);
		if (inside) throw new Error("a call into Rust returned while another thread's JavaScript was in one");
	}
	Spawned.join(spawned);
}

/**
 * A call made while Rust holds an implementation runs on a worker acting as the JavaScript
 * thread, which meanwhile acts as another but in a call into JavaScript the worker waits on.
 * The close the call's drop waits on reuses the tally the call borrows, as Rust's own drop
 * would on its thread; a call into JavaScript another thread makes meanwhile is refused it,
 * rather than racing the call.
 */
function reentered(): void {
	const tally = Tally.new$();
	const barrier = Barrier.new$();
	let bumped = 0;
	let overlapped = "";
	let spawned: Spawned.Spawned | undefined;
	const closing: Log = {
		log: () => true,
		close(): void {
			bumped = Tally.bump(tally);
			spawned = Spawned.new(() => {
				try {
					Tally.bump(tally);
				} catch (e) {
					overlapped = (e as Error).message;
				}
				Barrier.open(barrier);
				return 0;
			});
		},
	};
	const held = Tally.holdDropping(tally, closing, barrier);
	Spawned.join(spawned!);
	if (bumped !== 1 || held !== 1) throw new Error(`a close the call waits on bumped ${bumped}, and the call saw ${held}`);
	if (overlapped !== "Tally.bump: a handle is borrowed on another thread") {
		throw new Error(`another thread's use of what the call borrows: ${overlapped || "passed"}`);
	}
	if (Tally.bump(tally) !== 2) throw new Error("the tally is not free once the call returns");
	tally[Symbol.dispose]();
	barrier[Symbol.dispose]();
}

/**
 * A record's or enum's `Default` holding a value that is not `Send` makes it on a home, as a
 * function returning one does, never on the worker that runs calls while Rust holds an
 * implementation, so its calls still run there once Rust drops it. A call taking a record,
 * enum, or list holding such a value runs on its home, as one taking the value itself does.
 */
function badged(): void {
	const ok = (held: boolean, what: string) => {
		if (!held) throw new Error(what);
	};
	const holding = Logger.new$({ log: () => true });
	const made = Badged.default$();
	const badging = Badging.default$();
	holding[Symbol.dispose]();
	ok(Badge.onOwnThread(made.badge), "a record's Default holding a value that is not Send makes it on a home");
	ok(badging.tag === "Badge", "an enum's Default makes the variant holding a badge");
	ok(Badged.onOwnThread(made), "a call on a record holding a value that is not Send runs on its home");
	ok(Badging.onOwnThread(badging), "a call on an enum holding a value that is not Send runs on its home");
	const its = Badging.badge(badging);
	ok(its !== undefined && Badge.onOwnThread(its), "a call on an enum's Default runs on its home");
	its?.[Symbol.dispose]();
	ok(api.badgesOnOwnThread([made, made]), "a call taking a list of records holding a value that is not Send runs on its home");
	ok(Badged.eq(made, { badge: made.badge }), "a record's PartialEq holding a value that is not Send runs on its home");
	if (badging.tag === "Badge") {
		ok(Badge.onOwnThread(badging._0), "an enum's Default holding a value that is not Send makes it on a home");
		badging._0[Symbol.dispose]();
	}
	made.badge[Symbol.dispose]();
}

/**
 * A value that is not `Send`, lent to a closure, is made on the home the call taking the
 * closure runs on: the closure's calls into Rust run there, as a Rust callback's would on
 * its caller's thread, and a value it makes from the lent one and keeps stays usable, and
 * drops, there once the call returns. The lent value itself is refused past its call.
 */
async function lent(): Promise<void> {
	const bumped = api.withLocal((local) => Local.bump(local) * 10 + Local.bump(local));
	if (bumped !== 12) throw new Error(`a lent local counted ${bumped}`);
	let kept: Local.Local | undefined;
	let saved: Local.Local | undefined;
	const counted = api.withLocal((local) => {
		kept = local;
		saved = Local.share(local);
		return Local.bump(local);
	});
	if (counted !== 1 || Local.bump(saved!) !== 2 || !Local.onOwnThread(saved!)) {
		throw new Error("a local a callback kept could not be used once its call returned");
	}
	let ended = "";
	try {
		Local.bump(kept!);
	} catch (e) {
		ended = (e as Error).message;
	}
	if (ended !== "Local is closed") throw new Error(`a lent local kept past its callback: ${ended}`);
	const before = api.localsDropped();
	saved![Symbol.dispose]();
	if (api.localsDropped() !== before + 1) throw new Error("a local a callback kept did not drop on its home");
	// A record holding a value that is not Send, made in an empty `&mut` place, is made on a
	// home too, as one made from none is.
	const slot: std.Place<Badged.Badged | undefined> = { v: undefined };
	if (!api.badgedFill(slot) || !Badged.onOwnThread(slot.v!)) throw new Error("a record made in an empty place is off its home");
	slot.v!.badge[Symbol.dispose]();
	// A future lending a value that is not Send after a yield polls on the home it was made on,
	// so what its callback keeps stays there too.
	let later: Local.Local | undefined;
	const laterCounted = await api.withLocalLater((local) => {
		later = Local.share(local);
		return Local.bump(local);
	});
	if (laterCounted !== 1 || Local.bump(later!) !== 2 || !Local.onOwnThread(later!)) {
		throw new Error("a local a future's callback kept could not be used once it finished");
	}
	later![Symbol.dispose]();
}

/**
 * A call into Rust made by a callback a home waits on runs on a worker, not on the home, which
 * stays free to run what other threads ask of its values meanwhile: here a logger's thread
 * the call joins, bumping the local the home holds.
 */
function joined(): void {
	const local = Local.new$();
	const logger = Logger.new$({ log: () => Local.bump(local) > 0 });
	const wrote = Local.visit(local, () => (Logger.writeFromThread(logger, "line") ? 1 : 0));
	if (wrote !== 1 || Local.bump(local) !== 2) throw new Error("a logger's thread could not reach the waiting home");
	logger[Symbol.dispose]();
	local[Symbol.dispose]();
}

/**
 * A future that is not `Send`, cancelled by a callback another thread waits on, is dropped
 * before the cancel returns, as on the JavaScript thread, so what it borrowed is free at once.
 */
function uncancelled(): void {
	const tally = Tally.new$();
	let bumped = 0;
	const spawned = Spawned.new(() => {
		for (let i = 0; i < 100; i++) {
			const later = Tally.bumpLater(tally);
			later.catch(() => {});
			later.cancel();
			bumped = Tally.bump(tally);
		}
		return 0;
	});
	Spawned.join(spawned);
	if (bumped !== 100) throw new Error(`a tally bumped after its futures were cancelled counted ${bumped}`);
	tally[Symbol.dispose]();
}

/**
 * Calls into Rust still pending as the runtime goes, whose polls were posted and never run,
 * touch nothing of it once the host drops those posts after it is gone, as React Native's
 * `CallInvoker` may: one never polled, and one woken after its first poll.
 */
async function abandoned(): Promise<void> {
	const woken = Channel.new();
	const fresh = Channel.new();
	const first = Channel.recv(woken);
	await new Promise<void>((resolve) => setTimeout(resolve, 0));
	Channel.send(woken, Uint8Array.of(1));
	const never = Channel.recv(fresh);
	(globalThis as { kept?: unknown }).kept = [woken, fresh, first, never];
	process.exit(0);
}

/**
 * The runtime's natives refuse a value that is not theirs with a TypeError, rather than read
 * it as their own: a handle's dispose, a waker's, and Rust's bytes' free, whatever `this` or
 * argument JavaScript passes.
 */
async function foreign(): Promise<void> {
	const channel = Channel.new();
	Channel.send(channel, new Uint8Array(4097));
	// Past 4 KiB, Rust's own buffer, lent.
	const lent = await Channel.recv(channel);
	const dispose = rt.Handle.prototype[Symbol.dispose];
	const cases: [string, () => unknown][] = [
		["an object disposed as a handle", () => Reflect.apply(dispose, {}, [])],
		["a handle's prototype disposed", () => Reflect.apply(dispose, Object.create(rt.Handle.prototype), [])],
		["bytes disposed as a handle", () => Reflect.apply(dispose, lent, [])],
		["a number disposed", () => rt.n.$dispose(1)],
		["a handle woken as a waker", () => rt.n.$wake(channel)],
		["a handle dropped as a waker", () => rt.n.$wakerDrop(channel)],
		["a handle freed as bytes", () => rt.n.$bytesFree(channel)],
		["nothing freed as bytes", () => rt.n.$bytesFree()],
	];
	for (const [what, f] of cases) {
		try {
			f();
		} catch (e) {
			if (e instanceof TypeError) continue;
			throw e;
		}
		throw new Error(`${what} passed`);
	}
	if (lent.at(4096) !== 0) throw new Error("bytes refused as a handle were touched");
	lent[Symbol.dispose]();
	channel[Symbol.dispose]();
}

/**
 * Bytes' `slice` reads Rust's buffer through nothing a caller can replace, so no caller's
 * code sees a view of it or frees it under the read, and bounds it as `Uint8Array`'s
 * `slice` would.
 */
async function sliced(): Promise<void> {
	const channel = Channel.new();
	const sent = new Uint8Array(4097).map((_, i) => i);
	const recv = async (length: number) => {
		Channel.send(channel, sent.subarray(0, length));
		return Channel.recv(channel);
	};
	// Past 4 KiB, Rust's own buffer, lent; up to it, a copy.
	const lent = await recv(4097);
	const copied = await recv(4096);
	const typed = Object.getPrototypeOf(Uint8Array.prototype);
	const slice = typed.slice;
	const set = typed.set;
	const reached = function (this: Uint8Array): never {
		throw new Error(`a replaced method reached a view of ${this.length} bytes`);
	};
	typed.slice = reached;
	typed.set = reached;
	try {
		const bounds = [undefined, 0, 1, 4095, 4096, 4097, 4098, -1, -4096, -4097, -4098, 2.7, -2.7, NaN, Infinity, -Infinity];
		for (const [bytes, length] of [[lent, 4097], [copied, 4096]] as const) {
			for (const start of bounds) {
				for (const end of bounds) {
					const got = bytes.slice(start, end);
					const want = Reflect.apply(slice, sent.subarray(0, length), [start, end]) as Uint8Array;
					if (got.length !== want.length || got.some((b, i) => b !== want[i])) {
						throw new Error(`${length} bytes' slice(${start}, ${end}) read [${got}], not [${want}]`);
					}
				}
			}
		}
	} finally {
		typed.slice = slice;
		typed.set = set;
	}
	lent[Symbol.dispose]();
	copied[Symbol.dispose]();

	// Each step a slice could take that a caller can replace disposes the bytes when reached:
	// the slice then fails as closed, never reading what was freed under it.
	const length = Object.getOwnPropertyDescriptor(typed, "length")!;
	const hooks: [string, (dispose: () => void) => () => void][] = [
		...(["max", "min", "trunc"] as const).map((key): [string, (dispose: () => void) => () => void] => [
			`Math.${key}`,
			(dispose) => {
				const original = Math[key];
				Math[key] = (...args: number[]) => (dispose(), original(...args));
				return () => void (Math[key] = original);
			},
		]),
		[
			"a typed array's length",
			(dispose) => {
				Object.defineProperty(typed, "length", {
					configurable: true,
					get(this: Uint8Array) {
						dispose();
						return Reflect.apply(length.get!, this, []);
					},
				});
				return () => Object.defineProperty(typed, "length", length);
			},
		],
	];
	for (const [what, hook] of hooks) {
		for (const [start, end] of [[0, 80], [-80, undefined]]) {
			const bytes = await recv(4097);
			let disposed = false;
			const restore = hook(() => {
				if (!disposed) bytes[Symbol.dispose]();
				disposed = true;
			});
			try {
				bytes.slice(start, end);
				if (disposed) throw new Error(`${what} disposed bytes that slice(${start}, ${end}) then read`);
			} catch (e) {
				if (!disposed || !(e instanceof Error) || e.message !== "Bytes is closed") throw e;
			} finally {
				restore();
			}
		}
	}
	channel[Symbol.dispose]();
}

/**
 * A reader's read crosses as the bytes it wrote into its chunk, whatever the chunk's
 * properties claim once it returns: a `buffer` redefined to other bytes is never read.
 */
function faked(): void {
	const data = Uint8Array.of(1, 2, 3, 4, 5, 6, 7, 8);
	let at = 0;
	const reader: std.Reader = {
		read(chunk: Uint8Array): number {
			const n = Math.min(chunk.length, data.length - at);
			chunk.set(data.subarray(at, at + n));
			at += n;
			Object.defineProperty(chunk, "buffer", { value: new Uint8Array(chunk.length).fill(0xee).buffer });
			return n;
		},
		seek(offset: std.u64 | std.i64, from: std.SeekFrom): std.u64 {
			const by = from === "Start" ? std.u64ToBig(offset as std.u64) : std.i64ToBig(offset as std.i64);
			at = Number((from === "Start" ? 0n : from === "Current" ? BigInt(at) : BigInt(data.length)) + by);
			return std.u64FromBig(BigInt(at));
		},
	};
	const r = api.tail(reader, 8);
	if (!r.ok) throw new Error(`tail failed: ${r.error}`);
	const read = Array.from(r.value[0]).join(" ");
	if (read !== "1 2 3 4 5 6 7 8") throw new Error(`a faked buffer read ${read}`);
}

/**
 * A typed array a call takes is Rust's own while it runs: a closure the call runs writes
 * the caller's array, never what Rust reads, as Rust holds it as a slice no one writes.
 */
function written(): void {
	const payload = Uint8Array.of(1, 2, 3);
	const seen = api.visitChunks(payload, 1, (chunk) => {
		payload[2] = 9;
		return chunk?.[0] ?? 0;
	});
	if (Array.from(seen).join(" ") !== "1 2 3 0") throw new Error(`a write during the call reached Rust: ${seen.join(" ")}`);
}

/**
 * A closure Rust keeps and a promise Rust polls later are checked as the call converts them:
 * one that is not callable, or a thenable whose `then` is not, throws a TypeError there,
 * rather than abort once Rust calls or polls it.
 */
function refused(): void {
	const cases: [string, () => unknown][] = [
		["an object kept as a closure", () => api.hook({} as unknown as () => void)],
		["a thenable whose then is no function", () => api.after({ then: 1 } as unknown as Promise<unknown>, 1)],
	];
	for (const [what, f] of cases) {
		let made: unknown;
		try {
			made = f();
		} catch (e) {
			if (e instanceof TypeError) continue;
			throw e;
		}
		// Thrown as the call converts it, not rejected later.
		if (made instanceof Promise) made.catch(() => {});
		throw new Error(`${what} passed`);
	}
}

/**
 * Bytes lent from Rust's buffer are made with no JavaScript a caller replaced: a global
 * `Uint8Array` or an `ArrayBuffer` `byteLength` getter never sees Rust's buffer, so nothing
 * keeps a view of it past its free.
 */
async function replaced(): Promise<void> {
	const channel = Channel.new();
	Channel.send(channel, new Uint8Array(4097));
	const seen: unknown[] = [];
	const g = globalThis as { Uint8Array: Uint8ArrayConstructor };
	const was = g.Uint8Array;
	const length = Object.getOwnPropertyDescriptor(ArrayBuffer.prototype, "byteLength")!;
	g.Uint8Array = new Proxy(was, {
		construct(target, args) {
			seen.push(args[0]);
			return Reflect.construct(target, args);
		},
	});
	Object.defineProperty(ArrayBuffer.prototype, "byteLength", {
		configurable: true,
		get(this: ArrayBuffer) {
			seen.push(this);
			return length.get!.call(this);
		},
	});
	let lent: std.Bytes;
	try {
		// Past 4 KiB, Rust's own buffer, lent.
		lent = await Channel.recv(channel);
	} finally {
		g.Uint8Array = was;
		Object.defineProperty(ArrayBuffer.prototype, "byteLength", length);
	}
	if (seen.length !== 0) throw new Error(`a replaced global saw ${seen.length} values as Rust's bytes were made`);
	if (lent.length !== 4097 || lent.at(4096) !== 0) throw new Error(`lent bytes read ${lent.length}`);
	lent[Symbol.dispose]();
	channel[Symbol.dispose]();
}

/**
 * A call given back to Rust as a future is cancelled as Rust drops it, as the web's is: a
 * receive whose wait timed out takes nothing sent after it.
 */
async function cancelled(): Promise<void> {
	const channel = Channel.new();
	const recv = Channel.recv(channel);
	const timed = await api.within(0, recv);
	if (timed.ok) throw new Error("a receive on an empty channel finished");
	Channel.send(channel, Uint8Array.of(7));
	const outcome = await recv.then(
		() => "received",
		(e: unknown) => (e instanceof std.Cancelled ? "cancelled" : e),
	);
	if (outcome !== "cancelled") throw new Error(`a timed-out receive ended ${String(outcome)}`);
	const got = await Channel.recv(channel);
	if (got.length !== 1 || got.at(0) !== 7) throw new Error("what was sent after a timed-out receive was lost");
	got[Symbol.dispose]();
	channel[Symbol.dispose]();
}

/**
 * A waker that JavaScript its own wake runs disposes is dropped in Rust once that wake
 * returns, not under it, which still borrows it.
 */
function woken(): void {
	const events: string[] = [];
	let waker: std.Waker | undefined;
	waker = api.logWaker({
		log(level: number): boolean {
			events.push(`log ${level}`);
			if (level === 1) {
				waker![Symbol.dispose]();
				events.push("disposed");
			}
			return true;
		},
	});
	waker.wake();
	events.push("returned");
	const seen = events.join(", ");
	if (seen !== "log 1, disposed, log 0, returned") throw new Error(`a waker disposed in its wake: ${seen}`);
}

/**
 * A value the collector frees is dropped on a posted job, so a drop that calls into
 * JavaScript runs outside the collection. One still held as the runtime goes is leaked, as
 * no JavaScript is left to call: the host runs this twice with `--reload`.
 */
async function collected(): Promise<void> {
	const lines: string[] = [];
	const log = {
		log(_level: number, line: string): boolean {
			lines.push(line);
			return true;
		},
	};
	(() => Epilogue.new$(log, 1))();
	await check.collect(() => lines.length > 0, "the collector drops an epilogue nobody disposed");
	if (lines.join(", ") !== "closed") throw new Error(`a collected epilogue logged ${lines.join(", ")}`);
	// A waker whose drop waits on a thread that calls into JavaScript, which a drop made in
	// the collection, holding the runtime, would deadlock: Hermes finalizes on a thread of
	// its own, outside any collection, and the drop is posted from there.
	const woke: string[] = [];
	(() => void api.logWaker({ log: (_level: number, line: string) => (woke.push(line), true) }))();
	await check.collect(() => woke.length > 0, "the collector drops a waker nobody disposed");
	if (woke.join(", ") !== "line 0") throw new Error(`a collected waker logged ${woke.join(", ")}`);
	(globalThis as { kept?: unknown }).kept = Epilogue.new$(log, 2);
}

/**
 * A handle that JavaScript its own Rust drop calls disposes again is closed already: the
 * second dispose does nothing, rather than free the handle under the drop, which the host's
 * poisoned frees would crash.
 */
function redisposed(): void {
	const lines: string[] = [];
	let epilogue: ReturnType<typeof Epilogue.new$> | undefined;
	epilogue = Epilogue.new$(
		{
			log(_level: number, line: string): boolean {
				lines.push(line);
				epilogue![Symbol.dispose]();
				return true;
			},
		},
		1,
	);
	const before = api.dropped();
	epilogue[Symbol.dispose]();
	if (lines.join(", ") !== "closed") throw new Error(`a drop disposing its own handle logged ${lines.join(", ")}`);
	if (api.dropped() !== before + 1) throw new Error(`a drop disposing its own handle dropped ${api.dropped() - before} tokens`);
}

/**
 * A kit forged before the binding loads never holds Rust's memory: returned bytes past 4 KiB
 * reach its `bytes` as no buffer, only an object whose state the module reads, which
 * refuses a read once freed.
 */
function kept(): void {
	const natives: Record<string, (...args: unknown[]) => unknown> = {};
	const given: unknown[][] = [];
	const made = {};
	installer().install({
		...kit(),
		bytes: (...args: unknown[]) => (given.push(args), made),
		natives,
	});
	const before = natives.dropped() as number;
	if (natives.token_bytes(7, 4097) !== made) throw new Error("returned bytes were not the kit's");
	if (given.length !== 1 || given[0][0] !== undefined || given[0][1] !== true || given[0][2] !== 4097) {
		throw new Error(`the kit's bytes got ${given.map((args) => args.map(String).join(" ")).join(", ")}`);
	}
	if (natives.$bytesAt(made, 4096) !== 7) throw new Error("the module read no lent byte");
	natives.$bytesFree(made);
	if (natives.dropped() !== before + 1) throw new Error("freeing lent bytes dropped nothing");
	try {
		natives.$bytesAt(made, 0);
	} catch (e) {
		if (e instanceof Error && e.message === "Bytes is closed") return;
		throw e;
	}
	throw new Error("freed bytes were read");
}

/** What installs the module: the host's global off a device, else the TurboModule. */
function installer(): { install(kit: object): boolean } {
	const global = (globalThis as Record<string, unknown>).__rust2_api as { install(kit: object): boolean } | undefined;
	return global ?? TurboModuleRegistry.getEnforcing<{ install(kit: object): boolean } & object>("Rust2Api");
}

/** The module installs once in a runtime: again, with any kit, it throws. */
function reinstalled(): void {
	try {
		installer().install({ natives: {} });
	} catch (e) {
		if (e instanceof Error && e.message.includes("installed in this runtime already")) return;
		throw e;
	}
	throw new Error("the module installed twice");
}

/**
 * A kit forged before the binding loads, whose helpers return what the module cannot read,
 * makes each call that reads one throw a TypeError, rather than read it as what it should be.
 */
function forged(): void {
	const natives: Record<string, (...args: unknown[]) => unknown> = {};
	installer().install({
		...kit(),
		typedTag: () => "Int32Array",
		u64Halves: () => 0,
		i64Halves: () => [2 ** 40, 0],
		f64Bits: () => [1, 2, 3],
		natives,
	});
	const cases: [string, () => unknown][] = [
		["a u64's halves as a number", () => natives.same_u64({ hi: 1, lo: 0 })],
		["an i64's high half past 32 bits", () => natives.same_isize({ hi: -1, lo: 0 })],
		["an f64's three halves", () => natives.same({ hi: 0x7ff00000, lo: 1 }, 0)],
		["an object its kit calls an Int32Array", () => natives.sum_lists({}, undefined, undefined)],
	];
	for (const [what, f] of cases) {
		try {
			f();
		} catch (e) {
			if (e instanceof TypeError) continue;
			throw e;
		}
		throw new Error(`${what} passed`);
	}
}

/** The module's glue contract, which an install with a kit lacking it refuses, naming it. */
function glue(): bigint {
	try {
		installer().install({ natives: {} });
	} catch (e) {
		const named = e instanceof Error ? /the module's glue contract is (0x[0-9a-f]{16}),/.exec(e.message) : null;
		if (named) return BigInt(named[1]);
		throw e;
	}
	throw new Error("an install with no glue contract passed");
}

/** A kit of helpers that each return 0, which a forged install overrides. */
function kit(): Record<string, unknown> {
	const no = () => 0;
	return {
		glue: glue(),
		...Object.fromEntries(
			["pending", "bytes", "int", "char", "u64Halves", "i64Halves", "u128Words", "i128Words", "f32Bits", "f64Bits", "typedTag", "bytesCopy", "opaqueMade", "opaqueBytes", "isCancelled", "cancelCall", "cancelled", "unitError", "failed", "ready", "itemsMap", "itemsSet", "map", "set"].map((k) => [k, no]),
		),
		Uint8Array,
		typedArrays: {},
		RangeError,
		TypeError,
		Error,
		None: undefined,
		Handle: {},
		Waker: {},
	};
}

/** A 64-bit target's `usize` constant crosses whole, as its parameters do. */
function word(): void {
	if (std.u64ToBig(api.WORD) !== 0xffffffffffffffffn) throw new Error(`usize::MAX is ${String(api.WORD)}`);
}

const cases: Record<string, () => void | Promise<void>> = {
	word,
	interleaved,
	reentered,
	lent,
	badged,
	joined,
	uncancelled,
	abandoned,
	foreign,
	sliced,
	faked,
	written,
	refused,
	replaced,
	cancelled,
	woken,
	redisposed,
	collected,
	reinstalled,
	futures: check.futures,
	owned: check.owned,
	closed: check.closedObjects,
	bytes: check.lent,
	bounds: check.bounds,
	checks: check.checks,
	payloads: check.payloads,
	outputs: check.outputs,
};

async function main(): Promise<void> {
	const which = process.argv[2];
	// Before the binding loads, which it then refuses to.
	if (which === "forged") return forged();
	if (which === "kept") return kept();
	// TypeScript of another generation than the module's is refused before the module installs
	// anything, leaving the next load free to succeed.
	const stale = await rt.load({ global: "__rust2_api", module: "Rust2Api", file: "stale.ts", contract: 0n, glue: 1n, stdAbi: 0, targets: [] }).then(
		() => "",
		(e: unknown) => (e instanceof Error ? e.message : String(e)),
	);
	if (!/^the JSI module of api and its TypeScript are from different builds: the module's glue contract is 0x[0-9a-f]{16}, but the TypeScript's is 0x1: rebuild one of them$/.test(stale)) {
		throw new Error(`a stale load: ${stale}`);
	}
	await api.load();
	if (which === undefined) return check.script();
	return (cases[which] ?? (() => check.broken(which)))();
}

main().then(
	() => process.exit(0),
	(e: unknown) => {
		// The host's `process.exit` throws this to stop the script, having exited already.
		if (e instanceof Error && e.message === "__exited") return;
		process.stderr.write(`uncaught: ${e instanceof Error ? (e.stack ?? e.message) : String(e)}\n`);
		process.exit(1);
	},
);
