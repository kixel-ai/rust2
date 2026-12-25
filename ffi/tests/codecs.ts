// Browser WebCodecs the codecs fixture's web module drives through rust2-web-codecs. Rust
// encodes frames JavaScript and Rust made, each chunk crossing to a decoder as bytes in Rust's
// memory, and each frame it decodes reaches JavaScript as the decoder's own object, drawn here
// to check its pixels; audio makes the same trip. A config the browser refuses, a chunk it
// cannot take, a reset, and either half of a codec dropping each leave the codec as WebCodecs
// says, as an error rather than an abort. Every codec the module made is closed once Rust drops
// it, and every frame Rust took is closed once it drops it, or once the module unloads.
// It runs in a browser page from browser.ts, or on Node, with RUST2_WASM naming the module and
// the engine as its argument: chromium, firefox, webkit, or node, which has no WebCodecs, so
// each codec fails as Rust's error. It prints `ok`.

import * as codecs from "./web/index.ts";
import * as Audio from "./web/Audio.ts";
import * as Held from "./web/Held.ts";
import * as Video from "./web/Video.ts";
import * as std from "@rust2/std";

// Node's globals, which the binding's types leave out; browser.ts stands one in.
declare const process: {
	readonly argv: readonly string[];
	readonly env: Record<string, string | undefined>;
	exit(code: number): never;
	readonly stderr: { write(text: string): boolean };
	readonly stdout: { write(text: string): boolean };
	getBuiltinModule(id: "node:fs"): { readFileSync(path: string): Uint8Array<ArrayBuffer> };
};

function check(ok: boolean, what: string): void {
	if (!ok) {
		process.stderr.write(`failed: ${what}\n`);
		process.exit(1);
	}
}

/** `result`'s value, failing with `what` and its error otherwise. */
function ok<T>(result: std.Result<T, std.Str>, what: string): T {
	if (!result.ok) {
		check(false, `${what}: ${String(result.error)}`);
		throw new Error("unreachable");
	}
	return result.value;
}

/** That `result` failed with an error of `name`. */
function failed(result: std.Result<unknown, std.Str>, name: string, what: string): void {
	check(!result.ok && String(result.error).startsWith(`${name}: `), `${what}: ${result.ok ? "ok" : String(result.error)}`);
}

const engine = process.argv[2];
check(engine === "chromium" || engine === "firefox" || engine === "webkit" || engine === "node", `no engine ${engine}`);
const fs = process.getBuiltinModule("node:fs");
const wasm = (): Uint8Array<ArrayBuffer> => fs.readFileSync(process.env.RUST2_WASM!);
await codecs.load(wasm());

const s = std.str;

if (engine === "node") {
	// No runtime but a browser has WebCodecs: each codec, frame, and support check is Rust's
	// error, the module serving the next call.
	failed(await codecs.videoDecodes(s("vp8")), "TypeError", "a VideoDecoder's support on Node");
	failed(await codecs.audioEncodes(s("opus")), "TypeError", "an AudioEncoder's support on Node");
	failed(Video.new(s("vp8"), 64, 64, false), "TypeError", "a VideoEncoder on Node");
	failed(Audio.new(s("opus"), 48_000, 2), "TypeError", "an AudioEncoder on Node");
	failed(codecs.frame(new Uint8Array(16), 2, 2, 0), "ReferenceError", "a VideoFrame on Node");
	check(String(codecs.malformed()) === "new TypeError", `a decoder on Node: ${codecs.malformed()}`);
	codecs.unload();
	await codecs.load(wasm());
	failed(await codecs.videoEncodes(s("vp8")), "TypeError", "the module loaded again");
	process.stdout.write("ok\n");
	process.exit(0);
}

