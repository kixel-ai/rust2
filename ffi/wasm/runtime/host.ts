// The host modules a web module's crates import typed Web APIs from, by token: rust2-ffi
// copies this beside the binding as `host.ts` with only the regions of the modules the
// export's walk found the module reaching, so a module that reaches none ships none. Each
// region is one module, named as the crates' `#[link(wasm_import_module = "...")]` names it,
// with a version a change to its ABI bumps, and holds the object of its functions, each a
// method at one tab. Each runs inside a call out of Rust, and a callback calls back in only
// on a microtask, never inside a call.

import * as rt from "./rt.ts";

// #region host rust2-web/handle@1
/** What `rust2-web-host`'s `JsHandle`, `Js`, and `JsRef` do with the value a token holds. */
const handle = {
	handle_clone(t: number): number {
		return rt.out("a JavaScript value's clone", () => rt.give(rt.find(t)));
	},
	handle_clone_object(t: number): number {
		return rt.out("a JavaScript object's clone()", () => rt.give(rt.find<{ clone(): unknown }>(t).clone()));
	},
	handle_drop(t: number): void {
		rt.out("a JavaScript value's drop", () => rt.dropToken(t));
	},
	handle_close(t: number): void {
		rt.out("a JavaScript object's close()", () => {
			const value = rt.find<{ close(): void }>(t);
			rt.dropToken(t);
			value.close();
		});
	},
	handle_is(t: number, name: number, len: number): number {
		return rt.out("a JavaScript value's class", () => (rt.isInstance(rt.find(t), rt.textAt(name, len)) ? 1 : 0));
	},
};
// #endregion host rust2-web/handle@1

// #region host rust2-web/promise@1
/**
 * A promise `rust2-web-host`'s `JsPromise` awaits: 1 once fulfilled or 2 once rejected, with
 * its outcome, and the wake of the instance that watches it, until released.
 */
type Watch = {
	readonly promise: Promise<unknown>;
	state: 0 | 1 | 2;
	outcome: unknown;
	live: boolean;
};

/** How many watches of the instance of generation `g` each promise has, which hold its call. */
const watching = new WeakMap<Promise<unknown>, { g: number; n: number }>();

/** Count a watch of `promise` in or out, and whether one of the loaded instance's remains. */
function watched(promise: Promise<unknown>, by: 1 | -1): boolean {
	const g = rt.generation();
	const was = watching.get(promise);
	const n = (was?.g === g ? was.n : 0) + by;
	watching.set(promise, { g, n });
	return n > 0;
}

/** Subscribe to `promise`, waking `wake(data)` of the instance of generation `g` once it settles. */
function watch(promise: Promise<unknown>, g: number, wake: number, data: number): Watch {
	const w: Watch = { promise, state: 0, outcome: undefined, live: true };
	const settle = (state: 1 | 2, outcome: unknown): void => {
		if (!w.live || w.state !== 0) return;
		w.state = state;
		w.outcome = outcome;
		rt.callIn(g, wake, data);
	};
	// The promise's own `then`, which a subclass's may still override.
	try {
		Promise.prototype.then.call(
			promise,
			(value) => settle(1, value),
			(reason) => settle(2, reason),
		);
	} catch (e) {
		// Settled now, inside the call, so Rust's next poll finds it with no wake.
		w.state = 2;
		w.outcome = e;
	}
	return w;
}

/** What `rust2-web-host`'s `JsPromise` does with the promise a token holds. */
const promise = {
	promise_watch(t: number, wake: number, data: number): number {
		return rt.out("a promise's watch", () => {
			const p = rt.find<Promise<unknown>>(t);
			rt.dropToken(t);
			watched(p, 1);
			return rt.give(watch(p, rt.generation(), wake, data));
		});
	},
	promise_poll(t: number, out: number): number {
		return rt.out("a promise's poll", () => {
			const w = rt.find<Watch>(t);
			if (w.state === 0) return 0;
			w.live = false;
			rt.dropToken(t);
			watched(w.promise, -1);
			rt.put32(out, rt.give(w.outcome));
			return w.state;
		});
	},
	promise_cancel(t: number): void {
		rt.out("a promise's cancel", () => {
			const w = rt.find<Watch>(t);
			w.live = false;
			rt.dropToken(t);
			// A `std.Call` serves each watch of it, so only the last one's drop cancels it.
			if (!watched(w.promise, -1)) rt.cancelLater(w.promise);
		});
	},
};
// #endregion host rust2-web/promise@1

