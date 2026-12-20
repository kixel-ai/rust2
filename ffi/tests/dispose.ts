// An engine without `Symbol.dispose`, as stable Safari is: a runtime and `@rust2/std`, run in a
// context whose `Symbol` lacks it, define it as the registry's `Symbol.for("Symbol.dispose")`,
// which esbuild's `using` helper falls back to, before any class keys a method on it. The runtime is
// not bundled with `@rust2/std`, which it requires as a bundler that inlines requires does:
// evaluated at its first use, so the runtime's own code must reach it before it keys a method.
//
// usage: node dispose.ts <runtime-entry> <std.ts>

import { execFileSync } from "node:child_process";
import path from "node:path";
import vm from "node:vm";

const [entry, std] = process.argv.slice(2);
if (!entry || !std) throw new Error("usage: dispose.ts <runtime-entry> <std.ts>");
const esbuild = (args: string[], input?: string) =>
	execFileSync("esbuild", ["--bundle", "--target=es2022", ...args], { encoding: "utf8", input });

const stdCode = esbuild([std, "--format=iife", "--global-name=std"]);
const isStd = path.resolve(entry) === path.resolve(std);
const runtimeCode = isStd ? "" : esbuild([entry, "--format=cjs", "--external:@rust2/std"]);

// The built-in `Symbol`, but for `dispose` and `asyncDispose`, which cannot be deleted from it.
const FakeSymbol = Object.defineProperties(
	(description?: string) => Symbol(description),
	Object.fromEntries(Reflect.ownKeys(Symbol).filter((key) => key !== "dispose" && key !== "asyncDispose").map((key) => [key, Object.getOwnPropertyDescriptor(Symbol, key)!])),
);

// A bare realm also catches eager access to APIs absent from audio worklets.
const context = vm.createContext({ Symbol: FakeSymbol });
if (vm.runInContext("typeof Symbol.dispose", context) !== "undefined") throw new Error("the context's Symbol still has dispose");

// `@rust2/std` as a lazy module: its code runs on the first property read of what `require`
// returns, as an inlined `require` runs it at the first use of its binding.
const lazyStd = vm.runInContext(
	`(function (code) {
		let loaded;
		return new Proxy({}, {
			get(_, key) {
				loaded ??= (0, eval)(code + ";std");
				return loaded[key];
			},
		});
	})`,
	context,
)(stdCode);

let exported: Record<string, unknown>;
if (isStd) {
	exported = vm.runInContext(`${stdCode};std`, context) as Record<string, unknown>;
} else {
	const module = { exports: {} as Record<string, unknown> };
	const require = (name: string) => {
		if (name === "@rust2/std") return lazyStd;
		throw new Error(`the runtime requires ${name}`);
	};
	vm.runInContext(`(function (module, exports, require) {\n${runtimeCode}\n})`, context)(module, module.exports, require);
	exported = module.exports;
}

const registry = Symbol.for("Symbol.dispose");
const defined = vm.runInContext("Symbol.dispose", context);
if (defined !== registry) throw new Error(`Symbol.dispose is ${String(defined)}, not the registry's`);

// Each class that disposes does so under that symbol, and none under the string "undefined".
let disposing = 0;
const check = (name: string, proto: object) => {
	if (Object.hasOwn(proto, "undefined")) throw new Error(`${name} keys a method on "undefined"`);
	if (Object.getOwnPropertySymbols(proto).includes(registry)) disposing++;
};
for (const [name, value] of Object.entries(exported)) {
	if (typeof value !== "function" || !value.prototype) continue;
	check(name, value.prototype);
}
if (disposing === 0) throw new Error("no exported class disposes under the registry's symbol");

// Text and cancellation still fail explicitly when requested in this realm.
if (isStd) {
	for (const [expression, missing] of [
		['std.str("x")', "TextEncoder"],
		["std.strFromUtf8(new Uint8Array())", "TextDecoder"],
		["std.ready(1).withSignal({})", "AbortSignal"],
	]) {
		try {
			vm.runInContext(expression, context);
		} catch (error) {
			if (String(error).includes(missing)) continue;
			throw error;
		}
		throw new Error(`${expression} succeeded without ${missing}`);
	}
}

// A callback failure must poison the module even when Rust cannot print the message.
if (!isStd) {
	for (const call of [() => (exported.abort as (message: string) => never)("bad gain"), exported.enter as () => number]) {
		try {
			call();
		} catch (error) {
			if (String((error as Error).cause) === "Error: bad gain") continue;
			throw error;
		}
		throw new Error("the module survived an abort");
	}
}
