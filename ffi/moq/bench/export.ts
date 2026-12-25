// bench/export.c's cases through the generated TypeScript, so the two differ by what the
// binding and the engine add: all but the threaded ones, since JavaScript runs Rust on one
// thread. Each round runs twice, the first to warm the JIT. Each case prints its wall time
// and, on Node, the process's CPU time, its own threads included; a browser has no clock of
// that, so it prints NaN. Its arguments are the module's path, which bench/browser.ts's page
// serves in a browser, and on Node, moq/bench/hooks-node.c's addon, under SwoleSim
// for swole, which then counts one round. The Node-API program imports the eager
// addon and substitutes the native field round trip for Web's internal conversions.

import * as api from "./web/index.ts";
import * as BroadcastInfo from "./web/BroadcastInfo.ts";
import * as BroadcastProducer from "./web/BroadcastProducer.ts";
import * as ClockInstant from "./web/ClockInstant.ts";
import * as FrameFrame from "./web/FrameFrame.ts";
import * as glue from "./web/glue.ts";
import * as rt from "./web/rt.ts";
import * as FrameProducer from "./web/FrameProducer.ts";
import * as GroupConsumer from "./web/GroupConsumer.ts";
import * as GroupDemand from "./web/GroupDemand.ts";
import * as GroupFinished from "./web/GroupFinished.ts";
import * as GroupProducer from "./web/GroupProducer.ts";
import * as Timescale from "./web/Timescale.ts";
import * as Timestamp from "./web/Timestamp.ts";
import * as TrackConsumer from "./web/TrackConsumer.ts";
import * as TrackInfo from "./web/TrackInfo.ts";
import * as TrackProducer from "./web/TrackProducer.ts";
import * as TrackSubscriber from "./web/TrackSubscriber.ts";
import * as std from "@rust2/std";

// Node's globals, which the binding's types leave out; a browser's page supplies the first two.
declare const process: {
	readonly argv: string[];
	getBuiltinModule(id: "node:fs"): { readFileSync(path: string): Uint8Array<ArrayBuffer> };
	getBuiltinModule(id: "node:module"): { createRequire(from: string): (id: string) => Hooks };
	cpuUsage?(): { user: number; system: number };
};

/** moq/bench/hooks.h's functions, as the addon gives them. */
type Hooks = { init(bench: string): boolean; start(): void; stop(name: string): void };

/** A tenth under SwoleSim, which counts every call exactly. */
let groups = 10000;
const frames = 100;
let n = groups * frames;
const sizes = [100, 1024, 16384, 65536, 1048576];
/** Ready frame reads, across the payload sizes used in previous runs. */
const payloads = [16, 64, 100, 256, 1024, 4096, 16384, 65536, 262144, 1048576];

/** Wall and CPU nanoseconds: a point, or a span per call. */
type Span = { wall: number; cpu: number };

function now(): Span {
	const cpu = process.cpuUsage?.();
	return { wall: performance.now() * 1e6, cpu: cpu === undefined ? NaN : (cpu.user + cpu.system) * 1e3 };
}

/** Nanoseconds per call since `start`, over `calls` calls. */
function per(start: Span, calls = n): Span {
	const at = now();
	return { wall: (at.wall - start.wall) / calls, cpu: (at.cpu - start.cpu) / calls };
}

const addon = process.argv[3];
const hooks = addon === undefined ? undefined : process.getBuiltinModule("node:module").createRequire(import.meta.url)(addon);

// The Web benchmark receives its wasm module as argv[2]. The Node benchmark has a
// separate entry point and therefore never evaluates this branch.
if (process.argv[2] !== undefined) {
	const { readFileSync } = process.getBuiltinModule("node:fs");
	await api.load(readFileSync(process.argv[2]));
}

/**
 * The garbage collector, which `--expose-gc` exposes. Under SwoleSim each case starts with
 * it collected, so the collections a case makes depend on what the case allocates alone.
 */
const gc = (globalThis as { gc?: () => void }).gc;
let measured = false;

