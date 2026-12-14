// Embed only a standalone core built against the native workspace's pin.
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import assert from "node:assert/strict";

const bytes = readFileSync(process.argv[2]);
const module = new WebAssembly.Module(bytes);
assert.deepEqual(WebAssembly.Module.imports(module), []);
const api = new WebAssembly.Instance(module).exports;
assert.equal(api.abi_version(), 1);
const version = Buffer.from(api.memory.buffer, api.zlib_rs_version_ptr(), api.zlib_rs_version_len()).toString();
for (const file of ["../../../nightly/Cargo.lock", "../wasm/Cargo.lock"]) {
	const lock = readFileSync(new URL(file, import.meta.url), "utf8");
	assert.equal(lock.match(/name = "zlib-rs"\r?\nversion = "([^"]+)"/)?.[1], version);
}
const dest = new URL("../src/web/zlib.wasm.b64", import.meta.url);
const encoded = bytes.toString("base64");
if (!existsSync(dest) || readFileSync(dest, "utf8") !== encoded) writeFileSync(dest, encoded);
