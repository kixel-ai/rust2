// bench/export.c's cases through the generated TypeScript, so the two differ by what the
// binding and the engine add: all but the threaded ones, since JavaScript runs Rust on one
// thread. Each round runs twice, the first to warm the JIT. Each case prints its wall time
// and, on Node, the process's CPU time, its own threads included; a browser has no clock of
// that, so it prints NaN. Its arguments are the module's path, which bench/browser.ts's page
// serves in a browser, and on Node, moq/bench/hooks-node.c's addon, under Valgrind
// for swole, which then counts one round. `just ffi bench` runs it over the Node binding's
// addon too, its imports and load rewritten.

import * as api from "./web/index.ts";
import * as BroadcastInfo from "./web/BroadcastInfo.ts";
import * as BroadcastProducer from "./web/BroadcastProducer.ts";
import * as FrameFrame from "./web/FrameFrame.ts";
import * as GroupConsumer from "./web/GroupConsumer.ts";
import * as GroupDemand from "./web/GroupDemand.ts";
import * as GroupProducer from "./web/GroupProducer.ts";
import * as SpikeBatch from "./web/SpikeBatch.ts";
import * as SpikeMapU32 from "./web/SpikeMapU32.ts";
import * as SpikeReader from "./web/SpikeReader.ts";
import * as SpikeVecU32 from "./web/SpikeVecU32.ts";
import * as SpikeVecU8 from "./web/SpikeVecU8.ts";
import * as Timescale from "./web/Timescale.ts";
import * as Timestamp from "./web/Timestamp.ts";
import * as TrackConsumer from "./web/TrackConsumer.ts";
import * as TrackInfo from "./web/TrackInfo.ts";
import * as TrackProducer from "./web/TrackProducer.ts";
import * as TrackSubscriber from "./web/TrackSubscriber.ts";
import type * as rt from "./web/rt.ts";

// Node's globals, which the binding's types leave out; a browser's page supplies the first two.
declare const process: {
	readonly argv: string[];
	getBuiltinModule(id: "node:fs"): { readFileSync(path: string): Uint8Array<ArrayBuffer> };
	getBuiltinModule(id: "node:module"): { createRequire(from: string): (id: string) => Hooks };
	cpuUsage?(): { user: number; system: number };
};

/** moq/bench/hooks.h's functions, as the addon gives them. */
type Hooks = { init(bench: string): boolean; start(): void; stop(name: string): void };

/** A tenth under Valgrind, which counts every call exactly. */
let groups = 10000;
const frames = 100;
let n = groups * frames;
const sizes = [100, 1024, 16384, 65536, 1048576];
/** The payload rows' sizes: those of throughput, and between them, where a copy's cost turns. */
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

/**
 * The garbage collector, which `--expose-gc` exposes. Under Valgrind each case starts with
 * it collected, so the collections a case makes depend on what the case allocates alone.
 */
const gc = (globalThis as { gc?: () => void }).gc;
let measured = false;

/** A case's start: now, and Valgrind counting from here. */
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

function ok<T, E>(r: rt.Result<T, E>, what: string): T {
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

/** A group of `track` starting at `at`. */
function append(track: TrackProducer.TrackProducer, at: Timestamp.Timestamp): GroupProducer.GroupProducer {
	return ok(TrackProducer.appendGroup(track, at), "appendGroup");
}

/** Permits one side gives and the other waits for, as Dart's stream of them. */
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
	const info = TrackInfo.withTimescale(TrackInfo.default(), Timescale.MICRO());
	return ok(BroadcastProducer.createTrack(broadcast, name, info), "createTrack");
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
	const frame = new Uint8Array(size);
	const track = createTrack(broadcast, `throughput[${size}]`);
	const subscriber = await subscribe(track);
	const start = begin();
	for (let g = 0; g < count; g++) {
		const at = next();
		const group = append(track, at);
		const reader = some(ok(await TrackSubscriber.recvGroup(subscriber), "recvGroup"), "recvGroup");
		for (let f = 0; f < frames; f++) {
			ok(GroupProducer.writeFrame(group, at, frame), "writeFrame");
			const read = some(ok(await GroupConsumer.readFrame(reader), "readFrame"), "readFrame");
			const bytes = FrameFrame.payloadGet(read);
			sink += bytes.at(0)!;
			bytes[Symbol.dispose]();
			read[Symbol.dispose]();
		}
		reader[Symbol.dispose]();
		finish(group);
	}
	const ns = end(start, `throughput[${size}]`, count * frames * size);
	subscriber[Symbol.dispose]();
	track[Symbol.dispose]();
	return { wall: 1e3 / ns.wall, cpu: 1e3 / ns.cpu };
}

