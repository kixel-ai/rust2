// What each caller's own Wasm costs. Two cuts keep only the exports a minified bundle of the
// caller names: Binaryen's wasm-metadce on the web binding's module, and wasm-ld linking the
// module's own LTO object again with only those exports. Each module runs the same caller,
// cold, in headless Chromium and Firefox, which must print the same lines.
//
// usage: bun size.ts <dir> <link-args> <out-dir> <rounds>
//
// <dir> holds the callers beside the binding's `web/`, as `just ffi caller-size` lays them out;
// <link-args> is what rustc printed for `--print link-args` as it linked the module, with
// `-C save-temps` keeping the object it names.

import { brotliCompressSync, constants } from "node:zlib";
import { mkdir, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { launch } from "../launch.ts";

const [dirArg, argsArg, outArg, roundsArg] = process.argv.slice(2);
if (!dirArg || !argsArg || !outArg || !roundsArg) throw new Error("usage: size.ts <dir> <link-args> <out-dir> <rounds>");
const dir = resolve(dirArg);
const out = resolve(outArg);
const rounds = Number(roundsArg);
await rm(out, { recursive: true, force: true });
await mkdir(out, { recursive: true });

/**
 * The callers: each runs in a browser but `subscribe`, the subscriber without its stand-in
 * publisher, bundled with the loader it would call too.
 */
const CALLERS = [
	{ name: "codec", runs: true },
	{ name: "subscriber", runs: true },
	{ name: "subscribe", runs: false },
] as const;
const BROWSERS = ["chromium", "firefox"] as const;

// #region link

/**
 * The link rustc ran: its environment, and wasm-ld's arguments less each `--export <name>` and
 * `-o <path>`, with those exports, and the module it wrote. rustc prints each word quoted, as
 * Rust's `Debug` writes a string, the environment's as `NAME="value"`.
 */
const link = await (async () => {
	const printed = await Bun.file(argsArg).text();
	const words = Array.from(printed.matchAll(/(?:(\w+)=)?"((?:[^"\\]|\\.)*)"/g), (m) => ({
		name: m[1],
		value: m[2]!.replace(/\\(.)/g, "$1"),
	}));
	const at = words.findIndex((w) => w.name === undefined && w.value.endsWith("rust-lld"));
	if (at < 0) throw new Error(`${argsArg} holds no rust-lld command: did rustc link, or did Cargo find the module fresh?`);
	const env: Record<string, string> = { ...process.env } as Record<string, string>;
	for (const w of words.slice(0, at)) env[w.name!] = w.value;
	const argv: string[] = [];
	const exports: string[] = [];
	let module: string | undefined;
	const rest = words.slice(at).map((w) => w.value);
	for (let i = 0; i < rest.length; i++) {
		if (rest[i] === "--export") exports.push(rest[++i]!);
		else if (rest[i] === "-o") module = rest[++i];
		else argv.push(rest[i]!);
	}
	if (module === undefined) throw new Error(`${argsArg}: rust-lld writes no -o`);
	return { env, argv, exports: new Set(exports), module };
})();
const wasmArg = link.module;

/** Link the module again exporting only `keep`, into `path`, in milliseconds. */
async function relink(keep: Set<string>, path: string): Promise<number> {
	const start = performance.now();
	const exports = [...keep].filter((n) => link.exports.has(n)).flatMap((n) => ["--export", n]);
	const lld = Bun.which(link.argv[0]!, { PATH: link.env.PATH ?? "" });
	if (lld === null) throw new Error(`no ${link.argv[0]} on the PATH rustc linked with`);
	const proc = Bun.spawn([lld, ...link.argv.slice(1), ...exports, "-o", path], { env: link.env, stdout: "ignore", stderr: "pipe" });
	const code = await proc.exited;
	if (code !== 0) throw new Error(`rust-lld exited with ${code}: ${await new Response(proc.stderr).text()}`);
	return performance.now() - start;
}

// #endregion

const full = new Uint8Array(await Bun.file(wasmArg).arrayBuffer());
const exported = WebAssembly.Module.exports(new WebAssembly.Module(full)).map((e) => e.name);

// #region roots

