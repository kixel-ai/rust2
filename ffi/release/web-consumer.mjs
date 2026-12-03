import assert from "node:assert/strict";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium } from "playwright-core";

const [executablePath, check] = process.argv.slice(2);
const bundles = new Map([["vite", resolve("dist")], ["webpack", resolve("webpack")]]);
const contentTypes = new Map([
	[".css", "text/css"],
	[".html", "text/html; charset=utf-8"],
	[".js", "text/javascript"],
	[".wasm", "application/wasm"],
]);
const missing = new Set();
const server = createServer(async (request, response) => {
	try {
		const url = new URL(request.url, "http://localhost");
		const [, prefix, bundle, ...parts] = url.pathname.split("/");
		const root = bundles.get(bundle);
		if (prefix !== "sub" || !root || missing.has(url.pathname)) return response.writeHead(404).end();
		const file = resolve(root, decodeURIComponent(parts.join("/") || "index.html"));
		if (!file.startsWith(root + sep)) return response.writeHead(404).end();
		const bytes = await readFile(file);
		response.writeHead(200, {
			"cache-control": "no-store",
			"content-type": contentTypes.get(extname(file)) ?? "application/octet-stream",
		}).end(bytes);
	} catch (error) {
		if (error.code === "ENOENT" || error.code === "EISDIR" || error.code === "ENOTDIR") {
			response.writeHead(404).end();
		} else {
			console.error(error);
			response.writeHead(500).end();
		}
	}
});

/** Run one page and collect its transcript and Wasm responses. */
async function loadPage(browser, url) {
	const page = await browser.newPage();
	const logs = [];
	const errors = [];
	const wasm = [];
	page.on("console", (message) => {
		if (message.type() === "log") logs.push(`${message.text()}\n`);
		if (message.type() === "error") console.error(message.text());
	});
	page.on("pageerror", (error) => {
		errors.push(error);
		console.error(error);
	});
	page.on("response", (response) => {
		if (new URL(response.url()).pathname.endsWith(".wasm")) {
			wasm.push({ url: response.url(), status: response.status(), mime: response.headers()["content-type"] });
		}
	});
	try {
		assert.equal((await page.goto(url)).status(), 200, url);
		const result = await (await page.waitForFunction(() => globalThis.rust2ConsumerResult)).jsonValue();
		if (errors.length) throw new AggregateError(errors, url);
		return { ...result, wasm, transcript: logs.join("") };
	} finally {
		await page.close();
	}
}

await once(server.listen(0, "127.0.0.1"), "listening");
try {
	const browser = await chromium.launch({ executablePath });
	try {
		const transcripts = {};
		for (const [bundle, consumer] of [["vite", "Vite"], ["webpack", "webpack"]]) {
			const url = `http://127.0.0.1:${server.address().port}/sub/${bundle}/`;
			const loaded = await loadPage(browser, url);
			assert.equal(loaded.error, null, `${consumer} browser load failed: ${loaded.error}`);
			assert.equal(loaded.wasm.length, 1, `${consumer} must request its Wasm asset over HTTP`);
			const [asset] = loaded.wasm;
			assert.ok(asset.url.startsWith(url), `${consumer} resolved Wasm outside ${url}: ${asset.url}`);
			assert.equal(asset.status, 200, asset.url);
			assert.equal(asset.mime, "application/wasm", asset.url);

			if (check === "--check") {
				const result = await loadPage(browser, `${url}?check`);
				assert.equal(result.error, null, `${consumer} browser check failed: ${result.error}`);
				transcripts[consumer] = result.transcript;
			}

			// Withhold the exact asset a fresh page requests through the same default load.
			missing.add(new URL(asset.url).pathname);
			const failed = await loadPage(browser, url);
			assert.ok(failed.wasm.some((response) => response.url === asset.url && response.status === 404),
				`${consumer} did not receive a 404 for ${asset.url}`);
			assert.ok(failed.error?.includes(asset.url), `${consumer} must report missing ${asset.url}: ${failed.error}`);
		}
		console.log(JSON.stringify(transcripts));
	} finally {
		await browser.close();
	}
} finally {
	server.close();
}