// #region host rust2-web/streams@1
const utf8 = new TextEncoder();

/** Write at `out` the token of what `f` returns, then 0, or of what it throws, then 1. */
function attempt(out: number, f: () => unknown): number {
	let value: unknown;
	let threw = 0;
	try {
		value = f();
	} catch (e) {
		value = e;
		threw = 1;
	}
	rt.put32(out, rt.give(value));
	return threw;
}

/** Leave `p`'s rejection handled: what it fails with reaches Rust through another promise. */
function quiet(p: Promise<unknown>): void {
	Promise.prototype.then.call(p, undefined, () => {});
}

/** The value of the token `t`, or none for 0. */
function reasonOf(t: number): unknown {
	return t === 0 ? undefined : rt.find(t);
}

/** What `e` says: an error's `message`, or any other value as a string. */
function said(e: unknown): string {
	try {
		if (e instanceof Error || rt.isInstance(e, "DOMException")) return String((e as { message: unknown }).message);
		return String(e);
	} catch {
		return "a value no string shows";
	}
}

/** What `rust2-web-streams`'s readers and writers do with the streams, readers, and writers tokens hold. */
const streams = {
	stream_reader(t: number, out: number): number {
		return rt.out("a ReadableStream's getReader()", () => attempt(out, () => rt.find<ReadableStream>(t).getReader()));
	},
	reader_read(t: number): number {
		return rt.out("a reader's read()", () => rt.give(rt.find<ReadableStreamDefaultReader<unknown>>(t).read()));
	},
	read_result(t: number, out: number): number {
		return rt.out("a read's result", () => {
			const result = rt.find<ReadableStreamReadResult<unknown>>(t);
			if (result.done) return 1;
			rt.put32(out, rt.give(result.value));
			return 0;
		});
	},
	reader_closed(t: number): number {
		return rt.out("a reader's closed", () => rt.give(rt.find<ReadableStreamDefaultReader<unknown>>(t).closed));
	},
	reader_cancel(t: number, reason: number): void {
		rt.out("a reader's cancel()", () => {
			const reader = rt.find<ReadableStreamDefaultReader<unknown>>(t);
			// The cancel settles each pending read first, so the release rejects none.
			quiet(reader.cancel(reasonOf(reason)));
			reader.releaseLock();
		});
	},
	bytes_len(t: number, out: number): number {
		return rt.out("a chunk's length", () => {
			const value = rt.find(t);
			if (!(value instanceof Uint8Array)) return 0;
			// What a wasm32 module cannot hold, no copy into its memory can.
			if (value.length > 0xffffffff) throw new RangeError(`a Uint8Array of ${value.length} bytes outgrows wasm32's memory`);
			rt.put32(out, value.length);
			return 1;
		});
	},
	bytes_copy(t: number, offset: number, dst: number, len: number): void {
		rt.out("a chunk's copy", () => {
			const from = offset >>> 0;
			const n = len >>> 0;
			const bytes = rt.find<Uint8Array>(t).subarray(from, from + n);
			// Rust exposes all `len` bytes as written, so a chunk JavaScript shrank since must not copy short.
			if (bytes.length !== n) throw new RangeError(`a chunk shrank to ${bytes.length} of the ${n} bytes it held`);
			rt.mem().set(bytes, dst >>> 0);
		});
	},
	stream_writer(t: number, out: number): number {
		return rt.out("a WritableStream's getWriter()", () => attempt(out, () => rt.find<WritableStream>(t).getWriter()));
	},
	writer_ready(t: number): number {
		return rt.out("a writer's ready", () => {
			const writer = rt.find<WritableStreamDefaultWriter>(t);
			const size = writer.desiredSize;
			// `ready` is pending exactly while the size is 0 or less, and rejected once it is null.
			return size !== null && size > 0 ? 0 : rt.give(writer.ready);
		});
	},
	writer_write(t: number, data: number, len: number): void {
		rt.out("a writer's write()", () => {
			const at = data >>> 0;
			quiet(rt.find<WritableStreamDefaultWriter>(t).write(rt.mem().slice(at, at + (len >>> 0))));
		});
	},
	writer_write_value(t: number, value: number): void {
		rt.out("a writer's write()", () => quiet(rt.find<WritableStreamDefaultWriter>(t).write(rt.find(value))));
	},
	writer_close(t: number): number {
		return rt.out("a writer's close()", () => rt.give(rt.find<WritableStreamDefaultWriter>(t).close()));
	},
	writer_closed(t: number): number {
		return rt.out("a writer's closed", () => rt.give(rt.find<WritableStreamDefaultWriter>(t).closed));
	},
	writer_abort(t: number, reason: number): void {
		rt.out("a writer's abort()", () => {
			const writer = rt.find<WritableStreamDefaultWriter>(t);
			quiet(writer.abort(reasonOf(reason)));
			writer.releaseLock();
		});
	},
	writer_release(t: number, close: number): void {
		rt.out("a writer's release", () => {
			const writer = rt.find<WritableStreamDefaultWriter>(t);
			if (close !== 0) quiet(writer.close());
			writer.releaseLock();
		});
	},
	error_info(t: number, out: number): number {
		return rt.out("a stream's error", () => {
			const e = rt.find(t);
			rt.put32(out, rt.give(utf8.encode(said(e))));
			if (rt.isInstance(e, "WebTransportError")) {
				const { source, streamErrorCode: code } = e as { source?: unknown; streamErrorCode?: unknown };
				if (source === "session") return 4;
				if (typeof code === "number" && Number.isInteger(code) && code >= 0 && code <= 0xffffffff) {
					rt.put32(out + 4, 1);
					rt.put32(out + 8, code);
				}
				return 3;
			}
			if (rt.isInstance(e, "DOMException") && (e as DOMException).name === "AbortError") return 2;
			return rt.isInstance(e, "TypeError") ? 1 : 0;
		});
	},
};
// #endregion host rust2-web/streams@1

