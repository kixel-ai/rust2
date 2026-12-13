// The harness, with its cases by name for `differential.ts`.

import { cases as named, run } from "./harness.ts";

// The class `imports::Vendored` names by its vendor prefix alone, defined before either
// side runs, as a browser defines its prefixed globals.
Object.assign(globalThis, {
	webkitRustVendored: class {
		name() {
			return "webkit";
		}
	},
});

// A namespace a getter makes anew each time it is read, whose function says whether it was
// called on the namespace it was read from: by its arguments' count, or -1 where not.
Object.defineProperty(globalThis, "rustFresh", {
	get() {
		const fresh = {
			of(...args: unknown[]) {
				return this === fresh ? args.length : -1;
			},
		};
		return fresh;
	},
});

export { run };

/** Each case's name and the byte that picks it, its place in `cases`. */
export const ops = new Map(named().items.map(([name], i): [string, Uint8Array] => [name, Uint8Array.of(i)]));

export const cases: Uint8Array[] = [
	// Map.get returns the same NaN in an Option<f64> through memory, keeping every bit.
	Uint8Array.of(...ops.get("classes")!, 0, 0, 0xf7, 0x57, 0xb1, 0xf8, 0xad, 0x22, 0xff, 0xf7, 0xff),
	// The Point getter returns the signaling NaN 0xfff7ff22adf8b157 through the f64 ABI.
	Uint8Array.of(
		...ops.get("classes")!,
		0x00, 0xc5, 0x00, 0xa5, 0xc2, 0x00, 0xf7,
		0x57, 0xb1, 0xf8, 0xad, 0x22, 0xff, 0xf7, 0xff,
		0x62, 0xff, 0x3f, 0xef, 0x14, 0x00, 0x20, 0xfe, 0x4e, 0xff, 0x73, 0xbd, 0xff, 0xf3, 0x00, 0x5a, 0x15, 0xd0, 0xcc, 0x0c, 0x51,
	),
];
