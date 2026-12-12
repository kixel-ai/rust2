// The browser subscriber's run: subscribe.ts against a publisher in the same module, a server
// over the other side of an in-memory session pair, since the binding has no WebTransport
// session yet. size.ts roots the module at this bundle's exports, which it can run, and
// reports subscribe.ts's alone beside them.

import * as std from "@rust2/std";
import * as moq from "./web/index.ts";
import * as BroadcastProducer from "./web/BroadcastProducer.ts";
import * as Driver from "./web/Driver.ts";
import * as Error_ from "./web/Error_.ts";
import * as FrameFrame from "./web/FrameFrame.ts";
import * as GroupProducer from "./web/GroupProducer.ts";
import * as OriginProducer from "./web/OriginProducer.ts";
import * as OriginRoute from "./web/OriginRoute.ts";
import * as OriginRouteOptions from "./web/OriginRouteOptions.ts";
import * as Server from "./web/Server.ts";
import * as Session from "./web/Session.ts";
import * as Timescale from "./web/Timescale.ts";
import * as Timestamp from "./web/Timestamp.ts";
import * as TrackInfo from "./web/TrackInfo.ts";
import * as TrackProducer from "./web/TrackProducer.ts";
import * as TransportMemoryConfig from "./web/TransportMemoryConfig.ts";
import { drive, ok, origin, some } from "./drive.ts";
import { subscribe } from "./subscribe.ts";

const GROUPS = 3;
const FRAMES = 4;

/** Frame `f` of group `g`: lengths and bytes that differ by both. */
const payload = (g: number, f: number): Uint8Array => Uint8Array.from({ length: 16 + g * 7 + f }, (_, i) => (g * 31 + f * 7 + i) & 0xff);

/** What the subscriber read, then what the publisher saw of its close, line by line. */
export async function run(wasm: Uint8Array, first: (line: string) => void): Promise<string[]> {
	await moq.load(wasm);
	const [pubOrigin, originDriving] = origin();
	const route = ok(OriginProducer.route(pubOrigin, std.str("bench"), OriginRouteOptions.default$()), "route");
	const broadcast = OriginRoute.broadcast(route);
	const info = TrackInfo.withTimescale(TrackInfo.default$(), Timescale.MILLI());
	const track = some(BroadcastProducer.createTrack(broadcast, std.str("video"), info), "createTrack");
	const write = (g: number): void => {
		const firstTimestamp = ok(Timestamp.fromMillis(g * 1000), "fromMillis");
		using group = ok(TrackProducer.appendGroup(track, FrameFrame.new$(firstTimestamp, payload(g, 0))), "appendGroup");
		for (let f = 1; f < FRAMES; f++) {
			const at = ok(Timestamp.fromMillis(g * 1000 + f * 10), "fromMillis");
			ok(GroupProducer.writeFrame(group, FrameFrame.new$(at, payload(g, f))), "writeFrame");
		}
		ok(GroupProducer.finish(group), "finish")[Symbol.dispose]();
	};

	const [clientSide, serverSide] = moq.transportMemoryPair(TransportMemoryConfig.default$());
	// No accept deadline: one arms a kio timer, which needs a Tokio runtime the module lacks.
	const server = Server.withTimeout(Server.withPublisherConsumer(Server.new$(), OriginProducer.consume(pubOrigin)), undefined);
	const accepting = Server.acceptSession(server, moq.clockNow(), serverSide);
	const reading = subscribe(clientSide, "bench", "video", GROUPS, write, first);
	const [session, driver] = ok(await accepting, "acceptSession");
	server[Symbol.dispose]();
	const driving = drive(driver, Driver.poll);
	const lines = await reading;

	using reason = await Session.closed(session);
	lines.push(`publisher saw: ${Error_.toString(reason)}`);
	session[Symbol.dispose]();
	lines.push(`publisher driver: ${Error_.toString(await driving)}`);
	track[Symbol.dispose]();
	broadcast[Symbol.dispose]();
	route[Symbol.dispose]();
	pubOrigin[Symbol.dispose]();
	lines.push(`publisher origin: ${Error_.toString(await originDriving)}`);
	return lines;
}