// #region host rust2-web/message@1
// A message crosses as bytes `rust2-web-message`'s value.rs reads and writes: each value is
// a tag, then a number's f64, a bigint's sign byte and u128 magnitude, a string's u32 length
// and UTF-8, a `Uint8Array`'s u32 length and bytes, an array's u32 count and items, or an
// object's u32 count and each key, as a string's, then its value, all little-endian. A
// handle is the next of the message's objects, in the order the bytes reach them: any value
// no plain array or object or `Uint8Array` is. Either side writes a `Handle` for an object
// posting transfers and a `Clone` for one it clones: Rust as its `Handle` says, and an
// arrival as whether its class is `TRANSFERABLE`.
const Tag = {
	Undefined: 0,
	Null: 1,
	False: 2,
	True: 3,
	Number: 4,
	BigInt: 5,
	String: 6,
	Array: 7,
	Object: 8,
	Handle: 9,
	Clone: 10,
	Bytes: 11,
} as const;

/** Why an arrived message has no value Rust holds, as `Unreadable::from_code` reads it. */
const Unreadable = {
	Deserialize: 1,
	Cycle: 2,
	Depth: 3,
	LoneSurrogate: 4,
	BigInt: 5,
	Shared: 6,
} as const;
type Unreadable = (typeof Unreadable)[keyof typeof Unreadable];

/** What an object or a worker's global posts with. */
type Poster = { postMessage(message: unknown, transfer: unknown[]): void };

/**
 * The value Rust encoded in the `len` bytes at `p`, its handles `objects` in order, and those
 * of them it transfers, each once, as a transfer list naming one twice throws.
 */
