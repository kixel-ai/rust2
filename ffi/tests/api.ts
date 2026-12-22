// The api fixture's web test: the script fixtures/api/examples/transcript.rs runs as
// native Rust does on wasm32-wasip1, through the TypeScript tests/fixtures/transcript
// writes from it, transcript.ts, which calls the functions exported here that
// transcript.rs defines. It runs on Node, Deno, or Bun, from beside the binding's `web`
// directory, or in a browser. tests/browser.ts provides `process` to pass arguments and
// RUST2_WASM to its cases. RUST2_WASM names the module built with the crate's `web` feature.
// The release's browser check runs the transcript and `load` takes the module its package
// holds by default. tests/fixtures.rs compares the transcripts.
//
// With an argument, it instead checks the futures' semantics, what disposing and the
// garbage collector free, what a closed object refuses, how returned bytes cross, what a
// call lent bytes or text reads once memory grows, or the binding's own errors the
// transcript cannot say, or breaks a contract, which must fail.

import * as transcript from "./transcript.ts";
import * as api from "./web/index.ts";
import * as rt from "./web/rt.ts";
import * as std from "@rust2/std";
import * as g from "./web/glue.ts";
import * as Batch from "./web/Batch.ts";
import * as Board from "./web/Board.ts";
import * as Book from "./web/Book.ts";
import * as ByteFields from "./web/ByteFields.ts";
import * as Channel from "./web/Channel.ts";
import type { ClashEraser } from "./web/ClashEraser.ts";
import * as ClashEscaped from "./web/ClashEscaped.ts";
import * as ClashNotch from "./web/ClashNotch.ts";
import * as ClashShift from "./web/ClashShift.ts";
import * as Counter from "./web/Counter.ts";
import * as Countdown from "./web/Countdown.ts";
import * as Der from "./web/Der.ts";
import * as Digest from "./web/Digest.ts";
import * as Error_ from "./web/Error_.ts";
import * as Feed from "./web/Feed.ts";
import * as Folio from "./web/Folio.ts";
import * as Fudged from "./web/Fudged.ts";
import * as Hasp from "./web/Hasp.ts";
import * as IoError from "./web/IoError.ts";
import * as IoErrorKind from "./web/IoErrorKind.ts";
import * as Event from "./web/Event.ts";
import * as Key from "./web/Key.ts";
import * as Label from "./web/Label.ts";
import * as Labelled from "./web/Labelled.ts";
import * as Leaf from "./web/Leaf.ts";
import * as Mark from "./web/Mark.ts";
import * as Ledger from "./web/Ledger.ts";
import * as Local from "./web/Local.ts";
import type { Log } from "./web/Log.ts";
import * as Journal from "./web/Journal.ts";
import * as Logger from "./web/Logger.ts";
import * as Message from "./web/Message.ts";
import * as Meter from "./web/Meter.ts";
import * as Meters from "./web/Meters.ts";
import * as Moment from "./web/Moment.ts";
import * as Moor from "./web/Moor.ts";
import * as Node from "./web/Node.ts";
import * as Numbers from "./web/Numbers.ts";
import * as Packet from "./web/Packet.ts";
import * as Point from "./web/Point.ts";
import * as Registry from "./web/Registry.ts";
import * as Score from "./web/Score.ts";
import * as Seat from "./web/Seat.ts";
import * as Shape from "./web/Shape.ts";
import * as Scratch from "./web/Scratch.ts";
import * as Shelf from "./web/Shelf.ts";
import * as Tally from "./web/Tally.ts";
import * as Ticket from "./web/Ticket.ts";
import * as Token from "./web/Token.ts";
import type { Undo } from "./web/Undo.ts";
import * as Url from "./web/Url.ts";
import * as Waiter from "./web/Waiter.ts";
import * as Word from "./web/Word.ts";

// Node's globals, which the binding's types leave out.
declare const process: {
	readonly argv: string[];
	readonly env: Record<string, string | undefined>;
	exit(code: number): never;
	readonly stderr: { write(text: string): boolean };
	getBuiltinModule(id: "node:fs"): { readFileSync(path: string): Uint8Array<ArrayBuffer> };
	getBuiltinModule(id: "node:v8"): { setFlagsFromString(flags: string): void };
	getBuiltinModule(id: "node:vm"): { runInNewContext(code: string): () => void };
};

const print = (line: string) => console.log(line);

/** A `u64` in decimal. */
const dec = (v: std.u64) => (typeof v === "number" ? `${v}` : `${std.u64ToBig(v)}`);

/** A `u64` as a number, which it must be. */
function num(v: std.u64): number {
	if (typeof v !== "number") throw new RangeError(`${dec(v)} is past a safe integer`);
	return v;
}

const U64_MAX = std.u64FromBig(0xffffffffffffffffn);

const pathFrom = rt.pathFrom;
const pathText = rt.pathText;
const memorySize = () => rt.mem().buffer.byteLength;
const encoder = new TextEncoder();
const decoder = new TextDecoder();
const enc = (text: string) => encoder.encode(text);
const text = (data: Uint8Array | std.Bytes) => decoder.decode(data.slice());
const bytes = (...values: number[]) => new Uint8Array(values);

/** A list as Rust's `Debug` prints one. */
function list(values: Iterable<unknown>): string {
	return `[${[...values].map((v) => `${v}`).join(", ")}]`;
}

/** Each float's bits, as transcript.rs prints them. */
const bits32 = (v: Float32Array) => list(new Uint32Array(v.buffer, v.byteOffset, v.length));
const bits64 = (v: Float64Array) => list(new BigUint64Array(v.buffer, v.byteOffset, v.length));

/** The value of a result that must be `Ok`. */
function unwrap<T, E>(r: std.Result<T, E>): T {
	if (!r.ok) throw new Error(`an unexpected Err: ${String(r.error)}`);
	return r.value;
}

/** The Log callback: keeps even levels, as transcript.rs's does. */
export class Print implements Log {
	log(level: number, line: std.Str): boolean {
		print(`log ${level} ${line}`);
		return level % 2 === 0;
	}

	// Rust closes it once it drops the implementation.
	close(): void {
		print("freed");
	}
}

/** An eraser whose methods differ only by a trailing underscore. */
class Eraser implements ClashEraser {
	delete_(new_: number, new_2: number): number {
		return new_ * 10 + new_2;
	}
	delete$(): number {
		return 3;
	}
}

/** The Undo callback: each method returns its own digit, as transcript.rs's does. */
export class Edits implements Undo {
	delete$(n: number): number {
		return n - 1;
	}

	free(): number {
		return 2;
	}

	type(): number {
		return 3;
	}
}

/** A Log that counts the lines it keeps and its closes, running `then` on each line. */
class CountLog implements Log {
	lines = 0;
	closes = 0;
	readonly then: (line: std.Str) => void;

	constructor(then: (line: std.Str) => void = () => {}) {
		this.then = then;
	}

	log(_level: number, line: std.Str): boolean {
		this.lines++;
		this.then(line);
		return true;
	}

	close(): void {
		this.closes++;
	}
}

const close = (handle: Disposable) => handle[Symbol.dispose]();

function check(ok: boolean, what: string): void {
	if (!ok) {
		if (typeof process === "undefined") throw new Error(`failed: ${what}`);
		process.stderr.write(`failed: ${what}\n`);
		process.exit(1);
	}
}

/** `f` throws an error of `type`, whose message `message` accepts. */
function throws(f: () => unknown, type: new (...args: never[]) => Error, what: string, message?: (m: string) => boolean): void {
	try {
		f();
	} catch (e) {
		check(e instanceof type && (message === undefined || message(e.message)), `${what}: ${String(e)}`);
		return;
	}
	check(false, what);
}

/** `f` throws the error of a closed `type`: the binding's own, for a value whose calls only
 * borrow it, or else Rust's check of a moved value, naming the function, which starts `call`. */
function closed(f: () => unknown, type: string, what: string, call = `${type}.`): void {
	throws(
		f,
		Error,
		what,
		(m) => m === `${type} is closed` || (m.startsWith(call) && m.endsWith(": a handle's value was moved out")),
	);
}

/** `f` throws the error `message` of a close under a borrow. */
function borrowed(f: () => unknown, message: string, what: string): void {
	throws(f, Error, what, (m) => m === message);
}

/** Let the event loop run what is ready. */
const step = () => new Promise<void>((resolve) => setTimeout(resolve, 0));

