// A codec caller: a browser publisher's audio path. moq-mux reads an OpusHead into hang's
// catalog config and imports raw Opus packets onto a track it reserves in the broadcast's
// catalog; a subscriber on the track reads them back as the wire carries them, a pending
// receive is cancelled, and the import finishes and is disposed.

import * as std from "@rust2/std";
import * as moq from "./web/index.ts";
import * as BroadcastInfo from "./web/BroadcastInfo.ts";
import * as BroadcastProducer from "./web/BroadcastProducer.ts";
import * as GroupConsumer from "./web/GroupConsumer.ts";
import * as HangCatalogExtra from "./web/HangCatalog_Extra.ts";
import * as MuxCatalogConfig from "./web/MuxCatalogConfig.ts";
import * as MuxCatalogProducerExtra from "./web/MuxCatalogProducerExtra.ts";
import * as MuxCatalogReservedExtra from "./web/MuxCatalogReservedExtra.ts";
import * as MuxCodecOpusImport from "./web/MuxCodecOpusImport.ts";
import * as MuxError from "./web/MuxError.ts";
import * as Timestamp from "./web/Timestamp.ts";
import * as TrackProducer from "./web/TrackProducer.ts";
import * as TrackSubscriber from "./web/TrackSubscriber.ts";
import { hex, ok, some } from "./drive.ts";

const GROUPS = 3;
const PACKETS = 5;

const ascii = (s: string): Uint8Array => Uint8Array.from(s, (c) => c.charCodeAt(0));

/** Packet `p` of group `g`: a TOC byte, then bytes that differ by both. */
const packet = (g: number, p: number): Uint8Array =>
	Uint8Array.from({ length: 20 + g * 5 + p }, (_, i) => (i === 0 ? 0xfc : (g * 17 + p * 3 + i) & 0xff));

/** What the importer published and the subscriber read, line by line; `first` gets the first frame's. */
export async function run(wasm: Uint8Array, first: (line: string) => void): Promise<string[]> {
	await moq.load(wasm);
	return codec(first);
}

/** `run` on the module loaded already, as cold.ts times it apart from the load. */
export async function codec(first: (line: string) => void): Promise<string[]> {
	const lines: string[] = [];
	let frames = 0;

	// A stereo head at 44.1 kHz in, which hang lists at the decoder's 48 kHz.
	const head = Uint8Array.of(...ascii("OpusHead"), 1, 2, 0x38, 0x01, 0x44, 0xac, 0, 0, 0, 0, 0);
	using config = ok(moq.muxCodecOpusConfig(head), "muxCodecOpusConfig");
	{
		const bad = moq.muxCodecOpusConfig(head.subarray(0, 8));
		if (bad.ok) throw new Error("a truncated head parsed");
		lines.push(`truncated head: ${MuxError.toString(bad.error)}`);
		bad.error[Symbol.dispose]();
	}

	using broadcast = BroadcastInfo.produce(BroadcastInfo.new$());
	const extra = MuxCatalogConfig.withCatalogExtra(MuxCatalogConfig.default$(), HangCatalogExtra.default$());
	using catalog = ok(MuxCatalogProducerExtra.new$(broadcast, extra), "MuxCatalogProducerExtra.new");
	const reserved = MuxCatalogProducerExtra.reserve(catalog);
	const track = some(BroadcastProducer.createTrack(broadcast, std.str("audio"), MuxCatalogReservedExtra.trackInfo(reserved, 1)), "createTrack");
	using subscriber = TrackProducer.subscribe(track, undefined);
	// The importer takes the track.
	const importer = ok(MuxCodecOpusImport.newExtra(track, reserved, config), "MuxCodecOpusImport.new");
	reserved[Symbol.dispose]();

	ok(
		MuxCatalogProducerExtra.mutate(catalog, (lent) => {
			// Less its wall clock's anchor, which differs run to run.
			const { sync: _, ...rest } = JSON.parse(String(ok(HangCatalogExtra.toJson(lent), "toJson")));
			lines.push(`catalog: ${JSON.stringify(rest)}`);
		}, MuxCatalogProducerExtra.nextTimestamp(catalog)),
		"mutate",
	);

	for (let g = 0; g < GROUPS; g++) {
		for (let p = 0; p < PACKETS; p++) {
			const at = ok(Timestamp.fromMicros((g * PACKETS + p) * 20_000), "fromMicros");
			ok(MuxCodecOpusImport.decode(importer, packet(g, p), at), "decode");
		}
		ok(MuxCodecOpusImport.cut(importer, undefined), "cut");
		using group = some(ok(await TrackSubscriber.recvGroup(subscriber), "recvGroup"), "recvGroup");
		for (;;) {
			const read = ok(await GroupConsumer.readFrame(group), "readFrame");
			if (read === undefined) break;
			const us = ok(Timestamp.asMicros(read.timestamp), "asMicros");
			const line = `group ${g} frame ${us} us ${hex(read.payload)}`;
			if (frames++ === 0) first(line);
			lines.push(line);
		}
	}

	// A receive no group has come for yet pends; cancelling it rejects it.
	const pending = TrackSubscriber.recvGroup(subscriber);
	pending.cancel();
	lines.push(`cancelled: ${await pending.then(() => "resolved", (e) => (e instanceof Error ? e.name : String(e)))}`);

	ok(MuxCodecOpusImport.finish(importer), "finish")[Symbol.dispose]();
	importer[Symbol.dispose]();
	lines.push(`finished: ${ok(await TrackSubscriber.recvGroup(subscriber), "recvGroup") === undefined ? "no more groups" : "a group"}`);
	return lines;
}