function built(p: number, len: number, objects: readonly unknown[]): { value: unknown; transfer: unknown[] } {
	const transfer = new Set<unknown>();
	// Nothing below calls into the module, so its memory neither grows nor moves.
	const view = rt.dv();
	const bytes = rt.mem();
	const end = p + len;
	let next = 0;
	const text = (): string => {
		const n = view.getUint32(p, true);
		const s = rt.textAt(p + 4, n);
		p += 4 + n;
		return s;
	};
	const value = (): unknown => {
		const tag = bytes[p++];
		switch (tag) {
			case Tag.Undefined:
				return undefined;
			case Tag.Null:
				return null;
			case Tag.False:
				return false;
			case Tag.True:
				return true;
			case Tag.Number:
				p += 8;
				return view.getFloat64(p - 8, true);
			case Tag.BigInt: {
				const negative = bytes[p] !== 0;
				const n = view.getBigUint64(p + 1, true) | (view.getBigUint64(p + 9, true) << 64n);
				p += 17;
				return negative ? -n : n;
			}
			case Tag.String:
				return text();
			case Tag.Bytes: {
				const n = view.getUint32(p, true);
				// A copy, whose buffer no one else holds, so the post moves it rather than copying again.
				const b = bytes.slice(p + 4, p + 4 + n);
				p += 4 + n;
				transfer.add(b.buffer);
				return b;
			}
			case Tag.Array: {
				const n = view.getUint32(p, true);
				p += 4;
				const items = new Array<unknown>(n);
				for (let i = 0; i < n; i++) items[i] = value();
				return items;
			}
			case Tag.Object: {
				const n = view.getUint32(p, true);
				p += 4;
				const fields: Record<string, unknown> = {};
				for (let i = 0; i < n; i++) {
					const key = text();
					// Defined, not assigned, so a key such as `__proto__` is a field like any other.
					Object.defineProperty(fields, key, { value: value(), enumerable: true, writable: true, configurable: true });
				}
				return fields;
			}
			case Tag.Handle:
				transfer.add(objects[next]);
				return objects[next++];
			case Tag.Clone:
				return objects[next++];
			default:
				throw new Error(`rust2-web-message encoded no tag ${String(tag)}`);
		}
	};
	const v = value();
	if (p !== end || next !== objects.length) throw new Error("rust2-web-message encoded more than one value");
	return { value: v, transfer: [...transfer] };
}

/** A growing buffer of bytes a received message encodes to. */
class Bytes {
	buf = new Uint8Array(64);
	view = new DataView(this.buf.buffer);
	len = 0;

	reserve(n: number): void {
		if (this.len + n <= this.buf.length) return;
		const buf = new Uint8Array(Math.max(this.buf.length * 2, this.len + n));
		buf.set(this.buf.subarray(0, this.len));
		this.buf = buf;
		this.view = new DataView(buf.buffer);
	}

	byte(b: number): void {
		this.reserve(1);
		this.buf[this.len++] = b;
	}

	u32(n: number): void {
		this.reserve(4);
		this.view.setUint32(this.len, n, true);
		this.len += 4;
	}

	text(s: string): void {
		if (!s.isWellFormed()) throw Unreadable.LoneSurrogate;
		this.run(encoder.encode(s));
	}

	/** `b`'s length and bytes. */
	run(b: Uint8Array): void {
		this.u32(b.length);
		this.reserve(b.length);
		this.buf.set(b, this.len);
		this.len += b.length;
	}
}

const encoder = new TextEncoder();

/** Whether `v` is an object whose own fields the message carries, rather than a handle of it. */
function plain(v: object): boolean {
	const proto: unknown = Object.getPrototypeOf(v);
	return proto === Object.prototype || proto === null;
}

/**
 * The classes whose instances posting transfers, as `rust2-web-message`'s `Transferable`
 * names them, so an arrived one Rust posts again moves rather than copies, and one posting
 * can only transfer, such as a `MessagePort`, posts at all.
 */
const TRANSFERABLE = [
	"ArrayBuffer",
	"MessagePort",
	"ReadableStream",
	"WritableStream",
	"TransformStream",
	"VideoFrame",
	"AudioData",
	"OffscreenCanvas",
	"ImageBitmap",
] as const;

/** Whether posting `v` transfers it: whether it is an instance of a `TRANSFERABLE` class. */
function transferable(v: unknown): boolean {
	return TRANSFERABLE.some((name) => rt.isInstance(v, name));
}

/** A received message's bytes and objects, or why Rust can hold none of it. */
type Encoded = { readonly bytes: Uint8Array; readonly objects: unknown[] } | { readonly unreadable: Unreadable };

