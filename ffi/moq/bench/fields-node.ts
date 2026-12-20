/** Pass a whole frame through the native binding's normal input and output paths. */
function recordFields(warm: boolean): Map<string, Span> {
	const out = new Map<string, Span>();
	const at = next();
	for (const dispose of warm ? [true] : [true, false]) {
		for (const size of payloads) {
			const source = FrameFrame.new$(at, new Uint8Array(size));
			const policy = (size <= 64 ? "copy" : "lend") + (dispose ? "" : "-gc");
			const name = `field-${policy}[${size}]`;
			const calls = Math.min(100000, Math.max(1000, Math.floor((64 << 20) / size)));
			using probe = api.benchReadBack(source).payload;
			if (std.bytesIsLent(probe) !== (size > 64)) throw new Error(`${name}: unexpected field policy`);
			const start = begin();
			for (let i = 0; i < calls; i++) {
				const payload = api.benchReadBack(source).payload;
				sink += payload.at(0)!;
				if (dispose) payload[Symbol.dispose]();
			}
			out.set(`field-${policy}:${size}`, end(start, name, calls));
			source.payload[Symbol.dispose]();
		}
	}
	return out;
}
