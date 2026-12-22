// The api fixture's Node test: tests/api.ts's script and cases through Node's binding, over
// the addon the crate's `node` feature builds, which tests/fixtures.rs runs with a copy of
// api.ts importing it, on Node, Bun, and Deno, from the directory holding node/. With an
// argument, it runs the case of that name, `threads` among them: what Rust calls from its
// other threads, which the web's module has none of; `workers`, several environments
// each loading the addon at once; and `teardown`, what a worker's environment held as it
// exited.

import * as api from "./node/index.js";
import * as check from "./api.ts";
import * as std from "@rust2/std";
import * as Clash from "./node/Clash.js";
import * as Channel from "./node/Channel.js";
import * as Counter from "./node/Counter.js";
import * as Badge from "./node/Badge.js";
import * as Badged from "./node/Badged.js";
import * as Badging from "./node/Badging.js";
import * as Barrier from "./node/Barrier.js";
import * as IoError from "./node/IoError.js";
import type { Log } from "./node/Log.js";
import * as Local from "./node/Local.js";
import * as Logger from "./node/Logger.js";
import * as LogKeeper from "./node/LogKeeper.js";
import * as LogThread from "./node/LogThread.js";
import * as Part from "./node/Part.js";
import * as Pinned from "./node/Pinned.js";
import * as Spawned from "./node/Spawned.js";
import * as Tally from "./node/Tally.js";
import * as Token from "./node/Token.js";
import { cancelSibling } from "./call-cancel.ts";

/** A worker of `node:worker_threads`: what `workers` needs of one. */
type Worker = {
	on(event: "exit", listener: (code: number) => void): void;
	on(event: "error", listener: (error: unknown) => void): void;
};

declare const process: {
	readonly argv: string[];
	exit(code: number): never;
	readonly stderr: { write(text: string): boolean };
	getBuiltinModule(id: "node:worker_threads"): {
		Worker: new (url: URL, options: { argv: string[] }) => Worker;
	};
	getBuiltinModule(id: "node:events"): {
		getEventListeners(target: EventTarget, type: string): unknown[];
	};
};

function ok(holds: boolean, what: string): void {
	if (!holds) {
		process.stderr.write(`failed: ${what}\n`);
		process.exit(1);
	}
}

/** Let the event loop run what is ready. */
const step = () => new Promise<void>((resolve) => setTimeout(resolve, 0));

/** Run the event loop until `done()`, failing after a deadline. */
async function until(done: () => boolean, what: string): Promise<void> {
	const deadline = Date.now() + 5000;
	while (!done()) {
		ok(Date.now() < deadline, what);
		await step();
	}
}

/** `promise`'s value, failing past a deadline rather than waiting for a wake that never lands. */
async function within<T>(promise: Promise<T>, what: string): Promise<T> {
	let timer: ReturnType<typeof setTimeout> | undefined;
	const late = new Promise<never>((_, reject) => {
		timer = setTimeout(() => reject(new Error(`timed out: ${what}`)), 5000);
	});
	try {
		return await Promise.race([promise, late]);
	} finally {
		clearTimeout(timer);
	}
}

/** A log counting its lines and closes, and the thread each line was logged on. */
class CountLog implements Log {
	lines = 0;
	closes = 0;
	log(_level: number, _line: std.Str): boolean {
		this.lines++;
		return true;
	}
	close(): void {
		this.closes++;
	}
}

const text = (data: Uint8Array | std.Bytes) => new TextDecoder().decode(data.slice());

/**
 * What Rust calls from its other threads reaches JavaScript on its own thread: a call the
 * JavaScript thread waits on, from that wait; one made while it idles, from its event loop;
 * a wake, and a drop, from either.
 */
