// Runs export.ts, or another script beside it, in one headless browser, Chromium, Firefox, or
// WebKit, as Node runs it: Bun bundles it and its binding for a page that serves the module's bytes through a `process` as
// export.ts reads Node's, then posts what it printed, which this prints. The page is
// cross-origin isolated, so its clock ticks in microseconds rather than a tenth of a
// millisecond.
//
// usage: bun browser.ts <chromium|firefox|webkit> <module.wasm> <out-dir> [script.ts]

import { mkdir, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { launch } from "./launch.ts";

const [browser, wasmPath, outArg, script = "export.ts"] = process.argv.slice(2);
if (!browser || !wasmPath || !outArg) throw new Error("usage: browser.ts <chromium|firefox|webkit> <module.wasm> <out-dir> [script.ts]");
const out = resolve(outArg);
await rm(out, { recursive: true, force: true });
await mkdir(out, { recursive: true });

const bundled = await Bun.build({ entrypoints: [join(import.meta.dir, script)], target: "browser", format: "esm" });
if (!bundled.success) throw new AggregateError(bundled.logs, `bundling ${script} failed`);
await Bun.write(join(out, "script.js"), bundled.outputs[0]!);

// What the script prints, or why it failed, goes back once it settles.
const page = `<!doctype html><script type="module">
const lines = [];
console.log = (...args) => lines.push(args.join(" "));
let error;
const bytes = new Uint8Array(await (await fetch("/moq.wasm")).arrayBuffer());
globalThis.process = {
	argv: ["browser", "script.js", "moq.wasm"],
	getBuiltinModule(id) {
		if (id === "node:fs") return { readFileSync: () => bytes };
		throw new Error(\`no \${id} in a browser\`);
	},
};
try {
	await import("/script.js");
} catch (e) {
	error = e instanceof Error ? \`\${e}\\n\${e.stack}\` : String(e);
}
await fetch("/result", { method: "POST", body: JSON.stringify({ lines, error }) });
</script>`;
await Bun.write(join(out, "index.html"), page);

// export.ts's two rounds take about a minute; a script that posts nothing for ten has hung.
const limitMs = 600_000;
const { promise, resolve: done, reject } = Promise.withResolvers<{ lines: string[]; error?: string }>();
const limit = setTimeout(() => reject(new Error(`${browser} posted nothing for ${limitMs / 1000} s`)), limitMs);
const isolated = { "Cross-Origin-Opener-Policy": "same-origin", "Cross-Origin-Embedder-Policy": "require-corp" };
const server = Bun.serve({
	hostname: "127.0.0.1",
	port: 0,
	async fetch(req) {
		const path = new URL(req.url).pathname;
		if (req.method === "POST") {
			done(await req.json());
			return new Response();
		}
		const file = Bun.file(path === "/moq.wasm" ? wasmPath : join(out, path === "/" ? "index.html" : path.slice(1)));
		if (!(await file.exists())) return new Response(null, { status: 404 });
		return new Response(file, { headers: isolated });
	},
});

const { proc, log } = await launch(browser, server.url.href, out);
proc.exited.then(async (code) => reject(new Error(`${browser} exited with ${code}:\n${await Bun.file(log).text()}`)));

try {
	const result = await promise;
	if (result.error !== undefined) throw new Error(`${script} failed in ${browser}: ${result.error}`);
	for (const line of result.lines) console.log(line);
} finally {
	clearTimeout(limit);
	proc.kill();
	await server.stop(true);
}
