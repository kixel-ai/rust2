// Terminate the worker inside a queued, fire-and-forget close. A synchronous
// callback has already returned, so no Rust caller needs a result from JS.
import { once } from "node:events";
import { Worker, isMainThread, parentPort } from "node:worker_threads";
import { str } from "@rust2/std";
import * as api from "./node/index.js";

if (isMainThread) {
	const worker = new Worker(new URL(import.meta.url));
	await once(worker, "message");
	if (await worker.terminate() !== 1) throw new Error("worker was not terminated");
} else {
	parentPort.ref();
	api.logReleased({
		log: () => true,
		close() {
			parentPort.postMessage("closing");
			Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0);
		},
	}, str("queued"));
	api.releaseLogs();
}
