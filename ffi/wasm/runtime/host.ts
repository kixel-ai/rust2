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
		return rt.out("a JavaScript object's clone()", () => {
			const clone = rt.find<{ clone(): { close(): void } }>(t).clone();
			return rt.giveUnload(clone, () => clone.close());
		});
	},
	handle_close_on_unload(t: number): void {
		rt.out("a JavaScript object's close() on unload", () => {
			const value = rt.find<{ close(): void }>(t);
			rt.onTokenUnload(t, () => value.close());
		});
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

// #region host rust2-web/codecs@1
/**
 * What a codec of each kind has, as a `Codec` drives it: `VideoDecoder`, `VideoEncoder`,
 * `AudioDecoder`, or `AudioEncoder`, each named by its index in `KINDS`.
 */
type Driven = EventTarget & {
	readonly state: "unconfigured" | "configured" | "closed";
	configure(config: unknown): void;
	flush(): Promise<void>;
	reset(): void;
	close(): void;
};

/** The global constructor of each kind of codec, by `rust2-web-codecs`'s index of it, looked up as each is made. */
const KINDS = ["VideoDecoder", "VideoEncoder", "AudioDecoder", "AudioEncoder"] as const;

/** What a codec outputs: a decoder's `VideoFrame` or `AudioData`, or an encoder's chunk. */
type Media = VideoFrame | AudioData | EncodedVideoChunk | EncodedAudioChunk;

/** Whether `value` holds media memory its `close()` frees, which no collection frees in time. */
function closes(value: unknown): value is VideoFrame | AudioData {
	return rt.isInstance(value, "VideoFrame") || rt.isInstance(value, "AudioData");
}

/** The bytes a `BufferSource` views. */
function viewed(source: AllowSharedBufferSource): Uint8Array {
	return ArrayBuffer.isView(source)
		? new Uint8Array(source.buffer, source.byteOffset, source.byteLength)
		: new Uint8Array(source);
}

const codecUtf8 = new TextEncoder();

/** The UTF-8 of `value`'s JSON, which Rust reads by `bytes_length` and `bytes_copy`. */
function json(value: unknown): Uint8Array {
	return codecUtf8.encode(JSON.stringify(value));
}

/** The value of the JSON Rust wrote at `p`, whose `description`, a codec config's, is bytes again. */
function parsed(p: number, len: number): Record<string, unknown> {
	const value = JSON.parse(rt.textAt(p, len)) as Record<string, unknown>;
	if (Array.isArray(value["description"])) value["description"] = new Uint8Array(value["description"] as number[]);
	return value;
}

/** A codec config the browser reported, as `parsed` reads it back: its `description` as an array of bytes. */
function reported(config: object): Record<string, unknown> {
	const value: Record<string, unknown> = { ...config };
	const description = value["description"] as AllowSharedBufferSource | undefined;
	if (description !== undefined) value["description"] = Array.from(viewed(description));
	return value;
}

/** An encoder's chunk metadata as JSON, or none where it says nothing. */
function described(metadata: EncodedVideoChunkMetadata | EncodedAudioChunkMetadata | undefined): Uint8Array | undefined {
	if (metadata === undefined || metadata === null) return undefined;
	const value: Record<string, unknown> = {};
	if (metadata.decoderConfig !== undefined) value["decoderConfig"] = reported(metadata.decoderConfig);
	const video = metadata as EncodedVideoChunkMetadata & { alphaSideData?: AllowSharedBufferSource };
	if (video.svc !== undefined) value["svc"] = { temporalLayerId: video.svc.temporalLayerId };
	if (video.alphaSideData !== undefined) value["alphaSideData"] = Array.from(viewed(video.alphaSideData));
	return Object.keys(value).length === 0 ? undefined : json(value);
}

/**
 * A codec Rust drives, and what it output that Rust has not taken yet, in order: what each
 * of the two tokens Rust holds of one, its input's and its output's, finds.
 */
class Codec {
	readonly kind: number;
	readonly codec: Driven;
	/** Each output Rust has not taken, with an encoder's metadata. */
	readonly outputs: { readonly media: Media; readonly metadata: Uint8Array | undefined }[] = [];
	/** What the codec failed with, which closed it. */
	failed: { readonly error: unknown } | undefined = undefined;
	/** Whether Rust closed the codec, by dropping either handle. */
	closed = false;
	/** Whether Rust dropped its output, after which each output closes as it arrives. */
	detached = false;
	/** Settled at the next output, failure, or close. */
	waiting: PromiseWithResolvers<void> | undefined = undefined;
	/** Settled at the next `dequeue`, failure, or close. */
	dequeuing: PromiseWithResolvers<void> | undefined = undefined;

	constructor(kind: number) {
		const name = KINDS[kind];
		if (name === undefined) throw new RangeError(`no codec of kind ${kind}`);
		const make = (globalThis as unknown as Record<string, new (init: object) => Driven>)[name];
		if (typeof make !== "function") throw new TypeError(`this runtime has no ${name}`);
		this.kind = kind;
		this.codec = new make({
			output: (media: Media, metadata?: EncodedVideoChunkMetadata | EncodedAudioChunkMetadata) => this.output(media, metadata),
			error: (error: unknown) => {
				this.failed = { error };
				this.wake();
			},
		});
		this.codec.addEventListener("dequeue", () => {
			this.dequeuing?.resolve();
			this.dequeuing = undefined;
		});
	}

	output(media: Media, metadata: EncodedVideoChunkMetadata | EncodedAudioChunkMetadata | undefined): void {
		if (this.detached) {
			if (closes(media)) media.close();
			return;
		}
		this.outputs.push({ media, metadata: described(metadata) });
		this.waiting?.resolve();
		this.waiting = undefined;
	}

	/** Settle each wait: the codec is done. */
	wake(): void {
		this.waiting?.resolve();
		this.waiting = undefined;
		this.dequeuing?.resolve();
		this.dequeuing = undefined;
	}

	/** Close the codec, as Rust's drop of its input does: what it output stays Rust's to take. */
	close(): void {
		this.closed = true;
		if (this.codec.state !== "closed") this.codec.close();
		this.wake();
	}

	/**
	 * Close the codec and every output Rust has not taken, as Rust's drop of its output does,
	 * once: each closes whatever another threw, which it throws after.
	 */
	detach(): void {
		if (this.detached) return;
		this.detached = true;
		const errors: unknown[] = [];
		for (const { media } of this.outputs.splice(0)) {
			try {
				if (closes(media)) media.close();
			} catch (e) {
				errors.push(e);
			}
		}
		try {
			this.close();
		} catch (e) {
			errors.push(e);
		}
		if (errors.length !== 0) throw errors.length === 1 ? errors[0] : new AggregateError(errors, "a codec's detach threw");
	}

	/** Its queue's size, `decodeQueueSize` or `encodeQueueSize`. */
	queueSize(): number {
		const codec = this.codec as unknown as { decodeQueueSize?: number; encodeQueueSize?: number };
		return codec.decodeQueueSize ?? codec.encodeQueueSize ?? 0;
	}
}

/**
 * Run `f`, writing the token of what it returns at `out`, which `unload` frees if Rust still
 * holds it as the module unloads: 0, or the token of what it threw.
 */
function codecAttempt<T>(out: number, f: () => T, unload?: (value: T) => void): number {
	let value: T;
	try {
		value = f();
	} catch (e) {
		return rt.give(e);
	}
	rt.put32(out, unload ? rt.giveUnload(value, () => unload(value)) : rt.give(value));
	return 0;
}

/** A token for `media`, which closes it if Rust still holds it as the module unloads, where it closes. */
function giveMedia(media: Media): number {
	return closes(media) ? rt.giveUnload(media, () => media.close()) : rt.give(media);
}

/** Run `f`: 0, or the token of what it threw. */
function thrown(f: () => void): number {
	try {
		f();
		return 0;
	} catch (e) {
		return rt.give(e);
	}
}

/** The token of the promise `f` returns, or of one rejected with what it threw. */
function promised(f: () => Promise<unknown>): number {
	let promise: Promise<unknown>;
	try {
		promise = f();
	} catch (e) {
		promise = Promise.reject(e);
	}
	return rt.give(promise);
}

/**
 * What `rust2-web-codecs` does with WebCodecs' codecs, media, and chunks, each by token. What
 * the browser throws, Rust gets the token of, rather than the call aborting the module, and a
 * value too large to return is written as the UTF-8 of its JSON, which Rust reads by
 * `bytes_length` and `bytes_copy`.
 */
const codecs = {
	// A codec Rust still holds of either token as the module unloads detaches, as Rust's drop
	// of its output would: it holds hardware the page has few of, and its outputs media
	// memory no collection frees in time.
	codec_new(kind: number, input: number, output: number): number {
		return rt.out("a codec's construction", () =>
			thrown(() => {
				const codec = new Codec(kind);
				rt.put32(input, rt.giveUnload(codec, () => codec.detach()));
				rt.put32(output, rt.giveUnload(codec, () => codec.detach()));
			}),
		);
	},
	codec_supported(kind: number, p: number, len: number): number {
		return rt.out("a codec config's support", () =>
			promised(() => {
				const name = KINDS[kind];
				const check = (globalThis as unknown as Record<string, { isConfigSupported(config: unknown): Promise<object> } | undefined>)[name ?? ""];
				if (check === undefined) throw new TypeError(`this runtime has no ${name}`);
				return check.isConfigSupported(parsed(p, len)).then((support) => json(support));
			}),
		);
	},
	codec_configure(t: number, p: number, len: number): number {
		return rt.out("a codec's configure", () => thrown(() => rt.find<Codec>(t).codec.configure(parsed(p, len))));
	},
	codec_decode(t: number, chunk: number): number {
		return rt.out("a decoder's decode", () =>
			thrown(() => (rt.find<Codec>(t).codec as unknown as { decode(chunk: unknown): void }).decode(rt.find(chunk))),
		);
	},
	codec_encode(t: number, media: number, p: number, len: number): number {
		return rt.out("an encoder's encode", () =>
			thrown(() => {
				const codec = rt.find<Codec>(t).codec as unknown as { encode(media: unknown, options?: unknown): void };
				if (len === 0) codec.encode(rt.find(media));
				else codec.encode(rt.find(media), parsed(p, len));
			}),
		);
	},
	codec_flush(t: number): number {
		return rt.out("a codec's flush", () => promised(() => rt.find<Codec>(t).codec.flush()));
	},
	codec_reset(t: number): number {
		return rt.out("a codec's reset", () => thrown(() => rt.find<Codec>(t).codec.reset()));
	},
	codec_state(t: number): number {
		return rt.out("a codec's state", () => ["unconfigured", "configured", "closed"].indexOf(rt.find<Codec>(t).codec.state));
	},
	codec_queue_size(t: number): number {
		return rt.out("a codec's queue size", () => rt.find<Codec>(t).queueSize());
	},
	codec_dequeue(t: number): number {
		return rt.out("a codec's dequeue", () => {
			const codec = rt.find<Codec>(t);
			if (codec.failed !== undefined || codec.closed) return rt.give(Promise.resolve());
			codec.dequeuing ??= Promise.withResolvers();
			return rt.give(codec.dequeuing.promise);
		});
	},
	codec_ready(t: number): number {
		return rt.out("a codec's output wait", () => {
			const codec = rt.find<Codec>(t);
			if (codec.outputs.length !== 0 || codec.failed !== undefined || codec.closed) return rt.give(Promise.resolve());
			codec.waiting ??= Promise.withResolvers();
			return rt.give(codec.waiting.promise);
		});
	},
	codec_take(t: number, out: number, metadata: number): number {
		return rt.out("a codec's output", () => {
			const codec = rt.find<Codec>(t);
			const next = codec.outputs.shift();
			if (next !== undefined) {
				rt.put32(out, giveMedia(next.media));
				rt.put32(metadata, next.metadata === undefined ? 0 : rt.give(next.metadata));
				return 1;
			}
			if (codec.failed !== undefined) {
				rt.put32(out, rt.give(codec.failed.error));
				return 2;
			}
			return codec.closed ? 3 : 0;
		});
	},
	codec_close(t: number): void {
		rt.out("a codec's close", () => rt.find<Codec>(t).close());
	},
	codec_detach(t: number): void {
		rt.out("a codec's detach", () => rt.find<Codec>(t).detach());
	},
	chunk_new(audio: number, p: number, len: number, data: number, size: number, out: number): number {
		return rt.out("a chunk's construction", () =>
			codecAttempt(out, () => {
				const init = { ...parsed(p, len), data: rt.mem().subarray(data, data + size) } as unknown as EncodedVideoChunkInit;
				return audio === 0 ? new EncodedVideoChunk(init) : new EncodedAudioChunk(init);
			}),
		);
	},
	chunk_info(t: number, out: number): number {
		return rt.out("a chunk's attributes", () =>
			codecAttempt(out, () => {
				const chunk = rt.find<EncodedVideoChunk | EncodedAudioChunk>(t);
				return json({ type: chunk.type, timestamp: chunk.timestamp, duration: chunk.duration, byteLength: chunk.byteLength });
			}),
		);
	},
	chunk_copy(t: number, p: number, len: number): number {
		return rt.out("a chunk's copyTo", () =>
			thrown(() => rt.find<EncodedVideoChunk | EncodedAudioChunk>(t).copyTo(rt.mem().subarray(p, p + len))),
		);
	},
	frame_new(p: number, len: number, data: number, size: number, out: number): number {
		return rt.out("a VideoFrame's construction", () =>
			codecAttempt(
				out,
				() => new VideoFrame(rt.mem().subarray(data, data + size), parsed(p, len) as unknown as VideoFrameBufferInit),
				(frame) => frame.close(),
			),
		);
	},
	frame_info(t: number, out: number): number {
		return rt.out("a VideoFrame's attributes", () =>
			codecAttempt(out, () => {
				const frame = rt.find<VideoFrame & { rotation?: number; flip?: boolean }>(t);
				const rect = (r: DOMRectReadOnly | null) => (r === null ? undefined : { x: r.x, y: r.y, width: r.width, height: r.height });
				return json({
					format: frame.format,
					codedWidth: frame.codedWidth,
					codedHeight: frame.codedHeight,
					codedRect: rect(frame.codedRect),
					visibleRect: rect(frame.visibleRect),
					displayWidth: frame.displayWidth,
					displayHeight: frame.displayHeight,
					duration: frame.duration,
					timestamp: frame.timestamp,
					colorSpace: frame.colorSpace.toJSON(),
					rotation: frame.rotation,
					flip: frame.flip,
				});
			}),
		);
	},
	frame_allocation(t: number, p: number, len: number, out: number): number {
		return rt.out("a VideoFrame's allocationSize", () =>
			thrown(() => rt.put32(out, rt.find<VideoFrame>(t).allocationSize(parsed(p, len)))),
		);
	},
	frame_copy(t: number, p: number, len: number): number {
		return rt.out("a VideoFrame's copyTo", () =>
			promised(() => {
				// Into a buffer of its own: the copy lands after the call, when memory may have grown.
				const frame = rt.find<VideoFrame>(t);
				const options = parsed(p, len);
				const data = new Uint8Array(frame.allocationSize(options));
				return frame.copyTo(data, options).then((layout) => ({ data, layout: json(layout.map(({ offset, stride }) => ({ offset, stride }))) }));
			}),
		);
	},
	copied(t: number, data: number, layout: number): void {
		rt.out("a VideoFrame's copy", () => {
			const copy = rt.find<{ data: Uint8Array; layout: Uint8Array }>(t);
			rt.put32(data, rt.give(copy.data));
			rt.put32(layout, rt.give(copy.layout));
		});
	},
	data_new(p: number, len: number, data: number, size: number, out: number): number {
		return rt.out("an AudioData's construction", () =>
			codecAttempt(
				out,
				() => new AudioData({ ...parsed(p, len), data: rt.mem().subarray(data, data + size) } as unknown as AudioDataInit),
				(audio) => audio.close(),
			),
		);
	},
	data_info(t: number, out: number): number {
		return rt.out("an AudioData's attributes", () =>
			codecAttempt(out, () => {
				const audio = rt.find<AudioData>(t);
				return json({
					format: audio.format,
					sampleRate: audio.sampleRate,
					numberOfFrames: audio.numberOfFrames,
					numberOfChannels: audio.numberOfChannels,
					duration: audio.duration,
					timestamp: audio.timestamp,
				});
			}),
		);
	},
	data_allocation(t: number, p: number, len: number, out: number): number {
		return rt.out("an AudioData's allocationSize", () =>
			thrown(() => rt.put32(out, rt.find<AudioData>(t).allocationSize(parsed(p, len) as unknown as AudioDataCopyToOptions))),
		);
	},
	data_copy(t: number, p: number, len: number, dst: number, size: number): number {
		return rt.out("an AudioData's copyTo", () =>
			thrown(() => rt.find<AudioData>(t).copyTo(rt.mem().subarray(dst, dst + size), parsed(p, len) as unknown as AudioDataCopyToOptions)),
		);
	},
	error_info(t: number): number {
		return rt.out("an error's name", () => {
			const error = rt.find<unknown>(t);
			const field = (key: "name" | "message"): string => {
				try {
					const value = (error as Record<string, unknown> | null | undefined)?.[key];
					return typeof value === "string" ? value : key === "message" ? String(error) : "";
				} catch {
					return "";
				}
			};
			return rt.give(json({ name: field("name"), message: field("message") }));
		});
	},
	bytes_length(t: number): number {
		return rt.out("bytes' length", () => rt.find<Uint8Array>(t).byteLength);
	},
	bytes_copy(t: number, p: number, len: number): void {
		rt.out("bytes' copy", () => rt.mem().set(rt.find<Uint8Array>(t).subarray(0, len), p));
	},
};
// #endregion host rust2-web/codecs@1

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
				if (!l.live) return;
				l.live = false;
				target.removeEventListener("message", onMessage);
				target.removeEventListener("messageerror", onError);
				discard(l.current === undefined ? l.queue : [l.current, ...l.queue]);
				l.queue.length = 0;
				l.current = undefined;
			};
			const l: Listener = { queue: [], current: undefined, armed: false, live: true };
			target.addEventListener("message", onMessage);
			target.addEventListener("messageerror", onError);
			// A port's listener receives once it starts, which `onmessage` would start.
			if (rt.isInstance(target, "MessagePort")) target.start!();
			const token = rt.give(l, stop);
			// The unloaded instance's listener hears nothing more.
			rt.onTokenUnload(token, stop);
			return token;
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

