// JavaScript objects and promises the host fixture's web module holds through rust2-web-host.
// An object crosses by its token, the same object coming back, checked by `instanceof` as it
// crosses in, so one of another class throws before Rust runs and gives it nothing; Rust's
// drop releases its token, or closes an object of a class that closes, while one lent for a
// call stays its caller's. A promise is a future woken on a microtask: its value crosses back,
// a drop before it settles cancels a `std.Call` it watched, a deadline on the module's clock
// races it, and an unloaded module's watch never wakes. `performance.now` and `setTimeout` are
// the script's own, as clock.ts's, so a deadline passes only when it says.
// It runs on Node, Deno, or Bun from beside the binding, with RUST2_WASM naming the module,
// and prints `ok`.

import * as host from "./web/index.ts";
import * as Frames from "./web/Frames.ts";
import * as std from "@rust2/std";

// Node's globals, which the binding's types leave out.
declare const process: {
	readonly env: Record<string, string | undefined>;
	exit(code: number): never;
	readonly stderr: { write(text: string): boolean };
	readonly stdout: { write(text: string): boolean };
	getBuiltinModule(id: "node:fs"): { readFileSync(path: string): Uint8Array<ArrayBuffer> };
	getBuiltinModule(id: "node:v8"): { setFlagsFromString(flags: string): void };
	getBuiltinModule(id: "node:vm"): { runInNewContext(code: string): (() => void) | undefined };
};

declare global {
	/** A plain object of the script's own, which the collector takes once nothing holds it. */
	interface Item {
		readonly kind: "item";
	}
	var Item: { prototype: Item; new (): Item };
	/** A media object of the script's own, which `close()` frees, as a `VideoFrame`'s does. */
	interface Frame {
		closed: boolean;
		clones: number;
		/** The last frame its `clone()` made. */
		cloned: Frame | undefined;
		/** What its `close()` throws once it closed, if anything. */
		fails: Error | undefined;
		close(): void;
		clone(): Frame;
	}
	var Frame: { prototype: Frame; new (): Frame };
}

globalThis.Item = class {
	readonly kind = "item";
};
globalThis.Frame = class {
	closed = false;
	clones = 0;
	cloned: Frame | undefined = undefined;
	fails: Error | undefined = undefined;
	close(): void {
		this.closed = true;
		if (this.fails) throw this.fails;
	}
	clone(): Frame {
		this.clones++;
		this.cloned = new Frame();
		return this.cloned;
	}
};

function check(ok: boolean, what: string): void {
	if (!ok) {
		process.stderr.write(`failed: ${what}\n`);
		process.exit(1);
	}
}

/** That `f` throws a `TypeError` before the call reaches Rust. */
function refused(f: () => unknown, what: string): void {
	try {
		f();
	} catch (e) {
		check(e instanceof TypeError, `${what} threw ${String(e)}`);
		return;
	}
	check(false, `${what} crossed`);
}

/** Whether `f` ran while a future of `Frames.wait` borrows `frames`, which Rust refuses. */
async function busy(frames: Frames.Frames, f: () => unknown): Promise<boolean> {
	let resolve!: (value: unknown) => void;
	const waiting = Frames.wait(
		frames,
		new Promise((r) => {
			resolve = r;
		}),
	);
	let ran = true;
	try {
		f();
	} catch (e) {
		check(String(e).includes("borrowed"), `the borrowed call threw ${String(e)}`);
		ran = false;
	}
	resolve(1);
	check(await waiting, "the borrowing wait rejected");
	return ran;
}

// The script's clock, in milliseconds, and the timers armed on it.
let now = 1000;
const timers = new Map<number, { at: number; run: () => void }>();
let ids = 0;
const macrotask = globalThis.setTimeout;
Object.defineProperty(performance, "now", { value: () => now, configurable: true });
globalThis.setTimeout = ((run: () => void, ms: number) => {
	const id = ++ids;
	timers.set(id, { at: now + ms, run });
	return id;
}) as unknown as typeof setTimeout;
globalThis.clearTimeout = ((id: number) => {
	timers.delete(id);
}) as unknown as typeof clearTimeout;