// Each codec the module makes, as host.ts looks its class up on `globalThis` as it makes one,
// and each frame and audio closed, by whoever closed it.
const made: { readonly name: string; readonly codec: { readonly state: string } }[] = [];
for (const name of ["VideoDecoder", "VideoEncoder", "AudioDecoder", "AudioEncoder"] as const) {
	const base = globalThis[name] as unknown as new (init: object) => { readonly state: string };
	const tracked = class extends base {
		constructor(init: object) {
			super(init);
			made.push({ name, codec: this });
		}
	};
	Object.defineProperty(globalThis, name, { value: tracked, configurable: true, writable: true });
}
const closed = new WeakSet<object>();
/** What each frame or audio's `close()` throws once it closed, if anything. */
const fails = new WeakMap<object, Error>();
for (const media of [VideoFrame, AudioData]) {
	const close = media.prototype.close;
	media.prototype.close = function (this: VideoFrame | AudioData): void {
		closed.add(this);
		close.call(this);
		const error = fails.get(this);
		if (error) throw error;
	};
}

/** That every codec made since `from` was closed. */
function allClosed(from: number, what: string): void {
	const open = made.slice(from).filter(({ codec }) => codec.state !== "closed");
	check(open.length === 0, `${what} left ${open.map(({ name, codec }) => `${name} ${codec.state}`).join(", ")} open`);
}

// WPE WebKit uses the VP8 and Opus GStreamer plugins wired by webkit-headless. Beside VP9's
// encoder, other codecs remain unavailable in this pinned Linux lane. This matrix describes WPE
// coverage, not Safari.
const runs = engine !== "webkit";
const webkitVp8 = engine === "webkit";
const video = { h264: "avc1.42001f", vp8: "vp8", vp9: "vp09.00.10.08", av1: "av01.0.04M.08" };
const unrun = "hvc1.1.6.L93.B0";

// Support: what the browser runs, what it does not, and a config it refuses as malformed.
for (const codec of Object.values(video)) {
	const expected = runs || (webkitVp8 && codec === video.vp8);
	check(ok(await codecs.videoDecodes(s(codec)), `${codec}'s decode support`) === expected, `${engine} decodes ${codec}: ${expected}`);
	// The plugin with VP8's encoder has VP9's too, but WebKit decodes VP9 only with a parser from
	// gst-plugins-bad.
	const encodes = expected || (webkitVp8 && codec === video.vp9);
	check(ok(await codecs.videoEncodes(s(codec)), `${codec}'s encode support`) === encodes, `${engine} encodes ${codec}: ${encodes}`);
}
check(!ok(await codecs.videoDecodes(s(unrun)), "HEVC's decode support"), `${engine} decodes HEVC`);
check(ok(await codecs.audioDecodes(s("opus")), "Opus's decode support") === (runs || webkitVp8), `${engine} decodes Opus`);
check(ok(await codecs.audioEncodes(s("opus")), "Opus's encode support") === (runs || webkitVp8), `${engine} encodes Opus`);
check(ok(await codecs.audioDecodes(s("mp4a.40.2")), "AAC's decode support") === runs, `${engine} decodes AAC`);
check(!ok(await codecs.audioEncodes(s("mp4a.40.2")), "AAC's encode support"), `${engine} encodes AAC`);
failed(await codecs.videoDecodes(s("")), "TypeError", "an empty codec string's support");

// A frame Rust makes of RGBA crosses to JavaScript as itself, and its copy back into Rust's
// memory, which closes it as Rust drops it, is the same pixels.
const rgba = new Uint8Array(4 * 2 * 4).map((_, i) => (i * 37) & 255);
for (let i = 3; i < rgba.length; i += 4) rgba[i] = 255;
const made1 = ok(codecs.frame(rgba, 4, 2, 7), "a frame Rust made");
check(made1 instanceof VideoFrame && made1.format === "RGBA" && made1.codedWidth === 4 && made1.timestamp === 7, "the frame Rust made");
const info = ok(codecs.frameInfo(made1), "a lent frame's info");
check(
	String(info.format) === "RGBA" && info.codedWidth === 4 && info.codedHeight === 2 && info.displayWidth === 4 && info.timestamp === 7 && info.duration === undefined,
	`the lent frame's info: ${JSON.stringify(info, (_, v) => (typeof v === "object" && v !== null && !Array.isArray(v) ? v : String(v)))}`,
);
check(!closed.has(made1), "Rust closed a frame JavaScript lent it");
const copied = ok(await codecs.pixels(made1), "a frame's pixels");
check(copied.length === rgba.length && copied.slice().every((b, i) => b === rgba[i]), "the frame's copy is other pixels");
check(closed.has(made1), "Rust's drop of the frame did not close it");
failed(codecs.frame(new Uint8Array(3), 4, 2, 0), "TypeError", "a frame of too few bytes");