// #region host rust2-web/webtransport@1
// A session is a token of its `WebTransport`, whose drop, or the instance's unload, closes
// it; what a call throws crosses back as a status or a rejected promise, so Rust gets it as
// an error. `rust2-web-transport`'s host.rs asserts each offset read here.
const transportUtf8 = new TextEncoder();

/** The `n` slices of UTF-8 at `p`, each a pointer and a length, as text. */
function transportTexts(p: number, n: number): string[] {
	const view = rt.dv();
	return Array.from({ length: n }, (_, i) => rt.textAt(view.getUint32(p + 8 * i, true), view.getUint32(p + 8 * i + 4, true)));
}

/** Leave `p`'s rejection handled: Rust watches it through a promise of its own, or never. */
function transportQuiet(p: Promise<unknown>): void {
	Promise.prototype.then.call(p, undefined, () => {});
}

/** The promise `f` returns, or one rejected with what it throws. */
function transportAttempt(f: () => Promise<unknown>): Promise<unknown> {
	try {
		return f();
	} catch (e) {
		return Promise.reject(e);
	}
}

/**
 * The writer a session's datagrams are sent through, how many bytes it holds that the
 * browser has not taken yet, and what ended its writable once it ended.
 */
type TransportDatagrams = {
	readonly writer: WritableStreamDefaultWriter;
	held: number;
	ended?: { readonly reason: unknown };
};