/** Run every microtask queued, and those they queue. */
const settle = (): Promise<void> => new Promise((resolve) => macrotask(resolve, 0));

/** Move the clock `ms` on, running each timer due on the way at its own instant. */
async function advance(ms: number): Promise<void> {
	const end = now + ms;
	for (;;) {
		const due = [...timers].filter(([, t]) => t.at <= end).sort(([, a], [, b]) => a.at - b.at)[0];
		if (due === undefined) break;
		timers.delete(due[0]);
		now = Math.max(now, due[1].at);
		due[1].run();
		await settle();
	}
	now = end;
	await settle();
}

/** When each armed timer fires, on the script's clock. */
const armed = (): number[] => [...timers.values()].map((t) => t.at).sort((a, b) => a - b);

/** What `call` settled to so far: its value, `cancelled`, `failed` with an error, or `pending`. */
function watch<T>(call: Promise<T>): { state: T | "pending" | "cancelled" | "failed" } {
	const seen: { state: T | "pending" | "cancelled" | "failed" } = { state: "pending" };
	call.then(
		(value) => {
			seen.state = value;
		},
		(e) => {
			seen.state = e instanceof std.Cancelled ? "cancelled" : "failed";
		},
	);
	return seen;
}

/** The garbage collector, where the runtime exposes one: a browser but Chromium has none. */
function collector(): (() => void) | undefined {
	const own = (globalThis as { gc?: () => void }).gc;
	const bun = (globalThis as { Bun?: { gc(force: boolean): void } }).Bun;
	if (own !== undefined) return own;
	if (bun !== undefined) return () => bun.gc(true);
	process.getBuiltinModule("node:v8").setFlagsFromString("--expose-gc");
	return process.getBuiltinModule("node:vm").runInNewContext("gc");
}

/** Collect until `done`, failing with `what` if it never is. */
async function collect(gc: () => void, done: () => boolean, what: string): Promise<void> {
	for (let i = 0; i < 100 && !done(); i++) {
		gc();
		await settle();
	}
	check(done(), what);
}

const fs = process.getBuiltinModule("node:fs");
await host.load(fs.readFileSync(process.env.RUST2_WASM!));
const secs = (secs: number): std.Duration => ({ secs, nanos: 0 });

// An object crosses by its token both ways: the same object comes back, whether Rust owned it
// or JavaScript lent it, and the module asks the runtime its class.
const stream = new ReadableStream();
check(host.echo(stream) === stream, "the echoed stream is another object");
check(host.copy(stream) === stream, "the lent stream's copy is another object");
check(!host.writable(stream), "Rust found a ReadableStream to be a WritableStream");

// One of another class, or no object at all, throws as it crosses in, before Rust runs.
refused(() => host.echo(new WritableStream() as unknown as ReadableStream), "a WritableStream for a ReadableStream");
refused(() => host.echo({} as ReadableStream), "a plain object for a ReadableStream");
refused(() => host.copy(undefined as unknown as ReadableStream), "undefined for a lent ReadableStream");
refused(() => host.close(stream as unknown as Frame), "a ReadableStream for a Frame");

// Rust's drop of an object of a class that closes closes it, and its clone is the object's own
// `clone()`, while the one JavaScript lent stays open, its caller's.
const frame = new Frame();
const twin = host.duplicate(frame);
check(twin !== frame && twin instanceof Frame, "the lent frame's clone is no other Frame");
check(frame.clones === 1 && !frame.closed, `the lent frame: ${frame.clones} clones, closed ${frame.closed}`);
host.close(twin);
check(twin.closed && !frame.closed, "Rust's drop of the clone closed the wrong frame");
host.close(frame);
check(frame.closed, "Rust's drop of the frame did not close it");

