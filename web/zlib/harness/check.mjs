// Run in a fresh process for each deliberately incompatible module.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const [entry, expected, fault] = process.argv.slice(2);
const Instance = WebAssembly.Instance;
const memories = [];
WebAssembly.Instance = class extends Instance {
	get exports() {
		const api = super.exports;
		if (!api.abi_version) return api;
		memories.push(api.memory);
		if (fault) return { ...api, [fault]: () => 0 };
		return api;
	}
};
const { run } = await import(pathToFileURL(entry));
if (fault) {
	assert.throws(run);
	assert.equal(memories.length, 1);
} else {
	const want = readFileSync(expected, "utf8");
	assert.equal(run(), want);
	assert.equal(memories.length, 1);
	const capacity = memories[0].buffer.byteLength;
	for (let i = 0; i < 3; i++) assert.equal(run(), want);
	assert.equal(memories.length, 1);
	assert.equal(memories[0].buffer.byteLength, capacity, "stream storage leaked");
}