/** The fields of a `WebTransportConnectionStats` Rust reads, in the order its stats.rs reads them. */
const transportStats = [
	"bytesSent",
	"bytesReceived",
	"bytesLost",
	"packetsSent",
	"packetsReceived",
	"packetsLost",
	"smoothedRtt",
	"rttVariation",
	"minRtt",
	"estimatedSendRate",
] as const;

/**
 * A `WebTransportError` of a stream with `code`, as the standard constructs one, or as
 * Chromium does, which takes only a dictionary and refuses a message first.
 */
function transportStreamError(code: number): unknown {
	const Made = WebTransportError as unknown as new (...args: unknown[]) => { readonly streamErrorCode: number | null };
	try {
		const e = new Made("", { streamErrorCode: code });
		if (e.streamErrorCode === code) return e;
	} catch {
		// Chromium's, below.
	}
	return new Made({ message: "", streamErrorCode: code });
}

/** What `rust2-web-transport`'s sessions and streams do with the browser's `WebTransport`. */
const webtransport = {
	webtransport_new(o: number, out: number): number {
		return rt.out("new WebTransport()", () => {
			if (typeof globalThis.WebTransport !== "function") return 2;
			const view = rt.dv();
			const url = rt.textAt(view.getUint32(o, true), view.getUint32(o + 4, true));
			const hashes = view.getUint32(o + 8, true);
			const options: WebTransportOptions & { protocols?: string[] } = {
				allowPooling: (view.getUint32(o + 24, true) & 1) !== 0,
				requireUnreliable: (view.getUint32(o + 24, true) & 2) !== 0,
				congestionControl: (["default", "throughput", "low-latency"] as const)[view.getUint32(o + 28, true)]!,
			};
			const n = view.getUint32(o + 12, true);
			if (n !== 0) {
				options.serverCertificateHashes = Array.from({ length: n }, (_, i) => ({
					algorithm: "sha-256",
					value: rt.mem().slice(hashes + 32 * i, hashes + 32 * (i + 1)),
				}));
			}
			const protocols = transportTexts(view.getUint32(o + 16, true), view.getUint32(o + 20, true));
			if (protocols.length !== 0) options.protocols = protocols;
			let transport: WebTransport;
			try {
				transport = new WebTransport(url, options);
			} catch (e) {
				rt.put32(out, rt.give(e));
				return 1;
			}
			transportQuiet(transport.ready);
			transportQuiet(transport.closed);
			// A session closed or failed already stays as it ended.
			const close = (): void => {
				try {
					transport.close();
				} catch {
					// Ended already.
				}
			};
			const token = rt.give(transport, close);
			rt.onTokenUnload(token, close);
			rt.put32(out, token);
			return 0;
		});
	},
	webtransport_ready(t: number): number {
		return rt.out("a WebTransport's ready", () => rt.give(rt.find<WebTransport>(t).ready));
	},
	webtransport_closed(t: number): number {
		return rt.out("a WebTransport's closed", () => rt.give(rt.find<WebTransport>(t).closed));
	},
	webtransport_close_info(t: number, out: number): number {
		return rt.out("a WebTransport's close info", () => {
			const { closeCode, reason } = rt.find<WebTransportCloseInfo>(t);
			rt.put32(out, typeof reason === "string" && reason !== "" ? rt.give(transportUtf8.encode(reason)) : 0);
			return (closeCode ?? 0) >>> 0;
		});
	},
	webtransport_protocol(t: number): number {
		return rt.out("a WebTransport's protocol", () => {
			const { protocol } = rt.find<{ readonly protocol?: unknown }>(t);
			return typeof protocol === "string" && protocol !== "" ? rt.give(transportUtf8.encode(protocol)) : 0;
		});
	},
	webtransport_incoming(t: number, bi: number): number {
		return rt.out("a WebTransport's incoming streams", () => {
			const transport = rt.find<WebTransport>(t);
			return rt.give(bi !== 0 ? transport.incomingBidirectionalStreams : transport.incomingUnidirectionalStreams);
		});
	},
	webtransport_datagrams(t: number, out: number): void {
		rt.out("a WebTransport's datagrams", () => {
			const datagrams = rt.find<WebTransport>(t).datagrams as WebTransportDatagramDuplexStream & {
				createWritable?(): WritableStream;
			};
			const writable = typeof datagrams.createWritable === "function" ? datagrams.createWritable() : datagrams.writable;
			const sending: TransportDatagrams = { writer: writable.getWriter(), held: 0 };
			Promise.prototype.then.call(
				sending.writer.closed,
				() => {
					sending.ended ??= { reason: undefined };
				},
				(reason) => {
					sending.ended ??= { reason };
				},
			);
			rt.put32(out, rt.give(datagrams.readable));
			rt.put32(out + 4, rt.give(sending));
		});
	},
	webtransport_send_datagram(t: number, data: number, len: number, budget: number, out: number): number {
		return rt.out("a datagram's send", () => {
			const sending = rt.find<TransportDatagrams>(t);
			if (sending.ended !== undefined) {
				const { reason } = sending.ended;
				rt.put32(out, reason === undefined ? 0 : rt.give(reason));
				return 2;
			}
			// Past the writable's own high-water mark, which is one datagram, so a burst
			// queues whole up to the budget.
			const n = len >>> 0;
			if (sending.held + n > budget >>> 0) return 1;
			const at = data >>> 0;
			sending.held += n;
			const taken = (): void => {
				sending.held -= n;
			};
			Promise.prototype.then.call(sending.writer.write(rt.mem().slice(at, at + n)), taken, taken);
			return 0;
		});
	},
	webtransport_max_datagram_size(t: number): number {
		return rt.out("a WebTransport's maxDatagramSize", () => rt.find<WebTransport>(t).datagrams.maxDatagramSize >>> 0);
	},
	webtransport_open(t: number, bi: number): number {
		return rt.out("a WebTransport's new stream", () => {
			const transport = rt.find<WebTransport>(t);
			const options = { waitUntilAvailable: true } as WebTransportSendStreamOptions;
			return rt.give(
				transportAttempt(() =>
					bi !== 0 ? transport.createBidirectionalStream(options) : transport.createUnidirectionalStream(options),
				),
			);
		});
	},
	webtransport_bidi(t: number, out: number): void {
		rt.out("a bidirectional stream's halves", () => {
			const stream = rt.find<WebTransportBidirectionalStream>(t);
			rt.put32(out, rt.give(stream.readable));
			rt.put32(out + 4, rt.give(stream.writable));
		});
	},
	webtransport_close(t: number, code: number, reason: number, len: number): void {
		rt.out("a WebTransport's close()", () =>
			rt.find<WebTransport>(t).close({ closeCode: code >>> 0, reason: rt.textAt(reason, len) }),
		);
	},
	webtransport_stats(t: number): number {
		return rt.out("a WebTransport's getStats()", () => {
			const transport = rt.find<{ getStats?(): Promise<unknown> }>(t);
			return typeof transport.getStats === "function" ? rt.give(transportAttempt(() => transport.getStats!())) : 0;
		});
	},
	webtransport_stats_read(t: number, out: number): void {
		rt.out("a WebTransport's stats", () => {
			const stats = rt.find<Record<string, unknown>>(t);
			const view = rt.dv();
			let present = 0;
			transportStats.forEach((name, i) => {
				const value = stats[name];
				const n = typeof value === "bigint" ? Number(value) : value;
				if (typeof n !== "number" || !Number.isFinite(n) || n < 0) return;
				present |= 1 << i;
				view.setFloat64(out + 8 + 8 * i, n, true);
			});
			view.setUint32(out, present, true);
		});
	},
	webtransport_stream_error(code: number): number {
		return rt.out("a stream's WebTransportError", () => rt.give(transportStreamError(code)));
	},
	webtransport_send_order(t: number, order: number): number {
		return rt.out("a stream's sendOrder", () => {
			const stream = rt.find<{ sendOrder?: unknown }>(t);
			if (!("sendOrder" in stream)) return 0;
			stream.sendOrder = order;
			return 1;
		});
	},
	webtransport_aborted(t: number): number {
		return rt.out("a stream's failure", () => {
			const e = rt.find(t);
			return rt.isInstance(e, "DOMException") && (e as DOMException).name === "NetworkError" ? 1 : 0;
		});
	},
};
// #endregion host rust2-web/webtransport@1