// An object moves to Rust only once the call passed every check: one Rust refuses, as a
// call borrowing its receiver exclusively while a future borrows it, stays open, its caller's.
const frames = Frames.new();
const keptFrame = new Frame();
check(Frames.keep(frames, keptFrame) === 1, "the frames kept another count");
const spared = new Frame();
check(!(await busy(frames, () => Frames.keep(frames, spared))), "a borrowed Frames' keep ran");
check(!spared.closed, "a refused call closed the frame it was given");
frames[Symbol.dispose]();
check(keptFrame.closed, "dropping the frames left its frame open");

// A token Rust holds keeps its object alive until Rust drops it, and none outlives a call
// that refused its object or lent it: the collector then takes each. Node's streams outlive
// their last reference, so these are the script's own plain objects, and a finalizer tells
// what it took, as a `WeakRef`'s `deref` keeps its target through the job asking.
const gc = collector();
if (gc !== undefined) {
	const taken = new Set<string>();
	const finalized = new FinalizationRegistry<string>((what) => taken.add(what));
	const made = (what: string): Item => {
		const item = new Item();
		finalized.register(item, what);
		return item;
	};
	const madeFrame = (what: string): Frame => {
		const frame = new Frame();
		finalized.register(frame, what);
		return frame;
	};
	check(host.hold(made("held")) === 1, "Rust kept another item");
	check(host.lend(made("lent")), "Rust found a lent Item no Item");
	refused(() => host.close(made("refused") as unknown as Frame), "an Item for a Frame");
	const busyFrames = Frames.new();
	check(!(await busy(busyFrames, () => Frames.keep(busyFrames, madeFrame("unkept")))), "a borrowed Frames' keep ran");
	busyFrames[Symbol.dispose]();
	await collect(
		gc,
		() => taken.has("lent") && taken.has("refused") && taken.has("unkept"),
		"a lent or refused item outlived its call",
	);
	check(!taken.has("held"), "the collector took an item Rust holds");
	host.release();
	await collect(gc, () => taken.has("held"), "an item Rust dropped was never collected");
}

// A promise is a future of its outcome: its value crosses back, the same object, and Rust
// tells a rejection apart.
check(await host.fulfilled(Promise.resolve(1)), "a fulfilled promise rejected");
check(!(await host.fulfilled(Promise.reject(new Error("refused")))), "a rejected promise fulfilled");
const resolved = await host.resolved(Promise.resolve(stream));
check(resolved.ok && resolved.value === stream, "the promise's stream is another object");
const notStream = await host.resolved(Promise.resolve(42));
check(!notStream.ok && String(notStream.error) === "it resolved to no ReadableStream", "a promise of no stream crossed");
// A thenable is no promise.
refused(() => host.fulfilled({ then() {} } as unknown as Promise<unknown>), "a thenable for a Promise");

// A promise settling after its future was dropped wakes nothing: the call was cancelled, and
// the module serves the next.
let resolveLate!: (value: unknown) => void;
const late = new Promise((resolve) => {
	resolveLate = resolve;
});
const dropping = host.fulfilled(late);
const dropped = watch(dropping);
await settle();
dropping.cancel();
await settle();
check(dropped.state === "cancelled", `the dropped watch's call: ${String(dropped.state)}`);
resolveLate(1);
await settle();
check(await host.fulfilled(Promise.resolve(1)), "the module served no call after a dropped watch");

// A watch of a `std.Call` cancels it as the watch drops, on a microtask of its own: the sleep
// the call ran leaves no timer.
const inner = host.sleep(secs(5));
const sleeping = watch(inner);
const outer = host.fulfilled(inner);
const watching = watch(outer);
await settle();
check(armed().join() === `${now + 5000}`, `the sleep armed ${armed()}`);
outer.cancel();
await settle();
check(watching.state === "cancelled", `the watch's call: ${String(watching.state)}`);
check(sleeping.state === "cancelled", `the watched sleep: ${String(sleeping.state)}`);
check(timers.size === 0, `a timer outlived the cancelled sleep: ${armed()}`);

