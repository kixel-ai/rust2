// Loads zlib-rs's WASM module, rust2-ffi's export of rust2-ts-flate beside this file, and
// installs it as the backend of flate2's streams in `rs/flate.ts`. A translation that reaches
// them calls `load()` once, before any of its functions makes one; each call after is
// synchronous. It imports `@rust2/std`, which the app depends on, as every rust2-wasm
// export's binding does.

import * as std from "@rust2/std";

import * as Compress from "./Compress.ts";
import * as Decompress from "./Decompress.ts";
import type { FlushCompress } from "./FlushCompress.ts";
import type { FlushDecompress } from "./FlushDecompress.ts";
import * as module from "./index.ts";
import type { Failure } from "./Failure.ts";
import type { Step } from "./Step.ts";
import { type FlateCodec, type FlateFailure, flateInstall, type FlateStep, type FlateStream } from "../flate.ts";
import type { Result } from "../../rs.ts";

function step(s: Step): FlateStep {
	return { status: s.status, output: s.output, totalIn: std.u64ToBig(s.totalIn), totalOut: std.u64ToBig(s.totalOut) };
}

function failure(f: Failure): FlateFailure {
	return {
		message: f.message?.toString(),
		needsDictionary: f.needsDictionary,
		output: f.output,
		totalIn: std.u64ToBig(f.totalIn),
		totalOut: std.u64ToBig(f.totalOut),
	};
}

function result(r: std.Result<Step, Failure>): Result<FlateStep, FlateFailure> {
	return r.ok ? { ok: true, value: step(r.value) } : { ok: false, error: failure(r.error) };
}

const codec: FlateCodec = {
	compress(level, zlibHeader): FlateStream {
		const c = Compress.new(level, zlibHeader);
		return {
			reset: () => Compress.reset(c),
			run: (input, output, flush) => result(Compress.compress(c, input, output, flush as FlushCompress)),
			[Symbol.dispose]: () => c[Symbol.dispose](),
		};
	},
	decompress(zlibHeader): FlateStream {
		const d = Decompress.new(zlibHeader);
		return {
			reset: (zlibHeader) => Decompress.reset(d, zlibHeader),
			run: (input, output, flush) => result(Decompress.decompress(d, input, output, flush as FlushDecompress)),
			[Symbol.dispose]: () => d[Symbol.dispose](),
		};
	},
};

/**
 * Load the module, from `source` or else the `.wasm` beside this file, and install it.
 * Rejects if it fails to load, and leaves the streams uninstalled.
 */
export async function load(source?: Parameters<typeof module.load>[0]): Promise<void> {
	await module.load(source);
	flateInstall(codec);
}

/** Unload the module, as rust2-ffi's `unload` does; every stream it made throws once used. */
export function unload(): void {
	flateInstall(undefined);
	module.unload();
}
