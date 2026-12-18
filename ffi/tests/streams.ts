// Streams the host fixture's web module reads and writes through rust2-web-streams. Bytes
// cross through a reader, of a byte stream too, and through a writer, chunk by chunk, whole; a reader keeps a chunk
// whole or yields it as an object of its class. A write waits for `ready` while the stream
// pushes back, and a stream's failure reaches Rust as its class: `TypeError`, `AbortError`,
// `WebTransportError` with its code, or the value itself. A read a cancelled call left in
// flight is the next call's, so no chunk is lost. Dropping a reader cancels its stream, and
// dropping a writer closes its, each releasing the lock, and no token outlives either.
// It runs on Node, Deno, or Bun from beside the binding, with RUST2_WASM naming the module,
// or in a browser through browser.ts, and prints `ok`.

import * as host from "./web/index.ts";
import * as Chunks from "./web/Chunks.ts";
import * as Sink from "./web/Sink.ts";
import * as rt from "./web/rt.ts";
import * as std from "@rust2/std";

// Node's globals, which the binding's types leave out.
declare const process: {
	readonly env: Record<string, string | undefined>;
	exit(code: number): never;
	readonly stderr: { write(text: string): boolean };
	readonly stdout: { write(text: string): boolean };
	getBuiltinModule(id: "node:fs"): { readFileSync(path: string): Uint8Array<ArrayBuffer> };
};

declare global {
	/** A plain object of the script's own, as host.ts's. */
	interface Item {
		readonly kind: "item";
	}
	var Item: { prototype: Item; new (): Item };
}

globalThis.Item = class {
	readonly kind = "item";
};
// Where the runtime has no `WebTransportError`, as Node, Deno, and Bun have none, one as the
// browser's is: a `DOMException` of a stream, with its code.
if (typeof globalThis.WebTransportError !== "function") {
	globalThis.WebTransportError = class extends DOMException {
		readonly source: WebTransportErrorSource;
		readonly streamErrorCode: number | null;
		constructor(message = "", options: WebTransportErrorOptions = {}) {
			super(message, "WebTransportError");
			this.source = options.source ?? "stream";
			this.streamErrorCode = options.streamErrorCode ?? null;
		}
	};
}

function check(ok: boolean, what: string): void {
	if (!ok) {
		process.stderr.write(`failed: ${what}\n`);
		process.exit(1);
	}
}

const macrotask = globalThis.setTimeout;
/** Run every microtask queued, and those they queue. */
const settle = (): Promise<void> => new Promise((resolve) => macrotask(resolve, 0));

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

/** `n` bytes, each distinct from its neighbours, starting at `from`. */
function pattern(n: number, from = 0): Uint8Array<ArrayBuffer> {
	return Uint8Array.from({ length: n }, (_, i) => (from + i * 7) & 0xff);
}

/** `parts` end to end. */
function joined(parts: readonly Uint8Array[]): Uint8Array<ArrayBuffer> {
	const all = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
	let at = 0;
	for (const p of parts) {
		all.set(p, at);
		at += p.length;
	}
	return all;
}

function same(a: Uint8Array, b: Uint8Array): boolean {
	return a.length === b.length && a.every((x, i) => x === b[i]);
}

/** Rust's `Ok` value of `result`, failing with `what` and its error otherwise. */
function ok<T>(result: std.Result<T, std.Str>, what: string): T {
	if (!result.ok) {
		check(false, `${what}: ${result.error}`);
		throw new Error("unreachable");
	}
	return result.value;
}

/** Rust's error of `result`, as a string, failing with `what` if it is `Ok`. */
function error<T>(result: std.Result<T, std.Str>, what: string): string {
	check(!result.ok, `${what} succeeded`);
	return result.ok ? "" : result.error.toString();
}

/** A stream of `chunks`, each enqueued as a pull asks, then closed. */
function source(chunks: readonly unknown[]): ReadableStream {
	let next = 0;
	return new ReadableStream(
		{
			pull(c) {
				if (next < chunks.length) c.enqueue(chunks[next++]);
				else c.close();
			},
		},
		{ highWaterMark: 0 },
	);
}