/** A case's start: now, and SwoleSim counting from here. */
function begin(): Span {
	if (measured) gc!();
	const start = now();
	hooks?.start();
	return start;
}

/** The case `name`'s nanoseconds per call since `start`, over `calls` calls. */
function end(start: Span, name: string, calls = n): Span {
	hooks?.stop(name);
	return per(start, calls);
}

/** What the loops sum, kept so the JIT cannot drop the calls. */
let sink = 0;

function ok<T, E>(r: std.Result<T, E>, what: string): T {
	if (!r.ok) throw new Error(`${what} failed`);
	return r.value;
}

function some<T>(v: T | undefined, what: string): T {
	if (v === undefined) throw new Error(`${what} returned none`);
	return v;
}

/** A group's end: finished, and its producer disposed. */
function finish(group: GroupProducer.GroupProducer): void {
	ok(GroupProducer.finish(group), "finish")[Symbol.dispose]();
	group[Symbol.dispose]();
}

/**
 * Groups are keyed by their start, which only moves forward on a track: each group starts at
 * its first frame's time, the next microsecond of the round.
 */
let micros = 0;

/** The next group's start, which its frames are stamped with too. */
function next(): Timestamp.Timestamp {
	return ok(Timestamp.fromMicros(micros++), "fromMicros");
}

function frameAt(timestamp: Timestamp.Timestamp, payload: std.Bytes): FrameFrame.FrameFrame {
	return { timestamp, payload, created };
}

/** Permits one side gives and the other waits for. */
class Permits {
	#queued = 0;
	#waiting: (() => void) | undefined;

	give(): void {
		const waiting = this.#waiting;
		this.#waiting = undefined;
		if (waiting === undefined) this.#queued++;
		else waiting();
	}