async function threads(): Promise<void> {
	// A call refused before it reached Rust gives Rust no implementation, so none keeps a
	// token and the next call runs on JavaScript's thread, as the first did.
	ok(api.onFirstThread(), "the first call runs on JavaScript's thread");
	const disposed = Counter.new(std.str("c"), 0);
	disposed[Symbol.dispose]();
	let refused = false;
	try {
		api.logCounts(new CountLog(), 0, disposed, []);
	} catch {
		refused = true;
	}
	ok(refused, "a call of a disposed object throws");
	ok(api.onFirstThread(), "a call after a refused one runs on JavaScript's thread");
	for (const input of [new Uint32Array([7, 11]), new Uint32Array()]) {
		using slice = api.sliceU32AsRef(input);
		ok(slice.length === input.length && String(api.sliceU32CloneRef(slice)) === String(input), "slice length and contents");
	}
	using points = api.slicePointAsRef([{ x: 3, y: 4 }]);
	ok(points.length === 1 && api.slicePointCloneRef(points)[0]?.x === 3, "record slice length and contents");
	for (const failure of ["truncated", new Error("truncated"), { message: "ignored", toString: () => "truncated" }, undefined]) {
		const fail = () => { throw failure; };
		const expected = failure instanceof Error ? failure.message : String(failure);
		for (const result of [api.tail({ seek: () => 0, read: fail }, 1), api.seekTo({ seek: fail, read: () => 0 }, 0)]) {
			if (result.ok) throw new Error("reader unexpectedly succeeded");
			using error = result.error;
			ok(IoError.toString(error) === expected, `the reader's exception reaches Rust as ${expected}`);
		}
	}

	// A promise's then may close a handle before Rust accepts the foreign future.
	const waiter = Counter.new(std.str("future"), 1);
	const promise = new Promise<void>(() => {});
	promise.then = ((_: unknown, reject: (error: Error) => void) => {
		waiter[Symbol.dispose]();
		reject(new Error("rejected before transfer"));
		return promise;
	}) as typeof promise.then;
	let futureRefused = false;
	try {
		api.afterCounter(waiter, promise);
	} catch {
		futureRefused = true;
	}
	ok(futureRefused, "a future's then closing the receiver refuses the call");
	ok(api.onFirstThread(), "a refused foreign future leaves no token");

	const rejected = Promise.withResolvers<void>();
	try {
		api.afterCounter(waiter, rejected.promise);
	} catch {}
	rejected.reject(new Error("refused"));
	await Promise.resolve();
	ok(api.onFirstThread(), "a refused future's later rejection leaves the runtime live");

	const acceptedCounter = Counter.new(std.str("accepted"), 7);
	const accepted = api.afterCounter(acceptedCounter, new Promise<void>(() => {}));
	ok(!api.onFirstThread(), "an accepted foreign future keeps its token");
	accepted.cancel();
	try {
		await accepted;
		ok(false, "a cancelled accepted future completed");
	} catch (e) {
		ok(e instanceof std.Cancelled, "an accepted foreign future cancels");
	}
	acceptedCounter[Symbol.dispose]();
	ok(api.onFirstThread(), "cancelling the accepted future releases its token");

	// Rust holds only a waker of a call that awaits none of JavaScript's futures, and waking
	// one runs no JavaScript, so calls still run on its thread.
	using idle = Channel.new();
	const receiving = Channel.recv(idle);
	ok(api.onFirstThread(), "a pending call's waker leaves later calls on JavaScript's thread");
	receiving.cancel();
	await receiving.catch(() => {});

	// The addon holds a plain call's handles before it converts the rest, which may run
	// JavaScript: a getter of a `u64`'s limbs that disposes the receiver and makes another
	// object leaves the call its own receiver, whose value was moved out, not the new one.
	const victim = Counter.new(std.str("victim"), 1);
	let replacement: Counter.Counter | undefined;
	const limbs = {
		get hi(): number {
			victim[Symbol.dispose]();
			replacement = Counter.new(std.str("replacement"), 100);
			return 0x200000;
		},
		lo: 0,
	} as unknown as std.u64;
	let moved = "";
	try {
		Counter.intoSum(victim, limbs);
	} catch (e) {
		moved = (e as Error).message;
	}
	ok(moved === "Counter.intoSum: a handle's value was moved out", `a receiver disposed while held: ${moved}`);
	ok(Counter.get(replacement!) === 100, "the object made meanwhile is untouched");

	// A `_ref` call checks the receiver after argument conversion, so a
	// getter disposing `self` fails closed before Rust is called and leaves the new object untouched.
	const refVictim = Counter.new(std.str("ref-victim"), 1);
	let refReplacement: Counter.Counter | undefined;
	let refClosed = "";
	try {
		Counter.offset(refVictim, {
			get hi(): number {
				refVictim[Symbol.dispose]();
				refReplacement = Counter.new(std.str("ref-replacement"), 101);
				return 0x200000;
			},
			lo: 0,
		} as unknown as std.u64, 0);
	} catch (e) {
		refClosed = (e as Error).message;
	}
	ok(refClosed === "Counter is closed", `a ref receiver disposed during lowering: ${refClosed}`);
	ok(Counter.get(refReplacement!) === 101, "the object made during ref lowering is untouched");

	// A later getter can retire an owned reference before Rust takes its borrow.
	const value = Clash.asRef({ tag: "Int", _0: 1 });
	const bytes = api.bufAsRef(new Uint8Array([7]));
	const text = api.strAsRef(std.str("name"));
	function retire(ref: Disposable): std.u64 {
		return {
			get hi() {
				ref[Symbol.dispose]();
				return 0x200000;
			},
			lo: 0,
		} as unknown as std.u64;
	}
	for (const call of [
		() => Clash.stamp(value, retire(value)),
		() => api.chunks(bytes, retire(bytes)),
		() => Counter.seededPoint(text, {
			get x() {
				text[Symbol.dispose]();
				return 1;
			},
			y: 0,
		}),
	]) {
		let error = "";
		try {
			call();
		} catch (e) {
			error = (e as Error).message;
		}
		ok(error === "Ref is closed", `an owned reference retired by a getter: ${error}`);
	}

	using active = api.bufAsRef(new Uint8Array([9]));
	const lengths = api.visitChunks(active, 1, (chunk) => {
		let error = "";
		try {
			active[Symbol.dispose]();
		} catch (e) {
			error = (e as Error).message;
		}
		ok(error === "Ref is already borrowed", `disposing a borrowed reference: ${error}`);
		return chunk?.length ?? 0;
	});
	ok(String(lengths) === "1,0" && active.at(0) === 9, "the active borrow survives failed disposal");

	const conversionLog = Logger.new(new CountLog());
	const converting = Counter.new(std.str("conversion"), 1);
	const conversionError = new Error("limbs");
	let caught: unknown;
	try {
		Counter.intoSum(converting, {
			get hi(): number {
				converting[Symbol.dispose]();
				throw conversionError;
			},
			lo: 0,
		} as unknown as std.u64);
	} catch (e) {
		caught = e;
	}
	ok(caught === conversionError, "releasing a closed handle preserves the conversion exception");
	conversionLog[Symbol.dispose]();

	// A stale handle must never refer to a replacement allocated during a callback.
	const stale = Counter.new(std.str("stale"), 1);
	let taker: Counter.Counter | undefined;
	const reentrant = Logger.new(
		new (class extends CountLog {
			override log(level: number, line: std.Str): boolean {
				stale[Symbol.dispose]();
				taker = Counter.new(std.str("taker"), 100);
				return super.log(level, line);
			}
		})(),
	);
	Logger.write(reentrant, std.str("dispose"));
	reentrant[Symbol.dispose]();
	let stalled = "";
	try {
		Counter.intoSum(stale, 0);
	} catch (e) {
		stalled = (e as Error).message;
	}
	ok(stalled === "Counter is closed", `a stale handle: ${stalled}`);
	ok(Counter.get(taker!) === 100, "the replacement is untouched");

	await crossing();
	ok(api.onFirstThread(), "a call while Rust holds no implementation runs on JavaScript's thread");

	// A call made while Rust holds an implementation runs on a worker acting as JavaScript's
	// thread, which meanwhile acts as another: a close the call queues runs there, so its use
	// of the tally the call still borrows is refused rather than racing the call.
	const tally = Tally.new();
	const barrier = Barrier.new();
	let overlapped = "";
	const closing = new (class extends CountLog {
		override close(): void {
			super.close();
			try {
				Tally.bump(tally);
			} catch (e) {
				overlapped = (e as Error).message;
			}
			Barrier.open(barrier);
		}
	})();
	ok(Tally.holdDropping(tally, closing, barrier) === 0, "a tally borrowed while a close it queued runs is untouched");
	ok(closing.closes === 1, "the implementation was closed during the call");
	ok(overlapped === "Tally.bump: a handle is borrowed on another thread", `a close using what its call borrows: ${overlapped}`);
	ok(Tally.bump(tally) === 1, "the tally is free once the call returns");
	// A close a callback's call queues lends none of its own calls into Rust to the thread
	// waiting on the callback, which that call blocks.
	const gate = Barrier.new();
	const closer = new (class extends CountLog {
		override close(): void {
			super.close();
			Barrier.open(gate);
		}
	})();
	ok(api.withMark(3, () => Tally.holdDropping(tally, closer, gate)) === 1, "a close a callback's call queued opened its barrier");
	gate[Symbol.dispose]();
	tally[Symbol.dispose]();
	barrier[Symbol.dispose]();

	// A record's or enum's Default holding a value that is not Send makes it on a home, as a
	// function returning one does, never on the worker that runs calls while Rust holds an
	// implementation, so its calls still run there once Rust drops it.
	const holding = Logger.new(new CountLog());
	const badged = Badged.default();
	const badging = Badging.default();
	holding[Symbol.dispose]();
	ok(Badge.onOwnThread(badged.badge), "a record's Default holding a value that is not Send makes it on a home");
	ok(badging.tag === "Badge", "an enum's Default makes the variant holding a badge");
	// A call taking a record, enum, or list holding such a value runs on its home, as one
	// taking the value itself does.
	ok(Badged.onOwnThread(badged), "a call on a record holding a value that is not Send runs on its home");
	ok(Badging.onOwnThread(badging), "a call on an enum holding a value that is not Send runs on its home");
	const its = Badging.badge(badging);
	ok(its !== undefined && Badge.onOwnThread(its), "a call on an enum's Default runs on its home");
	its?.[Symbol.dispose]();
	ok(api.badgesOnOwnThread([badged, badged]), "a call taking a list of records holding a value that is not Send runs on its home");
	ok(Badged.eq(badged, { badge: badged.badge }), "a record's PartialEq holding a value that is not Send runs on its home");
	if (badging.tag === "Badge") {
		ok(Badge.onOwnThread(badging._0), "an enum's Default holding a value that is not Send makes it on a home");
		badging._0[Symbol.dispose]();
	}
	badged.badge[Symbol.dispose]();

	// A call into Rust a closure makes runs on the thread calling the closure, as a Rust
	// callback's would: it sees that thread's thread locals.
	ok(api.withMark(7, () => api.threadMark()) === 7, "a closure's call into Rust sees its caller's thread locals");
	ok(api.threadMark() === 0, "a call outside the closure sees none");
	ok(api.withMark(1, () => api.withMark(2, () => api.threadMark()) * 10 + api.threadMark()) === 21, "nested closures' calls run on their callers");
	const reentered = api.withLocal((local) => Local.bump(local) * 10 + Local.bump(local));
	ok(reentered === 12, `a local lent a closure counted ${reentered}`);

	// A call handing its callback a value that is not Send runs on a home, even on the worker
	// that runs calls while Rust holds an implementation, so a value the callback makes from
	// it and keeps stays usable, and drops, once the call returns.
	const holder = Logger.new(new CountLog());
	let lent: std.Ref<Local.Local> | undefined;
	let saved: Local.Local | undefined;
	const counted = api.withLocal((local) => {
		lent = local;
		saved = Local.share(local);
		return Local.bump(local);
	});
	// A record holding a value that is not Send, made in an empty `&mut` place, is made on a
	// home too, as one made from none is.
	const slot: std.Place<Badged.Badged | undefined> = { v: undefined };
	ok(api.badgedFill(slot), "a call filling an empty place runs on its home");
	// So is a local made beside a list, enum, record, or tuple holding no badge, as one made
	// from none is.
	const besides = [
		api.localByBadges([]),
		api.localByBadging({ tag: "Blank" }),
		Badging.local({ tag: "Blank" }),
		api.localByMaybe({ badge: undefined }),
		api.localByPair([1, undefined]),
	];
	holder[Symbol.dispose]();
	for (const beside of besides) {
		ok(Local.onOwnThread(beside) && Local.bump(beside) === 1, "a local made beside no badge lives on a home");
		beside[Symbol.dispose]();
	}
	ok(Badged.onOwnThread(slot.v!), "a record made in an empty place lives on a home");
	slot.v!.badge[Symbol.dispose]();
	// A future lending a value that is not Send after a yield polls on the home it was made on,
	// so what its callback keeps stays there too.
	let later: Local.Local | undefined;
	const laterCounted = await within(
		api.withLocalLater((local) => {
			later = Local.share(local);
			return Local.bump(local);
		}),
		"a future lending a local",
	);
	ok(laterCounted === 1 && Local.bump(later!) === 2, "a local a future's callback kept counts once it finished");
	ok(Local.onOwnThread(later!), "a local a future's callback kept stays on its home");
	later![Symbol.dispose]();
	ok(counted === 1, "a callback's lent local counts");
	ok(Local.bump(saved!) === 2, "a local a callback kept counts once its call returned");
	ok(Local.onOwnThread(saved!), "a local a callback kept stays on its home");
	let ended = "";
	try {
		Local.bump(lent!);
	} catch (e) {
		ended = (e as Error).message;
	}
	ok(ended === "Local is closed", `a lent local kept past its callback: ${ended}`);
	const kept = api.localsDropped();
	saved![Symbol.dispose]();
	ok(api.localsDropped() === kept + 1, "a local a callback kept drops on its home");
}

