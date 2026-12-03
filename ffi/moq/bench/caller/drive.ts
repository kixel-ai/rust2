// What the callers share: polling a driver from the event loop, as moq.ts does, an origin,
// and unwrapping results.

import * as moq from "./web/index.ts";
import * as ClockInstant from "./web/ClockInstant.ts";
import type * as Error_ from "./web/Error_.ts";
import * as OriginConfig from "./web/OriginConfig.ts";
import * as OriginDriver from "./web/OriginDriver.ts";
import * as OriginProducer from "./web/OriginProducer.ts";
import * as Waiter from "./web/Waiter.ts";
import type * as rt from "./web/rt.ts";

/** The value of `r`, which must be `Ok`. */
export function ok<T, E>(r: rt.Result<T, E>, what: string): T {
	if (!r.ok) throw new Error(`${what} failed`);
	return r.value;
}

/** `v`, which must be some. */
export function some<T>(v: T | undefined, what: string): T {
	if (v === undefined) throw new Error(`${what} returned none`);
	return v;
}

/** `bytes` as lowercase hex. */
export const hex = (bytes: Uint8Array): string => Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");

/** A driver: an origin's or a session's, which poll alike. */
export type Driver = Disposable;
type Poll<D> = (driver: D, now: ClockInstant.ClockInstant, waiter: Waiter.Waiter) => rt.Result<ClockInstant.ClockInstant | undefined, Error_.Error_>;

/**
 * Poll `driver` on each wake, posted rather than run inside a call into Rust, and at the
 * deadline each poll returns. It resolves once the driver finishes, with its error, having
 * freed it and its waiter.
 */
export function drive<D extends Driver>(driver: D, poll: Poll<D>): Promise<Error_.Error_> {
	return new Promise((resolve) => {
		let deadline: ReturnType<typeof setTimeout> | undefined;
		let scheduled = false;
		let finished = false;
		const step = (): void => {
			scheduled = false;
			if (deadline !== undefined) clearTimeout(deadline);
			deadline = undefined;
			if (finished) return;
			const next = poll(driver, moq.clockNow(), waiter);
			if (!next.ok) {
				finished = true;
				waiter[Symbol.dispose]();
				driver[Symbol.dispose]();
				resolve(next.error);
				return;
			}
			if (next.value !== undefined) {
				const left = ClockInstant.saturatingDurationSince(next.value, moq.clockNow());
				const ms = typeof left.secs === "number" ? left.secs * 1e3 + Math.ceil(left.nanos / 1e6) : Infinity;
				deadline = setTimeout(step, Math.min(ms, 2 ** 31 - 1));
			}
		};
		const waiter = Waiter.new$(() => {
			if (scheduled) return;
			scheduled = true;
			setTimeout(step, 0);
		});
		step();
	});
}

/** An origin at hop `node`, its driver polled until the origin's last owner goes. */
export function origin(node: number): [OriginProducer.OriginProducer, Promise<Error_.Error_>] {
	using config = OriginConfig.default$();
	OriginConfig.nodeSet(config, node);
	const [producer, driver] = OriginProducer.new$(config);
	return [producer, drive(driver, OriginDriver.poll)];
}
