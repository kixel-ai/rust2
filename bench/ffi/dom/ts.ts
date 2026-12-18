import * as group from "translated/lib.Group.ts";
import { type ByteVec, Pending, PollFn, spawn, jsToByteVec, jsByteVec } from "translated/rs.ts";

export function begin() {
	const state = group.begin();
	return async (part: Promise<Uint8Array>) => {
		let result: PromiseSettledResult<Uint8Array> | undefined;
		const input = new PollFn<ByteVec>((cx) => {
			if (result === undefined) {
				const waker = cx.clone();
				Promise.allSettled([part]).then(([value]) => {
					result = value;
					waker.wake();
				});
				return Pending;
			}
			if (result.status === "rejected") throw result.reason;
			return jsToByteVec(result.value);
		});
		return jsByteVec(await spawn(group.push(state, input)));
	};
}
