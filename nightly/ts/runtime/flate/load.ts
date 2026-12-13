// Loads zlib-rs's WASM module from npm's `@rust2/ts-flate`, rust2-ffi's export of
// `nightly/ts/flate`, and installs it as the backend of flate2's streams in `rs/flate.ts`. A
// translation that reaches them calls `load()` once, before any of its functions makes one;
// each call after is synchronous. The app depends on `@rust2/ts-flate` and on `@rust2/std`,
// which it imports, as every rust2-wasm export's binding does.

import * as std from "@rust2/std";

import * as module from "@rust2/ts-flate";
import * as Compress from "@rust2/ts-flate/Compress";
import * as Decompress from "@rust2/ts-flate/Decompress";
import type { Failure } from "@rust2/ts-flate/Failure";
import type { FlushCompress } from "@rust2/ts-flate/FlushCompress";
import type { FlushDecompress } from "@rust2/ts-flate/FlushDecompress";
import type { Step } from "@rust2/ts-flate/Step";
import { type FlateCodec, type FlateFailure, flateInstall, type FlateStep, type FlateStream } from "../flate.ts";
import type { Result } from "../../rs.ts";

/** The zlib-rs the translated Rust was built with, which the package's module must run. */
const zlibRs = "@ZLIB_RS@";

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
 * Load the module, from `source` or else the package's `.wasm`, and install it. Rejects if it
 * fails to load or runs another zlib-rs than the translated Rust, and leaves the streams
 * uninstalled.
 */
export async function load(source?: Parameters<typeof module.load>[0]): Promise<void> {
	await module.load(source);
	const found = module.zlibRsVersion().toString();
	if (found !== zlibRs) {
		module.unload();
		throw new Error(
			`@rust2/ts-flate runs zlib-rs ${found}, but this translation's flate2 streams are zlib-rs ${zlibRs}'s: install the @rust2/ts-flate built with zlib-rs ${zlibRs}`,
		);
	}
	flateInstall(codec);
}

/** Unload the module, as rust2-ffi's `unload` does; every stream it made throws once used. */
export function unload(): void {
	flateInstall(undefined);
	module.unload();
}