/** A byte stream (`type: "bytes"`, as `fetch().body` is) enqueuing each nonempty chunk of `chunks`. */
function byteSource(chunks: readonly Uint8Array[]): ReadableStream {
	const left = chunks.filter((c) => c.length > 0);
	return new ReadableStream({
		type: "bytes",
		pull(c) {
			const next = left.shift();
			if (next === undefined) c.close();
			else c.enqueue(next.slice());
		},
	});
}

/** A stream failing with `reason` once read. */
function failing(reason: unknown): ReadableStream {
	return new ReadableStream({
		pull(c) {
			c.error(reason);
		},
	});
}

/** A `WebTransportError` of a stream with `code`, as the runtime's constructor makes one. */
function streamError(message: string, code: number): WebTransportError {
	const made = (): WebTransportError => {
		const Make = globalThis.WebTransportError as unknown as new (...args: unknown[]) => WebTransportError;
		// The spec takes a message then the options, as Chromium once took one dictionary.
		for (const args of [[message, { source: "stream", streamErrorCode: code }], [{ message, streamErrorCode: code }]]) {
			try {
				const e = new Make(...args);
				if (e.streamErrorCode === code && e.message === message) return e;
			} catch {}
		}
		const e = new Make();
		Object.defineProperty(e, "message", { value: message });
		Object.defineProperty(e, "streamErrorCode", { value: code });
		return e;
	};
	return made();
}

/** The tokens the loaded module's runtime holds of a value, by scanning every one made so far. */
function live(): number[] {
	const top = rt.give(null);
	rt.dropToken(top);
	const held: number[] = [];
	for (let t = 1; t < top; t++) if (rt.find(t) !== undefined) held.push(t);
	return held;
}

const fs = process.getBuiltinModule("node:fs");
await host.load(fs.readFileSync(process.env.RUST2_WASM!));
const before = live();

// Bytes cross through a default reader into a buffer of any size, each chunk's bytes copied
// once, what the buffer cannot hold kept for the next read, and an empty chunk skipped.
const parts = [pattern(3), new Uint8Array(0), pattern(10, 1), pattern(1000, 2)];
const all = joined(parts);
for (const max of [1, 4, 4096]) {
	const read = ok(await host.readAll(source(parts), max), `the default read of ${max}`);
	check(same(read.slice(), all), `the default read of ${max} read other bytes`);
}

// A reader reads a byte stream too.
for (const max of [1, 7, 4096]) {
	const read = ok(await host.readAll(byteSource(parts), max), `the byte stream read of ${max}`);
	check(same(read.slice(), all), `the byte stream read of ${max} read other bytes`);
}

// A second reader of a locked stream is refused with the `TypeError` its lock throws.
check(host.lockTwice(source([])).toString().startsWith("type: "), "a locked stream took a second reader");

// A reader keeps each chunk whole, or yields each as an object of its class, and refuses a
// chunk of another type.
check(ok(await host.chunkLengths(source(parts)), "the chunks").join() === "3,0,10,1000", "the chunks lost their bounds");
check(error(await host.chunkLengths(source([pattern(1), "text"])), "a string chunk") === "chunk: no Uint8Array", "a string chunk");
check(error(await host.readAll(source([new ArrayBuffer(2)]), 8), "an ArrayBuffer chunk") === "chunk: no Uint8Array", "an ArrayBuffer chunk");
check(ok(await host.countItems(source([new Item(), new Item(), new Item()])), "the items") === 3, "the items miscounted");
check(error(await host.countItems(source([new Item(), new ReadableStream()])), "a stream chunk") === "chunk: no Item", "a stream for an Item");

// A stream's failure reaches Rust as its class, and the value it failed with is the same object.
const failures: [unknown, string][] = [
	[new TypeError("bad"), "type: bad"],
	[new DOMException("gone", "AbortError"), "abort: gone"],
	[new DOMException("late", "TimeoutError"), "other: late"],
	[streamError("reset", 7), "stream 7: reset"],
	["plain", "other: plain"],
	[42, "other: 42"],
];
{
	const session = streamError("ended", 0);
	Object.defineProperty(session, "source", { value: "session" });
	failures.push([session, "session: ended"]);
}
for (const [reason, said] of failures) {
	const got = error(await host.readAll(failing(reason), 8), said);
	check(got === said, `a stream failing with ${said} failed with ${got}`);
}
const failure = new Item();
const failedWith = await host.failedWith(failing(failure));
check(failedWith.ok && failedWith.value === failure, "the stream's reason is another object");