/** `data`, as it arrived, encoded for Rust, nesting `depth` arrays and objects at most. */
function encoded(data: unknown, depth: number): Encoded {
	const out = new Bytes();
	const objects: unknown[] = [];
	// The arrays and objects the walk is inside, which a cycle would reach again, and those it
	// walked, which a message sharing them would have it walk again, once per path to them, or
	// the transferable objects it reached, which a message sharing them would hand Rust two
	// owners of, each of which posts or closes it.
	const inside = new Set<object>();
	const walked = new Set<object>();
	const value = (v: unknown, level: number): void => {
		switch (typeof v) {
			case "undefined":
				return out.byte(Tag.Undefined);
			case "boolean":
				return out.byte(v ? Tag.True : Tag.False);
			case "number":
				out.byte(Tag.Number);
				out.reserve(8);
				out.view.setFloat64(out.len, v, true);
				out.len += 8;
				return;
			case "bigint": {
				const magnitude = v < 0n ? -v : v;
				if (magnitude >> 128n !== 0n) throw Unreadable.BigInt;
				out.byte(Tag.BigInt);
				out.byte(v < 0n ? 1 : 0);
				out.reserve(16);
				out.view.setBigUint64(out.len, BigInt.asUintN(64, magnitude), true);
				out.view.setBigUint64(out.len + 8, magnitude >> 64n, true);
				out.len += 16;
				return;
			}
			case "string":
				out.byte(Tag.String);
				return out.text(v);
			case "object": {
				if (v === null) return out.byte(Tag.Null);
				if (Object.getPrototypeOf(v) === Uint8Array.prototype) {
					out.byte(Tag.Bytes);
					return out.run(v as Uint8Array);
				}
				const array = Array.isArray(v);
				if (!array && !plain(v)) {
					if (!transferable(v)) {
						objects.push(v);
						return out.byte(Tag.Clone);
					}
					if (walked.has(v)) throw Unreadable.Shared;
					walked.add(v);
					objects.push(v);
					return out.byte(Tag.Handle);
				}
				if (inside.has(v)) throw Unreadable.Cycle;
				if (walked.has(v)) throw Unreadable.Shared;
				if (level === depth) throw Unreadable.Depth;
				inside.add(v);
				walked.add(v);
				if (array) {
					out.byte(Tag.Array);
					out.u32(v.length);
					// A hole reads as `undefined`.
					for (let i = 0; i < v.length; i++) value(v[i], level + 1);
				} else {
					const keys = Object.keys(v);
					out.byte(Tag.Object);
					out.u32(keys.length);
					for (const key of keys) {
						out.text(key);
						value((v as Record<string, unknown>)[key], level + 1);
					}
				}
				inside.delete(v);
				return;
			}
			default:
				// No symbol or function survives a structured clone.
				objects.push(v);
				return out.byte(Tag.Clone);
		}
	};
	try {
		value(data, 0);
	} catch (e) {
		if (typeof e !== "number") throw e;
		// Rust holds none of it, so none of its objects is Rust's to close later.
		closeIn(data);
		return { unreadable: e as Unreadable };
	}
	return { bytes: out.buf.subarray(0, out.len), objects };
}

/** Close each object Rust's drop of it would, a `VideoFrame` or `AudioData`, that `data`'s arrays and plain objects reach. */
function closeIn(data: unknown): void {
	const seen = new Set<object>();
	// A stack, not recursion, as a message too deep to read may be too deep to recurse.
	const stack = [data];
	while (stack.length !== 0) {
		const v = stack.pop();
		if (typeof v !== "object" || v === null || seen.has(v)) continue;
		seen.add(v);
		if (!Array.isArray(v) && !plain(v)) close(v);
		else for (const x of Object.values(v)) stack.push(x);
	}
}

/** Close `o` if Rust's drop of it would: a `VideoFrame`'s or `AudioData`'s. */
function close(o: unknown): void {
	if (rt.isInstance(o, "VideoFrame") || rt.isInstance(o, "AudioData")) (o as { close(): void }).close();
}

/** A `rust2-web-message` `Receiver`'s listener: what arrived unread, and its wake. */
type Listener = {
	readonly queue: Encoded[];
	/** The message the last poll found, which the read copies. */
	current: Encoded | undefined;
	/** Whether the last poll found none, so the next arrival wakes Rust. */
	armed: boolean;
	live: boolean;
};

/** Close each object of `unread` Rust's drop of it would: a `VideoFrame`'s or `AudioData`'s. */
function discard(unread: readonly Encoded[]): void {
	for (const e of unread) if (!("unreadable" in e)) e.objects.forEach(close);
}