/**
 * The calls, wakes, and drops Rust makes from its other threads into JavaScript: each reaches
 * this environment's JavaScript thread, as several environments run them at once in
 * `workers`.
 */
async function crossing(): Promise<void> {
	// A kept closure, called on another thread after the call that took it returned.
	const spawned = Spawned.new(() => 7);
	ok(Spawned.join(spawned) === 7, "a kept closure runs on another thread");
	// A lent closure, called on another thread the call joins.
	let kept = 0;
	ok(api.filter(Uint8Array.of(1, 2, 3, 4), (level) => (kept++, level % 2 === 0)) === 2, "a lent closure on another thread");
	ok(kept === 4, "each line reached the closure");

	// The send lands from another thread while the receive waits, and so does the wake of a
	// waker Rust keeps.
	const channel = Channel.new();
	const threaded = Channel.recv(channel);
	Channel.sendFromThread(channel, new TextEncoder().encode("threaded"));
	ok(text(await within(threaded, "a wake from another thread")) === "threaded", "recv returns what another thread sent");
	let wakes = 0;
	Channel.notify(channel, () => wakes++);
	Channel.sendFromThread(channel, new TextEncoder().encode("rung"));
	await until(() => wakes === 1, "a waker woken from another thread calls back");
	Channel.clear(channel);
	channel[Symbol.dispose]();

	// An implementation Rust calls from another thread, which the call waits on, runs on
	// JavaScript's thread meanwhile, and is closed once dropped there.
	const threadLog = new CountLog();
	ok(api.emitFromThread(threadLog, Uint8Array.of(1, 2, 3)) === 3, "a call into JavaScript from a thread the call joins");
	ok(threadLog.lines === 3, "each line logged");
	await until(() => threadLog.closes === 1, "an implementation dropped on another thread is closed");
	const laterLog = new CountLog();
	ok((await within(api.emitLater(laterLog, Uint8Array.of(1, 2)), "emitLater")) === 4, "an async call and its poll into JavaScript from a joined thread");
	ok(laterLog.lines === 4, "each line logged, eagerly and once polled");

	// An implementation Rust holds, which a later call waits on another thread to call.
	const heldLog = new CountLog();
	const logger = Logger.new(heldLog);
	ok(Logger.writeFromThread(logger, std.str("held")), "a call into a held implementation from a joined thread");
	ok(heldLog.lines === 1, "the held implementation logged");
	logger[Symbol.dispose]();
	ok(heldLog.closes === 1, "closing the object closes the implementation it held");

	// A call another thread makes while JavaScript idles reaches it from its event loop,
	// and one it makes while JavaScript waits in a call, from that wait.
	const postedLog = new CountLog();
	const posting = LogThread.new(postedLog, std.str("posted"));
	await until(() => postedLog.lines === 1, "a call into JavaScript while its thread idles");
	ok(LogThread.join(posting), "the posted call was kept");
	await until(() => postedLog.closes === 1, "an implementation its thread dropped is closed");
	const waitedLog = new CountLog();
	ok(LogThread.join(LogThread.new(waitedLog, std.str("waited"))), "a call into JavaScript while its thread waits in Rust");
	ok(waitedLog.lines === 1, "the waited call logged");

	// A returned waker, from its wake and from the close that drops it.
	const wakeLog = new CountLog();
	const logWaker = api.logWaker(wakeLog);
	logWaker.wake();
	ok(wakeLog.lines === 1, "a wake calls into JavaScript from a joined thread");
	logWaker[Symbol.dispose]();
	ok(wakeLog.lines === 2, "a returned waker's close calls into JavaScript from a joined thread");
	await until(() => wakeLog.closes === 1, "the implementation a closed waker held is closed");
	const dropLog = new CountLog();
	const dropping = api.logOnDrop(dropLog);
	await step();
	dropping.cancel();
	ok(dropLog.lines === 1, "a cancel calls into the implementation its future's drop holds");
	try {
		await dropping;
		ok(false, "a cancelled future completed");
	} catch (e) {
		ok(e instanceof std.Cancelled, `a cancelled future rejects with Cancelled: ${e}`);
	}
}