// Bytes cross to a writer chunk by chunk, each whole, then the stream closes; any value
// crosses as itself.
{
	const written: Uint8Array[] = [];
	let closed = false;
	const stream = new WritableStream<Uint8Array>({
		write(chunk) {
			check(chunk instanceof Uint8Array, "a written chunk is no Uint8Array");
			written.push(chunk);
		},
		close() {
			closed = true;
		},
	});
	ok(await host.writeAll(stream, all, 64), "the write");
	check(closed && !stream.locked, "the written stream stayed open or locked");
	check(written.every((c) => c.length <= 64) && written.length === Math.ceil(all.length / 64), `the write's chunks: ${written.map((c) => c.length)}`);
	check(same(joined(written), all), "the write wrote other bytes");
}
{
	const item = new Item();
	const written: unknown[] = [];
	const stream = new WritableStream({
		write(chunk) {
			written.push(chunk);
		},
	});
	ok(await host.writeItems(stream, item, 3), "the items' write");
	check(written.length === 3 && written.every((w) => w === item), "the written items are other objects");
}

// A write waits for `ready` while the stream pushes back, leaving the bytes the caller's,
// and close waits for every write.
{
	const written: Uint8Array[] = [];
	const finish: (() => void)[] = [];
	let closed = false;
	const stream = new WritableStream<Uint8Array>(
		{
			write(chunk) {
				written.push(chunk);
				return new Promise<void>((resolve) => finish.push(resolve));
			},
			close() {
				closed = true;
			},
		},
		{ highWaterMark: 1 },
	);
	const sink = ok(Sink.new(stream), "the sink");
	check(ok(await Sink.write(sink, pattern(4)), "the first write") === undefined, "the first write");
	await settle();
	const second = watch(Sink.write(sink, pattern(4, 9)));
	await settle();
	check(second.state === "pending" && written.length === 1, "a write ran while the stream pushed back");
	finish.shift()!();
	await settle();
	check(second.state !== "pending" && written.length === 2, "the write waited past ready");
	check(same(written[1]!, pattern(4, 9)), "the waiting write wrote other bytes");
	const closing = watch(Sink.close(sink));
	await settle();
	check(closing.state === "pending" && !closed, "the close ran before the last write finished");
	finish.shift()!();
	await settle();
	check(closed && closing.state !== "pending", "the close never finished");
	const after = await Sink.write(sink, pattern(1));
	check(error(after, "a write after close") === "closed", "a write after close");
	sink[Symbol.dispose]();
	check(!stream.locked, "the closed sink kept its lock");
}

// A write the stream fails errors it, which the next write returns, and a close after is the
// `TypeError` an errored stream's `close()` rejects with.
{
	const stream = new WritableStream({
		write() {
			throw new TypeError("full");
		},
	});
	const sink = ok(Sink.new(stream), "the failing sink");
	ok(await Sink.write(sink, pattern(2)), "the write the stream fails later");
	await settle();
	check(error(await Sink.write(sink, pattern(2)), "the next write") === "type: full", "the next write");
	const closeError = error(await Sink.close(sink), "the close");
	check(closeError.startsWith("type: "), `the close failed with ${closeError}`);
	sink[Symbol.dispose]();
}