/** A `width` by `height` canvas of `[r, g, b]`. */
function canvas(color: readonly number[], width = 64, height = 64): OffscreenCanvas {
	const canvas = new OffscreenCanvas(width, height);
	const context = canvas.getContext("2d")!;
	context.fillStyle = `rgb(${color.join(" ")})`;
	context.fillRect(0, 0, width, height);
	return canvas;
}

/** The RGBA of a 64 by 64 solid `color`. */
function solid(color: readonly number[]): Uint8Array {
	const pixels = new Uint8Array(64 * 64 * 4);
	for (let i = 0; i < pixels.length; i += 4) pixels.set([...color, 255], i);
	return pixels;
}

/** The color at the middle of `frame`, drawn as a canvas draws it. */
function middle(frame: VideoFrame): number[] {
	const canvas = new OffscreenCanvas(frame.displayWidth, frame.displayHeight);
	const context = canvas.getContext("2d")!;
	context.drawImage(frame, 0, 0);
	return [...context.getImageData(frame.displayWidth >> 1, frame.displayHeight >> 1, 1, 1).data.slice(0, 3)];
}

const colors = [
	[200, 40, 40],
	[40, 200, 40],
	[40, 40, 200],
];
const near = (a: readonly number[], b: readonly number[]): boolean => a.every((v, i) => Math.abs(v - b[i]!) <= 40);