/** Run this script's case `which` in `n` workers at once, each its own environment, until each exits. */
function inWorkers(n: number, which: string): Promise<void> {
	const { Worker } = process.getBuiltinModule("node:worker_threads");
	const ran = Array.from(
		{ length: n },
		() =>
			new Promise<void>((resolve, reject) => {
				const worker = new Worker(new URL(import.meta.url), { argv: [which] });
				worker.on("error", reject);
				worker.on("exit", (code) => (code === 0 ? resolve() : reject(new Error(`a worker's ${which} exited with ${code}`))));
			}),
	);
	return Promise.all(ran).then(() => {});
}

/**
 * Several environments load the addon at once, each its own: workers running `crossing`
 * while this thread runs it too, so a call or wake from Rust's other threads reaching the
 * wrong environment's JavaScript fails one; then a worker loading it once they exited.
 */
async function workers(): Promise<void> {
	const running = inWorkers(4, "crossing");
	await crossing();
	await within(running, "workers running crossing");
	await within(inWorkers(1, "crossing"), "a worker loading the addon once others exited");
	await crossing();
}

/** What `held` keeps from the garbage collector, so only its environment's teardown frees it. */
const kept: unknown[] = [];

/**
 * Exit, as a worker, holding what `teardown` counts the drops of: a token it closed, one it
 * never did, a thread keeping an implementation, and a future pending on a token it took.
 */