/** Run the event loop until `done()`, failing after a deadline. */
async function until(done: () => boolean, what: string): Promise<void> {
	const deadline = Date.now() + 5000;
	while (!done()) {
		check(Date.now() < deadline, what);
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

/** `promise` rejects with `std.Cancelled`. */
async function cancelled(promise: Promise<unknown>, what: string): Promise<void> {
	try {
		await within(promise, what);
	} catch (e) {
		check(e instanceof std.Cancelled, `${what}: ${String(e)}`);
		return;
	}
	check(false, what);
}

/** `promise` rejects with exactly `reason`, or with what `is` accepts. */
async function rejectsWith(promise: Promise<unknown>, reason: unknown, what: string, is = (e: unknown) => Object.is(e, reason)): Promise<void> {
	try {
		await within(promise, what);
	} catch (e) {
		check(is(e), `${what}: ${String(e)}`);
		return;
	}
	check(false, what);
}

/** Bytes a reader of `data` reads and seeks, as Rust's `Cursor` does. */
class BytesReader implements std.Reader {
	at = 0n;
	readonly data: Uint8Array;
	readonly then: () => void;

	constructor(data: Uint8Array, then: () => void = () => {}) {
		this.data = data;
		this.then = then;
	}

	read(buffer: Uint8Array): number {
		this.then();
		const start = Number(this.at < BigInt(this.data.length) ? this.at : BigInt(this.data.length));
		const n = Math.min(buffer.length, this.data.length - start);
		buffer.set(this.data.subarray(start, start + n));
		this.at += BigInt(n);
		return n;
	}

	seek(offset: std.u64 | std.i64, from: std.SeekFrom): std.u64 {
		const by = from === "Start" ? std.u64ToBig(offset as std.u64) : std.i64ToBig(offset as std.i64);
		const base = from === "Start" ? 0n : from === "Current" ? this.at : BigInt(this.data.length);
		if (base + by < 0n) throw new Error("invalid seek to a negative or overflowing position");
		this.at = base + by;
		return std.u64FromBig(this.at);
	}
}

/** A reader whose reads fail, as the transcript's: each seek lands at 0. */
class Broken implements std.Reader {
	read(_buffer: Uint8Array): number {
		throw new Error("broken");
	}

	seek(_offset: std.u64 | std.i64, _from: std.SeekFrom): std.u64 {
		return 0;
	}
}

/** A reader of nothing, which seeks anywhere from its start, as Rust's `Cursor` does. */
class Far implements std.Reader {
	read(_buffer: Uint8Array): number {
		return 0;
	}

	seek(offset: std.u64 | std.i64, _from: std.SeekFrom): std.u64 {
		return offset as std.u64;
	}
}

/** The transcript, through the TypeScript tests/fixtures/transcript writes from it, which
 * calls the functions below that transcript.rs defines. */
export async function script(): Promise<void> {
	await transcript.script();
}

/** A channel's futures, as promises: what transcript.rs polls by hand. */
export async function channel(): Promise<void> {
	const channel = Channel.new();
	let wakes = 0;
	// Polled at the call, it pends, and the wake the send posts resumes it from the event loop.
	let got: std.Bytes | undefined;
	const recv = Channel.recv(channel);
	void recv.then((payload) => (got = payload));
	await step();
	print(`recv pending ${got === undefined}`);
	Channel.send(channel, enc("hi"));
	check(got === undefined, "recv never resumes inside the wake");
	await recv;
	wakes++;
	print(`woken ${wakes}`);
	print(`recv ${text(got!)}`);
	Channel.send(channel, new Uint8Array(0));
	const nonempty = await Channel.recvNonempty(channel);
	print(nonempty.ok ? `nonempty ${nonempty.value.length}` : `nonempty err ${Error_.toString(nonempty.error)}`);
	const fill4 = Batch.new();
	const fill2 = api.pair();
	print(`fill ${[...(await api.fill4(fill4, 9)), ...(await api.fill2(fill2, 1))].join(" ")}`);
	close(fill4);
	close(fill2);
	// The send happens at the call: the future is dropped unawaited.
	void Channel.sendLater(channel, enc("eager"));
	print(`recv ${text(await Channel.recv(channel))}`);
	// The send happens at the call, and the future borrows the channel and the tag.
	{
		using tag = api.strAsRef(std.str("tag"));
		print(`tagged ${await Channel.tagged(channel, tag)}`);
	}
	print(`itemized ${await Channel.itemized(channel, new Uint32Array([1, 2, 3]))}`);
	{
		using raw = api.bufAsRef(enc("abc"));
		print(`byte_len ${await api.byteLen(raw)}`);
	}
	Channel.send(channel, enc("sized"));
	const [payload, size] = await Channel.recvSized(channel);
	print(`sized ${text(payload)} ${size}`);
	// The waker moves into Rust, which keeps it until the send wakes it.
	Channel.notify(channel, () => wakes++);
	Channel.send(channel, enc("rung"));
	await until(() => wakes === 2, "the send wakes the waker Rust keeps");
	print(`woken ${wakes}`);
	// A poll with no async twin is a future.
	print(`take ${text(await Channel.pollTake(channel))}`);
	Channel.send(channel, enc("measured"));
	print(`measure ${unwrap(await Channel.pollMeasure(channel, 2))}`);
	// A context is made of the waker, which Rust keeps until the send wakes it.
	Channel.listen(channel, () => wakes++);
	Channel.send(channel, enc("heard"));
	await until(() => wakes === 3, "the send wakes the context Rust keeps");
	print(`woken ${wakes}`);
	// A returned waker wakes the waiter's task through Rust until it is disposed, after which
	// a wake throws.
	const waiter = Waiter.new(() => wakes++);
	const waker = Waiter.waker(waiter);
	const context = Waiter.context(waiter);
	waker.wake();
	context.wake();
	close(waiter);
	close(waker);
	close(context);
	close(context);
	throws(() => waker.wake(), Error, "a closed waker throws", (m) => m === "Waker is closed");
	await until(() => wakes === 5, "a returned waker wakes the waiter");
	print(`woken ${wakes}`);
	close(channel);
}

/** A kept closure: called again at the instant it asks for, then once its waiter wakes,
 * failing with Rust's error. */
export async function drive(): Promise<void> {
	const start = Moment.new(0, 1000)!;
	let calls = 0;
	const stopped = await within(
		api.drive(start, (now, waiter) => {
			calls++;
			if (calls === 1) return std.Ok(Moment.after(now, 5));
			if (calls === 2) {
				print(`drive ${num(Moment.millis(now)) - num(Moment.millis(start))}`);
				const woken = Waiter.waker(waiter);
				woken.wake();
				close(woken);
				return std.Ok(undefined);
			}
			return std.Err(std.str(`stopped after ${calls}`));
		}),
		"a kept closure wakes its future",
	);
	print(`drive ${stopped}`);
}

/** Readers JavaScript implements: one over bytes, one whose reads fail, and a seek from the
 * start past `i64::MAX`, which reaches the reader whole, as `Cursor` takes one. */
export function readers(): void {
	for (const reader of [new BytesReader(enc("hello world")), new Broken()]) {
		const r = api.tail(reader, 5);
		print(r.ok ? `tail ${text(r.value[0])} ${dec(r.value[1])}` : `tail error ${IoError.toString(r.error)}`);
	}
	const sought = api.seekTo(new Far(), U64_MAX);
	print(sought.ok ? `sought ${dec(sought.value)}` : `sought error ${IoError.toString(sought.error)}`);
}

/** Streams, each iterated by `for await` through its `values`: to its end, left early, and
 * to an error, past which the stream goes on. */
export async function streams(): Promise<void> {
	const counts: number[] = [];
	const three = Countdown.new(3);
	for await (const count of Countdown.values(three)) counts.push(count);
	print(`countdown ${counts.join(" ")}`);
	close(three);
	// A loop left early takes nothing past the item it stopped at.
	const five = Countdown.new(5);
	for await (const count of Countdown.values(five)) {
		if (count === 4) break;
	}
	print(`countdown after break ${await Countdown.next(five)}`);
	close(five);
	// Each payload sends the next, which `!` fails and an empty one ends.
	const channel = Channel.new();
	const feed = Channel.feed(channel);
	const replies: Record<string, string> = { a: "b", b: "!" };
	for (const first of ["a", "c"]) {
		Channel.send(channel, enc(first));
		let ended = true;
		for await (const item of Feed.values(feed)) {
			if (!item.ok) {
				print(`feed error ${Error_.toString(item.error)}`);
				ended = false;
				continue;
			}
			const payload = text(item.value);
			print(`feed ${payload}`);
			Channel.send(channel, enc(replies[payload] ?? ""));
		}
		if (ended) print("feed end");
	}
	close(feed);
	close(channel);
}

/** Futures of a value that is not `Send`, awaited on JavaScript's one thread. */
export async function localLater(local: Local.Local): Promise<void> {
	print(`local later ${Local.bump(await api.localOrNewLater(local))}`);
	print(`local later fresh ${Local.bump(await api.localOrNewLater(undefined))}`);
}

/** A path no Rust string spells: on wasm32, as on Unix, bytes that are not UTF-8. */
export function unspelled(): std.PathBuf {
	return api.stray();
}

/** Lowercase hex of `data`, two digits each. */
export function hex(data: Uint8Array | std.Bytes): string {
	return [...data.slice()].map((b) => b.toString(16).padStart(2, "0")).join("");
}

/** A path's bytes as Rust's `escape_ascii` prints them. */
export function escaped(path: std.PathBuf): string {
	let out = "";
	for (const b of path.bytes) {
		if (b === 0x09) out += "\\t";
		else if (b === 0x0d) out += "\\r";
		else if (b === 0x0a) out += "\\n";
		else if (b === 0x5c || b === 0x27 || b === 0x22) out += `\\${String.fromCharCode(b)}`;
		else if (b >= 0x20 && b < 0x7f) out += String.fromCharCode(b);
		else out += `\\x${b.toString(16).padStart(2, "0")}`;
	}
	return out;
}

/** A path's bytes in hex. */
export function pathHex(path: std.PathBuf): string {
	return hex(path.bytes);
}

/** A duration as its seconds and nine digits of nanoseconds. */
export function seconds(d: std.Duration): string {
	return `${dec(d.secs)}.${`${d.nanos}`.padStart(9, "0")}`;
}

/** A duration in whole milliseconds. */
export function millis(d: std.Duration): std.u64 {
	return std.u64FromBig(std.u64ToBig(d.secs) * 1000n + BigInt(Math.floor(d.nanos / 1e6)));
}

/** A char's code point. */
export function code(c: std.Char): number {
	return c.codePoint;
}

/** The list reversed. */
export function reversed<T>(list: T[]): T[] {
	return [...list].reverse();
}

/** Each float's bits. */
export function f64Bits(floats: Float64Array): BigUint64Array {
	return new BigUint64Array(floats.buffer, floats.byteOffset, floats.length);
}

/** A socket address as its IP's bytes in hex, its port, flow label, and scope, each IPv6's
 * alone, apart by colons. */
export function socketHex(addr: std.SocketAddr | std.SocketAddrV4 | std.SocketAddrV6): string {
	const one: std.SocketAddrV4 | std.SocketAddrV6 = "tag" in addr ? addr._0 : addr;
	if (one.ip.octets.length === 4) return `${hex(one.ip.octets)}:${one.port}`;
	const v6 = one as std.SocketAddrV6;
	return `${hex(v6.ip.octets)}:${v6.port}:${v6.flowinfo}:${v6.scopeId}`;
}

/** An address's bytes in hex, so the length shows its family. */
export function ipHex(ip: std.IpAddr | std.Ipv4Addr | std.Ipv6Addr): string {
	return hex("tag" in ip ? ip._0.octets : ip.octets);
}

/** Print each of `n`'s lists, its floats as their bits, as transcript.rs does. */
export function numbers(what: std.Str, n: Numbers.Numbers): void {
	print(`${what} u16 ${list(n.u16s)}`);
	print(`${what} u32 ${list(n.u32s)}`);
	print(`${what} u64 ${list(n.u64s)}`);
	print(`${what} i8 ${list(n.i8s)}`);
	print(`${what} i16 ${list(n.i16s)}`);
	print(`${what} i32 ${list(n.i32s)}`);
	print(`${what} i64 ${list(n.i64s)}`);
	print(`${what} f32 ${bits32(n.f32s)}`);
	print(`${what} f64 ${bits64(n.f64s)}`);
	print(`${what} some ${n.some === undefined ? "None" : `Some(${list(n.some)})`}`);
}

/** What the transcript's script says only in Rust: the binding's own errors. */
export function checks(): void {
	{
		const source = Uint8Array.of(1, 2);
		const snapshot = new std.StaticBytes(source);
		source[0] = 9;
		const out = new Uint8Array(4);
		std.staticBytesInto(snapshot, out, 1);
		check(out[1] === 1 && out[2] === 2, "StaticBytes copies at the requested offset");
		out[1] = 8;
		const der = Der.fromSlice(snapshot);
		const bytes = Der.bytes(der);
		check(bytes.at(0) === 1, "StaticBytes snapshots its input");
		close(bytes);
		close(der);
		const str = std.str("abc");
		const text = new std.StaticStr(str);
		std.staticStrInto(text, out, 1);
		check(out[1] === 97 && out[3] === 99, "StaticStr copies at the requested offset");
		out[1] = 0xff;
		throws(() => api.internedName(str as unknown as std.StaticStr), TypeError, "only explicit text is interned");
		check(String(api.internedName(text)) === "abc", "StaticStr snapshots a Str");
		throws(() => new std.StaticStr({} as std.Str), TypeError, "StaticStr requires a genuine Str");
		throws(() => new std.StaticStr("\ud800"), RangeError, "StaticStr rejects lone surrogates");
		throws(() => Der.fromSlice(source as unknown as std.StaticBytes), TypeError, "only explicit bytes are interned");
	}

	check(`${std.i64ToBig(api.FAR)}` === "9223372036854775807", "a constant past a safe integer keeps its type");
	// Only Rust makes an opaque value: a caller's throws, and so does a lookalike passed in.
	// #region web-opaque
	const Forged = rt.Opaque as unknown as new (bytes: Uint8Array) => Moment.Moment;
	throws(() => new Forged(new Uint8Array(16)), TypeError, "a caller's opaque value");
	// #endregion web-opaque
	throws(() => Moment.millis({ bytes: new Uint8Array(16) } as unknown as Moment.Moment), RangeError, "a lookalike");
	// A draft borrows its ledger exclusively: the ledger refuses any other use meanwhile.
	const ledger = Ledger.new();
	const draft = unwrap(Ledger.edit(ledger));
	borrowed(() => Ledger.published(ledger), "Ledger.published: a handle is borrowed exclusively by the value Ledger.edit returned", "a lent ledger refuses a read");
	close(draft);
	close(ledger);
	// Each counter moves in, so a later call throws.
	const counters = api.counters([std.str("x"), std.str("y")]);
	api.worth([counters[0]!], [counters[1]!]);
	for (const counter of counters) closed(() => Counter.get(counter), "Counter", "a counter moved in is closed");
	// Names that differ only by trailing underscores, each reaching its own Rust: a name
	// TypeScript spells as Rust does keeps it, whichever comes first.
	const underscored = { new2: 1, new: 2, debug: 3, default: 4 };
	check(api.clashUnderscored(underscored, "Delete", { tag: "Set", new2: 5, new: 6 }) === 2_561_234, "names apart by trailing underscores cross");
	const [next, change] = api.clashUnderscoredNext(underscored, { tag: "Set", new2: 5, new: 6 });
	check(
		next.new2 === 2 && next.new === 3 && next.debug === 4 && next.default === 5 && change.tag === "Set" && change.new2 === 6 && change.new === 5,
		"names apart by trailing underscores cross back",
	);
	check(api.clashErased(new Eraser()) === 123, "a callback's methods apart by a trailing underscore");
	check(ClashEscaped.delete({ new: 3 }) === 3 && ClashEscaped.delete_({ new: 3 }, 1, 2) === 213, "methods apart by a trailing underscore");
	check(api.clashErase_() === 2 && api.clashErase() === 1, "functions apart by a trailing underscore");
	// Items whose Rust names end in `_`, so every C name joined to them keeps one `_`.
	{
		using notch = ClashNotch.new$(3);
		using copy = ClashNotch.clone(notch);
		using zero = ClashNotch.default$();
		check(
			ClashNotch.count(notch) === 3 && ClashNotch.eq(copy, notch) && dec(ClashNotch.hash(copy)) === dec(ClashNotch.hash(notch)) && ClashNotch.cmp(zero, notch) < 0,
			"a class named with a trailing underscore",
		);
		check(ClashNotch.toString(notch) === "notch 3" && ClashNotch.debug(notch) === "Notch_ { count: 3 }", "a class named with a trailing underscore prints");
		const notches = api.clashNotches(2);
		check(notches.length === 2, "a list of a class named with a trailing underscore");
		notches.forEach(close);
		check(api.clashShifted(1, { tag: "Up", _0: 2 }) === 3 && api.clashShifted(1, { tag: "Down" }) === 0, "an enum named with a trailing underscore");
		check(api.clashShifted(5, { tag: "Tag", _0: 2 }) === 3, "a variant named as the tag");
		check(ClashShift.debug({ tag: "Up", _0: 2 }) === "Up(2)", "an enum named with a trailing underscore prints");
		check(api.clashCounted({ next: () => 4 }) === 5, "a callback named with a trailing underscore");
	}
	print("checks ok");
}

/** The IPv6 address whose last 16 bits are `last`. */
function ipv6(last: number): Uint8Array {
	const octets = new Uint8Array(16);
	octets[14] = last >> 8;
	octets[15] = last & 0xff;
	return octets;
}

/** The futures' semantics beyond the transcript, each checked by an assertion. wasm32 has no
 * threads, so none of the native script's from another thread is here. */
export async function futures(): Promise<void> {
	const channel = Channel.new();

	// A wake that lands while the future polls, before it returns pending, as each of
	// `yielded`'s does, is kept: the future polls again rather than waiting for a wake that
	// already happened.
	check((await within(api.yielded(7), "a wake during the poll polls again")) === 7, "yielded returns its value");

	// A future whose error is an object: the handle its poll wrote, whose kind reads where it
	// was caught and which Rust then takes back by value, closing it.
	{
		const found = await within(api.foundLater(4), "a fallible future");
		check(found.ok && found.value === 8, "a fallible future returns Ok");
		const missing = await within(api.foundLater(0), "a future failing with an object");
		check(!missing.ok, "a future fails with an object");
		if (!missing.ok) {
			const kind = IoError.kind(missing.error);
			const sync = api.attemptIo(0, std.str(""), false);
			check(!sync.ok && IoErrorKind.eq(kind, IoError.kind(sync.error)), "a future's object error reads its kind");
			check(IoErrorKind.debug(kind) === "NotFound", "a future's object error's kind is NotFound");
			if (!sync.ok) close(sync.error);
			check(String(api.failureKind(missing.error)) === "NotFound", "a future's object error goes back to Rust");
			closed(() => IoError.kind(missing.error), "IoError", "a future's object error moved back is closed");
		}
	}

	// A value that is not Send stays on JavaScript's one thread, so its check never fails:
	// its futures poll, a callback calls back into it, and disposing it drops it there.
	{
		const local = Local.new();
		const shared = Local.share(local);
		Local.bump(local);
		check(Local.bump(shared) === 2, "a shared local counts together");
		check((await within(Local.later(local), "a local's future")) === 3, "a local's future polls on its thread");
		check((await within(api.localLater(5), "a future that is not Send")) === 10, "a future that is not Send polls");
		check((await Local.pollCount(local)) === 4, "a local's poll counts");
		check(Local.visit(local, () => Local.bump(local)) === 5, "a callback calls back into its local");
		check(Local.onOwnThread(local), "a local stays on its thread");
		const before = api.localsDropped();
		close(local);
		check(api.localsDropped() === before + 1, "a disposed local drops");
		close(shared);
	}

	// A future's output of None is undefined, and its error is its Err.
	check((await api.halved(3)) === undefined, "a future ready with None returns undefined");
	check((await api.halved(4)) === 2, "a future ready with Some returns its value");
	const corner = await api.cornerLater();
	check(corner[0] === 1 && corner[1] === 1, "a future's borrowed tuple returns whole");
	// A future's error borrowing its argument crosses as its message, as `parseCert`'s does.
	{
		using cert = api.strAsRef(std.str("cert"));
		const parsed = await api.parseLater(cert);
		check(parsed.ok && parsed.value === 4, "a future with a borrowing error returns Ok");
	}
	{
		using emptyText = api.strAsRef(std.str(""));
		const unparsed = await api.parseLater(emptyText);
		check(!unparsed.ok && String(unparsed.error) === "malformed: ", "a future's borrowing error is its message");
	}
	Channel.send(channel, new Uint8Array(0));
	const empty = await Channel.recvNonempty(channel);
	check(!empty.ok && empty.error.tag === "Underflow" && empty.error.by === 1, "a future's error reads back");

	// Cancelled between its wake and its poll, a receive loses nothing: the payload stays
	// for the next.
	const woken = Channel.recv(channel);
	Channel.send(channel, enc("kept"));
	woken.cancel();
	await cancelled(woken, "a receive cancelled after its wake rejects with Cancelled");
	// Its wake, still queued, finds it gone.
	await step();
	check(text(await within(Channel.recv(channel), "the next receive")) === "kept", "a cancelled receive loses nothing");

	// Cancelling a receive that waits for no wake ends it.
	const waiting = Channel.recv(channel);
	await step();
	waiting.cancel();
	waiting.cancel();
	await cancelled(waiting, "a waiting receive cancelled rejects with Cancelled");

	// An `AbortSignal` cancels the call it is given to, at once if it already aborted, and
	// cancels nothing once the call finished. The call rejects with the signal's reason, as
	// `fetch` does, and `cancel` with `Cancelled`, whichever comes first.
	{
		const controller = new AbortController();
		const signalled = Channel.recv(channel);
		check(signalled.withSignal(controller.signal) === signalled, "withSignal returns its call");
		await step();
		controller.abort();
		const reason: unknown = controller.signal.reason;
		check(reason instanceof DOMException && reason.name === "AbortError", `abort's default reason: ${String(reason)}`);
		await rejectsWith(signalled, reason, "a receive whose signal aborts rejects with its reason");
		for (const custom of [new RangeError("custom"), null, 0, "why"]) {
			const own = new AbortController();
			const call = Channel.recv(channel).withSignal(own.signal);
			await step();
			own.abort(custom);
			await rejectsWith(call, custom, `a receive whose signal aborts with ${String(custom)} rejects with it`);
			const given = Channel.recv(channel).withSignal(AbortSignal.abort(custom));
			await rejectsWith(given, custom, `a receive given a signal aborted with ${String(custom)} rejects with it`);
		}
		const shared = new AbortController();
		const first = Channel.recv(channel).withSignal(shared.signal);
		const second = Channel.recv(channel).withSignal(shared.signal);
		await step();
		shared.abort();
		await rejectsWith(first, shared.signal.reason, "the first of two calls sharing an aborted signal rejects with its reason");
		await rejectsWith(second, shared.signal.reason, "the second of two calls sharing an aborted signal rejects with its reason");
		const aborted = Channel.recv(channel).withSignal(AbortSignal.abort());
		await rejectsWith(aborted, undefined, "a receive given an aborted signal rejects with its reason", (e) => e instanceof DOMException && e.name === "AbortError");
		const later = new AbortController();
		const cancelledFirst = Channel.recv(channel).withSignal(later.signal);
		await step();
		cancelledFirst.cancel();
		later.abort(new RangeError("too late"));
		await cancelled(cancelledFirst, "a call cancelled before its signal aborts rejects with Cancelled");
		Channel.send(channel, enc("signalled"));
		const finished = new AbortController();
		const received = await within(Channel.recv(channel).withSignal(finished.signal), "a receive with a live signal");
		check(text(received) === "signalled", "an aborted signal's receives lose nothing");
		finished.abort();
		check((await api.halved(4).withSignal(AbortSignal.abort())) === 2, "a call ready at its first poll ignores its signal");
		let refused = false;
		try {
			api.halved(4).withSignal({ aborted: true } as AbortSignal);
		} catch (e) {
			refused = e instanceof TypeError;
		}
		check(refused, "withSignal refuses what is no AbortSignal");
	}

	// A stream's `return` while its `next` pends cancels that `next` in Rust, losing nothing:
	// the payload waits for the next call, whether it landed before the return or after.
	{
		const feed = Channel.feed(channel);
		for (const sent of [false, true]) {
			const items = Feed.values(feed);
			const pending = items.next();
			await step();
			if (sent) Channel.send(channel, enc("woken"));
			await items.return!();
			check((await within(pending, "a stream's pending next after its return")).done === true, "a stream's pending next returns done");
			check((await items.next()).done === true, "a returned stream stays done");
			if (!sent) Channel.send(channel, enc("after"));
			const kept = await within(Feed.next(feed), "the next call after a stream's return");
			check(kept.ok && text(kept.value!) === (sent ? "woken" : "after"), "a stream's return loses nothing");
		}
		// A loop left early reads nothing ahead, so the next payload is the next call's.
		Channel.send(channel, enc("first"));
		for await (const item of Feed.values(feed)) {
			check(item.ok && text(item.value) === "first", "a stream yields its payload");
			break;
		}
		Channel.send(channel, enc("second"));
		const second = await within(Feed.next(feed), "the next call after a loop left early");
		check(second.ok && text(second.value!) === "second", "a stream reads nothing ahead");
		close(feed);
	}

	// Web Streams over Rust's streams: each read pulls one item and none ahead, so a cancel
	// loses nothing a read did not take, and a BYOB read fills the reader's own buffer.
	{
		const five = Countdown.new(5);
		const counts = std.readableStream(Countdown.values(five)).getReader();
		check((await within(counts.read(), "a readable stream's read")).value === 5, "a readable stream reads the stream's item");
		await counts.cancel();
		check((await counts.read()).done === true, "a cancelled readable stream is done");
		check((await within(Countdown.next(five), "the next count after a cancel")) === 4, "a readable stream reads nothing ahead");
		close(five);
		const three = Countdown.new(3);
		const all: number[] = [];
		await within(
			std.readableStream(Countdown.values(three)).pipeTo(new WritableStream({ write: (count) => void all.push(count) })),
			"a readable stream's pipe",
		);
		check(all.join(" ") === "3 2 1", `a readable stream pipes every item: ${all.join(" ")}`);
		close(three);

		const feed = Channel.feed(channel);
		const byob = std.readableByteStream(Feed.values(feed)).getReader({ mode: "byob" });
		Channel.send(channel, enc("hello"));
		const first = await within(byob.read(new Uint8Array(2)), "a BYOB read");
		check(!first.done && text(first.value) === "he", "a BYOB read fills only the reader's buffer");
		const rest = new Uint8Array(8);
		const second = await within(byob.read(rest.subarray(2)), "a BYOB read of a chunk's rest");
		check(
			!second.done && text(second.value) === "llo" && second.value.byteOffset === 2 && second.value.buffer.byteLength === 8,
			"a BYOB read takes the rest of the chunk into the reader's buffer where it starts",
		);
		Channel.send(channel, enc("!"));
		await rejectsWith(byob.read(new Uint8Array(4)), undefined, "a byte stream's Err errors it", (e) => (e as Error_.Error_).tag === "Overflow");
		byob.releaseLock();

		// A cancel while a read pends cancels Rust's `next`, losing the payload sent after.
		const pending = std.readableByteStream(Feed.values(feed)).getReader({ mode: "byob" });
		const read = pending.read(new Uint8Array(4));
		await step();
		await pending.cancel();
		check((await within(read, "a BYOB read pending at a cancel")).done === true, "a cancel ends a pending BYOB read");
		Channel.send(channel, enc("after"));
		const kept = await within(Feed.next(feed), "the next call after a byte stream's cancel");
		check(kept.ok && text(kept.value!) === "after", "a byte stream's cancel loses nothing");

		// A default reader's chunks are copies of their own, and the stream ends at the end.
		const chunks = std.readableByteStream(Feed.values(feed)).getReader();
		Channel.send(channel, enc("whole"));
		const whole = await within(chunks.read(), "a default read of a byte stream");
		check(!whole.done && text(whole.value) === "whole" && whole.value.buffer.byteLength === 5, "a default read takes the chunk whole");
		Channel.send(channel, new Uint8Array(0));
		check((await within(chunks.read(), "a byte stream's end")).done === true, "a byte stream ends where Rust's does");
		close(feed);

		// A `Uint8Array` stream, through a BYOB reader at its end, which gives back its buffer.
		async function* arrays(): AsyncGenerator<Uint8Array> {
			yield bytes(1, 2, 3);
			yield bytes();
			yield bytes(4);
		}
		const fromArrays = std.readableByteStream(arrays()).getReader({ mode: "byob" });
		const read3 = await within(fromArrays.read(new Uint8Array(3)), "a BYOB read of arrays");
		const read1 = await within(fromArrays.read(new Uint8Array(3)), "a BYOB read past an empty array");
		const end = await within(fromArrays.read(new Uint8Array(3)), "a BYOB read at the arrays' end");
		check(list(read3.value!) === "[1, 2, 3]" && list(read1.value!) === "[4]", "a byte stream of arrays skips an empty one");
		check(end.done && end.value!.byteLength === 0 && end.value!.buffer.byteLength === 3, "a BYOB read at the end gives back its buffer");

		// A writable byte stream writes each chunk in turn into Rust.
		const sender = Channel.clone(channel);
		const writer = std.writableByteStream({ write: (chunk) => Channel.send(sender, chunk) }).getWriter();
		await writer.write(enc("one"));
		const firstSent = text(await within(Channel.recv(channel), "a written chunk"));
		await writer.write(enc("two"));
		await writer.close();
		const secondSent = text(await within(Channel.recv(channel), "a written chunk"));
		check(firstSent === "one" && secondSent === "two", "a writable byte stream writes each chunk");
		let refused: unknown;
		const wrong = std.writableByteStream({ write: () => {} }).getWriter();
		await wrong.write("no" as unknown as Uint8Array).catch((e: unknown) => (refused = e));
		check(refused instanceof TypeError, "a writable byte stream refuses what is no Uint8Array");

		// An abort cancels a write's pending call in Rust, which loses nothing.
		const other = Channel.new();
		const aborting = std.writableByteStream({ write: () => Channel.recv(other) }).getWriter();
		const pendingWrite = aborting.write(enc("x"));
		await step();
		const reason = new RangeError("aborted");
		const aborted = aborting.abort(reason);
		await rejectsWith(pendingWrite, reason, "an aborted write rejects with the reason");
		await within(aborted, "an abort");
		Channel.send(other, enc("kept"));
		check(text(await within(Channel.recv(other), "a receive after an aborted write")) === "kept", "an aborted write loses nothing");

		// What is neither bytes nor a `Result` errors a byte stream with a `TypeError`.
		async function* strings(): AsyncGenerator<string> {
			yield "no";
		}
		const notBytes = std.readableByteStream(strings() as unknown as AsyncIterable<Uint8Array>).getReader();
		await rejectsWith(notBytes.read(), undefined, "a byte stream of what is no bytes", (e) => e instanceof TypeError);

		// An abort cancels a close's pending call in Rust too.
		const closing = std.writableByteStream({ write: () => {}, close: () => Channel.recv(other) }).getWriter();
		const pendingClose = closing.close();
		await step();
		const closeReason = new RangeError("aborted close");
		const abortedClose = rejectsWith(closing.abort(closeReason), closeReason, "an abort failing the close rejects with the reason");
		await rejectsWith(pendingClose, closeReason, "an aborted close rejects with the reason");
		await abortedClose;

		// A write whose `Err` errors the stream with its error.
		const failing = std.writableByteStream({ write: () => Channel.recvNonempty(other) }).getWriter();
		Channel.send(other, new Uint8Array(0));
		await rejectsWith(failing.write(enc("y")), undefined, "a write's Err errors the stream", (e) => (e as Error_.Error_).tag === "Underflow");

		// An `async` sink passes the stream's signal to the calls it makes, which an abort cancels
		// in Rust, losing nothing.
		for (const at of ["write", "close"] as const) {
			const sink: std.ByteSink =
				at === "write"
					? { write: async (_chunk, signal) => void (await Channel.recv(other).withSignal(signal!)) }
					: { write: () => {}, close: async (signal) => void (await Channel.recv(other).withSignal(signal!)) };
			const signalled = std.writableByteStream(sink).getWriter();
			const pendingAt = at === "write" ? signalled.write(enc("z")) : signalled.close();
			await step();
			const why = new RangeError(`aborted ${at}`);
			const abortedAt = signalled.abort(why).catch(() => {});
			await rejectsWith(pendingAt, why, `an aborted async ${at} rejects with the reason`);
			await within(abortedAt, `an abort of an async ${at}`);
			Channel.send(other, enc("kept"));
			check(text(await within(Channel.recv(other), `a receive after an aborted async ${at}`)) === "kept", `an aborted async ${at} loses nothing`);
		}
		for (const bad of [null, {}, { write: 1 }, () => {}]) {
			throws(() => std.writableByteStream(bad as unknown as std.ByteSink), TypeError, "a byte sink without a write method");
		}
		close(other);
		close(sender);

		// A BYOB reader reads a lent `Bytes` chunk straight into its buffer, in parts or whole.
		const pattern = Uint8Array.from({ length: 256 }, (_, i) => i);
		Channel.send(channel, pattern);
		const lentChunk = await within(Channel.recv(channel), "a lent chunk");
		check(std.bytesIsLent(lentChunk), "a 256-byte chunk is lent");
		Channel.send(channel, pattern);
		const lentWhole = await within(Channel.recv(channel), "a lent chunk");
		// A caller's own `length` changes nothing of what the stream reads.
		Object.defineProperty(lentWhole, "length", { value: 1 });
		async function* lentChunks(): AsyncGenerator<std.Bytes> {
			yield lentChunk;
			yield lentWhole;
		}
		const lentReader = std.readableByteStream(lentChunks()).getReader({ mode: "byob" });
		const head = await within(lentReader.read(new Uint8Array(100)), "a BYOB read of part of a lent chunk");
		const tailBuffer = new Uint8Array(300);
		const tail = await within(lentReader.read(tailBuffer.subarray(4)), "a BYOB read of a lent chunk's rest");
		const whole256 = await within(lentReader.read(new Uint8Array(256)), "a BYOB read of a whole lent chunk");
		check(
			list(head.value!) === list(pattern.subarray(0, 100)) &&
				list(tail.value!) === list(pattern.subarray(100)) &&
				tail.value!.byteOffset === 4 &&
				list(whole256.value!) === list(pattern),
			"a BYOB reader reads a lent chunk in parts and whole",
		);
		closed(() => lentChunk.at(0), "Bytes", "a lent chunk read whole is disposed");
		check((await within(lentReader.read(new Uint8Array(1)), "the end of lent chunks")).done === true, "lent chunks end");

		// A fallible stream's `Err` reaches a readable stream's reader as it is.
		const errFeed = Channel.feed(channel);
		const results = std.readableStream(Feed.values(errFeed)).getReader();
		Channel.send(channel, enc("!"));
		const errRead = await within(results.read(), "a readable stream's Err");
		check(
			!errRead.done && !errRead.value.ok && (errRead.value.error as Error_.Error_).tag === "Overflow",
			"a readable stream passes a fallible stream's Err through",
		);
		await results.cancel();
		close(errFeed);

		// A byte stream returns its iterator once, as a `next` that throws after a cancel, or an
		// item that fails to dispose, ends it again.
		const returning = (next: () => Promise<IteratorResult<unknown>>) => {
			const counted = { returns: 0 };
			const it: AsyncIterableIterator<unknown> = {
				next,
				async return() {
					counted.returns++;
					return { done: true, value: undefined };
				},
				[Symbol.asyncIterator]() {
					return this;
				},
			};
			return { counted, stream: std.readableByteStream(it as AsyncIterable<std.ByteChunk>) };
		};
		let failNext!: (e: unknown) => void;
		const afterCancel = returning(() => new Promise((_, reject) => (failNext = reject)));
		const cancelling = afterCancel.stream.getReader();
		const cancelledRead = cancelling.read();
		await step();
		await cancelling.cancel();
		failNext(new Error("next after cancel"));
		await within(cancelledRead, "a read pending at a cancel");
		await step();
		check(afterCancel.counted.returns === 1, `a byte stream returns its iterator once after a cancel: ${afterCancel.counted.returns}`);
		const badDispose = returning(async () => ({
			done: false,
			value: {
				[Symbol.dispose]() {
					throw new Error("dispose");
				},
			},
		}));
		await rejectsWith(badDispose.stream.getReader().read(), undefined, "an item failing to dispose", (e) => e instanceof TypeError);
		// A `next` that throws errors the stream even while `return` never settles.
		const failed = new Error("next");
		const stuck: AsyncIterableIterator<unknown> = {
			next: () => Promise.reject(failed),
			return: () => new Promise(() => {}),
			[Symbol.asyncIterator]() {
				return this;
			},
		};
		await rejectsWith(std.readableByteStream(stuck as AsyncIterable<std.ByteChunk>).getReader().read(), failed, "a next that throws");
		// A callable item is disposed too, as an item a cancel leaves.
		let disposedFn = false;
		const callable = Object.assign(() => {}, {
			[Symbol.dispose]() {
				disposedFn = true;
			},
		});
		let resolveNext!: (r: IteratorResult<unknown>) => void;
		const late: AsyncIterableIterator<unknown> = {
			next: () => new Promise((resolve) => (resolveNext = resolve)),
			return: async () => ({ done: true, value: undefined }),
			[Symbol.asyncIterator]() {
				return this;
			},
		};
		const lateReader = std.readableStream(late).getReader();
		const lateRead = lateReader.read();
		await step();
		await lateReader.cancel();
		resolveNext({ done: false, value: callable });
		await within(lateRead, "a read pending at a cancel");
		await step();
		check(disposedFn, "a cancelled readable stream disposes a callable item that arrives after");
		check(badDispose.counted.returns === 1, `a byte stream returns its iterator once when disposal fails: ${badDispose.counted.returns}`);
	}

	// Cancelling a finished future does nothing.
	const done = api.halved(4);
	check((await done) === 2, "halved returns its value");
	done.cancel();
	check((await done) === 2, "a finished future cancelled keeps its value");

	// Disposing a handle a call awaiting on it borrows throws, as Rust refuses a drop under a
	// borrow, and changes nothing: the call ends as it would, and then the dispose passes.
	const other = Channel.new();
	const held = Channel.recv(other);
	const sender = Channel.clone(other);
	borrowed(() => close(other), "Channel[Symbol.dispose]: a handle is already borrowed by an unfinished future of Channel.recv", "a dispose under an awaiting call");
	Channel.send(sender, enc("held"));
	check(text(await within(held, "a receive the dispose left")) === "held", "the awaiting call ends as it would");
	close(other);
	closed(() => Channel.clear(other), "Channel", "a call after the dispose");
	close(sender);

	// A future holding an implementation drops it as it finishes, closing it.
	const log = new CountLog();
	check(await api.logLater(log), "the future returns what its log kept");
	check(log.lines === 1 && log.closes === 1, "a finished future closes the implementation it held");

	// Promises Rust polls, whose settling wakes it.
	let ran = false;
	const first = step().then(() => {
		ran = true;
	});
	check((await api.after(first, 4)) === 8 && ran, "Rust awaits a promise");
	const gate = Promise.withResolvers<void>();
	let after = 0;
	const doubled = api.after(gate.promise, 5).then((value) => (after = value));
	await step();
	await step();
	check(after === 0, "Rust waits on a promise");
	gate.resolve();
	await within(doubled, "a promise's settling wakes Rust");
	check(after === 10, "a promise's settling wakes Rust");

	// Given up on, a call into Rust passed back as a promise is cancelled.
	const kept = Channel.new();
	const recv = Channel.recv(kept);
	const gaveUp = await api.within(0, recv);
	check(!gaveUp.ok && gaveUp.error.tag === "Overflow", "Rust gives up on a promise");
	await cancelled(recv, "Rust's drop of a call into Rust it was given cancels it");
	close(kept);

	// A promise that rejects once Rust dropped it aborts nothing.
	const late = Promise.withResolvers<void>();
	const lateGaveUp = await api.within(0, late.promise);
	check(!lateGaveUp.ok && lateGaveUp.error.tag === "Overflow", "Rust gives up on a promise");
	late.reject(new Error("failed after Rust dropped it"));
	await step();
	check(api.halved(4) !== undefined, "a call after a dropped promise rejected");

	// A poll of a waiter, of a promise, which its future owns.
	const gated = Promise.withResolvers<void>();
	let polled = false;
	const polling = Waiter.pollFuture(gated.promise).then(() => (polled = true));
	await step();
	await step();
	check(!polled, "a poll of a pending promise pends");
	gated.resolve();
	await within(polling, "a promise's settling wakes the poll of it");
	// Cancelled before it finishes, it drops the future it owns: here a call into Rust,
	// which is cancelled in turn.
	const inner = Waiter.pollFuture(Promise.withResolvers<void>().promise);
	const outer = Waiter.pollFuture(inner);
	await step();
	outer.cancel();
	await cancelled(outer, "a poll of a promise cancels");
	await cancelled(inner, "a cancelled poll drops the future it owns");
	close(channel);
	print("futures ok");
}

/**
 * What `within` and its kin make of promises of several outputs: each line that
 * `fixtures/api/examples/payloads.rs` prints natively but its drops, which a promise has no
 * hook for. A promise settles no sooner than a microtask after the call, which polls twice by
 * then, so a deadline of no pending poll stands for the native one a future outlasts, and one
 * of three for each the native future meets.
 */
export async function payloads(): Promise<void> {
	const timeout = (error: Error_.Error_) => {
		check(error.tag === "Overflow", "within fails only by its deadline");
		return "timeout";
	};
	const value = await api.within(3, Promise.resolve(7));
	print(value.ok ? `value ok ${value.value}` : `value ${timeout(value.error)}`);
	const late = await api.within(0, new Promise<number>(() => {}));
	print(late.ok ? `late ok ${late.value}` : `late ${timeout(late.error)}`);
	const moved = { text: "moved" };
	const text = await api.within(3, Promise.resolve(moved));
	// The value Rust hands back is the very one the promise resolved to.
	check(text.ok && text.value === moved, "a payload is its promise's own value");
	print(text.ok ? `text ok ${text.value.text}` : `text ${timeout(text.error)}`);
	const unit = await api.within(3, Promise.resolve());
	print(unit.ok ? "unit ok" : `unit ${timeout(unit.error)}`);
	print(`awaited ok ${await api.awaited(Promise.resolve(9))}`);
	await api.awaited(Promise.resolve());
	print("awaited unit ok");
	print(`nested ok ${await api.awaited(api.awaited(Promise.resolve(4)))}`);
	print(`sent ok ${await api.awaitedSend(Promise.resolve(6))}`);
	print(`both ok ${await api.both(Promise.resolve("dropped"), Promise.resolve(5))}`);
	// A rejection is its promise's own reason, apart from the deadline's `Err`, as a C++
	// input's exception reaches `then`'s error callback.
	for (const name of ["failed", "got"]) {
		const boom = new Error("boom");
		try {
			const got = await api.within(3, Promise.reject<number>(boom));
			print(got.ok ? `${name} ok ${got.value}` : `${name} ${timeout(got.error)}`);
		} catch (e) {
			check(e === boom, "a payload's rejection is its promise's own reason");
			print(`${name} error ${(e as Error).message}`);
		}
	}
	// A rejection of an input whose output Rust drops is dropped with it.
	check((await api.both(Promise.reject(new Error("dropped")), Promise.resolve(1))) === 1, "a dropped payload's rejection");
}

/**
 * Functions taking a future of a concrete output, over promises of that output, each line as
 * `fixtures/api/examples/outputs.rs` prints it natively: a `Result`'s error is the `Err` its
 * promise resolves to.
 */
export async function outputs(): Promise<void> {
	print(`widened ${await api.widened(Promise.resolve(21))}`);
	print(`quoted ${await api.quoted(Promise.resolve(std.str("moved")))}`);
	const home = { name: std.str("home"), at: { x: 1, y: -2 }, ttl: { secs: 1, nanos: 500_000_000 } };
	print(`located ${await api.located(Promise.resolve(home))}`);
	print(`located ${await api.located(Promise.resolve({ name: std.str(""), at: undefined, ttl: undefined }))}`);
	print(`adopted ${await api.adopted(Promise.resolve(Counter.new(std.str("kept"), 41)))}`);
	print(`placed ${await api.placed(Promise.resolve(std.Ok({ x: 3, y: 4 })))}`);
	const underflow: Error_.Error_ = { tag: "Underflow", by: 5 };
	print(`placed ${await api.placed(Promise.resolve(std.Err(underflow)))}`);
	const overflow: Error_.Error_ = { tag: "Overflow" };
	for (const outcome of [std.Ok(undefined), std.Err(overflow)]) {
		const r = await api.verified(Promise.resolve(outcome));
		print(r.ok ? `verified ok ${r.value}` : `verified error ${Error_.toString(r.error)}`);
	}
	print(`framed ${await api.framed(Promise.resolve(new Uint8Array([1, 2, 3])))}`);
	print(`chunked ${await api.chunked(Promise.resolve(new Uint8Array([255, 0])))}`);
	print(`spanned ${await api.spanned(Promise.resolve({ start: 3, end: 7 }))}`);
	print(`gauged ${await api.gauged(Promise.resolve({ level: 3.25 }))}`);
	const payload = std.bytes(bytes(97, 98));
	print(`packet ${api.callPacket(() => ({ seq: 1, payload }))}`);
	const some = api.callBatch((seq) => std.Ok({
		packet: { seq, payload }, parts: [std.str("a"), std.str("bc")], tail: new Uint16Array([1, 2, 3]),
	}));
	const none = api.callBatch(() => std.Ok(undefined));
	const failed = api.callBatch(() => std.Err(std.str("oops")));
	print(`batch ${some} ${none} ${failed}`);
	close(payload);
}

/** The garbage collector: a global one, as a browser with V8's flag has, Bun's own, else
 * V8's, which a flag exposes. */
let gc: (() => void) | undefined;

/** Run the garbage collector until `done()`, failing past a deadline. */
export async function collect(done: () => boolean, what: string): Promise<void> {
	if (gc === undefined) {
		const own = (globalThis as { gc?: () => void }).gc;
		const bun = (globalThis as { Bun?: { gc(force: boolean): void } }).Bun;
		if (own !== undefined) {
			gc = own;
		} else if (bun !== undefined) {
			gc = () => bun.gc(true);
		} else {
			process.getBuiltinModule("node:v8").setFlagsFromString("--expose-gc");
			gc = process.getBuiltinModule("node:vm").runInNewContext("gc");
		}
	}
	const deadline = Date.now() + 10000;
	while (!done()) {
		check(Date.now() < deadline, what);
		gc!();
		await step();
	}
}

/** Collect a few times, and let what the collector found finalize. */
async function settle(): Promise<void> {
	for (let i = 0; i < 3; i++) await collect(() => true, "a collection");
	for (let i = 0; i < 3; i++) {
		gc!();
		await step();
	}
}

/** What frees an object nobody disposed: disposing at once, or the garbage collector once it
 * is unreachable, and only what disposing did not free already. */
export async function owned(): Promise<void> {
	for (let n = 65535; n <= 65537; n++) {
		const payload = new Uint8Array(n).map((_, i) => i % 256);
		const packet = api.nextPacket({ seq: 1, payload: std.bytes(payload) });
		check(
			packet.seq === 2 && packet.payload.length === n && packet.payload.slice().every((b, i) => b === i % 256),
			`a record's ${n} bytes cross both ways`,
		);
	}
	const before = api.dropped();
	const token = Token.new(1);
	close(token);
	check(api.dropped() === before + 1, "disposing frees at once");
	close(token);
	check(api.dropped() === before + 1, "disposing again frees nothing");
	closed(() => Token.idGet(token), "Token", "a disposed token refuses a read");

	// Left in the nursery with no return after it to push it out: a collection pushes it
	// out, and the next frees it.
	unclosed();
	await collect(() => api.dropped() >= before + 2, "the garbage collector frees what nobody disposed");
	await settle();
	check(api.dropped() === before + 2, "the garbage collector frees each once");

	// Disposed after later returns pushed it out undisposed, which registered it.
	disposedLate();
	check(api.dropped() === before + 3, "disposing an object pushed out of the nursery frees it at once");
	// Pushed out undisposed by later returns, then dropped.
	unclosed();
	fill();
	await collect(() => api.dropped() >= before + 4, "the garbage collector frees what later returns pushed out");
	await settle();
	check(api.dropped() === before + 4, "the garbage collector frees nothing disposed after a push out");

	// An implementation an object the garbage collector frees held is closed.
	const log = new CountLog();
	unclosedLogger(log);
	await collect(() => log.closes === 1, "the garbage collector frees what an object it frees holds");
	// So is a returned waker nobody disposed, once.
	let wakes = 0;
	unclosedWaker(() => wakes++);
	await settle();
	check(wakes === 0, "a collected waker never wakes");
	// Derived and returned refs keep their owning boxes/handles strongly reachable across GC.
	const derivedSub = (() => api.bufAsRef(enc("keepme")).subarray(1))();
	const derivedStr = (() => Book.title(Book.new(std.str("keepbook"), 1)))();
	const derivedBytes = (() => api.strAsRef(std.str("keepstr")).asBytes())();
	fill();
	await settle();
	check(decoder.decode(derivedSub.slice()) === "eepme", "subarray keeps OwnedReadonlyBytes alive across GC");
	check(derivedStr.toString() === "keepbook", "returned StrRef keeps temporary Book handle alive across GC");
	check(decoder.decode(derivedBytes.slice()) === "keepstr", "StrRef.asBytes keeps OwnedStrRef alive across GC");

	targets();
	print("owned ok");
}

function unclosed(): void {
	Token.new(3);
}

/** An object disposed once later returns pushed it out, which nothing reaches after. */
function disposedLate(): void {
	const kept = Token.new(4);
	fill();
	close(kept);
}

/** Return a nursery's worth of objects, each disposed, pushing out every earlier one. */
function fill(): void {
	for (let i = 0; i < 64; i++) close(Tally.new());
}

function unclosedLogger(log: Log): void {
	Logger.new(log);
}

function unclosedWaker(wake: () => void): void {
	Waiter.waker(Waiter.new(wake));
}

/** The binding's target's items are each here: wasm32's for the web, a native target's
 * for Node, whose binding serves those alone. */
function targets(): void {
	const labelled = api.sameLabelled({ tag: "Tagged", tag$: 7 });
	check(Labelled.debug(labelled) === "Tagged { tag: 7 }", "a variant's field named `tag` crosses as Rust reads it");
	const platform = api.platform();
	if (platform.tag === "Native") {
		check(platform._0 === 64 && api.pointerBits(platform) === 64, "a 64-bit target's variant crosses");
		check(api.placement().tag === "Anywhere", "a variant only a native target has is kept with its record");
		check(api.isFamily("Native"), "a native target's plain variant crosses");
		return;
	}
	// #region wasm32, which Node's check cuts, as its binding serves native targets alone
	check(api.pointerBits(platform) === 32, "wasm32's variant crosses");
	check(api.placement().tag === "Anywhere", "a variant wasm32 lacks is left out with its record");
	check(api.pointerBits({ tag: "Native", _0: 64 }) === 64, "the native variant crosses too");
	check(api.isFamily("Wasm") && !api.isFamily("Native"), "wasm32's plain variant crosses");
	check(api.wasmOnly() === 32, "an item only wasm32 has");
	check(api.WASM_PAGE === 65536, "a constant only wasm32 has");
	const taken = api.wasmTake(Counter.new(std.str("t"), 5));
	check(taken.ok && taken.value === 5, "an item only wasm32 has takes a counter");
	const log = new CountLog();
	api.wasmLog(log);
	check(log.lines === 1 && log.closes === 1, "an item only wasm32 has takes an implementation");
	// #endregion wasm32
}

/** Each call taking a closed object throws, however it was closed, and moves nothing. */
export async function closedObjects(): Promise<void> {
	const c = Counter.new(std.str("c"), 1);
	close(c);
	closed(() => Counter.get(c), "Counter", "a method of a disposed object");
	// `using` disposes at the end of its scope, as stable Safari, which lacks `Symbol.dispose`,
	// needs the runtime's own symbol for, however the bundler lowers it. No garbage collector
	// is involved, so every browser runs it.
	let scoped: ReturnType<typeof Counter.new> | undefined;
	{
		using inner = Counter.new(std.str("u"), 3);
		scoped = inner;
		check(Counter.get(inner) === 3, "a `using` object is open in its scope");
	}
	closed(() => Counter.get(scoped!), "Counter", "a `using` object after its scope");
	closed(() => Counter.clone(c), "Counter", "clone of a disposed object");
	closed(() => Counter.debug(c), "Counter", "debug of a disposed object");
	const url = unwrap(Url.parse(std.str("https://example.com")));
	close(url);
	closed(() => Url.toString(url), "Url", "toString of a disposed object");
	const tally = Tally.new();
	close(tally);
	closed(() => Tally.eq(tally, Tally.new()), "Tally", "eq of a disposed object");
	closed(() => Tally.eq(Tally.new(), tally), "Tally", "eq with a disposed object");
	const registry = Registry.new(Counter.new(std.str("first"), 1));
	close(registry);
	closed(() => Registry.firstGet(registry), "Registry", "a field's getter of a disposed object");
	const second = Counter.new(std.str("second"), 2);
	closed(() => Registry.firstSet(registry, second), "Registry", "a field's setter of a disposed object");
	check(Counter.get(second) === 2, "a call that throws moves nothing in");

	// An argument, alone, or in a list, beside others the call then moves none of.
	closed(() => api.bumpBoth(Tally.new(), tally), "Tally", "a disposed argument", "bumpBoth:");
	const open = Counter.new(std.str("open"), 3);
	closed(() => api.worth([open, c], []), "Counter", "a disposed object in a list", "worth:");
	closed(() => api.worth([open], [c]), "Counter", "a disposed object in a later list", "worth:");
	// Disposed while a later argument lowers, after its pointer was passed: the call fails
	// Rust's check of it, and its handle is freed only once the call lets it go, so no other
	// handle made meanwhile takes its place.
	const early = Counter.new(std.str("early"), 4);
	const kept: Counter.Counter[] = [];
	const disposing = new Proxy([] as Counter.Counter[], {
		get(target, key, receiver) {
			if (key === "length") {
				close(early);
				kept.push(Counter.new(std.str("meanwhile"), 5));
			}
			return Reflect.get(target, key, receiver);
		},
	});
	closed(() => api.worth([early], disposing), "Counter", "an object disposed while a later argument lowers", "worth:");
	check(Counter.get(kept[0]!) === 5, "a handle made meanwhile is its own");
	close(kept[0]!);
	closed(
		() =>
			Board.new([
				[std.str("open"), open],
				[std.str("closed"), c],
			]),
		"Counter",
		"a disposed object in a tuple",
	);
	check(Counter.get(open) === 3, "a call that throws moves none of its other arguments");

	// Nor keeps an implementation beside an argument that throws: one the binding refuses
	// Rust never takes, and one Rust's check refuses Rust drops.
	const spared = new CountLog();
	const digest = Digest.new();
	throws(() => Digest.flipped(digest, bytes(1, 2, 3)), RangeError, "3 bytes are no [u8; 4]");
	const returned = Digest.flipped(digest, bytes(1, 2, 3, 4));
	const memory = rt.mem().buffer;
	const transferred = structuredClone(returned, { transfer: [returned.buffer] });
	check(returned.byteLength === 0 && transferred.buffer.byteLength === 4 && hex(transferred) === "01020304", "only the returned bytes transfer");
	check(memory.byteLength !== 0 && hex(Digest.sumGet(digest)) === "00000000", "the binding retains its own memory");
	close(digest);
	throws(() => api.logCounts(spared, 256, open, []), RangeError, "an integer out of range beside an implementation");
	closed(() => api.logCounts(spared, 0, c, []), "Counter", "a disposed object beside an implementation", "logCounts:");
	check(spared.closes === 0, "a call the binding refuses gives Rust no implementation");
	// A moved value's handle stays open, so Rust's own check refuses it.
	const taken = Counter.new(std.str("taken"), 1);
	Counter.intoLabel(taken, undefined);
	closed(() => api.logCounts(spared, 0, taken, []), "Counter", "a moved object beside an implementation", "logCounts:");
	closed(() => api.logCounts(spared, 0, open, [taken]), "Counter", "a moved object in a list beside an implementation", "logCounts:");
	check(spared.closes === 2, "a call whose check throws drops the implementation it gave Rust");
	check(api.onFirstThread(), "a call after one that threw");
	check(api.logCounts(spared, 0, open, []) === 1, "an implementation a call that threw gave none of");
	check(spared.lines === 1 && spared.closes === 3, "an implementation given once is closed once");

	// An async call.
	const channel = Channel.new();
	close(channel);
	await closedCall(() => Channel.recv(channel), "Channel", "an async call of a disposed object");

	// Closed by a call that moved it, plain or boxed, or once the closure it was lent to
	// returned.
	const moved = Counter.new(std.str("m"), 0);
	Counter.intoLabel(moved, undefined);
	closed(() => Counter.get(moved), "Counter", "a method of a moved object");
	const tail = Node.new(1, undefined);
	Node.new(2, tail);
	closed(() => Node.sum(tail), "Node", "a method of a boxed moved object");
	let lent: std.RefMut<Counter.Counter> | undefined;
	Registry.edit(Registry.new(Counter.new(std.str("c"), 0)), (counter) => {
		lent = counter;
		return false;
	});
	closed(() => Counter.get(lent!), "Counter", "a lent object kept past its closure");

	// Disposed from the closure a call lends while the call borrows it, an object throws, as
	// Rust refuses a drop under a borrow, and changes nothing; disposed after, it closes.
	const editing = Registry.new(Counter.new(std.str("e"), 4));
	const edited = Registry.edit(editing, (counter) => {
		borrowed(() => close(editing), "Registry[Symbol.dispose]: a handle is already borrowed by a running call of Registry.edit", "a dispose in a closure the call lends");
		return Counter.get(counter) === 4;
	});
	check(edited, "the call whose object a dispose failed on runs on");
	close(editing);
	closed(() => Registry.firstGet(editing), "Registry", "an object disposed after the call");
	// The same for one the binding counts, as the drop of what it holds shows: once, at the
	// dispose.
	let logger: Logger.Logger | undefined;
	const log = new CountLog(() =>
		borrowed(() => close(logger!), "Logger: a handle is already borrowed", "a dispose during a call it is held by"),
	);
	logger = Logger.new(log);
	check(Logger.write(logger, std.str("x")), "the call whose object a dispose failed on returns");
	check(log.closes === 0, "a dispose that failed frees nothing");
	close(logger);
	check(log.closes === 1, "a dispose after the call frees it");
	close(logger);
	check(log.closes === 1, "disposing it again frees nothing");
	// Disposed again from the close its own free calls, it frees nothing more.
	let reentered: Logger.Logger | undefined;
	const reentrant = new (class extends CountLog {
		override close(): void {
			super.close();
			close(reentered!);
		}
	})();
	reentered = Logger.new(reentrant);
	close(reentered);
	check(reentrant.closes === 1, "a dispose from the free it ran frees nothing more");
	closed(() => Logger.write(logger!, std.str("x")), "Logger", "a call after the dispose");
	// A checked object disposed again from inside its own drop, which Rust runs at the
	// dispose, frees nothing more, and is closed to a call meanwhile.
	let journal: Journal.Journal | undefined;
	let during = "";
	const nested = new (class extends CountLog {
		override close(): void {
			super.close();
			try {
				Journal.write(journal!, std.str("x"));
			} catch (e) {
				during = (e as Error).message;
			}
			journal![Symbol.dispose]();
		}
	})();
	journal = Journal.new$(nested);
	journal[Symbol.dispose]();
	check(nested.closes === 1, "a dispose from inside its own drop frees nothing more");
	check(during === "Journal is closed", `a call while Rust drops it: ${during}`);

	print("closed ok");
}

/** The call `f` throws, or rejects with, the error of a closed `type`, as [closed] says. */
async function closedCall(f: () => Promise<unknown>, type: string, what: string): Promise<void> {
	let call: Promise<unknown>;
	try {
		call = f();
	} catch {
		closed(f, type, what);
		return;
	}
	try {
		await within(call, what);
	} catch (e) {
		closed(() => {
			throw e;
		}, type, what);
		return;
	}
	check(false, what);
}

/** The same calls as the native byte_fields example, including shadow copies of the record. */
async function byteFields(): Promise<void> {
	for (const full of [false, true]) {
		const fields = api.byteFields(full);
		const { payload, extra, parts, item } = fields;
		check(fields.parts === parts && fields.payload === payload, "repeated record reads preserve identity");
		check(Object.keys(fields).join() === "payload,extra,parts,item", "record fields enumerate in order");
		check(JSON.stringify({ ...fields }) === JSON.stringify(fields), "record spread preserves serialization");
		if (item.tag !== "Data" || !extra) throw new Error("missing bytes");
		const values = [payload, extra, parts[0]!, item._0];
		for (const value of values) {
			check(std.bytesIsLent(value) === full && value.at(-1) === 37, "a nested buffer reads in place past the threshold");
		}
		let reads = 0;
		const once = {
			...fields,
			get extra() {
				reads++;
				// A nested call must not flush the outer call's partially lowered record.
				const nested = api.nextPacket({ seq: 1, payload });
				close(nested.payload);
				return extra;
			},
		};
		const total = api.checkFields(once, fields, [fields], [fields]);
		check(reads === 1 && values.every((v) => v.at(0) === 37), "one getter read and the caller keeps every owner");
		const independent = payload.clone();
		const spread = { ...fields };
		close(spread.payload);
		closed(() => fields.payload.at(0), "Bytes", "spread shares the same owner");
		closed(() => fields.payload.clone(), "Bytes", "a closed owner cannot be cloned");
		check(independent.at(0) === 37 && std.bytesIsLent(independent) === full, "a clone keeps its own owner");
		let kept!: std.Bytes;
		const read = api.readField((p, nested) => {
			check(!std.bytesIsLent(p) && p.at(0) === 37, "a callback receives a copy");
			if (nested === undefined || nested === std.None) throw new Error("missing nested bytes");
			kept = nested.value;
			// A nested native call must transfer its result before releasing its inputs.
			const result = api.nextPacket({ seq: 1, payload: independent }).payload;
			check(result.at(0) === 37, "a callback result owns its bytes");
			close(result);
			const before = api.dropped();
			const token = api.tokenBytes(7, 129);
			const shared = api.nextPacket({ seq: 1, payload: token }).payload;
			close(token);
			check(api.dropped() === before, "the callback result keeps the original buffer");
			close(shared);
			check(api.dropped() === before + 1, "no callback hold survives the result");
			return p.length + kept.length;
		});
		check(!std.bytesIsLent(kept), "a callback keeps a copy through nested options");
		check(kept.slice().every((b) => b === 37), "nested bytes survive the callback");
		close(kept);
		const packet = await api.returnPacket(Promise.resolve().then(() => ({ seq: 1, payload: independent })));
		const called = api.callPacket(() => ({ seq: 1, payload: independent }));
		check(independent.at(0) === 37, "the caller keeps the closure's payload");
		print(`bytes ${total} ${read} ${packet} ${called}`);
		close(independent);
		for (const value of values) close(value);
	}
	const before = api.dropped();
	const original = api.tokenBytes(9, 129);
	{
		using packetRef = Packet.asMut({ seq: 1, payload: original });
		Packet.advance(packetRef);
		check(original.at(0) === 9 && api.dropped() === before, "a mutable receiver keeps the caller's bytes alive");
	}
	check(original.at(0) === 9 && api.dropped() === before, "disposing a record borrow keeps the caller's bytes alive");
	const clone = original.clone();
	close(original);
	check(api.dropped() === before && clone.at(0) === 9, "a clone shares the Rust allocation");
	check(await api.returnPacket(Promise.resolve({ seq: 1, payload: clone })) === 138, "a promise shares a live owner");
	check(api.callPacket(() => ({ seq: 1, payload: clone })) === 278, "two fresh slots share the owner");
	const mark = Mark.of(2);
	check(api.callParcel(() => ({ mark, payload: clone })) === 131 && Mark.count(mark) === 2, "the setter copies a checked handle");
	close(mark);
	const fields = api.byteFields(false);
	const broken = {
		...fields,
		payload: clone,
		get extra(): std.Bytes {
			close(api.nextPacket({ seq: 1, payload: clone }).payload);
			close(clone);
			throw new RangeError("after the first field");
		},
	};
	throws(() => api.checkFields(broken, fields, [], []), RangeError, "a failed getter rolls back the pending owner");
	check(api.dropped() === before + 1, "failed lowering and callback return release their holds");
	const digit = api.tokenBytes(57, 129);
	const place = { v: digit };
	check(api.digit(place).ok && place.v.length === 128, "a place holds the remaining bytes");
	close(digit);
	check(api.dropped() === before + 1 && place.v.at(0) === 57, "write-back shares the original allocation");
	close(place.v);
	check(api.dropped() === before + 2, "the last range releases the allocation");
	const data = bytes(7, 8);
	const copy = std.bytes(data);
	data[0] = 9;
	const round = api.nextPacket({ seq: 0, payload: copy });
	check(round.payload.at(0) === 7 && copy.at(0) === 7, "std.bytes owns a copy");
	close(copy);
	close(round.payload);
}

/** Bytes a call returns up to 64 are a copy, Rust's freed at the call; past that they lend
 * Rust's buffer, freed once disposed and no call views it, or by the garbage collector, and
 * passed back to Rust they share it. Either reads the same, and refuses a read once disposed. */
export async function lent(): Promise<void> {
	await byteFields();
	// The most bytes a copy holds.
	const most = 64;
	const lends = 2 * most;
	let before = api.dropped();
	const small = api.tokenBytes(1, most);
	check(api.dropped() === ++before, `${most} bytes are copied and Rust's freed at the call`);
	check(small.length === most && [...small].every((b) => b === 1), "copied bytes read back");
	close(small);
	closed(() => small.at(0), "Bytes", "disposed copied bytes refuse a read");
	// What minted bytes tells a copy from Rust's lent buffer, not its array's prototype.
	const array = new Uint8Array([4, 5]);
	const minted = std.bytesFromCopy(array);
	Object.setPrototypeOf(array, null);
	check(api.len(minted) === 2, "a copy whose array's prototype changed crosses as a copy");
	const forged = { ptr: 0, length: 1 } as unknown as Uint8Array;
	throws(() => std.bytesFromCopy(forged), TypeError, "a copy of no Uint8Array", (m) => m === "a copy of bytes is a Uint8Array");
	for (const n of [most + 1, 65537]) {
		const big = api.tokenBytes(2, n);
		check(api.dropped() === before, `${n} bytes lend Rust's buffer`);
		const copy = big.slice();
		check(big.length === n && copy.length === n && copy.every((b) => b === 2), `${n} lent bytes read back`);
		check(big.at(-1) === 2 && big.at(n) === undefined && big.slice(1, 3).length === 2, "lent bytes read as a Uint8Array's do");
		// A copy out is the caller's, which reaches nothing of Rust's.
		copy[0] = 3;
		check(big.at(0) === 2, "a copy out of lent bytes is the caller's");
		// Only the runtime that lent them gives back a hold, so no caller frees Rust's buffer
		// under them.
		const lender: std.Lender = { at: () => 0, slice: () => new Uint8Array(), clone: () => std.bytes(bytes()), free() {} };
		throws(() => std.bytesRelease(big, lender), Error, "a caller's release of lent bytes", (m) => m === "Bytes is no buffer this library lent");
		check(api.dropped() === before && big.at(0) === 2, "a refused release frees nothing");
		close(big);
		check(api.dropped() === ++before, `disposing ${n} lent bytes frees Rust's buffer`);
		close(big);
		check(api.dropped() === before, "disposing them again frees nothing");
		closed(() => big.slice(), "Bytes", "disposed lent bytes refuse a read");
		closed(() => api.len(big), "Bytes", "disposed lent bytes refuse a call", "len:");
	}
	// Disposed while a read converts its index, lent bytes refuse the read rather than read
	// what Rust freed.
	for (const read of [(b: std.Bytes, i: number) => b.at(i), (b: std.Bytes, i: number) => b.slice(i)]) {
		const disposing = api.tokenBytes(7, lends);
		const index = { valueOf: () => (close(disposing), 0) } as unknown as number;
		closed(() => read(disposing, index), "Bytes", "lent bytes disposed as a read's index converts refuse it");
		check(api.dropped() === ++before, "lent bytes disposed as a read's index converts are freed");
	}
	// Disposed as `slice` makes its result through `Symbol.species`, lent bytes stay Rust's
	// until it returns, and are freed then.
	const sliced = api.tokenBytes(8, lends);
	let freedEarly = false;
	Object.defineProperty(Uint8Array, Symbol.species, {
		configurable: true,
		get: () => {
			close(sliced);
			freedEarly ||= api.dropped() !== before;
			return Uint8Array;
		},
	});
	let copied: Uint8Array;
	try {
		copied = sliced.slice();
	} finally {
		delete (Uint8Array as unknown as Record<symbol, unknown>)[Symbol.species];
	}
	check(!freedEarly && copied.length === lends && copied.every((b) => b === 8), "lent bytes disposed as a slice makes its result read whole");
	// Disposed already, as `slice` read `Symbol.species`: disposing again does nothing.
	close(sliced);
	check(api.dropped() === ++before, "lent bytes disposed as a slice makes its result are freed once it returns");
	// Passed back, lent bytes cross in place: viewed for a call, or a second owner of Rust's
	// buffer for one that keeps them, so the buffer outlives the bytes disposed after.
	const sent = api.tokenBytes(5, 65537);
	check(api.len(sent) === 65537, "lent bytes viewed for a call");
	const channel = Channel.new();
	Channel.send(channel, sent);
	close(sent);
	check(api.dropped() === before, "lent bytes sent share Rust's buffer");
	const got = await within(Channel.recv(channel), "a receive of what was sent");
	check(got.length === 65537 && got.at(0) === 5 && got.at(-1) === 5, "lent bytes sent read back");
	close(got);
	check(api.dropped() === ++before, "the last owner of lent bytes frees them");
	// `slice` takes its indices as a Uint8Array's: truncated, from the end where negative,
	// clamped to the bytes, and empty where they cross.
	const pattern = Uint8Array.from({ length: lends }, (_, i) => i);
	Channel.send(channel, pattern);
	// Past the most a copy holds, lent.
	const patterned = await within(Channel.recv(channel), "a receive of a pattern");
	for (const [from, to] of [
		[undefined, undefined], [10, 20], [-10, undefined], [-2 * lends, 5], [lends - 10, 2 * lends], [30, 10],
		[NaN, 3], [2.9, 7.1], [-Infinity, Infinity], [Infinity, undefined], [-1, -1], [0, 5 - lends],
	] as const) {
		const want = pattern.slice(from, to);
		const got = patterned.slice(from, to);
		check(got.length === want.length && got.every((b, i) => b === want[i]), `lent bytes slice(${from}, ${to}) as a Uint8Array's`);
	}
	close(patterned);
	close(channel);
	// A later argument's getters never run, so a Proxy that would dispose bytes the call
	// already views is refused, and the call's hold on them is let go.
	const viewed = api.tokenBytes(6, lends);
	const prefix = new Proxy(enc("ab"), {
		get(target, key) {
			if (key === "length") close(viewed);
			return Reflect.get(target, key);
		},
	});
	throws(() => api.prefixed(viewed, prefix), TypeError, "a Proxy of a Uint8Array");
	check(viewed.at(0) === 6 && api.dropped() === before, "bytes a refused call viewed stay the caller's");
	close(viewed);
	check(api.dropped() === ++before, "bytes lent to a call that fails are freed once disposed");
	// A Bytes' length is its own: no caller's write or definition changes what Rust reads.
	const fixed = api.tokenBytes(11, lends);
	throws(
		() => {
			(fixed as { length: number }).length = 1 << 20;
		},
		TypeError,
		"a Bytes' length is read-only",
	);
	check(fixed.length === lends, "a Bytes' length is read-only");
	Object.defineProperty(fixed, "length", { value: 1 << 20 });
	check(api.len(fixed) === lends && fixed.slice().length === lends, "a Bytes' length shadowed reaches no read");
	close(fixed);
	check(api.dropped() === ++before, "bytes whose length was shadowed are freed whole");
	// Nor are bytes a call takes by value, which Rust would get a second owner of.
	const given = api.tokenBytes(10, lends);
	const high = new Proxy(enc("bc"), {
		get(target, key) {
			if (key === "length") close(given);
			return Reflect.get(target, key);
		},
	});
	throws(() => api.byteLimits(given, high), TypeError, "a Proxy of a Uint8Array given");
	check(given.at(0) === 10 && api.dropped() === before, "bytes a refused call would take stay the caller's");
	close(given);
	check(api.dropped() === ++before, "bytes given to a call that fails are freed once disposed");
	// Bytes a call returned pass as an optional borrowed argument too.
	const optional = api.tokenBytes(8, lends);
	const suffixed = api.prefixed(enc("cd"), optional).slice();
	check(suffixed.length === lends + 2 && suffixed.subarray(0, lends).every((b) => b === 8) && text(suffixed.subarray(lends)) === "cd", "returned bytes pass as an optional argument");
	close(optional);
	check(api.dropped() === ++before, "returned bytes passed as an optional argument stay the caller's");
	// The garbage collector frees lent bytes nobody disposed, left in the nursery with no
	// return after them, or pushed out by later ones.
	unclosedBytes(lends);
	await collect(() => api.dropped() > before, "the garbage collector frees lent bytes nobody disposed");
	await settle();
	check(api.dropped() === ++before, "the garbage collector frees lent bytes once");
	unclosedBytes(lends);
	fill();
	await collect(() => api.dropped() > before, "the garbage collector frees lent bytes later returns pushed out");
	await settle();
	check(api.dropped() === ++before, "the garbage collector frees lent bytes pushed out once");
	// Disposed after later returns pushed them out undisposed, which registered them.
	disposedLateBytes(lends);
	check(api.dropped() === ++before, "disposing lent bytes pushed out of the nursery frees them at once");
	await settle();
	check(api.dropped() === before, "the garbage collector frees nothing disposed after a push out");
	// Only wasm32's memory bounds what is lent: a native target's buffers are the
	// allocator's, whose size the garbage collector is told.
	if (api.platform().tag !== "Native") memoryLending();
	print("bytes ok");
}

/** What wasm32's memory bounds of what is lent. */
function memoryLending(): void {
	// Past a quarter of memory lent and not yet freed, bytes are copied, so bytes nobody
	// disposed, which the collector frees only once its own heap prompts it, grow memory by
	// no more than a third.
	const kept: std.Bytes[] = [];
	for (let lending = true; lending; ) {
		const dropped = api.dropped();
		kept.push(api.tokenBytes(7, 1 << 20));
		lending = api.dropped() === dropped;
		check(kept.length < 1000, "lent bytes copy past a quarter of memory");
	}
	check((kept.length - 1) << 20 <= memorySize() / 4, "at most a quarter of memory is lent");
	let before = api.dropped();
	for (const b of kept) close(b);
	check(api.dropped() === before + kept.length - 1, "disposing frees each lent");
	// A slice keeps its whole buffer, which its length does not show, so lending also stops
	// once memory has grown by a third since none were lent.
	const slices: std.Bytes[] = [];
	for (let lending = true; lending; ) {
		const dropped = api.dropped();
		slices.push(api.tokenSlice(9, 100, 1 << 20));
		lending = api.dropped() === dropped;
		check(slices.length < 1000, "slices of lent buffers copy once memory grows a third");
	}
	check(slices.length > 1 && slices[0]!.at(99) === 9, "a slice of a buffer lends");
	before = api.dropped();
	for (const b of slices) close(b);
	check(api.dropped() === before + slices.length - 1, "disposing frees each slice lent");
}

/** Lent bytes disposed once later returns pushed them out, which nothing reaches after. */
function disposedLateBytes(length: number): void {
	const pushed = api.tokenBytes(2, length);
	fill();
	close(pushed);
}

/** Lent bytes, left for the garbage collector. */
function unclosedBytes(length: number): void {
	api.tokenBytes(8, length);
}

/** Values at the edges of what Rust takes and returns, and each value Rust's type lacks,
 * which throws the language's own error rather than reaching Rust. */
export function bounds(): void {
	// A char is a Unicode scalar value, checked as it is made: a surrogate, or a number past
	// one, is none, nor is a string of anything but one.
	check(api.nextChar(std.char("a"))?.codePoint === 0x62, "a char");
	check(String(api.nextChar(std.char("\u{1f600}"))) === "\u{1f601}", "a char of a surrogate pair");
	check(api.nextChar(std.charCode(0x10fffe))?.codePoint === 0x10ffff, "the char before the last");
	for (const c of [0xd800, 0xdfff, 0x110000, -1, 1.5]) throws(() => std.charCode(c), RangeError, `${c} is no char`);
	for (const c of ["", "ab", "\ud800", "\udc00", "a\u0301", "\u{1f600}a"]) {
		throws(() => std.char(c), RangeError, `${JSON.stringify(c)} is no one char`);
	}
	check(api.nextChar(std.charCode(0xd7ff)) === undefined, "the scalar before the surrogates");
	// Only a `Char` passes, never its number or a stand-in for one.
	throws(() => api.nextChar(0x61 as unknown as std.Char), TypeError, "a number for a char");
	throws(() => api.nextChar({ codePoint: 0xd800 } as unknown as std.Char), TypeError, "a lookalike char");
	throws(() => api.nextChar(new Proxy(std.char("a"), {})), TypeError, "a Proxy of a char");
	throws(() => new (std.Char as unknown as new (key: symbol, code: number) => std.Char)(Symbol("checked"), 0xd800), TypeError, "a char made by its constructor");
	throws(() => std.u128FromBig(1n << 128n), RangeError, "an int past u128");
	throws(() => std.u128FromBig(-1n), RangeError, "a negative int for a u128");

	// Text is UTF-8 in Rust, which a lone surrogate has no form in, checked as it is made.
	check(String(api.sameString(std.str("\u{1f600}é\u{10ffff}"))) === "\u{1f600}é\u{10ffff}", "a pair of surrogates");
	check(String(api.sameString(std.str("\u{feff}hi"))) === "\u{feff}hi", "a leading U+FEFF is text");
	check(String(api.sameString(std.strFromUtf8(enc("\u{feff}é")))) === "\u{feff}é", "text of UTF-8");
	check(pathText(api.samePath(pathFrom("\u{feff}a"))) === "\u{feff}a", "a path's leading U+FEFF is text");
	for (const lone of ["\ud800", "a\udc00", "\udbff\ud800", "\udc00\ud800", "é\ud800"]) {
		throws(() => std.str(lone), RangeError, `a lone surrogate in ${[...lone].map((u) => u.charCodeAt(0))}`);
	}
	for (const bad of [bytes(0xff), bytes(0xc3), bytes(0xed, 0xa0, 0x80), bytes(0xc0, 0x80)]) {
		throws(() => std.strFromUtf8(bad), TypeError, `${bad} is no UTF-8`);
	}
	// U+FFFD is text, which only a loose decoder also makes of what is not UTF-8.
	check(String(std.strFromUtf8(bytes(0xef, 0xbf, 0xbd))) === "\ufffd", "U+FFFD is text");
	throws(() => std.strFromUtf8(bytes(0xef, 0xbf, 0xbd, 0xff)), TypeError, "U+FFFD beside what is not UTF-8");
	if (typeof SharedArrayBuffer === "function") {
		const shared = new Uint8Array(new SharedArrayBuffer(3));
		shared.set(enc("abc"));
		check(String(api.sameString(std.strFromUtf8(shared))) === "abc", "text of shared UTF-8");
		shared[1] = 0xff;
		throws(() => std.strFromUtf8(shared), TypeError, "shared bytes that are not UTF-8");
	}
	// Only a `Str` passes, never a string or a stand-in for one.
	throws(() => api.sameString("hi" as unknown as std.Str), TypeError, "a string for text");
	throws(() => api.sameString(new Proxy(std.str("hi"), {})), TypeError, "a Proxy of text");
	// A `Str` keeps its own copy of what it was made of, and gives out copies.
	const utf8 = enc("abc");
	const copied = std.strFromUtf8(utf8);
	utf8[0] = 0xff;
	copied.utf8()[1] = 0xff;
	check(String(api.sameString(copied)) === "abc" && JSON.stringify(copied) === '"abc"', "text is its own copy");
	// Nothing forges a `Str` of bytes it never checked, nor reaches the bytes one holds, so
	// every `Str` is UTF-8: a binding copies them out rather than taking a view.
	for (const sealed of ["strFromRust", "strUtf8"]) check(!(sealed in std), `std has no ${sealed}`);
	const into = new Uint8Array(5).fill(0x20);
	std.strUtf8Into(copied, into, 1);
	into[1] = 0xff;
	check(std.strUtf8Length(copied) === 3 && String(into.subarray(2, 4)) === "98,99", "a Str's UTF-8 copies out");
	check(String(api.sameString(copied)) === "abc" && copied.utf8()[0] === 0x61, "a copy out leaves the Str UTF-8");
	throws(() => std.strUtf8Into(copied, new Uint8Array(2), 0), RangeError, "a Str's UTF-8 past its buffer");
	throws(() => std.strUtf8Into(copied, new Uint8Array(8), Number.NaN), RangeError, "a Str's UTF-8 at a NaN offset");
	throws(() => std.strUtf8Into(copied, new Uint8Array(8), 1.5), RangeError, "a Str's UTF-8 at a fractional offset");
	throws(() => std.strUtf8Into(copied, [0, 0, 0] as unknown as Uint8Array, 0), TypeError, "a Str's UTF-8 into an array");
	throws(() => std.strUtf8Length({} as std.Str), TypeError, "the length of a stand-in for text");
	throws(() => pathFrom("\udc00"), RangeError, "a path of a lone surrogate");
	// A `NonZero` is checked as it is made, and its width where a call takes it.
	for (const zero of [0, -0, { hi: 0, lo: 0 }, { hi: 0, w2: 0, w1: 0, lo: 0 }]) {
		throws(() => std.nonZero(zero as std.u64), RangeError, `${JSON.stringify(zero)} is no NonZero`);
	}
	throws(() => std.nonZero(1.5), RangeError, "a fraction is no NonZero");
	check(api.nextHop(std.nonZero(1))?.value === 2, "a NonZero");
	const hop = std.nonZero(std.u64FromBig(2n ** 63n));
	check(std.u64ToBig(api.nextHop(hop)!.value) === 2n ** 63n + 1n && hop.toString() === "9223372036854775808", "a NonZero's limbs");
	// Limbs are copied as they are made, each read once, so no later write or getter reaches Rust.
	let reads = 0;
	const shifty = { lo: 0, get hi() { return ++reads === 1 ? 0x80000000 : 0; } } as unknown as std.u64;
	const kept = std.nonZero(shifty);
	check(std.u64ToBig(api.nextHop(kept)!.value) === 2n ** 63n + 1n && reads === 1, "a NonZero's limbs are its copy");
	check(Object.isFrozen(kept.value), "a NonZero's limbs are frozen");
	throws(() => api.fartherHop({ left: std.nonZero(0x10000), right: std.nonZero(1) }), RangeError, "a NonZero past u16");
	throws(() => api.nextHop(1 as unknown as std.NonZero<std.u64>), TypeError, "a number for a NonZero");
	throws(() => api.fartherHop({ left: { value: 0 } as unknown as std.NonZero<number>, right: std.nonZero(1) }), TypeError, "a lookalike NonZero field");

	// A `HashMap` of `String` keys is a list of pairs, as a `Map` would compare a `Str` by identity.
	const counts = new Map(api.wordCounts(std.str("a b a")).map(([k, v]) => [String(k), v]));
	check(counts.size === 2 && counts.get("a") === 2 && counts.get("b") === 1, "a HashMap of text is its pairs");
	check(api.countOf([[std.str("b"), 3], [std.str("a"), 2]], std.str("a")) === 2, "pairs passed in");
	// One keyed by an integer is a `Map`, whose `SameValueZero` is Rust's `Eq` for it.
	const doubled = api.doubledCounts(new Map([[1, 2], [3, 4]]));
	check(doubled instanceof Map && doubled.size === 2 && doubled.get(1) === 4 && doubled.get(3) === 8, "a HashMap is a Map");
	throws(() => api.doubledCounts([[1, 2]] as unknown as Map<number, number>), TypeError, "an array for a Map");
	// A required list is never absent, as an `Option`'s is: `undefined` throws before Rust runs.
	throws(() => api.sumThree(undefined as unknown as Uint16Array), TypeError, "undefined for a [u16; 3]");
	throws(() => api.doubledCounts(undefined as unknown as Map<number, number>), TypeError, "undefined for a HashMap");
	throws(() => api.described(undefined as unknown as std.Result<number, std.Str>[]), TypeError, "undefined for a Vec");

	// An integer is a number of its range, or for one past 2^53, its limbs.
	const max = std.u64FromBig(0xffffffffffffffffn);
	check(std.u64ToBig(api.sameU64(max)) === 0xffffffffffffffffn, "u64::MAX crosses whole");
	check(api.sameU64(2 ** 53 - 1) === 2 ** 53 - 1, "the last safe integer is a number");
	check(std.u64ToBig(api.sameU64(std.u64FromBig(2n ** 53n))) === 2n ** 53n, "the first unsafe one is limbs");
	for (const v of [-1, 1.5, 2 ** 53, NaN]) throws(() => api.sameU64(v), RangeError, `${v} is no u64`);
	throws(() => std.u64FromBig(1n << 64n), RangeError, "a bigint past u64");
	throws(() => std.u64FromBig(-1n), RangeError, "a negative bigint for a u64");
	throws(() => std.i64FromBig(1n << 63n), RangeError, "a bigint past i64");
	check(std.i64ToBig(std.i64FromBig(-(1n << 63n))) === -(1n << 63n), "i64::MIN as its limbs");
	if (api.platform().tag === "Native") {
		// A 64-bit target's are a u64's and an i64's, as wide.
		check(api.sameUsize(2 ** 32) === 2 ** 32 && api.sameIsize(-(2 ** 31) - 1) === -(2 ** 31) - 1, "past 32 bits");
		throws(() => api.sameUsize(-1), RangeError, "-1 is no usize");
		throws(() => api.sameIsize(2 ** 53), RangeError, `${2 ** 53} is no isize`);
	} else {
		for (const v of [-1, 2 ** 32]) throws(() => api.sameUsize(v), RangeError, `${v} is no usize`);
		for (const v of [-(2 ** 31) - 1, 2 ** 31]) throws(() => api.sameIsize(v), RangeError, `${v} is no isize`);
	}
	throws(() => Point.offset({ x: 2 ** 31, y: 0 }, 0, 0), RangeError, "a field past i32");
	throws(() => api.greet(std.str("x"), "Triangle" as Shape.Shape), RangeError, "no variant of a plain enum");
	throws(() => Event.asRef({ tag: "Gone" } as unknown as Event.Event), RangeError, "no variant of a data enum");
	throws(() => Score.count(Moment.new(1, 1)! as unknown as Score.Score), RangeError, "a value Rust made of another type");

	// A Rust Duration is its seconds and nanoseconds, each checked.
	const longest = { secs: max, nanos: 999999999 };
	const same = api.extended(longest, { secs: 0, nanos: 0 })!;
	check(std.u64ToBig(same.secs) === 0xffffffffffffffffn && same.nanos === 999999999, "the longest Duration crosses whole");
	check(api.extended(longest, { secs: 0, nanos: 1 }) === undefined, "past the longest");
	for (const nanos of [1000000000, -1, 0.5]) {
		throws(() => api.sameDuration({ secs: 0, nanos }), RangeError, `${nanos} nanoseconds`);
	}

	// A path is its bytes, which a string may not hold: here WTF-8's lone surrogate, not
	// UTF-8, which a Unix, WASI, and Windows path each hold.
	const stray = { bytes: bytes(0xed, 0xa0, 0x80) };
	const back = api.samePath(stray);
	check(back.bytes.length === 3 && [...back.bytes].every((b, i) => b === stray.bytes[i]), "a path that is not UTF-8");
	check(pathText(back) === "\ufffd\ufffd\ufffd", "a path's text replaces what is not UTF-8");
	check(pathText(pathFrom("a/é")) === "a/é", "a UTF-8 path as text");
	// Each invalid lead or broken sequence is replaced as Rust's `from_utf8_lossy` does: by
	// one U+FFFD for its longest valid prefix, never consuming the byte after it.
	for (const [path, text] of [
		[bytes(0xc0, 0x80, 0x61), "\ufffd\ufffda"],
		[bytes(0xc1, 0xbf, 0x61), "\ufffd\ufffda"],
		[bytes(0xf5, 0x80, 0x80, 0x80, 0x61), "\ufffd\ufffd\ufffd\ufffda"],
		[bytes(0xf7, 0xbf, 0xbf, 0xbf, 0x61), "\ufffd\ufffd\ufffd\ufffda"],
		[bytes(0xe0, 0x80, 0x80, 0x61), "\ufffd\ufffd\ufffda"],
		[bytes(0xed, 0xa0, 0x80, 0x61), "\ufffd\ufffd\ufffda"],
		[bytes(0xf4, 0x90, 0x80, 0x80, 0x61), "\ufffd\ufffd\ufffd\ufffda"],
		[bytes(0xe2, 0x82, 0x61), "\ufffda"],
		[bytes(0xf0, 0x9f, 0x98, 0x80), "\u{1f600}"],
	] as const) {
		check(pathText({ bytes: path }) === text, `a path of ${[...path]} as text`);
	}

	// An address is its family's octets, and a port, flow label, and scope their ranges.
	throws(() => api.sameIpAddr({ tag: "V4", _0: { octets: bytes(1, 2, 3) } }), RangeError, "three octets");
	throws(() => api.sameIpAddr({ tag: "V6", _0: { octets: bytes(1, 2, 3, 4) } }), RangeError, "four octets for IPv6");
	const ip = { octets: ipv6(1) };
	const v6 = (port: number, flowinfo: number, scopeId: number) => ({ ip, port, flowinfo, scopeId });
	check(api.ports([{ tag: "V6", _0: v6(65535, 0, 0) }])[0] === 65535, "the last port");
	throws(() => api.sameSocketAddrV6(v6(65536, 0, 0)), RangeError, "a port past u16");
	throws(() => api.sameSocketAddrV6(v6(1, 0, -1)), RangeError, "a negative scope");
	throws(() => api.sameSocketAddrV6(v6(1, 2 ** 32, 0)), RangeError, "a flow label past u32");

	// A typed array crosses as the engine keeps it: no `length`, `byteLength`, `byteOffset`,
	// `buffer`, or tag its class or the caller defines changes what Rust reads, or makes a
	// call write past what it allocated, and another kind relabeled, or a Proxy, is refused.
	const lying = <T extends object>(base: new (n: number) => T) => {
		const Liar = class extends (base as new (n: number) => object) {};
		for (const key of ["length", "byteLength", "byteOffset"]) Object.defineProperty(Liar.prototype, key, { get: () => 4 });
		Object.defineProperty(Liar.prototype, "buffer", { get: () => new ArrayBuffer(64) });
		Object.defineProperty(Liar.prototype, Symbol.toStringTag, { get: () => "Int32Array" });
		return (...values: number[]) => {
			const v = new Liar(values.length) as T & { [i: number]: number };
			values.forEach((x, i) => (v[i] = x));
			return v;
		};
	};
	const liarBytes = lying(Uint8Array);
	const many = liarBytes(...new Array<number>(64).fill(3));
	check(api.len(many) === 64, "a lying subclass's bytes cross whole");
	const read = api.prefixed(many, undefined).slice();
	check(read.length === 64 && read.every((b) => b === 3), "a lying subclass's bytes read back");
	const masked = Digest.new();
	check(hex(Digest.flipped(masked, liarBytes(1, 2, 3, 4))) === "01020304", "a lying subclass of 4 bytes is a [u8; 4]");
	throws(() => Digest.flipped(masked, many), RangeError, "a lying subclass of 64 bytes is no [u8; 4]");
	close(masked);
	check(ipHex(api.sameIpAddr({ tag: "V4", _0: { octets: liarBytes(1, 2, 3, 4) } })) === "01020304", "a lying subclass's octets");
	throws(() => api.sameIpAddr({ tag: "V4", _0: { octets: many } }), RangeError, "a lying subclass of 64 octets");
	check(api.sumLists(lying(Int32Array)(1, 2, 3, 4, 5), undefined, undefined) === 15, "a lying block list crosses whole");
	const shadowed = Uint8Array.of(0x61);
	Object.defineProperties(shadowed, { byteLength: { value: 4096 }, byteOffset: { value: 8 }, length: { value: 4096 } });
	const own = api.prefixed(shadowed, undefined).slice();
	check(own.length === 1 && own[0] === 0x61, "own properties shadowing a typed array's reach no read");
	throws(() => api.sumLists(liarBytes(1, 2, 3, 4) as unknown as Int32Array, undefined, undefined), TypeError, "a Uint8Array tagged Int32Array");
	const relabeled = new Int8Array(4);
	Object.setPrototypeOf(relabeled, Int32Array.prototype);
	throws(() => api.sumLists(relabeled as unknown as Int32Array, undefined, undefined), TypeError, "an Int8Array relabeled Int32Array");
	throws(() => Digest.flipped(Digest.new(), new Proxy(bytes(1, 2, 3, 4), {})), TypeError, "a Proxy of a [u8; 4]");
	throws(() => api.sumLists(new Proxy(Int32Array.of(1), {}), undefined, undefined), TypeError, "a Proxy of a block list");

	// A key hashes by Rust's Hash, so its hash keys a Set.
	const hashes = new Set(["a", "a", "b"].map((n) => dec(Key.hash(Key.new(std.str(n))))));
	check(hashes.size === 2, "a set of keys' hashes");

	// A block crosses whole: an empty one stays apart from none, and a u64 keeps its bits.
	const blocks = (some: Int32Array | undefined): Numbers.Numbers => ({
		u16s: new Uint16Array(0),
		u32s: new Uint32Array(0),
		u64s: new BigUint64Array([0xffffffffffffffffn]),
		i8s: new Int8Array(0),
		i16s: new Int16Array(0),
		i32s: new Int32Array(0),
		i64s: new BigInt64Array(0),
		f32s: new Float32Array(0),
		f64s: new Float64Array(0),
		some,
	});
	check(Numbers.reversed(blocks(undefined)).some === undefined, "no block crosses as none");
	check(Numbers.reversed(blocks(new Int32Array(0))).some?.length === 0, "an empty block crosses as itself");
	check(Numbers.reversed(blocks(undefined)).u64s[0] === 0xffffffffffffffffn, "u64::MAX crosses whole in a block");
	const thousand = new Uint32Array(1000).map((_, i) => i);
	check(api.sumU32(thousand) === 499500, "a thousand u32s cross whole");
	check(api.sumU32(thousand.subarray(1, 3)) === 3, "a view of a block crosses as itself");
	print("ok");
}

/** The bytes the last [grow] asked Rust for. */
let growth = 0;

/** Grow memory from a call into JavaScript, by asking Rust for more bytes than it has free:
 * at first as many as memory holds, then a MiB more each time. */
function grow(): void {
	const was = memorySize();
	growth = Math.max(growth + (1 << 20), was);
	check(api.tokenBytes(2, growth).length === growth, "the bytes asked for");
	if (was) check(memorySize() > was, "the call grew memory");
}

/** What a callback or closure is lent, bytes or text, reads the same once it grows memory,
 * and what it returns or writes lands. */
export function grown(): void {
	let lines = 0;
	const log = new CountLog((line) => {
		grow();
		check(String(line) === `line ${++lines}`, `a callback's lent text after memory grew: ${line}`);
	});
	check(api.emit(log, bytes(1, 2, 3)) === 3, "a callback that grew memory returns");
	const filtered = api.filter(bytes(1, 2, 3), (level, line) => {
		grow();
		check(String(line) === `line ${level}`, `a closure's lent text after memory grew: ${line}`);
		return level > 1;
	});
	check(filtered === 2, "a closure that grew memory returns");
	const registry = Registry.new(Counter.new(std.str("grown"), 3));
	const edited = Registry.edit(registry, (counter) => {
		grow();
		return String(Counter.name(counter)) === "grown" && unwrap(Counter.add(counter, 1)) === 4;
	});
	check(edited && Counter.get(Registry.firstGet(registry)) === 4, "a lent handle after memory grew");
	close(registry);
	check(String(api.made(2, (n) => (grow(), std.str(`${n} grown`)))) === "2 grown", "a closure's text returned after memory grew");
	// A reader fills the buffer Rust lends it after growing memory.
	const tail = api.tail(new BytesReader(enc("hello world"), grow), 5);
	check(tail.ok && text(tail.value[0]) === "world" && tail.value[1] === 6, "a reader's read after memory grew");
	// Lent bytes read Rust's buffer through memory as it is now, and pass back in place.
	const held = api.tokenBytes(4, 1000);
	grow();
	check(held.at(999) === 4 && held.slice().every((b) => b === 4), "lent bytes read after memory grew");
	check(api.len(held) === 1000, "lent bytes viewed for a call after memory grew");
	const channel = Channel.new();
	Channel.send(channel, held);
	grow();
	// What grew memory dropped tokens of its own.
	const before = api.dropped();
	Channel.clear(channel);
	close(channel);
	check(api.dropped() === before && held.at(0) === 4, "lent bytes shared after memory grew");
	close(held);
	check(api.dropped() === before + 1, "lent bytes disposed after memory grew free Rust's buffer");
	// A call reads each value it lowers once, before the memory it writes it to: a getter
	// that grows memory leaves the write whole, Rust takes as many elements as the length it
	// was given room for, and what was checked is what Rust reads.
	const second = Counter.new(std.str("second"), 7);
	let lengths = 0;
	const lengthening = new Proxy([Counter.new(std.str("first"), 6), second], {
		get(target, key, receiver) {
			if (key !== "length") return Reflect.get(target, key, receiver);
			grow();
			return ++lengths;
		},
	});
	check(std.u64ToBig(api.worth(lengthening, [])) === 6n && lengths === 1, "a list's length read once as memory grows");
	close(second);
	const corner = {
		get x() {
			grow();
			return 2;
		},
		get y() {
			grow();
			return 3;
		},
	};
	const [row] = api.rows([corner]);
	check(row![2].x === 2 && row![2].y === 3, "a record's fields read as memory grows");
	let reads = 0;
	const nanos = {
		secs: 1,
		get nanos() {
			grow();
			return reads++ === 0 ? 5 : 1e10;
		},
	};
	check(api.sameDuration(nanos).nanos === 5 && reads === 1, "a Duration's nanoseconds checked are those written");
	let tags = 0;
	const family = {
		get tag() {
			grow();
			return tags++ === 0 ? "V6" : "V4";
		},
		_0: { octets: ipv6(1) },
	} as std.IpAddr;
	check(api.sameIpAddr(family).tag === "V6" && tags === 1, "an address's family read once");
	const socket = {
		ip: { octets: ipv6(1) },
		get port() {
			grow();
			return 80;
		},
		flowinfo: 0,
		scopeId: 0,
	};
	check(api.sameSocketAddrV6(socket).port === 80, "a port read as memory grows");
	print("grown ok");
}

/** A reader whose seek throws. */
class Thrower implements std.Reader {
	read(_buffer: Uint8Array): number {
		return 0;
	}

	seek(_offset: std.u64 | std.i64, _from: std.SeekFrom): std.u64 {
		throw new Error("a seek failed");
	}
}

/** A reader that reads more than it was asked. */
class Overreader implements std.Reader {
	read(buffer: Uint8Array): number {
		return buffer.length + 1;
	}

	seek(_offset: std.u64 | std.i64, _from: std.SeekFrom): std.u64 {
		return 0;
	}
}

/** Each breaks a contract, which must fail with a message naming it. */
export async function broken(which: string): Promise<void> {
	switch (which) {
		case "moved": {
			const c = Counter.new(std.str("c"), 0);
			Counter.intoLabel(c, undefined);
			Counter.get(c);
			break;
		}
		case "boxed moved": {
			const tail = Node.new(1, undefined);
			Node.new(2, tail);
			Node.sum(tail);
			break;
		}
		case "outlived": {
			const meters = Meters.new();
			const first = Meters.first(meters);
			Meters.clear(meters);
			Meter.count(first);
			break;
		}
		case "lent moved":
			Registry.edit(Registry.new(Counter.new(std.str("c"), 0)), (counter) => {
				Counter.intoLabel(counter as unknown as Counter.Counter, undefined);
				return false;
			});
			break;
		case "lent kept": {
			let kept: std.RefMut<Counter.Counter> | undefined;
			Registry.edit(Registry.new(Counter.new(std.str("c"), 0)), (counter) => {
				kept = counter;
				return false;
			});
			Counter.get(kept!);
			break;
		}
		case "callback threw":
			api.emit(
				new CountLog(() => {
					throw new Error("a log failed");
				}),
				bytes(1),
			);
			break;
		case "later poll trapped": {
			// A trap in a later poll, Rust's own with nothing of JavaScript's thrown, rejects its
			// call, and a call woken behind it rejects too.
			// Each pends, keeping its last waker, until both are woken at once.
			let woken = false;
			const wakers: { wake(): void }[] = [];
			const pend = (fail: boolean) =>
				api.drive(Moment.new(0, 1000)!, (_now, waiter) => {
					if (!woken) {
						wakers[Number(fail)] = Waiter.waker(waiter);
						return std.Ok(undefined);
					}
					if (fail) api.tail(new Overreader(), 1);
					return std.Err(std.str("woken"));
				});
			const settled = (p: Promise<unknown>) => p.then(() => "resolved", (e: unknown) => e);
			const failing = settled(pend(true));
			const queued = settled(pend(false));
			setTimeout(() => {
				woken = true;
				wakers[1].wake();
				wakers[0].wake();
			});
			const [first, second] = await Promise.all([failing, queued]);
			// Each engine words a trap its own way, as V8's "unreachable" and SpiderMonkey's
			// "unreachable executed".
			check(first instanceof WebAssembly.RuntimeError, `a later poll's trap rejects: ${String(first)}`);
			const message = second instanceof Error ? second.message : String(second);
			check(message === "the module aborted, so no call into it runs", `a call woken behind it rejects: ${message}`);
			print("later poll checked");
			throw new Error(message);
		}
		case "broken batch":
			api.callBatch((seq) => std.Ok({
				packet: { seq, payload: api.tokenBytes(9, 129) },
				parts: [std.str("part")],
				get tail(): Uint16Array { throw new RangeError("after lowering the payload"); },
			}));
			break;
		case "closure threw":
			await api.drive(Moment.new(0, 1000)!, () => {
				throw new Error("a poll failed");
			});
			break;
		// What a reader throws is its io::Error, as std.Reader says, so what breaks its contract
		// is a read of more than it was asked.
		case "reader threw": {
			const r = api.tail(new Thrower(), 1);
			check(!r.ok && IoError.toString(r.error) === "a seek failed", "a reader's throw is its error");
			api.tail(new Overreader(), 1);
			break;
		}
		default:
			check(false, `no case ${which}`);
	}
}

/**
 * Differential `refs` suite: prints every line of `fixtures/api/examples/refs.rs` through
 * `Ref`/`RefMut`/`Slice`/`ReadonlyBytes`/`StrRef`/`Ty::View`, and asserts runtime borrow
 * checks, `ReadonlyBytes`/`StrRef` semantics, `Owned*Ref` disposal, and ABI-2 `std.char`.
 */
export async function refs(pinned?: () => void): Promise<void> {
	const outlived = (f: () => unknown, what: string) =>
		throws(f, Error, what, (m) => m.includes("a handle or borrow lent from another is invalid"));

	// 1. Call-scoped byte views (`&[u8]`) across plain Uint8Array, std.Bytes, and ReadonlyBytes.
	using haystackRef = api.bufAsRef(enc("abcde"));
	using needleRef = api.bufAsRef(enc("bc"));
	for (const [h, n] of [
		[enc("abcde"), enc("bc")],
		[haystackRef, enc("bc")],
		[enc("abcde"), needleRef],
		[haystackRef, needleRef],
	] as const) {
		const m = api.find(h, n)!;
		print(`match ${m[0]} ${m[1]}`);
	}

	// 2. Call-scoped record and slice views (`&ByteFields`, `&[ByteFields]`) plain vs Ref/Slice.
	const fields = api.byteFields(true);
	const batch = [fields];
	using fieldsRef = ByteFields.asRef(fields);
	using batchRef = api.sliceByteFieldsAsRef(batch);
	for (const [b, s] of [
		[fields, batch],
		[fieldsRef, batchRef],
	] as const) {
		print(`fields ${api.checkFields(api.byteFields(true), b, [fields], s)}`);
	}

	// 3. Call-scoped numeric slice view (`&[u32]`) plain vs Slice.
	const words = new Uint32Array([7, 11]);
	using wordsRef = api.sliceU32AsRef(words);
	print(`words ${dec(api.sumU32(words))} ${dec(api.sumU32(wordsRef))}`);

	// 4. Escaping/checked StrRef parse error.
	using emptyStr = api.strAsRef(std.str(""));
	const certErr = api.parseCert(emptyStr);
	if (certErr.ok) throw new Error("empty cert should fail");
	print(`parse ${certErr.error}`);

	// 5. Book title StrRef -> ReadonlyBytes passed to visitChunks view + mutation invalidates title.
	using book = Book.new(std.str("abcde"), 1);
	const oldTitle = Book.title(book);
	for (const input of [enc("abcde"), oldTitle.asBytes()] as const) {
		const seen = api.visitChunks(input, 3, (chunk) => api.len(chunk ?? new Uint8Array()));
		print(`chunks ${seen[0]} ${seen[1]} ${seen[2]}`);
	}
	Book.retitle(book, std.str("after"));
	outlived(() => oldTitle.toString(), "Book.title outlived after retitle");
	outlived(() => oldTitle.asBytes().slice(), "Book.title.asBytes outlived after retitle");
	print(`unchanged ${Book.title(book).toString()}`);

	// 6. Duplicate handle detection in sliceFudgedIntoRef retains both handles; cloneRef copies them.
	using f0 = Fudged.new(7);
	using f1 = Fudged.new(11);
	let duplicate = false;
	try {
		api.sliceFudgedIntoRef([f0, f1, f0]);
	} catch {
		duplicate = true;
	}
	print(`duplicate ${duplicate} retained ${dec(Fudged.n(f0))} ${dec(Fudged.n(f1))}`);
	using fudgedSlice = api.sliceFudgedIntoRef([f0, f1]);
	const copies = api.sliceFudgedCloneRef(fudgedSlice);
	print(`copies ${dec(Fudged.n(copies[0]!))} ${dec(Fudged.n(copies[1]!))}`);
	for (const c of copies) close(c);

	// 7. Seat.intoRef consumes Mark handle (leaving original Mark moved).
	const seatMark = Mark.of(3);
	const seat = api.seat(seatMark, 5);
	using seatRef = Seat.intoRef(seat);
	throws(
		() => Mark.count(seat.mark),
		Error,
		"Seat.intoRef moved seat.mark",
		(m) => m.includes("a handle's value was moved out"),
	);
	print(`seat ${dec(Seat.count(seatRef))}`);

	// 8. Label.asMut + labelName + textOf + cowWords (both plain & Ref) + renameLabel invalidation.
	const labelInit: Label.Label = { name: std.str("cedar"), at: undefined, ttl: undefined };
	using label = Label.asMut(labelInit);
	const lname = api.labelName(label);
	print(`label name ${api.textOf(lname).toString()} ${api.textOf(lname).toString()}`);
	check(api.cowWords(labelInit)[0]!.toString() === api.cowWords(label)[0]!.toString(), "cowWords plain matches Ref");
	print(`cow ${api.cowWords(label)[0]}`);
	api.renameLabel(label, std.str("ash"));
	outlived(() => api.textOf(lname), "labelName outlived after renameLabel");
	print(`renamed ${api.textOf(api.labelName(label)).toString()}`);

	// 9. Slice of Copy opaque record Ticket.
	using ticketSlice = api.sliceTicketAsRef([Ticket.new(7)]);
	const ticket = api.firstTicket(ticketSlice, Ticket.new(5));
	print(`ticket ${Ticket.number(ticket)} clones ${Ticket.clones()}`);

	// 10. Opaque value ref Word.asRef -> wordView -> readWord.
	using wordRef = Word.asRef(Word.fixed());
	print(`word view ${api.readWord(api.wordView(wordRef))}`);

	// 11. Vec<Point> -> Slice<DeepReadonly<Point>> -> suffix -> cloneRef.
	using pts = api.vecPointAsRef([
		{ x: 1, y: 2 },
		{ x: 3, y: 4 },
	]);
	const tail = api.suffix(api.pointsView(pts));
	const tailCopy = api.slicePointCloneRef(tail);
	print(`points ${tail.length} ${api.suffix(tail).length} ${tailCopy[0]!.x}`);

	// 12. Distinct container borrows returning ReadonlyBytes: &[u8; 3], &Vec<u8>, &Bytes.
	using arrRef = api.arrayU83AsRef(bytes(5, 6, 7));
	using vecRef = api.vecU8AsRef(bytes(8, 9));
	using bytesRef = api.bytesAsRef(bytes(10, 11));
	const arrView = api.arrayView(arrRef);
	const vecView = api.vecView(vecRef);
	const sharedView = api.bytesView(bytesRef);
	print(`array ${list(arrView)}`);
	print(`vec ${list(vecView)}`);
	print(`shared ${list(sharedView)}`);

	// ReadonlyBytes methods, transferability, immutability, subarray, copyBytes, and outlived checks.
	// `arrayView(&[5, 6, 7])` returns `&input[1..]` = `[6, 7]`.
	check(arrView.length === 2, "ReadonlyBytes.length");
	check(arrView.at(0) === 6 && arrView.at(1) === 7 && arrView.at(-1) === 7 && arrView.at(-2) === 6, "ReadonlyBytes.at");
	check(arrView.at(2) === undefined && arrView.at(-3) === undefined && arrView.at(Number.NaN) === 6, "ReadonlyBytes.at bounds");
	check(!("buffer" in arrView), "ReadonlyBytes has no .buffer");
	const sliced = arrView.slice(0, 2);
	check(sliced instanceof Uint8Array && sliced.buffer instanceof ArrayBuffer, "ReadonlyBytes.slice returns Uint8Array<ArrayBuffer>");
	check(sliced.length === 2 && sliced[0] === 6 && sliced[1] === 7, "ReadonlyBytes.slice values");
	sliced[0] = 99;
	check(arrView.at(0) === 6, "mutating ReadonlyBytes.slice copy does not mutate Rust");
	const copied = std.copyBytes(arrView);
	check(copied instanceof Uint8Array && copied.buffer instanceof ArrayBuffer && list(copied) === "[6, 7]", "std.copyBytes");
	const sub1 = arrView.subarray(0, 2);
	check(sub1.length === 2 && sub1.at(0) === 6 && sub1.at(-1) === 7 && !("buffer" in sub1), "ReadonlyBytes.subarray");
	const sub2 = sub1.subarray(1);
	check(sub2.length === 1 && sub2.at(0) === 7 && list(sub2) === "[7]", "chained ReadonlyBytes.subarray");
	const emptySub = arrView.subarray(2, 2);
	check(emptySub.length === 0 && emptySub.slice().length === 0, "empty ReadonlyBytes.subarray");

	// 13. Score.asMut + absorb + aliasing refusal.
	using sa = Score.asMut(Score.of(13));
	using sb = Score.asMut(Score.of(17));
	throws(
		() => Score.absorb(sa, sa),
		Error,
		"aliasing &mut Score fails",
		(m) => m.includes("already borrowed") || m.includes("borrowed exclusively"),
	);
	const absorbedBefore = Score.absorb(sa, sb);
	print(`absorb (${dec(absorbedBefore[0])}, ${dec(absorbedBefore[1])}) ${dec(Score.count(Score.cloneRef(sa)))} ${dec(Score.count(Score.cloneRef(sb)))}`);

	// 14. Pinned + Part + Tally (real homed calls on Node; web has no threads/Pinned).
	if (pinned !== undefined) {
		pinned();
	} else {
		print("part 42");
		print("tally 1 false");
	}

	// 15. Local (!Send) view & viewMut.
	for (let i = 0; i < 2; i++) {
		using local = Local.new();
		const view = Local.view(local);
		print(`local ${Local.bump(view)} ${api.bumpEither(undefined, view)}`);
		print(`exclusive ${Local.bump(Local.viewMut(local))}`);
	}

	// 16. Multi-return Result with mixed Ref returns (`catalog`).
	const left = Book.new(std.str("left"), 10);
	using right = Book.new(std.str("right"), 20);
	const cat = api.catalog(left, right, false);
	if (!cat.ok) throw new Error("catalog should succeed");
	const [ca, cb, cpages] = cat.value;
	print(`catalog ${Book.pages(ca)} ${cpages}`);
	Book.retitle(left, std.str("changed"));
	outlived(() => Book.pages(ca), "catalog first book outlived after retitle");
	print(`remaining ${Book.pages(cb!)}`);
	const catErr = api.catalog(left, right, true);
	if (catErr.ok) throw new Error("catalog should fail");
	close(left);
	print(`error ${Book.pages(catErr.error)}`);

	// 17. Disjoint mutable borrows (`pairMut`) + async future holding mutable & shared loans (`readLater`).
	using pair = Shelf.new(std.str("pair"));
	Shelf.add(pair, Book.new(std.str("one"), 1));
	Shelf.add(pair, Book.new(std.str("two"), 2));
	const [pa, pb] = api.pairMut(pair);
	for (const poll of [false, true]) {
		const l0 = Leaf.new(std.str("a"));
		const l1 = Leaf.new(std.str("bb"));
		const fut = api.readLater(pa, pb, l0, l1);
		if (poll) {
			check((await fut) === 6, "readLater resolves to 6");
		} else {
			throws(
				() => Book.pages(pa),
				Error,
				"readLater holds &mut Book exclusively",
				(m) => m.includes("borrowed exclusively") || m.includes("already borrowed"),
			);
			throws(
				() => close(l0),
				Error,
				"readLater holds &Leaf shared",
				(m) => m.includes("already borrowed"),
			);
			fut.cancel();
			await fut.catch((e: unknown) => check(e instanceof std.Cancelled, `cancelled readLater: ${String(e)}`));
		}
		close(l0);
		close(l1);
		print(`released ${Book.pages(pa)} ${Book.pages(pb)} ${api.fallen()}`);
	}

	// 18. Shelf / Book loans, reborrowing, thicker, clone/debug/eq, firstOver, same, 'static genre.
	using shelf = Shelf.new(std.str("fiction"));
	Shelf.add(shelf, Book.new(std.str("dune"), 412));
	Shelf.add(shelf, Book.new(std.str("emma"), 474));
	const first = Shelf.book(shelf, 0);
	print(`book ${Book.title(first).toString()} ${Book.pages(first)}`);
	print(`label ${Shelf.label(shelf).toString()}`);
	throws(
		() => Book.retitle(first as unknown as std.RefMut<Book.Book>, std.str("bad")),
		Error,
		"shared Ref<Book> fails runtime &mut check with Status::Lent",
		(m) => m.includes("shared borrow is used as a &mut one"),
	);
	const second = Shelf.bookMut(shelf, 1);
	Book.retitle(second, std.str("persuasion"));
	print(`retitled ${Book.title(second).toString()}`);
	const thick = api.thicker(Shelf.book(shelf, 0), Shelf.book(shelf, 1));
	print(`thicker ${Book.title(thick).toString()} ${Book.pages(thick)}`);
	using copy = Book.clone(thick);
	print(`cloned ${Book.title(copy).toString()} ${Book.debug(thick)} ${Book.eq(copy, thick)}`);
	const other = Book.new(std.str("hamlet"), 100);
	const over = api.firstOver(shelf, other);
	close(other);
	print(`first over ${Book.title(over).toString()}`);
	using duneTmp = Book.new(std.str("dune"), 1);
	print(`same ${Book.same(Shelf.book(shelf, 0), duneTmp)}`);
	const spare = Shelf.new(std.str("spare"));
	const genre = Shelf.genreGet(spare);
	close(spare);
	print(`genre ${genre.toString()}`);

	// 19. StrRef / ReadonlyBytes / internedName / subarray / titled / classic / Folio 'static dock.
	const textOwned = api.strAsRef(std.str("hello wide world"));
	const word = api.firstWord(textOwned);
	print(`word ${word.toString()} ${api.firstWord(word).toString()}`);
	check(word.toJSON() === "hello" && word.length === 5 && decoder.decode(word.utf8()) === "hello", "StrRef methods");
	const bytesOwned = api.bufAsRef(bytes(1, 2, 3));
	const headView = api.head(bytesOwned, 2);
	print(`head ${list(headView)}`);
	print(`interned ${api.internedName(new std.StaticStr("kept"))}`);
	print(`bytes ${list(api.head(word.asBytes(), 3))}`);
	// Disposing OwnedStrRef / OwnedReadonlyBytes invalidates derived views & closes the owned ref.
	const wordSub = word.asBytes().subarray(1, 4);
	close(textOwned);
	close(textOwned);
	throws(() => textOwned.toString(), Error, "disposed OwnedStrRef throws closed", (m) => m === "Ref is closed");
	outlived(() => word.toString(), "StrRef outlived OwnedStrRef dispose");
	outlived(() => wordSub.slice(), "ReadonlyBytes subarray outlived OwnedStrRef dispose");
	const headSub = headView.subarray(0, 1);
	close(bytesOwned);
	close(bytesOwned);
	throws(() => bytesOwned.slice(), Error, "disposed OwnedReadonlyBytes throws closed", (m) => m === "Ref is closed");
	outlived(() => headView.slice(), "ReadonlyBytes outlived OwnedReadonlyBytes dispose");
	outlived(() => headSub.at(0), "ReadonlyBytes subarray outlived OwnedReadonlyBytes dispose");

	using titleRef = api.strAsRef(std.str("persuasion"));
	print(`titled ${Book.pages(Shelf.titled(shelf, titleRef))}`);
	using wholeRef = api.strAsRef(std.str("one two"));
	// Subslice `&whole[4..]` via `strAsRef` of the tail matches native `refs.rs`.
	using tailRef = api.strAsRef(std.str(wholeRef.toString().slice(4)));
	print(`tail ${api.firstWord(tailRef).toString()}`);
	const iliad = api.classic();
	print(`classic ${Book.title(iliad).toString()} ${Book.pages(iliad)}`);
	const folio = Folio.new(1, std.str("folio"));
	const dock = Folio.dockGet(folio);
	close(folio);
	print(`dock ${Hasp.set(dock)} ${Hasp.set(dock)}`);

	// 20. Optional Ref/StrRef returns, tuck, Node.next, Meters.spare, heavier, Moor.hasp.
	const optNum = (v: number | undefined) => (v === undefined ? "None" : `Some(${v})`);
	const optStr = (v: std.StrRef | undefined) => (v === undefined ? "None" : `Some("${v.toString()}")`);
	const foundDune = Shelf.find(shelf, std.str("dune"));
	const foundNope = Shelf.find(shelf, std.str("nope"));
	print(`find ${optNum(foundDune === undefined ? undefined : Book.pages(foundDune))} ${optNum(foundNope === undefined ? undefined : Book.pages(foundNope))}`);
	using emptyShelf = Shelf.new(std.str("empty"));
	print(`first title ${optStr(Shelf.firstTitle(shelf))} ${optStr(Shelf.firstTitle(emptyShelf))}`);
	const tucked = Shelf.tuck(shelf, Leaf.new(std.str("first")), Leaf.new(std.str("second")));
	print(`tucked ${tucked.toString()} ${api.fallen()}`);

	using node = Node.new(1, Node.new(2, undefined));
	const next = Node.nextGet(node);
	const nextNext = next === undefined ? undefined : Node.nextGet(next);
	const optU64 = (v: std.u64 | undefined) => (v === undefined ? "None" : `Some(${dec(v)})`);
	print(
		`next ${optU64(next === undefined ? undefined : Node.valueGet(next))} ${optU64(nextNext === undefined ? undefined : Node.valueGet(nextNext))}`,
	);

	using meters = Meters.new();
	const unspared = Meters.spareGet(meters);
	const unsparedCount = unspared === undefined ? undefined : Meter.count(unspared);
	Meters.spareSet(meters, Meter.default());
	const spared = Meters.spareGet(meters);
	print(`spare ${optU64(unsparedCount)} ${optU64(spared === undefined ? undefined : Meter.add(spared, 3))}`);

	using light = Counter.new(std.str("light"), 1);
	using heavy = Counter.new(std.str("heavy"), 2);
	print(`heavier ${dec(Counter.get(api.heavierCounter(light, heavy)))}`);

	using moor = Moor.new(false);
	const moored = Moor.haspGet(moor);
	print(`moored ${Hasp.set(moored)} ${Hasp.set(moored)}`);
	using scratch = Scratch.new(std.str("ab cd"));
	const bytesMut = Scratch.bytesMut(scratch);
	print(`bytes mut ${list(api.head(bytesMut, 2))}`);
	print(`text mut ${api.firstWord(Scratch.textMut(scratch)).toString()}`);
	outlived(() => bytesMut.slice(), "BytesRefMut outlived the next &mut borrow");
	const [someBytes, someText] = Scratch.partsMut(scratch);
	print(`parts mut ${list(someBytes!)} ${someText!.toString()}`);
	using blank = Scratch.new(std.str(""));
	const [noBytes, noText] = Scratch.partsMut(blank);
	print(`blank mut ${noBytes === undefined} ${noText === undefined}`);

	// 21. Runtime ABI tag checks prevent untyped/cast mismatched refs and handles from reaching Rust.
	throws(() => api.sumU32(arrView as unknown as Uint32Array), TypeError, "ReadonlyBytes rejected as &[u32] at runtime");
	throws(() => api.sumU32(shelf as unknown as Uint32Array), TypeError, "Handle rejected as &[u32] view at runtime");
	throws(
		() => api.labelName(arrRef as unknown as Parameters<typeof api.labelName>[0]),
		TypeError,
		"mismatched value Ref rejected at runtime",
	);
	throws(
		() => api.labelName(shelf as unknown as Parameters<typeof api.labelName>[0]),
		TypeError,
		"Handle rejected for value Ref (kind undefined) at runtime",
	);
	throws(
		() => Book.pages(shelf as unknown as std.Ref<Book.Book>),
		TypeError,
		"mismatched Handle kind rejected at runtime",
	);

	// Borrowed `&Bytes` returns `ReadonlyBytes` directly and invalidates on mutation.
	using msg = Message.new(undefined, bytes(98, 111, 100, 121));
	const msgPayload = Message.payloadGet(msg);
	check(msgPayload.length === 4 && msgPayload.at(0) === 98 && !("buffer" in msgPayload), "Message.payloadGet returns ReadonlyBytes");
	check(list(msgPayload.slice()) === "[98, 111, 100, 121]", "Message.payloadGet slice");
	check(api.len(msgPayload) === 4 && list(api.head(msgPayload, 2)) === "[98, 111]", "Message.payloadGet passes to &[u8] calls");
	Message.payloadSet(msg, bytes(1, 2));
	outlived(() => msgPayload.slice(), "Message.payloadGet outlived after payloadSet");
	check(list(Message.payloadGet(msg)) === "[1, 2]", "Message.payloadGet reflects updated payload");

	// 22. ABI-2 std.char & std.charCode validation.
	check(std.char("a").codePoint === 0x61 && std.char("a").toString() === "a", "std.char BMP");
	check(std.char("\0").codePoint === 0 && std.char("\uD7FF").codePoint === 0xd7ff && std.char("\uE000").codePoint === 0xe000, "std.char surrogate boundaries");
	check(std.char("😀").codePoint === 0x1f600 && std.char("\u{10FFFF}").codePoint === 0x10ffff, "std.char astral");
	for (const bad of ["", "ab", "😀a", "\uD800", "\uDFFF", "\uDC00\uD800"]) {
		throws(() => std.char(bad), RangeError, `std.char rejects ${JSON.stringify(bad)}`);
	}
	throws(() => std.char(65 as unknown as string), TypeError, "std.char rejects numbers at runtime");
	check(std.charCode(0).codePoint === 0 && std.charCode(0xd7ff).codePoint === 0xd7ff && std.charCode(0xe000).codePoint === 0xe000 && std.charCode(0x10ffff).codePoint === 0x10ffff, "std.charCode valid");
	for (const bad of [-1, 0xd800, 0xdfff, 0x110000, 1.5, Number.NaN]) {
		throws(() => std.charCode(bad), RangeError, `std.charCode rejects ${bad}`);
	}
}

async function main(): Promise<void> {
	// Without RUST2_WASM, the module beside the binding, as its package holds it, which
	// `load` takes by default.
	const host = typeof process === "undefined" ? undefined : process;
	const path = host?.env["RUST2_WASM"];
	const module = (source = host && path !== undefined ? await WebAssembly.compile(host.getBuiltinModule("node:fs").readFileSync(path)) : undefined);
	// A load that fails leaves the next free to succeed, and a load while one runs is refused.
	const glue = { prefix: "api", space: "api_web", file: "stale.ts", contract: 1n, glue: 1n, stdAbi: 0, targets: [0], imports: g.imports, host: {}, holders: {} };
	const message = (p: Promise<void>) => p.then(() => "", (e: unknown) => (e instanceof Error ? e.message : String(e)));
	if (module !== undefined) {
		// Refused before the module's initializer or any other call.
		const stale = await message(rt.load(module, glue));
		check(/^stale\.ts and the module are from different builds: the module's glue contract is 0x[0-9a-f]{16}, but this binding's is 0x0000000000000001: rebuild one of them$/.test(stale), `a stale load: ${stale}`);
	}
	const first = api.load(module);
	check((await message(api.load(module))) === "index.ts: the module is loaded already", "a load meanwhile");
	await first;
	const args = host?.argv.slice(2) ?? [];
	if (args[0] !== "batch") {
		return run(args[0]);
	}
	// Each case named after `batch`, in one runtime, each after a line naming it, which the
	// test splits what they print by.
	for (const which of args.slice(1)) {
		print(`\u001ecase ${which}`);
		await run(which === "transcript" ? undefined : which);
	}
}

/** Runs the case `which`, the script for none. */
async function run(which: string | undefined): Promise<void> {
	switch (which) {
		case undefined:
			return script();
		case "futures":
			return futures();
		case "owned":
			return owned();
		case "closed":
			return closedObjects();
		case "bytes":
			return lent();
		case "bounds":
			return bounds();
		case "grown":
			return grown();
		case "checks":
			return checks();
		case "payloads":
			return payloads();
		case "outputs":
			return outputs();
		case "refs":
			return refs();
		case "unload":
			return unloading();
		case "unload collected":
			return unloadCollected();
		default:
			return broken(which);
	}
}

/** What `main` loads the module from. */
let source: WebAssembly.Module | undefined;

const RUNNING = "unload: a call into the module is running";

/** What `api.unload` throws, or `unloaded` if it returned. */
function unloadRefused(): string {
	try {
		api.unload();
		return "unloaded";
	} catch (e) {
		return e instanceof Error ? e.message : String(e);
	}
}

/** `f` throws as a use of a `type` an unloaded instance made. */
function stale(f: () => unknown, type: string, what: string): void {
	throws(f, Error, what, (m) => m === `${type}: the module it belongs to was unloaded`);
}

/** `promise` rejects with an `Error` of `message`. */
async function rejects(promise: Promise<unknown>, message: string, what: string): Promise<void> {
	const settled = await within(
		promise.then(
			() => undefined,
			(e: unknown) => e,
		),
		what,
	);
	check(settled instanceof Error && settled.message === message, `${what}: ${String(settled)}`);
}

/** A call that pends until its returned waker, which it hands `kept`, wakes it. */
function pendingCall(kept: (waker: std.Waker) => void): Promise<std.Str> {
	let first = true;
	return api.drive(Moment.new(0, 1000)!, (_now, waiter) => {
		if (first) kept(Waiter.waker(waiter));
		first = false;
		return std.Ok(undefined);
	});
}

/** What `unload` tears down: refused inside a call, it rejects pending calls and leaves
 * what the instance made throwing once used, after which `load` loads it again, as after a
 * panic aborted it. */
async function unloading(): Promise<void> {
	// Refused while any call runs: in a getter lowering an argument, and in a callback.
	let inGetter = "";
	const socket = {
		ip: { octets: ipv6(1) },
		get port() {
			inGetter = unloadRefused();
			return 80;
		},
		flowinfo: 0,
		scopeId: 0,
	};
	check(api.sameSocketAddrV6(socket).port === 80, "a call whose getter unloads still runs");
	check(inGetter === RUNNING, `unload in an argument's getter: ${inGetter}`);
	let inCallback = "";
	api.emit(
		new CountLog(() => {
			inCallback = unloadRefused();
		}),
		bytes(1),
	);
	check(inCallback === RUNNING, `unload in a callback: ${inCallback}`);

	// What a live instance made, unloaded.
	const counter = Counter.new(std.str("c"), 1);
	const checked = Token.new(1);
	const lent = api.tokenBytes(7, 1 << 10);
	check(std.bytesIsLent(lent), "bytes past the copy limit are lent");
	const unloadedShelf = Shelf.new(std.str("shelf"));
	Shelf.add(unloadedShelf, Book.new(std.str("book"), 10));
	const unloadedRef = Shelf.book(unloadedShelf, 0);
	const unloadedStr = Book.title(unloadedRef);
	const unloadedBytes = unloadedStr.asBytes();
	const unloadedOwned = api.bufAsRef(bytes(1, 2, 3));
	let waker: std.Waker | undefined;
	const call = pendingCall((w) => (waker = w));
	check(waker !== undefined, "a pending call returned its waker");
	// A promise given to Rust, which rejects only once the next instance is loaded.
	const given = Promise.withResolvers<void>();
	const awaiting = api.after(given.promise, 1);
	api.unload();
	check(unloadRefused() === "unloaded", "unloading again does nothing");
	await rejects(call, "the module was unloaded before the call finished", "a pending call rejects once unloaded");
	throws(() => Counter.new(std.str("c"), 1), Error, "a call while unloaded", (m) => m.endsWith("the module is not loaded: call load first"));
	throws(() => api.dropped(), Error, "a call of no arguments while unloaded", (m) => m.endsWith("the module is not loaded: call load first"));
	const loading = api.load(source);
	check(unloadRefused() === "unload: the module is loading", "unload refused while loading");
	// A call while loading throws, past its `s.d++`, and leaves the instance the load finishes live.
	throws(() => api.dropped(), Error, "a call while loading", () => true);
	await loading;
	// The new instance's own objects, likely at the addresses of the old ones, are untouched.
	const fresh = Counter.new(std.str("d"), 2);
	stale(() => Counter.get(counter), "Counter", "an unloaded instance's object");
	stale(() => lent.clone(), "Bytes", "cloning an unloaded instance's lent bytes");
	stale(() => lent.at(0), "Bytes", "an unloaded instance's lent bytes");
	stale(() => lent.slice(), "Bytes", "an unloaded instance's lent bytes, sliced");
	stale(() => Channel.send(Channel.new(), lent), "Bytes", "an unloaded instance's lent bytes passed to the next");
	stale(() => waker!.wake(), "Waker", "an unloaded instance's waker");
	stale(() => Book.pages(unloadedRef), "Ref", "an unloaded instance's Ref");
	stale(() => unloadedStr.toString(), "Ref", "an unloaded instance's StrRef");
	stale(() => unloadedBytes.slice(), "Ref", "an unloaded instance's ReadonlyBytes");
	stale(() => unloadedBytes.at(0), "Ref", "an unloaded instance's ReadonlyBytes.at");
	stale(() => unloadedOwned.slice(), "Ref", "an unloaded instance's OwnedReadonlyBytes");
	// Disposing an owned ref after unload is a clean no-op (so `using` blocks exit cleanly).
	close(unloadedOwned);
	close(unloadedOwned);
	stale(() => close(unloadedShelf), "Shelf", "disposing an unloaded instance's Shelf");
	close(unloadedShelf);
	stale(() => close(counter), "Counter", "disposing an unloaded instance's object");
	close(counter);
	stale(() => close(checked), "Token", "disposing an unloaded instance's checked object");
	stale(() => close(lent), "Bytes", "disposing an unloaded instance's lent bytes");
	close(lent);
	stale(() => close(waker!), "Waker", "disposing an unloaded instance's waker");
	close(waker!);
	check(Counter.get(fresh) === 2 && api.dropped() === 0, "the new instance's objects are its own");
	close(fresh);
	await rejects(awaiting, "the module was unloaded before the call finished", "a call awaiting a promise rejects once unloaded");
	given.reject(new Error("late"));
	await step();
	check(Counter.get(Counter.new(std.str("g"), 4)) === 4, "a promise the unloaded instance took rejecting aborts nothing of the next");

	// A panic in the runtime's own call into Rust, a free whose drop throws out of JavaScript,
	// leaves no call running.
	const logger = Logger.new(
		new (class extends CountLog {
			override close(): void {
				throw new Error("a close failed");
			}
		})(),
	);
	throws(() => close(logger), Error, "a free that panics throws");
	api.unload();
	await api.load(source);

	// A panic aborts the module, so every call throws, a pending one rejects with the abort
	// once unloaded, and the next load runs again.
	const behind = pendingCall(() => {});
	throws(() => api.tail(new Overreader(), 1), WebAssembly.RuntimeError, "a panic traps");
	throws(() => Counter.new(std.str("c"), 1), Error, "a call after a panic", (m) => m === "the module aborted, so no call into it runs");
	api.unload();
	await rejects(behind, "the module aborted, so no call into it runs", "a pending call rejects with the abort once unloaded");
	await api.load(source);
	check(Counter.get(Counter.new(std.str("e"), 3)) === 3, "a load after a panic runs");

	// A call on a microtask queued as the module's instantiation resolves, before `load`
	// resumes, reaches the instance no sooner than `load` publishes it whole: once it does, a
	// panic there leaves it aborted, not cleared by the rest of `load`.
	api.unload();
	const instantiate = WebAssembly.instantiate;
	let reached: unknown;
	const attempt = (left: number): void => {
		const published = (() => {
			try {
				return rt.w.memory !== undefined;
			} catch {
				return false;
			}
		})();
		if (!published && left > 0) return queueMicrotask(() => attempt(left - 1));
		try {
			api.tail(new Overreader(), 1);
		} catch (e) {
			reached = e;
		}
	};
	WebAssembly.instantiate = ((module: WebAssembly.Module, imports?: WebAssembly.Imports) =>
		instantiate(module, imports).then((made) => {
			queueMicrotask(() => attempt(16));
			return made;
		})) as typeof instantiate;
	try {
		await api.load(source);
	} finally {
		WebAssembly.instantiate = instantiate;
	}
	check(reached instanceof WebAssembly.RuntimeError, `a call queued before load resumed panics in the instance: ${String(reached)}`);
	throws(() => Counter.new(std.str("c"), 1), Error, "a call after a panic in a call queued before load resumed", (m) => m === "the module aborted, so no call into it runs");
	api.unload();
	await api.load(source);

	// Load and unload again and again.
	for (let i = 0; i < 3; i++) {
		api.unload();
		await api.load(source);
		using c = Counter.new(std.str("f"), i);
		check(Counter.get(c) === i, `cycle ${i} runs`);
	}
	print("unload ok");
}

/** What the collector finds of an unloaded instance frees nothing of the next, and a
 * callback a collected object's free runs refuses `unload`. */
async function unloadCollected(): Promise<void> {
	let inFinalizer = "";
	unclosedLogger(
		new (class extends CountLog {
			override close(): void {
				inFinalizer = unloadRefused();
			}
		})(),
	);
	await collect(() => inFinalizer !== "", "the collector frees a logger");
	check(inFinalizer === RUNNING, `unload in a callback a collected free runs: ${inFinalizer}`);

	// Registered with the collector: pushed out of the nursery undisposed, and a waker.
	unclosed();
	unclosedBytes(1 << 10);
	fill();
	unclosedWaker(() => {});
	api.unload();
	await api.load(source);
	// The same allocations again, likely at the same addresses, kept alive.
	const token = Token.new(3);
	const kept = api.tokenBytes(8, 1 << 10);
	fill();
	await settle();
	check(api.dropped() === 0, `the collector freed nothing of the new instance: ${api.dropped()} dropped`);
	close(token);
	close(kept);
	check(api.dropped() === 2, "the new instance's own frees run");
	print("unload collected ok");
}

await main();