// #region host rust2-web/websocket@1
// A socket is a token of a record of its `WebSocket` and what its events feed, whose drop,
// or the instance's unload, closes it. `rust2-web-transport`'s host.rs asserts each offset
// read here.
const socketUtf8 = new TextEncoder();

/** A socket, its messages as a stream, and promises of its open and its `close` event. */
type Socket = {
	readonly socket: WebSocket;
	readonly messages: ReadableStream<unknown>;
	readonly opened: Promise<void>;
	readonly closed: Promise<CloseEvent>;
};

/** The socket the token `t` holds. */
function socketOf(t: number): WebSocket {
	return rt.find<Socket>(t).socket;
}

/** What `rust2-web-transport`'s sockets do with the runtime's `WebSocket`. */
const websocket = {
	websocket_new(o: number, out: number): number {
		return rt.out("new WebSocket()", () => {
			if (typeof globalThis.WebSocket !== "function") return 2;
			const view = rt.dv();
			const url = rt.textAt(view.getUint32(o, true), view.getUint32(o + 4, true));
			const at = view.getUint32(o + 8, true);
			const protocols = Array.from({ length: view.getUint32(o + 12, true) }, (_, i) =>
				rt.textAt(view.getUint32(at + 8 * i, true), view.getUint32(at + 8 * i + 4, true)),
			);
			let socket: WebSocket;
			try {
				socket = new WebSocket(url, protocols);
			} catch (e) {
				rt.put32(out, rt.give(e));
				return 1;
			}
			socket.binaryType = "arraybuffer";
			// Whether Rust still reads the messages: a cancelled stream takes no more.
			let reading = true;
			let feed: ReadableStreamDefaultController<unknown> | undefined;
			const messages = new ReadableStream<unknown>({
				start(controller) {
					feed = controller;
				},
				cancel() {
					reading = false;
				},
			});
			const opened = new Promise<void>((resolve, reject) => {
				socket.addEventListener("open", () => resolve(), { once: true });
				socket.addEventListener("close", reject, { once: true });
			});
			// Rust watches it through a promise of its own, or never.
			Promise.prototype.then.call(opened, undefined, () => {});
			const closed = new Promise<CloseEvent>((resolve) => socket.addEventListener("close", resolve, { once: true }));
			socket.addEventListener("message", (e) => {
				if (!reading) return;
				const { data } = e;
				feed!.enqueue(data instanceof ArrayBuffer ? new Uint8Array(data) : data);
			});
			// Closed, not errored, however the socket closed, as erroring would drop the messages
			// queued unread; Rust reads how from the `close` event.
			socket.addEventListener(
				"close",
				() => {
					if (!reading) return;
					reading = false;
					feed!.close();
				},
				{ once: true },
			);
			// A socket closing or closed already stays as it is.
			const close = (): void => socket.close();
			const record: Socket = { socket, messages, opened, closed };
			const token = rt.give(record, close);
			rt.onTokenUnload(token, close);
			rt.put32(out, token);
			return 0;
		});
	},
	websocket_opened(t: number): number {
		return rt.out("a WebSocket's open", () => rt.give(rt.find<Socket>(t).opened));
	},
	websocket_messages(t: number): number {
		return rt.out("a WebSocket's messages", () => rt.give(rt.find<Socket>(t).messages));
	},
	websocket_protocol(t: number): number {
		return rt.out("a WebSocket's protocol", () => {
			const { protocol } = socketOf(t);
			return protocol !== "" ? rt.give(socketUtf8.encode(protocol)) : 0;
		});
	},
	websocket_text(t: number): number {
		return rt.out("a WebSocket's text message", () => {
			const message = rt.find(t);
			return typeof message === "string" ? rt.give(socketUtf8.encode(message)) : 0;
		});
	},
	websocket_send(t: number, data: number, len: number, text: number): number {
		return rt.out("a WebSocket's send()", () => {
			const socket = socketOf(t);
			// A socket closing drops what `send()` sends, so Rust says it sent nothing.
			if (socket.readyState !== WebSocket.OPEN) return 1;
			const at = data >>> 0;
			const n = len >>> 0;
			socket.send(text !== 0 ? rt.textAt(at, n) : rt.mem().slice(at, at + n));
			return 0;
		});
	},
	websocket_drained(t: number, threshold: number): number {
		return rt.out("a WebSocket's bufferedAmount", () => {
			const socket = socketOf(t);
			if (socket.readyState === WebSocket.OPEN && socket.bufferedAmount <= threshold) return 0;
			// No event says the buffer drained, so a timer looks; a closing socket's never does,
			// whose promise rejects at once.
			const drained = new Promise<void>((resolve, reject) => {
				const look = (): void => {
					if (socket.readyState !== WebSocket.OPEN) reject(new Error("the socket is closing"));
					else if (socket.bufferedAmount <= threshold) resolve();
					else setTimeout(look, 1);
				};
				look();
			});
			Promise.prototype.then.call(drained, undefined, () => {});
			return rt.give(drained);
		});
	},
	websocket_close(t: number, code: number, reason: number, len: number, out: number): number {
		return rt.out("a WebSocket's close()", () => {
			try {
				socketOf(t).close(code, rt.textAt(reason, len));
				return 0;
			} catch (e) {
				rt.put32(out, rt.give(e));
				return 1;
			}
		});
	},
	websocket_closed(t: number): number {
		return rt.out("a WebSocket's close", () => rt.give(rt.find<Socket>(t).closed));
	},
	websocket_close_info(t: number, out: number): number {
		return rt.out("a WebSocket's close event", () => {
			const { code, reason, wasClean } = rt.find<CloseEvent>(t);
			rt.put32(out, reason !== "" ? rt.give(socketUtf8.encode(reason)) : 0);
			return (code & 0xffff) | (wasClean ? 0x10000 : 0);
		});
	},
};
// #endregion host rust2-web/websocket@1

