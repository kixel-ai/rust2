// Typed messages the message fixture's web module posts and receives through
// rust2-web-message. A message packs as the plain value TypeScript names, `u64` and wider as
// `bigint`, `Vec<u8>` as a `Uint8Array`, and returns exactly; one of another shape fails to unpack with where and why; an
// object it holds is transferred, detaching the sender's, and a post that throws drops the
// message, closing what closes; a dropped or unloaded receiver stops listening. Every runtime
// runs these across a `MessageChannel` whose other port this script echoes from. A browser
// also runs a real `Worker`, loading this script's bundle, whose own module answers through
// its global scope, transferring a `ReadableStream`, a `VideoFrame`, and an `OffscreenCanvas`
// both ways.
// It runs on Node, Deno, or Bun from beside the binding, with RUST2_WASM naming the module, or
// as `browser.ts` serves it, and prints `ok`.

import * as message from "./web/index.ts";
import * as Link from "./web/Link.ts";
import type * as std from "@rust2/std";

// Node's globals, which the binding's types leave out.
declare const process: {
	readonly env: Record<string, string | undefined>;
	exit(code: number): never;
	readonly stderr: { write(text: string): boolean };
	readonly stdout: { write(text: string): boolean };
	getBuiltinModule(id: "node:fs"): { readFileSync(path: string): Uint8Array<ArrayBuffer> };
};

/** How many messages the worker's module answers: those the browser's checks post it. */
const SERVED = 6;

function check(ok: boolean, what: string): void {
	if (!ok) {
		process.stderr.write(`failed: ${what}\n`);
		process.exit(1);
	}
}

function unwrap<T>(r: std.Result<T, std.Str>, what: string): T {
	if (!r.ok) {
		check(false, `${what}: ${String(r.error)}`);
		throw new Error("unreachable");
	}
	return r.value;
}

/** That `r` failed with `error`. */
function failed(r: std.Result<unknown, std.Str>, error: string, what: string): void {
	check(!r.ok && String(r.error) === error, `${what}: ${r.ok ? "it succeeded" : String(r.error)}`);
}

/** Whether `a` and `b` are the same plain value, deeply, `bigint`s, `-0`, and each object's class included. */
function same(a: unknown, b: unknown): boolean {
	if (typeof a !== "object" || a === null || typeof b !== "object" || b === null) return Object.is(a, b);
	if (Object.getPrototypeOf(a) !== Object.getPrototypeOf(b)) return false;
	const ka = Object.keys(a);
	const kb = Object.keys(b);
	return (
		ka.length === kb.length &&
		ka.every((k, i) => k === kb[i] && same((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k]))
	);
}

/** Each object `data` holds that is no plain value, nor a typed array a post clones, which an echo transfers back. */
function transferables(data: unknown, out: Transferable[] = [], walked = new Set<object>()): Transferable[] {
	if (typeof data !== "object" || data === null || walked.has(data)) return out;
	walked.add(data);
	const proto: unknown = Object.getPrototypeOf(data);
	if (Array.isArray(data) || proto === Object.prototype || proto === null) {
		for (const v of Object.values(data)) transferables(v, out, walked);
	} else if (!ArrayBuffer.isView(data)) {
		out.push(data as Transferable);
	}
	return out;
}

/** The value `port` receives next. */
const next = (port: MessagePort): Promise<unknown> =>
	new Promise((resolve) => port.addEventListener("message", (e) => resolve(e.data), { once: true }));

/** Watch `target` for the module's listener's removal, by the event types it stops hearing. */
function removals(target: EventTarget): string[] {
	const removed: string[] = [];
	const remove = target.removeEventListener;
	target.removeEventListener = function (this: EventTarget, ...args: Parameters<EventTarget["removeEventListener"]>) {
		removed.push(args[0]);
		return remove.apply(this, args);
	};
	return removed;
}

/** That what `port` receives through `channel`'s other port arrives: it is that port, entangled. */
async function entangled(port: MessagePort, other: MessagePort, what: string): Promise<void> {
	const arrived = next(port);
	port.start();
	other.postMessage("through");
	check((await arrived) === "through", `${what} is no port entangled with its pair`);
	port.close();
	other.close();
}

