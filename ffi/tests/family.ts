// The family fixture's npm packages, as a consumer installs them: `@family/family-net` and
// `@family/family-mux` each export only their crate's items, over the one module the
// aggregate `@family/family` holds, so a handle the one returns passes into the other's
// function, and `unload` through either ends every handle of both. The aggregate's own items
// share that module too. With RUST2_WASM naming the module, it loads those bytes, as a
// browser page does; without, the aggregate's own. It prints `ok`.

import * as aggregate from "@family/family";
import * as AggregateClient from "@family/family/NetClient";
import { MUX_MEDIA, muxRead, unload } from "@family/family-mux";
import { load, NetClient } from "@family/family-net";

// Node's globals, which the binding's types leave out.
declare const process: {
	readonly env: Record<string, string | undefined>;
	exit(code: number): never;
	readonly stderr: { write(text: string): boolean };
	readonly stdout: { write(text: string): boolean };
	getBuiltinModule(id: "node:fs"): { readFileSync(path: string): Uint8Array<ArrayBuffer> };
};

function check(ok: boolean, what: string): void {
	if (!ok) {
		process.stderr.write(`failed: ${what}\n`);
		process.exit(1);
	}
}

/** What `f` threw, or `returned`. */
function thrown(f: () => unknown): string {
	try {
		f();
		return "returned";
	} catch (error) {
		return String(error);
	}
}

/** A client of `x` from net's package, typed as mux's function takes it. */
export function client(x: number): NetClient.NetClient {
	return NetClient.new(x);
}

const wasm = process.env["RUST2_WASM"];
const source = (): Uint8Array<ArrayBuffer> | undefined =>
	wasm === undefined ? undefined : process.getBuiltinModule("node:fs").readFileSync(wasm);

await load(source());
const net = client(42);
check(muxRead(net) === 42, "mux's function reads net's client");
check(MUX_MEDIA === 1, `mux's constant is ${MUX_MEDIA}`);
check(NetClient.samples(net, false)[0] === 42, "net's client returns its samples");
check((await NetClient.later(net, true))[0] === -0.5, "net's client completes its call");
// The aggregate's handles are the same module's.
const viaAggregate = AggregateClient.new(7);
check(muxRead(viaAggregate) === 7, "mux's function reads the aggregate's client");
check(aggregate.muxRead(net) === 42, "the aggregate's function reads net's client");

// Unloading through mux's package ends net's client, and loading through net's loads anew.
unload();
const gone = thrown(() => NetClient.value(net));
check(gone === "Error: NetClient: the module it belongs to was unloaded", `net's client after unload: ${gone}`);
await load(source());
const again = client(9);
check(muxRead(again) === 9, "mux's function reads a client from the reloaded module");
aggregate.unload();
check(thrown(() => muxRead(again)).includes("was unloaded"), "the aggregate's unload ends net's client");
process.stdout.write("ok\n");
