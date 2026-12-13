// The codec caller's cold start, once per process: `WebAssembly.compile` of the module's bytes,
// its instantiation through the binding's `load`, the codec path's first run on the loaded
// module, and the median of its next runs. Each prints `<name>\t<wall ns>`. Its argument is the
// module's path, which bench/browser.ts's page serves in a browser.
//
// usage: <node|deno run -A|bun> cold.ts <module.wasm>, or bun browser.ts <browser> <module.wasm> <out-dir> cold.ts

import * as moq from "./web/index.ts";
import { codec } from "./codec.ts";

declare const process: {
	readonly argv: string[];
	getBuiltinModule(id: "node:fs"): { readFileSync(path: string): Uint8Array<ArrayBuffer> };
};

/** The codec path's runs after its first, enough for a median past the clock's tick. */
const WARM = 100;

const bytes = process.getBuiltinModule("node:fs").readFileSync(process.argv[2]!);
const ns = (since: number): number => (performance.now() - since) * 1e6;

let at = performance.now();
const module = await WebAssembly.compile(bytes);
const compile = ns(at);

at = performance.now();
await moq.load(module);
const instantiate = ns(at);

at = performance.now();
const lines = await codec(() => {});
const first = ns(at);

const warm: number[] = [];
for (let i = 0; i < WARM; i++) {
	at = performance.now();
	const again = await codec(() => {});
	warm.push(ns(at));
	if (again.join("\n") !== lines.join("\n")) throw new Error(`the codec path's run ${i + 2} printed other lines than its first`);
}
warm.sort((a, b) => a - b);

console.log(`compile\t${compile}`);
console.log(`instantiate\t${instantiate}`);
console.log(`codec first\t${first}`);
console.log(`codec warm\t${(warm[WARM / 2 - 1]! + warm[WARM / 2]!) / 2}`);
