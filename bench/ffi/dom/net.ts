import { decode } from "net/varint.ts";

// Untimed Lite-06, as in Group::push. Keep an unsplit packet as a view.
export function begin() {
	let pending = new Uint8Array();
	return async (part: Promise<Uint8Array>) => {
		const fragment = await part;
		let bytes = fragment;
		if (pending.length) {
			bytes = new Uint8Array(pending.length + fragment.length);
			bytes.set(pending);
			bytes.set(fragment, pending.length);
		}
		pending = bytes;
		if (bytes.length >= 2) {
			const [size, payload] = decode(bytes);
			if (size === payload.length) {
				pending = new Uint8Array();
				return payload;
			}
		}
		return new Uint8Array();
	};
}