// #region host rust2-web/fetch@1
// A request in flight is a promise of its response read whole, and a token of its
// `AbortController`, whose drop, or the instance's unload, aborts it. A header's value crosses
// as bytes, each a character of the `ByteString` `Headers` holds. `rust2-web-transport`'s
// host.rs asserts each offset read here.
const fetchUtf8 = new TextEncoder();

/** A response, read whole. */
type Fetched = { readonly response: Response; readonly body: Uint8Array };

/** The `ByteString` of `bytes`, a character each, as `Headers` takes a value. */
function fetchByteString(bytes: Uint8Array): string {
	let s = "";
	for (const b of bytes) s += String.fromCharCode(b);
	return s;
}

/** The headers of `headers` as Rust reads them, or none where a value is no `ByteString`. */
function fetchHeaders(headers: Headers): Uint8Array | undefined {
	const parts: Uint8Array[] = [];
	const word = (n: number): Uint8Array => new Uint8Array(new Uint32Array([n]).buffer);
	let bytes = true;
	headers.forEach((value, name) => {
		const v = new Uint8Array(value.length);
		for (let i = 0; i < value.length; i++) {
			const c = value.charCodeAt(i);
			if (c > 0xff) bytes = false;
			v[i] = c;
		}
		const k = fetchUtf8.encode(name);
		parts.push(word(k.length), k, word(v.length), v);
	});
	if (!bytes) return undefined;
	const all = new Uint8Array(4 + parts.reduce((n, p) => n + p.length, 0));
	all.set(word(parts.length / 4));
	let at = 4;
	for (const p of parts) {
		all.set(p, at);
		at += p.length;
	}
	return all;
}

