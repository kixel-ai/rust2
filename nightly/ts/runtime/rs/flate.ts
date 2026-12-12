// flate2's `Compress` and `Decompress`, for rust2-ts output: streams of zlib-rs compiled to
// WASM, the backend moq's Rust runs, so the bytes each call consumes and writes, its status,
// its error, and the stream's totals are Rust's. `rs/flate/load.ts`, written beside a
// translation that reaches them, loads the module and installs it here once, before any
// stream is made; every call after is synchronous. Each call copies its input and output
// buffer into the module and out only the buffer up to the last byte it changed, as zlib-rs
// may write past what it produced. `rs.ts` re-exports all of it.

import { Ok, panic, type ByteSlice, type Result } from "../rs.ts";
import { u64Of, type u32, type u64 } from "./int.ts";
import type { Location } from "./location.ts";

/** flate2's `Status`, as its translation's union of names. */
export type FlateStatus = "Ok" | "BufError" | "StreamEnd";

/** What a stream's call did: its status, the buffer up to the last byte it changed, and the totals after it. */
export interface FlateStep {
	readonly status: FlateStatus;
	readonly output: Uint8Array;
	readonly totalIn: bigint;
	readonly totalOut: bigint;
}

/**
 * A stream's failed call: zlib-rs's message, the checksum of the dictionary it needs, the
 * buffer up to the last byte it changed, and the totals after it.
 */
export interface FlateFailure {
	readonly message: string | undefined;
	readonly needsDictionary: number | undefined;
	readonly output: Uint8Array;
	readonly totalIn: bigint;
	readonly totalOut: bigint;
}

/** A stream of the module's, which `[Symbol.dispose]` frees. */
export interface FlateStream extends Disposable {
	/** Reset it, with a zlib header from now on or not for a `Decompress`. */
	reset(zlibHeader: boolean): void;
	/** Run it over `input` into a copy of `output`, flushing by `flush`, the flush's variant name. */
	run(input: Uint8Array, output: Uint8Array, flush: string): Result<FlateStep, FlateFailure>;
}

/** The loaded module: what makes each kind of stream. */
export interface FlateCodec {
	compress(level: number, zlibHeader: boolean): FlateStream;
	decompress(zlibHeader: boolean): FlateStream;
}

let codec: FlateCodec | undefined;

/** Install the module `rs/flate/load.ts` loaded, or none once it is unloaded. */
export function flateInstall(installed: FlateCodec | undefined): void {
	codec = installed;
}

function loaded(): FlateCodec {
	if (codec === undefined) throw new Error("flate2's streams run zlib-rs's WASM module: await load() of rs/flate/load.ts before making one");
	return codec;
}

/** A `Compress` or `Decompress`: its stream in the module, and the totals Rust reads. */
abstract class Flate implements Disposable {
	readonly stream: FlateStream;
	totalIn: u64 = u64Of(0);
	totalOut: u64 = u64Of(0);

	constructor(stream: FlateStream) {
		this.stream = stream;
	}

	[Symbol.dispose](): void {
		this.stream[Symbol.dispose]();
	}
}

/** flate2's `Compress`. */
export class FlateCompress extends Flate {
	declare readonly brand: "Compress";
}

/** flate2's `Decompress`. */
export class FlateDecompress extends Flate {
	declare readonly brand: "Decompress";
}

/**
 * `Compress::new(level, zlib_header)`, whose backend asserts the level is zlib's, as the
 * translation keeps debug assertions.
 */
export function flateCompressNew(level: u32, zlibHeader: boolean, at?: Location | string): FlateCompress {
	if (level > 9) panic("assertion failed: level.level() <= 9", at);
	return new FlateCompress(loaded().compress(level, zlibHeader));
}

/** `Decompress::new(zlib_header)`. */
export function flateDecompressNew(zlibHeader: boolean): FlateDecompress {
	return new FlateDecompress(loaded().decompress(zlibHeader));
}

/** `reset` of either, which zeroes its totals: a `Decompress`'s with its new `zlibHeader`. */
export function flateReset(f: Flate, zlibHeader = false): void {
	f.stream.reset(zlibHeader);
	f.totalIn = u64Of(0);
	f.totalOut = u64Of(0);
}

export function flateTotalIn(f: Flate): u64 {
	return f.totalIn;
}

export function flateTotalOut(f: Flate): u64 {
	return f.totalOut;
}

/**
 * `compress` or `decompress` of `input` into `output` by `flush`: the status, or the error
 * `failed` makes of flate2's `ErrorMessage` of zlib-rs's message, which `message` makes, or
 * `needsDictionary` of the checksum of the dictionary a `Decompress` needs. What the call wrote lands in `output` either way.
 */
export function flateRun<M, E>(
	f: Flate,
	input: ByteSlice,
	output: ByteSlice,
	flush: string,
	message: (message: string | undefined) => M,
	failed: (message: M) => Result<FlateStatus, E>,
	needsDictionary?: (adler: u32) => Result<FlateStatus, E>,
): Result<FlateStatus, E> {
	const r = f.stream.run(
		input.data.subarray(input.start, input.start + input.length),
		output.data.subarray(output.start, output.start + output.length),
		flush,
	);
	const step = r.ok ? r.value : r.error;
	output.data.set(step.output, output.start);
	f.totalIn = u64Of(step.totalIn);
	f.totalOut = u64Of(step.totalOut);
	if (r.ok) return Ok(r.value.status);
	if (r.error.needsDictionary !== undefined) {
		if (needsDictionary === undefined) throw new Error("a `Compress` failed for a dictionary, which only a `Decompress` needs");
		return needsDictionary(r.error.needsDictionary as u32);
	}
	return failed(message(r.error.message));
}
