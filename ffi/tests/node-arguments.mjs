import assert from "node:assert/strict";
import { setImmediate } from "node:timers/promises";
import * as api from "./node/index.js";
import * as Mark from "./node/Mark.js";
import * as Meter from "./node/Meter.js";
import * as Probe from "./node/Probe.js";
import * as Stamp from "./node/Stamp.js";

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

// A receiver and the record after it are read at once, yet a getter of the record that calls
// back, or disposes the receiver, finds each call apart.
const meter = Meter.new(1);
const other = Meter.new(100);
assert.equal(Meter.add(meter, { a: 2, get b() { return Meter.add(other, { a: 1, b: 2 }); } }), 106);
assert.equal(Meter.add(meter, { a: 1, get b() { return Meter.add(meter, { a: 1, b: 1 }); } }), 217);
assert.throws(() => Meter.add(meter, { a: 0, get b() { meter[Symbol.dispose](); return 0; } }), /Meter is closed/);
assert.throws(() => Meter.add(meter, { a: 0, b: 0 }), /Meter is closed/);
for (const value of [undefined, {}, Stamp.new(1, 2), probe]) {
	assert.throws(() => Meter.add(value, { a: 0, b: 0 }), TypeError);
}
assert.equal(Meter.add(other, { a: 0, b: 0 }), 103);

// A `Copy` value is only ever read as the type the addon made it.
const stamp = Stamp.new(1, 9);
assert.equal(Stamp.sum(stamp), 10);
assert.equal(Mark.difference(Mark.new(9, 4)), 5);
for (const other of [Mark.new(1, 9), probe, {}, 1n, undefined]) {
	assert.throws(() => Stamp.sum(other), RangeError);
}

// An addon loaded over another `@rust2/std` still trusts only what it signed.
const forged = await import("./forged/node/index.js");
const ForgedStamp = await import("./forged/node/Stamp.js");
const std = await import("./forged/node_modules/@rust2/std/std.js");
const own = ForgedStamp.new(1, 2);
assert.equal(ForgedStamp.sum(own), 3);
assert.throws(() => ForgedStamp.sum(stamp), RangeError);
for (const bit of [0n, 8n, 64n, 128n, 191n, 192n, 256n]) {
	assert.throws(() => ForgedStamp.sum(std.forge(own, bit)), RangeError);
}
assert.equal(forged.sum(Uint8Array.of(1, 2)), 3);

// Bytes the addon lends are read in place until disposed, then never again: another addon
// copies them.
const sibling = await import("./sibling/index.js");
const SiblingStamp = await import("./sibling/Stamp.js");
assert.throws(() => SiblingStamp.sum(stamp), RangeError);
for (const n of [0, 1, 64, 65, 255]) {
	const lent = api.bytes(n);
	assert.equal(lent.length, n);
	assert.equal(api.sum(lent), n * n);
	assert.equal(sibling.sum(lent), n * n);
	lent[Symbol.dispose]();
	lent[Symbol.dispose]();
	assert.throws(() => api.sum(lent), /Bytes is closed/);
	assert.throws(() => sibling.sum(lent), /Bytes is closed/);
}

// Disposal frees at once, and collection what no one disposed.
const count = 1000;
const held = api.live();
for (let i = 0; i < count; i++) api.bytes(200)[Symbol.dispose]();
assert.ok(api.live() - held < count / 10);
for (let i = 0; i < count; i++) api.bytes(200);
for (let i = 0; i < 100 && api.live() - held >= count / 10; i++) {
	globalThis.gc();
	await setImmediate();
}
assert.ok(api.live() - held < count / 10);