/** What `rust2-web-transport`'s `fetch` does with the runtime's. */
const fetches = {
	fetch_start(r: number, out: number): number {
		return rt.out("fetch()", () => {
			if (typeof globalThis.fetch !== "function") return 2;
			const view = rt.dv();
			const text = (p: number): string => rt.textAt(view.getUint32(p, true), view.getUint32(p + 4, true));
			const bytes = (p: number): Uint8Array<ArrayBuffer> => {
				const at = view.getUint32(p, true);
				return rt.mem().slice(at, at + view.getUint32(p + 4, true));
			};
			const at = view.getUint32(r + 16, true);
			const names = Array.from({ length: view.getUint32(r + 20, true) }, (_, i) => text(at + 16 * i));
			const body = bytes(r + 24);
			const controller = new AbortController();
			let request: Request;
			try {
				const headers = new Headers();
				names.forEach((name, i) => headers.append(name, fetchByteString(bytes(at + 16 * i + 8))));
				request = new Request(text(r + 8), {
					method: text(r),
					headers,
					body: body.length === 0 ? null : body,
					signal: controller.signal,
				});
			} catch (e) {
				rt.put32(out, rt.give(e));
				return 1;
			}
			// A forbidden request header, which the request leaves out rather than refuse.
			const left = names.findIndex((name) => !request.headers.has(name));
			if (left !== -1) {
				rt.put32(out + 8, left);
				return 3;
			}
			const fetched = fetch(request).then(
				async (response): Promise<Fetched> => ({ response, body: new Uint8Array(await response.arrayBuffer()) }),
			);
			// Rust watches it through a promise of its own, or never.
			Promise.prototype.then.call(fetched, undefined, () => {});
			const abort = (): void => controller.abort();
			rt.put32(out, rt.give(fetched));
			const token = rt.give(controller, abort);
			rt.onTokenUnload(token, abort);
			rt.put32(out + 4, token);
			return 0;
		});
	},
	fetch_read(t: number, out: number): number {
		return rt.out("a response's read", () => {
			const { response, body } = rt.find<Fetched>(t);
			const headers = fetchHeaders(response.headers);
			rt.put32(out, headers === undefined ? 0 : rt.give(headers));
			rt.put32(out + 4, rt.give(body));
			return response.status;
		});
	},
};
// #endregion host rust2-web/fetch@1

/** What the module imports from each host module, by its name. */
export const imports: Record<string, Record<string, (...args: never[]) => unknown>> = {
	"rust2-web/handle@1": handle,
	"rust2-web/promise@1": promise,
	"rust2-web/codecs@1": codecs,
	"rust2-web/streams@1": streams,
	"rust2-web/message@1": message,
	"rust2-web/webtransport@1": webtransport,
	"rust2-web/websocket@1": websocket,
	"rust2-web/fetch@1": fetches,
};
