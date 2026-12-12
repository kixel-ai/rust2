// A browser subscriber: a moq-net client session over `side` that subscribes to one track,
// reads its frames, cancels a pending read, and closes. Bundled alone, it names the exports
// a subscriber needs without the publisher subscriber.ts runs it against.

import * as std from "@rust2/std";
import * as moq from "./web/index.ts";
import * as BroadcastConsumer from "./web/BroadcastConsumer.ts";
import * as Client from "./web/Client.ts";
import * as Driver from "./web/Driver.ts";
import * as Error_ from "./web/Error_.ts";
import * as GroupConsumer from "./web/GroupConsumer.ts";
import * as OriginConsumer from "./web/OriginConsumer.ts";
import * as OriginProducer from "./web/OriginProducer.ts";
import * as Session from "./web/Session.ts";
import * as Timestamp from "./web/Timestamp.ts";
import * as TrackConsumer from "./web/TrackConsumer.ts";
import * as TrackSubscriber from "./web/TrackSubscriber.ts";
import type { TransportMemorySession } from "./web/TransportMemorySession.ts";
import { drive, hex, ok, origin, some } from "./drive.ts";

/**
 * Subscribe to `path`'s `name` over `side`, reading `groups` groups, each once `write` was
 * asked for it, then one more after a cancelled receive. `first` gets the first frame's line.
 */
export async function subscribe(
	side: TransportMemorySession,
	path: string,
	name: string,
	groups: number,
	write: (group: number) => void,
	first: (line: string) => void,
): Promise<string[]> {
	const lines: string[] = [];
	const [subOrigin, originDriving] = origin();
	const client = Client.withSubscriber(Client.new$(), OriginProducer.clone(subOrigin));
	const [session, driver] = ok(await Client.connectSession(client, moq.clockNow(), side), "connectSession");
	client[Symbol.dispose]();
	const driving = drive(driver, Driver.poll);

	{
		using remote = OriginProducer.consume(subOrigin);
		using broadcast = ok(await OriginConsumer.request(remote, std.str(path), undefined), "request");
		using track = ok(BroadcastConsumer.track(broadcast, std.str(name)), "track");
		using subscriber = ok(await TrackConsumer.subscribe(track, undefined), "subscribe");

		for (let g = 0; g < groups; g++) {
			write(g);
			using group = some(ok(await TrackSubscriber.recvGroup(subscriber), "recvGroup"), "recvGroup");
			for (;;) {
				const read = ok(await GroupConsumer.readFrame(group), "readFrame");
				if (read === undefined) break;
				// A wire without frame timestamps delivers the group's unscaled key.
				const timestamp =
					Timestamp.scale(read.timestamp) === undefined
						? `key ${Timestamp.value(read.timestamp)}`
						: `${ok(Timestamp.asMillis(read.timestamp), "asMillis")} ms`;
				const line = `group ${g} frame ${timestamp} ${hex(read.payload)}`;
				if (lines.length === 0) first(line);
				lines.push(line);
			}
		}

		// A receive no group has come for yet pends; cancelling it rejects it, and the
		// subscriber still receives what comes after.
		const pending = TrackSubscriber.recvGroup(subscriber);
		pending.cancel();
		lines.push(`cancelled: ${await pending.then(() => "resolved", (e) => (e instanceof Error ? e.name : String(e)))}`);
		write(groups);
		using group = some(ok(await TrackSubscriber.recvGroup(subscriber), "recvGroup"), "recvGroup");
		lines.push(`after cancel: group at ${GroupConsumer.startGet(group)}`);
	}

	ok(await Session.close(session), "close");
	session[Symbol.dispose]();
	lines.push(`subscriber driver: ${Error_.toString(await driving)}`);
	subOrigin[Symbol.dispose]();
	lines.push(`subscriber origin: ${Error_.toString(await originDriving)}`);
	return lines;
}