function held(): void {
	Token.new(1)[Symbol.dispose]();
	kept.push(Token.new(2), LogKeeper.new(new CountLog()), api.pendHolding(Token.new(3)));
	process.exit(0);
}

/**
 * A worker's environment frees each handle it never closed as it is torn down, a future's
 * and a thread's keeper's included, which stops its thread, and the process goes on: what
 * it closed itself is not freed again.
 */
async function teardown(): Promise<void> {
	const before = api.dropped();
	await within(inWorkers(1, "held"), "a worker exiting with handles it never closed");
	const dropped = api.dropped() - before;
	ok(dropped === 4, `each token, keeper, and future the worker held dropped once: ${dropped}`);
	await crossing();
}

async function main(): Promise<void> {
	for (const [module, expected] of [["stale", "disagree"], ["duplicate", "loaded already"]]) {
		const result = await import(`./node/${module}.js`).then(() => "", (error: Error) => error.message);
		ok(result.includes(expected), `reject ${module} binding on import: ${result}`);
	}
	// A separate native image has its own registration.
	await import("./copy/index.js");
	const args = process.argv.slice(2);
	if (args[0] !== "batch") {
		return run(args[0]);
	}
	// Each case named after `batch`, in one runtime, each after a line naming it, which the
	// test splits what they print by.
	for (const which of args.slice(1)) {
		console.log(`\u001ecase ${which}`);
		await run(which === "transcript" ? undefined : which);
	}
}