/** `frame.payload` of one frame of `size` bytes, read many times, a byte of each touched. */
async function payload(broadcast: BroadcastProducer.BroadcastProducer, size: number): Promise<Span> {
	// A call a frame, at most a GiB of them copied.
	const calls = Math.min(n, Math.max(1000, Math.floor((1 << 30) / size)));
	const track = createTrack(broadcast, `payload[${size}]`);
	const subscriber = await subscribe(track);
	const at = next();
	const group = append(track, at);
	const reader = some(ok(await TrackSubscriber.recvGroup(subscriber), "recvGroup"), "recvGroup");
	ok(GroupProducer.writeFrame(group, at, new Uint8Array(size)), "writeFrame");
	const read = some(ok(await GroupConsumer.readFrame(reader), "readFrame"), "readFrame");
	reader[Symbol.dispose]();
	finish(group);
	subscriber[Symbol.dispose]();
	track[Symbol.dispose]();
	const start = begin();
	for (let i = 0; i < calls; i++) {
		const bytes = FrameFrame.payloadGet(read);
		sink += bytes.at(0)!;
		bytes[Symbol.dispose]();
	}
	const ns = end(start, `payload[${size}]`, calls);
	read[Symbol.dispose]();
	return ns;
}

async function round(): Promise<Map<string, Span>> {
	const out = new Map<string, Span>();
	const broadcast = BroadcastInfo.produce(BroadcastInfo.new());
	let track = createTrack(broadcast, "bench");
	const frame = new Uint8Array(100);
	micros = 0;

	let start = begin();
	for (let i = 0; i < n; i++) {
		if (TrackProducer.isClosed(track)) sink++;
	}
	out.set("call", end(start, "call"));

	const demanded = append(track, next());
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
		TrackProducer.info(track)[Symbol.dispose]();
	}
	out.set("object", end(start, "object"));

	// Each frame stamped through a fresh timestamp, as a caller holding a number must.
	track[Symbol.dispose]();
	track = createTrack(broadcast, "stamped");
	start = begin();
	for (let g = 0; g < groups; g++) {
		const group = append(track, ok(Timestamp.fromMicros(micros), "fromMicros"));
		for (let f = 0; f < frames; f++) {
			ok(GroupProducer.writeFrame(group, next(), frame), "writeFrame");
		}
		finish(group);
	}
	out.set("stamped", end(start, "stamped"));

	// One timestamp per group, every frame of it stamped alike.
	track[Symbol.dispose]();
	track = createTrack(broadcast, "write");
	start = begin();
	for (let g = 0; g < groups; g++) {
		const at = next();
		const group = append(track, at);
		for (let f = 0; f < frames; f++) {
			ok(GroupProducer.writeFrame(group, at, frame), "writeFrame");
		}
		finish(group);
	}
	out.set("write", end(start, "write"));

	// Each frame written, then read through a call whose future is ready at its first poll,
	// so it never waits for a wake.
	track[Symbol.dispose]();
	track = createTrack(broadcast, "ready");
	let subscriber = await subscribe(track);
	let last: FrameFrame.FrameFrame | undefined;
	start = begin();
	for (let g = 0; g < groups; g++) {
		const at = next();
		const group = append(track, at);
		const reader = some(ok(await TrackSubscriber.recvGroup(subscriber), "recvGroup"), "recvGroup");
		for (let f = 0; f < frames; f++) {
			ok(GroupProducer.writeFrame(group, at, frame), "writeFrame");
			last?.[Symbol.dispose]();
			last = some(ok(await GroupConsumer.readFrame(reader), "readFrame"), "readFrame");
		}
		reader[Symbol.dispose]();
		finish(group);
	}
	out.set("ready", end(start, "ready"));

	// Each read's promise made before its frame is written, so its first poll pends, and the
	// write's wake polls it again on a microtask.
	subscriber[Symbol.dispose]();
	track[Symbol.dispose]();
	track = createTrack(broadcast, "woken");
	subscriber = await subscribe(track);
	start = begin();
	for (let g = 0; g < groups; g++) {
		const at = next();
		const group = append(track, at);
		const reader = some(ok(await TrackSubscriber.recvGroup(subscriber), "recvGroup"), "recvGroup");
		for (let f = 0; f < frames; f++) {
			const pending = GroupConsumer.readFrame(reader);
			ok(GroupProducer.writeFrame(group, at, frame), "writeFrame");
			some(ok(await pending, "readFrame"), "readFrame")[Symbol.dispose]();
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
			const at = next();
			const group = append(track, at);
			for (let f = 0; f < frames; f++) {
				await permits.take();
				ok(GroupProducer.writeFrame(group, at, frame), "writeFrame");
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
			some(ok(await GroupConsumer.readFrame(reader), "readFrame"), "readFrame")[Symbol.dispose]();
		}
		reader[Symbol.dispose]();
		permits.give();
	}
	await writer;
	out.set("loop", end(start, "loop"));
	subscriber[Symbol.dispose]();
	track[Symbol.dispose]();

	for (const size of sizes) out.set(`mbps:${size}`, await throughput(broadcast, size));

	// The last frame's 100 bytes, handed to JavaScript, one of them read, and disposed.
	start = begin();
	for (let i = 0; i < n; i++) {
		const bytes = FrameFrame.payloadGet(last!);
		sink += bytes.at(0)!;
		bytes[Symbol.dispose]();
	}
	out.set("payload", end(start, "payload"));
	last![Symbol.dispose]();

	for (const size of payloads) out.set(`payload:${size}`, await payload(broadcast, size));
	broadcast[Symbol.dispose]();
	return out;
}