// A read a cancelled call left in flight is the next call's: the chunk it resolves to is
// never lost, and what the next call's buffer cannot hold is the call after's.
for (const bytes of [false, true]) {
	let controller!: ReadableStreamDefaultController<Uint8Array> | ReadableByteStreamController;
	const stream = new ReadableStream({
		...(bytes ? { type: "bytes" as const } : {}),
		start(c: ReadableStreamDefaultController<Uint8Array> | ReadableByteStreamController) {
			controller = c;
		},
	} as UnderlyingDefaultSource<Uint8Array>);
	const chunks = ok(Chunks.new(stream), "the chunks");
	const abandoned = Chunks.read(chunks, 3);
	const seen = watch(abandoned);
	await settle();
	check(seen.state === "pending", "a read of an empty stream finished");
	abandoned.cancel();
	await settle();
	check(seen.state === "cancelled", `the cancelled read: ${String(seen.state)}`);
	controller.enqueue(pattern(3, 5));
	await settle();
	const first = ok(await Chunks.read(chunks, 2), "the read after the cancelled one");
	check(first !== undefined && same(first.slice(), pattern(3, 5).subarray(0, 2)), "the cancelled read's chunk was lost");
	const rest = ok(await Chunks.read(chunks, 8), "the rest");
	check(rest !== undefined && same(rest.slice(), pattern(3, 5).subarray(2)), "the chunk's rest was lost");
	controller.close();
	check(ok(await Chunks.read(chunks, 8), "the end") === undefined, "the closed stream read more");
	ok(await Chunks.closed(chunks), "the closed stream");
	chunks[Symbol.dispose]();
	check(!stream.locked, "the done reader kept its lock");
}

// Dropping a reader cancels its stream and releases its lock, though a read is in flight; a
// cancel passes its reason as the same object.
{
	const cancels: unknown[] = [];
	const stream = new ReadableStream({
		cancel(reason) {
			cancels.push(reason);
		},
	});
	const chunks = ok(Chunks.new(stream), "the dropped chunks");
	const pending = Chunks.read(chunks, 8);
	await settle();
	pending.cancel();
	await settle();
	chunks[Symbol.dispose]();
	await settle();
	check(cancels.length === 1 && cancels[0] === undefined && !stream.locked, `the dropped reader: ${cancels}, locked ${stream.locked}`);
	const reason = new Item();
	const cancelled = new ReadableStream({
		cancel(why) {
			cancels.push(why);
		},
	});
	Chunks.cancel(ok(Chunks.new(cancelled), "the cancelled chunks"), reason);
	await settle();
	check(cancels.length === 2 && cancels[1] === reason && !cancelled.locked, "the cancel's reason is another object");
}

// Dropping a writer closes its stream once it wrote what it queued, and releases its lock;
// an abort passes its reason as the same object.
{
	const events: unknown[] = [];
	const stream = new WritableStream({
		write(chunk) {
			events.push((chunk as Uint8Array).length);
		},
		close() {
			events.push("close");
		},
	});
	const sink = ok(Sink.new(stream), "the dropped sink");
	ok(await Sink.write(sink, pattern(5)), "the dropped sink's write");
	sink[Symbol.dispose]();
	await settle();
	check(events.join() === "5,close" && !stream.locked, `the dropped writer: ${events}, locked ${stream.locked}`);
	const reason = new Item();
	const aborted = new WritableStream({
		abort(why) {
			events.push(why);
		},
	});
	Sink.abort(ok(Sink.new(aborted), "the aborted sink"), reason);
	await settle();
	check(events.length === 3 && events[2] === reason && !aborted.locked, "the abort's reason is another object");
}

// No token outlives what held it.
await settle();
const after = live().filter((t) => !before.includes(t));
check(after.length === 0, `tokens outlived their readers and writers: ${after.map((t) => String(rt.find(t)))}`);

// Unloading the module with a read in flight fails its call and frees every token; the module
// loaded again reads anew.
{
	const stream = new ReadableStream();
	const chunks = ok(Chunks.new(stream), "the unloaded chunks");
	const unloading = watch(Chunks.read(chunks, 8));
	await settle();
	host.unload();
	await settle();
	check(unloading.state === "failed", `the unloaded read: ${String(unloading.state)}`);
	check(live().length === 0, "tokens outlived the unloaded module");
	await host.load(fs.readFileSync(process.env.RUST2_WASM!));
	check(same(ok(await host.readAll(source([pattern(2)]), 4), "the read after loading again").slice(), pattern(2)), "the module loaded again read other bytes");
}

process.stdout.write("ok\n");