	take(): Promise<void> | undefined {
		if (this.#queued > 0) {
			this.#queued--;
			return undefined;
		}
		return new Promise((resolve) => (this.#waiting = resolve));
	}
}

/**
 * A timed track named `name` on `broadcast`. It caches every group written to it until it is
 * disposed, as the broadcast's pool, which nothing polls, evicts none, so each case that
 * writes groups writes them to a track of its own, disposed once it ends: a round holds one
 * case's frames at a time instead of every case's, about 2 GB.
 */
function createTrack(broadcast: BroadcastProducer.BroadcastProducer, name: string): TrackProducer.TrackProducer {
	const info = TrackInfo.withMaxAge(TrackInfo.withTimescale(TrackInfo.default(), Timescale.MICRO()), undefined);
	return some(BroadcastProducer.createTrack(broadcast, std.str(name), info), "createTrack");
}

/** A subscriber to `track`. */
async function subscribe(track: TrackProducer.TrackProducer): Promise<TrackSubscriber.TrackSubscriber> {
	const consumer = TrackProducer.consume(track);
	const subscriber = ok(await TrackConsumer.subscribe(consumer, undefined), "subscribe");
	consumer[Symbol.dispose]();
	return subscriber;
}

/**
 * Groups of 100 frames of `size` bytes written and each read back, its payload's first byte
 * touched, in about 64 MiB and at least 300 frames: megabytes a wall and a CPU second.
 */
async function throughput(broadcast: BroadcastProducer.BroadcastProducer, size: number): Promise<Span> {
	const count = Math.min(Math.max(Math.floor((64 << 20) / (size * frames)), 3), 2000);
	using frame = std.bytes(new Uint8Array(size));
	const track = createTrack(broadcast, `throughput[${size}]`);
	const subscriber = await subscribe(track);
	const start = begin();
	for (let g = 0; g < count; g++) {
		const at = next();
		const value = frameAt(at, frame);
		const group = ok(TrackProducer.appendGroup(track, value), "appendGroup");
		const reader = some(ok(await TrackSubscriber.recvGroup(subscriber), "recvGroup"), "recvGroup");
		for (let f = 0; f < frames; f++) {
			if (f !== 0) ok(GroupProducer.writeFrame(group, value), "writeFrame");
			const read = some(ok(await GroupConsumer.readFrame(reader), "readFrame"), "readFrame");
			sink += read.payload.at(0)!;
			read.payload[Symbol.dispose]();
		}
		reader[Symbol.dispose]();
		finish(group);
	}
	const ns = end(start, `throughput[${size}]`, count * frames * size);
	subscriber[Symbol.dispose]();
	track[Symbol.dispose]();
	return { wall: 1e3 / ns.wall, cpu: 1e3 / ns.cpu };
}

/** Open a reader, read the cached frame, and close the reader. */
async function readyRead(broadcast: BroadcastProducer.BroadcastProducer, size: number): Promise<Span> {
	const calls = Math.min(n, Math.max(1000, Math.floor((1 << 30) / size)));
	const name = `ready-read[${size}]`;
	using track = createTrack(broadcast, name);
	using group = ok(TrackProducer.appendGroup(track, frameAt(next(), std.bytes(new Uint8Array(size)))), "appendGroup");
	using finished = ok(GroupProducer.finish(group), "finish");
	const start = begin();
	for (let i = 0; i < calls; i++) {
		using reader = GroupFinished.consume(finished);
		const read = some(ok(await GroupConsumer.readFrame(reader), "readFrame"), "readFrame");
		sink += read.payload.at(0)!;
		read.payload[Symbol.dispose]();
	}
	return end(start, name, calls);
}

/** Transfer an owned frame through the generated writers, Rust's buf_clone and the readers.
 * Frame::new itself accepts a slice in the export, which would time a copy on the way in. */
function readBack(source: FrameFrame.FrameFrame): std.Bytes {
	const m = rt.enter();
	try {
		// Room for the timestamp, buffer and Instant in the Web frame.
		const p = rt.alloc(48, 8);
		glue.w_frame_Frame(p, source, true);
		rt.shareAll();
		return glue.r_frame_Frame(p, true).payload;
	} finally {
		rt.leave(m);
	}
}

/** Run the undisposed lends last so their budget cannot turn a later disposed row into copies. */
function recordFields(warm: boolean): Map<string, Span> {
	const out = new Map<string, Span>();
	const at = next();
	// Make room for the largest field and its input under the web memory budget.
	FrameFrame.new$(at, new Uint8Array(12 << 20)).payload[Symbol.dispose]();
	rt.fieldThreshold(0);
	const sources = payloads.map((size) => FrameFrame.new$(at, new Uint8Array(size)));
	if (!sources.every((f) => std.bytesIsLent(f.payload))) throw new Error("a field benchmark input was copied");
	for (const policy of ["copy", "lend", "copy-gc", "lend-gc"]) {
		if (warm && policy.endsWith("-gc")) continue;
		for (const source of sources) {
			const size = source.payload.length;
			const dispose = !policy.endsWith("-gc");
			const copy = policy.startsWith("copy");
			const name = `field-${policy}[${size}]`;
			const calls = Math.min(100000, Math.max(1000, Math.floor((64 << 20) / size)));
			rt.fieldThreshold(copy ? Infinity : 0);
			using probe = readBack(source);
			if (dispose && std.bytesIsLent(probe) === copy) throw new Error(`${name}: unexpected field policy`);
			const start = begin();
			for (let i = 0; i < calls; i++) {
				const payload = readBack(source);
				sink += payload.at(0)!;
				if (dispose) payload[Symbol.dispose]();
			}
			out.set(`field-${policy}:${size}`, end(start, name, calls));
		}
	}
	for (const source of sources) source.payload[Symbol.dispose]();
	rt.fieldThreshold();
	return out;
}

async function round(): Promise<Map<string, Span>> {
	const out = new Map<string, Span>();
	const broadcast = BroadcastInfo.produce(BroadcastInfo.new());
	let track = createTrack(broadcast, "bench");
	using frame = std.bytes(new Uint8Array(100));
	micros = 0;

	let start = begin();
	for (let i = 0; i < n; i++) {
		if (TrackProducer.isClosed(track)) sink++;
	}
	out.set("call", end(start, "call"));

	const demanded = ok(TrackProducer.appendGroup(track, frameAt(next(), std.bytes(new Uint8Array()))), "appendGroup");
	const demand = GroupProducer.demand(demanded);
	start = begin();
	for (let i = 0; i < n; i++) {
		sink += GroupDemand.start(demand) as number;
	}
	out.set("getter", end(start, "getter"));
	demand[Symbol.dispose]();
	finish(demanded);

	start = begin();
	for (let i = 0; i < n; i++) {
		if (TrackProducer.largest(track) !== undefined) sink++;
	}
	out.set("record", end(start, "record"));

	start = begin();
	for (let i = 0; i < n; i++) {
		// info lends its result. Match the C benchmark's owned return and free.
		TrackInfo.clone(TrackProducer.info(track))[Symbol.dispose]();
	}
	out.set("object", end(start, "object"));

	// Each frame stamped through a fresh timestamp, as a caller holding a number must.
	track[Symbol.dispose]();
	track = createTrack(broadcast, "stamped");
	start = begin();
	for (let g = 0; g < groups; g++) {
		const group = ok(TrackProducer.appendGroup(track, frameAt(next(), frame)), "appendGroup");
		for (let f = 1; f < frames; f++) {
			ok(GroupProducer.writeFrame(group, frameAt(next(), frame)), "writeFrame");
		}
		finish(group);
	}
	out.set("stamped", end(start, "stamped"));

	// One timestamp per group, every frame of it stamped alike.
	track[Symbol.dispose]();
	track = createTrack(broadcast, "write");
	start = begin();
	for (let g = 0; g < groups; g++) {
		const value = frameAt(next(), frame);
		const group = ok(TrackProducer.appendGroup(track, value), "appendGroup");
		for (let f = 1; f < frames; f++) {
			ok(GroupProducer.writeFrame(group, value), "writeFrame");
		}
		finish(group);
	}
	out.set("write", end(start, "write"));

	// Each frame written, then read through a call whose future is ready at its first poll,
	// so it never waits for a wake.
	track[Symbol.dispose]();
	track = createTrack(broadcast, "ready");
	let subscriber = await subscribe(track);
	let last: std.Bytes | undefined;
	start = begin();
	for (let g = 0; g < groups; g++) {
		const value = frameAt(next(), frame);
		const group = ok(TrackProducer.appendGroup(track, value), "appendGroup");
		const reader = some(ok(await TrackSubscriber.recvGroup(subscriber), "recvGroup"), "recvGroup");
		for (let f = 0; f < frames; f++) {
			if (f !== 0) ok(GroupProducer.writeFrame(group, value), "writeFrame");
			last?.[Symbol.dispose]();
			last = some(ok(await GroupConsumer.readFrame(reader), "readFrame"), "readFrame").payload;
		}
		reader[Symbol.dispose]();
		finish(group);
	}
	out.set("ready", end(start, "ready"));

	// One byte from the payload already returned with the last frame.
	start = begin();
	for (let i = 0; i < n; i++) {
		sink += last!.at(0)!;
	}
	out.set("payload-byte", end(start, "payload-byte"));
	last![Symbol.dispose]();

	// Each read's promise made before its frame is written, so its first poll pends, and the
	// write's wake polls it again on a microtask.
	subscriber[Symbol.dispose]();
	track[Symbol.dispose]();
	track = createTrack(broadcast, "woken");
	subscriber = await subscribe(track);
	start = begin();
	for (let g = 0; g < groups; g++) {
		const value = frameAt(next(), frame);
		using first = ok(TrackProducer.appendFrame(track, { size: frame.length, timestamp: value.timestamp }), "appendFrame");
		const reader = some(ok(await TrackSubscriber.recvGroup(subscriber), "recvGroup"), "recvGroup");
		const pending = GroupConsumer.readFrame(reader);
		ok(FrameProducer.write(first, frame), "write");
		const group = ok(FrameProducer.finish(first), "finish");
		some(ok(await pending, "readFrame"), "readFrame").payload[Symbol.dispose]();
		for (let f = 1; f < frames; f++) {
			const pending = GroupConsumer.readFrame(reader);
			ok(GroupProducer.writeFrame(group, value), "writeFrame");
			some(ok(await pending, "readFrame"), "readFrame").payload[Symbol.dispose]();
		}
		reader[Symbol.dispose]();
		finish(group);
	}
	out.set("woken", end(start, "woken"));

	// One writer and one reader; one outstanding permit bounds the stream.
	subscriber[Symbol.dispose]();
	track[Symbol.dispose]();
	track = createTrack(broadcast, "loop");
	subscriber = await subscribe(track);
	start = begin();
	const permits = new Permits();
	const writer = (async () => {
		for (let g = 0; g < groups; g++) {
			const value = frameAt(next(), frame);
			using first = ok(TrackProducer.appendFrame(track, { size: frame.length, timestamp: value.timestamp }), "appendFrame");
			await permits.take();
			ok(FrameProducer.write(first, frame), "write");
			const group = ok(FrameProducer.finish(first), "finish");
			for (let f = 1; f < frames; f++) {
				await permits.take();
				ok(GroupProducer.writeFrame(group, value), "writeFrame");
			}
			// The reader's acknowledgement of the group, before the next.
			await permits.take();
			finish(group);
		}
	})();
	for (let g = 0; g < groups; g++) {
		const reader = some(ok(await TrackSubscriber.recvGroup(subscriber), "recvGroup"), "recvGroup");
		for (let f = 0; f < frames; f++) {
			permits.give();
			some(ok(await GroupConsumer.readFrame(reader), "readFrame"), "readFrame").payload[Symbol.dispose]();
		}
		reader[Symbol.dispose]();
		permits.give();
	}
	await writer;
	out.set("loop", end(start, "loop"));
	subscriber[Symbol.dispose]();
	track[Symbol.dispose]();

	for (const size of sizes) out.set(`mbps:${size}`, await throughput(broadcast, size));

	for (const size of payloads) out.set(`ready-read:${size}`, await readyRead(broadcast, size));
	broadcast[Symbol.dispose]();
	return out;
}

/**
 * Under SwoleSim, the clock and random bytes the module's WASI imports read through the web
 * APIs: a clock that moves a microsecond each read, from a fixed origin, and the same bytes
 * every run. moq stamps each frame's arrival and keys its accounting by it, so a host clock
 * would make each count depend on how slowly SwoleSim ran the case and on the host's load.
 */
function replay(): void {
	let reads = 0;
	Object.defineProperty(performance, "now", { value: () => ++reads / 1000 });
	Object.defineProperty(performance, "timeOrigin", { value: Date.UTC(2026, 0, 1) });
	// xorshift32, from a fixed seed.
	let x = 0x9e3779b9;
	Object.defineProperty(crypto, "getRandomValues", {
		value: <T extends ArrayBufferView>(view: T): T => {
			const bytes = new Uint8Array(view.buffer, view.byteOffset, view.byteLength);
			for (let i = 0; i < bytes.length; i++) {
				x ^= x << 13;
				x ^= x >>> 17;
				x ^= x << 5;
				bytes[i] = x;
			}
			return view;
		},
	});
}

// Under SwoleSim, one round, which prints nothing: swole counts each case.
measured = hooks?.init("ffi/moq/bench/export.ts::ts") ?? false;
if (measured) replay();
const created = ClockInstant.ZERO();
if (measured) {
	if (gc === undefined) throw new Error("under SwoleSim, Node runs with --expose-gc");
	groups /= 10;
	n = groups * frames;
	await round();
} else {
	await round();
	for (const [key, value] of await round()) console.log(`${key}\t${value.wall}\t${value.cpu}`);
	// Undisposed field results can exhaust the web lending budget for the rest of the run.
	recordFields(true);
	for (const [key, value] of recordFields(false)) console.log(`${key}\t${value.wall}\t${value.cpu}`);
}
// Read once, so no engine drops the loops as dead.
if (sink === -1) console.log("");
