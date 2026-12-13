import { decode } from "net/varint.ts";

// Untimed Lite-06, as in Group::push. Keep an unsplit packet as a view.
export function begin() {
	let pending = new Uint8Array();
	return async (part: Uint8Array) => {
		let bytes = part;
		if (pending.length) {
			bytes = new Uint8Array(pending.length + part.length);
			bytes.set(pending);
			bytes.set(part, pending.length);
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