/** Runs the case `which`, the script for none. */
async function run(which: string | undefined): Promise<void> {
	switch (which) {
		case undefined:
			return check.script();
		case "threads":
			return threads();
		case "crossing":
			return crossing();
		case "workers":
			return workers();
		case "held":
			return held();
		case "teardown":
			return teardown();
		case "futures": {
			await check.futures();
			const sibling = await import("./sibling/index.js");
			using bytes = api.bufAsRef(Uint8Array.of(1, 2, 3));
			using name = api.strAsRef(std.str("443"));
			ok(sibling.len(bytes.subarray(1)) === 2, "a sibling reads a narrowed byte view");
			const port = sibling.port(name);
			ok(port.ok && port.value === 443, "a sibling reads a text view");
			for (const escape of [() => sibling.head(bytes, 1), () => sibling.firstWord(name)]) {
				let message = "";
				try {
					escape();
				} catch (error) {
					message = (error as Error).message;
				}
				ok(message.includes("another instance"), "a sibling cannot return a borrowed view");
			}
			using channel = Channel.new();
			await cancelSibling(Channel.recv(channel), sibling.within, () => Channel.send(channel, Uint8Array.of(7)));
			using kept = await Channel.recv(channel);
			ok(kept.length === 1 && kept.at(0) === 7, "the sibling's drop leaves the next message for the next receive");
			// A call's signal keeps no listener once the call settles, however it settles.
			const { getEventListeners } = process.getBuiltinModule("node:events");
			const signal = new AbortController().signal;
			// The channel wakes only its latest receive, so the one to finish comes last.
			const cancelling = Channel.recv(channel).withSignal(signal);
			const received = Channel.recv(channel).withSignal(signal);
			ok(getEventListeners(signal, "abort").length === 1, "calls sharing a signal share one listener");
			cancelling.cancel();
			await cancelling.catch(() => {});
			ok(getEventListeners(signal, "abort").length === 1, "a cancelled call leaves the listener its sibling needs");
			Channel.send(channel, Uint8Array.of(8));
			using got = await within(received, "a receive with a signal");
			ok(got.at(0) === 8, "a receive with a signal receives");
			ok(getEventListeners(signal, "abort").length === 0, "the last call to settle removes its signal's listener");
			return;
		}
		case "owned": {
			const log = new CountLog();
			api.logWaker(log);
			await check.collect(() => log.closes === 1, "collecting a waker releases its log");
			ok(log.lines === 1, "a collected waker logs its drop from a joined thread");
			return check.owned();
		}
		case "closed":
			return check.closedObjects();
		case "bytes":
			return check.lent();
		case "bounds":
			return check.bounds();
		case "checks":
			return check.checks();
		case "payloads":
			return check.payloads();
		case "outputs":
			return check.outputs();
		case "refs":
			return check.refs(() => {
				using pinned = Pinned.new(42);
				const tally = Pinned.tally(pinned);
				console.log(`part ${std.u64ToBig(Part.valueGet(Pinned.part(pinned)))}`);
				using freshTally = Tally.new();
				console.log(`tally ${Tally.bump(tally)} ${Tally.eq(freshTally, tally)}`);
			});
		default:
			return check.broken(which);
	}
}

await main();
