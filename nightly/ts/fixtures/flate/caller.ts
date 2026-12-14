// The harness, once zlib-rs's WASM module has loaded, with its cases by name and inputs
// random ones rarely reach: a zlib header asking for a dictionary, a stream compressed past
// its finish, and each level past zlib's, which flate2's backend asserts against.

import { load } from "./rs/flate/load.ts";
import { cases as named, op, run } from "./harness.ts";

await load();

export { run };

// Each script creates its own streams. Four workers split the large noise frames.
export const workers = 4;

/** Each case's name and the byte that picks it. */
export const ops = new Map(named().items.map(([name]): [string, Uint8Array] => [name, Uint8Array.of(op(name))]));

const of = (name: string, ...bytes: number[]): Uint8Array => Uint8Array.of(op(name), ...bytes);

export const cases: Uint8Array[] = [
	// A zlib stream whose header asks for dictionary 1, fed whole into 32 bytes of room.
	of("calls::decompress", 1, 0, 6, 0x78, 0xbb, 0, 0, 0, 1, 0, 0x11, 6, 32),
	// Text finished, then compressed again into the finished stream, then reset and compressed.
	of("calls::compress", 6, 0, 1, 1, 40, 200, 4, 1, 1, 40, 200, 2, 0, 1, 1, 40, 200, 2),
	// The same at a level past zlib's.
	of("calls::compress", 10, 0, 1, 1, 40, 200, 2),
	// A stream cut short, fed a byte at a time.
	of("calls::decompress", 0, 1, 5, 40, 2, 9, 0x11, 1, 8, 0x11, 1, 8, 0x11, 1, 8, 0x11, 1, 8, 0x11, 1, 8, 0x11, 1, 8),
];