/** What the Hello the fixture posts arrives in JavaScript as. */
const HELLO = {
	Hello: {
		text: "héllo 😀",
		big: 2n ** 64n - 1n,
		wide: -(2n ** 127n),
		small: -128,
		ratio: Math.fround(0.1),
		missing: null,
		list: [-(2 ** 31), 0, 2 ** 31 - 1],
		bytes: new Uint8Array([0, 7, 255]),
		letter: "λ",
		shape: { Line: [1, 255] },
	},
};

async function main(): Promise<void> {
	const fs = process.getBuiltinModule("node:fs");
	await message.load(fs.readFileSync(process.env.RUST2_WASM!));
	check(!message.inWorker(), "the page's module found a worker scope");

	// The module posts through `port1`; `port2` is this script's, which echoes each message
	// back as it arrived, transferring what it holds, and keeps what it saw.
	const { port1, port2 } = new MessageChannel();
	const seen: unknown[] = [];
	port2.onmessage = (e) => {
		seen.push(e.data);
		port2.postMessage(e.data, transferables(e.data));
	};
	const link = Link.port(port1);

	// A message packs as TypeScript names it, and returns exactly.
	unwrap(Link.hello(link), "the hello's post");
	check(unwrap(await Link.helloBack(link), "the hello's echo"), "the hello returned as another");
	check(same(seen[0], HELLO), `the hello arrived as ${String(seen[0])}`);
	check((seen[0] as typeof HELLO).Hello.bytes.buffer.byteLength === 3, "the hello's bytes arrived in a larger buffer");

	// An object is transferred, detaching the sender's, and arrives whole.
	const buffer = new Uint8Array([1, 2, 3]).buffer;
	unwrap(Link.sendBuffer(link, buffer), "the buffer's post");
	check(buffer.byteLength === 0, "the posted buffer was not detached");
	check(message.read(buffer).slice().length === 0, "Rust read bytes of the detached buffer");
	const echoed = unwrap(await Link.recvBuffer(link), "the buffer's echo");
	check(same([...new Uint8Array(echoed)], [1, 2, 3]), "the buffer returned with other bytes");
	unwrap(Link.sendBytes(link, new Uint8Array([4, 5])), "the copied bytes' post");
	check(same([...unwrap(await Link.recvBytes(link), "the copied bytes' echo").slice()], [4, 5]), "the bytes returned as others");
	const inner = new MessageChannel();
	unwrap(Link.sendPort(link, inner.port1), "the port's post");
	await entangled(unwrap(await Link.recvPort(link), "the port's echo"), inner.port2, "the echoed port");

	// A post `postMessage` refuses fails, as for the buffer it detached.
	failed(Link.sendBuffer(link, buffer), "postMessage threw", "the detached buffer's post");

	// What arrives of another shape fails to unpack, with where and why, and the next serves.
	const errors: [unknown, string][] = [
		[{ Hello: {} }, "in `Hello`: missing field `text`"],
		[{ Hello: { ...HELLO.Hello, big: 1 } }, "in `Hello`: at `big`: expected a bigint"],
		[{ Hello: { ...HELLO.Hello, small: 128 } }, "in `Hello`: at `small`: expected an integer a i8 holds"],
		[{ Hello: { ...HELLO.Hello, list: [1, 2.5] } }, "in `Hello`: at `list`: at [1]: expected an integer a i32 holds"],
		[{ Hello: { ...HELLO.Hello, bytes: [0, 7, 255] } }, "in `Hello`: at `bytes`: expected a Uint8Array"],
		[{ Hello: { ...HELLO.Hello, bytes: new Uint8ClampedArray(3) } }, "in `Hello`: at `bytes`: expected a Uint8Array"],
		[{ Buffer: 1 }, "in `Buffer`: expected ArrayBuffer"],
		[{ Buffer: new MessageChannel().port1 }, "in `Buffer`: expected ArrayBuffer"],
		["Nope", "no variant `Nope` of this form"],
		[{ Ready: null }, "no variant `Ready` of this form"],
		[2n ** 128n, "the message holds a bigint of 2^128 or more"],
		["\ud800", "the message holds a string with a lone surrogate"],
		[{ "\udc00": 1 }, "the message holds a string with a lone surrogate"],
		[Array.from({ length: 257 }).reduce<unknown>((inside) => [inside], null), "the message nests deeper than 256"],
	];
	const cycle: unknown[] = [];
	cycle.push(cycle);
	errors.push([{ Hello: cycle }, "the message holds itself"]);
	// One object twice, which a message nesting it in pairs would have Rust copy exponentially often.
	const twice = {};
	const shared = "the message holds one object in two places";
	errors.push([{ Hello: [twice, [twice]] }, shared]);
	// One transferable object twice, which Rust would hold two owners of.
	const buf = new ArrayBuffer(1);
	errors.push([{ Hello: [buf, buf] }, shared]);
	for (const [sent, error] of errors) {
		port2.postMessage(sent, transferables(sent));
		const got = String(await Link.error(link));
		check(got === error, `${String(sent)} failed with ${got}, not ${error}`);
	}
	// As deep as a message may nest is no error of depth.
	const deep = Array.from({ length: 256 }).reduce<unknown>((inside) => [inside], null);
	port2.postMessage(deep);
	check(String(await Link.error(link)) === "expected a variant's name or an object of one key", "the deepest message failed to read");
	// Rust posts as deep as a receiver reads, and refuses deeper.
	failed(Link.sendNested(link, 257), "the message nests deeper than 256", "the too deep message's post");
	unwrap(Link.sendNested(link, 256), "the deepest message's post");
	check(String(await Link.error(link)) === "expected a variant's name or an object of one key", "Rust's deepest message failed to read");

	// A message of any value forwards as it arrived, a `Uint8Array` as one, transferring each
	// object it holds of a transferable class, such as a buffer, which moves rather than
	// copies, or a port, which only a transfer posts, and cloning any other, such as another
	// typed array, which no transfer list may name. This script hears each message Rust's
	// listener did, the same objects.
	const from = new MessageChannel();
	const to = new MessageChannel();
	const forwarded = message.forward(from.port1, to.port1);
	const forwardedHere = next(from.port1);
	const arriving = next(to.port2);
	to.port2.start();
	const carried = new Uint8Array([7]).buffer;
	const through = new MessageChannel();
	const sent = {
		id: 1,
		bytes: new Uint8Array([3, 4, 5]).subarray(1),
		payload: new Uint16Array([1, 2]),
		carried,
		port: through.port1,
	};
	from.port2.postMessage(sent, [carried, through.port1]);
	const kept = (await forwardedHere) as typeof sent;
	unwrap(await forwarded, "the forward");
	const got = (await arriving) as typeof sent;
	check(
		same(got, { ...sent, bytes: new Uint8Array([4, 5]), carried: got.carried, port: got.port }) &&
			got.bytes.byteOffset === 0 &&
			got.bytes.buffer.byteLength === 2 &&
			same([...new Uint8Array(got.carried)], [7]),
		"the forwarded message arrived as another",
	);
	check(kept.carried.byteLength === 0, "the buffer Rust forwarded was copied, not transferred");
	check(kept.payload.length === 2, "the typed array Rust forwarded was transferred, not cloned");
	await entangled(got.port, through.port2, "the forwarded port");
	for (const port of [from.port1, from.port2, to.port1, to.port2]) port.close();

	// Dropping the link stops its listener.
	const dropped = new MessageChannel();
	const droppedRemovals = removals(dropped.port1);
	Link.port(dropped.port1)[Symbol.dispose]();
	check(same(droppedRemovals, ["message", "messageerror"]), `the dropped link removed ${droppedRemovals}`);
	dropped.port2.close();

	if (typeof document !== "undefined") await browser();

	// Unloading the module stops each listener, and fails a receive pending on it; the module
	// loaded again listens anew.
	const unloaded = new MessageChannel();
	const unloadedRemovals = removals(unloaded.port1);
	const pending = Link.recvBuffer(Link.port(unloaded.port1));
	const outcome = pending.then(
		() => "served",
		() => "failed",
	);
	message.unload();
	check((await outcome) === "failed", "the unloaded module's receive did not fail");
	check(same(unloadedRemovals, ["message", "messageerror"]), `unloading removed ${unloadedRemovals}`);
	unloaded.port2.postMessage("after");
	await message.load(fs.readFileSync(process.env.RUST2_WASM!));
	const again = Link.port(port1);
	unwrap(Link.hello(again), "the reloaded module's post");
	check(unwrap(await Link.helloBack(again), "the reloaded module's echo"), "the reloaded module's hello returned as another");
	again[Symbol.dispose]();
	port1.close();
	port2.close();
	unloaded.port2.close();

	// An aborted module's listener stops at the next message, closing what it holds, which no
	// Rust reads.
	const crashed = new MessageChannel();
	const crashedRemovals = removals(crashed.port1);
	Link.port(crashed.port1);
	let returned = false;
	try {
		message.crash();
		returned = true;
	} catch {}
	check(!returned, "the crash returned");
	const heard = next(crashed.port1);
	const frame = typeof VideoFrame === "undefined" ? undefined : new VideoFrame(new Uint8Array(16), { format: "RGBA", codedWidth: 2, codedHeight: 2, timestamp: 7 });
	crashed.port2.postMessage({ frame }, frame === undefined ? [] : [frame]);
	const after = (await heard) as { frame?: VideoFrame };
	check(same(crashedRemovals, ["message", "messageerror"]), `the aborted module's listener removed ${crashedRemovals}`);
	check(after.frame === undefined || after.frame.format === null, "a frame the aborted module's listener heard stayed open");
	message.unload();
	crashed.port2.close();

	process.stdout.write("ok\n");
}

