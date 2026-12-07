// An engine without `Symbol.dispose`, as stable Safari and Hermes are: a runtime and `@rust2/std`,
// run in a context whose `Symbol` lacks it, define it as the registry's `Symbol.for("Symbol.dispose")`,
// which esbuild's `using` helper falls back to, before any class keys a method on it. The runtime is
// not bundled with `@rust2/std`, which it requires as Metro's `inlineRequires` does: evaluated at
// its first use, so the runtime's own code must reach it before it keys a method.
//
// usage: node dispose.ts <runtime-entry> <std.ts>

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import path from "node:path";
import vm from "node:vm";

const [entry, std] = process.argv.slice(2);
if (!entry || !std) throw new Error("usage: dispose.ts <runtime-entry> <std.ts>");
const esbuild = (args: string[], input?: string) =>
	execFileSync("esbuild", ["--bundle", "--target=es2022", ...args], { encoding: "utf8", input });

// React Native's runtime as rust2-ffi writes it: each region of the web's `rt.ts` marked shared
// stands in its `// #shared` line.
function reactNative(file: string): string {
	const web = readFileSync(path.join(path.dirname(file), "rt.ts"), "utf8");
	const shared = [...web.matchAll(/\/\/ #region shared\n([\s\S]*?)\/\/ #endregion shared\n/g)].map((m) => m[1]).join("");
	return readFileSync(file, "utf8").replace("// #shared\n", () => shared);
}
const stdCode = esbuild([std, "--format=iife", "--global-name=std"]);
const isStd = path.resolve(entry) === path.resolve(std);
const rn = path.basename(entry).includes(".rn.");
const externals = ["--format=cjs", "--external:@rust2/std", "--external:react-native"];
const runtimeCode = isStd
	? ""
	: rn
		? esbuild(["--loader=ts", ...externals], reactNative(entry))
		: esbuild([entry, ...externals]);

// The built-in `Symbol`, but for `dispose` and `asyncDispose`, which cannot be deleted from it.
const FakeSymbol = Object.defineProperties(
	(description?: string) => Symbol(description),
	Object.fromEntries(Reflect.ownKeys(Symbol).filter((key) => key !== "dispose" && key !== "asyncDispose").map((key) => [key, Object.getOwnPropertyDescriptor(Symbol, key)!])),
);

// What a browser gives the runtime that a bare context lacks.
const { TextEncoder, TextDecoder, URL, console, queueMicrotask, setTimeout, clearTimeout, performance } = globalThis;
const context = vm.createContext({ Symbol: FakeSymbol, TextEncoder, TextDecoder, URL, console, queueMicrotask, setTimeout, clearTimeout, performance });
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
// The JSI installer a React Native runtime hands its kit to, which holds the classes the module
// makes, as the module's own code reaches them.
let kit: Record<string, unknown> | undefined;
if (isStd) {
	exported = vm.runInContext(`${stdCode};std`, context) as Record<string, unknown>;
} else {
	const module = { exports: {} as Record<string, unknown> };
	const require = (name: string) => {
		if (name === "@rust2/std") return lazyStd;
		if (name === "react-native") return { TurboModuleRegistry: { getEnforcing: () => ({}) } };
		throw new Error(`the runtime requires ${name}`);
	};
	vm.runInContext(`(function (module, exports, require) {\n${runtimeCode}\n})`, context)(module, module.exports, require);
	exported = module.exports;
	if (rn) {
		const installer = {
			install(k: Record<string, unknown>) {
				kit = k;
				return true;
			},
		};
		(context as Record<string, unknown>).installer = installer;
		// It rejects once it reads the natives the installer made none of, after installing.
		(exported.load as (m: object) => Promise<void>)({ global: "installer", module: "", file: "", contract: 0n, glue: 0n, stdAbi: 0, targets: [] }).catch(() => {});
		if (!kit) throw new Error("the runtime installed no kit");
	}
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
// What the JSI module calls: `Handle`'s and the waker's prototypes, which each dispose.
for (const name of ["Handle", "Waker"]) {
	const proto = kit?.[name] as object | undefined;
	if (!kit) break;
	if (!proto) throw new Error(`the kit has no ${name}`);
	check(`the kit's ${name}`, proto);
	if (!Object.getOwnPropertySymbols(proto).includes(registry)) throw new Error(`the kit's ${name} does not dispose under the registry's symbol`);
}
if (disposing === 0) throw new Error("no exported class disposes under the registry's symbol");
