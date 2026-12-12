// Runs a fixture's harness both ways on the same inputs and fails on any difference:
// natively, as the fixture's wasm32 build, and as its TypeScript translation, as
// `oracle.ts` compares them.
//
// usage: node differential.ts <fixture.wasm> <harness.ts> <cases> <salt> [glue.js]
//
// <cases> random inputs run, or that many per case of a harness that names its cases,
// drawn from streams <salt> mixes into, which the summary prints. A module that
// wasm-bindgen's CLI processed runs with [glue.js], the `_bg.js` of its glue.

import { inputs, salt as parseSalt } from "./inputs.ts";
import { oracle } from "./oracle.ts";

const [wasmPath, harnessPath, countArg, saltArg, gluePath] = process.argv.slice(2);
if (!wasmPath || !harnessPath || !countArg || !saltArg) {
	throw new Error("usage: differential.ts <fixture.wasm> <harness.ts> <cases> <salt> [glue.js]");
}
const salt = parseSalt(saltArg);

const { harness, check } = await oracle(wasmPath, harnessPath, gluePath);
const cases = inputs(harness, Number(countArg), salt);

let failures = 0;
let panics = 0;
let aborts = 0;
for (const input of cases) {
	const verdict = await check(input);
	if (!verdict.agree) {
		if (++failures <= 20) console.error(verdict.report);
		continue;
	}
	if (verdict.outcome === "abort") aborts++;
	else if (!(verdict.outcome instanceof Uint8Array) && "panic" in verdict.outcome) panics++;
}

console.log(`${cases.length} cases, salt 0x${salt.toString(16)}, ${panics} panics, ${aborts} aborts, ${failures} differences`);
if (failures > 0) process.exit(1);