// Only the last watch's drop cancels the call: one dropped while another remains leaves the
// sleep serving that one.
const kept = watch(host.outlived(host.sleep(secs(1))));
await settle();
check(armed().join() === `${now + 1000}`, `the kept sleep armed ${armed()}`);
await advance(1000);
check(kept.state === true, `the remaining watch's call: ${String(kept.state)}`);

// A deadline on the module's clock races a promise: the deadline wins over one that never
// settles, dropping its watch, and loses to one that settles first, leaving no timer.
const never = new Promise<void>(() => {});
const expiring = watch(host.within(secs(5), never));
await settle();
check(armed().join() === `${now + 5000}`, `the deadline armed ${armed()}`);
await advance(4999);
check(expiring.state === "pending", `the deadline passed early: ${String(expiring.state)}`);
await advance(1);
check(expiring.state === false, `the deadline did not win: ${String(expiring.state)}`);
let settleSoon!: () => void;
const soon = new Promise<void>((resolve) => {
	settleSoon = resolve;
});
const racing = watch(host.within(secs(5), soon));
await advance(2000);
settleSoon();
await settle();
check(racing.state === true, `the settled promise lost to the deadline: ${String(racing.state)}`);
check(timers.size === 0, `a timer outlived the race: ${armed()}`);

// Unloading the module closes each frame Rust still owns, as its drop would have, with no
// codec's host module in the binding: one it was given, one its `clone()` made, and one it
// cast a promise's value to. Each closes whatever one before it threw, which `unload()` throws
// as an `AggregateError` once the module is gone. A frame Rust only holds a handle of, as of
// one it was lent, stays the caller's.
const failing = new Frame();
failing.fails = new Error("the frame failed to close");
const unloadFrames = Frames.new();
const given = new Frame();
const lent = new Frame();
const resolvedFrame = new Frame();
check(Frames.keep(unloadFrames, failing) === 1, "the frames kept another count");
check(Frames.keep(unloadFrames, given) === 2, "the frames kept another count");
check(Frames.keepClone(unloadFrames, lent) === 3, "the frames kept another count");
Frames.keepHandle(unloadFrames, lent);
check(await Frames.adopt(unloadFrames, Promise.resolve(resolvedFrame)), "Rust found the promise's frame no Frame");
const cloned = lent.cloned!;
check(![failing, given, lent, cloned, resolvedFrame].some((f) => f.closed), "Rust closed a frame it holds");
let unloadError: unknown;
try {
	host.unload();
} catch (e) {
	unloadError = e;
}
check(
	unloadError instanceof AggregateError && unloadError.errors.length === 1 && unloadError.errors[0] === failing.fails,
	`the unload threw ${String(unloadError)}`,
);
check(given.closed && cloned.closed && resolvedFrame.closed, "the unload left a frame Rust owned open");
check(!lent.closed, "the unload closed a frame Rust held only a handle of");
let unloadedEcho: unknown;
try {
	host.echo(stream);
} catch (e) {
	unloadedEcho = e;
}
check(unloadedEcho instanceof Error, "the module served a call after an unload that threw");
await host.load(fs.readFileSync(process.env.RUST2_WASM!));

// Unloading the module with a watch pending fails its call, and the promise settling after
// wakes no instance: neither the unloaded one nor the one loaded again.
let resolveUnloaded!: (value: unknown) => void;
const unloadedPromise = new Promise((resolve) => {
	resolveUnloaded = resolve;
});
const unloading = watch(host.fulfilled(unloadedPromise));
await settle();
host.unload();
await settle();
check(unloading.state === "failed", `the unloaded watch's call: ${String(unloading.state)}`);
await host.load(fs.readFileSync(process.env.RUST2_WASM!));
resolveUnloaded(1);
await settle();
check(await host.fulfilled(Promise.resolve(1)), "the module loaded again served no watch");
check(host.echo(stream) === stream, "the module loaded again echoed another object");

process.stdout.write("ok\n");