if (runs || webkitVp8) {
	// Each codec's round trip: the first frame JavaScript's, the rest Rust's, each chunk into
	// Rust's memory and out again, and each frame back the same color at its own time.
	const roundTrips = webkitVp8
		? ([['vp8', video.vp8, false]] as const)
		: ([
			["h264", video.h264, false],
			["h264 annexb", video.h264, true],
			["vp8", video.vp8, false],
			["vp9", video.vp9, false],
			["av1", video.av1, false],
		] as const);
	for (const [name, codec, annexb] of roundTrips) {
		const from = made.length;
		const trip = ok(Video.new(s(codec), 64, 64, annexb), `${name}'s encoder`);
		const first = new VideoFrame(canvas(colors[0]!), { timestamp: 0 });
		ok(Video.encode(trip, first, true), `${name}'s first encode`);
		check(closed.has(first), `${name}: Rust's drop of the frame it encoded left it open`);
		check(ok(Video.queueSize(trip), `${name}'s queue`) >= 0, `${name}'s queue size`);
		ok(Video.encodeRgba(trip, solid(colors[1]!), 33_333, false), `${name}'s second encode`);
		ok(Video.encodeRgba(trip, solid(colors[2]!), 66_666, false), `${name}'s third encode`);
		check(ok(await Video.finish(trip), `${name}'s encode`) === 3, `${name} made other than 3 chunks`);
		const kinds = Video.kinds(trip).map(String);
		check(kinds[0] === "key", `${name}'s first chunk is ${kinds[0]}`);
		const description = Video.description(trip);
		if (name === "h264") check(description !== undefined && description.at(0) === 1, `${name}'s config has no avcC`);
		if (name === "h264 annexb") check(description === undefined, `${name}'s config has a description`);
		description?.[Symbol.dispose]();
		ok(await Video.decode(trip), `${name}'s decode`);
		for (const [i, color] of colors.entries()) {
			check(ok(await Video.pull(trip), `${name}'s frame ${i}`), `${name} decoded ${i} frames`);
			const frame = Video.frame(trip);
			check(frame instanceof VideoFrame && frame.format !== null, `${name}'s frame ${i} is no open VideoFrame`);
			check(frame.timestamp === [0, 33_333, 66_666][i] && frame.displayWidth === 64 && frame.displayHeight === 64, `${name}'s frame ${i}: ${frame.timestamp} ${frame.displayWidth}x${frame.displayHeight}`);
			const drawn = middle(frame);
			check(near(drawn, color), `${name}'s frame ${i} is ${drawn}, not ${color}`);
			frame.close();
		}
		check(!ok(await Video.pull(trip), `${name}'s end`), `${name} decoded a fourth frame`);
		trip[Symbol.dispose]();
		check(made.length - from === 2, `${name} made ${made.length - from} codecs`);
		allClosed(from, `${name}'s drop`);
	}

	// An encoder's queue shrinks as it works, which its dequeue waits for.
	{
		const from = made.length;
		const paced = ok(Video.new(s(video.vp8), 64, 64, false), "the paced encoder");
		ok(Video.encodeRgba(paced, solid(colors[0]!), 0, true), "the paced encode");
		ok(await Video.dequeue(paced), "the dequeue");
		check(ok(await Video.finish(paced), "the paced encode") === 1, "the paced encoder made other than 1 chunk");
		paced[Symbol.dispose]();
		allClosed(from, "the paced encoder's drop");
	}

	// Opus: Rust's sine and JavaScript's crossing as AudioData, each chunk through Rust's memory.
	{
		const from = made.length;
		const trip = ok(Audio.new(s("opus"), 48_000, 2), "Opus's encoder");
		for (let i = 0; i < 10; i++) ok(Audio.encodeSine(trip, i * 960, 960, 440, 0.5), `Opus's encode ${i}`);
		const samples = new Float32Array(960 * 2);
		for (let i = 0; i < 960; i++) samples[i] = samples[960 + i] = 0.5 * Math.sin((2 * Math.PI * 440 * (9600 + i)) / 48_000);
		const given = new AudioData({ format: "f32-planar", sampleRate: 48_000, numberOfFrames: 960, numberOfChannels: 2, timestamp: 200_000, data: samples });
		ok(Audio.encode(trip, given), "Opus's encode of JavaScript's audio");
		check(closed.has(given), "Rust's drop of the audio it encoded left it open");
		const chunks = ok(await Audio.finish(trip), "Opus's encode");
		check(chunks >= 11, `Opus made ${chunks} chunks`);
		ok(await Audio.decode(trip), "Opus's decode");
		check(ok(await Audio.pull(trip), "Opus's first audio"), "Opus decoded nothing");
		const data = Audio.data(trip);
		check(data instanceof AudioData && data.numberOfChannels === 2 && data.sampleRate === 48_000, "Opus's first audio is no stereo AudioData");
		data.close();
		const decoded = ok(await Audio.drain(trip), "Opus's samples");
		check(decoded.channels === 2 && decoded.sampleRate === 48_000, `Opus decoded ${decoded.channels} channels at ${decoded.sampleRate}`);
		check(decoded.frames >= 8 * 960, `Opus decoded ${decoded.frames} samples`);
		// A sine of amplitude 0.5 is 0.354 RMS.
		const rms = std.f64Number(decoded.rms);
		check(rms > 0.25 && rms < 0.45, `Opus's samples are ${rms} RMS`);
		trip[Symbol.dispose]();
		allClosed(from, "Opus's drop");
	}
}

// What WebCodecs says of a codec it does not know, a malformed config, a chunk it refuses, one
// it fails to decode, a reset, and either half of a codec dropping: an error of its name each,
// never an abort. Each is the same in every engine: Chromium closes a decoder of a codec it
// knows but cannot run, such as HEVC, as an OperationError, but one it does not know as the
// others do.
const transcripts: [string, string, string][] = [
	["unsupported", String(await codecs.unsupported(s("unknown-codec"))), "configure ok, output NotSupportedError, Closed, decode InvalidStateError, flush InvalidStateError"],
	["malformed", String(codecs.malformed()), "configure TypeError, Unconfigured"],
];

