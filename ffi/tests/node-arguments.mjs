import assert from "node:assert/strict";
import { setImmediate } from "node:timers/promises";
import * as api from "./node/index.js";
import * as Probe from "./node/Probe.js";

const output = { v: Uint8Array.of(3) };
assert.equal(api.encode(output), 2);
assert.deepEqual(output.v, Uint8Array.of(3, 7));

using probe = Probe.asRef({ value: 42 });
let error;
api.hook(() => {
	try {
		probe[Symbol.dispose]();
	} catch (e) {
		error = e.message;
	}
});
assert.equal(Probe.cloneRef(probe).value, 42);
assert.equal(error, "Ref is already borrowed");
assert.equal(api.read(probe), 42);

async function refused() {
	assert.throws(() => api.forward(-1, Promise.reject("unused")), RangeError);
	await setImmediate();
	globalThis.gc();
	await setImmediate();
	return api.live();
}
// The first call also initializes the addon's token tables.
const before = await refused();
assert.equal(await refused(), before);
