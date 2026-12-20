// The same bundle runs in the page and in the audio rendering thread.
import * as dsp from "./web/index.ts";

declare class AudioWorkletProcessor {
	readonly port: MessagePort;
}
declare function registerProcessor(name: string, processor: typeof AudioWorkletProcessor): void;

const frames = 512;
if (typeof registerProcessor === "function") {
	class Gain extends AudioWorkletProcessor {
		frame = 0;

		constructor() {
			super();
			this.port.onmessage = async ({ data }) => {
				try {
					await dsp.load(data);
					this.port.postMessage("ready");
				} catch (error) {
					this.port.postMessage(String(error));
				}
			};
		}

		process(_inputs: Float32Array[][], outputs: Float32Array[][]): boolean {
			const block = outputs[0][0];
			for (let i = 0; i < block.length; i++) block[i] = this.frame++ / 256 - 1;
			block.set(dsp.attenuate(block));
			if (this.frame < frames) return true;
			dsp.unload();
			this.port.postMessage("unloaded");
			return false;
		}
	}
	registerProcessor("gain", Gain);
} else {
	const context = new OfflineAudioContext(1, frames, 48000);
	const module = await WebAssembly.compileStreaming(fetch("/module.wasm"));
	await context.audioWorklet.addModule(import.meta.url);
	const node = new AudioWorkletNode(context, "gain", { numberOfInputs: 0 });
	node.connect(context.destination);
	const { promise: failed, reject } = Promise.withResolvers<never>();
	node.onprocessorerror = (event) => reject(new Error("audio processor failed: " + (event as ErrorEvent).message));
	const message = (expected: string) => new Promise<void>((resolve, reject) => {
		node.port.onmessage = ({ data }) => data === expected ? resolve() : reject(new Error(String(data)));
	});
	node.port.postMessage(module);
	await Promise.race([message("ready"), failed]);
	const [rendered] = await Promise.race([Promise.all([context.startRendering(), message("unloaded")]), failed]);
	console.log(JSON.stringify(Array.from(rendered.getChannelData(0))));
}