if (runs || webkitVp8) {
	transcripts.push(
		["delta first", String(codecs.deltaFirst(s(video.vp8))), "decode DataError, Configured"],
		["undecodable", String(await codecs.undecodable(s(video.vp8))), "decode ok, output EncodingError, Closed"],
		["reset", String(await codecs.reset(s(video.vp8))), "reset ok, flush AbortError, Unconfigured, configure ok, Configured"],
		["detached", String(codecs.detached(s(video.vp8))), "Closed, decode InvalidStateError"],
		["ended", String(await codecs.ended(s(video.vp8))), "end"],
	);
}
for (const [what, said, expected] of transcripts) check(said === expected, `${what}: ${said}`);
allClosed(0, "the transcripts");

// Unloading the module closes each codec, frame, and audio Rust still held, each whatever a
// close before it threw, which `unload()` throws as an `AggregateError` once the module is
// gone, and fails the call still waiting on one, while a frame Rust handed back, the waiting
// call borrows, or Rust holds only a handle of, as of one it was lent, stays JavaScript's.
const from = made.length;
const held = Held.new();
const failing = new VideoFrame(canvas([7, 8, 9], 8, 8), { timestamp: 0 });
const failure = new Error("the frame failed to close");
fails.set(failing, failure);
check(Held.keep(held, failing) === 1, "the held frames");
const keptFrame = new VideoFrame(canvas([1, 2, 3], 8, 8), { timestamp: 0 });
check(Held.keep(held, keptFrame) === 2, "the held frames");
const lent = new VideoFrame(canvas([3, 2, 1], 8, 8), { timestamp: 0 });
Held.keepHandle(held, lent);
const keptAudio = new AudioData({ format: "f32", sampleRate: 48_000, numberOfFrames: 4, numberOfChannels: 1, timestamp: 0, data: new Float32Array(4) });
check(Held.keepAudio(held, keptAudio) === 1, "the held audio");
const returned = ok(codecs.frame(rgba, 4, 2, 0), "a frame Rust returned");
const borrowed = new VideoFrame(canvas([4, 5, 6], 8, 8), { timestamp: 0 });
// A decoder left waiting on a frame it is never fed, where the engine runs one.
let settled: unknown = "unwaited";

if (runs || webkitVp8) {
	ok(Held.open(held, s(video.vp8), s("opus")), "the held codecs");
	settled = "pending";
	Held.wait(held, borrowed).then(
		(value) => (settled = value),
		(error: unknown) => (settled = error),
	);
	await new Promise((resolve) => setTimeout(resolve, 0));
	check(settled === "pending", `the held decoder's wait settled: ${JSON.stringify(settled)}`);
}
check(!closed.has(failing) && !closed.has(keptFrame) && !closed.has(keptAudio), "Rust closed what it holds");
let unloadError: unknown;
try {
	codecs.unload();
} catch (e) {
	unloadError = e;
}
check(
	unloadError instanceof AggregateError && unloadError.errors.length === 1 && unloadError.errors[0] === failure,
	`the unload threw ${String(unloadError)}`,
);
await new Promise((resolve) => setTimeout(resolve, 0));
if (runs || webkitVp8) check(settled instanceof Error, `the wait outlived the unload: ${String(settled)}`);
check(closed.has(failing) && closed.has(keptFrame) && closed.has(keptAudio), "the unload left what Rust held open");
check(!closed.has(returned) && returned.format === "RGBA", "the unload closed a frame Rust handed back");
check(!closed.has(borrowed) && borrowed.format !== null, "the unload closed a frame a pending call borrowed");
check(!closed.has(lent) && lent.format !== null, "the unload closed a frame Rust held only a handle of");
returned.close();
borrowed.close();
lent.close();
if (runs) check(made.length - from === 2, `the held codecs: ${made.length - from}`);
allClosed(0, "the unload");
await codecs.load(wasm());
check(ok(await codecs.audioDecodes(s("opus")), "the module loaded again") === (runs || webkitVp8), "the module loaded again");

process.stdout.write("ok\n");
