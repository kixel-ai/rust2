import * as group from "translated/lib.Group.ts";
import { spawn, jsToByteVec, jsByteVec } from "translated/rs.ts";

export function begin() {
	const state = group.begin();
	return async (part: Uint8Array) => jsByteVec(await spawn(group.push(state, jsToByteVec(part))));
}