/**
 * The exports `js` can reach: each it names whole, as generated code calls `rt.w.<name>` and a
 * kind lists its `free` and `drop` by name, and each the runtime builds from the glue's
 * prefix or space and a fixed suffix, as `${space}_alloc`, plus the module's memory and its
 * initializer, which the loader calls. A name a minifier mangled would be missed, and the
 * run would throw calling it, which the replay would catch.
 */
function roots(js: string): Set<string> {
	const names = new Set(exported);
	const tokens = new Set(js.match(/[A-Za-z_$][\w$]*/g));
	const found = new Set(["memory", "_initialize"].filter((n) => names.has(n)));
	for (const n of names) if (tokens.has(n)) found.add(n);
	const glue = js.match(/prefix:"(\w+)",space:"(\w+)"/);
	if (glue === null) throw new Error("the bundle names no glue prefix and space: did the loader's shape change?");
	const suffixes = new Set(Array.from(js.matchAll(/\}(_\w+)`/g), (m) => m[1]!));
	for (const s of suffixes) {
		for (const p of [glue[1], glue[2]]) if (names.has(`${p}${s}`)) found.add(`${p}${s}`);
	}
	return found;
}

/**
 * The features rustc's wasm32 targets emit by default, which Binaryen must be told of, as the
 * module's custom sections are stripped. Not `-all`, which also writes newer encodings, such as
 * compact imports, that browsers refuse.
 */
const FEATURES = [
	"--enable-bulk-memory",
	"--enable-bulk-memory-opt",
	"--enable-call-indirect-overlong",
	"--enable-multivalue",
	"--enable-mutable-globals",
	"--enable-nontrapping-float-to-int",
	"--enable-reference-types",
	"--enable-sign-ext",
];

/** Run wasm-metadce on `input` keeping `keep` of its exports, into `path`, in milliseconds. */
async function metadce(input: string, keep: Set<string>, path: string): Promise<number> {
	const graph = exported.map((name, i) => ({ name: `e${i}`, export: name, ...(keep.has(name) ? { root: true } : {}) }));
	const graphPath = `${path}.graph.json`;
	await Bun.write(graphPath, JSON.stringify(graph));
	const start = performance.now();
	// It prints the graph's unreached nodes, which are the exports it removed.
	const proc = Bun.spawn(["wasm-metadce", ...FEATURES, input, "--graph-file", graphPath, "-o", path], { stdout: "ignore", stderr: "pipe" });
	const code = await proc.exited;
	const ms = performance.now() - start;
	if (code !== 0) throw new Error(`wasm-metadce exited with ${code}: ${await new Response(proc.stderr).text()}`);
	return ms;
}

// #endregion
// #region sizes

/** An unsigned LEB128 at `at.i`, advancing it. */
function leb(wasm: Uint8Array, at: { i: number }): number {
	let v = 0;
	for (let shift = 0; ; shift += 7) {
		const b = wasm[at.i++]!;
		v += (b & 0x7f) * 2 ** shift;
		if ((b & 0x80) === 0) return v;
	}
}

/** Each section of `wasm`: its id, where it starts, where its body starts, and its end. */
function* sections(wasm: Uint8Array): Generator<{ id: number; start: number; body: number; end: number }> {
	const at = { i: 8 };
	while (at.i < wasm.length) {
		const start = at.i;
		const id = wasm[at.i++]!;
		const size = leb(wasm, at);
		const body = at.i;
		at.i += size;
		yield { id, start, body, end: at.i };
	}
}

/** `wasm` with each section `replace` maps to other bytes replaced, and dropped where it maps to none. */
function rewrite(wasm: Uint8Array, replace: (id: number, section: Uint8Array) => Uint8Array | undefined): Uint8Array {
	const kept: Uint8Array[] = [wasm.subarray(0, 8)];
	for (const { id, start, end } of sections(wasm)) {
		const section = replace(id, wasm.subarray(start, end));
		if (section !== undefined) kept.push(section);
	}
	const out = new Uint8Array(kept.reduce((n, s) => n + s.length, 0));
	let to = 0;
	for (const s of kept) {
		out.set(s, to);
		to += s.length;
	}
	return out;
}

/** `wasm` without its custom sections, names among them, as `wasm-tools strip -a` leaves it. */
const strip = (wasm: Uint8Array): Uint8Array => rewrite(wasm, (id, section) => (id === 0 ? undefined : section));

/**
 * `wasm` with no element segments, so its table holds no function: what the roots reach by
 * direct calls alone, once metadce runs on it. It traps at its first indirect call, so it only
 * bounds what the table keeps alive.
 */
const tableless = (wasm: Uint8Array): Uint8Array => rewrite(wasm, (id, section) => (id === 9 ? Uint8Array.of(9, 1, 0) : section));

/** The count a section of `id` starts with, as the code section's of functions, or 0 without one. */
function count(wasm: Uint8Array, id: number): number {
	for (const s of sections(wasm)) if (s.id === id) return leb(wasm, { i: s.body });
	return 0;
}

/** The functions `wasm`'s element segments put in its table, from active segments of plain indices. */
function tabled(wasm: Uint8Array): number {
	for (const s of sections(wasm)) {
		if (s.id !== 9) continue;
		const at = { i: s.body };
		let n = 0;
		for (let segments = leb(wasm, at); segments > 0; segments--) {
			if (leb(wasm, at) !== 0) throw new Error("an element segment other than an active one of function indices");
			// Its offset, a constant expression, up to its `end`.
			while (wasm[at.i++] !== 0x0b);
			const entries = leb(wasm, at);
			for (let e = 0; e < entries; e++) leb(wasm, at);
			n += entries;
		}
		return n;
	}
	return 0;
}

/** `bytes` at brotli's quality 11, as a host serves them. */
const brotli = (bytes: Uint8Array): Uint8Array =>
	brotliCompressSync(bytes, {
		params: { [constants.BROTLI_PARAM_QUALITY]: 11, [constants.BROTLI_PARAM_SIZE_HINT]: bytes.length },
	});

// #endregion
// #region browsers

type Run = { lines: string[]; first: number; error?: string };

/**
 * One cold run of `js` over `wasm` in `browser`, on a fresh profile: what it printed, and when
 * its first correct line came, in ms from the navigation's start, so including the page's own
 * load, the module's download, compile, and instantiation, and the caller's run up to it. Both
 * files are brotli'd already, the bytes the download table counts, and served as such.
 */
async function cold(browser: string, js: string, wasm: string, at: string): Promise<Run> {
	await mkdir(at, { recursive: true });
	const page = `<!doctype html><script type="module">
let first;
let lines = [];
let error;
try {
	const response = await fetch("/moq.wasm");
	if (!response.ok) throw new Error(\`/moq.wasm: \${response.status} \${await response.text()}\`);
	const bytes = new Uint8Array(await response.arrayBuffer());
	const { run } = await import("/caller.js");
	lines = await run(bytes, () => (first ??= performance.now()));
} catch (e) {
	error = e instanceof Error ? \`\${e}\\n\${e.stack}\` : String(e);
}
await fetch("/result", { method: "POST", body: JSON.stringify({ lines, first, error }) });
</script>`;
	const limitMs = 120_000;
	const { promise, resolve: done, reject } = Promise.withResolvers<Run>();
	const limit = setTimeout(() => reject(new Error(`${browser} posted nothing for ${limitMs / 1000} s`)), limitMs);
	// Cross-origin isolated, so the clock ticks in microseconds rather than a tenth of a millisecond.
	const headers = { "Cross-Origin-Opener-Policy": "same-origin", "Cross-Origin-Embedder-Policy": "require-corp" };
	const server = Bun.serve({
		hostname: "127.0.0.1",
		port: 0,
		async fetch(req) {
			const path = new URL(req.url).pathname;
			if (req.method === "POST") {
				done(await req.json());
				return new Response();
			}
			if (path === "/") return new Response(page, { headers: { ...headers, "Content-Type": "text/html" } });
			const file = path === "/caller.js" ? js : path === "/moq.wasm" ? wasm : undefined;
			if (file === undefined) return new Response(null, { status: 404 });
			// Served only as counted: a browser that takes no brotli fails the run.
			if (!/\bbr\b/.test(req.headers.get("Accept-Encoding") ?? "")) return new Response(`${browser} accepts no brotli`, { status: 406 });
			const type = file === js ? "text/javascript" : "application/wasm";
			return new Response(Bun.file(file), { headers: { ...headers, "Content-Type": type, "Content-Encoding": "br" } });
			return new Response(null, { status: 404 });
		},
	});
	const { proc, log } = await launch(browser, server.url.href, at);
	proc.exited.then(async (code) => reject(new Error(`${browser} exited with ${code}:\n${await Bun.file(log).text()}`)));
	try {
		const result = await promise;
		if (result.error !== undefined) throw new Error(`${js} failed in ${browser}: ${result.error}`);
		return result;
	} finally {
		clearTimeout(limit);
		proc.kill();
		await proc.exited;
		await server.stop(true);
		await rm(join(at, "profile"), { recursive: true, force: true });
	}
}

const median = (xs: number[]): number => {
	const s = [...xs].sort((a, b) => a - b);
	return s.length % 2 === 1 ? s[(s.length - 1) / 2]! : (s[s.length / 2 - 1]! + s[s.length / 2]!) / 2;
};

// #endregion

const kib = (n: number): string => `${Math.round(n / 1024).toLocaleString("en-US")} KiB`;

// The module through Binaryen with every export kept: its own encoding, apart from what the
// roots remove. And the package without its table's elements, which each caller's roots cut
// to what they reach by direct calls alone.
const allPath = join(out, "all.wasm");
await metadce(wasmArg, new Set(exported), allPath);
const noTable = join(out, "no-table.wasm");
await Bun.write(noTable, tableless(full));

/** A module: `wasm` is it stripped and brotli'd, as the browsers get it. */
type Build = { wasm: string; size: number; brotli: number; functions: number; tabled: number };
const builds: Record<string, Build> = {};
const measure = async (name: string, path: string): Promise<Build> => {
	const bytes = strip(new Uint8Array(await Bun.file(path).arrayBuffer()));
	const compressed = brotli(bytes);
	const served = `${path}.stripped.br`;
	await Bun.write(served, compressed);
	return (builds[name] = { wasm: served, size: bytes.length, brotli: compressed.length, functions: count(bytes, 10), tabled: tabled(bytes) });
};
await measure("package", wasmArg);
await measure("all", allPath);

const callers: Record<string, { js: string; jsBrotli: number; roots: number; bundleMs: number; dceMs: number; linkMs: number }> = {};
for (const { name } of CALLERS) {
	let entry = join(dir, `${name}.ts`);
	if (name === "subscribe") {
		entry = join(dir, "subscribe-entry.ts");
		await Bun.write(entry, 'export { subscribe } from "./subscribe.ts";\nexport { load } from "./web/index.ts";\n');
	}
	const start = performance.now();
	const bundled = await Bun.build({ entrypoints: [entry], target: "browser", format: "esm", minify: true });
	const bundleMs = performance.now() - start;
	if (!bundled.success) throw new AggregateError(bundled.logs, `bundling ${name}.ts failed`);
	const js = await bundled.outputs[0]!.text();
	const jsPath = join(out, `${name}.js`);
	await Bun.write(jsPath, js);
	const rootStart = performance.now();
	const keep = roots(js);
	const rootMs = performance.now() - rootStart;
	const dceMs = rootMs + (await metadce(wasmArg, keep, join(out, `${name}.wasm`)));
	await measure(name, join(out, `${name}.wasm`));
	const linkMs = rootMs + (await relink(keep, join(out, `${name}-relink.wasm`)));
	await measure(`${name} relink`, join(out, `${name}-relink.wasm`));
	await metadce(noTable, keep, join(out, `${name}-no-table.wasm`));
	await measure(`${name} no table`, join(out, `${name}-no-table.wasm`));
	const jsBrotli = brotli(new TextEncoder().encode(js));
	await Bun.write(`${jsPath}.br`, jsBrotli);
	callers[name] = { js: `${jsPath}.br`, jsBrotli: jsBrotli.length, roots: keep.size, bundleMs, dceMs, linkMs };
}

// A browser's first launch on the host sets up what later ones reuse, outside any profile,
// so each browser runs once first, unmeasured.
const runnable = CALLERS.filter((c) => c.runs);
for (const browser of BROWSERS) {
	await cold(browser, callers[runnable[0]!.name]!.js, builds.package!.wasm, join(out, "runs", `warm-${browser}`));
}

// Each round runs every caller on both modules in both browsers, interleaved, so drift in the
// host's load lands on all alike. Every run must print what the first did.
const runs: Record<string, number[]> = {};
const expected: Record<string, string[]> = {};
const load: number[] = [];
for (let round = 0; round < rounds; round++) {
	load.push(Number((await Bun.file("/proc/loadavg").text()).split(" ")[0]));
	for (const { name } of runnable) {
		for (const browser of BROWSERS) {
			for (const build of ["package", name, `${name} relink`]) {
				const key = `${name} ${browser} ${build}`;
				const result = await cold(browser, callers[name]!.js, builds[build]!.wasm, join(out, "runs", key.replaceAll(" ", "-")));
				const want = (expected[name] ??= result.lines);
				if (result.lines.length === 0 || JSON.stringify(result.lines) !== JSON.stringify(want)) {
					throw new Error(`${key} printed other lines than the first run:\n${result.lines.join("\n")}\n--- first:\n${want.join("\n")}`);
				}
				if (typeof result.first !== "number") throw new Error(`${key} never reached its first result`);
				(runs[key] ??= []).push(result.first);
			}
		}
	}
}
for (const [name, lines] of Object.entries(expected)) await Bun.write(join(out, `${name}.txt`), `${lines.join("\n")}\n`);
await Bun.write(join(out, "runs.json"), JSON.stringify(runs, null, "\t"));

const table = (head: string[], rows: string[][]): string =>
	[`| ${head.join(" | ")} |`, `|${head.map((_, i) => (i === 0 ? "---" : "---:")).join("|")}|`, ...rows.map((r) => `| ${r.join(" | ")} |`)].join("\n");
const pct = (part: number, whole: number): string => `${Math.round((100 * part) / whole)}%`;
const n = (v: number): string => v.toLocaleString("en-US");

const pkg = builds.package!;
const row = (label: string, roots: number, b: Build): string[] =>
	[label, n(roots), n(b.functions), n(b.tabled), kib(b.size), kib(b.brotli), pct(b.brotli, pkg.brotli)];
console.log(
	table(
		["module", "exports kept", "functions", "in the table", "stripped", "brotli", "of the package's"],
		[
			row("the package", exported.length, pkg),
			row("every export, through Binaryen", exported.length, builds.all!),
			...CALLERS.flatMap(({ name }) => [
				row(`${name}, metadce`, callers[name]!.roots, builds[name]!),
				row(`${name}, relinked`, callers[name]!.roots, builds[`${name} relink`]!),
				row(`${name}, metadce without the table`, callers[name]!.roots, builds[`${name} no table`]!),
			]),
		],
	),
);
console.log();
console.log(
	table(
		["caller", "bundle, brotli", "with the package", "with metadce's", "with the relinked", "bundle time", "added: metadce", "added: relink"],
		CALLERS.map(({ name }) => {
			const c = callers[name]!;
			const secs = (ms: number): string => `${(ms / 1000).toFixed(1)} s`;
			return [
				name,
				kib(c.jsBrotli),
				kib(c.jsBrotli + pkg.brotli),
				kib(c.jsBrotli + builds[name]!.brotli),
				kib(c.jsBrotli + builds[`${name} relink`]!.brotli),
				`${Math.round(c.bundleMs)} ms`,
				secs(c.dceMs),
				secs(c.linkMs),
			];
		}),
	),
);
console.log();
console.log(
	table(
		[`cold to first correct result, ms, min / median of ${rounds}`, ...BROWSERS.flatMap((b) => [`${b}, package`, `${b}, metadce`, `${b}, relinked`])],
		runnable.map(({ name }) => [
			name,
			...BROWSERS.flatMap((b) =>
				["package", name, `${name} relink`].map((build) => {
					const ms = runs[`${name} ${b} ${build}`]!;
					return `${Math.min(...ms).toFixed(0)} / ${median(ms).toFixed(0)}`;
				}),
			),
		]),
	),
);
console.log();
console.log(`Load average at each round's start: ${load.map((l) => l.toFixed(0)).join(", ")}.`);