/** A u64 Rust returned, as a number while it is a safe integer. */
function num(x: number | rt.u64): number {
	return typeof x === "number" ? x : 0;
}

/**
 * bench/ffi/README.md's rs.* spike: each container as today's copied value, then as a handle
 * a newtype object stands in for, in ns per op, per element for the sized cases.
 */
async function spike(): Promise<Map<string, Span>> {
	const out = new Map<string, Span>();
	let sum = 0;

	const cur8: rt.Place<Uint8Array> = { v: new Uint8Array(0) };
	let start = begin();
	for (let i = 0; i < n; i++) {
		api.spikeFillU8(cur8, 100);
		sum += cur8.v[0]!;
	}
	out.set("rs:fill8:copy", end(start, "rs:fill8:copy"));
	const v8 = SpikeVecU8.new();
	start = begin();
	for (let i = 0; i < n; i++) {
		api.spikeFillU8In(v8, 100);
		sum += SpikeVecU8.get(v8, 0);
	}
	out.set("rs:fill8:handle", end(start, "rs:fill8:handle"));
	start = begin();
	for (let i = 0; i < n; i++) {
		api.spikeFillU8In(v8, 100);
		const bytes = SpikeVecU8.toVec(v8);
		sum += bytes.at(0)!;
		bytes[Symbol.dispose]();
	}
	out.set("rs:fill8:bulk", end(start, "rs:fill8:bulk"));
	v8[Symbol.dispose]();

	const cur32: rt.Place<Uint32Array> = { v: new Uint32Array(0) };
	start = begin();
	for (let i = 0; i < n; i++) {
		api.spikeFillU32(cur32, 100);
		sum += cur32.v[0]!;
	}
	out.set("rs:fill32:copy", end(start, "rs:fill32:copy"));
	const v32 = SpikeVecU32.new();
	start = begin();
	for (let i = 0; i < n; i++) {
		api.spikeFillU32In(v32, 100);
		sum += SpikeVecU32.get(v32, 0);
	}
	out.set("rs:fill32:handle", end(start, "rs:fill32:handle"));
	start = begin();
	for (let i = 0; i < n; i++) {
		api.spikeFillU32In(v32, 100);
		sum += SpikeVecU32.toVec(v32)[0]!;
	}
	out.set("rs:fill32:bulk", end(start, "rs:fill32:bulk"));
	v32[Symbol.dispose]();

	for (const len of [10, 100, 10000]) {
		const reps = Math.floor(n / len);
		const elems = reps * len;
		start = begin();
		for (let r = 0; r < reps; r++) {
			for (const x of api.spikeMakeU32(len)) sum += x;
		}
		out.set(`rs:iter:${len}:list`, end(start, `rs:iter:${len}:list`, elems));
		start = begin();
		for (let r = 0; r < reps; r++) {
			const h = api.spikeMakeU32Vec(len);
			const size = num(SpikeVecU32.len(h));
			for (let i = 0; i < size; i++) sum += SpikeVecU32.get(h, i);
			h[Symbol.dispose]();
		}
		out.set(`rs:iter:${len}:get`, end(start, `rs:iter:${len}:get`, elems));
		start = begin();
		for (let r = 0; r < reps; r++) {
			const h = api.spikeMakeU32Vec(len);
			for (const x of SpikeVecU32.toVec(h)) sum += x;
			h[Symbol.dispose]();
		}
		out.set(`rs:iter:${len}:bulk`, end(start, `rs:iter:${len}:bulk`, elems));
	}

	for (const len of [100, 10000]) {
		const reps = Math.floor(n / len);
		const elems = reps * len;
		start = begin();
		for (let r = 0; r < reps; r++) {
			const v: rt.Place<Uint32Array> = { v: api.spikeMakeU32(len) };
			api.spikeBumpU32(v);
			sum += num(api.spikeSumU32(v.v));
		}
		out.set(`rs:pass:vec:${len}:copy`, end(start, `rs:pass:vec:${len}:copy`, elems));
		start = begin();
		for (let r = 0; r < reps; r++) {
			const h = api.spikeMakeU32Vec(len);
			api.spikeBumpU32Vec(h);
			sum += num(api.spikeSumU32Vec(h));
			h[Symbol.dispose]();
		}
		out.set(`rs:pass:vec:${len}:handle`, end(start, `rs:pass:vec:${len}:handle`, elems));
		start = begin();
		for (let r = 0; r < reps; r++) {
			const m: rt.Place<[number, number][]> = { v: api.spikeMakeMap(len) };
			api.spikeBumpMap(m);
			sum += num(api.spikeSumMap(m.v));
		}
		out.set(`rs:pass:map:${len}:copy`, end(start, `rs:pass:map:${len}:copy`, elems));
		start = begin();
		for (let r = 0; r < reps; r++) {
			const h: SpikeMapU32.SpikeMapU32 = api.spikeMakeMapHandle(len);
			api.spikeBumpMapHandle(h);
			sum += num(api.spikeSumMapHandle(h));
			h[Symbol.dispose]();
		}
		out.set(`rs:pass:map:${len}:handle`, end(start, `rs:pass:map:${len}:handle`, elems));
	}

	const batches = Math.floor(n / 32);
	const frames = batches * 32;
	const reader = SpikeReader.new(100);
	start = begin();
	for (let b = 0; b < batches; b++) {
		for (const [, payload] of await SpikeReader.readBatch(reader, 32)) sum += payload[0]!;
	}
	out.set("rs:batch:owned", end(start, "rs:batch:owned", frames));
	const batch = SpikeBatch.new();
	start = begin();
	for (let b = 0; b < batches; b++) {
		await SpikeReader.readBatchInto(reader, batch, 32);
		const size = num(SpikeBatch.len(batch));
		for (let i = 0; i < size; i++) {
			SpikeBatch.timestamp(batch, i);
			const payload = SpikeBatch.payload(batch, i);
			sum += payload.at(0)!;
			payload[Symbol.dispose]();
		}
	}
	out.set("rs:batch:get", end(start, "rs:batch:get", frames));
	start = begin();
	for (let b = 0; b < batches; b++) {
		await SpikeReader.readBatchInto(reader, batch, 32);
		for (const [, payload] of SpikeBatch.toVec(batch)) sum += payload[0]!;
	}
	out.set("rs:batch:bulk", end(start, "rs:batch:bulk", frames));
	batch[Symbol.dispose]();
	reader[Symbol.dispose]();
	sink += sum;
	return out;
}

/**
 * Under Valgrind, the clock and random bytes the module's WASI imports read through the web
 * APIs: a clock that moves a microsecond each read, from a fixed origin, and the same bytes
 * every run. moq stamps each frame's arrival and keys its accounting by it, so a host clock
 * would make each count depend on how slowly Valgrind ran the case and on the host's load.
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

// Under Valgrind, one round, which prints nothing: swole counts each case.
measured = hooks?.init("ffi/moq/bench/export.ts::ts") ?? false;
if (measured) replay();
const { readFileSync } = process.getBuiltinModule("node:fs");
await api.load(readFileSync(process.argv[2]!));
if (measured) {
	if (gc === undefined) throw new Error("under Valgrind, Node runs with --expose-gc");
	groups /= 10;
	n = groups * frames;
	await round();
	await spike();
} else {
	await round();
	await spike();
	const rounds = await round();
	for (const [key, value] of await spike()) rounds.set(key, value);
	for (const [key, value] of rounds) console.log(`${key}\t${value.wall}\t${value.cpu}`);
}
// Read once, so no engine drops the loops as dead.
if (sink === -1) console.log("");