/** A real worker, whose own module answers, and the browser's own transferables. */
async function browser(): Promise<void> {
	const worker = new Worker(new URL("message.js", location.href), { type: "module" });
	const failures: string[] = [];
	const broke = new Promise<never>((_, reject) =>
		worker.addEventListener("error", (e) => {
			failures.push(e.message);
			reject(new Error(`the worker failed: ${e.message}`));
		}),
	);
	broke.catch(() => {});
	const link = Link.worker(worker);
	unwrap(await Promise.race([Link.ready(link), broke]), "the worker's ready");

	unwrap(Link.hello(link), "the hello's post to the worker");
	check(unwrap(await Link.helloBack(link), "the worker's hello"), "the hello returned from the worker as another");

	const buffer = new Uint8Array([9, 8, 7]).buffer;
	unwrap(Link.sendBuffer(link, buffer), "the buffer's post to the worker");
	check(buffer.byteLength === 0, "the buffer posted to the worker was not detached");
	check(same([...unwrap(await Link.recvBytes(link), "the worker's buffer").slice()], [9, 8, 7]), "the worker's buffer has other bytes");

	const inner = new MessageChannel();
	unwrap(Link.sendPort(link, inner.port1), "the port's post to the worker");
	await entangled(unwrap(await Link.recvPort(link), "the worker's port"), inner.port2, "the worker's port");

	const stream = new ReadableStream<string>({
		start(c) {
			c.enqueue("chunk");
			c.close();
		},
	});
	unwrap(Link.sendStream(link, stream), "the stream's post to the worker");
	check(stream.locked, "the stream posted to the worker was not locked");
	const reader = unwrap(await Link.recvStream(link), "the worker's stream").getReader();
	const read = await reader.read();
	check(read.value === "chunk" && (await reader.read()).done, "the worker's stream read another chunk");

	const pixels = () => new VideoFrame(new Uint8Array(16), { format: "RGBA", codedWidth: 2, codedHeight: 2, timestamp: 7 });
	const frame = pixels();
	unwrap(Link.sendFrame(link, frame), "the frame's post to the worker");
	check(frame.format === null, "the frame posted to the worker was not closed");
	const back = unwrap(await Link.recvFrame(link), "the worker's frame");
	check(back.timestamp === 7 && back.codedWidth === 2 && back.format === "RGBA", "the worker's frame is another");
	back.close();

	const canvas = new OffscreenCanvas(3, 4);
	unwrap(Link.sendCanvas(link, canvas), "the canvas's post to the worker");
	let detached = false;
	try {
		canvas.getContext("2d");
	} catch {
		detached = true;
	}
	check(detached, "the canvas posted to the worker was not detached");
	const drawn = unwrap(await Link.recvCanvas(link), "the worker's canvas");
	check(drawn.width === 3 && drawn.height === 4, "the worker's canvas has another size");

	// A frame that arrives in a message that fails to unpack, or that Rust cannot hold, or that
	// a dropped receiver never read, closes as Rust drops it. This script hears each message after Rust's listener
	// queued it, the same frame.
	const { port1: theirs, port2: ours } = new MessageChannel();
	const receiving = Link.port(theirs);
	let heard = next(theirs);
	const malformed = pixels();
	ours.postMessage({ Hello: { frame: malformed } }, [malformed]);
	const unpacked = ((await heard) as { Hello: { frame: VideoFrame } }).Hello.frame;
	check(String(await Link.error(receiving)) === "in `Hello`: missing field `text`", "the frame's malformed message unpacked");
	check(unpacked.format === null, "a frame in a message that failed to unpack stayed open");
	heard = next(theirs);
	const unreadable = pixels();
	ours.postMessage({ frame: unreadable, bad: "\ud800" }, [unreadable]);
	const unheld = ((await heard) as { frame: VideoFrame }).frame;
	check(
		String(await Link.error(receiving)) === "the message holds a string with a lone surrogate",
		"the frame's unreadable message was read",
	);
	check(unheld.format === null, "a frame in a message Rust cannot hold stayed open");
	heard = next(theirs);
	const twice = pixels();
	ours.postMessage({ a: twice, b: twice }, [twice]);
	const doubled = ((await heard) as { a: VideoFrame }).a;
	check(
		String(await Link.error(receiving)) === "the message holds one object in two places",
		"the frame held twice was read",
	);
	check(doubled.format === null, "a frame a message held twice stayed open");
	heard = next(theirs);
	const unread = pixels();
	ours.postMessage({ Frame: unread }, [unread]);
	const queued = ((await heard) as { Frame: VideoFrame }).Frame;
	check(queued.format === "RGBA", "the queued frame closed before its receiver dropped");
	receiving[Symbol.dispose]();
	check(queued.format === null, "a frame its dropped receiver never read stayed open");
	ours.close();

	// A frame that arrived forwards as a transfer, closing the sender's, and so does a stream,
	// which only a transfer posts. One posted as a clone, a `Handle::clone_of`, arrives open,
	// and the sender's closes as Rust drops it.
	const from = new MessageChannel();
	const to = new MessageChannel();
	const forwarding = message.forward(from.port1, to.port1);
	const forwardedHere = next(from.port1);
	let arriving = next(to.port2);
	to.port2.start();
	const forwarded = pixels();
	from.port2.postMessage({ frame: forwarded }, [forwarded]);
	const kept = ((await forwardedHere) as { frame: VideoFrame }).frame;
	unwrap(await forwarding, "the frame's forward");
	const copy = ((await arriving) as { frame: VideoFrame }).frame;
	check(copy.format === "RGBA" && copy.timestamp === 7, "the forwarded frame arrived closed or as another");
	check(kept.format === null, "the frame Rust forwarded stayed open");
	copy.close();
	const streaming = message.forward(from.port1, to.port1);
	arriving = next(to.port2);
	const chunks = new ReadableStream<string>({
		start(c) {
			c.enqueue("forwarded");
			c.close();
		},
	});
	from.port2.postMessage({ chunks }, [chunks]);
	unwrap(await streaming, "the stream's forward");
	const forwardedReader = ((await arriving) as { chunks: ReadableStream<string> }).chunks.getReader();
	check((await forwardedReader.read()).value === "forwarded", "the forwarded stream read another chunk");
	arriving = next(to.port2);
	const cloned = pixels();
	unwrap(message.postClone(to.port1, cloned), "the cloned frame's post");
	check(cloned.format === null, "the frame Rust posted as a clone stayed open");
	const clone = (await arriving) as VideoFrame;
	check(clone.format === "RGBA" && clone.timestamp === 7, "the cloned frame arrived closed or as another");
	clone.close();
	for (const port of [from.port1, from.port2, to.port1, to.port2]) port.close();

	// A post that throws drops the message: the frame it held closes, its sender's no more.
	const unsent = pixels();
	failed(Link.sendPair(link, unsent, buffer), "postMessage threw", "the pair with a detached buffer's post");
	check(unsent.format === null, "the failed post left its frame open");

	link[Symbol.dispose]();
	worker.terminate();
	check(failures.length === 0, `the worker failed: ${failures.join("; ")}`);
}

const scope = (globalThis as { DedicatedWorkerGlobalScope?: abstract new () => unknown }).DedicatedWorkerGlobalScope;
if (scope !== undefined && globalThis instanceof scope) {
	// This bundle, as the browser's worker loads it: its module answers what the page posts.
	await message.load(fetch("/module.wasm"));
	if (!message.inWorker()) throw new Error("the worker's module found no worker scope");
	const served = await message.serve(SERVED);
	// A throw outside any promise, which the page's `error` event hears.
	if (!served.ok) setTimeout(() => {
		throw new Error(`the worker's module failed: ${String(served.error)}`);
	});
} else {
	await main();
}
