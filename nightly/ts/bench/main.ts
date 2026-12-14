// Bun-specific bundling, workload generation and the headless browser transport.
// xtask builds the fixtures, selects engines, checks native results and renders the report.
import { mkdir, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import type { BunPlugin } from "bun";

import { Wasm } from "../tests/wasm.ts";
import type { Config } from "./entry.ts";
import { type Cold, hex, type Timing } from "./time.ts";
import { handoffs, workloads } from "./workloads.ts";

/** A step's cost, in seconds. */
interface Step {
	step: string;
	wall: number;
	cpu: number;
}

/** What `build` made, as paths, and what each step cost. */
interface Built {
	/** The wasm32 build at the profile moq's WASM shipped with. */
	wasm: string;
	/** The same at `wasm-checked`, which keeps the translation's checks. */
	checked: string;
	/** `checked` as wasm2js lowered it: an ES module of its exports. */
	lowered: string;
	/** rust2-ffi's export of the fixture's facade, whose `web/` the rust2-wasm route imports. */
	export: string;
	/** The export's module, built at `wasm-checked`. */
	exported: string;
	/** The translation. */
	translated: string;
	steps: Step[];
}

interface Engine {
	engine: string;
	timings: Timing[];
	cold: { codec: Cold[]; handoff: Cold[] };
}

const out = resolve(process.argv[2]);
const { checkout, codec, task, sampleMs, rounds, seed, route, filter, routes } = await Bun.file(join(out, "build.json")).json() as {
	checkout: string; codec: Built; task: Built; sampleMs: number; rounds: number; seed: number;
	route: string | null; filter: string | null; routes: string[];
};
// The page's longest step is a round's warm-up, a few samples of each of a few hundred
// bodies: a few seconds at the default 2 ms, so this long a silence is a hang.
const stallMs = Math.max(30_000, 1000 * sampleMs);

/** A browser `browser()` drives: `argv` opens `url` headless on a fresh `profile`. */
interface Browser {
	name: string;
	command: string;
	argv(url: string, profile: string): string[];
	/** Writes what `profile` needs before the first launch. */
	setup?(profile: string): Promise<void>;
}

// No sandbox: the page is our own, and CI runners refuse the user namespaces it needs.
const chromium: Browser = {
	name: "Chrome",
	command: "chromium",
	argv: (url, profile) => ["--headless", "--no-sandbox", "--no-first-run", `--user-data-dir=${profile}`, url],
};

// `--no-remote` keeps a Firefox the user has open from taking the page. The prefs keep a
// fresh profile from opening a first-run tab beside it.
const firefox: Browser = {
	name: "Firefox",
	command: "firefox",
	argv: (url, profile) => ["--headless", "--no-remote", "--profile", profile, url],
	async setup(profile) {
		const prefs = {
			"browser.aboutwelcome.enabled": false,
			"browser.shell.checkDefaultBrowser": false,
			"browser.startup.homepage_override.mstone": "ignore",
			"datareporting.policy.dataSubmissionPolicyBypassNotification": true,
		};
		const lines = Object.entries(prefs).map(([k, v]) => `user_pref(${JSON.stringify(k)}, ${JSON.stringify(v)});\n`);
		await Bun.write(join(profile, "user.js"), lines.join(""));
	},
};

async function browser({ name, command, argv, setup }: Browser): Promise<Engine> {
	const { promise, resolve, reject } = Promise.withResolvers<Engine>();
	let step = "loading the page";
	let stall: Timer | undefined;
	const progress = () => {
		clearTimeout(stall);
		stall = setTimeout(() => fail(`stalled for ${stallMs / 1000} s while ${step}`), stallMs);
	};
	const server = Bun.serve({
		hostname: "127.0.0.1",
		port: 0,
		async fetch(req) {
			const path = new URL(req.url).pathname;
			if (req.method === "POST") {
				const body = await req.text();
				if (path === "/progress") {
					step = body;
					progress();
				} else if (path === "/result") resolve(JSON.parse(body));
				else reject(new Error(`${name}: ${body}`));
				return new Response();
			}
			const file = Bun.file(join(out, path === "/" ? "index.html" : path.slice(1)));
			if (!(await file.exists())) return new Response(null, { status: 404 });
			// Cross-origin isolated, so performance.now() is precise to 5µs in Chrome and 20µs
			// in Firefox, rather than 100µs and 1 ms. Never stored, so each worker's load of a
			// route is cold: no engine caches code it compiled for an earlier one by the response.
			const headers = {
				"Cross-Origin-Opener-Policy": "same-origin",
				"Cross-Origin-Embedder-Policy": "require-corp",
				"Cache-Control": "no-store",
			};
			return new Response(file, { headers });
		},
	});
	// A fresh profile each run, so no state from the last one carries over.
	const profile = join(out, command);
	await rm(profile, { recursive: true, force: true });
	await mkdir(profile, { recursive: true });
	await setup?.(profile);
	// Its stderr goes to a file, which a child left behind cannot hold open as it can a pipe.
	const log = join(out, `${command}.log`);
	const proc = Bun.spawn([command, ...argv(server.url.href, profile)], { stdout: "ignore", stderr: Bun.file(log) });
	const fail = async (why: string) => {
		proc.kill("SIGKILL");
		reject(new Error(`${name} ${why}:\n${await Bun.file(log).text()}`));
	};
	proc.exited.then((code) => fail(`exited with ${code}`));
	progress();
	try {
		// The user agent reduces the version to its major number.
		return { ...(await promise), engine: text([command, "--version"]) };
	} finally {
		proc.kill();
		// Closing the server first drops any progress still in flight.
		await server.stop(true);
		clearTimeout(stall);
	}
}

function text(cmd: string[]): string {
	const proc = Bun.spawnSync(cmd, { stderr: "inherit" });
	if (!proc.success) throw new Error(`${cmd.join(" ")} failed`);
	return proc.stdout.toString().trim();
}

const engine = process.argv[3];
if (engine) {
	if (engine !== "chromium" && engine !== "firefox") throw new Error(engine);
	console.log(JSON.stringify(await browser(engine === "chromium" ? chromium : firefox)));
	process.exit(0);
}

const extra = route === null ? undefined : await extraRoute(route);

/** `--route`'s name, and the bundles of the translations in its directory, which must both be there. */
async function extraRoute(arg: string): Promise<{ name: string; codec: Uint8Array<ArrayBuffer>; task: Uint8Array<ArrayBuffer> }> {
	const at = arg.indexOf("=");
	const name = arg.slice(0, at);
	if (at < 1 || at === arg.length - 1) throw new Error(`--route takes name=dir, not ${arg}`);
	if (routes.includes(name)) throw new Error(`--route ${name} is already a route`);
	const dir = resolve(arg.slice(at + 1));
	const codec = join(dir, "translated");
	const task = join(dir, "task");
	for (const file of [join(codec, "bench.ts"), join(task, "model.ts")]) {
		if (!(await Bun.file(file).exists())) throw new Error(`--route ${name}: ${file} is missing`);
	}
	return { name, codec: await bundle(await codecEntry(codec)), task: await bundle(await taskEntry(task)) };
}

// `moq/` is the checkout, whose own imports resolve through its install.
const moq: BunPlugin = {
	name: "moq",
	setup(build) {
		build.onResolve({ filter: /^moq\// }, ({ path }) => ({ path: join(checkout, path.slice("moq/".length)) }));
	},
};

/**
 * `entry` bundled and minified, as a consumer ships it: each route is timed and sized as
 * this. Its wall and CPU time go to `steps` as the step `step`.
 */
async function bundle(entry: string, plugins: BunPlugin[] = [], steps?: Step[], step = ""): Promise<Uint8Array<ArrayBuffer>> {
	const start = performance.now();
	const cpu = process.cpuUsage();
	const result = await Bun.build({ entrypoints: [entry], target: "browser", external: ["node:*"], minify: true, plugins });
	const used = process.cpuUsage(cpu);
	steps?.push({ step, wall: (performance.now() - start) / 1000, cpu: (used.user + used.system) / 1e6 });
	if (result.outputs.length !== 1) throw new Error(`bundling ${entry} made ${result.outputs.length} files`);
	return new Uint8Array(await result.outputs[0].arrayBuffer());
}

async function read(path: string): Promise<Uint8Array<ArrayBuffer>> {
	return new Uint8Array(await Bun.file(path).arrayBuffer());
}

// The page reports an entry that fails to load or throws before it can report itself.
const page = `<!doctype html>
<script>
	addEventListener("error", (e) => fetch("/error", { method: "POST", body: e.message ?? \`\${e.target.src} failed to load\` }), true);
</script>
<script type="module" src="entry.js"></script>
`;

const handWritten = join(import.meta.dir, "moq.ts");

// The codec fixture's translation, whose `bench::run` takes its input as a byte slice.
async function codecEntry(dir: string): Promise<string> {
	const entry = join(dir, "bench-entry.ts");
	await Bun.write(
		entry,
		`import * as rs from "./rs.ts";
import { run as bench } from "./bench.ts";

export const run = (input: Uint8Array) => bench(rs.byteSliceFrom(input));
`,
	);
	return entry;
}

// The task fixture's translation, as `bench/task.ts` drives it.
async function taskEntry(dir: string): Promise<string> {
	const entry = join(dir, "bench-entry.ts");
	await Bun.write(
		entry,
		`import * as rs from "./rs.ts";
import * as Channel from "./model.Channel.ts";
import { drain } from "./model.ts";
import { polled, spawned } from ${JSON.stringify(join(import.meta.dir, "task.ts"))};

const fixture = { Pending: rs.Pending, spawn: rs.spawn, Channel, drain };
export const run = polled(fixture);
export const spawn = spawned(fixture);
`,
	);
	return entry;
}

// A fixture's export through rust2-ffi, as a consumer calls it: the module, `wasm` beside
// the bundle, loaded once, and `bench::run` through the generated binding, its output
// copied out of the bytes Rust returns, which are then freed.
async function webEntry(built: Built, wasm: string): Promise<string> {
	const entry = join(built.export, "bench-entry.ts");
	await Bun.write(
		entry,
		`import { load, run as call } from "./web/index.ts";
import { fresh } from ${JSON.stringify(join(import.meta.dir, "fresh.ts"))};

const url = new URL(${JSON.stringify(wasm)}, import.meta.url);
const bytes = url.protocol === "file:" ? (await import("node:fs/promises")).readFile(url) : fetch(url).then((r) => r.arrayBuffer());
await load(fresh(new Uint8Array(await bytes)));

export function run(input: Uint8Array): Uint8Array {
	const out = call(input);
	try {
		return out.slice();
	} finally {
		out[Symbol.dispose]();
	}
}
`,
	);
	return entry;
}

const std = join(out, "std");
const stdPackage: BunPlugin = {
	name: "@rust2/std",
	setup(build) {
		build.onResolve({ filter: /^@rust2\/std$/ }, () => ({ path: join(std, "web", "std.js") }));
	},
};
/** A fixture's routes as they ship, each its files, and what made them. */
interface Shipped {
	wasm: Uint8Array<ArrayBuffer>;
	checked: Uint8Array<ArrayBuffer>;
	lowered: Uint8Array<ArrayBuffer>;
	exported: Uint8Array<ArrayBuffer>;
	binding: Uint8Array<ArrayBuffer>;
	hand: Uint8Array<ArrayBuffer>;
	translation: Uint8Array<ArrayBuffer>;
	steps: Step[];
}

async function ship(built: Built, prefix: string, hand: string, translated: string, plugins: BunPlugin[]): Promise<Shipped> {
	const { steps } = built;
	return {
		wasm: await read(built.wasm),
		checked: await read(built.checked),
		lowered: await bundle(built.lowered, [], steps, "wasm2js's bundle"),
		exported: await read(built.exported),
		binding: await bundle(await webEntry(built, `${prefix}rust2-wasm.wasm`), [stdPackage], steps, "rust2-wasm's bundle"),
		hand: await bundle(hand, plugins, steps, "hand-written's bundle"),
		translation: await bundle(translated, [], steps, "translated's bundle"),
		steps,
	};
}
const codecShip = await ship(codec, "", handWritten, await codecEntry(codec.translated), [moq]);
// The task fixture: its channel, its async functions, and their runtime, as each route ships them.
const taskShip = await ship(task, "task-", join(import.meta.dir, "task.ts"), await taskEntry(task.translated), []);

await Promise.all([
	Bun.write(join(out, "entry.js"), await bundle(join(import.meta.dir, "entry.ts"))),
	...files("bench", "", codecShip),
	...files("task", "task-", taskShip),
	Bun.write(join(out, "moq.js"), codecShip.hand),
	Bun.write(join(out, "translated.js"), codecShip.translation),
	Bun.write(join(out, "translated-aa.js"), codecShip.translation),
	Bun.write(join(out, "task-hand.js"), taskShip.hand),
	Bun.write(join(out, "task-translated.js"), taskShip.translation),
	Bun.write(join(out, "task-spawned.js"), taskShip.translation),
	Bun.write(join(out, "task-translated-aa.js"), taskShip.translation),
	Bun.write(join(out, "package.json"), '{ "type": "module" }\n'),
	Bun.write(join(out, "index.html"), page),
	extra && Bun.write(join(out, "route.js"), extra.codec),
	extra && Bun.write(join(out, "task-route.js"), extra.task),
]);

/** The wasm32 builds' files, as `entry.ts` names them. */
function files(wasm: string, prefix: string, s: Shipped): Promise<number>[] {
	return [
		Bun.write(join(out, `${wasm}.wasm`), s.wasm),
		Bun.write(join(out, `${wasm}-checked.wasm`), s.checked),
		Bun.write(join(out, `${wasm}-wasm2js.js`), s.lowered),
		Bun.write(join(out, `${prefix}rust2-wasm.js`), s.binding),
		Bun.write(join(out, `${prefix}rust2-wasm.wasm`), s.exported),
	];
}

/** Each route's files, and the build steps that make them. */
function shipped(s: Shipped, extraFile?: Uint8Array<ArrayBuffer>) {
	return [
		{ route: "wasm", files: [s.wasm], steps: ["wasm"] },
		{ route: "wasm checked", files: [s.checked], steps: ["wasm checked"] },
		{ route: "wasm2js", files: [s.lowered], steps: ["wasm checked", "wasm2js", "wasm2js's bundle"] },
		{ route: "rust2-wasm", files: [s.exported, s.binding], steps: ["rust2-ffi", "export's build", "rust2-wasm's bundle"] },
		{ route: "hand-written", files: [s.hand], steps: ["hand-written's bundle"] },
		{ route: "translated", files: [s.translation], steps: ["rust2-ts", "translated's bundle"] },
		...(extra && extraFile ? [{ route: extra.name, files: [extraFile], steps: [] }] : []),
	].map(({ route, files, steps }) => {
		const sum = (f: (b: Uint8Array<ArrayBuffer>) => number) => files.reduce((n, b) => n + f(b), 0);
		const cost = steps.map((name) => {
			const step = s.steps.find((t) => t.step === name);
			if (!step) throw new Error(`no build step ${name}`);
			return step;
		});
		return {
			route,
			raw: sum((b) => b.byteLength),
			gzip: sum((b) => Bun.gzipSync(b, { level: 9 }).byteLength),
			wall: cost.reduce((n, t) => n + t.wall, 0),
			cpu: cost.reduce((n, t) => n + t.cpu, 0),
			built: steps.length > 0,
		};
	});
}
const sizes = shipped(codecShip, extra?.codec);
const taskSizes = shipped(taskShip, extra?.task);

// The workloads, made by the wasm32 build, which also gives each its expected output.
const wasm = new Wasm(await WebAssembly.compile(codecShip.wasm));
function expected(input: Uint8Array): Uint8Array {
	const output = wasm.call(input);
	if (!(output instanceof Uint8Array)) throw new Error(`native Rust traps on ${hex(input)}`);
	return output;
}
const prefixes = (filter ?? "").split(",");
// An empty prefix starts every name, so `--filter int/,` would select every workload.
if (filter !== null && prefixes.includes("")) throw new Error(`--filter ${filter} has an empty prefix`);
const list = workloads(expected).filter((w) => prefixes.some((p) => w.name.startsWith(p)));
if (list.length === 0) throw new Error(`--filter ${filter} matches no codec workloads`);
const handoffList = handoffs();
const config: Config = {
	sampleMs,
	rounds,
	seed,
	workloads: list.map((w) => ({ name: w.name, op: w.op, items: w.items, input: hex(w.input) })),
	handoffs: handoffList.map((w) => ({ name: w.name, op: w.op, items: w.items, input: hex(w.input) })),
	route: extra?.name,
};
await Bun.write(join(out, "workloads.json"), JSON.stringify(config));

const taskWasm = new Wasm(await WebAssembly.compile(taskShip.wasm));
const handoff = handoffList.map((w) => {
	const output = taskWasm.call(w.input);
	if (!(output instanceof Uint8Array)) throw new Error(`native Rust traps on ${hex(w.input)}`);
	return hex(output);
});
await Bun.write(join(out, "bundle.json"), JSON.stringify({ sizes, taskSizes, expected: list.map((w) => hex(expected(w.input))), handoff }));
