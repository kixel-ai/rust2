import { load } from "binding/index.ts";
import * as group from "binding/Group.ts";

await load();

export function begin() {
	const state = group.begin();
	return async (part: Promise<Uint8Array>) => {
		using bytes = await group.push(state, part);
		return bytes.slice();
	};
}
