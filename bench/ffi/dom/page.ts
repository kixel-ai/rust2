declare const config: { url: string; hash: number[]; packet: number[]; route: string; replayOnly: boolean };

async function run() {
	const packet = Uint8Array.from(config.packet);
	const payload = packet.subarray(2);
	const check = (data: Uint8Array) => {
		if (data.length !== payload.length || data.some((b, i) => b !== payload[i])) throw Error("wrong frame");
	};
	const start = performance.now();
	const url = `./${config.route}.js`;
	const { begin } = await import(url);
	const push: (data: Promise<Uint8Array>) => Promise<Uint8Array> = begin();
	const first = await push(Promise.resolve(packet));
	const cold = performance.now() - start;
	check(first);

	if (config.replayOnly) {
		// Split the length and payload. Batch past the browser clock's precision.
		const parts = [packet.subarray(0, 1), packet.subarray(1, 1200), packet.subarray(1200)];
		const count = 10000;
		const then = performance.now();
		for (let i = 0; i < count; i++) {
			for (const [j, part] of parts.entries()) {
				const data = await push(Promise.resolve(part));
				if (j === 2) {
					const index = i % payload.length;
					if (data.length !== payload.length || data[index] !== payload[index]) throw Error("bad replay");
				} else if (data.length) throw Error("early frame");
			}
		}
		const replayUs = ((performance.now() - then) * 1000) / count;
		return { cold, replayUs, frames: count, errors: 0 };
	}

	const transport = new WebTransport(config.url, {
		serverCertificateHashes: [{ algorithm: "sha-256", value: Uint8Array.from(config.hash) }],
	});
	await transport.ready;
	const stream = await transport.createBidirectionalStream();
	const writer = stream.writable.getWriter();
	const reader = stream.readable.getReader();
	const canvas = document.createElement("canvas");
	canvas.width = 320;
	canvas.height = 180;
	const ctx = canvas.getContext("2d", { willReadFrequently: true })!;
	let output: PromiseWithResolvers<VideoFrame>;
	const decoder = new VideoDecoder({
		output: (frame) => output.resolve(frame),
		error: (error) => output.reject(error),
	});
	decoder.configure({ codec: "vp8", optimizeForLatency: true });
	const credit = Uint8Array.of(120);
	let reads = 0;
	async function frame(timestamp: number) {
		const at = performance.now();
		await writer.write(credit);
		let size = 0;
		let data: Uint8Array;
		do {
			const fragment = reader.read().then(({ value, done }) => {
				if (done) throw Error("early EOF");
				reads++;
				size += value.length;
				return value;
			});
			data = await push(fragment);
			if ((size === packet.length) !== (data.length !== 0) || size > packet.length) throw Error("framing");
		} while (!data.length);
		output = Promise.withResolvers();
		decoder.decode(new EncodedVideoChunk({ type: "key", timestamp, data }));
		const video = await output.promise;
		if (video.timestamp !== timestamp || video.displayWidth !== 320 || video.displayHeight !== 180) throw Error("decode");
		ctx.drawImage(video, 0, 0);
		video.close();
		const pixel = ctx.getImageData(10, 10, 1, 1).data;
		const latency = performance.now() - at;
		if (!pixel[3] || !(pixel[0] || pixel[1] || pixel[2])) throw Error("empty canvas");
		check(data);
		return latency;
	}
	for (let i = 0; i < 20; i++) await frame(i);
	reads = 0;
	const frames = 300;
	await fetch("/start");
	const times = [];
	for (let i = 0; i < frames; i++) times.push(await frame((i + 20) * 33333));
	const cpuMs = (await (await fetch("/cpu")).json()) / frames;
	times.sort((a, b) => a - b);
	decoder.close();
	transport.close();

	return { cold, p50: times[frames / 2], p95: times[frames * 0.95], cpuMs, reads, frames, errors: 0 };
}

run().catch((e) => ({ error: String(e), stack: e.stack })).then((row) =>
	fetch("/done", { method: "POST", body: JSON.stringify(row) }),
);
