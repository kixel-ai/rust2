// Check the installed exports in JavaScript, where object keys retain condition order.
// Print a TypeScript consumer of every declaration, including modules the transcript skips.
import assert from "node:assert/strict";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const declarations = (dir: string) => readdirSync(dir).filter((file) => file.endsWith(".d.ts")).sort();
let index = 0;
for (const source of process.argv.slice(2)) {
	const { name } = JSON.parse(readFileSync(join(source, "package.json"), "utf8"));
	const installed = join("node_modules", name);
	const { exports, type } = JSON.parse(readFileSync(join(installed, "package.json"), "utf8"));
	assert.equal(type, "module");
	const std = name === "@rust2/std";
	assert.deepEqual(Object.keys(exports).sort(), std ? ["."] : [".", "./*", "./api.node"]);
	if (!std) {
		assert.equal(exports["./api.node"], "./api.node");
		assert.deepEqual(readdirSync(installed).filter((file) => /^(rt|glue)\./.test(file)), []);
		const api = await import(pathToFileURL(resolve(installed, "index.js")).href);
		assert.match(Function.prototype.toString.call(api.nextPacket), /\[native code\]/);
		console.log(`import { keyBytes } from ${JSON.stringify(name)};`);
		console.log("const keys: Uint8Array[] = [new Uint8Array(new SharedArrayBuffer(2))];");
		console.log("const ownedKeys: Uint8Array<ArrayBuffer>[] = keyBytes(keys);");
		console.log("structuredClone(ownedKeys, { transfer: ownedKeys.map(key => key.buffer) });");
	}
	assert.deepEqual(readdirSync(installed).filter((file) => file.endsWith(".ts") && !file.endsWith(".d.ts")), [], name);
	const files = declarations(source);
	assert.deepEqual(declarations(installed), files, name);
	assert.ok(files.includes(std ? "std.d.ts" : "index.d.ts"), name);
	for (const file of files) {
		const module = file.slice(0, -".d.ts".length);
		const root = std || module === "index";
		const path = root ? name : `${name}/${module}`;
		const entry = exports[root ? "." : "./*"];
		assert.deepEqual(Object.keys(entry), ["types", "default"], path);
		assert.equal(entry.types.replace("*", module), `./${file}`, path);
		assert.equal(entry.default.replace("*", module), `./${module}.js`, path);
		assert.ok(statSync(join(installed, `${module}.js`)).isFile(), path);
		console.log(`export type * as M${index++} from ${JSON.stringify(path)};`);
	}
}
