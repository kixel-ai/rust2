// The inputs `ends`' cases name, which run with the generated ones.

import { op } from "./lang.ts";

export { ops, run } from "./lang.ts";

// Each input is independent. Split the cost of fresh wasm instances after panics.
export const workers = 2;

/**
 * `ends::ends`: each kind of iterator, and boxes and borrows of the crate's own, through
 * every consumer, fold, find, collection, and comparison and either end's bits, of runs
 * empty, short, and long, whose hints are exact, loose, and lying, after none and a few
 * steps through each of its methods. Yield one at a time so collecting the fresh wasm
 * instances after panics needn't trace the whole grid of inputs.
 */
export const cases = {
	*[Symbol.iterator](): Generator<Uint8Array> {
		const prefix = op("ends::ends");
		for (const shape of [0x00, 0x03, 0x0f, 0x15, 0x27, 0x36, 0x2f]) {
			for (const steps of [[], [0x01, 0x00], [0x0a, 0x0d, 0x03], [0x05, 0x06, 0x04, 0x0f]]) {
				for (let consume = 0; consume < 256; consume++) {
					for (let kind = 0; kind < 22; kind++) yield Uint8Array.of(...prefix, kind, shape, consume, ...steps);
				}
			}
		}
	},
};