/** What `rust2-web-message`'s `post`, `Receiver`, `scope`, and `ArrayBuffer`s do. */
const message = {
	message_post(t: number, p: number, len: number, tokens: number, count: number, error: number): number {
		return rt.out("a message's post", () => {
			const view = rt.dv();
			const objects: unknown[] = [];
			for (let i = 0; i < count; i++) objects.push(rt.find(view.getUint32(tokens + 4 * i, true)));
			const { value, transfer } = built(p, len, objects);
			try {
				rt.find<Poster>(t).postMessage(value, transfer);
			} catch (e) {
				rt.put32(error, rt.give(e));
				return 1;
			}
			return 0;
		});
	},
	message_listen(t: number, depth: number, wake: number, data: number): number {
		return rt.out("a message's listen", () => {
			const target = rt.find<EventTarget & { start?(): void }>(t);
			const g = rt.generation();
			const arrived = (e: Encoded): void => {
				if (!l.live) return;
				l.queue.push(e);
				if (!l.armed) return;
				l.armed = false;
				// A wake on a microtask, which a listener's own dispatch, such as one a script
				// runs inside a call out of Rust, never reaches inside the call.
				queueMicrotask(() => {
					if (l.live) rt.callIn(g, wake, data);
				});
			};
			// Whether the instance still reads what arrives: once it aborts, none of it is Rust's,
			// so the listener stops and closes what Rust would have.
			const reads = (): boolean => {
				if (rt.alive(g)) return true;
				stop();
				return false;
			};
			const onMessage = (e: Event): void => {
				const { data } = e as MessageEvent;
				if (reads()) arrived(encoded(data, depth));
				else closeIn(data);
			};
			const onError = (): void => {
				if (reads()) arrived({ unreadable: Unreadable.Deserialize });
			};
			// What the listener's token's drop, or the instance's unload or abort, does.
			const stop = (): void => {
				l.live = false;
				target.removeEventListener("message", onMessage);
				target.removeEventListener("messageerror", onError);
				forget();
				discard(l.current === undefined ? l.queue : [l.current, ...l.queue]);
				l.queue.length = 0;
				l.current = undefined;
			};
			const l: Listener = { queue: [], current: undefined, armed: false, live: true };
			target.addEventListener("message", onMessage);
			target.addEventListener("messageerror", onError);
			// The unloaded instance's listener hears nothing more.
			const forget = rt.onUnload(stop);
			// A port's listener receives once it starts, which `onmessage` would start.
			if (rt.isInstance(target, "MessagePort")) target.start!();
			return rt.give(l, stop);
		});
	},
	message_poll(t: number, out: number): number {
		return rt.out("a message's poll", () => {
			const l = rt.find<Listener>(t);
			const next = l.queue.shift();
			if (next === undefined) {
				l.armed = true;
				return 0;
			}
			if ("unreadable" in next) {
				rt.put32(out, next.unreadable);
				return 2;
			}
			l.current = next;
			rt.put32(out, next.bytes.length);
			rt.put32(out + 4, next.objects.length);
			return 1;
		});
	},
	message_read(t: number, bytes: number, tokens: number): void {
		rt.out("a message's read", () => {
			const l = rt.find<Listener>(t);
			const current = l.current as { readonly bytes: Uint8Array; readonly objects: unknown[] };
			l.current = undefined;
			rt.mem().set(current.bytes, bytes);
			current.objects.forEach((o, i) => rt.put32(tokens + 4 * i, rt.give(o)));
		});
	},
	message_scope(): number {
		return rt.out("a worker's scope", () => (rt.isInstance(globalThis, "DedicatedWorkerGlobalScope") ? rt.give(globalThis) : 0));
	},
	buffer_new(p: number, len: number): number {
		return rt.out("an ArrayBuffer's copy", () => rt.give(rt.mem().slice(p, p + len).buffer));
	},
	buffer_len(t: number): number {
		return rt.out("an ArrayBuffer's length", () => rt.find<ArrayBuffer>(t).byteLength);
	},
	buffer_read(t: number, p: number): void {
		rt.out("an ArrayBuffer's read", () => rt.mem().set(new Uint8Array(rt.find<ArrayBuffer>(t)), p));
	},
};
// #endregion host rust2-web/message@1

/** What the module imports from each host module, by its name. */
export const imports: Record<string, Record<string, (...args: never[]) => unknown>> = {
	"rust2-web/handle@1": handle,
	"rust2-web/promise@1": promise,
	"rust2-web/streams@1": streams,
	"rust2-web/message@1": message,
};
